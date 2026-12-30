# Spec Delta

## ADDED Requirements

### Requirement: TapMachine retries degraded tap with backoff
After the tap becomes degraded, the `TapMachine` SHALL retry re-enabling with backoff delays of 1 s, 2 s, 4 s, capped at 8 s, resetting the backoff to 1 s on a successful re-enable.

#### Scenario: Degraded tap backoff sequence
- **WHEN** the tap is degraded and retries fail repeatedly
- **THEN** the retry delays are 1 s, 2 s, 4 s, 8 s, 8 s

#### Scenario: Successful re-enable resets backoff
- **WHEN** a degraded tap re-enable succeeds
- **THEN** the backoff resets to 1 s and the tap state returns to ok

### Requirement: Permission revoked while running disables the tap
When Input Monitoring permission is revoked while the app runs, the tap callback SHALL be disabled or removed within 2 seconds. The menu SHALL show `missing` and a `Grant Input Monitoring…` row. Granting permission again and reopening the menu SHALL recover without a restart, or the README SHALL state the restart step.

#### Scenario: Revocation disables tap
- **WHEN** permission is revoked while running
- **THEN** within 2 seconds the tap is disabled or removed and the menu shows `missing` with `Grant Input Monitoring…`

#### Scenario: Recovery on grant
- **WHEN** permission is granted again and the menu is reopened
- **THEN** the tap is retried and the menu reflects the new state

### Requirement: Tap status is available to the menu
A `StatusSnapshot` carrying audio, tap, and permission state SHALL be the single source the menu reads for runtime state. Worker threads SHALL write it under a mutex; the menu SHALL read it only when opened, and no lock SHALL be held in the audio callback.

#### Scenario: Menu reads snapshot on open
- **WHEN** the menu is opened
- **THEN** it reads the current audio, tap, and permission state from the snapshot

#### Scenario: No lock in audio callback
- **WHEN** the audio callback runs
- **THEN** it does not acquire the status mutex