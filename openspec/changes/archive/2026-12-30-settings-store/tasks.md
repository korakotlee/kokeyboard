# Tasks

## 1. Dependencies

- [x] 1.1 Add `serde` and `serde_json` to `Cargo.toml` and verify `cargo build` succeeds

## 2. Settings store (TDD)

- [x] 2.1 Write tests in `src/settings.rs` for defaults, load/save round-trip, missing parent creation, corrupt JSON, bad field type, out-of-range volume clamping on load, unknown fields, set_volume clamping, and env override; verify `cargo test` passes
- [x] 2.2 Implement `Settings`, `SettingsStore`, `default_settings_path`, load, save, and `set_volume` per design.md; verify all settings tests pass
- [x] 2.3 Verify no `.tmp` file remains after save and that save creates parent directories

## 3. CLI wiring

- [x] 3.1 Implement `settings show` and `settings set` in `src/cli.rs` with parsing, validation (exit 2 on bad input), save, and output format; verify `cargo test` passes
- [x] 3.2 Update `src/cli.rs` tests for settings show/set behavior and verify `cargo test` passes

## 4. watch wiring

- [x] 4.1 Update `src/tap.rs` `run_watch` to load settings at startup, apply volume and mute to the engine, and print `sound: on|off | volume: 0.50` in the header; verify `cargo test` and `cargo build` pass

## 5. Integration

- [x] 5.1 Run `cargo test` and `RUSTFLAGS="-D warnings" cargo build`; verify green

## Workflow follow-up

- Archive the change after review.
- Mark ticket 006 done in `_tickets/`.
