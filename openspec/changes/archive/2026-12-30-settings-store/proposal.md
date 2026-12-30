# Proposal

## Why

`watch` starts unmuted at volume 0.5 on every launch and nothing is persisted, so the user's mute and volume choices are lost on restart. This change adds a small settings store and wires it into `watch` and the CLI, so mute and volume survive restarts and can be inspected or changed from the command line.

## What Changes

- Add the `settings-store` capability:
  - A `Settings { muted: bool, volume: f32 }` struct with `Default` = unmuted, 0.5.
  - `Settings::load(path)` returns defaults on a missing, unreadable, or corrupt file; clamps out-of-range volume; ignores unknown fields; falls back to defaults on wrong types.
  - `Settings::save(path)` writes JSON atomically via a temp file in the same directory plus `rename`, creating the parent directory if needed.
  - `Settings::set_volume` clamps: negative to 0.0, above 1.0 to 1.0, NaN to 0.5.
  - `SettingsStore { path }` with `SettingsStore::with_path`, default path `$HOME/Library/Application Support/KoKeyboard/settings.json`, and a `KOKEYBOARD_SETTINGS_PATH` env override.
- Update `cli-interface`: implement `settings show` and `settings set [--muted true|false] [--volume 0.0-1.0]`; show prints the path and values; set saves and prints the new values; out-of-range CLI volume is rejected with exit 2 (no clamping of CLI input).
- Update `event-tap`: `watch` loads settings at startup, applies volume and mute to the engine, and its header shows `sound: on|off | volume: 0.50` from the loaded values.

## Capabilities

### New Capabilities

- `settings-store`: persist and load mute and volume in `settings.json`, with defaults, clamping, atomic writes, path resolution, and env override.

### Modified Capabilities

- `cli-interface`: `settings` is implemented (`show` and `set`); add requirements for their output and validation.
- `event-tap`: `watch` loads settings at startup and its header reflects mute and volume.

## Impact

- Changed files: `src/settings.rs` (full implementation), `src/cli.rs` (`settings` dispatch), `src/tap.rs` (`watch` header and engine construction), `Cargo.toml` (add `serde`, `serde_json`).
- New dependencies: `serde`, `serde_json`.
- Affected tests: settings round-trip and clamping tests; CLI settings tests; watch header test if present.
- Ticket reference: `_tickets/006-settings-store.md`.
