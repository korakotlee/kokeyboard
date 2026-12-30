**Type:** [x] Feature Request  |  [ ] Bug / Defect  |  [ ] UI / UX  |  [ ] Backend / Performance  |  [ ] External Integration
**Phase:** [ ] 1. Foundation & Tooling  |  [x] 2. Domain Modeling & Core Architecture  |  [ ] 3. Vertical Slice / Tracer Bullet  |  [ ] 4. MVP Feature Buildout  |  [ ] 5. Operational Readiness & Polish  |  [ ] 6. Hardening & Launch

**Status:** Open
**Depends on:** 001
**Design reference:** `docs/kokeyboard-design.md` §3.2 (Q1, Q8)

---

### 1. Summary
Implement the pure key filter: decide for each key-down event whether it should play a sound, and if not, why. Add a CLI command that shows the decision for a scripted set of key events.

### 2. Context & Problem
* **Current Behavior:** `src/filter.rs` is an empty stub.
* **Expected Behavior:** `filter::should_play(&KeyEvent) -> Decision` returns `Decision::Play` or `Decision::Silent(SilentReason)`:
  * modifier-only keys are silent: Cmd (55, 54), Shift (56, 60), Option (58, 61), Ctrl (59, 62), Caps Lock (57), Fn (63);
  * keys pressed with Cmd, Ctrl, or Option held are silent;
  * Shift may be held (Shift+letter plays);
  * Caps Lock may be on (a letter with the Caps Lock flag plays);
  * auto-repeat key events are silent;
  * every other character key plays.

### 3. Acceptance Criteria
- [ ] `KeyEvent { keycode: u16, modifiers: Modifiers, autorepeat: bool }` and `Modifiers` bitflags (`CMD`, `CTRL`, `OPT`, `SHIFT`, `CAPS`) defined in `src/filter.rs`; no CoreGraphics types leak into this module.
- [ ] `should_play` handles all rules above.
- [ ] A helper `from_cg(modifiers: u64, autorepeat: bool)` converts raw CGEvent flags into `Modifiers` (used by ticket 005).
- [ ] `kokeyboard explain-filter` prints the QA table (case → PLAY / silent:reason).
- [ ] `kokeyboard explain-filter --keycode N --mods cmd,shift --repeat` prints one decision line for a custom event.
- [ ] All unit tests pass; no macOS API is called in this ticket.

### 4. Data Model
* **Storage & Schema:** None.
* **Transactions & Consistency:** Pure function: same input always gives the same output.
* **Lifecycle & Compliance:** Key codes are not stored or logged by this module.

### 5. System Architecture
* **Design & Alignment:** Pure domain module per design §3.2. Used by the event tap callback in 005 and by the menu preview in 007 (preview bypasses the filter on purpose).
* **Workload & Constraints:** Called on every key-down; runs in well under 1 µs, no allocation.
* **Boundaries & State:** Stateless.
* **Tech Stack & Dependencies:** Rust only.
* **Modularity:** `SilentReason` enum: `ModifierKey`, `Shortcut`, `AutoRepeat`. Display text: `modifier key`, `shortcut`, `auto-repeat`.

### 6. Reliability & Resilience
* **Known Risks:** A wrong keycode silences a real character key or plays on a modifier. Keycodes follow the Apple virtual keycode table (ANSI); covered by tests.
* **Concurrency & Synchronization:** None (stateless).
* **Fault Tolerance & Fallbacks:** Unknown keycodes are treated as character keys (play) — the safe default is to make a sound, never to swallow events (this module never blocks keys anyway).
* **Blast Radius Containment:** Filter cannot affect the keystroke; it only returns a decision.
* **Observability & Logging:** `explain-filter` output is the observable surface.

### 7. Design & User Interface (When applicable)
* **User Interaction & Flows:** User runs `kokeyboard explain-filter` to see all cases, or with `--keycode` to test one event.
* **Components & Layout:** Table with columns: `case`, `flags`, `result`. Result is `PLAY` or `silent (reason)`.
* **State Handling:** Not applicable.
* **Accessibility (a11y):** Words, not colors, show the result.

### 8. Technical Context
* **Affected Areas:** `src/filter.rs`, `src/cli.rs` (new `explain-filter` command).
* **Implementation Approach:** TDD: write every case in section 12 as a test first (`tests` module in `src/filter.rs`), watch them fail, then implement. Add the CLI command after the function is green.
* **Dependencies & Blockers:** 001.
* **Refactoring & Reuse:** `from_cg` is the single place that converts CG flags; 005 must use it, not re-implement it.

### 9. Opportunities & Scope Expansion (Optional)
* **Future Capabilities:** Per-key sound variation later (different click per key row) would extend `Decision::Play` to carry a `KeyGroup`.
* **Optimizations:** None needed.

### 10. Alternatives Considered
* **Check keys by character instead of keycode:** rejected; reading the character needs the typed text, which the design forbids (Q5/privacy), and the character depends on the layout.
* **Put the filter inside the tap callback:** rejected; untestable without Input Monitoring permission.

### 11. Visuals & Logs (Optional)
Expected `kokeyboard explain-filter` output (excerpt):
```
case                     flags            result
letter A                 -                PLAY
shift + A                SHIFT            PLAY
cmd + C                  CMD              silent (shortcut)
ctrl + C                 CTRL             silent (shortcut)
option + E               OPT              silent (shortcut)
cmd + shift + Z          CMD,SHIFT        silent (shortcut)
shift key alone          -                silent (modifier key)
caps lock key alone      -                silent (modifier key)
letter A, hold (repeat)  REPEAT           silent (auto-repeat)
letter A, caps lock on   CAPS             PLAY
```

### 12. TDD Test Plan (write first)
1. Plain letter key (e.g. 0) → Play.
2. Each modifier keycode (55, 54, 56, 60, 58, 61, 59, 62, 57, 63) → Silent(ModifierKey), even with Shift held.
3. Letter + CMD → Silent(Shortcut); + CTRL → Shortcut; + OPT → Shortcut.
4. Letter + SHIFT → Play.
5. Letter + CAPS → Play.
6. Letter + SHIFT + CAPS → Play.
7. Letter + CMD + SHIFT → Shortcut (Cmd wins).
8. Letter + autorepeat, no modifiers → Silent(AutoRepeat).
9. Modifier key + autorepeat → Silent(ModifierKey).
10. Modifier key + CMD held (e.g. Cmd+Tab sends Tab with CMD; Tab with CMD → Shortcut; Cmd key itself → ModifierKey).
11. `from_cg`: raw bits map to the right `Modifiers` for CMD, CTRL, OPT, SHIFT, CAPS; unrelated bits ignored.
12. `explain-filter --keycode 8 --mods ctrl` → line says `silent (shortcut)`.

### 13. QA — Visual Check
1. `cargo test` → filter tests pass.
2. `cargo run -- explain-filter` → table matches section 11 (10 rows).
3. `cargo run -- explain-filter --keycode 8 --mods cmd,shift` → `silent (shortcut)`.
4. `cargo run -- explain-filter --keycode 8` → `PLAY`.
