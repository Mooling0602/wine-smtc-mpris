use std::collections::HashMap;

use log::info;
use windows::{
    core::*,
    Win32::{Foundation::*, System::WinRT::*},
};

use crate::controls::MediaControls;

use super::{
    bindings::Media::SystemMediaTransportControls,
    standard::{
        ISystemMediaTransportControlsStaticsShim, ISystemMediaTransportControlsStaticsShim_Impl,
    },
    storage::{
        completed_storage_file_operation, IRandomAccessStreamReferenceStaticsPlaceholder,
        IRandomAccessStreamReferenceStaticsPlaceholder_Impl, IStorageFileStaticsPlaceholder,
        IStorageFileStaticsPlaceholder_Impl,
    },
    timeline::TimelinePropertiesImpl,
};

#[derive(Default)]
#[implement(
    IActivationFactory,
    ISystemMediaTransportControlsInterop,
    ISystemMediaTransportControlsStaticsShim
)]
pub struct ActivationFactory {
    controls: std::sync::Mutex<HashMap<isize, SystemMediaTransportControls>>,
}

impl ActivationFactory {
    fn controls_for(&self, appwindow: HWND) -> SystemMediaTransportControls {
        self.controls
            .lock()
            .unwrap()
            .entry(appwindow.0)
            .or_insert_with(|| MediaControls::new(appwindow).into())
            .clone()
    }
}

impl IActivationFactory_Impl for ActivationFactory {
    fn ActivateInstance(&self) -> Result<IInspectable> {
        eprintln!("ActivateInstance not implemented!");
        Err(E_NOTIMPL.into())
    }
}

impl ISystemMediaTransportControlsInterop_Impl for ActivationFactory {
    // Required method
    fn GetForWindow(
        &self,
        appwindow: HWND,
        riid: *const GUID,
        mediatransportcontrol: *mut *mut std::ffi::c_void,
    ) -> Result<()> {
        info!("GetForWindow hwnd:{appwindow:?}, riid:{:?}", riid);
        if riid.is_null() || mediatransportcontrol.is_null() {
            return Err(E_POINTER.into());
        }
        let result = self.controls_for(appwindow);

        unsafe { result.query(riid, mediatransportcontrol).ok() }
    }
}

impl ISystemMediaTransportControlsStaticsShim_Impl for ActivationFactory {
    fn GetForCurrentView(&self) -> Result<SystemMediaTransportControls> {
        info!("GetForCurrentView");
        Ok(self.controls_for(HWND(0)))
    }
}

#[derive(Default)]
#[implement(IActivationFactory)]
pub struct TimelineActivationFactory;

impl IActivationFactory_Impl for TimelineActivationFactory {
    fn ActivateInstance(&self) -> Result<IInspectable> {
        TimelinePropertiesImpl::create().cast()
    }
}

#[derive(Default)]
#[implement(IActivationFactory, IStorageFileStaticsPlaceholder)]
pub struct StorageActivationFactory;

impl IActivationFactory_Impl for StorageActivationFactory {
    fn ActivateInstance(&self) -> Result<IInspectable> {
        Err(E_NOTIMPL.into())
    }
}

impl IStorageFileStaticsPlaceholder_Impl for StorageActivationFactory {
    fn GetFileFromPathAsync(
        &self,
        path: &HSTRING,
    ) -> Result<windows::Foundation::IAsyncOperation<windows::Storage::StorageFile>> {
        Ok(completed_storage_file_operation(path.to_string()))
    }
}

#[derive(Default)]
#[implement(IActivationFactory, IRandomAccessStreamReferenceStaticsPlaceholder)]
pub struct StreamReferenceActivationFactory;

impl IActivationFactory_Impl for StreamReferenceActivationFactory {
    fn ActivateInstance(&self) -> Result<IInspectable> {
        Err(E_NOTIMPL.into())
    }
}

impl IRandomAccessStreamReferenceStaticsPlaceholder_Impl for StreamReferenceActivationFactory {
    fn CreateFromFile(
        &self,
        source: *mut core::ffi::c_void,
    ) -> Result<windows::Storage::Streams::RandomAccessStreamReference> {
        Ok(super::storage::stream_reference_from_file(source))
    }

    fn CreateFromUri(
        &self,
        source: *mut core::ffi::c_void,
    ) -> Result<windows::Storage::Streams::RandomAccessStreamReference> {
        Ok(super::storage::stream_reference_from_uri(source))
    }

    fn CreatePlaceholder(&self) -> Result<windows::Storage::Streams::RandomAccessStreamReference> {
        Ok(super::storage::placeholder_stream_reference(None))
    }
}
