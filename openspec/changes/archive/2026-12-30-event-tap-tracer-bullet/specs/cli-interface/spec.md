# Spec Delta

## MODIFIED Requirements

### Requirement: Unavailable subcommand fails cleanly
A known subcommand that is not yet implemented SHALL write one error line naming the subcommand to standard error and exit with code 2. It MUST NOT panic and MUST NOT write to standard output.

#### Scenario: Stubbed subcommand
- **WHEN** the user runs `kokeyboard run`
- **THEN** standard error names `run` and says it is not implemented yet, standard output is empty, and the exit code is 2
