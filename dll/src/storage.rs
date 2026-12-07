use std::{
    cell::RefCell,
    collections::HashMap,
    fs,
    path::PathBuf,
    rc::Rc,
    sync::{Mutex, OnceLock},
};

use base64::{engine::general_purpose::STANDARD, Engine as _};
use log::warn;
use protocol::{Artwork, MAX_ARTWORK_BYTES};
use windows::{
    core::{implement, Interface},
    Foundation::Uri,
    Foundation::{
        AsyncOperationCompletedHandler, AsyncStatus, IAsyncInfo, IAsyncInfo_Impl, IAsyncOperation,
        IAsyncOperation_Impl,
    },
    Storage::{StorageFile, Streams::RandomAccessStreamReference},
    Win32::Foundation::{E_NOTIMPL, S_OK},
};

// --- Cross-module handoff -------------------------------------------------
//
// Wine loads windows.media.mediacontrol.dll and windows.storage.dll as
// separate modules, so state cannot travel through a shared Rust static. The
// map below covers the common case; the JSON file covers the cross-module
// case, keyed by the COM identity of the object the application passes back.

static STORAGE_FILE_PATHS: OnceLock<Mutex<HashMap<usize, String>>> = OnceLock::new();
static STREAM_REFERENCE_ARTWORK: OnceLock<Mutex<HashMap<usize, Artwork>>> = OnceLock::new();

fn storage_file_paths() -> &'static Mutex<HashMap<usize, String>> {
    STORAGE_FILE_PATHS.get_or_init(|| Mutex::new(HashMap::new()))
}

fn stream_reference_artwork() -> &'static Mutex<HashMap<usize, Artwork>> {
    STREAM_REFERENCE_ARTWORK.get_or_init(|| Mutex::new(HashMap::new()))
}

fn take_path(paths: &Mutex<HashMap<usize, String>>, raw: *mut core::ffi::c_void) -> Option<String> {
    paths.lock().unwrap().remove(&(raw as usize))
}

fn take_artwork(
    artwork: &Mutex<HashMap<usize, Artwork>>,
    raw: *mut core::ffi::c_void,
) -> Option<Artwork> {
    artwork.lock().unwrap().remove(&(raw as usize))
}

fn handoff_path(kind: &str, raw: *mut core::ffi::c_void) -> PathBuf {
    std::env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("wine-smtc-mpris-handoff")
        .join(format!(
            "{}-{}-{:#x}.json",
            kind,
            std::process::id(),
            raw as usize
        ))
}

fn write_handoff(kind: &str, raw: *mut core::ffi::c_void, value: &[u8]) {
    let path = handoff_path(kind, raw);
    let Some(directory) = path.parent() else {
        return;
    };
    if let Err(error) = fs::create_dir_all(directory).and_then(|_| fs::write(&path, value)) {
        warn!("wine-smtc-mpris cannot write {kind} handoff {path:?}: {error}");
    }
}

fn take_handoff(kind: &str, raw: *mut core::ffi::c_void) -> Option<Vec<u8>> {
    let path = handoff_path(kind, raw);
    let value = fs::read(&path).ok()?;
    let _ = fs::remove_file(path);
    Some(value)
}

fn write_artwork_handoff(raw: *mut core::ffi::c_void, artwork: &Artwork) {
    match serde_json::to_vec(artwork) {
        Ok(value) => write_handoff("artwork", raw, &value),
        Err(error) => warn!("wine-smtc-mpris cannot serialize artwork handoff: {error}"),
    }
}

fn take_artwork_handoff(raw: *mut core::ffi::c_void) -> Option<Artwork> {
    let value = take_handoff("artwork", raw)?;
    match serde_json::from_slice(&value) {
        Ok(artwork) => Some(artwork),
        Err(error) => {
            warn!("wine-smtc-mpris cannot read artwork handoff: {error}");
            None
        }
    }
}

fn read_artwork(path: String) -> Option<Artwork> {
    let bytes = match fs::read(&path) {
        Ok(bytes) => bytes,
        Err(error) => {
            warn!("wine-smtc-mpris cannot read artwork {path:?}: {error}");
            return None;
        }
    };

    if bytes.is_empty() || bytes.len() > MAX_ARTWORK_BYTES {
        warn!(
            "wine-smtc-mpris ignored artwork {path:?}: {} bytes",
            bytes.len()
        );
        return None;
    }

    Some(Artwork::Data {
        data: STANDARD.encode(bytes),
    })
}

fn artwork_from_uri(url: String) -> Option<Artwork> {
    if url.starts_with("https://") || url.starts_with("http://") {
        Some(Artwork::Url { url })
    } else {
        warn!("wine-smtc-mpris ignored unsupported artwork URI {url:?}");
        None
    }
}

pub(crate) fn artwork_from_storage_file(source: &StorageFile) -> Option<Artwork> {
    let path = take_path(storage_file_paths(), source.as_raw()).or_else(|| {
        take_handoff("file", source.as_raw()).and_then(|value| String::from_utf8(value).ok())
    });
    path.and_then(read_artwork)
}

pub(crate) fn artwork_from_stream_reference(
    source: &RandomAccessStreamReference,
) -> Option<Artwork> {
    let artwork = take_artwork(stream_reference_artwork(), source.as_raw())
        .or_else(|| take_artwork_handoff(source.as_raw()));
    if artwork_diagnostics_enabled() {
        eprintln!(
            "wine-smtc-mpris: SetThumbnail stream {:#x}: {}",
            source.as_raw() as usize,
            if artwork.is_some() {
                "matched"
            } else {
                "missing"
            }
        );
    }
    artwork
}

pub(crate) fn artwork_diagnostics_enabled() -> bool {
    std::env::var_os("WINE_SMTC_MPRIS_DEBUG").is_some()
}

// --- StorageFile placeholder ---------------------------------------------

windows_core::imp::com_interface!(
    IStorageFilePlaceholder,
    IStorageFilePlaceholder_Vtbl,
    0xfa3f6186_4214_428c_a64c_14c9ac7315ea
);

#[repr(C)]
pub struct IStorageFilePlaceholder_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}

pub trait IStorageFilePlaceholder_Impl: Sized {}

impl windows_core::RuntimeName for IStorageFilePlaceholder {
    const NAME: &'static str = "Windows.Storage.IStorageFile";
}

impl IStorageFilePlaceholder_Vtbl {
    pub const fn new<
        Identity: windows_core::IUnknownImpl<Impl = Impl>,
        Impl: IStorageFilePlaceholder_Impl,
        const OFFSET: isize,
    >() -> Self {
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, IStorageFilePlaceholder, OFFSET>(
            ),
        }
    }

    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<IStorageFilePlaceholder as windows_core::Interface>::IID
    }
}

#[implement(IStorageFilePlaceholder)]
struct PlaceholderStorageFile;

impl IStorageFilePlaceholder_Impl for PlaceholderStorageFile {}

fn placeholder_storage_file(path: String) -> StorageFile {
    let placeholder: IStorageFilePlaceholder = PlaceholderStorageFile.into();
    write_handoff("file", placeholder.as_raw(), path.as_bytes());
    storage_file_paths()
        .lock()
        .unwrap()
        .insert(placeholder.as_raw() as usize, path);
    // StorageFile's default interface is IStorageFile. The display updater uses
    // the interface pointer to retrieve the source path from the local map.
    unsafe { StorageFile::from_raw(placeholder.into_raw()) }
}

// --- Completed async operations ------------------------------------------

struct StorageFileOperationState {
    operation: RefCell<Option<IAsyncOperation<StorageFile>>>,
    handler: RefCell<Option<AsyncOperationCompletedHandler<StorageFile>>>,
    result: StorageFile,
}

#[implement(IAsyncOperation<StorageFile>, IAsyncInfo)]
struct CompletedStorageFileOperation {
    state: Rc<StorageFileOperationState>,
}

impl IAsyncInfo_Impl for CompletedStorageFileOperation {
    fn Id(&self) -> windows_core::Result<u32> {
        Ok(1)
    }

    fn Status(&self) -> windows_core::Result<AsyncStatus> {
        Ok(AsyncStatus::Completed)
    }

    fn ErrorCode(&self) -> windows_core::Result<windows_core::HRESULT> {
        Ok(S_OK)
    }

    fn Cancel(&self) -> windows_core::Result<()> {
        Ok(())
    }

    fn Close(&self) -> windows_core::Result<()> {
        Ok(())
    }
}

impl IAsyncOperation_Impl<StorageFile> for CompletedStorageFileOperation {
    fn SetCompleted(
        &self,
        handler: Option<&AsyncOperationCompletedHandler<StorageFile>>,
    ) -> windows_core::Result<()> {
        let Some(handler) = handler else {
            return Ok(());
        };
        *self.state.handler.borrow_mut() = Some(handler.clone());
        if let Some(operation) = self.state.operation.borrow_mut().take() {
            handler.Invoke(Some(&operation), AsyncStatus::Completed)?;
        }
        Ok(())
    }

    fn Completed(&self) -> windows_core::Result<AsyncOperationCompletedHandler<StorageFile>> {
        self.state
            .handler
            .borrow()
            .clone()
            .ok_or_else(|| E_NOTIMPL.into())
    }

    fn GetResults(&self) -> windows_core::Result<StorageFile> {
        Ok(self.state.result.clone())
    }
}

pub fn completed_storage_file_operation(path: String) -> IAsyncOperation<StorageFile> {
    let state = Rc::new(StorageFileOperationState {
        operation: RefCell::new(None),
        handler: RefCell::new(None),
        result: placeholder_storage_file(path),
    });
    let operation: IAsyncOperation<StorageFile> = CompletedStorageFileOperation {
        state: state.clone(),
    }
    .into();
    *state.operation.borrow_mut() = Some(operation.clone());
    operation
}

#[derive(Default)]
struct BoolOperationState {
    operation: RefCell<Option<IAsyncOperation<bool>>>,
    handler: RefCell<Option<AsyncOperationCompletedHandler<bool>>>,
}

#[implement(IAsyncOperation<bool>, IAsyncInfo)]
struct CompletedBoolOperation {
    state: Rc<BoolOperationState>,
}

impl IAsyncInfo_Impl for CompletedBoolOperation {
    fn Id(&self) -> windows_core::Result<u32> {
        Ok(2)
    }

    fn Status(&self) -> windows_core::Result<AsyncStatus> {
        Ok(AsyncStatus::Completed)
    }

    fn ErrorCode(&self) -> windows_core::Result<windows_core::HRESULT> {
        Ok(S_OK)
    }

    fn Cancel(&self) -> windows_core::Result<()> {
        Ok(())
    }

    fn Close(&self) -> windows_core::Result<()> {
        Ok(())
    }
}

impl IAsyncOperation_Impl<bool> for CompletedBoolOperation {
    fn SetCompleted(
        &self,
        handler: Option<&AsyncOperationCompletedHandler<bool>>,
    ) -> windows_core::Result<()> {
        let Some(handler) = handler else {
            return Ok(());
        };
        *self.state.handler.borrow_mut() = Some(handler.clone());
        if let Some(operation) = self.state.operation.borrow_mut().take() {
            handler.Invoke(Some(&operation), AsyncStatus::Completed)?;
        }
        Ok(())
    }

    fn Completed(&self) -> windows_core::Result<AsyncOperationCompletedHandler<bool>> {
        self.state
            .handler
            .borrow()
            .clone()
            .ok_or_else(|| E_NOTIMPL.into())
    }

    fn GetResults(&self) -> windows_core::Result<bool> {
        let _ = self.state.operation.borrow_mut().take();
        Ok(true)
    }
}

pub fn completed_bool_operation() -> IAsyncOperation<bool> {
    let state = Rc::new(BoolOperationState::default());
    let operation: IAsyncOperation<bool> = CompletedBoolOperation {
        state: state.clone(),
    }
    .into();
    *state.operation.borrow_mut() = Some(operation.clone());
    operation
}

// --- RandomAccessStreamReference placeholder -----------------------------

windows_core::imp::com_interface!(
    IRandomAccessStreamReferencePlaceholder,
    IRandomAccessStreamReferencePlaceholder_Vtbl,
    0x33ee3134_1dd6_4e3a_8067_d1c162e8642b
);

#[repr(C)]
pub struct IRandomAccessStreamReferencePlaceholder_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub OpenReadAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}

pub trait IRandomAccessStreamReferencePlaceholder_Impl: Sized {}

impl windows_core::RuntimeName for IRandomAccessStreamReferencePlaceholder {
    const NAME: &'static str = "Windows.Storage.Streams.IRandomAccessStreamReference";
}

impl IRandomAccessStreamReferencePlaceholder_Vtbl {
    pub const fn new<
        Identity: windows_core::IUnknownImpl<Impl = Impl>,
        Impl: IRandomAccessStreamReferencePlaceholder_Impl,
        const OFFSET: isize,
    >() -> Self {
        unsafe extern "system" fn OpenReadAsync(
            _this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            if !result__.is_null() {
                core::ptr::write(result__, core::ptr::null_mut());
            }
            E_NOTIMPL
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<
                Identity,
                IRandomAccessStreamReferencePlaceholder,
                OFFSET,
            >(),
            OpenReadAsync,
        }
    }

    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<IRandomAccessStreamReferencePlaceholder as windows_core::Interface>::IID
    }
}

#[implement(IRandomAccessStreamReferencePlaceholder)]
struct PlaceholderRandomAccessStreamReference;

impl IRandomAccessStreamReferencePlaceholder_Impl for PlaceholderRandomAccessStreamReference {}

pub(crate) fn placeholder_stream_reference(
    artwork: Option<Artwork>,
) -> RandomAccessStreamReference {
    let placeholder: IRandomAccessStreamReferencePlaceholder =
        PlaceholderRandomAccessStreamReference.into();
    let raw = placeholder.as_raw();
    if let Some(artwork) = artwork {
        write_artwork_handoff(raw, &artwork);
        stream_reference_artwork()
            .lock()
            .unwrap()
            .insert(raw as usize, artwork);
        if artwork_diagnostics_enabled() {
            eprintln!(
                "wine-smtc-mpris: created artwork stream {:#x}",
                raw as usize
            );
        }
    } else if artwork_diagnostics_enabled() {
        eprintln!(
            "wine-smtc-mpris: created stream without artwork {:#x}",
            raw as usize
        );
    }
    // The application only passes this object back to SetThumbnail. Its source
    // path is associated with the COM identity above and read at that point.
    unsafe { RandomAccessStreamReference::from_raw(placeholder.into_raw()) }
}

pub(crate) fn stream_reference_from_file(
    source: *mut core::ffi::c_void,
) -> RandomAccessStreamReference {
    placeholder_stream_reference(take_path(storage_file_paths(), source).and_then(read_artwork))
}

pub(crate) fn stream_reference_from_uri(
    source: *mut core::ffi::c_void,
) -> RandomAccessStreamReference {
    let uri = unsafe { windows_core::from_raw_borrowed::<Uri>(&source) }.cloned();
    let artwork = uri
        .and_then(|uri| uri.AbsoluteUri().ok())
        .map(|uri| uri.to_string())
        .and_then(artwork_from_uri);
    if artwork_diagnostics_enabled() {
        match artwork.as_ref() {
            Some(Artwork::Url { url }) => {
                eprintln!("wine-smtc-mpris: CreateFromUri accepted {url}");
            }
            _ => eprintln!("wine-smtc-mpris: CreateFromUri did not yield an artwork URL"),
        }
    }
    placeholder_stream_reference(artwork)
}

// --- RandomAccessStreamReference statics ---------------------------------

windows_core::imp::com_interface!(
    IRandomAccessStreamReferenceStaticsPlaceholder,
    IRandomAccessStreamReferenceStaticsPlaceholder_Vtbl,
    0x857309dc_3fbf_4e7d_986f_ef3b1a07a964
);

#[repr(C)]
pub struct IRandomAccessStreamReferenceStaticsPlaceholder_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CreateFromFile: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateFromUri: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateFromStream: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}

pub trait IRandomAccessStreamReferenceStaticsPlaceholder_Impl: Sized {
    fn CreateFromFile(
        &self,
        source: *mut core::ffi::c_void,
    ) -> windows_core::Result<RandomAccessStreamReference>;
    fn CreateFromUri(
        &self,
        source: *mut core::ffi::c_void,
    ) -> windows_core::Result<RandomAccessStreamReference>;
    fn CreatePlaceholder(&self) -> windows_core::Result<RandomAccessStreamReference>;
}

impl windows_core::RuntimeName for IRandomAccessStreamReferenceStaticsPlaceholder {
    const NAME: &'static str = "Windows.Storage.Streams.IRandomAccessStreamReferenceStatics";
}

impl IRandomAccessStreamReferenceStaticsPlaceholder_Vtbl {
    pub const fn new<
        Identity: windows_core::IUnknownImpl<Impl = Impl>,
        Impl: IRandomAccessStreamReferenceStaticsPlaceholder_Impl,
        const OFFSET: isize,
    >() -> Self {
        unsafe extern "system" fn create_from_file<
            Identity: windows_core::IUnknownImpl<Impl = Impl>,
            Impl: IRandomAccessStreamReferenceStaticsPlaceholder_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            source: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            let this = (this as *const *const ()).offset(OFFSET) as *const Identity;
            match (*this).get_impl().CreateFromFile(source) {
                Ok(reference) => {
                    core::ptr::write(result__, core::mem::transmute_copy(&reference));
                    core::mem::forget(reference);
                    windows_core::HRESULT(0)
                }
                Err(error) => error.into(),
            }
        }
        unsafe extern "system" fn create_placeholder<
            Identity: windows_core::IUnknownImpl<Impl = Impl>,
            Impl: IRandomAccessStreamReferenceStaticsPlaceholder_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            _source: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            let this = (this as *const *const ()).offset(OFFSET) as *const Identity;
            match (*this).get_impl().CreatePlaceholder() {
                Ok(reference) => {
                    core::ptr::write(result__, core::mem::transmute_copy(&reference));
                    core::mem::forget(reference);
                    windows_core::HRESULT(0)
                }
                Err(error) => error.into(),
            }
        }
        unsafe extern "system" fn create_from_uri<
            Identity: windows_core::IUnknownImpl<Impl = Impl>,
            Impl: IRandomAccessStreamReferenceStaticsPlaceholder_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            source: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            let this = (this as *const *const ()).offset(OFFSET) as *const Identity;
            match (*this).get_impl().CreateFromUri(source) {
                Ok(reference) => {
                    core::ptr::write(result__, core::mem::transmute_copy(&reference));
                    core::mem::forget(reference);
                    windows_core::HRESULT(0)
                }
                Err(error) => error.into(),
            }
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<
                Identity,
                IRandomAccessStreamReferenceStaticsPlaceholder,
                OFFSET,
            >(),
            CreateFromFile: create_from_file::<Identity, Impl, OFFSET>,
            CreateFromUri: create_from_uri::<Identity, Impl, OFFSET>,
            CreateFromStream: create_placeholder::<Identity, Impl, OFFSET>,
        }
    }

    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<IRandomAccessStreamReferenceStaticsPlaceholder as windows_core::Interface>::IID
    }
}

// --- StorageFile statics -------------------------------------------------

windows_core::imp::com_interface!(
    IStorageFileStaticsPlaceholder,
    IStorageFileStaticsPlaceholder_Vtbl,
    0x5984c710_daf2_43c8_8bb4_a4d3eacfd03f
);

#[repr(C)]
pub struct IStorageFileStaticsPlaceholder_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub GetFileFromPathAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        std::mem::MaybeUninit<windows_core::HSTRING>,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetFileFromApplicationUriAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateStreamedFileAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        std::mem::MaybeUninit<windows_core::HSTRING>,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ReplaceWithStreamedFileAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateStreamedFileFromUriAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        std::mem::MaybeUninit<windows_core::HSTRING>,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ReplaceWithStreamedFileFromUriAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    )
        -> windows_core::HRESULT,
}

pub trait IStorageFileStaticsPlaceholder_Impl: Sized {
    fn GetFileFromPathAsync(
        &self,
        path: &windows_core::HSTRING,
    ) -> windows_core::Result<IAsyncOperation<StorageFile>>;
}

impl windows_core::RuntimeName for IStorageFileStaticsPlaceholder {
    const NAME: &'static str = "Windows.Storage.IStorageFileStatics";
}

impl IStorageFileStaticsPlaceholder_Vtbl {
    pub const fn new<
        Identity: windows_core::IUnknownImpl<Impl = Impl>,
        Impl: IStorageFileStaticsPlaceholder_Impl,
        const OFFSET: isize,
    >() -> Self {
        unsafe extern "system" fn GetFileFromPathAsync<
            Identity: windows_core::IUnknownImpl<Impl = Impl>,
            Impl: IStorageFileStaticsPlaceholder_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            path: std::mem::MaybeUninit<windows_core::HSTRING>,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            let this = (this as *const *const ()).offset(OFFSET) as *const Identity;
            match (*this)
                .get_impl()
                .GetFileFromPathAsync(core::mem::transmute::<
                    &std::mem::MaybeUninit<windows_core::HSTRING>,
                    &windows_core::HSTRING,
                >(&path))
            {
                Ok(operation) => {
                    core::ptr::write(result__, core::mem::transmute_copy(&operation));
                    core::mem::forget(operation);
                    windows_core::HRESULT(0)
                }
                Err(error) => error.into(),
            }
        }
        unsafe extern "system" fn unsupported3(
            _this: *mut core::ffi::c_void,
            _arg: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            if !result__.is_null() {
                core::ptr::write(result__, core::ptr::null_mut());
            }
            E_NOTIMPL
        }
        unsafe extern "system" fn unsupported5_hstring(
            _this: *mut core::ffi::c_void,
            _name: std::mem::MaybeUninit<windows_core::HSTRING>,
            _handler: *mut core::ffi::c_void,
            _thumbnail: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            if !result__.is_null() {
                core::ptr::write(result__, core::ptr::null_mut());
            }
            E_NOTIMPL
        }
        unsafe extern "system" fn unsupported5(
            _this: *mut core::ffi::c_void,
            _file: *mut core::ffi::c_void,
            _handler: *mut core::ffi::c_void,
            _thumbnail: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            if !result__.is_null() {
                core::ptr::write(result__, core::ptr::null_mut());
            }
            E_NOTIMPL
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<
                Identity,
                IStorageFileStaticsPlaceholder,
                OFFSET,
            >(),
            GetFileFromPathAsync: GetFileFromPathAsync::<Identity, Impl, OFFSET>,
            GetFileFromApplicationUriAsync: unsupported3,
            CreateStreamedFileAsync: unsupported5_hstring,
            ReplaceWithStreamedFileAsync: unsupported5,
            CreateStreamedFileFromUriAsync: unsupported5_hstring,
            ReplaceWithStreamedFileFromUriAsync: unsupported5,
        }
    }

    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<IStorageFileStaticsPlaceholder as windows_core::Interface>::IID
    }
}
