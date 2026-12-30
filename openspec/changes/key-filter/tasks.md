# Tasks

## 1. Filter module (TDD)

- [ ] 1.1 Write failing tests in `src/filter.rs` for: plain letter 0 → Play; each modifier keycode 55, 54, 56, 60, 58, 61, 59, 62, 57, 63 with Shift held → Silent(ModifierKey); keycode 8 with CMD, CTRL, or OPT → Silent(Shortcut); keycode 6 with CMD+SHIFT → Silent(Shortcut); keycode 0 with SHIFT, CAPS, and SHIFT+CAPS → Play; keycode 0 with autorepeat → Silent(AutoRepeat); modifier keycode 56 with autorepeat → Silent(ModifierKey); keycode 55 with CMD and keycode 59 with CTRL → Silent(ModifierKey); unknown keycode 200 → Play; `Modifiers::from_cg` maps `0x001F0000` to all five flags and ignores unrelated bits such as `0x10`; verify `cargo test` fails before any implementation exists.
- [ ] 1.2 Implement `Modifiers` (CMD, CTRL, OPT, SHIFT, CAPS), `KeyEvent`, `SilentReason` (Display: `modifier key`, `shortcut`, `auto-repeat`), `Decision` (Display: `PLAY`, `silent (<reason>)`), `Modifiers::from_cg(flags: u64)`, `KeyEvent::from_cg(keycode, flags, autorepeat)`, and `should_play(&KeyEvent) -> Decision` with check order modifier keycode → shortcut → auto-repeat → play; verify `cargo test` passes for all filter tests with no warnings (`RUSTFLAGS="-D warnings" cargo test`).

## 2. explain-filter command (TDD)

- [ ] 2.1 Write failing tests in `src/cli.rs` for: `explain-filter` with no options prints the `case`/`flags`/`result` header and the 10 ticket §11 rows in order, exit 0; `explain-filter --keycode 8 --mods ctrl` prints one line with `keycode 8`, `CTRL`, `silent (shortcut)`, exit 0; `--keycode 8 --mods cmd,shift` prints `CMD,SHIFT` and `silent (shortcut)`; `--mods shift,cmd` prints `CMD,SHIFT` (fixed flag order); `--keycode 8` prints `-` and `PLAY`; `--keycode 0 --repeat` prints `REPEAT` and `silent (auto-repeat)`; verify `cargo test` fails before the command is implemented.
- [ ] 2.2 Implement `explain-filter` dispatch in `src/cli.rs`, one shared three-column renderer (`{:<25}{:<17}{}`), the flags-cell formatter (order CMD, CTRL, OPT, SHIFT, CAPS, REPEAT; `-` when empty), and the fixed 10-row table; verify the table and custom-event tests pass with `cargo test`.
- [ ] 2.3 Implement argument scanning for `--keycode N`, `--mods list`, `--repeat` and error handling for a missing value, non-numeric or out-of-range keycode (> 65535), unknown or empty modifier name, unknown option, and `--mods`/`--repeat` without `--keycode` (one error line on stderr naming the bad token, empty stdout, exit 2), plus unit tests for each error; verify all `cli` tests pass, including the ticket 001 tests, with `RUSTFLAGS="-D warnings" cargo test`.

## 3. QA — visual check

- [ ] 3.1 Run the ticket 002 QA check: `cargo test` is green; `cargo run -q -- explain-filter` shows the header and 10 rows matching `_tickets/002-key-filter.md` §11; `cargo run -q -- explain-filter --keycode 8 --mods cmd,shift` shows `silent (shortcut)`; `cargo run -q -- explain-filter --keycode 8` shows `PLAY`; verify each output and exit code.
- [ ] 3.2 Confirm the scope limits: `src/filter.rs` has no CoreGraphics types or imports, `Cargo.toml` has no new dependencies, and `cargo build` succeeds with no warnings (`RUSTFLAGS="-D warnings" cargo build`).

## Workflow follow-up

- Mark ticket 002 done in `_tickets/` after implementation and QA pass (per project convention).
- Archive this OpenSpec change after review.
