# install Specification

## Purpose
Renders the KoKeyboard LaunchAgent plist and resolves the install paths under a
user's home directory, and defines the install and uninstall flow that puts the
binary, plist, and agent in place and removes them on uninstall.

## Requirements

### Requirement: render_plist emits the LaunchAgent plist
`render_plist(home)` SHALL return a string that is a valid XML plist for the
KoKeyboard LaunchAgent, with `Label` `com.korakot.kokeyboard`, a
`ProgramArguments` array containing
`<home>/Library/Application Support/KoKeyboard/kokeyboard`, `RunAtLoad` true,
`KeepAlive` true, and both `StandardOutPath` and `StandardErrorPath` equal to
`<home>/Library/Logs/KoKeyboard.log`.

#### Scenario: Rendered plist contains required keys
- **WHEN** `render_plist("/Users/test")` is called
- **THEN** the output contains `<string>com.korakot.kokeyboard</string>`, the
  program path, `<key>RunAtLoad</key>` followed by `<true/>`,
  `<key>KeepAlive</key>` followed by `<true/>`, and both log paths

### Requirement: render_plist escapes home paths for XML
`render_plist(home)` SHALL XML-escape the home path in every emitted path, so a
home containing `&`, `<`, `>`, or quotes produces valid XML without changing any
other part of the output.

#### Scenario: Home with special characters is escaped
- **WHEN** `render_plist` is called with a home containing `&` or spaces
- **THEN** the path is XML-escaped and the document remains valid XML

### Requirement: render_plist is deterministic
Calling `render_plist(home)` twice with the same home SHALL return
byte-identical strings.

#### Scenario: Repeated calls match
- **WHEN** `render_plist(home)` is called twice
- **THEN** both results are equal

### Requirement: Path helpers resolve canonical install paths
`binary_path`, `plist_path`, `log_path`, and `settings_path` SHALL build, from a
given home, respectively
`<home>/Library/Application Support/KoKeyboard/kokeyboard`,
`<home>/Library/LaunchAgents/com.korakot.kokeyboard.plist`,
`<home>/Library/Logs/KoKeyboard.log`, and
`<home>/Library/Application Support/KoKeyboard/settings.json`.

#### Scenario: Helpers return exact paths
- **WHEN** the helpers are called with a home path
- **THEN** each returns its documented path

### Requirement: validate_plist accepts rendered output
`validate_plist` SHALL report success for the output of `render_plist` and
failure for malformed XML.

#### Scenario: Rendered plist validates
- **WHEN** `validate_plist` is called on `render_plist(home)`
- **THEN** it returns success

### Requirement: install flow installs the agent
`make install` (or `scripts/install.sh`) SHALL build the release binary, copy it
to `<home>/Library/Application Support/KoKeyboard/kokeyboard`, write the plist to
`<home>/Library/LaunchAgents/com.korakot.kokeyboard.plist`, load the agent with
`launchctl bootstrap`, open the Input Monitoring settings pane, and print one
PASS line per completed step, exiting non-zero on the first failure.

#### Scenario: Fresh install
- **WHEN** `make install` runs on a machine with no prior install
- **THEN** the binary, plist, and LaunchAgent are created and PASS lines are
  printed

### Requirement: uninstall flow removes the agent and files
`make uninstall` (or `scripts/uninstall.sh`) SHALL unload the agent, remove the
plist, the Application Support folder, and the log, print PASS lines, and leave
the Input Monitoring entry untouched (printing a note that macOS keeps it).

#### Scenario: Uninstall removes files
- **WHEN** `make uninstall` runs after an install
- **THEN** the plist, binary, settings, and log are removed and PASS lines are
  printed

### Requirement: Re-install is idempotent
Running `make install` while already installed SHALL bootout the old agent,
replace the binary and plist, and bootstrap the new agent without creating a
second instance.

#### Scenario: Re-install
- **WHEN** `make install` runs while the agent is loaded
- **THEN** the agent is reloaded and a single instance remains

### Requirement: Binary install flow installs the app from the running executable
The install flow run from the binary SHALL copy the current executable to
`<home>/Library/Application Support/KoKeyboard/kokeyboard`, write the LaunchAgent
plist to `<home>/Library/LaunchAgents/com.korakot.kokeyboard.plist`, load the
agent with `launchctl bootstrap`, open the Input Monitoring settings pane, and
print one PASS line per completed step. It SHALL exit non-zero on the first
failure and print one error line to standard error.

#### Scenario: Fresh install from the binary
- **WHEN** the user runs `kokeyboard --install` on a machine with no prior install
- **THEN** the binary is copied to the install path, the plist is written, the
  agent is bootstrapped, the Input Monitoring pane is opened, one PASS line is
  printed per step, and the exit code is 0

#### Scenario: Step failure stops the flow
- **WHEN** a step fails (for example writing the plist fails)
- **THEN** the flow stops at that step, prints one error line to standard error,
  and exits with a non-zero code

### Requirement: Binary install honors a home override
The binary install and uninstall flows SHALL resolve the home directory from
`KOKEYBOARD_HOME` when set, and from `$HOME` otherwise, matching the shell
scripts.

#### Scenario: Overridden home is used
- **WHEN** `KOKEYBOARD_HOME` is set to a temporary directory and
  `kokeyboard --install` runs
- **THEN** the binary and plist are placed under that directory, not under the
  real home

### Requirement: Binary install is idempotent
Running the binary install while already installed SHALL bootout the old agent
(tolerating a not-loaded agent), replace the binary and plist, and bootstrap the
agent once without creating a second instance.

#### Scenario: Re-install
- **WHEN** the user runs `kokeyboard --install` while the agent is already loaded
- **THEN** the old agent is booted out, the binary and plist are replaced, the
  agent is bootstrapped once, and the exit code is 0

### Requirement: Binary uninstall removes the agent and files
The binary uninstall flow SHALL bootout the agent (tolerating a not-loaded
agent), remove the plist, the Application Support folder, and the log, print one
PASS line per completed step, and print a note that macOS keeps the Input
Monitoring entry untouched.

#### Scenario: Uninstall removes files
- **WHEN** the user runs `kokeyboard --uninstall` after an install
- **THEN** the plist, binary, settings, and log are removed, PASS lines and the
  Input Monitoring note are printed, and the exit code is 0
