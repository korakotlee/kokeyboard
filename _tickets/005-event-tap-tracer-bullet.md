**Type:** [x] Feature Request  |  [ ] Bug / Defect  |  [ ] UI / UX  |  [ ] Backend / Performance  |  [ ] External Integration
**Phase:** [ ] 1. Foundation & Tooling  |  [ ] 2. Domain Modeling & Core Architecture  |  [x] 3. Vertical Slice / Tracer Bullet  |  [ ] 4. MVP Feature Buildout  |  [ ] 5. Operational Readiness & Polish  |  [ ] 6. Hardening & Launch

**Status:** Done
**Depends on:** 002, 003, 004
**Design reference:** `docs/kokeyboard-design.md` §3.1, §3.2, §3.3 (Q5)

---

### 1. Summary
The tracer bullet: connect the real keyboard to the speakers. Add a listen-only event tap with the Input Monitoring permission flow, and a `kokeyboard watch` mode that prints a live HUD of every key decision while the real sounds play. No menu bar yet.

### 2. Context & Problem
* **Current Behavior:** Filter, map, and audio exist separately; no real key events reach them.
* **Expected Behavior:** After the one-time Input Monitoring grant, `kokeyboard watch` plays the right sound for each typed character key (English click, Thai thock, other layouts neutral tick), and shows a live terminal HUD: permission state, current input source, and per-key `PLAY` / `silent (reason)` lines with counters.

### 3. Acceptance Criteria
- [ ] `kokeyboard watch`:
  * checks `CGPreflightListenEventAccess()`. If not granted, calls `CGRequestListenEventAccess()` (system prompt), then prints `permission: missing — enable KoKeyboard in System Settings > Privacy & Security > Input Monitoring, then restart` and waits (does not exit), re-checking once per second until granted.
  * creates a listen-only tap: `CGEventTapCreate(kCGSessionEventTap, kCGHeadInsertEventTap, kCGEventTapOptionListenOnly, 1 << kCGEventKeyDown, callback, ctx)` and adds it to the run loop of the thread that created it.
  * callback reads only `kCGKeyboardEventKeycode`, event flags, and `kCGKeyboardEventAutorepeat`. It never reads the typed text and never calls `CGEventTapEnable` to change events.
  * on `kCGEventTapDisabledByTimeout` / `kCGEventTapDisabledByUserInput`, re-enables the tap and prints `tap: re-enabled after timeout (n)`; after 5 failed re-enables prints `tap: degraded` and keeps the HUD honest.
  * on each event: filter → if play, map current input source → `engine.play(sound)`; prints the HUD line.
- [ ] HUD lines are plain text, flushed line by line (works when piped to a file for QA):
  ```
  kokeyboard watch — permission: granted | input source: com.apple.keylayout.Thai -> thai | sound: on | volume: 0.50
  key 17   PLAY  thai
  key 55   silent (modifier key)
  key 8    silent (shortcut)
  ...
  ```
  plus a `stats:` line when Ctrl+C exits: total events, played, silent counts.
- [ ] `SIGINT` exits cleanly (code 0) with the stats line.
- [ ] Unit tests cover the pure parts listed in section 12. Manual typing covers the tap itself.

### 4. Data Model
* **Storage & Schema:** None in this ticket (settings persist in 006).
* **Transactions & Consistency:** Event flow is synchronous in the tap callback: filter, map, enqueue sound. Audio starts asynchronously in the audio callback.
* **Lifecycle & Compliance:** Key codes appear on the local terminal HUD only; they are not written to any file by the app. No typed text is ever read.

### 5. System Architecture
* **Design & Alignment:** Per design §3.1–3.3. `src/tap.rs` holds the CGEventTap glue and a pure `TapMachine` (state: permission, enabled, re-enable attempts, counters) plus a pure `describe_event(&KeyEvent, Decision, Option<SoundSet>) -> String` for the HUD.
* **Workload & Constraints:** Callback must not block: sound enqueue is a non-blocking channel send (`try_send`); printing is buffered via a channel to a dedicated printer thread so terminal I/O never stalls key handling.
* **Boundaries & State:** Main thread runs the run loop + tap; printer thread writes HUD; audio thread plays sound.
* **Tech Stack & Dependencies:** `core-graphics` (`CGEventTapCreate`, `CGEventTapEnable`, `CGEventGetFlags`, `CGEventGetIntegerValueField`, `CGPreflightListenEventAccess`, `CGRequestListenEventAccess`), `core-foundation` (`CFRunLoop`), `libc` for `signal`.
* **Modularity:** `src/tap.rs`: `run_watch(engine, out)`. Filter and map are reused, not re-implemented. `filter::from_cg` converts flags.

### 6. Reliability & Resilience
* **Known Risks:** Missing permission (tap create returns null); tap disabled by timeout; secure input (password fields) stops events entirely — expected; system sleep/wake; non-main-thread run loop.
* **Concurrency & Synchronization:** Tap callback only touches the tap ref and counters (single thread). HUD lines go through one producer/one consumer channel.
* **Fault Tolerance & Fallbacks:** Tap create failure → keep running, print reason, retry every 2 s (so a permission granted later can recover without restart when the OS allows it; if the OS needs a restart, the HUD says so).
* **Blast Radius Containment:** Listen-only tap cannot block keys. Audio failure does not stop the HUD.
* **Observability & Logging:** HUD is the log. Each line is timestamped with local time `HH:MM:SS.mmm` for QA (`14:02:11.482 key 17  PLAY  thai`).

### 7. Design & User Interface (When applicable)
* **User Interaction & Flows:** Run `kokeyboard watch` in Terminal → grant permission when prompted → restart `watch` if told → type in any app → see lines and hear sounds.
* **Components & Layout:** Header line (state), one line per event, final stats. Fixed-width columns so it reads like a table.
* **State Handling:** Permission missing / granted; tap ok / re-enabled / degraded; sound on / off.
* **Accessibility (a11y):** Words (`PLAY`, `silent`) instead of color only.

### 8. Technical Context
* **Affected Areas:** `src/tap.rs`, `src/cli.rs` (`watch`), `Cargo.toml` (`core-graphics`, `core-foundation`, `libc`).
* **Implementation Approach:** TDD on `TapMachine` transitions and HUD formatting. Then add the event tap and verify by typing real keys. Use `cargo run -- watch` from a real Terminal window (needs a GUI login session).
* **Dependencies & Blockers:** 002, 003, 004. Needs a human at the keyboard for the manual QA step.
* **Refactoring & Reuse:** 007 starts the same tap in the menu bar app; 007 must reuse `TapMachine` and the callback logic (`on_event`), not copy it.

### 9. Opportunities & Scope Expansion (Optional)
* **Future Capabilities:** `--no-sound` flag to test the tap without audio; `--dump-events` for debugging.
* **Optimizations:** Cache the input source and refresh on layout-change notification.

### 10. Alternatives Considered
* **`NSEvent.addGlobalMonitorForEvents`:** rejected; the design chose CGEventTap (Q5) and its permission model.
* **Active (blocking) tap:** rejected; a listen-only tap cannot interfere with typing.

### 11. Visuals & Logs (Optional)
Expected HUD:
```
14:02:09.120 kokeyboard watch — permission: granted | input source: com.apple.keylayout.Thai -> thai | sound: on | volume: 0.50
14:02:11.482 key 17  PLAY  thai
14:02:11.690 key 58  silent (modifier key)
14:02:11.702 key 14  silent (shortcut)
14:02:11.950 key 1   PLAY  thai
^C
stats: events=4 played=2 silent=2
```

### 12. TDD Test Plan (write first)
1. `TapMachine::new(permission_missing)` → status word `missing`.
2. Permission granted → status `granted`.
3. Tap disabled by timeout → re-enable attempted, attempts = 1, status `ok`.
4. Re-enable succeeds → attempts reset to 0.
5. 5 failed re-enables → status `degraded`.
6. Counters: events, played, silent (per SilentReason) count correctly.
7. HUD line format for PLAY: `HH:MM:SS.mmm key <code>  PLAY  <sound>`.
8. HUD line format for silent: `HH:MM:SS.mmm key <code>  silent (<reason>)`.
9. HUD uses only `KeyEvent`, `Decision`, `SoundSet` — no CG types (compile test by calling with plain values).
10. Stats line: `stats: events=N played=N silent=N`.

### 13. QA — Visual Check
1. `cargo test` → tap machine + HUD tests pass.
2. `cargo run -- watch` → system asks for Input Monitoring (or Terminal shows the missing-permission line). Enable KoKeyboard/Terminal in System Settings → Privacy & Security → Input Monitoring, then run again.
3. Type letters in TextEdit with English → HUD shows `PLAY  english` and you hear the click.
4. Switch to Thai, type → HUD header shows `-> thai`, sounds change.
5. Hold a key → one `PLAY`, then `silent (auto-repeat)` lines, one sound.
6. Press Cmd+C, Ctrl+C, Option+letter → `silent (shortcut)`, no sound.
7. Shift+letter → `PLAY`.
8. Type in a password field → no HUD lines and no sound (secure input).
9. Ctrl+C in the terminal → `stats:` line, exit 0.
