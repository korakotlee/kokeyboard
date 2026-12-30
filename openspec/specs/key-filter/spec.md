# key-filter Specification

## Purpose

Decides for each key-down event whether KoKeyboard plays a sound or stays silent, and gives the reason when it is silent. It also defines the `explain-filter` command that shows these decisions.

## Requirements

### Requirement: Modifier-only keys are silent
Key-down events for modifier keycodes SHALL be silent with the reason `modifier key`. The keycodes are: 55 and 54 (Command), 56 and 60 (Shift), 58 and 61 (Option), 59 and 62 (Control), 57 (Caps Lock), and 63 (Fn). Held modifiers and auto-repeat do not change this.

#### Scenario: Shift key alone
- **WHEN** keycode 56 is pressed with no modifiers and no auto-repeat
- **THEN** the decision is silent with reason `modifier key`

#### Scenario: Every modifier keycode is silent
- **WHEN** any of keycodes 55, 54, 56, 60, 58, 61, 59, 62, 57, 63 is pressed with Shift held
- **THEN** the decision is silent with reason `modifier key`

#### Scenario: Modifier key auto-repeat
- **WHEN** keycode 56 is pressed with auto-repeat set and no modifiers
- **THEN** the decision is silent with reason `modifier key`

#### Scenario: Cmd and Ctrl keys themselves
- **WHEN** keycode 55 (Command) is pressed with Command held, or keycode 59 (Control) is pressed with Control held
- **THEN** the decision is silent with reason `modifier key`

### Requirement: Shortcut chords are silent
A non-modifier key pressed while Command, Control, or Option is held SHALL be silent with the reason `shortcut`. This holds with or without Shift or Caps Lock.

#### Scenario: Command, Control, and Option chords
- **WHEN** keycode 8 is pressed with Command held, with Control held, or with Option held
- **THEN** the decision is silent with reason `shortcut`

#### Scenario: Command wins over Shift
- **WHEN** keycode 6 is pressed with Command and Shift held
- **THEN** the decision is silent with reason `shortcut`

### Requirement: Shift and Caps Lock still play
A non-modifier key with no Command, Control, or Option held SHALL play, even when Shift or Caps Lock is held.

#### Scenario: Plain letter
- **WHEN** keycode 0 is pressed with no modifiers and no auto-repeat
- **THEN** the decision is play

#### Scenario: Shift letter
- **WHEN** keycode 0 is pressed with Shift held
- **THEN** the decision is play

#### Scenario: Caps Lock and Shift plus Caps Lock
- **WHEN** keycode 0 is pressed with Caps Lock held, or with Shift and Caps Lock held
- **THEN** the decision is play

### Requirement: Auto-repeat is silent
An auto-repeat event for a non-modifier key with no Command, Control, or Option held SHALL be silent with the reason `auto-repeat`.

#### Scenario: Held letter key repeats
- **WHEN** keycode 0 is pressed with auto-repeat set and no modifiers
- **THEN** the decision is silent with reason `auto-repeat`

### Requirement: Unknown keycodes are character keys
Any keycode that is not one of the ten modifier keycodes SHALL be treated as a character key. Unknown keycodes therefore play when no chord rule makes them silent.

#### Scenario: High keycode without modifiers
- **WHEN** keycode 200 is pressed with no modifiers and no auto-repeat
- **THEN** the decision is play

### Requirement: CoreGraphics flags map to the filter modifiers
Raw CoreGraphics event flags SHALL map to the filter's modifier set: Command `0x00100000`, Control `0x00040000`, Option `0x00080000`, Shift `0x00020000`, Caps Lock `0x00010000`. Bits outside these five SHALL be ignored.

#### Scenario: All five flags set
- **WHEN** the raw flags value is `0x001F0000`
- **THEN** the mapped modifiers are Command, Control, Option, Shift, and Caps Lock

#### Scenario: Unrelated bits are ignored
- **WHEN** the raw flags value has only unrelated bits set (for example `0x00000010`)
- **THEN** the mapped modifiers are empty

### Requirement: explain-filter table
`kokeyboard explain-filter` with no options SHALL print a table with the header `case`, `flags`, `result` and ten rows, and exit with code 0. Each result cell is `PLAY` or `silent (<reason>)`. The flags cell lists modifier names in the order `CMD`, `CTRL`, `OPT`, `SHIFT`, `CAPS`, then `REPEAT`, joined by a comma, or `-` when none apply.

#### Scenario: Default table
- **WHEN** the user runs `kokeyboard explain-filter`
- **THEN** standard output shows these ten rows in order: `letter A` / `-` / `PLAY`; `shift + A` / `SHIFT` / `PLAY`; `cmd + C` / `CMD` / `silent (shortcut)`; `ctrl + C` / `CTRL` / `silent (shortcut)`; `option + E` / `OPT` / `silent (shortcut)`; `cmd + shift + Z` / `CMD,SHIFT` / `silent (shortcut)`; `shift key alone` / `-` / `silent (modifier key)`; `caps lock key alone` / `-` / `silent (modifier key)`; `letter A, hold (repeat)` / `REPEAT` / `silent (auto-repeat)`; `letter A, caps lock on` / `CAPS` / `PLAY`; and the exit code is 0

### Requirement: explain-filter custom event
`kokeyboard explain-filter --keycode N [--mods cmd,ctrl,opt,shift,caps] [--repeat]` SHALL print exactly one decision line for that event and exit with code 0. The line has the same three columns: case `keycode N`, the flags cell, and the result cell. `--mods` takes comma-separated names from `cmd`, `ctrl`, `opt`, `shift`, `caps`. `--repeat` marks the event as auto-repeat.

#### Scenario: Control plus C
- **WHEN** the user runs `kokeyboard explain-filter --keycode 8 --mods ctrl`
- **THEN** standard output has one line with `keycode 8`, `CTRL`, and `silent (shortcut)`, and the exit code is 0

#### Scenario: Command plus Shift
- **WHEN** the user runs `kokeyboard explain-filter --keycode 8 --mods cmd,shift`
- **THEN** standard output has one line with `keycode 8`, `CMD,SHIFT`, and `silent (shortcut)`

#### Scenario: Plain keycode
- **WHEN** the user runs `kokeyboard explain-filter --keycode 8`
- **THEN** standard output has one line with `keycode 8`, `-`, and `PLAY`

#### Scenario: Repeat flag
- **WHEN** the user runs `kokeyboard explain-filter --keycode 0 --repeat`
- **THEN** standard output has one line with `keycode 0`, `REPEAT`, and `silent (auto-repeat)`

### Requirement: explain-filter rejects bad input
`explain-filter` SHALL write an error line to standard error, write nothing to standard output, and exit with code 2 when custom-event options are invalid: a missing or unknown option, `--keycode` without a value, a non-numeric or out-of-range keycode, an unknown modifier name, or `--mods` or `--repeat` without `--keycode`.

#### Scenario: Non-numeric keycode
- **WHEN** the user runs `kokeyboard explain-filter --keycode abc`
- **THEN** standard error names the bad value, standard output is empty, and the exit code is 2

#### Scenario: Unknown modifier
- **WHEN** the user runs `kokeyboard explain-filter --keycode 8 --mods hyper`
- **THEN** standard error names `hyper`, standard output is empty, and the exit code is 2

#### Scenario: Missing keycode value
- **WHEN** the user runs `kokeyboard explain-filter --keycode`
- **THEN** standard error reports the missing value, standard output is empty, and the exit code is 2
