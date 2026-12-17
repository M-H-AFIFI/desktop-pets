//! macOS: see-through pet windows and a menu bar icon, straight on AppKit.

use std::cell::RefCell;
use std::ffi::c_void;
use std::time::Instant;

use objc2::rc::Retained;
use objc2::runtime::{AnyObject, NSObject};
use objc2::{define_class, msg_send, sel, AllocAnyThread, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{
    NSApplication, NSApplicationActivationPolicy, NSBackingStoreType, NSColor, NSControlStateValueOff, NSControlStateValueOn, NSEvent,
    NSEventMask, NSImage, NSMenu, NSMenuItem, NSScreen, NSStatusBar, NSStatusItem, NSStatusWindowLevel, NSVariableStatusItemLength,
    NSWindow, NSWindowCollectionBehavior, NSWindowStyleMask, NSWorkspace,
};
use objc2_core_foundation::{CFArray, CFData, CFDictionary, CFNumber, CFString, CGPoint, CGRect, CGSize};
use objc2_core_graphics::{
    kCGNullWindowID, kCGWindowBounds, kCGWindowLayer, kCGWindowOwnerPID, CGBitmapInfo, CGColorRenderingIntent, CGColorSpace,
    CGDataProvider, CGEventSource, CGEventSourceStateID, CGEventType, CGImage, CGImageAlphaInfo, CGImageByteOrderInfo,
    CGRectMakeWithDictionaryRepresentation, CGWindowListCopyWindowInfo, CGWindowListOption,
};
use objc2_foundation::{NSDate, NSDefaultRunLoopMode, NSProcessInfo, NSString};
use objc2_quartz_core::kCAFilterNearest;

use super::{Backend, Cmd, Floor, Item, Pointer};
use crate::config::Display;
use crate::raster::Canvas;

const TRAY_SIZE: usize = 22;

thread_local! {
    /// Tags of the menu items picked since the last pump.
    static PICKED: RefCell<Vec<isize>> = const { RefCell::new(Vec::new()) };
}

define_class!(
    // The menu's items send their picks here.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "DesktopPetsMenuTarget"]
    struct MenuTarget;

    impl MenuTarget {
        #[unsafe(method(pick:))]
        fn pick(&self, sender: &NSMenuItem) {
            let tag = sender.tag();
            PICKED.with(|p| p.borrow_mut().push(tag));
        }
    }
);

impl MenuTarget {
    fn new(mtm: MainThreadMarker) -> Retained<Self> {
        unsafe { msg_send![Self::alloc(mtm), init] }
    }
}

struct Win {
    window: Retained<NSWindow>,
    shown: bool,
}

pub struct Mac {
    mtm: MainThreadMarker,
    app: Retained<NSApplication>,
    wins: Vec<Option<Win>>,
    status: Retained<NSStatusItem>,
    menu: Retained<NSMenu>,
    target: Retained<MenuTarget>,
    /// What each menu item's tag stands for.
    cmds: Vec<Cmd>,
}

/// A picture for AppKit, from the canvas's premultiplied ARGB.
fn image(w: usize, h: usize, px: &[u32]) -> Option<Retained<NSImage>> {
    let bytes: Vec<u8> = px.iter().flat_map(|p| p.to_le_bytes()).collect();
    let data = CFData::from_bytes(&bytes);
    let provider = CGDataProvider::with_cf_data(Some(&data))?;
    let space = CGColorSpace::new_device_rgb()?;
    // BGRA in memory is ARGB read as a little-endian word
    let info = CGBitmapInfo(CGImageByteOrderInfo::Order32Little.0 | CGImageAlphaInfo::PremultipliedFirst.0);
    let cg = unsafe {
        CGImage::new(
            w,
            h,
            8,
            32,
            w * 4,
            Some(&space),
            info,
            Some(&provider),
            std::ptr::null(),
            false,
            CGColorRenderingIntent::RenderingIntentDefault,
        )
    }?;
    Some(NSImage::initWithCGImage_size(NSImage::alloc(), &cg, CGSize { width: w as f64, height: h as f64 }))
}

impl Mac {
    pub fn new() -> Mac {
        let mtm = MainThreadMarker::new().expect("Taskbar Companions runs on the main thread");
        let app = NSApplication::sharedApplication(mtm);
        // no Dock icon: the pets live in the menu bar
        app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
        app.finishLaunching();
        let status = NSStatusBar::systemStatusBar().statusItemWithLength(NSVariableStatusItemLength);
        let menu = NSMenu::new(mtm);
        menu.setAutoenablesItems(false);
        status.setMenu(Some(&menu));
        Mac { mtm, app, wins: Vec::new(), status, menu, target: MenuTarget::new(mtm), cmds: Vec::new() }
    }

    /// The height of the main screen, to turn AppKit's bottom-up
    /// coordinates into top-down ones.
    fn top(&self) -> f64 {
        NSScreen::screens(self.mtm).firstObject().map(|s| s.frame().size.height).unwrap_or(0.0)
    }

    fn add_items(&mut self, menu: &NSMenu, items: &[Item]) {
        for item in items {
            match item {
                Item::Sep => menu.addItem(&NSMenuItem::separatorItem(self.mtm)),
                Item::Action(title, cmd) => {
                    let mi = self.item(title, *cmd);
                    menu.addItem(&mi);
                }
                Item::Check(title, on, cmd) => {
                    let mi = self.item(title, Some(*cmd));
                    mi.setState(if *on { NSControlStateValueOn } else { NSControlStateValueOff });
                    menu.addItem(&mi);
                }
                Item::Sub(title, kids) => {
                    let mi = self.item(title, None);
                    mi.setEnabled(true);
                    let sub = NSMenu::new(self.mtm);
                    sub.setAutoenablesItems(false);
                    self.add_items(&sub, kids);
                    mi.setSubmenu(Some(&sub));
                    menu.addItem(&mi);
                }
            }
        }
    }

    fn item(&mut self, title: &str, cmd: Option<Cmd>) -> Retained<NSMenuItem> {
        let mi = unsafe {
            NSMenuItem::initWithTitle_action_keyEquivalent(
                NSMenuItem::alloc(self.mtm),
                &NSString::from_str(title),
                cmd.map(|_| sel!(pick:)),
                &NSString::from_str(""),
            )
        };
        match cmd {
            Some(c) => {
                unsafe { mi.setTarget(Some(&self.target)) };
                mi.setTag(self.cmds.len() as isize);
                self.cmds.push(c);
                mi.setEnabled(true);
            }
            None => mi.setEnabled(false),
        }
        mi
    }
}

impl Backend for Mac {
    fn new_window(&mut self, title: &str) -> usize {
        let rect = CGRect { origin: CGPoint { x: 0.0, y: 0.0 }, size: CGSize { width: 1.0, height: 1.0 } };
        let window = unsafe {
            NSWindow::initWithContentRect_styleMask_backing_defer(
                NSWindow::alloc(self.mtm),
                rect,
                NSWindowStyleMask::Borderless,
                NSBackingStoreType::Buffered,
                false,
            )
        };
        unsafe { window.setReleasedWhenClosed(false) };
        window.setTitle(&NSString::from_str(title));
        window.setOpaque(false);
        window.setBackgroundColor(Some(&NSColor::clearColor()));
        window.setHasShadow(false);
        window.setLevel(NSStatusWindowLevel);
        window.setCollectionBehavior(
            NSWindowCollectionBehavior::CanJoinAllSpaces
                | NSWindowCollectionBehavior::Stationary
                | NSWindowCollectionBehavior::IgnoresCycle
                | NSWindowCollectionBehavior::FullScreenAuxiliary,
        );
        if let Some(view) = window.contentView() {
            view.setWantsLayer(true);
            if let Some(layer) = view.layer() {
                // whole pixels, never blurred
                layer.setMagnificationFilter(unsafe { kCAFilterNearest });
            }
        }
        self.wins.push(Some(Win { window, shown: false }));
        self.wins.len() - 1
    }

    fn show(&mut self, i: usize, canvas: &Canvas, x: i32, y: i32) {
        let top = self.top();
        let Some(Some(win)) = self.wins.get_mut(i) else { return };
        let (w, h) = (canvas.w.max(1), canvas.h.max(1));
        let frame = CGRect { origin: CGPoint { x: x as f64, y: top - (y + h) as f64 }, size: CGSize { width: w as f64, height: h as f64 } };
        win.window.setFrame_display(frame, false);
        if let (Some(view), Some(img)) = (win.window.contentView(), image(w as usize, h as usize, &canvas.px)) {
            if let Some(layer) = view.layer() {
                let obj: &AnyObject = &img;
                unsafe { layer.setContents(Some(obj)) };
            }
        }
        if !win.shown {
            win.shown = true;
            win.window.orderFrontRegardless();
        }
    }

    fn move_to(&mut self, i: usize, x: i32, y: i32) {
        let top = self.top();
        if let Some(Some(win)) = self.wins.get(i) {
            let h = win.window.frame().size.height;
            win.window.setFrameOrigin(CGPoint { x: x as f64, y: top - y as f64 - h });
        }
    }

    fn set_visible(&mut self, i: usize, on: bool) {
        let Some(Some(win)) = self.wins.get_mut(i) else { return };
        if win.shown == on {
            return;
        }
        win.shown = on;
        if on {
            win.window.orderFrontRegardless();
        } else {
            win.window.orderOut(None);
        }
    }

    fn set_clickable(&mut self, i: usize, on: bool) {
        if let Some(Some(win)) = self.wins.get(i) {
            win.window.setIgnoresMouseEvents(!on);
        }
    }

    fn raise(&mut self, i: usize) {
        if let Some(Some(win)) = self.wins.get(i) {
            win.window.orderFrontRegardless();
        }
    }

    fn close(&mut self, i: usize) {
        if let Some(Some(win)) = self.wins.get_mut(i).map(Option::take) {
            win.window.orderOut(None);
            win.window.close();
        }
    }

    fn pointer(&mut self) -> Pointer {
        let p = NSEvent::mouseLocation();
        let buttons = NSEvent::pressedMouseButtons();
        Pointer { x: p.x.round() as i32, y: (self.top() - p.y).round() as i32, left: buttons & 1 != 0, right: buttons & 2 != 0 }
    }

    fn displays(&mut self) -> Vec<Display> {
        // the first screen in the list is always the one with the menu bar
        let top = self.top();
        let screens = NSScreen::screens(self.mtm);
        screens
            .iter()
            .enumerate()
            .map(|(i, s)| {
                let v = s.visibleFrame();
                let y = top - (v.origin.y + v.size.height);
                Display { x: v.origin.x as i32, y: y as i32, w: v.size.width as i32, h: v.size.height as i32, main: i == 0 }
            })
            .collect()
    }

    fn floor_at(&mut self, x: i32, y: i32, size: u32) -> Floor {
        let top = self.top();
        let (px, py) = (x as f64, top - y as f64);
        let screens = NSScreen::screens(self.mtm);
        let mut best = None;
        for s in screens.iter() {
            let f = s.frame();
            let inside = px >= f.origin.x && px < f.origin.x + f.size.width && py >= f.origin.y && py < f.origin.y + f.size.height;
            if inside || best.is_none() {
                best = Some(s.visibleFrame());
            }
            if inside {
                break;
            }
        }
        let v = best.unwrap_or(CGRect { origin: CGPoint { x: 0.0, y: 0.0 }, size: CGSize { width: 1440.0, height: 900.0 } });
        // window sizes are in points, and Retina screens draw each point
        // with whole pixels, so the art stays crisp without a DPI factor
        Floor {
            left: v.origin.x as f32,
            right: (v.origin.x + v.size.width) as f32,
            y: (top - v.origin.y) as f32,
            scale: size.max(1) as f32,
        }
    }

    fn idle_secs(&mut self) -> f32 {
        // any key, click or move
        CGEventSource::seconds_since_last_event_type(CGEventSourceStateID::CombinedSessionState, CGEventType(u32::MAX)) as f32
    }

    fn foreground_app(&mut self) -> Option<(String, String)> {
        let app = NSWorkspace::sharedWorkspace().frontmostApplication()?;
        if app.processIdentifier() as u32 == std::process::id() {
            return None;
        }
        let name = app.localizedName().map(|n| n.to_string()).unwrap_or_default();
        let path = app.bundleURL().and_then(|u| u.path()).map(|p| p.to_string()).unwrap_or_default();
        // window titles need the screen recording permission, which a desk
        // pet has no business asking for: the program alone has to do
        Some((format!("{path}/{name}"), String::new()))
    }

    fn front_window(&mut self) -> Option<Option<(i32, i32, i32)>> {
        let Some(app) = NSWorkspace::sharedWorkspace().frontmostApplication() else { return Some(None) };
        let pid = app.processIdentifier();
        if pid as u32 == std::process::id() {
            return None;
        }
        // just where the windows are: no titles, so no screen recording permission
        let options = CGWindowListOption::OptionOnScreenOnly | CGWindowListOption::ExcludeDesktopElements;
        let Some(list) = CGWindowListCopyWindowInfo(options, kCGNullWindowID) else { return Some(None) };
        let visible = NSScreen::mainScreen(self.mtm).map(|s| s.visibleFrame().size.height).unwrap_or(f64::MAX);
        // front to back, so the first normal window of the app in front is the one
        Some(
            front_of(&list, pid as i64)
                .filter(|r| r.origin.y > 64.0 && r.size.width >= 120.0 && r.size.height < visible - 4.0)
                .map(|r| (r.origin.x as i32, r.origin.y as i32, (r.origin.x + r.size.width) as i32)),
        )
    }

    fn fullscreen(&mut self) -> bool {
        false
    }

    fn attention(&mut self) -> bool {
        false
    }

    fn tray_size(&self) -> usize {
        TRAY_SIZE
    }

    fn set_tray(&mut self, px: &[u32], tip: &str) {
        let Some(button) = self.status.button(self.mtm) else { return };
        // the canvas holds straight colour; the menu bar wants it premultiplied
        let pre: Vec<u32> = px
            .iter()
            .map(|&p| {
                let a = p >> 24;
                let m = |s: u32| (((p >> s) & 0xff) * a / 255) << s;
                (a << 24) | m(16) | m(8) | m(0)
            })
            .collect();
        if let Some(img) = image(TRAY_SIZE, TRAY_SIZE, &pre) {
            img.setSize(CGSize { width: 18.0, height: 18.0 });
            button.setImage(Some(&img));
        }
        button.setToolTip(Some(&NSString::from_str(tip)));
    }

    fn set_menu(&mut self, items: &[Item]) {
        self.cmds.clear();
        self.menu.removeAllItems();
        let menu = self.menu.clone();
        self.add_items(&menu, items);
    }

    fn popup_menu(&mut self) {
        let at = NSEvent::mouseLocation();
        self.menu.popUpMenuPositioningItem_atLocation_inView(None, at, None);
    }

    fn refresh_at(&mut self, x: i32, y: i32) -> Option<f32> {
        let top = self.top();
        let (px, py) = (x as f64, top - y as f64);
        let screens = NSScreen::screens(self.mtm);
        let mut pick = screens.firstObject()?;
        for s in screens.iter() {
            let f = s.frame();
            if px >= f.origin.x && px < f.origin.x + f.size.width && py >= f.origin.y && py < f.origin.y + f.size.height {
                pick = s;
                break;
            }
        }
        // only macOS 12 and later can say
        let known: bool = unsafe { msg_send![&*pick, respondsToSelector: sel!(maximumFramesPerSecond)] };
        known.then(|| pick.maximumFramesPerSecond() as f32).filter(|hz| *hz >= 20.0)
    }

    fn saving_power(&mut self) -> bool {
        let info = NSProcessInfo::processInfo();
        let known: bool = unsafe { msg_send![&*info, respondsToSelector: sel!(isLowPowerModeEnabled)] };
        known && info.isLowPowerModeEnabled()
    }

    fn pump(&mut self, until: Instant) -> Vec<Cmd> {
        loop {
            let left = until.saturating_duration_since(Instant::now());
            let date = NSDate::dateWithTimeIntervalSinceNow(left.as_secs_f64());
            let event = unsafe {
                self.app.nextEventMatchingMask_untilDate_inMode_dequeue(NSEventMask::Any, Some(&date), NSDefaultRunLoopMode, true)
            };
            match event {
                Some(e) => self.app.sendEvent(&e),
                None => break,
            }
            if PICKED.with(|p| !p.borrow().is_empty()) {
                break;
            }
        }
        let tags = PICKED.with(|p| std::mem::take(&mut *p.borrow_mut()));
        tags.into_iter().filter_map(|t| self.cmds.get(t as usize).copied()).collect()
    }
}

/// The bounds of the frontmost ordinary window owned by `pid`, top-left
/// origin, in points.
fn front_of(list: &CFArray, pid: i64) -> Option<CGRect> {
    // SAFETY: the window list is an array of dictionaries, and the keys
    // looked up here hold numbers and a bounds dictionary, as documented
    unsafe {
        let get = |dict: &CFDictionary, key: &CFString| {
            let v = dict.value(key as *const CFString as *const c_void);
            (!v.is_null()).then_some(v)
        };
        let number = |dict: &CFDictionary, key: &CFString| get(dict, key).and_then(|v| (*(v as *const CFNumber)).as_i64());
        for i in 0..list.count() {
            let item = list.value_at_index(i);
            if item.is_null() {
                continue;
            }
            let dict = &*(item as *const CFDictionary);
            if number(dict, kCGWindowOwnerPID) != Some(pid) || number(dict, kCGWindowLayer) != Some(0) {
                continue;
            }
            let Some(bounds) = get(dict, kCGWindowBounds) else { continue };
            let mut r = CGRect::default();
            if CGRectMakeWithDictionaryRepresentation(Some(&*(bounds as *const CFDictionary)), &mut r) {
                return Some(r);
            }
        }
    }
    None
}
