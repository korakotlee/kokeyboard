# Tasks

## 1. Input source module (TDD)

- [x] 1.1 Write failing tests in `src/input_source.rs` for: `com.apple.keylayout.ABC` and `com.apple.keylayout.US` → `SoundSet::English`; `com.apple.keylayout.Thai` and `com.apple.keylayout.Thai-Puthai` → `SoundSet::Thai`; `com.apple.keylayout.British`, `com.apple.inputmethod.Korean.2SetKorean`, `com.apple.PressAndHold`, and `""` → `SoundSet::Neutral`; `COM.APPLE.KEYLAYOUT.THAI` → Neutral; `com.apple.keylayout.ThaiExtra` → Neutral; `SoundSet::label()` gives `english`, `thai`, `neutral`; `sound_for_source(None)` → Neutral and `sound_for_source(Some("com.apple.keylayout.US"))` → English; an isolation test that `include_str!("input_source.rs")` before `mod sys` has no `TIS`, `extern`, or `unsafe`; verify `cargo test` fails before any implementation exists.
- [x] 1.2 Implement `SoundSet` (English, Thai, Neutral), `SoundSet::label()`, exact case-sensitive `map_input_source_id(&str) -> SoundSet`, and `sound_for_source(Option<&str>) -> SoundSet`; verify all input source tests pass with `RUSTFLAGS="-D warnings" cargo test`.
- [x] 1.3 Add `core-foundation = "0.10"` to `Cargo.toml`, add the private `mod sys` with `#[link(name = "Carbon", kind = "framework")]` declarations for `TISCopyCurrentKeyboardInputSource`, `TISGetInputSourceProperty`, and `kTISPropertyInputSourceID`, implement `sys::current_input_source_id()` with null checks and CFString create/get-rule conversion returning `Option<String>`, and expose `pub fn current_input_source_id() -> Option<String>`; verify `RUSTFLAGS="-D warnings" cargo build` succeeds and all existing tests still pass.

## 2. current and map commands (TDD)

- [x] 2.1 Write failing tests in `src/cli.rs` for: `map com.apple.keylayout.US` → one line `com.apple.keylayout.US -> english`, stderr empty, exit 0; `map com.apple.inputmethod.Kotoeri.RomajiTyping.Japanese` → `... -> neutral`, exit 0; `map` with no ID → exit 2, stderr names the missing ID, stdout empty; `map com.apple.keylayout.US extra` → exit 2, stderr names `extra`, stdout empty; `current_text(None)` → `input source: (unknown)\nsound: neutral\n`; `current_text(Some("com.apple.keylayout.Thai"))` → `input source: com.apple.keylayout.Thai\nsound: thai\n`; `run(["current"])` → exit 0, stderr empty, two lines with `input source: ` and a valid `sound: ` label; verify `cargo test` fails before the commands exist.
- [x] 2.2 Implement `current` and `map` dispatch in `src/cli.rs`, `current_text(Option<&str>)`, `run_current()`, and `map` argument checks (missing ID, extra argument); verify all `cli` tests pass, including the ticket 001 and 002 tests, with `RUSTFLAGS="-D warnings" cargo test`.

## 3. QA — visual check

- [x] 3.1 Run the ticket 003 QA check: `cargo test` is green; `cargo run -q -- map com.apple.keylayout.US` prints `com.apple.keylayout.US -> english` with exit 0; `cargo run -q -- current` prints two lines (`input source: ...`, `sound: ...`) with exit 0; note that the switch-layout steps (English → `english`, Thai → `thai`, a third source → `neutral`) must be done by hand in a GUI session and report which steps were checked.
- [x] 3.2 Confirm scope: `unsafe`, `extern "C"`, and `TIS` appear only inside `mod sys` in `src/input_source.rs`; `Cargo.toml` adds only `core-foundation`; `RUSTFLAGS="-D warnings" cargo build` is clean.

## Workflow follow-up

- Mark ticket 003 done in `_tickets/` after implementation and QA pass (per project convention).
- Archive this OpenSpec change after review.
