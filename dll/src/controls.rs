use std::{
    collections::HashMap,
    sync::{
        atomic::{AtomicI64, Ordering},
        Arc, Mutex,
    },
};

use log::{debug, warn};
use protocol::{Artwork, PlaybackState, PlayerState};
use windows::{
    core::implement,
    Foundation::{self, EventRegistrationToken},
    Media::{
        AutoRepeatModeChangeRequestedEventArgs, MediaPlaybackAutoRepeatMode, MediaPlaybackStatus,
        MediaPlaybackType, PlaybackRateChangeRequestedEventArgs,
        ShuffleEnabledChangeRequestedEventArgs, SoundLevel, SystemMediaTransportControlsButton,
        SystemMediaTransportControlsTimelineProperties,
    },
    Win32::Foundation::{E_NOTIMPL, E_POINTER, HWND},
};

use crate::{
    bindings::Media::*,
    bridge::Bridge,
    storage::{
        artwork_diagnostics_enabled, artwork_from_storage_file, artwork_from_stream_reference,
        completed_bool_operation,
    },
};

// --- Event handler registry ----------------------------------------------

pub struct EventHandlers {
    event_token: AtomicI64,
    button_handlers: Mutex<
        HashMap<
            i64,
            Foundation::TypedEventHandler<
                SystemMediaTransportControls,
                SystemMediaTransportControlsButtonPressedEventArgs,
            >,
        >,
    >,
    position_handlers: Mutex<
        HashMap<
            i64,
            Foundation::TypedEventHandler<
                SystemMediaTransportControls,
                PlaybackPositionChangeRequestedEventArgs,
            >,
        >,
    >,
    caller: Option<SystemMediaTransportControls>,
}

unsafe impl Send for EventHandlers {}
unsafe impl Sync for EventHandlers {}

#[implement(SystemMediaTransportControlsButtonPressedEventArgs)]
struct ButtonEventArgs(SystemMediaTransportControlsButton);

impl ISystemMediaTransportControlsButtonPressedEventArgs_Impl for ButtonEventArgs {
    fn Button(&self) -> windows_core::Result<SystemMediaTransportControlsButton> {
        Ok(self.0)
    }
}

impl ButtonEventArgs_Impl {}

#[implement(PlaybackPositionChangeRequestedEventArgs)]
struct PositionEventArgs(Foundation::TimeSpan);

impl IPlaybackPositionChangeRequestedEventArgs_Impl for PositionEventArgs {
    fn RequestedPlaybackPosition(&self) -> windows_core::Result<Foundation::TimeSpan> {
        Ok(self.0)
    }
}

impl PositionEventArgs_Impl {}

impl EventHandlers {
    fn add_button_handler(
        &self,
        handler: Option<
            &Foundation::TypedEventHandler<
                SystemMediaTransportControls,
                SystemMediaTransportControlsButtonPressedEventArgs,
            >,
        >,
    ) -> windows_core::Result<EventRegistrationToken> {
        let handler = handler.ok_or_else(|| windows_core::Error::from(E_POINTER))?;
        let value = self.event_token.fetch_add(1, Ordering::Relaxed);
        self.button_handlers
            .lock()
            .unwrap()
            .insert(value, handler.clone());
        Ok(EventRegistrationToken { Value: value })
    }

    fn remove_button_handler(&self, key: i64) {
        self.button_handlers.lock().unwrap().remove(&key);
    }

    fn add_position_handler(
        &self,
        handler: Option<
            &Foundation::TypedEventHandler<
                SystemMediaTransportControls,
                PlaybackPositionChangeRequestedEventArgs,
            >,
        >,
    ) -> windows_core::Result<EventRegistrationToken> {
        let handler = handler.ok_or_else(|| windows_core::Error::from(E_POINTER))?;
        let value = self.event_token.fetch_add(1, Ordering::Relaxed);
        self.position_handlers
            .lock()
            .unwrap()
            .insert(value, handler.clone());
        Ok(EventRegistrationToken { Value: value })
    }

    fn remove_position_handler(&self, key: i64) -> bool {
        let mut handlers = self.position_handlers.lock().unwrap();
        handlers.remove(&key);
        !handlers.is_empty()
    }

    pub fn invoke(&self, button: SystemMediaTransportControlsButton) {
        let args =
            SystemMediaTransportControlsButtonPressedEventArgs::from(ButtonEventArgs(button));
        for handler in self.button_handlers.lock().unwrap().values() {
            if let Err(error) = handler.Invoke(self.caller.as_ref(), &args) {
                warn!("wine-smtc-mpris ButtonPressed handler failed: {error}");
            }
        }
    }

    pub fn invoke_position(&self, position_us: i64) {
        let args = PlaybackPositionChangeRequestedEventArgs::from(PositionEventArgs(
            Foundation::TimeSpan {
                Duration: position_us.saturating_mul(10),
            },
        ));
        for handler in self.position_handlers.lock().unwrap().values() {
            if let Err(error) = handler.Invoke(self.caller.as_ref(), &args) {
                warn!("wine-smtc-mpris position-change handler failed: {error}");
            }
        }
    }
}

// --- Shared state ---------------------------------------------------------

#[derive(Clone)]
struct SharedState {
    state: Arc<Mutex<PlayerState>>,
    bridge: Bridge,
}

impl SharedState {
    fn update(&self, change: impl FnOnce(&mut PlayerState)) {
        let snapshot = {
            let mut state = self.state.lock().unwrap();
            change(&mut state);
            state.clone()
        };
        self.bridge.publish(snapshot);
    }

    fn snapshot(&self) -> PlayerState {
        self.state.lock().unwrap().clone()
    }

    fn publish(&self) {
        self.bridge.publish(self.snapshot());
    }

    fn set_artwork(&self, artwork: Option<Artwork>) {
        self.state.lock().unwrap().artwork = artwork;
    }
}

// --- SystemMediaTransportControls -----------------------------------------

#[implement(SystemMediaTransportControls, ISystemMediaTransportControls2)]
pub struct MediaControls {
    display_updater: SystemMediaTransportControlsDisplayUpdater,
    event_handlers: Arc<EventHandlers>,
    property_token: AtomicI64,
    shared: SharedState,
}

impl MediaControls {
    pub fn new(_appwindow: HWND) -> Self {
        eprintln!("wine-smtc-mpris: created SystemMediaTransportControls instance");
        let event_handlers = Arc::new(EventHandlers {
            event_token: AtomicI64::new(1),
            button_handlers: Mutex::default(),
            position_handlers: Mutex::default(),
            caller: None,
        });
        let shared = SharedState {
            state: Arc::new(Mutex::new(PlayerState {
                is_enabled: true,
                ..PlayerState::default()
            })),
            bridge: Bridge::new(event_handlers.clone()),
        };
        let display_updater = DisplayUpdater {
            music: MusicDisplayPropertiesImpl {
                shared: shared.clone(),
            }
            .into(),
            shared: shared.clone(),
        }
        .into();

        Self {
            display_updater,
            event_handlers,
            property_token: AtomicI64::new(1),
            shared,
        }
    }
}

impl ISystemMediaTransportControls_Impl for MediaControls {
    fn PlaybackStatus(&self) -> windows_core::Result<MediaPlaybackStatus> {
        Ok(status_from_state(self.shared.snapshot().playback_status))
    }

    fn SetPlaybackStatus(&self, value: MediaPlaybackStatus) -> windows_core::Result<()> {
        self.shared
            .update(|state| state.playback_status = playback_state(value));
        Ok(())
    }

    fn DisplayUpdater(&self) -> windows_core::Result<SystemMediaTransportControlsDisplayUpdater> {
        Ok(self.display_updater.clone())
    }

    fn SoundLevel(&self) -> windows_core::Result<SoundLevel> {
        Ok(SoundLevel::Full)
    }

    fn IsEnabled(&self) -> windows_core::Result<bool> {
        Ok(self.shared.snapshot().is_enabled)
    }

    fn SetIsEnabled(&self, value: bool) -> windows_core::Result<()> {
        self.shared.update(|state| state.is_enabled = value);
        Ok(())
    }

    fn IsPlayEnabled(&self) -> windows_core::Result<bool> {
        Ok(self.shared.snapshot().can_play)
    }

    fn SetIsPlayEnabled(&self, value: bool) -> windows_core::Result<()> {
        self.shared.update(|state| state.can_play = value);
        Ok(())
    }

    fn IsStopEnabled(&self) -> windows_core::Result<bool> {
        Ok(self.shared.snapshot().can_stop)
    }

    fn SetIsStopEnabled(&self, value: bool) -> windows_core::Result<()> {
        self.shared.update(|state| state.can_stop = value);
        Ok(())
    }

    fn IsPauseEnabled(&self) -> windows_core::Result<bool> {
        Ok(self.shared.snapshot().can_pause)
    }

    fn SetIsPauseEnabled(&self, value: bool) -> windows_core::Result<()> {
        self.shared.update(|state| state.can_pause = value);
        Ok(())
    }

    fn IsRecordEnabled(&self) -> windows_core::Result<bool> {
        Ok(false)
    }

    fn SetIsRecordEnabled(&self, _value: bool) -> windows_core::Result<()> {
        Ok(())
    }

    fn IsFastForwardEnabled(&self) -> windows_core::Result<bool> {
        Ok(false)
    }

    fn SetIsFastForwardEnabled(&self, _value: bool) -> windows_core::Result<()> {
        Ok(())
    }

    fn IsRewindEnabled(&self) -> windows_core::Result<bool> {
        Ok(false)
    }

    fn SetIsRewindEnabled(&self, _value: bool) -> windows_core::Result<()> {
        Ok(())
    }

    fn IsPreviousEnabled(&self) -> windows_core::Result<bool> {
        Ok(self.shared.snapshot().can_previous)
    }

    fn SetIsPreviousEnabled(&self, value: bool) -> windows_core::Result<()> {
        self.shared.update(|state| state.can_previous = value);
        Ok(())
    }

    fn IsNextEnabled(&self) -> windows_core::Result<bool> {
        Ok(self.shared.snapshot().can_next)
    }

    fn SetIsNextEnabled(&self, value: bool) -> windows_core::Result<()> {
        self.shared.update(|state| state.can_next = value);
        Ok(())
    }

    fn IsChannelUpEnabled(&self) -> windows_core::Result<bool> {
        Ok(false)
    }

    fn SetIsChannelUpEnabled(&self, _value: bool) -> windows_core::Result<()> {
        Ok(())
    }

    fn IsChannelDownEnabled(&self) -> windows_core::Result<bool> {
        Ok(false)
    }

    fn SetIsChannelDownEnabled(&self, _value: bool) -> windows_core::Result<()> {
        Ok(())
    }

    fn ButtonPressed(
        &self,
        handler: Option<
            &Foundation::TypedEventHandler<
                SystemMediaTransportControls,
                SystemMediaTransportControlsButtonPressedEventArgs,
            >,
        >,
    ) -> windows_core::Result<EventRegistrationToken> {
        self.event_handlers.add_button_handler(handler)
    }

    fn RemoveButtonPressed(&self, token: &EventRegistrationToken) -> windows_core::Result<()> {
        self.event_handlers.remove_button_handler(token.Value);
        Ok(())
    }

    fn PropertyChanged(
        &self,
        _handler: Option<
            &Foundation::TypedEventHandler<
                SystemMediaTransportControls,
                windows::Media::SystemMediaTransportControlsPropertyChangedEventArgs,
            >,
        >,
    ) -> windows_core::Result<EventRegistrationToken> {
        Ok(EventRegistrationToken {
            Value: self.property_token.fetch_add(1, Ordering::Relaxed),
        })
    }

    fn RemovePropertyChanged(&self, _token: &EventRegistrationToken) -> windows_core::Result<()> {
        Ok(())
    }
}

impl ISystemMediaTransportControls2_Impl for MediaControls {
    fn AutoRepeatMode(&self) -> windows_core::Result<MediaPlaybackAutoRepeatMode> {
        Ok(MediaPlaybackAutoRepeatMode::None)
    }

    fn SetAutoRepeatMode(&self, _value: MediaPlaybackAutoRepeatMode) -> windows_core::Result<()> {
        Ok(())
    }

    fn ShuffleEnabled(&self) -> windows_core::Result<bool> {
        Ok(false)
    }

    fn SetShuffleEnabled(&self, _value: bool) -> windows_core::Result<()> {
        Ok(())
    }

    fn PlaybackRate(&self) -> windows_core::Result<f64> {
        Ok(1.0)
    }

    fn SetPlaybackRate(&self, _value: f64) -> windows_core::Result<()> {
        Ok(())
    }

    fn UpdateTimelineProperties(
        &self,
        timelineproperties: Option<&SystemMediaTransportControlsTimelineProperties>,
    ) -> windows_core::Result<()> {
        let Some(timelineproperties) = timelineproperties else {
            return Ok(());
        };

        let start = timelineproperties.StartTime()?.Duration;
        let end = timelineproperties.EndTime()?.Duration;
        let position = timelineproperties.Position()?.Duration;
        let duration_ticks = end.saturating_sub(start).max(0);
        let duration_us = duration_ticks / 10;
        let position_us = position.saturating_sub(start).clamp(0, duration_ticks) / 10;

        self.shared.update(|state| {
            state.position_us = position_us;
            state.duration_us = duration_us;
        });
        debug!("wine-smtc-mpris timeline: {position_us}/{duration_us} us");
        Ok(())
    }

    fn PlaybackPositionChangeRequested(
        &self,
        handler: Option<
            &Foundation::TypedEventHandler<
                SystemMediaTransportControls,
                PlaybackPositionChangeRequestedEventArgs,
            >,
        >,
    ) -> windows_core::Result<EventRegistrationToken> {
        let token = self.event_handlers.add_position_handler(handler)?;
        self.shared.update(|state| state.can_seek = true);
        Ok(token)
    }

    fn RemovePlaybackPositionChangeRequested(
        &self,
        token: &EventRegistrationToken,
    ) -> windows_core::Result<()> {
        let has_handlers = self.event_handlers.remove_position_handler(token.Value);
        self.shared.update(|state| state.can_seek = has_handlers);
        Ok(())
    }

    fn PlaybackRateChangeRequested(
        &self,
        _handler: Option<
            &Foundation::TypedEventHandler<
                SystemMediaTransportControls,
                PlaybackRateChangeRequestedEventArgs,
            >,
        >,
    ) -> windows_core::Result<EventRegistrationToken> {
        Ok(EventRegistrationToken {
            Value: self.property_token.fetch_add(1, Ordering::Relaxed),
        })
    }

    fn RemovePlaybackRateChangeRequested(
        &self,
        _token: &EventRegistrationToken,
    ) -> windows_core::Result<()> {
        Ok(())
    }

    fn ShuffleEnabledChangeRequested(
        &self,
        _handler: Option<
            &Foundation::TypedEventHandler<
                SystemMediaTransportControls,
                ShuffleEnabledChangeRequestedEventArgs,
            >,
        >,
    ) -> windows_core::Result<EventRegistrationToken> {
        Ok(EventRegistrationToken {
            Value: self.property_token.fetch_add(1, Ordering::Relaxed),
        })
    }

    fn RemoveShuffleEnabledChangeRequested(
        &self,
        _token: &EventRegistrationToken,
    ) -> windows_core::Result<()> {
        Ok(())
    }

    fn AutoRepeatModeChangeRequested(
        &self,
        _handler: Option<
            &Foundation::TypedEventHandler<
                SystemMediaTransportControls,
                AutoRepeatModeChangeRequestedEventArgs,
            >,
        >,
    ) -> windows_core::Result<EventRegistrationToken> {
        Ok(EventRegistrationToken {
            Value: self.property_token.fetch_add(1, Ordering::Relaxed),
        })
    }

    fn RemoveAutoRepeatModeChangeRequested(
        &self,
        _token: &EventRegistrationToken,
    ) -> windows_core::Result<()> {
        Ok(())
    }
}

// --- Display properties ---------------------------------------------------

#[implement(MusicDisplayProperties, IMusicDisplayProperties2)]
pub struct MusicDisplayPropertiesImpl {
    shared: SharedState,
}

impl IMusicDisplayProperties_Impl for MusicDisplayPropertiesImpl {
    fn Title(&self) -> windows_core::Result<windows_core::HSTRING> {
        Ok(self.shared.snapshot().title.into())
    }

    fn SetTitle(&self, value: &windows_core::HSTRING) -> windows_core::Result<()> {
        debug!("wine-smtc-mpris title: {value}");
        self.shared.update(|state| state.title = value.to_string());
        Ok(())
    }

    fn AlbumArtist(&self) -> windows_core::Result<windows_core::HSTRING> {
        Ok(self.shared.snapshot().album_artist.into())
    }

    fn SetAlbumArtist(&self, value: &windows_core::HSTRING) -> windows_core::Result<()> {
        self.shared
            .update(|state| state.album_artist = value.to_string());
        Ok(())
    }

    fn Artist(&self) -> windows_core::Result<windows_core::HSTRING> {
        Ok(self.shared.snapshot().artist.into())
    }

    fn SetArtist(&self, value: &windows_core::HSTRING) -> windows_core::Result<()> {
        self.shared.update(|state| state.artist = value.to_string());
        Ok(())
    }
}

impl IMusicDisplayProperties2_Impl for MusicDisplayPropertiesImpl {
    fn AlbumTitle(&self) -> windows_core::Result<windows_core::HSTRING> {
        Ok(self.shared.snapshot().album_title.into())
    }

    fn SetAlbumTitle(&self, value: &windows_core::HSTRING) -> windows_core::Result<()> {
        debug!("wine-smtc-mpris album title: {value}");
        self.shared
            .update(|state| state.album_title = value.to_string());
        Ok(())
    }

    fn TrackNumber(&self) -> windows_core::Result<u32> {
        Ok(self.shared.snapshot().track_number)
    }

    fn SetTrackNumber(&self, value: u32) -> windows_core::Result<()> {
        debug!("wine-smtc-mpris track number: {value}");
        self.shared.update(|state| state.track_number = value);
        Ok(())
    }
}

// --- Display updater ------------------------------------------------------

#[implement(SystemMediaTransportControlsDisplayUpdater)]
pub struct DisplayUpdater {
    music: MusicDisplayProperties,
    shared: SharedState,
}

impl ISystemMediaTransportControlsDisplayUpdater_Impl for DisplayUpdater {
    fn Type(&self) -> windows_core::Result<MediaPlaybackType> {
        Ok(MediaPlaybackType::Music)
    }

    fn SetType(&self, _value: MediaPlaybackType) -> windows_core::Result<()> {
        Ok(())
    }

    fn AppMediaId(&self) -> windows_core::Result<windows_core::HSTRING> {
        Ok(windows_core::HSTRING::new())
    }

    fn SetAppMediaId(&self, _value: &windows_core::HSTRING) -> windows_core::Result<()> {
        Ok(())
    }

    fn Thumbnail(
        &self,
    ) -> windows_core::Result<windows::Storage::Streams::RandomAccessStreamReference> {
        Err(windows_core::Error::from(E_NOTIMPL))
    }

    fn SetThumbnail(
        &self,
        value: Option<&windows::Storage::Streams::RandomAccessStreamReference>,
    ) -> windows_core::Result<()> {
        let artwork = value.and_then(artwork_from_stream_reference);
        if artwork_diagnostics_enabled() {
            eprintln!(
                "wine-smtc-mpris: SetThumbnail received {}",
                if artwork.is_some() {
                    "artwork"
                } else {
                    "no artwork"
                }
            );
        }
        self.shared.set_artwork(artwork);
        Ok(())
    }

    fn MusicProperties(&self) -> windows_core::Result<MusicDisplayProperties> {
        Ok(self.music.clone())
    }

    fn VideoProperties(&self) -> windows_core::Result<windows::Media::VideoDisplayProperties> {
        Err(windows_core::Error::from(E_NOTIMPL))
    }

    fn ImageProperties(&self) -> windows_core::Result<windows::Media::ImageDisplayProperties> {
        Err(windows_core::Error::from(E_NOTIMPL))
    }

    fn CopyFromFileAsync(
        &self,
        _type: MediaPlaybackType,
        source: Option<&windows::Storage::StorageFile>,
    ) -> windows_core::Result<windows::Foundation::IAsyncOperation<bool>> {
        self.shared
            .set_artwork(source.and_then(artwork_from_storage_file));
        Ok(completed_bool_operation())
    }

    fn ClearAll(&self) -> windows_core::Result<()> {
        self.shared.update(|state| {
            state.title.clear();
            state.artist.clear();
            state.album_artist.clear();
            state.album_title.clear();
            state.track_number = 0;
            state.position_us = 0;
            state.duration_us = 0;
            state.artwork = None;
        });
        Ok(())
    }

    fn Update(&self) -> windows_core::Result<()> {
        self.shared.publish();
        Ok(())
    }
}

// --- Enum conversion ------------------------------------------------------

fn playback_state(status: MediaPlaybackStatus) -> PlaybackState {
    match status {
        MediaPlaybackStatus::Playing => PlaybackState::Playing,
        MediaPlaybackStatus::Paused => PlaybackState::Paused,
        _ => PlaybackState::Stopped,
    }
}

fn status_from_state(state: PlaybackState) -> MediaPlaybackStatus {
    match state {
        PlaybackState::Playing => MediaPlaybackStatus::Playing,
        PlaybackState::Paused => MediaPlaybackStatus::Paused,
        PlaybackState::Stopped => MediaPlaybackStatus::Stopped,
    }
}
