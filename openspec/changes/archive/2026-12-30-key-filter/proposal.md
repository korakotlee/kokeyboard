# Proposal

## Why

KoKeyboard must decide, for every key-down event, whether to play a sound (design §3.2, Q1 and Q8). That rule is pure logic, so it must be testable without Input Monitoring permission or a real keyboard. `src/filter.rs` is still an empty stub from ticket 001.

## What Changes

- Implement the pure key filter in `src/filter.rs`: `KeyEvent { keycode, modifiers, autorepeat }`, `Modifiers` bitflags (`CMD`, `CTRL`, `OPT`, `SHIFT`, `CAPS`), `Decision::{Play, Silent(SilentReason)}`, and `should_play(&KeyEvent) -> Decision`.
- Add `Modifiers::from_cg(flags: u64)` and `KeyEvent::from_cg(keycode, flags, autorepeat)` to convert raw CGEvent flags. This is the single conversion point that ticket 005 will use.
- Replace the `explain-filter` stub in `src/cli.rs` with a working command:
  - `kokeyboard explain-filter` prints the fixed 10-row QA table.
  - `kokeyboard explain-filter --keycode N [--mods cmd,shift] [--repeat]` prints one decision line for a custom event.
- Reject bad custom-event input (missing or non-numeric keycode, unknown modifier name) with a message on stderr and exit 2.

## Capabilities

### New Capabilities
- `key-filter`: the rule that turns a key-down event into a play or silent decision, and the `explain-filter` command that shows that decision.

### Modified Capabilities
<!-- none: `cli-interface` says a known subcommand that is NOT yet implemented exits 2 with "not implemented yet". Once explain-filter works, that requirement still holds for the remaining stubs, so no requirement text changes. -->

## Impact

- Changed files: `src/filter.rs` (filter and unit tests), `src/cli.rs` (`explain-filter` dispatch, argument parsing, tests).
- No new dependencies, no macOS APIs, no audio, no permissions, no stored data.
- Ticket reference: `_tickets/002-key-filter.md`.
