# Spec Delta

## ADDED Requirements

### Requirement: Menu shows audio no-output-device line
When the audio status is an error (no output device), the menu SHALL include an `Audio: no output device` info line. The line SHALL appear only in that state.

#### Scenario: No device shows line
- **WHEN** the audio status is an error with no output device
- **THEN** the menu contains an `Audio: no output device` line

#### Scenario: Device present omits line
- **WHEN** an output device is available
- **THEN** the menu does not contain an `Audio: no output device` line

### Requirement: Menu retries tap when opened
When the menu is opened while the tap was degraded or permission was missing, the app SHALL retry the tap, using the retry-backoff schedule, and refresh the menu from the status snapshot.

#### Scenario: Degraded tap retried on open
- **WHEN** the menu is opened while the tap is degraded
- **THEN** a retry is attempted and the menu reflects the updated state

#### Scenario: Missing permission retried on open
- **WHEN** the menu is opened while permission was missing
- **THEN** the tap creation is retried

### Requirement: Menu reflects permission recovery
Granting Input Monitoring and reopening the menu SHALL update the permission state and tap state in the menu without requiring a restart, or the README SHALL document the required restart step.

#### Scenario: Grant then reopen
- **WHEN** permission is granted and the menu is reopened
- **THEN** the menu reflects the granted state and retries the tap

### Requirement: Status snapshot is the menu's runtime source
The menu model SHALL be built from a `StatusSnapshot` containing audio, tap, and permission state, rather than re-querying macOS directly for tap state.

#### Scenario: Model built from snapshot
- **WHEN** the menu is built
- **THEN** its tap and permission state come from the status snapshot