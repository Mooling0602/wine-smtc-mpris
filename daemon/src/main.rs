use std::rc::Rc;

use anyhow::Result;
use mpris_server::{PlaybackStatus, Player, Time};
use serde::Deserialize;
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    net::{tcp::OwnedWriteHalf, TcpListener, TcpStream},
    sync::mpsc,
    task::LocalSet,
};

const BRIDGE_ADDR: &str = "127.0.0.1:38765";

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
}

#[derive(Deserialize)]
struct InputMessage {
    #[serde(rename = "type")]
    kind: String,
    state: Option<PlayerState>,
}

enum HubEvent {
    Subscribe(mpsc::UnboundedSender<String>),
    Command(&'static str),
}

fn main() -> Result<()> {
    tracing_subscriber::fmt::init();

    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .build()?;
    runtime.block_on(LocalSet::new().run_until(run()))
}

async fn run() -> Result<()> {
    let listener = TcpListener::bind(BRIDGE_ADDR).await?;
    let player = Rc::new(
        Player::builder("netease_cloud_music_wine")
            .identity("NetEase Cloud Music (Wine)")
            .can_play(true)
            .can_pause(true)
            .can_go_previous(true)
            .can_go_next(true)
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
        let _ = hub.send(HubEvent::Command(command));
    });

    let hub = hub_tx.clone();
    player.connect_play(move |_player| {
        let _ = hub.send(HubEvent::Command("Play"));
    });

    let hub = hub_tx.clone();
    player.connect_pause(move |_player| {
        let _ = hub.send(HubEvent::Command("Pause"));
    });

    let hub = hub_tx.clone();
    player.connect_stop(move |_player| {
        let _ = hub.send(HubEvent::Command("Stop"));
    });

    let hub = hub_tx.clone();
    player.connect_previous(move |_player| {
        let _ = hub.send(HubEvent::Command("Previous"));
    });

    player.connect_next(move |_player| {
        let _ = hub_tx.send(HubEvent::Command("Next"));
    });
}

async fn apply_updates(player: Rc<Player>, mut receiver: mpsc::UnboundedReceiver<PlayerState>) {
    while let Some(state) = receiver.recv().await {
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
        metadata.set_length((state.duration_us > 0).then(|| Time::from_micros(state.duration_us)));
        if let Err(error) = player.set_metadata(metadata).await {
            eprintln!("wine-smtc-mpris metadata update failed: {error}");
        }
        player.set_position(Time::from_micros(state.position_us.max(0)));

        let playback = if !state.is_enabled {
            PlaybackStatus::Stopped
        } else {
            playback_status(&state.playback_status)
        };
        if let Err(error) = player.set_playback_status(playback).await {
            eprintln!("wine-smtc-mpris playback state update failed: {error}");
        }
    }
}

async fn handle_connection(
    stream: TcpStream,
    state_tx: mpsc::UnboundedSender<PlayerState>,
    hub_tx: mpsc::UnboundedSender<HubEvent>,
) -> Result<()> {
    let (reader, writer) = stream.into_split();
    let mut lines = BufReader::new(reader).lines();
    let Some(first_line) = lines.next_line().await? else {
        return Ok(());
    };
    let message: InputMessage = serde_json::from_str(&first_line)?;

    match message.kind.as_str() {
        "update" => {
            if let Some(state) = message.state {
                let _ = state_tx.send(state);
            }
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
            HubEvent::Command(command) => {
                let message = format!("{{\"type\":\"command\",\"command\":\"{command}\"}}");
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
