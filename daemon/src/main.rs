use std::{
    fs,
    hash::{Hash, Hasher},
    path::PathBuf,
    rc::Rc,
    time::Duration,
};

use anyhow::Result;
use base64::{engine::general_purpose::STANDARD, Engine as _};
use mpris_server::{Metadata, PlaybackStatus, Player, Time, TrackId};
use serde::Deserialize;
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    net::{tcp::OwnedWriteHalf, TcpListener, TcpStream},
    sync::mpsc,
    task::LocalSet,
};

const BRIDGE_ADDR: &str = "127.0.0.1:38765";
const PLAYER_NAME: &str = "WineSMTC";
const STALE_AFTER: Duration = Duration::from_secs(5);
const MAX_ARTWORK_BYTES: usize = 4 * 1024 * 1024;

#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum Artwork {
    Data { data: String },
    Url { url: String },
}

#[derive(Clone, Debug, Default, Deserialize)]
struct PlayerState {
    title: String,
    artist: String,
    album_artist: String,
    album_title: String,
    #[serde(default)]
    track_number: u32,
    #[serde(default)]
    position_us: i64,
    #[serde(default)]
    duration_us: i64,
    playback_status: String,
    is_enabled: bool,
    #[serde(default)]
    can_seek: bool,
    #[serde(default)]
    artwork: Option<Artwork>,
}

#[derive(Deserialize)]
struct InputMessage {
    #[serde(rename = "type")]
    kind: String,
    #[serde(default)]
    player: Option<String>,
    state: Option<PlayerState>,
}

enum StateEvent {
    Update(PlayerState),
    Heartbeat,
    Clear,
}

enum HubEvent {
    Subscribe(mpsc::UnboundedSender<String>),
    Button(&'static str),
    Seek(i64),
}

fn main() -> Result<()> {
    tracing_subscriber::fmt::init();

    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .enable_time()
        .build()?;
    runtime.block_on(LocalSet::new().run_until(run()))
}

async fn run() -> Result<()> {
    let listener = TcpListener::bind(BRIDGE_ADDR).await?;
    let player = Rc::new(
        Player::builder(PLAYER_NAME)
            .identity("Wine SMTC Bridge")
            .can_play(true)
            .can_pause(true)
            .can_go_previous(true)
            .can_go_next(true)
            .can_seek(false)
            .build()
            .await?,
    );

    let (state_tx, state_rx) = mpsc::unbounded_channel();
    let (hub_tx, hub_rx) = mpsc::unbounded_channel();
    connect_player_commands(&player, hub_tx.clone());

    let player_for_server = player.clone();
    tokio::task::spawn_local(async move {
        player_for_server.run().await;
    });
    tokio::task::spawn_local(apply_updates(player.clone(), state_rx));
    tokio::task::spawn_local(command_hub(hub_rx));

    loop {
        let (stream, _) = listener.accept().await?;
        let state_tx = state_tx.clone();
        let hub_tx = hub_tx.clone();
        tokio::task::spawn_local(async move {
            if let Err(error) = handle_connection(stream, state_tx, hub_tx).await {
                eprintln!("wine-smtc-mpris connection error: {error}");
            }
        });
    }
}

fn connect_player_commands(player: &Player, hub_tx: mpsc::UnboundedSender<HubEvent>) {
    let hub = hub_tx.clone();
    player.connect_play_pause(move |player| {
        let command = if player.playback_status() == PlaybackStatus::Playing {
            "Pause"
        } else {
            "Play"
        };
        let _ = hub.send(HubEvent::Button(command));
    });

    let hub = hub_tx.clone();
    player.connect_play(move |_player| {
        let _ = hub.send(HubEvent::Button("Play"));
    });

    let hub = hub_tx.clone();
    player.connect_pause(move |_player| {
        let _ = hub.send(HubEvent::Button("Pause"));
    });

    let hub = hub_tx.clone();
    player.connect_stop(move |_player| {
        let _ = hub.send(HubEvent::Button("Stop"));
    });

    let hub = hub_tx.clone();
    player.connect_previous(move |_player| {
        let _ = hub.send(HubEvent::Button("Previous"));
    });

    let hub = hub_tx.clone();
    player.connect_next(move |_player| {
        let _ = hub.send(HubEvent::Button("Next"));
    });

    let hub = hub_tx.clone();
    player.connect_seek(move |player, offset| {
        let position_us = player
            .position()
            .as_micros()
            .saturating_add(offset.as_micros())
            .max(0);
        let _ = hub.send(HubEvent::Seek(position_us));
    });

    player.connect_set_position(move |_player, _track_id, position| {
        let _ = hub_tx.send(HubEvent::Seek(position.as_micros().max(0)));
    });
}

async fn apply_updates(player: Rc<Player>, mut receiver: mpsc::UnboundedReceiver<StateEvent>) {
    let mut last_contact = None;
    let mut artwork_cache = ArtworkCache::new();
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
                        apply_state(&player, &mut artwork_cache, state).await;
                        last_contact = Some(tokio::time::Instant::now());
                    }
                    StateEvent::Heartbeat => {
                        if last_contact.is_some() {
                            last_contact = Some(tokio::time::Instant::now());
                        }
                    }
                    StateEvent::Clear => {
                        clear_player(&player, &mut artwork_cache).await;
                        last_contact = None;
                    }
                }
            }
            _ = watchdog.tick() => {
                if last_contact.is_some_and(|last| last.elapsed() >= STALE_AFTER) {
                    eprintln!("wine-smtc-mpris source stopped sending heartbeats; clearing stale MPRIS state");
                    clear_player(&player, &mut artwork_cache).await;
                    last_contact = None;
                }
            }
        }
    }
}

async fn apply_state(player: &Player, artwork_cache: &mut ArtworkCache, state: PlayerState) {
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
    metadata.set_trackid(track_id(&state));
    metadata.set_length((state.duration_us > 0).then(|| Time::from_micros(state.duration_us)));
    metadata.set_art_url(artwork_cache.store(state.artwork.as_ref()));
    if let Err(error) = player.set_metadata(metadata).await {
        eprintln!("wine-smtc-mpris metadata update failed: {error}");
    }
    player.set_position(Time::from_micros(state.position_us.max(0)));

    if let Err(error) = player.set_can_seek(state.can_seek).await {
        eprintln!("wine-smtc-mpris seek capability update failed: {error}");
    }

    let playback = if !state.is_enabled {
        PlaybackStatus::Stopped
    } else {
        playback_status(&state.playback_status)
    };
    if let Err(error) = player.set_playback_status(playback).await {
        eprintln!("wine-smtc-mpris playback state update failed: {error}");
    }
}

fn track_id(state: &PlayerState) -> Option<TrackId> {
    if state.title.is_empty() {
        return None;
    }

    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    state.title.hash(&mut hasher);
    state.artist.hash(&mut hasher);
    state.album_title.hash(&mut hasher);
    state.track_number.hash(&mut hasher);
    state.duration_us.hash(&mut hasher);
    format!("/org/mpris/MediaPlayer2/track/{:016x}", hasher.finish())
        .try_into()
        .ok()
}

async fn clear_player(player: &Player, artwork_cache: &mut ArtworkCache) {
    artwork_cache.clear();
    if let Err(error) = player.set_metadata(Metadata::new()).await {
        eprintln!("wine-smtc-mpris metadata clear failed: {error}");
    }
    player.set_position(Time::ZERO);
    if let Err(error) = player.set_can_seek(false).await {
        eprintln!("wine-smtc-mpris seek capability clear failed: {error}");
    }
    if let Err(error) = player.set_playback_status(PlaybackStatus::Stopped).await {
        eprintln!("wine-smtc-mpris playback state clear failed: {error}");
    }
}

struct ArtworkCache {
    directory: PathBuf,
    current: Option<PathBuf>,
}

impl ArtworkCache {
    fn new() -> Self {
        let directory = std::env::var_os("XDG_RUNTIME_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir)
            .join("wine-smtc-mpris-artwork");
        if let Err(error) = fs::create_dir_all(&directory) {
            eprintln!("wine-smtc-mpris cannot create artwork cache {directory:?}: {error}");
        }

        Self {
            directory,
            current: None,
        }
    }

    fn store(&mut self, artwork: Option<&Artwork>) -> Option<String> {
        let Some(artwork) = artwork else {
            self.clear();
            return None;
        };
        let data = match artwork {
            Artwork::Data { data } => data,
            Artwork::Url { url } => {
                self.clear();
                if url.starts_with("https://") || url.starts_with("http://") {
                    return Some(url.clone());
                }
                eprintln!("wine-smtc-mpris ignored unsupported artwork URL {url:?}");
                return None;
            }
        };
        let bytes = match STANDARD.decode(data) {
            Ok(bytes) if !bytes.is_empty() && bytes.len() <= MAX_ARTWORK_BYTES => bytes,
            Ok(bytes) => {
                eprintln!(
                    "wine-smtc-mpris ignored artwork payload: {} bytes",
                    bytes.len()
                );
                return None;
            }
            Err(error) => {
                eprintln!("wine-smtc-mpris ignored invalid artwork payload: {error}");
                return None;
            }
        };

        let extension = image_extension(&bytes)?;
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        bytes.hash(&mut hasher);
        let path = self
            .directory
            .join(format!("{:016x}.{extension}", hasher.finish()));

        if self.current.as_ref() != Some(&path) {
            if let Err(error) = fs::write(&path, bytes) {
                eprintln!("wine-smtc-mpris cannot write artwork cache {path:?}: {error}");
                return None;
            }
            if let Some(previous) = self.current.replace(path.clone()) {
                let _ = fs::remove_file(previous);
            }
        }

        Some(format!("file://{}", path.to_string_lossy()))
    }

    fn clear(&mut self) {
        if let Some(path) = self.current.take() {
            let _ = fs::remove_file(path);
        }
    }
}

fn image_extension(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(&[0xff, 0xd8, 0xff]) {
        Some("jpg")
    } else if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some("png")
    } else if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        Some("gif")
    } else if bytes.starts_with(b"BM") {
        Some("bmp")
    } else if bytes.len() >= 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        Some("webp")
    } else {
        eprintln!("wine-smtc-mpris ignored artwork with an unknown image format");
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn artwork_cache_writes_and_clears_png() {
        let directory = std::env::temp_dir().join(format!(
            "wine-smtc-mpris-artwork-test-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&directory);
        fs::create_dir_all(&directory).unwrap();

        let png = b"\x89PNG\r\n\x1a\ncover".to_vec();
        let artwork = Artwork::Data {
            data: STANDARD.encode(&png),
        };
        let mut cache = ArtworkCache {
            directory: directory.clone(),
            current: None,
        };

        let url = cache.store(Some(&artwork)).unwrap();
        let path = PathBuf::from(url.strip_prefix("file://").unwrap());
        assert!(path.starts_with(&directory));
        assert_eq!(
            path.extension().and_then(|extension| extension.to_str()),
            Some("png")
        );
        assert_eq!(fs::read(&path).unwrap(), png);

        let remote_artwork = Artwork::Url {
            url: "https://example.test/cover.jpg".into(),
        };
        assert_eq!(
            cache.store(Some(&remote_artwork)),
            Some("https://example.test/cover.jpg".into())
        );
        assert!(!path.exists());
        fs::remove_dir_all(directory).unwrap();
    }
}

async fn handle_connection(
    stream: TcpStream,
    state_tx: mpsc::UnboundedSender<StateEvent>,
    hub_tx: mpsc::UnboundedSender<HubEvent>,
) -> Result<()> {
    let (reader, writer) = stream.into_split();
    let mut lines = BufReader::new(reader).lines();
    let Some(first_line) = lines.next_line().await? else {
        return Ok(());
    };
    let message: InputMessage = serde_json::from_str(&first_line)?;

    if message
        .player
        .as_deref()
        .is_some_and(|player| player != PLAYER_NAME)
    {
        return Ok(());
    }

    match message.kind.as_str() {
        "update" => {
            if let Some(state) = message.state {
                let _ = state_tx.send(StateEvent::Update(state));
            }
        }
        "heartbeat" => {
            let _ = state_tx.send(StateEvent::Heartbeat);
        }
        "clear" => {
            let _ = state_tx.send(StateEvent::Clear);
        }
        "subscribe" => subscribe(lines, writer, hub_tx).await?,
        _ => {}
    }

    Ok(())
}

async fn subscribe(
    mut lines: tokio::io::Lines<BufReader<tokio::net::tcp::OwnedReadHalf>>,
    writer: OwnedWriteHalf,
    hub_tx: mpsc::UnboundedSender<HubEvent>,
) -> Result<()> {
    let (commands, mut receiver) = mpsc::unbounded_channel();
    let _ = hub_tx.send(HubEvent::Subscribe(commands));

    let writer_task = tokio::task::spawn_local(async move {
        let mut writer = writer;
        while let Some(command) = receiver.recv().await {
            if writer.write_all(command.as_bytes()).await.is_err()
                || writer.write_all(b"\n").await.is_err()
            {
                break;
            }
        }
    });

    while lines.next_line().await?.is_some() {}
    writer_task.abort();
    Ok(())
}

async fn command_hub(mut receiver: mpsc::UnboundedReceiver<HubEvent>) {
    let mut subscribers = Vec::new();

    while let Some(event) = receiver.recv().await {
        match event {
            HubEvent::Subscribe(sender) => subscribers.push(sender),
            HubEvent::Button(command) => {
                let message = format!("{{\"type\":\"command\",\"command\":\"{command}\"}}");
                subscribers.retain(|subscriber| subscriber.send(message.clone()).is_ok());
            }
            HubEvent::Seek(position_us) => {
                let message = format!("{{\"type\":\"seek\",\"position_us\":{position_us}}}");
                subscribers.retain(|subscriber| subscriber.send(message.clone()).is_ok());
            }
        }
    }
}

fn non_empty(value: &str) -> Option<&str> {
    (!value.is_empty()).then_some(value)
}

fn playback_status(value: &str) -> PlaybackStatus {
    match value {
        "Playing" => PlaybackStatus::Playing,
        "Paused" => PlaybackStatus::Paused,
        _ => PlaybackStatus::Stopped,
    }
}
