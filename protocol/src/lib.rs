//! Wire format shared by the Wine DLL and the native MPRIS daemon.
//!
//! The two sides communicate over a loopback TCP socket, one JSON object per
//! line. Keeping the types in one crate prevents the Windows and Linux halves
//! from drifting apart.

use serde::{Deserialize, Serialize};

/// Loopback address the daemon listens on and the DLL connects to.
pub const BRIDGE_ADDR: &str = "127.0.0.1:38765";

/// MPRIS identity published by the daemon and used in every message.
pub const PLAYER_NAME: &str = "WineSMTC";

/// The daemon clears stale state when no heartbeat arrives for this long.
pub const STALE_AFTER_SECS: u64 = 5;

/// Largest artwork payload accepted from a Windows application (4 MiB).
pub const MAX_ARTWORK_BYTES: usize = 4 * 1024 * 1024;

/// Artwork supplied by an application.
///
/// Small, file-backed images are read by the DLL and transported inline as
/// base64. HTTP(S) thumbnails are passed through as a URL so the desktop can
/// fetch them directly.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Artwork {
    Data { data: String },
    Url { url: String },
}

/// Playback state published through SMTC.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
pub enum PlaybackState {
    Playing,
    Paused,
    #[default]
    Stopped,
}

/// One complete snapshot of the Windows player state.
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
pub struct PlayerState {
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub artist: String,
    #[serde(default)]
    pub album_artist: String,
    #[serde(default)]
    pub album_title: String,
    #[serde(default)]
    pub track_number: u32,
    #[serde(default)]
    pub position_us: i64,
    #[serde(default)]
    pub duration_us: i64,
    #[serde(default)]
    pub playback_status: PlaybackState,
    #[serde(default)]
    pub is_enabled: bool,
    #[serde(default)]
    pub can_play: bool,
    #[serde(default)]
    pub can_pause: bool,
    #[serde(default)]
    pub can_stop: bool,
    #[serde(default)]
    pub can_previous: bool,
    #[serde(default)]
    pub can_next: bool,
    #[serde(default)]
    pub can_seek: bool,
    #[serde(default)]
    pub artwork: Option<Artwork>,
}

/// Media key forwarded from MPRIS to the Windows application.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub enum MediaCommand {
    Play,
    Pause,
    Stop,
    Previous,
    Next,
}

/// Message sent by the DLL to the daemon.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClientMessage {
    Update {
        #[serde(default)]
        player: Option<String>,
        state: PlayerState,
    },
    Heartbeat {
        #[serde(default)]
        player: Option<String>,
    },
    Clear {
        #[serde(default)]
        player: Option<String>,
    },
    Subscribe {
        #[serde(default)]
        player: Option<String>,
    },
}

impl ClientMessage {
    /// Whether this message belongs to the bridge player.
    ///
    /// A missing player field is accepted for compatibility with older
    /// clients; an explicit name must match PLAYER_NAME.
    pub fn targets_player(&self) -> bool {
        let player = match self {
            Self::Update { player, .. }
            | Self::Heartbeat { player }
            | Self::Clear { player }
            | Self::Subscribe { player } => player.as_deref(),
        };
        player.is_none_or(|name| name == PLAYER_NAME)
    }
}

/// Message sent by the daemon to the DLL.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ServerMessage {
    Command { command: MediaCommand },
    Seek { position_us: i64 },
}

/// Message sent by the DLL to the daemon when publishing state.
#[derive(Debug, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum DaemonMessage<'a> {
    Update {
        player: &'a str,
        state: &'a PlayerState,
    },
    Heartbeat {
        player: &'a str,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn client_messages_are_tagged_with_type() {
        let update: ClientMessage = serde_json::from_str(
            r#"{"type":"update","player":"WineSMTC","state":{"title":"Song","playback_status":"Playing"}}"#,
        )
        .unwrap();
        assert!(update.targets_player());
        let ClientMessage::Update { state, .. } = update else {
            panic!("expected update");
        };
        assert_eq!(state.title, "Song");
        assert_eq!(state.playback_status, PlaybackState::Playing);
        assert!(!state.can_play);
    }

    #[test]
    fn messages_for_other_players_are_rejected() {
        let message: ClientMessage =
            serde_json::from_str(r#"{"type":"heartbeat","player":"Other"}"#).unwrap();
        assert!(!message.targets_player());
    }

    #[test]
    fn daemon_messages_serialize_like_the_old_wire_format() {
        let state = PlayerState::default();
        let message = DaemonMessage::Update {
            player: PLAYER_NAME,
            state: &state,
        };
        let value = serde_json::to_value(message).unwrap();
        assert_eq!(value["type"], "update");
        assert_eq!(value["player"], PLAYER_NAME);
        assert_eq!(value["state"]["playback_status"], "Stopped");
    }

    #[test]
    fn media_commands_use_pascal_case() {
        assert_eq!(
            serde_json::to_string(&ServerMessage::Command {
                command: MediaCommand::Next
            })
            .unwrap(),
            r#"{"type":"command","command":"Next"}"#
        );
    }
}
