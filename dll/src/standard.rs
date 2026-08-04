use std::sync::Mutex;

use windows::{
    core::{implement, IInspectable},
    Foundation::TimeSpan,
};

use crate::bindings::Media::SystemMediaTransportControls;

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

windows_core::imp::com_interface!(
    ITimelineProperties,
    ITimelineProperties_Vtbl,
    0x5125316a_c3a2_475b_8507_93534dc88f15
);

#[repr(C)]
pub struct ITimelineProperties_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub StartTime:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut TimeSpan) -> windows_core::HRESULT,
    pub SetStartTime:
        unsafe extern "system" fn(*mut core::ffi::c_void, TimeSpan) -> windows_core::HRESULT,
    pub EndTime:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut TimeSpan) -> windows_core::HRESULT,
    pub SetEndTime:
        unsafe extern "system" fn(*mut core::ffi::c_void, TimeSpan) -> windows_core::HRESULT,
    pub MinSeekTime:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut TimeSpan) -> windows_core::HRESULT,
    pub SetMinSeekTime:
        unsafe extern "system" fn(*mut core::ffi::c_void, TimeSpan) -> windows_core::HRESULT,
    pub MaxSeekTime:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut TimeSpan) -> windows_core::HRESULT,
    pub SetMaxSeekTime:
        unsafe extern "system" fn(*mut core::ffi::c_void, TimeSpan) -> windows_core::HRESULT,
    pub Position:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut TimeSpan) -> windows_core::HRESULT,
    pub SetPosition:
        unsafe extern "system" fn(*mut core::ffi::c_void, TimeSpan) -> windows_core::HRESULT,
}

#[repr(transparent)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TimelineProperties(windows_core::IUnknown);

windows_core::imp::interface_hierarchy!(TimelineProperties, windows_core::IUnknown, IInspectable);

impl windows_core::RuntimeType for TimelineProperties {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self>();
}

unsafe impl windows_core::Interface for TimelineProperties {
    type Vtable = ITimelineProperties_Vtbl;
    const IID: windows_core::GUID = <ITimelineProperties as windows_core::Interface>::IID;
}

impl windows_core::RuntimeName for TimelineProperties {
    const NAME: &'static str = "Windows.Media.SystemMediaTransportControlsTimelineProperties";
}

unsafe impl Send for TimelineProperties {}
unsafe impl Sync for TimelineProperties {}

pub trait ITimelineProperties_Impl: Sized {
    fn StartTime(&self) -> windows_core::Result<TimeSpan>;
    fn SetStartTime(&self, value: TimeSpan) -> windows_core::Result<()>;
    fn EndTime(&self) -> windows_core::Result<TimeSpan>;
    fn SetEndTime(&self, value: TimeSpan) -> windows_core::Result<()>;
    fn MinSeekTime(&self) -> windows_core::Result<TimeSpan>;
    fn SetMinSeekTime(&self, value: TimeSpan) -> windows_core::Result<()>;
    fn MaxSeekTime(&self) -> windows_core::Result<TimeSpan>;
    fn SetMaxSeekTime(&self, value: TimeSpan) -> windows_core::Result<()>;
    fn Position(&self) -> windows_core::Result<TimeSpan>;
    fn SetPosition(&self, value: TimeSpan) -> windows_core::Result<()>;
}

impl windows_core::RuntimeName for ITimelineProperties {
    const NAME: &'static str = "Windows.Media.ISystemMediaTransportControlsTimelineProperties";
}

impl ITimelineProperties_Vtbl {
    pub const fn new<
        Identity: windows_core::IUnknownImpl<Impl = Impl>,
        Impl: ITimelineProperties_Impl,
        const OFFSET: isize,
    >() -> Self {
        unsafe extern "system" fn get<
            Identity: windows_core::IUnknownImpl<Impl = Impl>,
            Impl: ITimelineProperties_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            result__: *mut TimeSpan,
            callback: impl FnOnce(&Impl) -> windows_core::Result<TimeSpan>,
        ) -> windows_core::HRESULT {
            let this = (this as *const *const ()).offset(OFFSET) as *const Identity;
            match callback((*this).get_impl()) {
                Ok(result) => {
                    core::ptr::write(result__, result);
                    windows_core::HRESULT(0)
                }
                Err(error) => error.into(),
            }
        }

        unsafe extern "system" fn StartTime<
            Identity: windows_core::IUnknownImpl<Impl = Impl>,
            Impl: ITimelineProperties_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            result__: *mut TimeSpan,
        ) -> windows_core::HRESULT {
            get::<Identity, Impl, OFFSET>(this, result__, Impl::StartTime)
        }

        unsafe extern "system" fn SetStartTime<
            Identity: windows_core::IUnknownImpl<Impl = Impl>,
            Impl: ITimelineProperties_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            value: TimeSpan,
        ) -> windows_core::HRESULT {
            let this = (this as *const *const ()).offset(OFFSET) as *const Identity;
            (*this).get_impl().SetStartTime(value).into()
        }

        unsafe extern "system" fn EndTime<
            Identity: windows_core::IUnknownImpl<Impl = Impl>,
            Impl: ITimelineProperties_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            result__: *mut TimeSpan,
        ) -> windows_core::HRESULT {
            get::<Identity, Impl, OFFSET>(this, result__, Impl::EndTime)
        }

        unsafe extern "system" fn SetEndTime<
            Identity: windows_core::IUnknownImpl<Impl = Impl>,
            Impl: ITimelineProperties_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            value: TimeSpan,
        ) -> windows_core::HRESULT {
            let this = (this as *const *const ()).offset(OFFSET) as *const Identity;
            (*this).get_impl().SetEndTime(value).into()
        }

        unsafe extern "system" fn MinSeekTime<
            Identity: windows_core::IUnknownImpl<Impl = Impl>,
            Impl: ITimelineProperties_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            result__: *mut TimeSpan,
        ) -> windows_core::HRESULT {
            get::<Identity, Impl, OFFSET>(this, result__, Impl::MinSeekTime)
        }

        unsafe extern "system" fn SetMinSeekTime<
            Identity: windows_core::IUnknownImpl<Impl = Impl>,
            Impl: ITimelineProperties_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            value: TimeSpan,
        ) -> windows_core::HRESULT {
            let this = (this as *const *const ()).offset(OFFSET) as *const Identity;
            (*this).get_impl().SetMinSeekTime(value).into()
        }

        unsafe extern "system" fn MaxSeekTime<
            Identity: windows_core::IUnknownImpl<Impl = Impl>,
            Impl: ITimelineProperties_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            result__: *mut TimeSpan,
        ) -> windows_core::HRESULT {
            get::<Identity, Impl, OFFSET>(this, result__, Impl::MaxSeekTime)
        }

        unsafe extern "system" fn SetMaxSeekTime<
            Identity: windows_core::IUnknownImpl<Impl = Impl>,
            Impl: ITimelineProperties_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            value: TimeSpan,
        ) -> windows_core::HRESULT {
            let this = (this as *const *const ()).offset(OFFSET) as *const Identity;
            (*this).get_impl().SetMaxSeekTime(value).into()
        }

        unsafe extern "system" fn Position<
            Identity: windows_core::IUnknownImpl<Impl = Impl>,
            Impl: ITimelineProperties_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            result__: *mut TimeSpan,
        ) -> windows_core::HRESULT {
            get::<Identity, Impl, OFFSET>(this, result__, Impl::Position)
        }

        unsafe extern "system" fn SetPosition<
            Identity: windows_core::IUnknownImpl<Impl = Impl>,
            Impl: ITimelineProperties_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            value: TimeSpan,
        ) -> windows_core::HRESULT {
            let this = (this as *const *const ()).offset(OFFSET) as *const Identity;
            (*this).get_impl().SetPosition(value).into()
        }

        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, ITimelineProperties, OFFSET>(),
            StartTime: StartTime::<Identity, Impl, OFFSET>,
            SetStartTime: SetStartTime::<Identity, Impl, OFFSET>,
            EndTime: EndTime::<Identity, Impl, OFFSET>,
            SetEndTime: SetEndTime::<Identity, Impl, OFFSET>,
            MinSeekTime: MinSeekTime::<Identity, Impl, OFFSET>,
            SetMinSeekTime: SetMinSeekTime::<Identity, Impl, OFFSET>,
            MaxSeekTime: MaxSeekTime::<Identity, Impl, OFFSET>,
            SetMaxSeekTime: SetMaxSeekTime::<Identity, Impl, OFFSET>,
            Position: Position::<Identity, Impl, OFFSET>,
            SetPosition: SetPosition::<Identity, Impl, OFFSET>,
        }
    }

    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<ITimelineProperties as windows_core::Interface>::IID
    }
}

#[derive(Default)]
struct TimelineValues {
    start: TimeSpan,
    end: TimeSpan,
    min_seek: TimeSpan,
    max_seek: TimeSpan,
    position: TimeSpan,
}

#[implement(TimelineProperties)]
pub struct TimelinePropertiesImpl {
    values: Mutex<TimelineValues>,
}

impl TimelinePropertiesImpl {
    pub fn create() -> TimelineProperties {
        Self {
            values: Mutex::new(TimelineValues::default()),
        }
        .into()
    }
}

impl ITimelineProperties_Impl for TimelinePropertiesImpl {
    fn StartTime(&self) -> windows_core::Result<TimeSpan> {
        Ok(self.values.lock().unwrap().start)
    }

    fn SetStartTime(&self, value: TimeSpan) -> windows_core::Result<()> {
        self.values.lock().unwrap().start = value;
        Ok(())
    }

    fn EndTime(&self) -> windows_core::Result<TimeSpan> {
        Ok(self.values.lock().unwrap().end)
    }

    fn SetEndTime(&self, value: TimeSpan) -> windows_core::Result<()> {
        self.values.lock().unwrap().end = value;
        Ok(())
    }

    fn MinSeekTime(&self) -> windows_core::Result<TimeSpan> {
        Ok(self.values.lock().unwrap().min_seek)
    }

    fn SetMinSeekTime(&self, value: TimeSpan) -> windows_core::Result<()> {
        self.values.lock().unwrap().min_seek = value;
        Ok(())
    }

    fn MaxSeekTime(&self) -> windows_core::Result<TimeSpan> {
        Ok(self.values.lock().unwrap().max_seek)
    }

    fn SetMaxSeekTime(&self, value: TimeSpan) -> windows_core::Result<()> {
        self.values.lock().unwrap().max_seek = value;
        Ok(())
    }

    fn Position(&self) -> windows_core::Result<TimeSpan> {
        Ok(self.values.lock().unwrap().position)
    }

    fn SetPosition(&self, value: TimeSpan) -> windows_core::Result<()> {
        self.values.lock().unwrap().position = value;
        Ok(())
    }
}
