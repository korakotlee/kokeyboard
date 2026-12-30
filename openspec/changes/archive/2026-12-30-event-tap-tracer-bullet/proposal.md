# Proposal

## Why

Filter, map, and audio exist as separate pieces, but no real key events reach them. KoKeyboard cannot yet play a sound while typing. This change connects the real keyboard to the speakers with a listen-only event tap and the Input Monitoring permission flow, and adds a `kokeyboard watch` mode that shows every key decision live while sounds play.

## What Changes

- Add the `event-tap` capability:
  - A listen-only `CGEventTap` (`kCGSessionEventTap`, `kCGHeadInsertEventTap`, `kCGEventTapOptionListenOnly`, mask `1 << kCGEventKeyDown`) created on one thread and added to that thread's run loop.
  - Input Monitoring permission flow: `CGPreflightListenEventAccess()` then `CGRequestListenEventAccess()`; while missing, print a clear message and wait, re-checking once per second.
  - A pure `TapMachine` tracking permission state, enabled state, re-enable attempts, and counters (events, played, silent by reason).
  - Re-enable logic on `kCGEventTapDisabledByTimeout` / `kCGEventTapDisabledByUserInput`, with a `degraded` state after 5 failed re-enables.
  - Tap create failure handling: keep running, print reason, retry every 2 s.
  - A pure `describe_event(&KeyEvent, Decision, Option<SoundSet>) -> String` for the HUD line.
  - A printer thread fed by a channel so terminal I/O never stalls the callback; sound enqueue uses non-blocking `try_send`.
  - `src/tap.rs`: `run_watch(engine, out)`.
- Update `cli-interface`: `watch` is now implemented (no longer a stub). `--help` and usage already list `watch`.

## Capabilities

### New Capabilities

- `event-tap`: listen-only CGEventTap setup, Input Monitoring permission flow, pure `TapMachine` state machine and HUD formatting, and `kokeyboard watch`.

### Modified Capabilities

- `cli-interface`: `watch` is implemented and no longer reports "not implemented yet".

## Impact

- Changed files: `src/tap.rs` (full implementation), `src/cli.rs` (`watch` dispatch), `Cargo.toml` (add `core-graphics`).
- New dependencies: `core-graphics` (tap and permission APIs). `core-foundation` and `libc` are already present or needed for the run loop and signals.
- No settings file, no menu bar, no LaunchAgent in this ticket. Manual typing at a real keyboard is needed for end-to-end QA.
- Ticket reference: `_tickets/005-event-tap-tracer-bullet.md`.
