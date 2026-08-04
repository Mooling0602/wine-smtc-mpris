use std::{cell::RefCell, rc::Rc};

use windows::{
    core::{implement, Interface},
    Foundation::{
        AsyncOperationCompletedHandler, AsyncStatus, IAsyncInfo, IAsyncInfo_Impl, IAsyncOperation,
        IAsyncOperation_Impl,
    },
    Storage::{StorageFile, Streams::RandomAccessStreamReference},
    Win32::Foundation::{E_NOTIMPL, S_OK},
};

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

fn placeholder_storage_file() -> StorageFile {
    let placeholder: IStorageFilePlaceholder = PlaceholderStorageFile.into();
    // StorageFile's default interface is IStorageFile. The display updater only
    // receives this value as an opaque source for CopyFromFileAsync.
    unsafe { StorageFile::from_raw(placeholder.into_raw()) }
}

#[derive(Default)]
struct StorageFileOperationState {
    operation: RefCell<Option<IAsyncOperation<StorageFile>>>,
    handler: RefCell<Option<AsyncOperationCompletedHandler<StorageFile>>>,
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
        let _ = self.state.operation.borrow_mut().take();
        Ok(placeholder_storage_file())
    }
}

pub fn completed_storage_file_operation() -> IAsyncOperation<StorageFile> {
    let state = Rc::new(StorageFileOperationState::default());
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

pub(crate) fn placeholder_stream_reference() -> RandomAccessStreamReference {
    let placeholder: IRandomAccessStreamReferencePlaceholder =
        PlaceholderRandomAccessStreamReference.into();
    // SetThumbnail currently treats the reference as opaque. It is deliberately
    // not a readable stream until artwork forwarding is implemented.
    unsafe { RandomAccessStreamReference::from_raw(placeholder.into_raw()) }
}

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
        unsafe extern "system" fn create<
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
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<
                Identity,
                IRandomAccessStreamReferenceStaticsPlaceholder,
                OFFSET,
            >(),
            CreateFromFile: create::<Identity, Impl, OFFSET>,
            CreateFromUri: create::<Identity, Impl, OFFSET>,
            CreateFromStream: create::<Identity, Impl, OFFSET>,
        }
    }

    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<IRandomAccessStreamReferenceStaticsPlaceholder as windows_core::Interface>::IID
    }
}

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
