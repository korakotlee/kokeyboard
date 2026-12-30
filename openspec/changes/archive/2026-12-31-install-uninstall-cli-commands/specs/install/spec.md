# Spec Delta

## ADDED Requirements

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
