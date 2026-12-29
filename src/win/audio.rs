//! Reads how loud the speakers are right now, through the same meters that
//! the volume mixer shows: one for the speakers as a whole and one for each
//! app playing sound. A meter only reports one number, the current peak
//! level, which is enough to tell that something is playing. Finding the
//! beat in it is up to `listen.rs`.

use std::ffi::c_void;
use std::mem::MaybeUninit;
use std::ptr::{null_mut, NonNull};

use windows_sys::core::GUID;
use windows_sys::Win32::System::Com::{CoCreateInstance, CLSCTX_ALL};

const CLSID_ENUMERATOR: GUID = GUID::from_u128(0xBCDE0395_E52F_467C_8E3D_C4579291692E);
const IID_ENUMERATOR: GUID = GUID::from_u128(0xA95664D2_9614_4F35_A746_DE8DB63617E6);
const IID_METER: GUID = GUID::from_u128(0xC02216F6_8C67_4B5B_9D00_D008E73E0064);
const IID_SESSIONS: GUID = GUID::from_u128(0x77AA99A0_1BD6_484F_8BC7_2C654C9A9B6F);
const IID_SESSION2: GUID = GUID::from_u128(0xBFB7FF88_7239_4FC9_8FA2_07C950BE9C6D);

// slots in the COM interfaces' function tables
const QUERY: usize = 0;
const RELEASE: usize = 2;
const SESSION_LIST: usize = 5; // IAudioSessionManager2::GetSessionEnumerator
const COUNT: usize = 3; // IAudioSessionEnumerator::GetCount
const SESSION: usize = 4; // IAudioSessionEnumerator::GetSession
const STATE: usize = 3; // IAudioSessionControl::GetState
const PROCESS_ID: usize = 14; // IAudioSessionControl2::GetProcessId
const EXPIRED: i32 = 2; // AudioSessionStateExpired
const DEFAULT_ENDPOINT: usize = 4; // IMMDeviceEnumerator::GetDefaultAudioEndpoint
const ACTIVATE: usize = 3; // IMMDevice::Activate
const PEAK: usize = 3; // IAudioMeterInformation::GetPeakValue

const RENDER: i32 = 0; // eRender
const CONSOLE: i32 = 0; // eConsole

/// How long to wait before trying again after the meter couldn't be opened.
const RETRY: f32 = 5.0;
/// The default speakers can change; look again after this much quiet.
const RECHECK: f32 = 20.0;
/// How often the list of apps playing sound is looked at again.
const RELIST: f32 = 3.0;

type ReleaseFn = unsafe extern "system" fn(*mut c_void) -> u32;
type EndpointFn = unsafe extern "system" fn(*mut c_void, i32, i32, *mut *mut c_void) -> i32;
type ActivateFn = unsafe extern "system" fn(*mut c_void, *const GUID, u32, *mut c_void, *mut *mut c_void) -> i32;
type PeakFn = unsafe extern "system" fn(*mut c_void, *mut f32) -> i32;
type QueryFn = unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> i32;
type GetPtrFn = unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> i32;
type GetI32Fn = unsafe extern "system" fn(*mut c_void, *mut i32) -> i32;
type GetU32Fn = unsafe extern "system" fn(*mut c_void, *mut u32) -> i32;
type GetAtFn = unsafe extern "system" fn(*mut c_void, i32, *mut *mut c_void) -> i32;

/// One COM interface we hold a reference to. It is never null, and the
/// reference is released when it's dropped.
pub(super) struct Com(NonNull<c_void>);

impl Com {
    /// Calls `make` with a place for an interface pointer, and keeps the
    /// pointer only when the call succeeded and filled it in.
    pub(super) unsafe fn make(make: impl FnOnce(*mut *mut c_void) -> i32) -> Option<Com> {
        let mut out = MaybeUninit::<*mut c_void>::uninit();
        if make(out.as_mut_ptr()) < 0 {
            return None;
        }
        NonNull::new(out.assume_init()).map(Com)
    }

    pub(super) fn ptr(&self) -> *mut c_void {
        self.0.as_ptr()
    }

    /// The same object seen through another of its interfaces.
    unsafe fn query(&self, iid: &GUID) -> Option<Com> {
        let f: QueryFn = std::mem::transmute(self.method(QUERY));
        Com::make(|out| f(self.ptr(), iid, out))
    }

    unsafe fn peak(&self) -> Option<f32> {
        let f: PeakFn = std::mem::transmute(self.method(PEAK));
        let mut v = 0.0f32;
        (f(self.ptr(), &mut v) >= 0).then_some(v)
    }

    /// The function in slot `i` of the interface's function table.
    pub(super) unsafe fn method(&self, i: usize) -> *const c_void {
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

/// One app playing sound, and its own meter.
struct Session {
    app: String,
    meter: Com,
}

pub struct Meter {
    meter: Option<Com>,
    /// The speakers' list of apps playing sound through them.
    sessions: Option<Com>,
    apps: Vec<Session>,
    list_t: f32,
    wait: f32,
    quiet: f32,
}

impl Default for Meter {
    fn default() -> Self {
        Meter { meter: None, sessions: None, apps: Vec::new(), list_t: 0.0, wait: 0.0, quiet: 0.0 }
    }
}

impl Meter {
    /// The current peak level, 0 to 1. With `only`, just the loudest of
    /// those apps (by program name, lower case, no `.exe`) counts. Gives 0
    /// while there are no speakers or the meter can't be read, and tries
    /// again every few seconds.
    pub fn peak(&mut self, dt: f32, only: Option<&[String]>) -> f32 {
        if self.meter.is_none() {
            self.wait -= dt;
            if self.wait > 0.0 {
                return 0.0;
            }
            self.wait = RETRY;
            let (meter, sessions) = unsafe { open() }.unzip();
            self.meter = meter;
            self.sessions = sessions.flatten();
            self.list_t = 0.0;
        }
        let Some(meter) = &self.meter else {
            return 0.0;
        };
        let Some(mut v) = (unsafe { meter.peak() }) else {
            self.close();
            return 0.0;
        };
        if let Some(only) = only {
            self.list_t -= dt;
            if self.list_t <= 0.0 {
                self.list_t = RELIST;
                self.list_apps();
            }
            v = self.apps.iter().filter(|a| only.contains(&a.app)).filter_map(|a| unsafe { a.meter.peak() }).fold(0.0, f32::max);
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
        self.apps.clear();
        self.sessions = None;
        self.meter = None;
    }

    /// The apps that have played sound since they started, for the list in
    /// Settings. Our own sounds aren't in it.
    pub fn apps(&mut self) -> Vec<String> {
        if self.meter.is_none() {
            let (meter, sessions) = unsafe { open() }.unzip();
            self.meter = meter;
            self.sessions = sessions.flatten();
        }
        self.list_apps();
        let mut names: Vec<String> = self.apps.iter().map(|a| a.app.clone()).collect();
        names.sort();
        names.dedup();
        names
    }

    fn list_apps(&mut self) {
        self.apps.clear();
        let Some(manager) = &self.sessions else { return };
        let me = unsafe { windows_sys::Win32::System::Threading::GetCurrentProcessId() };
        unsafe {
            let list: GetPtrFn = std::mem::transmute(manager.method(SESSION_LIST));
            let Some(list) = Com::make(|out| list(manager.ptr(), out)) else { return };
            let count: GetI32Fn = std::mem::transmute(list.method(COUNT));
            let mut n = 0;
            if count(list.ptr(), &mut n) < 0 {
                return;
            }
            let at: GetAtFn = std::mem::transmute(list.method(SESSION));
            for i in 0..n {
                let Some(control) = Com::make(|out| at(list.ptr(), i, out)) else { continue };
                let state: GetI32Fn = std::mem::transmute(control.method(STATE));
                let mut st = 0;
                if state(control.ptr(), &mut st) < 0 || st == EXPIRED {
                    continue;
                }
                let Some(control2) = control.query(&IID_SESSION2) else { continue };
                let pid_of: GetU32Fn = std::mem::transmute(control2.method(PROCESS_ID));
                let mut pid = 0;
                // the system sounds' session has no program of its own
                if pid_of(control2.ptr(), &mut pid) < 0 || pid == 0 || pid == me {
                    continue;
                }
                let Some(path) = super::util::process_path(pid) else { continue };
                let Some(meter) = control.query(&IID_METER) else { continue };
                self.apps.push(Session { app: crate::config::app_key(&program_name(&path)), meter });
            }
        }
    }
}

impl Drop for Meter {
    fn drop(&mut self) {
        self.close();
    }
}

/// `C:\\Program Files\\VLC\\vlc.exe` as `vlc.exe`.
fn program_name(path: &str) -> String {
    path.rsplit(['\\', '/']).next().unwrap_or(path).to_string()
}

/// Opens the peak meter of the default speakers, and their list of apps
/// playing sound if Windows hands it over. Needs COM started on this
/// thread. Gives None when there's no output device.
unsafe fn open() -> Option<(Com, Option<Com>)> {
    let device = speakers()?;
    let meter = activate(&device, &IID_METER)?;
    Some((meter, activate(&device, &IID_SESSIONS)))
}

/// The default speakers.
pub(super) unsafe fn speakers() -> Option<Com> {
    let enumerator = Com::make(|out| CoCreateInstance(&CLSID_ENUMERATOR, null_mut(), CLSCTX_ALL, &IID_ENUMERATOR, out.cast()))?;
    let get: EndpointFn = std::mem::transmute(enumerator.method(DEFAULT_ENDPOINT));
    Com::make(|out| get(enumerator.ptr(), RENDER, CONSOLE, out))
}

/// One of the services a device offers.
pub(super) unsafe fn activate(device: &Com, iid: &GUID) -> Option<Com> {
    let f: ActivateFn = std::mem::transmute(device.method(ACTIVATE));
    Com::make(|out| f(device.ptr(), iid, CLSCTX_ALL, null_mut(), out))
}

#[cfg(test)]
mod tests {
    #[test]
    fn program_names() {
        assert_eq!(super::program_name("C:\\Program Files\\VLC\\vlc.exe"), "vlc.exe");
        assert_eq!(crate::config::app_key(&super::program_name("C:\\x\\Spotify.exe")), "spotify");
    }
}
