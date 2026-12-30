# Spec Delta

## ADDED Requirements

### Requirement: Output device change reopens the stream
When the default output device changes (headphones plugged or unplugged, output switched), KoKeyboard SHALL reopen the audio stream on the new default device within 1 second. Typing SHALL continue without interruption, and sounds SHALL play again on the new device.

#### Scenario: Headphones plugged while typing
- **WHEN** the default output device changes while the app is running
- **THEN** the stream reopens on the new default device within 1 second and subsequent key presses play sound

#### Scenario: Typing continues during reopen
- **WHEN** the output device changes
- **THEN** key handling is not blocked and no key event is dropped

### Requirement: AudioSupervisor retries with backoff
A pure `AudioSupervisor` with an injected clock SHALL retry opening the output stream after a failure using backoff delays of 0.5 s, 1 s, 2 s, 4 s, then 8 s capped, repeating at 8 s. A successful open SHALL reset the backoff to 0.5 s.

#### Scenario: First failure retries in 0.5 s
- **WHEN** an open attempt fails
- **THEN** the next retry is scheduled after 0.5 s

#### Scenario: Repeated failures back off
- **WHEN** open attempts fail repeatedly
- **THEN** the retry delays are 0.5 s, 1 s, 2 s, 4 s, 8 s, 8 s

#### Scenario: Success resets backoff
- **WHEN** an open attempt succeeds after failures
- **THEN** the backoff resets to 0.5 s for the next failure

### Requirement: No output device at startup degrades cleanly
When no output device is available at startup, the app and menu SHALL keep working. The menu and standard error SHALL report `audio: no output device`. When a device later appears, sound SHALL resume without a restart, via the device-change check or the next key press retry.

#### Scenario: Startup with no device
- **WHEN** the app starts with no usable output device
- **THEN** the app and menu bar item still run and stderr or the menu reports `audio: no output device`

#### Scenario: Device appears later
- **WHEN** an output device becomes available after a no-device startup
- **THEN** sound resumes without restarting the app

### Requirement: Audio status is reported to stderr
State changes SHALL print one timestamped stderr line prefixed `audio:`, such as `audio: opened "<device>" <rate> Hz`, `audio: device lost — retrying in <delay>`, and `audio: no output device`. No key data SHALL appear in these lines.

#### Scenario: Opened line format
- **WHEN** a stream opens successfully
- **THEN** stderr contains a line matching `audio: opened "<device>" <rate> Hz`

#### Scenario: No key data in audio logs
- **WHEN** audio status lines are inspected
- **THEN** every line starts with `audio:` and contains no key code or typed text