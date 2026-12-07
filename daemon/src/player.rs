use std::{rc::Rc, time::Duration};

use mpris_server::{Metadata, PlaybackStatus, Player, Time, TrackId};
use protocol::{PlaybackState, PlayerState, STALE_AFTER_SECS};
use tokio::{sync::mpsc, time::Instant};

use crate::artwork::{fnv1a64, ArtworkCache};

/// State changes pushed from the bridge connection handlers.
pub enum StateEvent {
    Update(PlayerState),
    Heartbeat,
    Clear,
}

/// Apply bridge state to the MPRIS player and clear stale state on timeout.
pub async fn apply_updates(
    player: Rc<Player>,
    mut receiver: mpsc::UnboundedReceiver<StateEvent>,
    mut artwork_cache: ArtworkCache,
) {
    let mut last_contact: Option<Instant> = None;
    let mut watchdog = tokio::time::interval(Duration::from_secs(1));
    watchdog.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

    loop {
        tokio::select! {
            event = receiver.recv() => {
                let Some(event) = event else {
                    clear_player(&player, &mut artwork_cache).await;
                    return;
                };

                match event {
                    StateEvent::Update(state) => {
                        apply_state(&player, &mut artwork_cache, &state).await;
                        last_contact = Some(Instant::now());
                    }
                    StateEvent::Heartbeat => {
                        if last_contact.is_some() {
                            last_contact = Some(Instant::now());
                        }
                    }
                    StateEvent::Clear => {
                        clear_player(&player, &mut artwork_cache).await;
                        last_contact = None;
                    }
                }
            }
            _ = watchdog.tick() => {
                if last_contact.is_some_and(|last| last.elapsed() >= Duration::from_secs(STALE_AFTER_SECS)) {
                    eprintln!("wine-smtc-mpris source stopped sending heartbeats; clearing stale MPRIS state");
                    clear_player(&player, &mut artwork_cache).await;
                    last_contact = None;
                }
            }
        }
    }
}

async fn apply_state(player: &Player, artwork_cache: &mut ArtworkCache, state: &PlayerState) {
    let mut metadata = player.metadata().clone();
    metadata.set_title(non_empty(&state.title));
    metadata.set_artist(non_empty(&state.artist).map(std::iter::once));
    metadata.set_album_artist(non_empty(&state.album_artist).map(std::iter::once));
    metadata.set_album(non_empty(&state.album_title));
    metadata.set_track_number(
        i32::try_from(state.track_number)
            .ok()
            .filter(|track_number| *track_number > 0),
    );
    metadata.set_trackid(track_id(state));
    metadata.set_length((state.duration_us > 0).then(|| Time::from_micros(state.duration_us)));
    metadata.set_art_url(artwork_cache.store(state.artwork.as_ref()));
    if let Err(error) = player.set_metadata(metadata).await {
        eprintln!("wine-smtc-mpris metadata update failed: {error}");
    }
    player.set_position(Time::from_micros(state.position_us.max(0)));

    let active = state.is_enabled;
    let results = [
        (
            "CanPlay",
            player.set_can_play(active && state.can_play).await,
        ),
        (
            "CanPause",
            player.set_can_pause(active && state.can_pause).await,
        ),
        (
            "CanGoPrevious",
            player
                .set_can_go_previous(active && state.can_previous)
                .await,
        ),
        (
            "CanGoNext",
            player.set_can_go_next(active && state.can_next).await,
        ),
        (
            "CanSeek",
            player.set_can_seek(active && state.can_seek).await,
        ),
    ];
    for (name, result) in results {
        if let Err(error) = result {
            eprintln!("wine-smtc-mpris {name} update failed: {error}");
        }
    }

    let playback = if active {
        playback_status(state.playback_status)
    } else {
        PlaybackStatus::Stopped
    };
    if let Err(error) = player.set_playback_status(playback).await {
        eprintln!("wine-smtc-mpris playback state update failed: {error}");
    }
}

async fn clear_player(player: &Player, artwork_cache: &mut ArtworkCache) {
    artwork_cache.clear();
    if let Err(error) = player.set_metadata(Metadata::new()).await {
        eprintln!("wine-smtc-mpris metadata clear failed: {error}");
    }
    player.set_position(Time::ZERO);
    for (name, result) in [
        ("CanPlay", player.set_can_play(false).await),
        ("CanPause", player.set_can_pause(false).await),
        ("CanGoPrevious", player.set_can_go_previous(false).await),
        ("CanGoNext", player.set_can_go_next(false).await),
        ("CanSeek", player.set_can_seek(false).await),
    ] {
        if let Err(error) = result {
            eprintln!("wine-smtc-mpris {name} clear failed: {error}");
        }
    }
    if let Err(error) = player.set_playback_status(PlaybackStatus::Stopped).await {
        eprintln!("wine-smtc-mpris playback state clear failed: {error}");
    }
}

fn track_id(state: &PlayerState) -> Option<TrackId> {
    if state.title.is_empty() {
        return None;
    }

    let key = format!(
        "{}\u{1f}{}\u{1f}{}\u{1f}{}\u{1f}{}",
        state.title, state.artist, state.album_title, state.track_number, state.duration_us
    );
    format!(
        "/org/mpris/MediaPlayer2/track/{:016x}",
        fnv1a64(key.as_bytes())
    )
    .try_into()
    .ok()
}

fn non_empty(value: &str) -> Option<&str> {
    (!value.is_empty()).then_some(value)
}

fn playback_status(status: PlaybackState) -> PlaybackStatus {
    match status {
        PlaybackState::Playing => PlaybackStatus::Playing,
        PlaybackState::Paused => PlaybackStatus::Paused,
        PlaybackState::Stopped => PlaybackStatus::Stopped,
    }
}
