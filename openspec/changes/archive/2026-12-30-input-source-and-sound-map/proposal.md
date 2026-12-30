# Proposal

## Why

KoKeyboard picks the sound from the macOS current input source (design §3.3, Q2 and Q6). To do that, the app needs two things: a way to read the live input source ID, and a pure table that turns an ID into one of three sound sets. `src/input_source.rs` is still an empty stub from ticket 001. This change adds both, plus the `current` and `map` commands so the user can see the ID and the chosen sound.

## What Changes

- Implement `src/input_source.rs`:
  - `SoundSet { English, Thai, Neutral }` with `label()` → `english`, `thai`, `neutral`.
  - `map_input_source_id(id: &str) -> SoundSet`: exact, case-sensitive table. `com.apple.keylayout.ABC` and `com.apple.keylayout.US` → English; `com.apple.keylayout.Thai` and `com.apple.keylayout.Thai-Puthai` → Thai; every other ID and an empty string → Neutral.
  - `current_input_source_id() -> Option<String>`: reads the live input source ID through the Text Input Source API (Carbon framework) in a small private `sys` module. Returns `None` on any failure and never panics.
- Add a `map_current_input_source() -> (Option<String>, SoundSet)` style helper so `None` maps to Neutral (callers do not need to special-case it).
- Replace the `current` and `map` stubs in `src/cli.rs`:
  - `kokeyboard current` prints `input source: <id or (unknown)>` and `sound: <english|thai|neutral>`, exit 0.
  - `kokeyboard map <id>` prints `<id> -> <sound>`, exit 0, without calling macOS APIs.
  - `kokeyboard map` with no ID, or with extra arguments, is a usage error: one line on stderr, empty stdout, exit 2.
- Add the `core-foundation` crate as the first dependency, only for `CFString` conversion in `src/input_source.rs`.

## Capabilities

### New Capabilities
- `input-source-map`: the input source ID to sound set table, the live input source lookup, and the `current` and `map` commands.

### Modified Capabilities
<!-- none: `cli-interface` only covers `--version`, `--help`, invalid commands, and subcommands that are NOT yet implemented. `current` and `map` leave that set; the other stubs still follow the same rule, so no requirement text changes. -->

## Impact

- Changed files: `src/input_source.rs` (table, FFI `sys` module, tests), `src/cli.rs` (`current` and `map` dispatch, tests), `Cargo.toml` and `Cargo.lock` (`core-foundation`), `docs/kokeyboard-design.md` (only if we want to fix the "prefix" wording in §3.3; optional, see design.md).
- Ticket reference: `_tickets/003-input-source-and-sound-map.md`.
- No audio, no event tap, no permissions, no stored data. The TIS lookup works in a normal GUI login session with no special permission.
