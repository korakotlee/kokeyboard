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
`kokeyboard --help` SHALL print usage text to standard output and exit with code 0. The help text MUST list every subcommand: `run`, `watch`, `play`, `current`, `map`, `explain-filter`, `settings`, `plist`, `gen-samples`, `install`, `uninstall`.

#### Scenario: Help shows all subcommands
- **WHEN** the user runs `kokeyboard --help`
- **THEN** standard output contains a usage line and the names `run`, `watch`, `play`, `current`, `map`, `explain-filter`, `settings`, `plist`, `gen-samples`, `install`, and `uninstall`, and the exit code is 0

### Requirement: Unknown command is rejected
An unrecognized command SHALL write the usage line to standard error and exit with code 2. It MUST NOT write to standard output or panic.

#### Scenario: Unknown command
- **WHEN** the user runs `kokeyboard bogus`
- **THEN** standard error contains the usage line, standard output is empty, and the exit code is 2

### Requirement: No arguments maps to the default run mode
Running `kokeyboard` with no arguments SHALL behave the same as `kokeyboard run`.

#### Scenario: No arguments
- **WHEN** the user runs `kokeyboard` with no arguments
- **THEN** the output is the same as for `kokeyboard run` and the exit code is 0 on quit

### Requirement: run starts the menu bar app
`kokeyboard run` SHALL start the menu bar app and exit with code 0 when the user quits.

#### Scenario: Run starts app
- **WHEN** the user runs `kokeyboard run`
- **THEN** the menu bar app starts and exits with code 0 on quit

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

### Requirement: plist prints the LaunchAgent plist
`kokeyboard plist` SHALL print the LaunchAgent plist for the resolved home to
standard output and exit with code 0.

#### Scenario: plist with no options uses $HOME
- **WHEN** the user runs `kokeyboard plist` with no `--home`
- **THEN** standard output equals `render_plist($HOME)` and the exit code is 0

### Requirement: plist honors --home
`kokeyboard plist --home <path>` SHALL print `render_plist(<path>)` to standard
output and exit with code 0.

#### Scenario: plist with --home
- **WHEN** the user runs `kokeyboard plist --home /tmp/x`
- **THEN** standard output equals `render_plist("/tmp/x")` and the exit code is 0

### Requirement: plist rejects a missing --home value
`kokeyboard plist --home` with no following value SHALL write one error line to
standard error and exit with code 2.

#### Scenario: Missing home value
- **WHEN** the user runs `kokeyboard plist --home`
- **THEN** standard error has one error line, standard output is empty, and the
  exit code is 2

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
