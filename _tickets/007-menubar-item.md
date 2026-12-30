**Type:** [x] UI / UX  |  [ ] Bug / Defect  |  [ ] Feature Request  |  [ ] Backend / Performance  |  [ ] External Integration
**Phase:** [ ] 1. Foundation & Tooling  |  [ ] 2. Domain Modeling & Core Architecture  |  [ ] 3. Vertical Slice / Tracer Bullet  |  [x] 4. MVP Feature Buildout  |  [ ] 5. Operational Readiness & Polish  |  [ ] 6. Hardening & Launch

**Status:** Open
**Depends on:** 005, 006
**Design reference:** `docs/kokeyboard-design.md` §3.5 (Q3), §6

---

### 1. Summary
Add the normal app mode `kokeyboard run`: a macOS menu bar item (NSStatusItem) with a template icon, sound preview rows, Mute/Unmute, volume slider, layout legend, Input Monitoring status, and Quit. It runs the event tap and audio engine from 005 with settings from 006.

### 2. Context & Problem
* **Current Behavior:** Only the headless `watch` CLI exists; mute and volume can only be changed by editing settings and restarting.
* **Expected Behavior:** Start `kokeyboard run` → an icon appears in the menu bar. The menu looks and behaves as designed in §3.5. Toggling Mute and moving the slider change the sound at once and are saved. Quit stops the app cleanly.

### 3. Acceptance Criteria
- [ ] `kokeyboard run` (also the default when no subcommand is given) shows an `NSStatusItem` with a template image (drawn in code: a simple key glyph; adapts to light/dark menu bar).
- [ ] Menu content, top to bottom:
  1. `KoKeyboard` (disabled header);
  2. `English — click` and `Thai — thock` preview rows: selecting one plays that sound once, ignoring mute;
  3. separator;
  4. `Mute sound` checkbox with `⌘M` shortcut (label becomes unchanged; checkbox state shows mute; title shows `Mute sound` always);
  5. `Volume` submenu/item holding a horizontal `NSSlider` (0–1, default 0.5); disabled while muted;
  6. separator;
  7. `Layout: English = click, Thai = thock, Other = neutral` (disabled info line);
  8. `Input Monitoring: OK` (disabled info line), or `Input Monitoring: missing` plus an active `Grant Input Monitoring…` row that opens `x-apple.systempreferences:com.apple.preference.security?Privacy_ListenEvent`;
  9. separator;
  10. `Quit KoKeyboard` (`⌘Q`).
- [ ] Mute toggle: updates engine immediately, saves settings, disables the slider; unmute enables it and restores saved volume.
- [ ] Slider change: updates engine volume immediately, saves (debounced to one save per 200 ms while dragging; final value always saved).
- [ ] `run` uses the same tap + event handling as `watch` (`TapMachine`, filter, map). If permission is missing, the app still shows the menu item with the missing-permission rows; it retries the tap when the menu is opened.
- [ ] Quit (menu or ⌘Q) exits with code 0; the agent then restarts it in 008 (KeepAlive), so Quit is for dev/manual runs only — note this in the README (009).
- [ ] Pure menu model (`MenuModel::build(settings, permission, tap_state)`) is unit tested; the AppKit rendering is verified manually.

### 4. Data Model
* **Storage & Schema:** Uses `SettingsStore` from 006. No new storage.
* **Transactions & Consistency:** UI action → update in-memory state → call engine → save. Save failures print one stderr line and keep the in-memory value.
* **Lifecycle & Compliance:** No typed text is read or stored. Nothing about keys is shown in the menu.

### 5. System Architecture
* **Design & Alignment:** Per design §3.5. `src/menubar.rs` has a pure `menu_model` module (items, labels, enabled, checked, slider state) and an AppKit layer that builds the `NSMenu` from the model and sends actions back. `src/main.rs` runs NSApplication for `run`, and the run loop for `watch`.
* **Workload & Constraints:** Menu rebuild happens on open (fast, < 1 ms). Slider drags update only the engine and a debounced save.
* **Boundaries & State:** Main thread: AppKit + run loop + tap. Audio thread: mixer. Shared state: `Settings` behind a lock or via main-thread-only access plus channel messages to audio; no locks inside the audio callback.
* **Tech Stack & Dependencies:** `objc2`, `objc2-app-kit` (`NSStatusItem`, `NSStatusBar`, `NSMenu`, `NSMenuItem`, `NSSlider`, `NSImage`), `objc2-foundation` (`NSString`, `NSURL`), `core-foundation` for the run loop source.
* **Modularity:** `src/menubar/model.rs` (pure, tested), `src/menubar/appkit.rs` (rendering), `src/tap.rs` (shared), `src/audio.rs` (shared).

### 6. Reliability & Resilience
* **Known Risks:** AppKit objects must live on the main thread; menu item targets/selectors must stay alive (store the delegate as a retained object); slider drag write storm; status item not shown when the app has no activation policy.
* **Concurrency & Synchronization:** All AppKit work on the main thread. Key events arrive on the same run loop; the callback only enqueues audio.
* **Fault Tolerance & Fallbacks:** Tap missing → menu still works, shows permission rows. Audio engine failure → previews show an error line in the menu item label? No: previews print to stderr and the menu stays usable.
* **Blast Radius Containment:** Menu failure does not stop the tap; a tap failure does not stop the menu.
* **Observability & Logging:** Actions print one stderr line (`mute -> on`, `volume -> 0.70`, `quit`) for QA when run from Terminal.

### 7. Design & User Interface (When applicable)
* **User Interaction & Flows:** Click icon → menu opens → read legend, toggle mute (or ⌘M), drag volume, preview a sound, grant permission if missing, quit.
* **Components & Layout:** Native macOS menu; the slider uses an `NSSlider` view inside a menu item (standard pattern for sound apps) with `minValue 0`, `maxValue 1`, continuous.
* **State Handling:** Default (unmuted, slider enabled), muted (slider disabled), permission missing (warning rows), tap degraded (info line `Input Monitoring: OK — tap degraded`).
* **Accessibility (a11y):** Native NSMenu keyboard navigation and VoiceOver labels; the status item button gets an accessibility label `KoKeyboard, sound on/off`; state is written in text (checkbox state, `missing`), not color only.

### 8. Technical Context
* **Affected Areas:** `src/menubar/mod.rs` (or `src/menubar.rs`), `src/cli.rs` (`run` default), `src/main.rs`, `Cargo.toml` (`objc2*`).
* **Implementation Approach:** TDD the `MenuModel` first (section 12), then build the AppKit layer. Run the binary from Terminal and take a screenshot of the open menu for QA (`docs/qa/007-menubar.png`, optional).
* **Dependencies & Blockers:** 005 (tap + engine wiring), 006 (settings). Manual QA at the Mac.
* **Refactoring & Reuse:** Reuses `TapMachine`, `filter`, `input_source`, `AudioEngine`, `SettingsStore`; no duplicated event logic.

### 9. Opportunities & Scope Expansion (Optional)
* **Future Capabilities:** Show the active input source name next to the icon; an option per layout; launch at login toggled from the menu.
* **Optimizations:** Rebuild the menu only on `menuWillOpen`, not on every change.

### 10. Alternatives Considered
* **Third-party tray crate (`tray-icon` + `muda`):** viable, but the menu needs an embedded slider and checkboxes with native behavior; `objc2-app-kit` directly is the same amount of work and one less layer.
* **Swift helper app:** rejected; the draft specifies Rust for the whole tool.

### 11. Visuals & Logs (Optional)
Menu states to check:
```
Unmuted, permission ok          Muted, permission ok           Permission missing
┌────────────────────────┐      ┌────────────────────────┐      ┌────────────────────────┐
│ KoKeyboard             │      │ KoKeyboard             │      │ KoKeyboard             │
│ English — click        │      │ English — click        │      │ English — click        │
│ Thai — thock           │      │ Thai — thock           │      │ Thai — thock           │
│ ────────────────────── │      │ ────────────────────── │      │ ────────────────────── │
│ Mute sound        ⌘M ☐ │      │ Mute sound        ⌘M ☑ │      │ Mute sound        ⌘M ☐ │
│ Volume     [──●────]   │      │ Volume     [──●────]   │      │ Volume     [──●────]   │
│ ────────────────────── │      │ (slider dimmed)        │      │ ────────────────────── │
│ Layout: English = ...  │      │ ────────────────────── │      │ Layout: English = ...  │
│ Input Monitoring: OK   │      │ Layout: English = ...  │      │ Input Monitoring: miss.│
│ ────────────────────── │      │ Input Monitoring: OK   │      │ Grant Input Monitoring…│
│ Quit KoKeyboard   ⌘Q   │      │ ────────────────────── │      │ ────────────────────── │
└────────────────────────┘      │ Quit KoKeyboard   ⌘Q   │      │ Quit KoKeyboard   ⌘Q   │
                                └────────────────────────┘      └────────────────────────┘
```

### 12. TDD Test Plan (write first)
1. `MenuModel::build(default settings, permission ok, tap ok)` → 10 items in the order listed in section 3; preview rows `English — click` and `Thai — thock` present and enabled.
2. Muted settings → `Mute sound` item checked; volume item disabled.
3. Unmuted → mute item unchecked; volume item enabled with value 0.5.
4. Permission missing → `Input Monitoring: missing` line present, `Grant Input Monitoring…` row enabled; `Input Monitoring: OK` absent.
5. Permission ok → `Input Monitoring: OK` line present, no Grant row.
6. Tap degraded → info line mentions `degraded`.
7. Legend line text is exactly `Layout: English = click, Thai = thock, Other = neutral`.
8. Quit item has `⌘Q` key equivalent; mute item has `⌘M`.
9. Volume slider item reports current volume value (0.0–1.0).
10. Action mapping: `MenuAction::ToggleMute`, `SetVolume(f32)`, `Preview(SoundSet)`, `GrantPermission`, `Quit` map to the right handler names (pure match test).

### 13. QA — Visual Check
1. `cargo test` → menu model tests pass.
2. `cargo run -- run` → icon appears in the menu bar. Open it; compare with the first panel in section 11 (take a screenshot).
3. Click `English — click` and `Thai — thock` → you hear each sound once, even while muted.
4. Toggle `Mute sound` (also try ⌘M) → menu shows the checkbox change, slider dims; typing is silent. Unmute → sound returns.
5. Drag the volume slider → loudness changes while dragging; reopen the menu and the value is kept; `settings show` shows the saved value.
6. Revoke Input Monitoring in System Settings while the app runs, reopen the menu → permission rows appear with `Grant Input Monitoring…`; click it → System Settings opens at the right pane.
7. `Quit KoKeyboard` (⌘Q) → icon disappears, process exits 0.
