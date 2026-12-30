# Design

## Context

See `proposal.md` — Why. `src/settings.rs` is a stub. `src/cli.rs` routes `settings` to `not_implemented`. `src/tap.rs` builds the audio engine at volume 0.5 unmuted and prints a hardcoded header. `Cargo.toml` has no serde crates. The audio engine already accepts volume and muted via `AudioEngine::start`.

## Goals / Non-Goals

**Goals:**
- Persist and load mute and volume with safe defaults and atomic writes.
- Wire settings into `watch` (engine + header) and the `settings` CLI.

**Non-Goals:**
- No menu bar integration (ticket 007).
- No migration or schema versioning.
- No cross-process locking.

## Decisions

### serde and serde_json
Use `serde` with derive and `serde_json`. Small, standard, matches the design doc. Alternative: hand-rolled JSON. Rejected: more code, error-prone.

### Settings struct shape
```rust
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct Settings {
    #[serde(default)]
    pub muted: bool,
    #[serde(default = "default_volume")]
    pub volume: f32,
}
```
with `Default` returning unmuted/0.5. Unknown fields ignored by default (no `deny_unknown_fields`).

### Load semantics
Read the file; on any IO or parse error return `Settings::default()`. After deserialization, clamp `volume` to 0.0–1.0 (NaN → 0.5? For load, NaN cannot arrive via JSON easily; if it does, clamp treats NaN as out of range → 0.0? Actually to be safe, NaN → 0.5 in set_volume; for load, clamp NaN with `clamp` would yield NaN. So handle: if `volume.is_nan()` → 0.5, else clamp. Wrong types fail deserialization → defaults for whole file. Good.

### set_volume
```rust
pub fn set_volume(&mut self, volume: f32) {
    self.volume = if volume.is_nan() { 0.5 } else { volume.clamp(0.0, 1.0) };
}
```

### Save semantics
Create parent dir with `create_dir_all`. Write serialized JSON to `settings.json.tmp` in the same dir, then `fs::rename` to `settings.json`. Return `Result<(), String>`.

### Path resolution
`default_settings_path()`: if `KOKEYBOARD_SETTINGS_PATH` is set and non-empty, use it; else `$HOME/Library/Application Support/KoKeyboard/settings.json`. `SettingsStore { path }` with `with_path`. `Settings::load(path)` and `Settings::save(&self, path)` are convenience wrappers.

### CLI settings
- `settings show`: resolve path, load, print `path: {path}\n` then `muted: {muted}  volume: {vol:.2}\n`.
- `settings set`: parse `--muted` (true/false) and `--volume` (f32 in 0..=1, else exit 2). Load current, apply, save. On save failure print one stderr line and exit 1. Print `muted: ...  volume: ...`.

### watch wiring
Load settings at start; `AudioEngine::start(settings.volume, settings.muted)`; header uses `sound: on|off` and `volume: {vol:.2}`.

## Risks / Trade-offs

- [Disk full on save] → save returns error; CLI prints one line; in-memory value still applied in menu (future).
- [Corrupt file] → defaults; no crash.
- [NaN in JSON] → treated as 0.5 via set_volume-like handling in load.

## Migration Plan

Additive. Rollback: revert files and Cargo.toml.

## Open Questions

None.
