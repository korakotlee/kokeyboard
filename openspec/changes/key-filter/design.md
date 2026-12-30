# Design

## Context

Ticket 001 created the crate with `src/filter.rs` as a doc-comment stub and `src/cli.rs` dispatching every known subcommand to the "not implemented yet" error. Design §3.2 fixes the filter rules. Ticket 005 will call the filter from the event-tap callback; that callback must not depend on macOS types in the filter module. See `proposal.md` for why.

## Goals / Non-Goals

**Goals:**
- A pure, allocation-free `should_play` over a plain data struct, with no CoreGraphics types in its signature.
- One conversion point from raw CGEvent flags to filter modifiers.
- A working `explain-filter` command: fixed QA table and custom single-event mode.

**Non-Goals:**
- No event tap, no Input Monitoring permission, no audio.
- No mute/volume check (ticket 006/007 add it at the call site).
- No per-key sound variation.

## Decisions

### Manual bitflags, no crate
`Modifiers` is a `#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)] pub struct Modifiers(u8)` with associated constants `CMD`, `CTRL`, `OPT`, `SHIFT`, `CAPS` and `contains`, `is_empty`, `union`/`BitOr`. The project has no dependencies and five flags do not need the `bitflags` crate.

*Alternative:* `bitflags` crate. Rejected: extra dependency for little gain.

### Types and evaluation order
```rust
pub struct KeyEvent { pub keycode: u16, pub modifiers: Modifiers, pub autorepeat: bool }
pub enum SilentReason { ModifierKey, Shortcut, AutoRepeat } // Display: "modifier key", "shortcut", "auto-repeat"
pub enum Decision { Play, Silent(SilentReason) }           // Display: "PLAY", "silent (<reason>)"
pub fn should_play(event: &KeyEvent) -> Decision
```
Order of checks (first match wins):
1. keycode in `[55, 54, 56, 60, 58, 61, 59, 62, 57, 63]` → `Silent(ModifierKey)`
2. `CMD | CTRL | OPT` set → `Silent(Shortcut)`
3. `autorepeat` → `Silent(AutoRepeat)`
4. otherwise → `Play`

The order comes from the test plan: a modifier key with auto-repeat or Cmd held is still `ModifierKey` (test 9, 10), and a Cmd chord with auto-repeat is still `Shortcut`.

### CG flag conversion
`Modifiers::from_cg(flags: u64) -> Modifiers` maps `0x0010_0000` → CMD, `0x0004_0000` → CTRL, `0x0008_0000` → OPT, `0x0002_0000` → SHIFT, `0x0001_0000` → CAPS and ignores all other bits. `KeyEvent::from_cg(keycode: u16, flags: u64, autorepeat: bool) -> KeyEvent` wraps it.

The ticket text names `from_cg(modifiers, autorepeat)`; that mixes flags with the repeat flag and has no keycode. Splitting it into `Modifiers::from_cg(flags)` plus `KeyEvent::from_cg(keycode, flags, autorepeat)` keeps the "one conversion point" rule and covers test 11. Ticket 005 uses `KeyEvent::from_cg` and nothing else.

*Alternative:* read `CGEventFlags` directly in the filter. Rejected: it would pull CoreGraphics into the pure module and break the no-permission test rule.

### CLI parsing in `src/cli.rs`
`explain-filter` is dispatched before the generic stub branch. Its arguments are scanned left to right:

| Option | Meaning | Errors |
|---|---|---|
| `--keycode N` | decimal `u16` keycode, selects custom mode | missing value, non-numeric, > 65535 |
| `--mods list` | comma-separated `cmd`, `ctrl`, `opt`, `shift`, `caps` | missing value, empty item, unknown name, given without `--keycode` |
| `--repeat` | set `autorepeat` | given without `--keycode` |

Any other token is an error. Errors go to stderr as one line naming the bad token, stdout stays empty, exit code 2 (the convention from `cli-interface`). No options → table mode.

Custom mode output uses the same three-column format as the table:
`{:<25}{:<17}{}` with case `keycode N`, flags cell, result cell, then newline. Example: `keycode 8` / `CTRL` / `silent (shortcut)`.

Flags cell: constants in the order `CMD`, `CTRL`, `OPT`, `SHIFT`, `CAPS`, then `REPEAT` if set; joined by `,`; `-` if empty. This matches the ticket §11 table column alignment (col 1 width 25, col 2 width 17).

Table rows are a fixed list of `(case, KeyEvent)` pairs in the same order as ticket §11, rendered through the same function as custom mode, so the table and a custom line can never disagree.

### Tests
- `src/filter.rs` unit tests: all 11 filter cases from ticket §12 (modifier keycodes, chords, Shift/Caps, auto-repeat, precedence, `from_cg` bit mapping including unrelated bits).
- `src/cli.rs` unit tests: default table has header plus 10 rows in order; custom `--keycode 8 --mods ctrl`, `--mods cmd,shift`, plain keycode, `--repeat`; invalid keycode, unknown modifier, missing value, `--mods` without `--keycode`; flags order when modifiers are given out of order (e.g. `--mods shift,cmd` prints `CMD,SHIFT`).

## Risks / Trade-offs

- [Apple keycode table assumed ANSI] → Codes match design §3.2 and ticket §3; a wrong code would be caught by the unit tests only if the list is wrong in the same way. Documented in one constant `MODIFIER_KEYCODES`.
- [Table formatting drifts from QA sample] → Widths 25/17 come from ticket §11; one render function for both modes; test asserts exact first row and header.
- [Duplicate parsing code between future commands] → Parsing helpers stay small and local for now; revisit when ticket 004/006 add more options (as noted in ticket 001 design).
- [Caps Lock flag vs keycode] → The Caps Lock *key* (57) is silent; the Caps Lock *flag* (CAPS) on a letter plays. Covered by separate tests.

## Migration Plan

Additive, replacing one stub and one dispatch arm. Rollback: restore the stub comments in `src/filter.rs` and the stub branch drop in `src/cli.rs`.
