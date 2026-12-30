# event-tap Specification

## Purpose
Connects real keyboard events to KoKeyboard's filter, input source map, and audio engine through a listen-only CGEventTap, with the Input Monitoring permission flow and a live terminal HUD.

## Requirements

### Requirement: Permission is checked on watch start
`kokeyboard watch` SHALL check `CGPreflightListenEventAccess()` before creating the tap. If access is not granted it SHALL call `CGRequestListenEventAccess()`, print `permission: missing — enable KoKeyboard in System Settings > Privacy & Security > Input Monitoring, then restart`, and wait without exiting, re-checking once per second until access is granted.

#### Scenario: Missing permission waits
- **WHEN** `kokeyboard watch` starts without Input Monitoring access
- **THEN** it requests access, prints the missing-permission line, and keeps running until access is granted

#### Scenario: Granted permission proceeds
- **WHEN** `kokeyboard watch` starts with Input Monitoring access already granted
- **THEN** it proceeds to create the tap and prints a header line with `permission: granted`

### Requirement: A listen-only tap is created
`kokeyboard watch` SHALL create a listen-only tap with `CGEventTapCreate(kCGSessionEventTap, kCGHeadInsertEventTap, kCGEventTapOptionListenOnly, 1 << kCGEventKeyDown, callback, ctx)` and add it to the run loop of the thread that created it.

#### Scenario: Tap is added to the run loop
- **WHEN** permission is granted and the tap is created
- **THEN** the tap is enabled and added to the creating thread's run loop so key-down events are delivered

### Requirement: The callback reads only key code, flags, and autorepeat
The tap callback SHALL read only `kCGKeyboardEventKeycode`, the event flags, and `kCGKeyboardEventAutorepeat`. It SHALL NOT read typed text and SHALL NOT call `CGEventTapEnable` to change events.

#### Scenario: No typed text is read
- **WHEN** a key-down event is delivered to the callback
- **THEN** only the key code, flags, and autorepeat flag are read

### Requirement: A disabled tap is re-enabled
On `kCGEventTapDisabledByTimeout` or `kCGEventTapDisabledByUserInput` the callback SHALL re-enable the tap and print `tap: re-enabled after timeout (n)` with the attempt number. After 5 failed re-enables it SHALL print `tap: degraded` and keep the HUD running.

#### Scenario: Re-enable succeeds
- **WHEN** the tap is disabled by timeout and re-enabling succeeds
- **THEN** the attempt counter resets to zero and the tap keeps running

#### Scenario: Five failed re-enables degrade the tap
- **WHEN** re-enabling fails five times in a row
- **THEN** the tap is marked degraded and the HUD continues to report the degraded state

### Requirement: Tap creation failure is retried
If `CGEventTapCreate` returns null the watch SHALL keep running, print the reason, and retry every 2 seconds so a later permission grant can recover.

#### Scenario: Null tap is retried
- **WHEN** tap creation fails because permission is missing
- **THEN** the watch keeps running and retries tap creation every 2 seconds

### Requirement: Each event is filtered, mapped, and played
On each key-down event the watch SHALL apply the key filter. If the decision is play it SHALL map the current input source to a sound set and call `engine.play(sound)`. It SHALL print one HUD line per event.

#### Scenario: Play decision plays the mapped sound
- **WHEN** a key-down event filters to play
- **THEN** the current input source is mapped to a sound, the sound is played, and a PLAY line is printed

#### Scenario: Silent decision plays nothing
- **WHEN** a key-down event filters to silent
- **THEN** no sound is played and a silent line with the reason is printed

### Requirement: The HUD prints a header and per-event lines
The watch SHALL load settings at startup and print a header line `kokeyboard watch — permission: granted | input source: <id> -> <sound> | sound: on|off | volume: <vol>` reflecting the loaded mute and volume, and one line per event. PLAY lines SHALL use the format `HH:MM:SS.mmm key <code>  PLAY  <sound>` and silent lines SHALL use `HH:MM:SS.mmm key <code>  silent (<reason>)`. Each line SHALL be flushed as it is printed.

#### Scenario: PLAY line format
- **WHEN** a play event is processed
- **THEN** a line matching `HH:MM:SS.mmm key <code>  PLAY  <sound>` is printed

#### Scenario: Silent line format
- **WHEN** a silent event is processed
- **THEN** a line matching `HH:MM:SS.mmm key <code>  silent (<reason>)` is printed

#### Scenario: Header reflects settings
- **WHEN** `kokeyboard watch` starts with settings loaded
- **THEN** the header line contains `sound: on` or `sound: off` matching the loaded mute state and `volume: <vol>` matching the loaded volume

### Requirement: SIGINT exits cleanly with stats
On SIGINT the watch SHALL print `stats: events=N played=N silent=N` and exit with code 0.

#### Scenario: Ctrl+C prints stats and exits zero
- **WHEN** the user presses Ctrl+C while watching
- **THEN** the stats line is printed and the process exits with code 0

### Requirement: The tap state machine tracks permission and counters
A pure tap state machine SHALL track permission state (`missing` or `granted`), tap state (`ok`, `re-enabled`, or `degraded`), re-enable attempt count, and counters for total events, played events, and silent events by reason.

#### Scenario: Missing permission reports missing
- **WHEN** the state machine is created with permission missing
- **THEN** its status word is `missing`

#### Scenario: Granted permission reports granted
- **WHEN** the state machine is created with permission granted
- **THEN** its status word is `granted`

#### Scenario: Counters increment correctly
- **WHEN** events are recorded as played or silent
- **THEN** the total, played, and silent counters reflect those events

### Requirement: HUD description is pure
A pure function SHALL format a HUD line from a `KeyEvent`, a `Decision`, and an optional `SoundSet`, using only those plain values and no CGEventTap types.

#### Scenario: Compile test uses plain values
- **WHEN** the HUD formatter is called with plain `KeyEvent`, `Decision`, and `SoundSet` values
- **THEN** it returns the formatted HUD line without requiring any CG types

### Requirement: watch applies settings to the engine at startup
`kokeyboard watch` SHALL load settings at startup and apply the loaded volume and mute to the audio engine before processing events.

#### Scenario: Loaded volume applied
- **WHEN** `kokeyboard watch` starts with a settings file specifying volume 0.3
- **THEN** the audio engine is started with volume 0.3

#### Scenario: Loaded mute applied
- **WHEN** `kokeyboard watch` starts with a settings file specifying muted true
- **THEN** the audio engine is started muted
