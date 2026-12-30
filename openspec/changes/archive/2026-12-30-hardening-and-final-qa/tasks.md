# Tasks

## 1. AudioSupervisor (pure + tests)

- [x] 1.1 Add `AudioSupervisor` struct in `src/audio.rs` with injected clock and backoff schedule 0.5, 1, 2, 4, 8 (capped) seconds; unit tests verify the sequence and reset on success.
- [x] 1.2 Add retry scheduling API (`next_retry_at`, `record_failure`, `record_success`) and unit tests for cap and reset.

## 2. TapMachine retry backoff

- [x] 2.1 Add retry-backoff state to `TapMachine` (1, 2, 4, 8 s capped) with reset on successful re-enable; unit tests for the sequence and reset.
- [x] 2.2 Add `TapMachine::retry_due` / backoff helpers and unit tests.

## 3. StatusSnapshot

- [x] 3.1 Define `StatusSnapshot { audio: AudioStatus, tap: TapState, permission: Permission }` in `src/tap.rs` or `src/menubar/model.rs` and share via `Arc<Mutex<StatusSnapshot>>`.
- [x] 3.2 Wire workers to write the snapshot and add a unit test that the menu model builds from a snapshot.

## 4. Audio wiring

- [x] 4.1 Spawn an audio supervisor worker thread in `src/main.rs`/`run_app` that opens the device, retries with backoff, and writes status; verify `cargo test` still passes.
- [x] 4.2 Poll device list every 2 s and reopen on default-device change; verify typing continues and sounds resume.
- [x] 4.3 Handle no-device startup: report `audio: no output device` to stderr/menu and resume when a device appears; verify manually.

## 5. Tap wiring

- [x] 5.1 Add 2 s permission polling in the tap thread; on revocation disable the tap and update the snapshot; verify menu shows `missing`.
- [x] 5.2 Retry tap creation/re-enable on menu open using backoff; verify recovery.
- [x] 5.3 Print `audio:`/`tap:` status lines to stderr on state change only; verify grep format.

## 6. Menu model updates

- [x] 6.1 Add `Audio: no output device` line to `MenuModel::build` when audio status is error; unit tests for presence/absence.
- [x] 6.2 Build menu model from `StatusSnapshot` in `rebuild_menu`; unit tests pass.

## 7. Settings hardening

- [x] 7.1 Confirm corrupt settings load defaults on restart (already implemented); add a test if missing.
- [x] 7.2 Confirm save failure prints one stderr line and keeps in-memory value (already implemented); verify.

## 8. Privacy audit

- [x] 8.1 Grep source for `CGEventKeyboardGetUnicodeString`, `kCGEventTapOptionDefault`, and key-code disk/log writes; record checklist in README or commit message.
- [x] 8.2 Verify event tap is `kCGEventTapOptionListenOnly`.

## 9. README

- [x] 9.1 Write `README.md` at repo root: what it is, requirements (macOS 13+, Rust), `make install`, one-time Input Monitoring step, menu usage, `make uninstall`, dev commands, troubleshooting, privacy note.
- [x] 9.2 Verify README commands match Makefile.

## 10. Manual QA

- [x] 10.1 Run `cargo test`, `cargo clippy -- -D warnings`, `cargo fmt --check`; all pass.
- [x] 10.2 Run 8-item manual checklist from design §7; save evidence under `docs/qa/`.
- [x] 10.3 Read README top to bottom as a new user; fix unclear steps.

## Workflow follow-up

- Archive the change after review requirements are satisfied.
- Verify the archived result.