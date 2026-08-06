use std::{
    io::{BufRead, BufReader, Write},
    net::TcpStream,
    sync::{mpsc, Arc},
    thread,
    time::Duration,
};

use log::{debug, warn};
use serde::{Deserialize, Serialize};
use windows::Media::SystemMediaTransportControlsButton;

use crate::controls::EventHandlers;

const BRIDGE_ADDR: &str = "127.0.0.1:38765";
const PLAYER_NAME: &str = "WineSMTC";

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Artwork {
    Data { data: String },
    Url { url: String },
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct PlayerState {
    pub title: String,
    pub artist: String,
    pub album_artist: String,
    pub album_title: String,
    pub track_number: u32,
    pub position_us: i64,
    pub duration_us: i64,
    pub playback_status: String,
    pub is_enabled: bool,
    pub can_play: bool,
    pub can_pause: bool,
    pub can_stop: bool,
    pub can_previous: bool,
    pub can_next: bool,
    pub can_seek: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub artwork: Option<Artwork>,
}

#[derive(Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum OutboundMessage {
    Update {
        player: &'static str,
        state: PlayerState,
    },
    Heartbeat {
        player: &'static str,
    },
}

#[derive(Deserialize)]
struct InboundMessage {
    #[serde(rename = "type")]
    kind: String,
    command: Option<String>,
    position_us: Option<i64>,
}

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

fn publish_updates(receiver: mpsc::Receiver<PlayerState>) {
    let mut latest = None;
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

        let Some(state) = latest.clone() else {
            continue;
        };

        let message = if needs_update {
            OutboundMessage::Update {
                player: PLAYER_NAME,
                state,
            }
        } else {
            OutboundMessage::Heartbeat {
                player: PLAYER_NAME,
            }
        };
        needs_update = !send_message(&message);
    }
}

fn send_message(message: &OutboundMessage) -> bool {
    let Ok(mut stream) = TcpStream::connect(BRIDGE_ADDR) else {
        return false;
    };

    serde_json::to_writer(&mut stream, message).is_ok() && stream.write_all(b"\n").is_ok()
}

fn receive_commands(event_handlers: Arc<EventHandlers>) {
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
        if writer
            .write_all(b"{\"type\":\"subscribe\",\"player\":\"WineSMTC\"}\n")
            .is_err()
        {
            continue;
        }

        let reader = BufReader::new(stream);
        for line in reader.lines() {
            let Ok(line) = line else {
                break;
            };
            let Ok(message) = serde_json::from_str::<InboundMessage>(&line) else {
                continue;
            };
            match message.kind.as_str() {
                "command" => {
                    let Some(button) = message.command.as_deref().and_then(button_from_command)
                    else {
                        continue;
                    };

                    debug!("wine-smtc-mpris received media command: {button:?}");
                    event_handlers.invoke(button);
                }
                "seek" => {
                    let Some(position_us) = message.position_us else {
                        continue;
                    };

                    debug!("wine-smtc-mpris received seek request: {position_us} us");
                    event_handlers.invoke_position(position_us.max(0));
                }
                _ => {}
            }
        }
    }
}

fn button_from_command(command: &str) -> Option<SystemMediaTransportControlsButton> {
    match command {
        "Play" => Some(SystemMediaTransportControlsButton::Play),
        "Pause" => Some(SystemMediaTransportControlsButton::Pause),
        "Stop" => Some(SystemMediaTransportControlsButton::Stop),
        "Previous" => Some(SystemMediaTransportControlsButton::Previous),
        "Next" => Some(SystemMediaTransportControlsButton::Next),
        _ => None,
    }
}
