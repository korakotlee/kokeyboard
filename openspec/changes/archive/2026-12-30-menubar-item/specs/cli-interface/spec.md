# Spec Delta

## MODIFIED Requirements

### Requirement: Unavailable subcommand fails cleanly
A known subcommand that is not yet implemented SHALL write one error line naming the subcommand to standard error and exit with code 2. It MUST NOT panic and MUST NOT write to standard output.

#### Scenario: Stubbed subcommand
- **WHEN** the user runs `kokeyboard plist`
- **THEN** standard error names `plist` and says it is not implemented yet, standard output is empty, and the exit code is 2

### Requirement: No arguments maps to the default run mode
Running `kokeyboard` with no arguments SHALL behave the same as `kokeyboard run`.

#### Scenario: No arguments
- **WHEN** the user runs `kokeyboard` with no arguments
- **THEN** the output is the same as for `kokeyboard run` and the exit code is 0 on quit

## ADDED Requirements

### Requirement: run starts the menu bar app
`kokeyboard run` SHALL start the menu bar app and exit with code 0 when the user quits.

#### Scenario: Run starts app
- **WHEN** the user runs `kokeyboard run`
- **THEN** the menu bar app starts and exits with code 0 on quit