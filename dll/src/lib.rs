#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
use std::sync::OnceLock;

use log::{info, warn};
use windows::{core::*, Win32::Foundation::*, Win32::System::WinRT::*};

pub mod bindings;
pub mod bridge;
pub mod controls;
mod factory;
mod standard;
mod storage;
mod timeline;

static LOG_INIT: OnceLock<()> = OnceLock::new();

fn init_log() {
    LOG_INIT.get_or_init(|| {
        tracing_subscriber::fmt::init();
    });
}

struct SyncFactory(IActivationFactory);
unsafe impl Send for SyncFactory {}
unsafe impl Sync for SyncFactory {}

static FACTORY: OnceLock<SyncFactory> = OnceLock::new();
static STORAGE_FACTORY: OnceLock<SyncFactory> = OnceLock::new();
static STREAM_REFERENCE_FACTORY: OnceLock<SyncFactory> = OnceLock::new();
static TIMELINE_FACTORY: OnceLock<SyncFactory> = OnceLock::new();

#[no_mangle]
extern "system" fn DllGetActivationFactory(
    name: std::mem::ManuallyDrop<HSTRING>,
    result: *mut *mut std::ffi::c_void,
) -> HRESULT {
    init_log();
    if result.is_null() {
        return E_POINTER;
    }

    let mut factory: Option<IActivationFactory> = None;

    if *name == "Windows.Media.SystemMediaTransportControls" {
        eprintln!("wine-smtc-mpris: activating SystemMediaTransportControls");
        info!("Returning factory SystemMediaTransportControls");
        factory = Some(
            FACTORY
                .get_or_init(|| SyncFactory(factory::ActivationFactory::default().into()))
                .0
                .clone(),
        );
    } else if *name == "Windows.Media.SystemMediaTransportControlsTimelineProperties" {
        info!("Returning factory SystemMediaTransportControlsTimelineProperties");
        factory = Some(
            TIMELINE_FACTORY
                .get_or_init(|| SyncFactory(factory::TimelineActivationFactory.into()))
                .0
                .clone(),
        );
    } else if *name == "Windows.Storage.StorageFile" {
        eprintln!("wine-smtc-mpris: activating StorageFile compatibility shim");
        factory = Some(
            STORAGE_FACTORY
                .get_or_init(|| SyncFactory(factory::StorageActivationFactory.into()))
                .0
                .clone(),
        );
    } else if *name == "Windows.Storage.Streams.RandomAccessStreamReference" {
        factory = Some(
            STREAM_REFERENCE_FACTORY
                .get_or_init(|| SyncFactory(factory::StreamReferenceActivationFactory.into()))
                .0
                .clone(),
        );
    } else {
        warn!("No factory for {}", *name);
    }

    // Dereferencing `result` is safe because we've validated that the pointer is not null and
    // transmuting `factory` is safe because `DllGetActivationFactory` is expected to return an
    // `IActivationFactory` pointer and that's what `factory` contains.
    unsafe {
        if let Some(factory) = factory {
            *result = std::mem::transmute::<
                windows::Win32::System::WinRT::IActivationFactory,
                *mut std::ffi::c_void,
            >(factory);
            S_OK
        } else {
            *result = std::ptr::null_mut();
            CLASS_E_CLASSNOTAVAILABLE
        }
    }
}

#[no_mangle]
pub extern "system" fn DllGetClassObject(
    _rclsid: *const GUID,
    _riid: *const GUID,
    _result: *mut *mut std::ffi::c_void,
) -> HRESULT {
    init_log();
    warn!("DllGetClassObject not implemented");
    CLASS_E_CLASSNOTAVAILABLE
}
