# Design

## Context

Ticket 002 filled `src/filter.rs` with a pure key filter. `src/input_source.rs` is still a doc-comment stub, and the crate has no dependencies (`Cargo.toml`). Design §3.3 picks the sound from the macOS current input source through the Text Input Source API. Ticket 003 adds the ID table, a thin FFI lookup, and the `current` and `map` commands. See `proposal.md` for why.

## Goals / Non-Goals

**Goals:**
- A pure, exact-match ID table: `com.apple.keylayout.ABC` and `.US` → English; `.Thai` and `.Thai-Puthai` → Thai; everything else (including empty and missing) → Neutral.
- A thin live lookup behind a private `sys` module. All `unsafe`, all `extern "C"`, and all Carbon links live there.
- `kokeyboard current` and `kokeyboard map <id>` with stable output and exit codes.

**Non-Goals:**
- No caching, no layout-change notification (later optimization, design §3.3).
- No `sounds.toml` table (future capability).
- No audio, no event tap, no permissions.
- No change to `docs/kokeyboard-design.md`.

## Decisions

### Types and table
```rust
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SoundSet { English, Thai, Neutral }
impl SoundSet { pub fn label(self) -> &'static str } // "english" | "thai" | "neutral"

pub fn map_input_source_id(id: &str) -> SoundSet
pub fn sound_for_source(id: Option<&str>) -> SoundSet // None -> Neutral, Some -> map_input_source_id
pub fn current_input_source_id() -> Option<String>    // thin wrapper over sys
```

`map_input_source_id` uses an exhaustive `match id { "com.apple.keylayout.ABC" | "com.apple.keylayout.US" => English, "com.apple.keylayout.Thai" | "com.apple.keylayout.Thai-Puthai" => Thai, _ => Neutral }`. Exact and case-sensitive by construction; no prefix logic.

**Design doc alignment:** §3.3 now says the ID is matched exactly and case-sensitively with no prefix matching, matching ticket 003 §3 and test 7 (`com.apple.keylayout.ThaiExtra` → Neutral).

### FFI isolation
A private `mod sys` inside `src/input_source.rs` holds the only unsafe code:

```rust
#[link(name = "Carbon", kind = "framework")]
extern "C" {
    fn TISCopyCurrentKeyboardInputSource() -> *mut c_void;
    fn TISGetInputSourceProperty(source: *mut c_void, key: *const c_void) -> *mut c_void;
    static kTISPropertyInputSourceID: *const c_void;
}
```

`sys::current_input_source_id()`:
1. Call `TISCopyCurrentKeyboardInputSource()`. If null → `None`.
2. Wrap the owned source with the CoreFoundation create rule (releases it when dropped): `CFString::wrap_under_create_rule(source as CFStringRef)` via `TCFType`, so the returned object is released on drop.
3. Call `TISGetInputSourceProperty(source, kTISPropertyInputSourceID)`. If null → `None`.
4. Wrap the property value with the get rule (it is owned by the source): `CFString::wrap_under_get_rule(value as CFStringRef)`.
5. Return `to_string()` as `Some(String)`.

All steps run inside one `unsafe` block. `current_input_source_id()` is the safe public wrapper. Exact `core-foundation` method names are checked against 0.10.1 when the code is written; `cargo search` confirms `core-foundation = "0.10.1"` is the current version. Use `core-foundation = "0.10"` in `Cargo.toml`.

*Alternative:* bind TIS through `core-foundation-sys` or a wrapper crate. Rejected: two of the ticket's listed crates are not needed for this call; `core-foundation` plus two `extern "C"` lines is enough, as design §5 says.

*Alternative:* call TIS from `tap.rs` later. Rejected: `current` needs it now, and 005 should call the same function.

### CLI
Dispatch `current` and `map` before the generic stub branch in `cli::run`:

- `current`: `run_current()` calls `current_input_source_id()`, then `current_text(id.as_deref())`.
  ```rust
  fn current_text(id: Option<&str>) -> String {
      let shown = id.unwrap_or("(unknown)");
      format!("input source: {shown}\nsound: {}\n", sound_for_source(id).label())
  }
  ```
  The input is a parameter so tests can cover both the known and unknown case without the live API.
- `map`: needs exactly one argument. No argument → `kokeyboard: map: missing input source ID` on stderr, exit 2. More than one → `kokeyboard: map: unexpected argument '<arg>'` (first extra arg), exit 2. One argument → `format!("{id} -> {}\n", map_input_source_id(id).label())`, exit 0. Never calls TIS.

Output uses ` -> ` (ASCII arrow), matching ticket §12 test 9 and §13 step 5 (`... -> english`). The sample in §11 shows `->` in the map example and an arrow-like glyph only in the prose; ASCII is the stable choice.

### Tests
- `src/input_source.rs`:
  - Table: `ABC`, `US` → English; `Thai`, `Thai-Puthai` → Thai; `British`, `com.apple.inputmethod.Korean.2SetKorean`, `com.apple.PressAndHold`, `""` → Neutral.
  - Exactness: `COM.APPLE.KEYLAYOUT.THAI` → Neutral; `com.apple.keylayout.ThaiExtra` → Neutral.
  - Labels: `english`, `thai`, `neutral`.
  - `sound_for_source(None)` → Neutral; `Some("com.apple.keylayout.US")` → English.
  - Isolation guard: a test reads `include_str!("input_source.rs")`, splits at `mod sys`, and asserts the part before it contains no `TIS`, `extern`, or `unsafe`. This makes "the map code does not call TIS" a checking test, not just a convention.
- `src/cli.rs`:
  - `map com.apple.keylayout.US` → `com.apple.keylayout.US -> english`, stderr empty, exit 0.
  - `map com.apple.inputmethod.Kotoeri.RomajiTyping.Japanese` → `... -> neutral`, exit 0.
  - `map` with no ID → exit 2, stderr names the missing ID, stdout empty.
  - `map US extra` → exit 2, stderr names `extra`, stdout empty.
  - `current_text(None)` → `input source: (unknown)` / `sound: neutral`.
  - `current_text(Some("com.apple.keylayout.Thai"))` → `input source: com.apple.keylayout.Thai` / `sound: thai`.
  - `run(["current"])` → exit 0, stderr empty, two lines, first starts with `input source: `, second is one of the three `sound: <label>` lines (live value is not asserted in unit tests).

## Risks / Trade-offs

- [Carbon link or `core-foundation` API mismatch] → The FFI block is one small module; a build error shows up at compile time. Manual QA runs `kokeyboard current` in a GUI session.
- [TIS call in unit tests would be flaky] → No unit test calls TIS; `current` logic is tested through `current_text`, and `run(["current"])` only checks shape and exit code.
- [Layout IDs change after a macOS update] → Unknown IDs fall back to Neutral; `current` prints the raw ID so the user can report it and add it to the table.
- [Non-UTF-8 ID or null handle] → Null checks at each step and `to_string()` failure both return `None` → Neutral.
- [Source-reading isolation test is text-based] → It is a backstop for review; the real guarantee is the private `mod sys` and code review. If formatting changes break it, adjust the marker string, not the rule.
- [Design doc §3.3 wording] → Updated to exact, case-sensitive matching with no prefix matching.

## Migration Plan

Additive. Rollback: restore the two stub arms in `src/cli.rs`, restore the `src/input_source.rs` stub, and remove `core-foundation` from `Cargo.toml`.
