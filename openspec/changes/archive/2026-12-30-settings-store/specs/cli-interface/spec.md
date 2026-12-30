# Spec Delta

## ADDED Requirements

### Requirement: settings show prints path and values
`kokeyboard settings show` SHALL print the settings file path followed by the current values in the form `muted: <bool>  volume: <two decimals>`.

#### Scenario: Show output format
- **WHEN** the user runs `kokeyboard settings show`
- **THEN** standard output contains a `path:` line with the settings file path and a line `muted: false  volume: 0.50`, and the exit code is 0

### Requirement: settings set saves and prints new values
`kokeyboard settings set [--muted true|false] [--volume 0.0-1.0]` SHALL save the provided values and print the resulting values in the form `muted: <bool>  volume: <two decimals>`.

#### Scenario: Set volume
- **WHEN** the user runs `kokeyboard settings set --volume 0.8 --muted false`
- **THEN** the file is updated and standard output contains `muted: false  volume: 0.80`, and the exit code is 0

#### Scenario: Set muted only
- **WHEN** the user runs `kokeyboard settings set --muted true`
- **THEN** the file is updated and standard output contains `muted: true  volume: 0.50`, and the exit code is 0

### Requirement: settings set rejects out-of-range volume
`kokeyboard settings set` SHALL reject a `--volume` value outside 0.0–1.0 with one error line on standard error, exit code 2, and no change to the file.

#### Scenario: Volume out of range
- **WHEN** the user runs `kokeyboard settings set --volume 9`
- **THEN** standard error has one error line, standard output is empty, the exit code is 2, and the settings file is unchanged

### Requirement: settings set rejects bad arguments
`kokeyboard settings set` SHALL write one error line to standard error, write nothing to standard output, and exit with code 2 when `--muted` is not `true` or `false`, `--volume` is not a number, or an option is missing its value or unknown.

#### Scenario: Bad muted value
- **WHEN** the user runs `kokeyboard settings set --muted maybe`
- **THEN** standard error has one error line, standard output is empty, and the exit code is 2

### Requirement: settings requires a subcommand
`kokeyboard settings` with no subcommand SHALL write one error line to standard error and exit with code 2.

#### Scenario: Missing subcommand
- **WHEN** the user runs `kokeyboard settings`
- **THEN** standard error has one error line, standard output is empty, and the exit code is 2
