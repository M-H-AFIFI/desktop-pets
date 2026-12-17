//! Precise frame timing on Windows.
//!
//! `SetTimer` only ticks on the system's 15.6 ms clock and gets bunched up
//! on battery saver, which is what made the pets stutter. A high-resolution
//! waitable timer wakes us within about half a millisecond without raising
//! the timer rate for the whole system the way `timeBeginPeriod` does.

use std::ptr::{null, null_mut};
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, POINT};
use windows_sys::Win32::Graphics::Dwm::{DwmGetCompositionTimingInfo, DWM_TIMING_INFO};
use windows_sys::Win32::Graphics::Gdi::{
    EnumDisplaySettingsW, GetMonitorInfoW, MonitorFromPoint, DEVMODEW, ENUM_CURRENT_SETTINGS, MONITORINFOEXW, MONITOR_DEFAULTTONEAREST,
};
use windows_sys::Win32::System::Performance::{QueryPerformanceCounter, QueryPerformanceFrequency};
use windows_sys::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
use windows_sys::Win32::System::Threading::{
    CreateWaitableTimerExW, GetCurrentProcess, ProcessPowerThrottling, SetProcessInformation, SetWaitableTimer,
    CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, INFINITE, PROCESS_POWER_THROTTLING_CURRENT_VERSION,
    PROCESS_POWER_THROTTLING_IGNORE_TIMER_RESOLUTION, PROCESS_POWER_THROTTLING_STATE, TIMER_ALL_ACCESS,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{MsgWaitForMultipleObjectsEx, MWMO_INPUTAVAILABLE, QS_ALLINPUT};

use crate::pace::Vblank;

pub struct Clock {
    timer: HANDLE,
}

impl Clock {
    pub fn new() -> Clock {
        unsafe {
            let mut timer = CreateWaitableTimerExW(null(), null(), CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, TIMER_ALL_ACCESS);
            if timer.is_null() {
                // Windows 10 before 1803 doesn't have the precise kind
                timer = CreateWaitableTimerExW(null(), null(), 0, TIMER_ALL_ACCESS);
            }
            Clock { timer }
        }
    }

    /// Sleeps until `at` or until a window message arrives, whichever is
    /// first.
    pub fn wait_until(&self, at: Instant) {
        unsafe {
            if self.timer.is_null() {
                let ms = at.saturating_duration_since(Instant::now()).as_millis().min(1000) as u32;
                MsgWaitForMultipleObjectsEx(0, null(), ms, QS_ALLINPUT, MWMO_INPUTAVAILABLE);
                return;
            }
            // negative means "this long from now", in 100 ns steps
            let wait = at.saturating_duration_since(Instant::now());
            let due = -((wait.as_nanos() / 100).max(1) as i64);
            SetWaitableTimer(self.timer, &due, 0, None, null(), 0);
            MsgWaitForMultipleObjectsEx(1, &self.timer, INFINITE, QS_ALLINPUT, MWMO_INPUTAVAILABLE);
        }
    }
}

impl Drop for Clock {
    fn drop(&mut self) {
        if !self.timer.is_null() {
            unsafe { CloseHandle(self.timer) };
        }
    }
}

/// Asks Windows to keep honouring our timer when it's saving power. Without
/// this, Windows 11 lets a process it thinks is in the background have its
/// timers rounded off, so the pets drop to a jerky 15 or so frames a second
/// on battery. It still runs us on the slower, frugal cores.
pub fn keep_timers_precise() {
    let state = PROCESS_POWER_THROTTLING_STATE {
        Version: PROCESS_POWER_THROTTLING_CURRENT_VERSION,
        ControlMask: PROCESS_POWER_THROTTLING_IGNORE_TIMER_RESOLUTION,
        StateMask: 0,
    };
    unsafe {
        SetProcessInformation(
            GetCurrentProcess(),
            ProcessPowerThrottling,
            &state as *const _ as *const _,
            std::mem::size_of::<PROCESS_POWER_THROTTLING_STATE>() as u32,
        );
    }
}

/// Battery saver (or Energy saver on Windows 11) is on.
pub fn saving_power() -> bool {
    let mut st: SYSTEM_POWER_STATUS = unsafe { std::mem::zeroed() };
    unsafe { GetSystemPowerStatus(&mut st) != 0 && st.SystemStatusFlag == 1 }
}

/// Refresh rate of the screen showing `p`, in Hz.
pub fn refresh_at(p: POINT) -> Option<f32> {
    unsafe {
        let mon = MonitorFromPoint(p, MONITOR_DEFAULTTONEAREST);
        let mut mi: MONITORINFOEXW = std::mem::zeroed();
        mi.monitorInfo.cbSize = std::mem::size_of::<MONITORINFOEXW>() as u32;
        if GetMonitorInfoW(mon, &mut mi as *mut MONITORINFOEXW as *mut _) == 0 {
            return None;
        }
        let mut dm: DEVMODEW = std::mem::zeroed();
        dm.dmSize = std::mem::size_of::<DEVMODEW>() as u16;
        if EnumDisplaySettingsW(mi.szDevice.as_ptr(), ENUM_CURRENT_SETTINGS, &mut dm) == 0 {
            return None;
        }
        // 0 and 1 mean "the hardware's default"
        (dm.dmDisplayFrequency > 1).then_some(dm.dmDisplayFrequency as f32)
    }
}

/// When the desktop compositor last refreshed, and how often it does.
pub fn vblank() -> Option<(Vblank, f32)> {
    unsafe {
        let mut info: DWM_TIMING_INFO = std::mem::zeroed();
        info.cbSize = std::mem::size_of::<DWM_TIMING_INFO>() as u32;
        if DwmGetCompositionTimingInfo(null_mut(), &mut info) < 0 {
            return None;
        }
        let (mut now, mut freq) = (0i64, 0i64);
        QueryPerformanceCounter(&mut now);
        QueryPerformanceFrequency(&mut freq);
        let (vblank, period, rate) = (info.qpcVBlank, info.qpcRefreshPeriod, info.rateRefresh);
        if freq <= 0 || period == 0 || rate.uiDenominator == 0 {
            return None;
        }
        let hz = rate.uiNumerator as f32 / rate.uiDenominator as f32;
        let secs = |ticks: u64| Duration::from_secs_f64(ticks as f64 / freq as f64);
        let now_i = Instant::now();
        let at = if vblank as i64 >= now { now_i + secs(vblank - now as u64) } else { now_i.checked_sub(secs(now as u64 - vblank))? };
        Some((Vblank { at, period: secs(period) }, hz))
    }
}
