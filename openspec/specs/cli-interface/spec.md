# cli-interface Specification

## Purpose

Defines how the `kokeyboard` command responds to `--version`, `--help`, and invalid or not-yet-available commands, so scripts and QA steps can rely on stable output and exit codes.

## Requirements

### Requirement: Version command
`kokeyboard --version` SHALL print the single line `kokeyboard <version>` to standard output and exit with code 0.

#### Scenario: Version is printed
- **WHEN** the user runs `kokeyboard --version`
- **THEN** standard output is `kokeyboard 0.1.0` (followed by a newline), standard error is empty, and the exit code is 0

### Requirement: Help lists the command surface
`kokeyboard --help` SHALL print usage text to standard output and exit with code 0. The help text MUST list every subcommand: `run`, `watch`, `play`, `current`, `map`, `explain-filter`, `settings`, `plist`, `gen-samples`.

#### Scenario: Help shows all subcommands
- **WHEN** the user runs `kokeyboard --help`
- **THEN** standard output contains a usage line and the names `run`, `watch`, `play`, `current`, `map`, `explain-filter`, `settings`, `plist`, and `gen-samples`, and the exit code is 0

### Requirement: Unknown command is rejected
An unrecognized command SHALL write the usage line to standard error and exit with code 2. It MUST NOT write to standard output or panic.

#### Scenario: Unknown command
- **WHEN** the user runs `kokeyboard bogus`
- **THEN** standard error contains the usage line, standard output is empty, and the exit code is 2

### Requirement: Unavailable subcommand fails cleanly
A known subcommand that is not yet implemented SHALL write one error line naming the subcommand to standard error and exit with code 2. It MUST NOT panic and MUST NOT write to standard output.

#### Scenario: Stubbed subcommand
- **WHEN** the user runs `kokeyboard watch`
- **THEN** standard error names `watch` and says it is not implemented yet, standard output is empty, and the exit code is 2

### Requirement: No arguments maps to the default run mode
Running `kokeyboard` with no arguments SHALL behave the same as `kokeyboard run`. While `run` is not yet implemented, this prints the not-implemented error for `run` to standard error and exits with code 2.

#### Scenario: No arguments
- **WHEN** the user runs `kokeyboard` with no arguments
- **THEN** the output is the same as for `kokeyboard run` and the exit code is 2
