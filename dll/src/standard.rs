use crate::bindings::Media::SystemMediaTransportControls;

// Wine 11 registers SystemMediaTransportControls but not the standard
// GetForCurrentView activation path. The factory implements this interface in
// addition to IActivationFactory and ISystemMediaTransportControlsInterop.
windows_core::imp::com_interface!(
    ISystemMediaTransportControlsStaticsShim,
    ISystemMediaTransportControlsStaticsShim_Vtbl,
    0x43ba380a_eca4_4832_91ab_d415fae484c6
);

#[repr(C)]
pub struct ISystemMediaTransportControlsStaticsShim_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub GetForCurrentView: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}

pub trait ISystemMediaTransportControlsStaticsShim_Impl: Sized {
    fn GetForCurrentView(&self) -> windows_core::Result<SystemMediaTransportControls>;
}

impl windows_core::RuntimeName for ISystemMediaTransportControlsStaticsShim {
    const NAME: &'static str = "Windows.Media.ISystemMediaTransportControlsStatics";
}

impl ISystemMediaTransportControlsStaticsShim_Vtbl {
    pub const fn new<
        Identity: windows_core::IUnknownImpl<Impl = Impl>,
        Impl: ISystemMediaTransportControlsStaticsShim_Impl,
        const OFFSET: isize,
    >() -> Self {
        unsafe extern "system" fn GetForCurrentView<
            Identity: windows_core::IUnknownImpl<Impl = Impl>,
            Impl: ISystemMediaTransportControlsStaticsShim_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            let this = (this as *const *const ()).offset(OFFSET) as *const Identity;
            match (*this).get_impl().GetForCurrentView() {
                Ok(result) => {
                    core::ptr::write(result__, core::mem::transmute_copy(&result));
                    core::mem::forget(result);
                    windows_core::HRESULT(0)
                }
                Err(error) => error.into(),
            }
        }

        Self {
            base__: windows_core::IInspectable_Vtbl::new::<
                Identity,
                ISystemMediaTransportControlsStaticsShim,
                OFFSET,
            >(),
            GetForCurrentView: GetForCurrentView::<Identity, Impl, OFFSET>,
        }
    }

    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<ISystemMediaTransportControlsStaticsShim as windows_core::Interface>::IID
    }
}
