# Spec Delta

## MODIFIED Requirements

### Requirement: Help lists the command surface
`kokeyboard --help` SHALL print usage text to standard output and exit with code 0. The help text MUST list every subcommand: `run`, `watch`, `play`, `current`, `map`, `explain-filter`, `settings`, `plist`, `gen-samples`.

#### Scenario: Help shows all subcommands
- **WHEN** the user runs `kokeyboard --help`
- **THEN** standard output contains a usage line and the names `run`, `watch`, `play`, `current`, `map`, `explain-filter`, `settings`, `plist`, and `gen-samples`, and the exit code is 0

### Requirement: Unavailable subcommand fails cleanly
A known subcommand that is not yet implemented SHALL write one error line naming the subcommand to standard error and exit with code 2. It MUST NOT panic and MUST NOT write to standard output.

#### Scenario: Stubbed subcommand
- **WHEN** the user runs `kokeyboard watch`
- **THEN** standard error names `watch` and says it is not implemented yet, standard output is empty, and the exit code is 2
