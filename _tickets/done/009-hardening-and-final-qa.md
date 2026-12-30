**Type:** [x] Feature Request  |  [x] Bug / Defect  |  [ ] UI / UX  |  [ ] Backend / Performance  |  [ ] External Integration
**Phase:** [ ] 1. Foundation & Tooling  |  [ ] 2. Domain Modeling & Core Architecture  |  [ ] 3. Vertical Slice / Tracer Bullet  |  [ ] 4. MVP Feature Buildout  |  [ ] 5. Operational Readiness & Polish  |  [x] 6. Hardening & Launch

**Status:** Open
**Depends on:** 008
**Design reference:** `docs/kokeyboard-design.md` §6, §7, §8

---

### 1. Summary
Harden the edge cases before calling it done: audio device changes and missing devices, tap disable/re-enable and degraded state in the menu, corrupt settings, a README, a privacy audit, and the full manual QA run from design §7.

### 2. Context & Problem
* **Current Behavior:** Core features work, but device changes, tap timeouts, and permission loss are only partly handled; no README.
* **Expected Behavior:** Each failure mode in design §6 degrades cleanly, shows in the menu when relevant, and never crashes or blocks typing. A README explains install, use, QA, and uninstall.

### 3. Acceptance Criteria
- [ ] Audio device change (plug/unplug headphones, switch output) → engine reopens on the new default device within 1 s; typing continues; sounds play again. Unit-tested retry/backoff logic (`AudioSupervisor`: on error → retry with backoff 0.5 s, 1 s, 2 s, 4 s, max 8 s, forever; reset on success).
- [ ] No output device at startup → app and menu work; a menu info line or stderr says `audio: no output device`; sound resumes when a device appears (device-change callback or the next key press retry).
- [ ] Tap disabled by timeout → re-enabled in the callback; after 5 failures the menu shows `Input Monitoring: OK — tap degraded` and the app retries with backoff when the menu opens. Pure `TapMachine` covers the transitions (already in 005/007 — add the retry-backoff tests here).
- [ ] Settings file corrupt while running → restart loads defaults; unreadable file on save → one stderr line, in-memory value kept.
- [ ] Permission revoked while running → within 2 s the tap callback is disabled/removed; menu shows `missing` + `Grant Input Monitoring…`; granting again and reopening the menu recovers without restart (or the menu tells the user to restart — state the actual behavior in README).
- [ ] `README.md` at repo root: what it is, requirements (macOS 13+, Rust), `make install`, one-time Input Monitoring step, menu usage, `make uninstall`, dev commands (`make test`, `watch`, `play`, `settings`), troubleshooting (no sound, permission missing, Quit restarts when installed), privacy note (no text read or stored).
- [ ] Privacy audit: `grep`/review confirms no call to `CGEventKeyboardGetUnicodeString`, no key code written to disk/logs, event tap is `kCGEventTapOptionListenOnly`. Checklist recorded in the PR/commit message or README.
- [ ] Full manual QA checklist from design §7 (8 items) run on this Mac and each item checked with observed output/screenshots in `docs/qa/`.
- [ ] `cargo test`, `cargo clippy -- -D warnings`, `cargo fmt --check` all pass.

### 4. Data Model
* **Storage & Schema:** No schema change. Settings file unchanged.
* **Transactions & Consistency:** No change.
* **Lifecycle & Compliance:** README documents that no keystroke content is collected; uninstall removes all files.

### 5. System Architecture
* **Design & Alignment:** Fills the design §6 gaps. New pure supervisors in `src/audio.rs` (`AudioSupervisor` with injected clock) and `src/tap.rs` (`TapMachine` retry backoff); wiring in `main.rs`/`menubar.rs`.
* **Workload & Constraints:** Backoff timers must not block the run loop: use run-loop timers or a worker thread with sleep; key handling stays on the tap thread.
* **Boundaries & State:** Audio thread unchanged; supervisor lives on a worker thread that owns device open/retry; menu reads a status snapshot.
* **Tech Stack & Dependencies:** `cpal` device-change handling (re-open stream on error; poll device list every 2 s as the simplest reliable signal). No new crates.
* **Modularity:** `AudioSupervisor`, `TapMachine` retry state, `StatusSnapshot { audio, tap, permission }` shared with the menu model.

### 6. Reliability & Resilience
* **Known Risks:** Reopen loop hammering CoreAudio on a broken device; status item showing stale state; CoreAudio callbacks after stream drop; permission change not noticed until next tap event.
* **Concurrency & Synchronization:** Status is `Mutex<StatusSnapshot>` written by workers, read by the menu on open. No lock in audio callback.
* **Fault Tolerance & Fallbacks:** All failure paths fall back to "keep app alive, keep menu usable, say what is wrong in the menu".
* **Blast Radius Containment:** A broken audio device cannot stop the tap; a broken tap cannot stop audio or the menu.
* **Observability & Logging:** Status lines on stderr when state changes only (`audio: opened ...`, `audio: retrying in 2s`, `tap: degraded`). Timestamped, no key data.

### 7. Design & User Interface (When applicable)
* **User Interaction & Flows:** User unplugs headphones → sound moves to speakers. User revokes permission → menu explains and offers the Settings button. User restarts after corrupting the file → defaults apply.
* **Components & Layout:** Menu info lines: `Input Monitoring: OK | missing | degraded`, optional `Audio: no output device` line.
* **State Handling:** All menu states in 007 plus audio-error and tap-degraded-recovering.
* **Accessibility (a11y):** Status in words in the menu.

### 8. Technical Context
* **Affected Areas:** `src/audio.rs`, `src/tap.rs`, `src/menubar/model.rs`, `src/menubar/appkit.rs`, `src/main.rs`, `README.md`, `docs/qa/`.
* **Implementation Approach:** TDD the supervisors first with fake clocks/devices (provider traits or closure injection). Then wire into the app and test each failure by hand: unplug headphones, revoke permission, kill the audio device, corrupt settings.
* **Dependencies & Blockers:** 008. Manual QA needs this Mac and a short free window.
* **Refactoring & Reuse:** Status snapshot is the single place the menu reads runtime state.

### 9. Opportunities & Scope Expansion (Optional)
* **Future Capabilities:** Replace placeholder samples with recorded typewriter sounds (design §8); choose the final menu bar glyph; cache the input source on layout-change notification.
* **Optimizations:** None required.

### 10. Alternatives Considered
* **Crash-only handling (let launchd KeepAlive restart on device error):** rejected; a restart is ~1 s and loses the menu state, and launchd throttles rapid crashes.
* **Listen to CoreAudio device-change notifications only:** more code; 2 s polling is enough for a typing tool and is simple to test.

### 11. Visuals & Logs (Optional)
Expected stderr while switching outputs:
```
14:20:01.310 audio: opened "MacBook Pro Speakers" 48000 Hz
14:20:31.002 audio: device lost — retrying in 0.5s
14:20:31.504 audio: opened "AirPods Pro" 48000 Hz
```
Menu while degraded:
```
Input Monitoring: OK — tap degraded
```

### 12. TDD Test Plan (write first)
1. `AudioSupervisor`: open fails → next retry delay 0.5 s; repeated failures → 0.5, 1, 2, 4, 8, 8 s (capped).
2. Open succeeds → backoff resets to 0.5 s.
3. Stream error reported → supervisor reopens; status becomes `reopening`, then `ok`.
4. Status snapshot: `audio: error` when no device after a failure; menu model includes the `Audio: no output device` line only in that state.
5. `TapMachine`: timeout re-enable backoff after degraded: 1 s, 2 s, 4 s capped at 8 s; reset on successful re-enable.
6. Permission changes missing → granted → `TapMachine` allows a new tap create attempt.
7. Menu model with `tap degraded` → info line text as in section 11.
8. No log line contains a key code or input text (grep the log formatting functions' test output: lines match `^(audio|tap): ` prefix only).
9. Privacy guard test: source tree contains no `CGEventKeyboardGetUnicodeString` and no `kCGEventTapOptionDefault`/active tap option.

### 13. QA — Visual Check
1. `cargo test` → all suites pass; `cargo clippy -- -D warnings` clean; `cargo fmt --check` clean.
2. `make install` → icon present; type → sounds.
3. Unplug/plug headphones while typing → sound moves to the new device, menu still works, stderr/log shows the `audio:` lines from section 11.
4. System Settings → remove the Input Monitoring toggle while the app runs → menu shows `Input Monitoring: missing` and `Grant Input Monitoring…`; grant it again → sounds return (or note the restart step from README).
5. Put `not json` in `settings.json`, quit and relaunch → defaults (unmuted, 0.5), no crash.
6. Run the 8-item manual checklist from design §7; save screenshots (menu states, install output) in `docs/qa/`.
7. Read `README.md` top to bottom and follow it as a new user would; fix anything unclear.
