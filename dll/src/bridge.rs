use std::{
    io::{BufRead, BufReader, Write},
    net::TcpStream,
    sync::{mpsc, Arc},
    thread,
    time::Duration,
};

use log::{debug, warn};
use protocol::{
    ClientMessage, DaemonMessage, MediaCommand, PlayerState, ServerMessage, BRIDGE_ADDR,
    PLAYER_NAME,
};
use windows::Media::SystemMediaTransportControlsButton;

use crate::controls::EventHandlers;

/// Publishes player state and receives media commands over the loopback bridge.
#[derive(Clone)]
pub struct Bridge {
    updates: mpsc::Sender<PlayerState>,
}

impl Bridge {
    pub fn new(event_handlers: Arc<EventHandlers>) -> Self {
        let (updates, receiver) = mpsc::channel();

        thread::spawn(move || publish_updates(receiver));
        thread::spawn(move || receive_commands(event_handlers));

        Self { updates }
    }

    pub fn publish(&self, state: PlayerState) {
        if self.updates.send(state).is_err() {
            warn!("wine-smtc-mpris update worker stopped");
        }
    }
}

/// Send the latest state, then one heartbeat per second while it stays alive.
fn publish_updates(receiver: mpsc::Receiver<PlayerState>) {
    let mut latest: Option<PlayerState> = None;
    let mut needs_update = false;

    loop {
        match receiver.recv_timeout(Duration::from_secs(1)) {
            Ok(state) => {
                latest = Some(state);
                needs_update = true;
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => return,
            Err(mpsc::RecvTimeoutError::Timeout) => {}
        }

        let Some(state) = latest.as_ref() else {
            continue;
        };
        let message = if needs_update {
            DaemonMessage::Update {
                player: PLAYER_NAME,
                state,
            }
        } else {
            DaemonMessage::Heartbeat {
                player: PLAYER_NAME,
            }
        };
        needs_update = !send_message(&message);
    }
}

fn send_message(message: &DaemonMessage<'_>) -> bool {
    let Ok(mut stream) = TcpStream::connect(BRIDGE_ADDR) else {
        return false;
    };

    serde_json::to_writer(&mut stream, message).is_ok() && stream.write_all(b"\n").is_ok()
}

fn receive_commands(event_handlers: Arc<EventHandlers>) {
    let subscribe = ClientMessage::Subscribe {
        player: Some(PLAYER_NAME.to_owned()),
    };

    loop {
        let Ok(stream) = TcpStream::connect(BRIDGE_ADDR) else {
            thread::sleep(Duration::from_secs(1));
            continue;
        };

        let mut writer = match stream.try_clone() {
            Ok(writer) => writer,
            Err(error) => {
                warn!("wine-smtc-mpris cannot clone command socket: {error}");
                continue;
            }
        };
        if serde_json::to_writer(&mut writer, &subscribe).is_err()
            || writer.write_all(b"\n").is_err()
        {
            continue;
        }

        let reader = BufReader::new(stream);
        for line in reader.lines() {
            let Ok(line) = line else {
                break;
            };
            let Ok(message) = serde_json::from_str::<ServerMessage>(&line) else {
                continue;
            };
            match message {
                ServerMessage::Command { command } => {
                    debug!("wine-smtc-mpris received media command: {command:?}");
                    event_handlers.invoke(button_from_command(command));
                }
                ServerMessage::Seek { position_us } => {
                    debug!("wine-smtc-mpris received seek request: {position_us} us");
                    event_handlers.invoke_position(position_us.max(0));
                }
            }
        }
        thread::sleep(Duration::from_secs(1));
    }
}

fn button_from_command(command: MediaCommand) -> SystemMediaTransportControlsButton {
    match command {
        MediaCommand::Play => SystemMediaTransportControlsButton::Play,
        MediaCommand::Pause => SystemMediaTransportControlsButton::Pause,
        MediaCommand::Stop => SystemMediaTransportControlsButton::Stop,
        MediaCommand::Previous => SystemMediaTransportControlsButton::Previous,
        MediaCommand::Next => SystemMediaTransportControlsButton::Next,
    }
}
