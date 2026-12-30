# Design

## Context

See `proposal.md` — Why. The filter (`src/filter.rs`), input source map (`src/input_source.rs`), and audio engine (`src/audio.rs`) already exist. `src/tap.rs` is an empty stub. `Cargo.toml` has `core-foundation`, `cpal`, `hound` but not `core-graphics`. This change fills in `src/tap.rs` and the `watch` CLI arm.

## Goals / Non-Goals

**Goals:**
- A pure `TapMachine` (permission, enabled, re-enable attempts, counters) and a pure `describe_event` HUD formatter, fully unit-testable without macOS permission.
- A listen-only CGEventTap driving filter → map → play, with a permission flow and a live HUD.
- Non-blocking callback: sound enqueue via `try_send`; HUD lines via a channel to a printer thread.

**Non-Goals:**
- No menu bar, no settings persistence, no LaunchAgent (tickets 006–008).
- No `--no-sound` or `--dump-events` flags (future scope).

## Decisions

### Pure `TapMachine` separate from CG glue

`TapMachine` holds permission state, tap enabled state, re-enable attempt count, and counters (events, played, silent by reason). It exposes methods for permission check, tap disable/re-enable, and recording an event. All CG calls live in `run_watch` and a small `sys` module. This keeps the state machine testable without a permission.

*Alternative:* put state inside the callback closure. Rejected: not unit-testable and risks data races.

### Permission states

`Permission::Missing` / `Permission::Granted`. On missing, `CGRequestListenEventAccess()` is called once, then the loop re-checks `CGPreflightListenEventAccess()` once per second. The HUD header is only printed once granted.

### Re-enable policy

On `kCGEventTapDisabledByTimeout` or `kCGEventTapDisabledByUserInput`, call `CGEventTapEnable(tap, true)` and increment attempts. Success resets attempts to 0. After 5 consecutive failures, set state to `Degraded` and stop retrying inside the callback; `run_watch` keeps the HUD honest.

### Tap create failure retry

If `CGEventTapCreate` returns null, print reason and retry every 2 s from the main loop (not the callback). This allows recovery when permission is granted later.

### Printer thread

A dedicated thread reads `String` lines from an `mpsc::channel` and writes them to the output writer with `writeln!` + `flush`. The callback and main thread send lines via the channel's `Sender`. This guarantees terminal I/O never stalls key handling. The output writer is `Box<dyn Write + Send>` so tests can capture output (or `run_watch` writes to stdout).

### Sound enqueue

`engine.play(sound)` is a non-blocking channel send already; the callback calls it directly. No separate audio channel.

### Signal handling

Use `libc::signal(SIGINT, handler)` setting a global `AtomicBool`. The run loop checks the flag each iteration; on set, stop the run loop, print the stats line, and return exit code 0.

### `describe_event`

Signature `describe_event(ts: &str, event: &KeyEvent, decision: Decision, sound: Option<SoundSet>) -> String`. Returns the full HUD line including timestamp. For Play, sound is `Some`; for Silent, `None`. Pure, no CG types.

### Dependencies

Add `core-graphics = "0.10"` to `Cargo.toml`. Use `core-graphics` for `CGEventTapCreate`, `CGEventTapEnable`, `CGEventGetFlags`, `CGEventGetIntegerValueField`, `CGPreflightListenEventAccess`, `CGRequestListenEventAccess`, `CGEventTapCallBack`, `CGMachPort`, `CFMachPort`. Use `core-foundation` for `CFRunLoop`, `CFRunLoopSource`, `CFRunLoopAddSource`. Use `libc` for `signal`.

## Risks / Trade-offs

- [Secure input] → macOS stops delivering events; no code needed, HUD simply stops. Documented expected behavior.
- [Non-main thread run loop] → tap must be created and added on the same thread that runs the run loop; `run_watch` does both on the main thread.
- [Printer thread panic] → channel send errors are ignored; HUD degrades gracefully.
- [Timestamp formatting] → use `chrono`? Avoid new dependency; format local time via `std::time::SystemTime` and manual formatting, or `time` crate. Use `time` crate? Not in deps. Use manual formatting from `SystemTime` to `HH:MM:SS.mmm` using `libc::localtime_r`. Keep it simple.

## Migration Plan

Additive. `Cargo.toml` gains `core-graphics`. `src/tap.rs` replaces the stub. `src/cli.rs` `watch` arm calls `tap::run_watch`. Rollback: restore stub and revert Cargo.toml.

## Open Questions

None.
