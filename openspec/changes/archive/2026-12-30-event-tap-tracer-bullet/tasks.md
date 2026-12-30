# Tasks

## 1. Dependencies

- [ ] 1.1 Add `core-graphics = "0.10"` to `Cargo.toml` and verify `cargo build` succeeds.

## 2. Pure TapMachine (TDD)

- [ ] 2.1 Write failing tests in `src/tap.rs` for `TapMachine::new(permission_missing)` status word `missing`, granted status `granted`, timeout re-enable increments attempts and keeps status `ok`, successful re-enable resets attempts to 0, 5 failed re-enables set status `degraded`, and counters for events/played/silent; verify `cargo test` fails before implementation.
- [ ] 2.2 Implement `TapMachine` (permission, enabled, attempts, counters) with the transitions above and verify all tap tests pass.
- [ ] 2.3 Write failing tests for `describe_event` PLAY format `HH:MM:SS.mmm key <code>  PLAY  <sound>` and silent format `HH:MM:SS.mmm key <code>  silent (<reason>)` using plain values; verify `cargo test` fails before implementation.
- [ ] 2.4 Implement `describe_event` and verify the HUD format tests pass.

## 3. CGEventTap glue

- [ ] 3.1 Implement `run_watch(engine, out)` permission flow: check `CGPreflightListenEventAccess()`, request if missing, print missing line, re-check once per second until granted, then print the header line.
- [ ] 3.2 Implement listen-only tap creation with `CGEventTapCreate` and add it to the creating thread's run loop; verify tap creation failure prints a reason and retries every 2 s.
- [ ] 3.3 Implement the callback reading only keycode, flags, and autorepeat; filter → map → `engine.play`; send HUD lines through the printer channel; verify by typing real keys.
- [ ] 3.4 Implement tap disable re-enable logic (timeout/user input) with attempt counting and `degraded` after 5 failures; verify counter behavior.
- [ ] 3.5 Implement SIGINT handling: set atomic flag, stop run loop, print `stats: events=N played=N silent=N`, exit 0; verify exit code.

## 4. CLI wiring

- [ ] 4.1 Replace the `watch` stub in `src/cli.rs` with a call to `tap::run_watch` (constructing an `AudioEngine` at volume 0.5) and verify `kokeyboard watch` no longer prints "not implemented yet".
- [ ] 4.2 Update `src/cli.rs` tests that asserted `watch` is unimplemented to reflect the new behavior; verify `cargo test` passes.

## 5. QA

- [ ] 5.1 Run `cargo test` and `RUSTFLAGS="-D warnings" cargo build`; verify green.
- [ ] 5.2 Manual: `cargo run -- watch`, grant Input Monitoring, type in TextEdit in English and Thai, hold a key, press shortcuts, type in a password field, Ctrl+C; verify HUD and sounds match ticket §11/§13.

## Workflow follow-up

- Mark ticket 005 done in `_tickets/` after implementation and QA pass.
- Archive this OpenSpec change after review.
