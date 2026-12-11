//! Reads how loud the speakers are right now, through the same meter that
//! the volume mixer shows. Nothing is recorded and no sound is captured: the
//! meter only reports one number, the current peak level.

use std::ffi::c_void;
use std::mem::MaybeUninit;
use std::ptr::{null_mut, NonNull};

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

/// One COM interface we hold a reference to. It is never null, and the
/// reference is released when it's dropped.
struct Com(NonNull<c_void>);

impl Com {
    /// Calls `make` with a place for an interface pointer, and keeps the
    /// pointer only when the call succeeded and filled it in.
    unsafe fn make(make: impl FnOnce(*mut *mut c_void) -> i32) -> Option<Com> {
        let mut out = MaybeUninit::<*mut c_void>::uninit();
        if make(out.as_mut_ptr()) < 0 {
            return None;
        }
        NonNull::new(out.assume_init()).map(Com)
    }

    fn ptr(&self) -> *mut c_void {
        self.0.as_ptr()
    }

    /// The function in slot `i` of the interface's function table.
    unsafe fn method(&self, i: usize) -> *const c_void {
        let table = *self.0.cast::<*const *const c_void>().as_ptr();
        *table.add(i)
    }
}

impl Drop for Com {
    fn drop(&mut self) {
        unsafe {
            let f: ReleaseFn = std::mem::transmute(self.method(RELEASE));
            f(self.ptr());
        }
    }
}

pub struct Meter {
    meter: Option<Com>,
    wait: f32,
    quiet: f32,
}

impl Default for Meter {
    fn default() -> Self {
        Meter { meter: None, wait: 0.0, quiet: 0.0 }
    }
}

impl Meter {
    /// The current peak level, 0 to 1. Gives 0 while there are no speakers
    /// or the meter can't be read, and tries again every few seconds.
    pub fn peak(&mut self, dt: f32) -> f32 {
        if self.meter.is_none() {
            self.wait -= dt;
            if self.wait > 0.0 {
                return 0.0;
            }
            self.wait = RETRY;
            self.meter = unsafe { open() };
        }
        let Some(meter) = &self.meter else {
            return 0.0;
        };
        let mut v = 0.0f32;
        let ok = unsafe {
            let f: PeakFn = std::mem::transmute(meter.method(PEAK));
            f(meter.ptr(), &mut v) >= 0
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
        self.meter = None;
    }
}

impl Drop for Meter {
    fn drop(&mut self) {
        self.close();
    }
}

/// Opens the peak meter of the default speakers. Needs COM started on this
/// thread. Gives None when there's no output device.
unsafe fn open() -> Option<Com> {
    let enumerator = Com::make(|out| CoCreateInstance(&CLSID_ENUMERATOR, null_mut(), CLSCTX_ALL, &IID_ENUMERATOR, out.cast()))?;
    let get: EndpointFn = std::mem::transmute(enumerator.method(DEFAULT_ENDPOINT));
    let device = Com::make(|out| get(enumerator.ptr(), RENDER, CONSOLE, out))?;
    let activate: ActivateFn = std::mem::transmute(device.method(ACTIVATE));
    Com::make(|out| activate(device.ptr(), &IID_METER, CLSCTX_ALL, null_mut(), out))
}
