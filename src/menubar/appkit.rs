//! AppKit layer for the KoKeyboard menu bar item (ticket 007).

use std::cell::RefCell;
use std::ffi::c_void;
use std::path::PathBuf;
use std::sync::atomic::{AtomicPtr, Ordering};
use std::sync::{Arc, Mutex};

use core_foundation::base::TCFType;
use core_foundation::runloop::CFRunLoop;
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, ProtocolObject};
use objc2::{define_class, msg_send, sel, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{
    NSApplication, NSApplicationActivationPolicy, NSControlStateValueOff, NSControlStateValueOn,
    NSEventModifierFlags, NSMenu, NSMenuItem, NSSlider, NSStatusBar, NSStatusItem, NSTextField,
    NSView, NSWorkspace,
};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString, NSURL};

use crate::audio::AudioEngine;
use crate::menubar::model::MenuModel;
use crate::settings::{default_settings_path, Settings};
use crate::tap::{Permission, TapMachine};

unsafe impl objc2_app_kit::NSMenuDelegate for KoKeyboardDelegate {}
unsafe impl objc2_foundation::NSObjectProtocol for KoKeyboardDelegate {}

thread_local! {
    static DELEGATE: RefCell<Option<Retained<KoKeyboardDelegate>>> = const { RefCell::new(None) };
    static STATUS_ITEM: RefCell<Option<Retained<NSStatusItem>>> = const { RefCell::new(None) };
}

static ENGINE: Mutex<Option<Arc<AudioEngine>>> = Mutex::new(None);
static MACHINE: Mutex<Option<Arc<Mutex<TapMachine>>>> = Mutex::new(None);
static SETTINGS_PATH: Mutex<Option<PathBuf>> = Mutex::new(None);
static CURRENT_SETTINGS: Mutex<Settings> = Mutex::new(Settings {
    muted: false,
    volume: 0.5,
});
static STATUS_SNAPSHOT: Mutex<crate::tap::StatusSnapshot> =
    Mutex::new(crate::tap::StatusSnapshot {
        audio: crate::audio::AudioStatus::Ok,
        tap: crate::tap::TapState::Ok,
        permission: crate::tap::Permission::Granted,
    });
static LAST_VOLUME_SAVE: Mutex<Option<std::time::Instant>> = Mutex::new(None);
static MAIN_RUN_LOOP: AtomicPtr<c_void> = AtomicPtr::new(std::ptr::null_mut());

extern "C" fn run_sigint_handler(_sig: i32) {
    let ptr = MAIN_RUN_LOOP.load(Ordering::Relaxed);
    if !ptr.is_null() {
        unsafe {
            core_foundation_sys::runloop::CFRunLoopStop(ptr as *mut _);
        }
    }
}

define_class!(
    #[unsafe(super(objc2::runtime::NSObject))]
    #[thread_kind = MainThreadOnly]
    struct KoKeyboardDelegate;

    impl KoKeyboardDelegate {
        #[unsafe(method(menuWillOpen:))]
        fn menu_will_open(&self, _menu: &NSMenu) {
            // Retry permission/tap state before rebuilding.
            if unsafe { CGPreflightListenEventAccess() } {
                if let Some(machine) = MACHINE.lock().unwrap().clone() {
                    let mut m = machine.lock().unwrap();
                    m.grant();
                    if m.is_degraded() {
                        m.reenable_succeeded();
                    }
                }
                let mut snap = STATUS_SNAPSHOT.lock().unwrap();
                snap.permission = crate::tap::Permission::Granted;
                snap.tap = crate::tap::TapState::Ok;
            }
            unsafe { rebuild_menu(); }
        }

        #[unsafe(method(menuDidClose:))]
        fn menu_did_close(&self, _menu: &NSMenu) {
            let settings = CURRENT_SETTINGS.lock().unwrap().clone();
            if let Some(path) = SETTINGS_PATH.lock().unwrap().clone() {
                let _ = settings.save(&path);
            }
            *LAST_VOLUME_SAVE.lock().unwrap() = None;
        }

        #[unsafe(method(toggleMute:))]
        fn toggle_mute(&self, _sender: &AnyObject) {
            let mut settings = CURRENT_SETTINGS.lock().unwrap().clone();
            settings.muted = !settings.muted;
            if let Some(engine) = ENGINE.lock().unwrap().clone() {
                engine.set_muted(settings.muted);
                if !settings.muted {
                    engine.set_volume(settings.volume);
                }
            }
            if settings.muted {
                eprintln!("mute -> on");
            } else {
                eprintln!("mute -> off");
            }
            if let Some(path) = SETTINGS_PATH.lock().unwrap().clone() {
                let _ = settings.save(&path);
            }
            *CURRENT_SETTINGS.lock().unwrap() = settings;
            unsafe { rebuild_menu(); }
        }

        #[unsafe(method(volumeChanged:))]
        fn volume_changed(&self, sender: &NSSlider) {
            let value = sender.doubleValue() as f32;
            if let Some(engine) = ENGINE.lock().unwrap().clone() {
                engine.set_volume(value);
            }
            let mut settings = CURRENT_SETTINGS.lock().unwrap().clone();
            settings.volume = value;
            let now = std::time::Instant::now();
            let should_save = LAST_VOLUME_SAVE
                .lock()
                .unwrap()
                .map(|last| now.duration_since(last).as_millis() >= 200)
                .unwrap_or(true);
            if should_save {
                if let Some(path) = SETTINGS_PATH.lock().unwrap().clone() {
                    let _ = settings.save(&path);
                }
                *LAST_VOLUME_SAVE.lock().unwrap() = Some(now);
            }
            *CURRENT_SETTINGS.lock().unwrap() = settings;
            eprintln!("volume -> {:.2}", value);
        }

        #[unsafe(method(previewEnglish:))]
        fn preview_english(&self, _sender: &AnyObject) {
            if let Some(engine) = ENGINE.lock().unwrap().clone() {
                engine.play(crate::input_source::SoundSet::English);
            }
        }

        #[unsafe(method(previewThai:))]
        fn preview_thai(&self, _sender: &AnyObject) {
            if let Some(engine) = ENGINE.lock().unwrap().clone() {
                engine.play(crate::input_source::SoundSet::Thai);
            }
        }

        #[unsafe(method(grantPermission:))]
        fn grant_permission(&self, _sender: &AnyObject) {
            if let Some(url) = NSURL::URLWithString(&NSString::from_str(
                "x-apple.systempreferences:com.apple.preference.security?Privacy_ListenEvent",
            )) {
                let workspace = NSWorkspace::sharedWorkspace();
                let _ = workspace.openURL(&url);
            }
        }

        #[unsafe(method(quitApp:))]
        fn quit_app(&self, _sender: &AnyObject) {
            eprintln!("quit");
            let mtm = MainThreadMarker::new().unwrap();
            let app = NSApplication::sharedApplication(mtm);
            app.terminate(None);
        }
    }
);

impl KoKeyboardDelegate {
    fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(());
        unsafe { msg_send![super(this), init] }
    }
}

unsafe fn rebuild_menu() {
    let mtm = match MainThreadMarker::new() {
        Some(m) => m,
        None => return,
    };
    let status_item = match STATUS_ITEM.with(|s| s.borrow().clone()) {
        Some(s) => s,
        None => return,
    };
    let menu = match status_item.menu(mtm) {
        Some(m) => m,
        None => return,
    };
    menu.removeAllItems();

    let settings = CURRENT_SETTINGS.lock().unwrap().clone();
    let snapshot = *STATUS_SNAPSHOT.lock().unwrap();
    let permission = if unsafe { CGPreflightListenEventAccess() } {
        Permission::Granted
    } else {
        Permission::Missing
    };
    let mut snapshot = snapshot;
    snapshot.permission = permission;
    let model = MenuModel::build_from_snapshot(settings.clone(), snapshot);

    let delegate = match DELEGATE.with(|d| d.borrow().clone()) {
        Some(d) => d,
        None => return,
    };

    use crate::input_source::SoundSet;
    use crate::menubar::model::MenuItemKind;

    for item in model.items() {
        if item.kind == MenuItemKind::Separator {
            menu.addItem(&NSMenuItem::separatorItem(mtm));
            continue;
        }
        let ns_item = NSMenuItem::new(mtm);
        ns_item.setTitle(&NSString::from_str(&item.label));
        ns_item.setEnabled(item.enabled);
        if item.checked {
            ns_item.setState(NSControlStateValueOn);
        } else {
            ns_item.setState(NSControlStateValueOff);
        }

        match item.kind {
            MenuItemKind::Preview => {
                let sel = if item.sound == Some(SoundSet::English) {
                    sel!(previewEnglish:)
                } else {
                    sel!(previewThai:)
                };
                ns_item.setAction(Some(sel));
                ns_item.setTarget(Some(&*delegate));
            }
            MenuItemKind::Mute => {
                ns_item.setAction(Some(sel!(toggleMute:)));
                ns_item.setTarget(Some(&*delegate));
                ns_item.setKeyEquivalent(&NSString::from_str("m"));
                ns_item.setKeyEquivalentModifierMask(NSEventModifierFlags::Command);
            }
            MenuItemKind::Volume => {
                let container = NSView::initWithFrame(
                    NSView::alloc(mtm),
                    NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(180.0, 22.0)),
                );
                let label = NSTextField::labelWithString(&NSString::from_str("Volume"), mtm);
                label.setFrame(NSRect::new(
                    NSPoint::new(20.0, 2.0),
                    NSSize::new(60.0, 18.0),
                ));
                container.addSubview(&label);
                let slider = NSSlider::initWithFrame(
                    NSSlider::alloc(mtm),
                    NSRect::new(NSPoint::new(82.0, 2.0), NSSize::new(90.0, 18.0)),
                );
                slider.setMinValue(0.0);
                slider.setMaxValue(1.0);
                slider.setDoubleValue(settings.volume as f64);
                slider.setContinuous(true);
                slider.setTarget(Some(&*delegate));
                slider.setAction(Some(sel!(volumeChanged:)));
                container.addSubview(&slider);
                ns_item.setView(Some(&container));
            }
            MenuItemKind::GrantPermission => {
                ns_item.setAction(Some(sel!(grantPermission:)));
                ns_item.setTarget(Some(&*delegate));
            }
            MenuItemKind::Quit => {
                ns_item.setAction(Some(sel!(quitApp:)));
                ns_item.setTarget(Some(&*delegate));
                ns_item.setKeyEquivalent(&NSString::from_str("q"));
                ns_item.setKeyEquivalentModifierMask(NSEventModifierFlags::Command);
            }
            _ => {}
        }
        menu.addItem(&ns_item);
    }
}

extern "C" {
    fn CGPreflightListenEventAccess() -> bool;
}

pub fn run_app() -> i32 {
    let mtm = match MainThreadMarker::new() {
        Some(m) => m,
        None => return 1,
    };

    let settings_path = default_settings_path();
    let settings = Settings::load(&settings_path);
    *CURRENT_SETTINGS.lock().unwrap() = settings.clone();
    *SETTINGS_PATH.lock().unwrap() = Some(settings_path.clone());

    let engine = match AudioEngine::start(settings.volume, settings.muted) {
        Ok(e) => Arc::new(e),
        Err(_) => return 3,
    };
    *ENGINE.lock().unwrap() = Some(engine.clone());

    let permission_missing = !unsafe { CGPreflightListenEventAccess() };
    let machine = Arc::new(Mutex::new(TapMachine::new(permission_missing)));
    *MACHINE.lock().unwrap() = Some(machine.clone());
    *STATUS_SNAPSHOT.lock().unwrap() = crate::tap::StatusSnapshot {
        audio: crate::audio::AudioStatus::Ok,
        tap: crate::tap::TapState::Ok,
        permission: if permission_missing {
            crate::tap::Permission::Missing
        } else {
            crate::tap::Permission::Granted
        },
    };

    let engine_tap = engine.clone();
    let machine_tap = machine.clone();
    std::thread::spawn(move || {
        crate::tap::run_tap(engine_tap, machine_tap, Box::new(std::io::sink()));
    });

    let delegate = KoKeyboardDelegate::new(mtm);
    DELEGATE.with(|d| *d.borrow_mut() = Some(delegate.clone()));

    let status_bar = NSStatusBar::systemStatusBar();
    let status_item = status_bar.statusItemWithLength(-1.0);

    #[allow(deprecated)]
    let image = {
        use objc2_app_kit::NSImage;
        let img = NSImage::initWithSize(mtm.alloc(), NSSize::new(18.0, 18.0));
        img.lockFocus();
        let path = objc2_app_kit::NSBezierPath::bezierPathWithRect(NSRect::new(
            NSPoint::new(4.0, 4.0),
            NSSize::new(10.0, 10.0),
        ));
        path.stroke();
        img.unlockFocus();
        img.setTemplate(true);
        img
    };
    if let Some(button) = status_item.button(mtm) {
        button.setImage(Some(&image));
    }

    let menu = NSMenu::new(mtm);
    status_item.setMenu(Some(&menu));
    menu.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));

    STATUS_ITEM.with(|s| *s.borrow_mut() = Some(status_item));

    unsafe {
        rebuild_menu();
    }

    let rl = CFRunLoop::get_current();
    MAIN_RUN_LOOP.store(rl.as_concrete_TypeRef() as *mut c_void, Ordering::Relaxed);
    unsafe {
        let mut sa: libc::sigaction = std::mem::zeroed();
        sa.sa_sigaction = run_sigint_handler as *const () as usize;
        sa.sa_flags = 0;
        libc::sigemptyset(&mut sa.sa_mask);
        libc::sigaction(libc::SIGINT, &sa, std::ptr::null_mut());
    }

    let app = NSApplication::sharedApplication(mtm);
    app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
    app.run();

    eprintln!("quit");
    0
}
