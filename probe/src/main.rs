use windows::{
    core::{factory, Result},
    Foundation::TimeSpan,
    Media::{SystemMediaTransportControls, SystemMediaTransportControlsTimelineProperties},
    Win32::{
        Foundation::HWND,
        System::WinRT::{
            ISystemMediaTransportControlsInterop, RoInitialize, RoUninitialize,
            RO_INIT_MULTITHREADED,
        },
    },
};

fn main() -> Result<()> {
    unsafe { RoInitialize(RO_INIT_MULTITHREADED)? };

    let current_view = SystemMediaTransportControls::GetForCurrentView()?;
    let interop = factory::<SystemMediaTransportControls, ISystemMediaTransportControlsInterop>()?;
    let window_control: SystemMediaTransportControls = unsafe { interop.GetForWindow(HWND(0))? };

    let timeline = SystemMediaTransportControlsTimelineProperties::new()?;
    timeline.SetStartTime(TimeSpan {
        Duration: 10_000_000,
    })?;
    timeline.SetEndTime(TimeSpan {
        Duration: 1_900_000_000,
    })?;
    timeline.SetPosition(TimeSpan {
        Duration: 420_000_000,
    })?;
    current_view.UpdateTimelineProperties(&timeline)?;

    println!(
        "SMTC standard activation succeeded: current={current_view:?}, window={window_control:?}, position={} ticks",
        timeline.Position()?.Duration
    );
    unsafe { RoUninitialize() };
    Ok(())
}
