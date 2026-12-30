# Proposal

## Why

Core features work, but device changes, tap timeouts, permission loss, and corrupt settings are only partly handled, and there is no README or privacy audit. Before calling the project done, each failure mode in design §6 must degrade cleanly, show in the menu when relevant, and never crash or block typing.

## What Changes

- Add an `AudioSupervisor` (pure, injected clock) that reopens the output stream on device loss or startup failure, retrying with backoff 0.5 s, 1 s, 2 s, 4 s, 8 s (capped), forever, and resetting on success.
- Poll the device list every 2 s and reopen on the new default device; type and sound resume within 1 s of a device change.
- Handle "no output device at startup": app and menu keep working, menu/stderr report `audio: no output device`, and sound resumes when a device appears.
- Add retry-backoff to the `TapMachine` degraded state: after 5 failures, retry with backoff 1 s, 2 s, 4 s (capped at 8 s), reset on successful re-enable.
- Detect permission revocation while running: disable/remove the tap within 2 s, show `missing` plus `Grant Input Monitoring…` in the menu, and recover on grant without restart (or document the restart step).
- Keep the in-memory settings value when a save fails (one stderr line); restart loads defaults on a corrupt settings file.
- Add a `StatusSnapshot { audio, tap, permission }` shared with the menu model so the menu reads runtime state.
- Add `README.md` (install, use, QA, uninstall, dev commands, troubleshooting, privacy note).
- Run a privacy audit and record the checklist (no `CGEventKeyboardGetUnicodeString`, no key code on disk/logs, listen-only tap).
- Run the full manual QA checklist from design §7 and save evidence under `docs/qa/`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `audio-engine`: device-change reopen, `AudioSupervisor` retry/backoff, no-output-device startup behavior, status reporting.
- `event-tap`: `TapMachine` retry-backoff after degraded, permission-revoked-while-running handling.
- `menu-bar`: `Audio: no output device` info line, tap-degraded retry on menu open, permission recovery behavior, status snapshot reads.

## Impact

Affected code: `src/audio.rs`, `src/tap.rs`, `src/menubar/model.rs`, `src/menubar/appkit.rs`, `src/main.rs`, plus new `README.md` and `docs/qa/`. No new crates. No schema change to settings.