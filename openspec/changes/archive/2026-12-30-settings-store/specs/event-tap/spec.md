# Spec Delta

## MODIFIED Requirements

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

## ADDED Requirements

### Requirement: watch applies settings to the engine at startup
`kokeyboard watch` SHALL load settings at startup and apply the loaded volume and mute to the audio engine before processing events.

#### Scenario: Loaded volume applied
- **WHEN** `kokeyboard watch` starts with a settings file specifying volume 0.3
- **THEN** the audio engine is started with volume 0.3

#### Scenario: Loaded mute applied
- **WHEN** `kokeyboard watch` starts with a settings file specifying muted true
- **THEN** the audio engine is started muted
