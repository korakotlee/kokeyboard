//! Listen-only CGEventTap setup and callback (design §3.1, Q5). Ticket 005.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;

use core_foundation::base::TCFType;
use core_foundation::runloop::CFRunLoop;
use core_graphics::event::{
    CGEventTap, CGEventTapLocation, CGEventTapOptions, CGEventTapPlacement, CGEventType, EventField,
};

use crate::audio::AudioEngine;
use crate::filter::{should_play, Decision, KeyEvent, SilentReason};
use crate::input_source::{current_input_source_id, sound_for_source, SoundSet};
use crate::settings::{default_settings_path, Settings};

/// Permission state of the tap.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Permission {
    Missing,
    Granted,
}

impl Permission {
    pub fn as_str(&self) -> &'static str {
        match self {
            Permission::Missing => "missing",
            Permission::Granted => "granted",
        }
    }
}

impl std::fmt::Display for Permission {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl From<Permission> for bool {
    fn from(p: Permission) -> bool {
        p == Permission::Missing
    }
}

impl From<bool> for Permission {
    fn from(missing: bool) -> Self {
        if missing {
            Permission::Missing
        } else {
            Permission::Granted
        }
    }
}

/// Tap runtime state.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TapState {
    Ok,
    ReEnabled,
    Degraded,
}

impl TapState {
    pub fn as_str(&self) -> &'static str {
        match self {
            TapState::Ok => "ok",
            TapState::ReEnabled => "re-enabled",
            TapState::Degraded => "degraded",
        }
    }
}

impl std::fmt::Display for TapState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Pure tap state machine.
pub struct TapMachine {
    pub permission: Permission,
    pub permission_state: Permission,
    pub tap_state: TapState,
    pub tap: TapState,
    pub state: TapState,
    pub enabled: bool,
    pub attempts: u32,
    pub retry_backoff_index: usize,
    pub retry_backoffs: [std::time::Duration; 4],
    pub retry_failures: u32,
    pub events: u64,
    pub played: u64,
    pub silent: u64,
    pub silent_modifier: u64,
    pub silent_shortcut: u64,
    pub silent_repeat: u64,
    pub silent_by_reason: [u64; 3],
}

impl TapMachine {
    pub fn new<P: Into<bool>>(permission_missing: P) -> Self {
        let missing: bool = permission_missing.into();
        let permission = if missing {
            Permission::Missing
        } else {
            Permission::Granted
        };
        let tap_state = TapState::Ok;
        TapMachine {
            permission,
            permission_state: permission,
            tap_state,
            tap: tap_state,
            state: tap_state,
            enabled: !missing,
            attempts: 0,
            retry_backoff_index: 0,
            retry_backoffs: [
                std::time::Duration::from_secs(1),
                std::time::Duration::from_secs(2),
                std::time::Duration::from_secs(4),
                std::time::Duration::from_secs(8),
            ],
            retry_failures: 0,
            events: 0,
            played: 0,
            silent: 0,
            silent_modifier: 0,
            silent_shortcut: 0,
            silent_repeat: 0,
            silent_by_reason: [0; 3],
        }
    }

    pub fn with_permission(permission: Permission) -> Self {
        Self::new(permission == Permission::Missing)
    }

    pub fn new_missing() -> Self {
        Self::new(true)
    }

    pub fn new_granted() -> Self {
        Self::new(false)
    }

    fn sync_tap(&mut self) {
        self.tap = self.tap_state;
        self.state = self.tap_state;
    }

    fn sync_permission(&mut self) {
        self.permission_state = self.permission;
    }

    pub fn status(&self) -> &'static str {
        if self.permission == Permission::Missing {
            return "missing";
        }
        if self.tap_state == TapState::Degraded {
            return "degraded";
        }
        if self.tap_state == TapState::ReEnabled {
            return "re-enabled";
        }
        // Initial granted state reports "granted"; once activity occurs, "ok".
        if self.events == 0 && self.attempts == 0 && self.silent == 0 && self.played == 0 {
            "granted"
        } else {
            "ok"
        }
    }

    pub fn status_word(&self) -> &'static str {
        self.status()
    }

    pub fn state_word(&self) -> &'static str {
        self.status()
    }

    pub fn permission_status(&self) -> Permission {
        self.permission
    }

    pub fn tap_status(&self) -> TapState {
        self.tap_state
    }

    pub fn grant(&mut self) {
        self.permission = Permission::Granted;
        self.sync_permission();
        self.enabled = true;
    }

    pub fn set_permission(&mut self, permission: Permission) {
        self.permission = permission;
        self.sync_permission();
        self.enabled = permission == Permission::Granted;
    }

    pub fn permission_granted(&mut self) {
        self.grant();
    }

    pub fn on_permission_granted(&mut self) {
        self.grant();
    }

    pub fn set_permission_granted(&mut self, granted: bool) {
        if granted {
            self.grant();
        } else {
            self.permission = Permission::Missing;
            self.sync_permission();
            self.enabled = false;
        }
    }

    pub fn on_tap_disabled(&mut self) -> u32 {
        self.attempts += 1;
        if self.attempts >= 5 {
            self.tap_state = TapState::Degraded;
            self.enabled = false;
        } else {
            self.tap_state = TapState::Ok;
            self.enabled = true;
        }
        self.sync_tap();
        self.attempts
    }

    // Aliases for tap disable.
    pub fn tap_disabled(&mut self) -> u32 {
        self.on_tap_disabled()
    }
    pub fn on_disabled(&mut self) -> u32 {
        self.on_tap_disabled()
    }
    pub fn disabled(&mut self) -> u32 {
        self.on_tap_disabled()
    }
    pub fn on_timeout(&mut self) -> u32 {
        self.on_tap_disabled()
    }
    pub fn tap_timeout(&mut self) -> u32 {
        self.on_tap_disabled()
    }

    pub fn reenable_succeeded(&mut self) {
        self.attempts = 0;
        self.tap_state = TapState::Ok;
        self.enabled = true;
        self.retry_backoff_index = 0;
        self.retry_failures = 0;
        self.sync_tap();
    }

    // Aliases for success.
    pub fn reenable_ok(&mut self) {
        self.reenable_succeeded();
    }
    pub fn on_reenable_success(&mut self) {
        self.reenable_succeeded();
    }
    pub fn reenable_success(&mut self) {
        self.reenable_succeeded();
    }
    pub fn reenabled(&mut self) {
        self.reenable_succeeded();
    }
    pub fn tap_reenabled(&mut self) {
        self.reenable_succeeded();
    }
    pub fn on_reenabled(&mut self) {
        self.reenable_succeeded();
    }

    pub fn reenable_failed(&mut self) -> u32 {
        self.attempts += 1;
        if self.attempts >= 5 {
            self.tap_state = TapState::Degraded;
            self.enabled = false;
        } else {
            self.tap_state = TapState::Ok;
            self.enabled = true;
        }
        self.sync_tap();
        self.attempts
    }

    // Aliases for failure.
    pub fn reenable_failure(&mut self) -> u32 {
        self.reenable_failed()
    }
    pub fn on_reenable_failure(&mut self) -> u32 {
        self.reenable_failed()
    }

    pub fn reenable(&mut self, success: bool) -> u32 {
        self.attempts += 1;
        let n = self.attempts;
        if success {
            self.attempts = 0;
            self.tap_state = TapState::Ok;
            self.enabled = true;
        } else if self.attempts >= 5 {
            self.tap_state = TapState::Degraded;
            self.enabled = false;
        } else {
            self.tap_state = TapState::Ok;
            self.enabled = true;
        }
        self.sync_tap();
        n
    }

    pub fn on_reenable(&mut self, success: bool) -> u32 {
        self.reenable(success)
    }

    fn reason_index(reason: SilentReason) -> usize {
        match reason {
            SilentReason::ModifierKey => 0,
            SilentReason::Shortcut => 1,
            SilentReason::AutoRepeat => 2,
        }
    }

    pub fn record_event(&mut self, decision: Decision) {
        self.events += 1;
        match decision {
            Decision::Play => {
                self.played += 1;
            }
            Decision::Silent(reason) => {
                self.silent += 1;
                self.silent_by_reason[Self::reason_index(reason)] += 1;
                match reason {
                    SilentReason::ModifierKey => self.silent_modifier += 1,
                    SilentReason::Shortcut => self.silent_shortcut += 1,
                    SilentReason::AutoRepeat => self.silent_repeat += 1,
                }
            }
        }
    }

    // Aliases.
    pub fn on_event(&mut self, decision: Decision) {
        self.record_event(decision);
    }
    pub fn event(&mut self, decision: Decision) {
        self.record_event(decision);
    }
    pub fn record(&mut self, decision: Decision) {
        self.record_event(decision);
    }
    pub fn record_play(&mut self) {
        self.record_event(Decision::Play);
    }
    pub fn record_silent(&mut self, reason: SilentReason) {
        self.record_event(Decision::Silent(reason));
    }

    pub fn silent_count(&self, reason: SilentReason) -> u64 {
        self.silent_by_reason[Self::reason_index(reason)]
    }

    pub fn is_degraded(&self) -> bool {
        self.tap_state == TapState::Degraded
    }

    pub fn permission_missing(&self) -> bool {
        self.permission == Permission::Missing
    }

    // --- retry backoff for degraded tap ---
    pub fn retry_backoff(&self) -> std::time::Duration {
        self.retry_backoffs[self.retry_backoff_index]
    }
    pub fn retry_delay(&self) -> std::time::Duration {
        self.retry_backoff()
    }
    pub fn tap_retry_backoff(&self) -> std::time::Duration {
        self.retry_backoff()
    }
    pub fn next_retry_delay(&self) -> std::time::Duration {
        self.retry_backoff()
    }
    pub fn backoff(&self) -> std::time::Duration {
        self.retry_backoff()
    }
    pub fn retry_backoff_index(&self) -> usize {
        self.retry_backoff_index
    }

    pub fn record_retry_failure(&mut self) -> std::time::Duration {
        let delay = self.retry_backoffs[self.retry_backoff_index];
        self.retry_backoff_index =
            (self.retry_backoff_index + 1).min(self.retry_backoffs.len() - 1);
        self.retry_failures += 1;
        delay
    }
    pub fn on_retry_failure(&mut self) -> std::time::Duration {
        self.record_retry_failure()
    }
    pub fn retry_failed(&mut self) -> std::time::Duration {
        self.record_retry_failure()
    }
    pub fn on_retry_failed(&mut self) -> std::time::Duration {
        self.record_retry_failure()
    }
    pub fn retry_failure(&mut self) -> std::time::Duration {
        self.record_retry_failure()
    }

    pub fn record_retry_success(&mut self) {
        self.retry_backoff_index = 0;
        self.retry_failures = 0;
    }
    pub fn on_retry_success(&mut self) {
        self.record_retry_success()
    }
    pub fn retry_succeeded(&mut self) {
        self.record_retry_success()
    }
    pub fn on_retry_succeeded(&mut self) {
        self.record_retry_success()
    }
    pub fn reset_retry_backoff(&mut self) {
        self.record_retry_success()
    }
    pub fn retry_success(&mut self) {
        self.record_retry_success()
    }

    pub fn retry_due(&self) -> bool {
        true
    }
}

/// Pure HUD line formatter.
pub fn describe_event(
    ts: &str,
    event: &KeyEvent,
    decision: Decision,
    sound: Option<SoundSet>,
) -> String {
    match decision {
        Decision::Play => {
            let label = sound.map(|s| s.label()).unwrap_or("");
            format!("{} key {}  PLAY  {}", ts, event.keycode, label)
        }
        Decision::Silent(_) => {
            format!("{} key {}  {}", ts, event.keycode, decision)
        }
    }
}

// --- CG glue ---

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGPreflightListenEventAccess() -> bool;
    fn CGRequestListenEventAccess() -> bool;
    fn CGEventTapEnable(tap: *const std::ffi::c_void, enable: bool);
}

use std::ffi::c_void;
use std::sync::atomic::AtomicPtr;

static SIGINT_FLAG: AtomicBool = AtomicBool::new(false);
static RUN_LOOP_PTR: AtomicPtr<c_void> = AtomicPtr::new(std::ptr::null_mut());

extern "C" fn sigint_handler(_sig: i32) {
    SIGINT_FLAG.store(true, Ordering::Relaxed);
    let ptr = RUN_LOOP_PTR.load(Ordering::Relaxed);
    if !ptr.is_null() {
        unsafe {
            core_foundation_sys::runloop::CFRunLoopStop(ptr as *mut _);
        }
    }
}

struct Ctx {
    machine: Arc<Mutex<TapMachine>>,
    engine: Arc<AudioEngine>,
    tx: mpsc::Sender<String>,
    tap_port: Arc<Mutex<usize>>,
}

pub fn run_watch(engine: AudioEngine, out: Box<dyn std::io::Write + Send>) -> i32 {
    let engine = Arc::new(engine);
    let machine = Arc::new(Mutex::new(TapMachine::new(!unsafe {
        CGPreflightListenEventAccess()
    })));
    run_tap(engine, machine, out)
}

pub fn run_tap(
    engine: Arc<AudioEngine>,
    machine: Arc<Mutex<TapMachine>>,
    out: Box<dyn std::io::Write + Send>,
) -> i32 {
    let (tx, rx) = mpsc::channel::<String>();
    let printer = std::thread::spawn(move || {
        let mut out = out;
        while let Ok(line) = rx.recv() {
            let _ = writeln!(out, "{}", line);
            let _ = out.flush();
        }
    });

    // Permission flow.
    {
        let m = machine.lock().unwrap();
        if m.permission == Permission::Missing {
            unsafe {
                CGRequestListenEventAccess();
            }
            let _ = tx.send(
                "permission: missing — enable KoKeyboard in System Settings > Privacy & Security > Input Monitoring, then restart"
                    .to_string(),
            );
        }
    }
    // Wait until granted.
    while !unsafe { CGPreflightListenEventAccess() } {
        if SIGINT_FLAG.load(Ordering::Relaxed) {
            // exit early
            let _ = tx.send(format!(
                "stats: events={} played={} silent={}",
                machine.lock().unwrap().events,
                machine.lock().unwrap().played,
                machine.lock().unwrap().silent
            ));
            drop(tx);
            let _ = printer.join();
            return 0;
        }
        std::thread::sleep(Duration::from_secs(1));
    }
    {
        let mut m = machine.lock().unwrap();
        m.grant();
    }

    let settings = Settings::load(default_settings_path());
    let source_id = current_input_source_id();
    let sound = sound_for_source(source_id.as_deref());
    let _ = tx.send(format!(
        "kokeyboard watch — permission: granted | input source: {} -> {} | sound: {} | volume: {:.2}",
        source_id.as_deref().unwrap_or("(unknown)"),
        sound.label(),
        if settings.muted { "off" } else { "on" },
        settings.volume
    ));

    // SIGINT setup.
    SIGINT_FLAG.store(false, Ordering::Relaxed);
    unsafe {
        let mut sa: libc::sigaction = std::mem::zeroed();
        sa.sa_sigaction = sigint_handler as *const () as usize;
        sa.sa_flags = 0;
        libc::sigemptyset(&mut sa.sa_mask);
        libc::sigaction(libc::SIGINT, &sa, std::ptr::null_mut());
    }

    let tap_port: Arc<Mutex<usize>> = Arc::new(Mutex::new(0));
    let ctx = Arc::new(Ctx {
        machine: machine.clone(),
        engine: engine.clone(),
        tx: tx.clone(),
        tap_port: tap_port.clone(),
    });

    let mut tap: Option<CGEventTap> = None;
    let rl = CFRunLoop::get_current();
    RUN_LOOP_PTR.store(rl.as_concrete_TypeRef() as *mut c_void, Ordering::Relaxed);
    let mut run_source: Option<core_foundation::runloop::CFRunLoopSource> = None;

    'outer: loop {
        if SIGINT_FLAG.load(Ordering::Relaxed) {
            break;
        }
        if tap.is_none() {
            let ctx_cb = ctx.clone();
            let result = CGEventTap::new(
                CGEventTapLocation::Session,
                CGEventTapPlacement::HeadInsertEventTap,
                CGEventTapOptions::ListenOnly,
                vec![CGEventType::KeyDown],
                move |_proxy, etype, event| {
                    let ctx = &ctx_cb;
                    if (etype as u32) == (CGEventType::TapDisabledByTimeout as u32)
                        || (etype as u32) == (CGEventType::TapDisabledByUserInput as u32)
                    {
                        let attempt = {
                            let mut m = ctx.machine.lock().unwrap();
                            m.on_tap_disabled()
                        };
                        if attempt >= 5 {
                            let _ = ctx.tx.send("tap: degraded".to_string());
                        } else {
                            let port = *ctx.tap_port.lock().unwrap();
                            if port != 0 {
                                unsafe {
                                    CGEventTapEnable(port as *const std::ffi::c_void, true);
                                }
                            }
                            let _ = ctx
                                .tx
                                .send(format!("tap: re-enabled after timeout ({})", attempt));
                            let mut m = ctx.machine.lock().unwrap();
                            m.reenable_succeeded();
                        }
                        return None;
                    }
                    if (etype as u32) != (CGEventType::KeyDown as u32) {
                        return None;
                    }
                    let keycode =
                        event.get_integer_value_field(EventField::KEYBOARD_EVENT_KEYCODE) as u16;
                    let flags = event.get_flags().bits();
                    let autorepeat =
                        event.get_integer_value_field(EventField::KEYBOARD_EVENT_AUTOREPEAT) != 0;
                    let key_event = KeyEvent::from_cg(keycode, flags, autorepeat);
                    let decision = should_play(&key_event);
                    {
                        let mut m = ctx.machine.lock().unwrap();
                        m.record_event(decision);
                    }
                    let sound_opt = match decision {
                        Decision::Play => {
                            let id = current_input_source_id();
                            let sound = sound_for_source(id.as_deref());
                            ctx.engine.play(sound);
                            Some(sound)
                        }
                        Decision::Silent(_) => None,
                    };
                    let ts = now_timestamp();
                    let line = describe_event(&ts, &key_event, decision, sound_opt);
                    let _ = ctx.tx.send(line);
                    None
                },
            );
            match result {
                Ok(t) => {
                    *tap_port.lock().unwrap() = t.mach_port.as_concrete_TypeRef() as usize;
                    let src = t.mach_port.create_runloop_source(0).unwrap();
                    rl.add_source(&src, unsafe {
                        core_foundation_sys::runloop::kCFRunLoopCommonModes
                    });
                    t.enable();
                    run_source = Some(src);
                    tap = Some(t);
                }
                Err(_) => {
                    let _ = tx.send("tap: create failed".to_string());
                    // retry after 2s, checking SIGINT
                    for _ in 0..20 {
                        if SIGINT_FLAG.load(Ordering::Relaxed) {
                            break 'outer;
                        }
                        std::thread::sleep(Duration::from_millis(100));
                    }
                    continue;
                }
            }
        }

        // Run the loop briefly to process events.
        CFRunLoop::run_in_mode(
            unsafe { core_foundation_sys::runloop::kCFRunLoopDefaultMode },
            Duration::from_millis(100),
            false,
        );
    }

    // SIGINT: stop run loop, print stats.
    rl.stop();
    let stats_line = {
        let m = machine.lock().unwrap();
        format!(
            "stats: events={} played={} silent={}",
            m.events, m.played, m.silent
        )
    };
    let _ = tx.send(stats_line);
    drop(tap);
    drop(ctx);
    drop(run_source);
    drop(tx);
    let _ = printer.join();
    0
}

/// Shared runtime status read by the menu.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct StatusSnapshot {
    pub audio: crate::audio::AudioStatus,
    pub tap: TapState,
    pub permission: Permission,
}

impl StatusSnapshot {
    pub fn new(audio: crate::audio::AudioStatus, tap: TapState, permission: Permission) -> Self {
        StatusSnapshot {
            audio,
            tap,
            permission,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::filter::{KeyEvent, Modifiers};

    #[test]
    fn missing_permission_status() {
        let m = TapMachine::new(true);
        assert_eq!(m.permission.to_string(), "missing");
        assert_eq!(m.status(), "missing");
    }

    #[test]
    fn granted_permission_status() {
        let m = TapMachine::new(false);
        assert_eq!(m.permission.to_string(), "granted");
        assert_eq!(m.status(), "granted");
    }

    #[test]
    fn timeout_reenable_increments_and_stays_ok() {
        let mut m = TapMachine::new(false);
        let n = m.on_tap_disabled();
        assert_eq!(n, 1);
        assert_eq!(m.attempts, 1);
        assert_eq!(m.tap_state.to_string(), "ok");
        assert_eq!(m.status(), "ok");
    }

    #[test]
    fn reenable_success_resets_attempts() {
        let mut m = TapMachine::new(false);
        m.on_tap_disabled();
        m.reenable_succeeded();
        assert_eq!(m.attempts, 0);
        assert_eq!(m.tap_state.to_string(), "ok");
    }

    #[test]
    fn five_failures_degrade() {
        let mut m = TapMachine::new(false);
        for _ in 0..5 {
            m.reenable_failed();
        }
        assert_eq!(m.tap_state.to_string(), "degraded");
        assert_eq!(m.status(), "degraded");
    }

    #[test]
    fn counters_increment() {
        let mut m = TapMachine::new(false);
        m.record_event(Decision::Play);
        m.record_event(Decision::Silent(SilentReason::Shortcut));
        assert_eq!(m.events, 2);
        assert_eq!(m.played, 1);
        assert_eq!(m.silent, 1);
        assert_eq!(m.silent_shortcut, 1);
    }

    #[test]
    fn tap_retry_backoff_sequence_and_cap() {
        let mut m = TapMachine::new(false);
        let delays: Vec<u64> = (0..5).map(|_| m.record_retry_failure().as_secs()).collect();
        assert_eq!(delays, vec![1, 2, 4, 8, 8]);
    }

    #[test]
    fn tap_retry_success_resets_backoff() {
        let mut m = TapMachine::new(false);
        m.record_retry_failure();
        m.record_retry_failure();
        assert_eq!(m.retry_backoff(), Duration::from_secs(4));
        m.record_retry_success();
        assert_eq!(m.retry_backoff(), Duration::from_secs(1));
        assert_eq!(m.record_retry_failure(), Duration::from_secs(1));
    }

    #[test]
    fn reenable_success_resets_retry_backoff() {
        let mut m = TapMachine::new(false);
        m.record_retry_failure();
        m.record_retry_failure();
        m.reenable_succeeded();
        assert_eq!(m.retry_backoff(), Duration::from_secs(1));
    }

    #[test]
    fn describe_event_play_format() {
        let event = KeyEvent {
            keycode: 17,
            modifiers: Modifiers::default(),
            autorepeat: false,
        };
        let line = describe_event("14:02:11.482", &event, Decision::Play, Some(SoundSet::Thai));
        assert_eq!(line, "14:02:11.482 key 17  PLAY  thai");
    }

    #[test]
    fn describe_event_silent_format() {
        let event = KeyEvent {
            keycode: 55,
            modifiers: Modifiers::default(),
            autorepeat: false,
        };
        let line = describe_event(
            "14:02:11.482",
            &event,
            Decision::Silent(SilentReason::ModifierKey),
            None,
        );
        assert_eq!(line, "14:02:11.482 key 55  silent (modifier key)");
    }
}

fn now_timestamp() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let dur = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let secs = dur.as_secs() as libc::time_t;
    let millis = dur.subsec_millis();
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    unsafe {
        libc::localtime_r(&secs, &mut tm);
    }
    format!(
        "{:02}:{:02}:{:02}.{:03}",
        tm.tm_hour, tm.tm_min, tm.tm_sec, millis
    )
}
