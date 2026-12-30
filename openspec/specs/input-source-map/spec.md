# input-source-map Specification

## Purpose

Turns the macOS current input source into the sound set that KoKeyboard plays. It defines the ID table (English, Thai, or Neutral), the live lookup, and the `current` and `map` commands that show the result.

## Requirements

### Requirement: Sound sets have labels
The system SHALL have three sound sets: English, Thai, and Neutral. Each set SHALL have the label `english`, `thai`, or `neutral`, and these labels SHALL be the text the CLI prints.

#### Scenario: Labels
- **WHEN** the label of each sound set is read
- **THEN** English gives `english`, Thai gives `thai`, and Neutral gives `neutral`

### Requirement: English IDs map to English
The input source IDs `com.apple.keylayout.ABC` and `com.apple.keylayout.US` SHALL map to the English sound set.

#### Scenario: ABC layout
- **WHEN** the ID is `com.apple.keylayout.ABC`
- **THEN** the sound set is English

#### Scenario: US layout
- **WHEN** the ID is `com.apple.keylayout.US`
- **THEN** the sound set is English

### Requirement: Thai IDs map to Thai
The input source IDs `com.apple.keylayout.Thai` and `com.apple.keylayout.Thai-Puthai` SHALL map to the Thai sound set.

#### Scenario: Thai layout
- **WHEN** the ID is `com.apple.keylayout.Thai`
- **THEN** the sound set is Thai

#### Scenario: Thai-Puthai layout
- **WHEN** the ID is `com.apple.keylayout.Thai-Puthai`
- **THEN** the sound set is Thai

### Requirement: Other IDs map to Neutral
Every input source ID not listed for English or Thai SHALL map to the Neutral sound set. This includes an empty ID and a missing ID (no current input source).

#### Scenario: Other layouts and input methods
- **WHEN** the ID is `com.apple.keylayout.British`, `com.apple.inputmethod.Korean.2SetKorean`, or `com.apple.PressAndHold`
- **THEN** the sound set is Neutral

#### Scenario: Empty ID
- **WHEN** the ID is the empty string
- **THEN** the sound set is Neutral

#### Scenario: Missing ID
- **WHEN** no input source ID is available
- **THEN** the sound set is Neutral

### Requirement: ID matching is exact and case-sensitive
The ID table SHALL match the full ID only. It SHALL NOT use prefix matching, and it SHALL be case-sensitive.

#### Scenario: Upper-case ID
- **WHEN** the ID is `COM.APPLE.KEYLAYOUT.THAI`
- **THEN** the sound set is Neutral

#### Scenario: Longer ID with a known prefix
- **WHEN** the ID is `com.apple.keylayout.ThaiExtra`
- **THEN** the sound set is Neutral

### Requirement: Live input source lookup is safe
The live lookup SHALL read the current input source ID from macOS and SHALL return no ID on any failure, including a null handle, a missing property, and a value that cannot become a UTF-8 string. It SHALL NOT panic.

#### Scenario: Lookup fails
- **WHEN** the input source handle is null or the ID property is absent
- **THEN** the lookup returns no ID and the sound set for no ID is Neutral

### Requirement: The map table does not call macOS
Mapping an ID to a sound set SHALL be a pure function of the ID string. The `map` command SHALL NOT call macOS input source APIs.

#### Scenario: Map command does not need the live source
- **WHEN** the user runs `kokeyboard map <id>` on a machine where no input source can be read
- **THEN** the command still prints the mapped sound and exits with code 0

### Requirement: current command output
`kokeyboard current` SHALL print exactly two lines to standard output and exit with code 0. Line one is `input source: <id>`, where `<id>` is the live input source ID or `(unknown)` when the lookup fails. Line two is `sound: <label>`.

#### Scenario: Known layout
- **WHEN** the current input source is `com.apple.keylayout.Thai` and the user runs `kokeyboard current`
- **THEN** standard output is `input source: com.apple.keylayout.Thai` then `sound: thai`, and the exit code is 0

#### Scenario: Unknown input source
- **WHEN** the lookup fails and the user runs `kokeyboard current`
- **THEN** standard output is `input source: (unknown)` then `sound: neutral`, and the exit code is 0

### Requirement: map command output
`kokeyboard map <id>` SHALL print one line `<id> -> <label>` to standard output and exit with code 0.

#### Scenario: Known ID
- **WHEN** the user runs `kokeyboard map com.apple.keylayout.US`
- **THEN** standard output is `com.apple.keylayout.US -> english`, standard error is empty, and the exit code is 0

#### Scenario: Unknown ID
- **WHEN** the user runs `kokeyboard map com.apple.inputmethod.Kotoeri.RomajiTyping.Japanese`
- **THEN** standard output is `com.apple.inputmethod.Kotoeri.RomajiTyping.Japanese -> neutral` and the exit code is 0

### Requirement: map command rejects bad arguments
`kokeyboard map` SHALL write one error line to standard error, write nothing to standard output, and exit with code 2 when the ID is missing or when extra arguments are given.

#### Scenario: Missing ID
- **WHEN** the user runs `kokeyboard map`
- **THEN** standard error reports the missing ID, standard output is empty, and the exit code is 2

#### Scenario: Extra argument
- **WHEN** the user runs `kokeyboard map com.apple.keylayout.US extra`
- **THEN** standard error names the extra argument, standard output is empty, and the exit code is 2
