use mpris_server::{PlaybackStatus, Player};
use protocol::{ClientMessage, MediaCommand, ServerMessage};
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader, Lines},
    net::{
        tcp::{OwnedReadHalf, OwnedWriteHalf},
        TcpStream,
    },
    sync::mpsc,
};

use crate::player::StateEvent;

pub(crate) enum HubEvent {
    Subscribe(mpsc::UnboundedSender<String>),
    Button(MediaCommand),
    Seek(i64),
}

/// Translate MPRIS commands into bridge messages.
pub fn connect_player_commands(player: &Player, hub_tx: mpsc::UnboundedSender<HubEvent>) {
    let hub = hub_tx.clone();
    player.connect_play_pause(move |player| {
        let command = if player.playback_status() == PlaybackStatus::Playing {
            MediaCommand::Pause
        } else {
            MediaCommand::Play
        };
        let _ = hub.send(HubEvent::Button(command));
    });

    let hub = hub_tx.clone();
    player.connect_play(move |_player| {
        let _ = hub.send(HubEvent::Button(MediaCommand::Play));
    });

    let hub = hub_tx.clone();
    player.connect_pause(move |_player| {
        let _ = hub.send(HubEvent::Button(MediaCommand::Pause));
    });

    let hub = hub_tx.clone();
    player.connect_stop(move |_player| {
        let _ = hub.send(HubEvent::Button(MediaCommand::Stop));
    });

    let hub = hub_tx.clone();
    player.connect_previous(move |_player| {
        let _ = hub.send(HubEvent::Button(MediaCommand::Previous));
    });

    let hub = hub_tx.clone();
    player.connect_next(move |_player| {
        let _ = hub.send(HubEvent::Button(MediaCommand::Next));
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

/// Read one message from a bridge client and apply it.
pub async fn handle_connection(
    stream: TcpStream,
    state_tx: mpsc::UnboundedSender<StateEvent>,
    hub_tx: mpsc::UnboundedSender<HubEvent>,
) -> anyhow::Result<()> {
    let (reader, writer) = stream.into_split();
    let mut lines = BufReader::new(reader).lines();
    let Some(first_line) = lines.next_line().await? else {
        return Ok(());
    };
    let Ok(message) = serde_json::from_str::<ClientMessage>(&first_line) else {
        return Ok(());
    };

    if !message.targets_player() {
        return Ok(());
    }

    match message {
        ClientMessage::Update { state, .. } => {
            let _ = state_tx.send(StateEvent::Update(state));
        }
        ClientMessage::Heartbeat { .. } => {
            let _ = state_tx.send(StateEvent::Heartbeat);
        }
        ClientMessage::Clear { .. } => {
            let _ = state_tx.send(StateEvent::Clear);
        }
        ClientMessage::Subscribe { .. } => subscribe(lines, writer, hub_tx).await?,
    }

    Ok(())
}

/// Keep a command subscription open until the client disconnects.
async fn subscribe(
    mut lines: Lines<BufReader<OwnedReadHalf>>,
    writer: OwnedWriteHalf,
    hub_tx: mpsc::UnboundedSender<HubEvent>,
) -> anyhow::Result<()> {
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

/// Fan out commands to every subscribed DLL connection.
pub async fn command_hub(mut receiver: mpsc::UnboundedReceiver<HubEvent>) {
    let mut subscribers = Vec::new();

    while let Some(event) = receiver.recv().await {
        let message = match event {
            HubEvent::Subscribe(sender) => {
                subscribers.push(sender);
                continue;
            }
            HubEvent::Button(command) => serde_json::to_string(&ServerMessage::Command { command }),
            HubEvent::Seek(position_us) => {
                serde_json::to_string(&ServerMessage::Seek { position_us })
            }
        };
        let Ok(message) = message else {
            continue;
        };
        subscribers.retain(|subscriber| subscriber.send(message.clone()).is_ok());
    }
}
