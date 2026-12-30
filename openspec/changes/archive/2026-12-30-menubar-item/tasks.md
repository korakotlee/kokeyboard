# Tasks

## 1. Dependencies

- [x] 1.1 Add `objc2`, `objc2-app-kit`, and `objc2-foundation` to `Cargo.toml` and verify `cargo build` succeeds.

## 2. Pure menu model (TDD)

- [x] 2.1 Create `src/menubar/model.rs` with `MenuModel`, `MenuItem`, `MenuAction`, and `MenuModel::build(settings, permission, tap_state)`, and add unit tests for the ten cases in ticket §12; verify `cargo test` passes.
- [x] 2.2 Re-export the model from `src/menubar.rs` and verify the module compiles.

## 3. Tap reuse

- [x] 3.1 Refactor `src/tap.rs` so tap creation and the run loop are reusable without HUD printing, and verify `cargo test` and `cargo build` pass.
- [x] 3.2 Add a `run` entry point in `src/menubar/appkit.rs` that sets up the tap and audio engine and starts `NSApplication`; verify it compiles.

## 4. AppKit rendering

- [x] 4.1 Implement status item creation with a template key-glyph icon and verify the binary builds.
- [x] 4.2 Build the `NSMenu` from `MenuModel` on open, including preview rows, mute checkbox with `⌘M`, slider, legend, permission rows, and quit with `⌘Q`; verify `cargo build`.
- [x] 4.3 Wire mute toggle, slider drag with 200 ms debounced save, previews, grant permission, and quit actions; verify `cargo build`.
- [x] 4.4 Add stderr logging for mute, volume, and quit actions; verify output format.

## 5. CLI integration

- [x] 5.1 Implement the `run` branch in `src/cli.rs` using the menu bar app and default no-arguments to `run`; verify `cargo test` passes with updated expectations.
- [x] 5.2 Update `cli-interface` tests that assumed `run` is unimplemented; verify `cargo test`.

## 6. Verification

- [x] 6.1 Run `cargo test` and `cargo build --release`; verify all pass.
- [ ] 6.2 Manual QA: run `cargo run -- run`, open menu, test mute, volume, previews, permission rows, and quit; record screenshot `docs/qa/007-menubar.png` if desired.