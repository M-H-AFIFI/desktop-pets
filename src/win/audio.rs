//! Reads how loud the speakers are right now, through the same meter that
//! the volume mixer shows. Nothing is recorded and no sound is captured: the
//! meter only reports one number, the current peak level.

use std::ffi::c_void;
use std::ptr::null_mut;

use windows_sys::core::GUID;
use windows_sys::Win32::System::Com::{CoCreateInstance, CLSCTX_ALL};

const CLSID_ENUMERATOR: GUID = GUID::from_u128(0xBCDE0395_E52F_467C_8E3D_C4579291692E);
const IID_ENUMERATOR: GUID = GUID::from_u128(0xA95664D2_9614_4F35_A746_DE8DB63617E6);
const IID_METER: GUID = GUID::from_u128(0xC02216F6_8C67_4B5B_9D00_D008E73E0064);

// slots in the COM interfaces' function tables
const RELEASE: usize = 2;
const DEFAULT_ENDPOINT: usize = 4; // IMMDeviceEnumerator::GetDefaultAudioEndpoint
const ACTIVATE: usize = 3; // IMMDevice::Activate
const PEAK: usize = 3; // IAudioMeterInformation::GetPeakValue

const RENDER: i32 = 0; // eRender
const CONSOLE: i32 = 0; // eConsole

/// How long to wait before trying again after the meter couldn't be opened.
const RETRY: f32 = 5.0;
/// The default speakers can change; look again after this much quiet.
const RECHECK: f32 = 20.0;

type ReleaseFn = unsafe extern "system" fn(*mut c_void) -> u32;
type EndpointFn = unsafe extern "system" fn(*mut c_void, i32, i32, *mut *mut c_void) -> i32;
type ActivateFn = unsafe extern "system" fn(*mut c_void, *const GUID, u32, *mut c_void, *mut *mut c_void) -> i32;
type PeakFn = unsafe extern "system" fn(*mut c_void, *mut f32) -> i32;

unsafe fn slot(obj: *mut c_void, i: usize) -> *const c_void {
    let table = *(obj as *const *const *const c_void);
    *table.add(i)
}

unsafe fn release(obj: *mut c_void) {
    if !obj.is_null() {
        let f: ReleaseFn = std::mem::transmute(slot(obj, RELEASE));
        f(obj);
    }
}

pub struct Meter {
    meter: *mut c_void,
    wait: f32,
    quiet: f32,
}

impl Default for Meter {
    fn default() -> Self {
        Meter { meter: null_mut(), wait: 0.0, quiet: 0.0 }
    }
}

impl Meter {
    /// The current peak level, 0 to 1. Gives 0 while there are no speakers
    /// or the meter can't be read, and tries again every few seconds.
    pub fn peak(&mut self, dt: f32) -> f32 {
        if self.meter.is_null() {
            self.wait -= dt;
            if self.wait > 0.0 {
                return 0.0;
            }
            self.wait = RETRY;
            self.meter = unsafe { open() };
            if self.meter.is_null() {
                return 0.0;
            }
        }
        let mut v = 0.0f32;
        let ok = unsafe {
            let f: PeakFn = std::mem::transmute(slot(self.meter, PEAK));
            f(self.meter, &mut v) >= 0
        };
        if !ok {
            self.close();
            return 0.0;
        }
        if v > 0.001 {
            self.quiet = 0.0;
        } else {
            self.quiet += dt;
            if self.quiet > RECHECK {
                // reopen, so a switch to headphones or another speaker is noticed
                self.quiet = 0.0;
                self.close();
                self.wait = 0.0;
            }
        }
        v
    }

    pub fn close(&mut self) {
        unsafe { release(self.meter) };
        self.meter = null_mut();
    }
}

impl Drop for Meter {
    fn drop(&mut self) {
        self.close();
    }
}

/// Opens the peak meter of the default speakers. Needs COM started on this
/// thread. Returns null when there's no output device.
unsafe fn open() -> *mut c_void {
    let mut enumerator: *mut c_void = null_mut();
    if CoCreateInstance(&CLSID_ENUMERATOR, null_mut(), CLSCTX_ALL, &IID_ENUMERATOR, &mut enumerator) < 0 || enumerator.is_null() {
        return null_mut();
    }
    let mut device: *mut c_void = null_mut();
    let get: EndpointFn = std::mem::transmute(slot(enumerator, DEFAULT_ENDPOINT));
    let hr = get(enumerator, RENDER, CONSOLE, &mut device);
    release(enumerator);
    if hr < 0 || device.is_null() {
        return null_mut();
    }
    let mut meter: *mut c_void = null_mut();
    let activate: ActivateFn = std::mem::transmute(slot(device, ACTIVATE));
    let hr = activate(device, &IID_METER, CLSCTX_ALL, null_mut(), &mut meter);
    release(device);
    if hr < 0 {
        return null_mut();
    }
    meter
}
