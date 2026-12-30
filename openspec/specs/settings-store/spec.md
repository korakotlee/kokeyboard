# settings-store Specification

## Purpose

Persists mute and volume state for KoKeyboard in a JSON file, loads it at startup with safe defaults, and exposes clamped setters. The store is path-injectable for tests and supports an environment override for QA.

## Requirements

### Requirement: Settings default values
`Settings` SHALL default to unmuted with volume 0.5.

#### Scenario: Default settings
- **WHEN** `Settings::default()` is constructed
- **THEN** `muted` is false and `volume` is 0.5

### Requirement: Loading a missing file returns defaults
Loading from a path that does not exist SHALL return the default settings.

#### Scenario: Missing file
- **WHEN** `Settings::load` is called on a path that does not exist
- **THEN** it returns settings with `muted` false and `volume` 0.5

### Requirement: Loading an unreadable or corrupt file returns defaults
Loading from an unreadable file or a file containing invalid JSON SHALL return the default settings.

#### Scenario: Corrupt JSON
- **WHEN** `Settings::load` is called on a file containing `{not json`
- **THEN** it returns the default settings

### Requirement: Wrong field types return defaults for the whole file
If any field has the wrong JSON type, loading SHALL return the default settings for the whole file.

#### Scenario: Bad field type
- **WHEN** `Settings::load` is called on a file containing `{"muted": "yes"}`
- **THEN** it returns the default settings

### Requirement: Loading clamps out-of-range volume
Loading a file whose volume is outside 0.0–1.0 SHALL clamp it to the nearest bound.

#### Scenario: High volume clamped
- **WHEN** `Settings::load` is called on a file containing `{"muted": false, "volume": 9.0}`
- **THEN** the loaded volume is 1.0

#### Scenario: Low volume clamped
- **WHEN** `Settings::load` is called on a file containing `{"muted": false, "volume": -3.0}`
- **THEN** the loaded volume is 0.0

### Requirement: Loading ignores unknown fields
Loading a file with unknown fields SHALL ignore them and load the known fields.

#### Scenario: Unknown field ignored
- **WHEN** `Settings::load` is called on a file containing `{"muted": true, "x": 1}`
- **THEN** the loaded settings have `muted` true and volume 0.5

### Requirement: Saving writes JSON atomically
Saving SHALL write to a temp file in the same directory then rename it to the target path.

#### Scenario: Save then load
- **WHEN** settings are saved to a path and then loaded from it
- **THEN** the loaded values equal the saved values

#### Scenario: No temp file remains
- **WHEN** a save completes successfully
- **THEN** no `.tmp` file remains in the parent directory

### Requirement: Saving creates missing parent directories
Saving to a path whose parent directory does not exist SHALL create the parent directory.

#### Scenario: Missing parent created
- **WHEN** `Settings::save` is called on a path under a non-existent directory
- **THEN** the directory is created and the file is written

### Requirement: set_volume clamps values
`set_volume` SHALL clamp negative values to 0.0, values above 1.0 to 1.0, and NaN to 0.5.

#### Scenario: Negative clamped
- **WHEN** `set_volume(-1.0)` is called
- **THEN** the volume becomes 0.0

#### Scenario: Above one clamped
- **WHEN** `set_volume(2.0)` is called
- **THEN** the volume becomes 1.0

#### Scenario: NaN becomes default
- **WHEN** `set_volume(f32::NAN)` is called
- **THEN** the volume becomes 0.5

### Requirement: Path resolution and env override
The default path SHALL be `$HOME/Library/Application Support/KoKeyboard/settings.json`. Tests SHALL be able to inject a path via `SettingsStore::with_path`. The `KOKEYBOARD_SETTINGS_PATH` environment variable SHALL override the default path.

#### Scenario: Env override
- **WHEN** `KOKEYBOARD_SETTINGS_PATH` is set
- **THEN** the resolved settings path equals that value
