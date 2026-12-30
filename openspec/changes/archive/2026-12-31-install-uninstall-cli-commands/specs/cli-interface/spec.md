# Spec Delta

## MODIFIED Requirements

### Requirement: Help lists the command surface
`kokeyboard --help` SHALL print usage text to standard output and exit with code 0. The help text MUST list every subcommand: `run`, `watch`, `play`, `current`, `map`, `explain-filter`, `settings`, `plist`, `gen-samples`, `install`, `uninstall`.

#### Scenario: Help shows all subcommands
- **WHEN** the user runs `kokeyboard --help`
- **THEN** standard output contains a usage line and the names `run`, `watch`, `play`, `current`, `map`, `explain-filter`, `settings`, `plist`, `gen-samples`, `install`, and `uninstall`, and the exit code is 0

## ADDED Requirements

### Requirement: install command installs the app
`kokeyboard --install` and `kokeyboard install` SHALL run the binary install
flow (copy the current executable, write the plist, bootstrap the agent, open
the Input Monitoring pane), print one PASS line per completed step, and exit
with code 0. They SHALL exit with code 1 on the first failed step, print one
error line to standard error, and write no partial PASS line for the failed step.

#### Scenario: Install by subcommand
- **WHEN** the user runs `kokeyboard install`
- **THEN** the install flow runs and the exit code is 0

#### Scenario: Install by flag
- **WHEN** the user runs `kokeyboard --install`
- **THEN** the install flow runs and the exit code is 0

#### Scenario: Install failure
- **WHEN** any install step fails
- **THEN** standard error has one error line, the exit code is 1, and later
  steps do not run

### Requirement: uninstall command removes the app
`kokeyboard --uninstall` and `kokeyboard uninstall` SHALL run the binary
uninstall flow (bootout the agent, remove the plist, Application Support folder,
and log), print one PASS line per completed step and a note that Input
Monitoring is left untouched, and exit with code 0. They SHALL exit with code 1
on the first failed removal, print one error line to standard error, and write
no partial PASS line for the failed step.

#### Scenario: Uninstall by subcommand
- **WHEN** the user runs `kokeyboard uninstall`
- **THEN** the uninstall flow runs, the Input Monitoring note is printed, and
  the exit code is 0

#### Scenario: Uninstall by flag
- **WHEN** the user runs `kokeyboard --uninstall`
- **THEN** the uninstall flow runs and the exit code is 0

#### Scenario: Uninstall failure
- **WHEN** any uninstall step fails
- **THEN** standard error has one error line, the exit code is 1, and later
  steps do not run

### Requirement: install and uninstall reject extra arguments
`kokeyboard install`, `kokeyboard uninstall`, `kokeyboard --install`, and
`kokeyboard --uninstall` SHALL write one error line to standard error, write
nothing to standard output, and exit with code 2 when given an extra argument.

#### Scenario: Unexpected argument
- **WHEN** the user runs `kokeyboard install extra`
- **THEN** standard error has one error line, standard output is empty, and the
  exit code is 2
