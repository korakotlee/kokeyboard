**Type:** [x] Feature Request  |  [ ] Bug / Defect  |  [ ] UI / UX  |  [ ] Backend / Performance  |  [ ] External Integration
**Phase:** [ ] 1. Foundation & Tooling  |  [x] 2. Domain Modeling & Core Architecture  |  [ ] 3. Vertical Slice / Tracer Bullet  |  [ ] 4. MVP Feature Buildout  |  [ ] 5. Operational Readiness & Polish  |  [ ] 6. Hardening & Launch

**Status:** Done
**Depends on:** 001
**Design reference:** `docs/kokeyboard-design.md` §3.3 (Q2, Q6)

---

### 1. Summary
Read the current macOS input source and map its ID to one of three sounds: English, Thai, or Neutral. Add CLI commands so the user can see which sound would play for the current layout or for any ID.

### 2. Context & Problem
* **Current Behavior:** `src/input_source.rs` is an empty stub.
* **Expected Behavior:** `map_input_source_id(id: &str) -> SoundSet` is a pure table; `current_input_source_id() -> Option<String>` reads the live input source through the Text Input Source API. `kokeyboard current` prints the source ID and the chosen sound. Changing the menu bar layout and running it again shows the new sound.

### 3. Acceptance Criteria
- [ ] `enum SoundSet { English, Thai, Neutral }`.
- [ ] Mapping: `com.apple.keylayout.ABC` and `com.apple.keylayout.US` → English; `com.apple.keylayout.Thai`, `com.apple.keylayout.Thai-Puthai` → Thai; every other ID, empty string, and `None` → Neutral.
- [ ] `current_input_source_id()` uses `TISCopyCurrentKeyboardInputSource` and `kTISPropertyInputSourceID`; it never panics on a null handle and returns `None` on failure.
- [ ] `kokeyboard current` prints two lines: `input source: <id or (unknown)>` and `sound: <english|thai|neutral>`; exit 0.
- [ ] `kokeyboard map <id>` prints `<id> → <sound>` for any ID without calling macOS APIs.
- [ ] Tests cover the map table and that the FFI layer is isolated (map tests do not call TIS).

### 4. Data Model
* **Storage & Schema:** None. The map is a static table in code (per Q6, not a user setting).
* **Transactions & Consistency:** Read-only lookup.
* **Lifecycle & Compliance:** Only the input source ID is read; no typed text, no storage, no logging of IDs.

### 5. System Architecture
* **Design & Alignment:** Per design §3.3. Ticket 005 calls `current_input_source_id()` then `map_input_source_id()` on every key and on layout change.
* **Workload & Constraints:** Called per key; the TIS call is expected to take microseconds. Caching on `kTISNotifySelectedKeyboardInputSourceChanged` is a later optimization (not in this ticket).
* **Boundaries & State:** Pure `map_input_source_id` plus a thin `sys` submodule with the two FFI functions. Only `sys` links against the Carbon framework.
* **Tech Stack & Dependencies:** `core-foundation` crate for `CFString`/`CFTypeRef`, plus `#[link(name = "Carbon", kind = "framework")] extern "C"` declarations for `TISCopyCurrentKeyboardInputSource` and `TISGetInputSourceProperty`.
* **Modularity:** `src/input_source.rs`: `SoundSet`, `map_input_source_id`, `current_input_source_id`, `SoundSet::label()`.

### 6. Reliability & Resilience
* **Known Risks:** Null TIS handle, missing property, non-UTF-8 ID, or renamed layout IDs after a macOS update.
* **Concurrency & Synchronization:** TIS calls are safe from the thread that owns the event tap callback; the function is reentrant for reads. No shared mutable state.
* **Fault Tolerance & Fallbacks:** Any failure (None, unknown ID, CFString conversion failure) falls back to `SoundSet::Neutral`.
* **Blast Radius Containment:** Mapping errors only change the sound; they never stop key handling.
* **Observability & Logging:** `kokeyboard current` prints the raw ID so an unknown layout can be diagnosed and added to the table.

### 7. Design & User Interface (When applicable)
* **User Interaction & Flows:** Switch layout in the menu bar → run `kokeyboard current` → see the chosen sound. `kokeyboard map <id>` answers "what would this ID play?" without switching layouts.
* **Components & Layout:** Plain two-line output (see section 11).
* **State Handling:** Not applicable.
* **Accessibility (a11y):** Plain text.

### 8. Technical Context
* **Affected Areas:** `src/input_source.rs`, `src/cli.rs` (`current`, `map`).
* **Implementation Approach:** TDD on `map_input_source_id` and `SoundSet::label`; write the FFI read after, and verify it by hand with `kokeyboard current` (needs a logged-in GUI session, no special permission).
* **Dependencies & Blockers:** 001. Real behavior needs a GUI login session (works in Terminal on this Mac).
* **Refactoring & Reuse:** `SoundSet` is the input type for the sound map and the mixer in 004.

### 9. Opportunities & Scope Expansion (Optional)
* **Future Capabilities:** A `sounds.toml` table to add more Latin layouts without code changes (design §3.3 mentions it as an option).
* **Optimizations:** Cache the TIS result behind a callback for layout-change notifications.

### 10. Alternatives Considered
* **Read the layout of the frontmost app instead of the system input source:** rejected in Q2; the system input source is what the menu bar shows.
* **Use the typed character to guess the layout:** rejected; needs reading text (privacy) and fails for punctuation.

### 11. Visuals & Logs (Optional)
Expected output:
```
$ kokeyboard current
input source: com.apple.keylayout.Thai
sound: thai
$ kokeyboard map com.apple.keylayout.US
com.apple.keylayout.US -> english
$ kokeyboard map com.apple.inputmethod.Kotoeri.RomajiTyping.Japanese
com.apple.inputmethod.Kotoeri.RomajiTyping.Japanese -> neutral
```

### 12. TDD Test Plan (write first)
1. `com.apple.keylayout.ABC` → English.
2. `com.apple.keylayout.US` → English.
3. `com.apple.keylayout.Thai` → Thai.
4. `com.apple.keylayout.Thai-Puthai` → Thai.
5. `com.apple.keylayout.British`, `com.apple.inputmethod.Korean.2SetKorean`, `com.apple.PressAndHold`, `""` → Neutral.
6. Exact match: `COM.APPLE.KEYLAYOUT.THAI` → Neutral (table is case-sensitive).
7. Prefix/longer ID: `com.apple.keylayout.ThaiExtra` → Neutral (no prefix matching).
8. `SoundSet::label()` → `english`, `thai`, `neutral`.
9. CLI `map <id>` output format `id -> sound`.

### 13. QA — Visual Check
1. `cargo test` → input source tests pass.
2. With English layout active: `cargo run -- current` → `sound: english`.
3. Switch to Thai in the menu bar: `cargo run -- current` → `input source: com.apple.keylayout.Thai`, `sound: thai`.
4. Add any third layout (e.g. Emoji or a Japanese IME) and select it: `cargo run -- current` → `sound: neutral`.
5. `cargo run -- map com.apple.keylayout.US` → `... -> english` (matches section 11).
