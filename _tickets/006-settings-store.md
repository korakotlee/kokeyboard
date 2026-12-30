**Type:** [x] Feature Request  |  [ ] Bug / Defect  |  [ ] UI / UX  |  [ ] Backend / Performance  |  [ ] External Integration
**Phase:** [ ] 1. Foundation & Tooling  |  [ ] 2. Domain Modeling & Core Architecture  |  [ ] 3. Vertical Slice / Tracer Bullet  |  [x] 4. MVP Feature Buildout  |  [ ] 5. Operational Readiness & Polish  |  [ ] 6. Hardening & Launch

**Status:** Open
**Depends on:** 001, 005
**Design reference:** `docs/kokeyboard-design.md` §3.5, §6 (Q3)

---

### 1. Summary
Persist mute and volume in `~/Library/Application Support/KoKeyboard/settings.json`, load them at startup, and apply them in `watch`. Add a CLI to show and change settings.

### 2. Context & Problem
* **Current Behavior:** `watch` starts unmuted at volume 0.5 every time; nothing is saved.
* **Expected Behavior:** Mute state and volume survive restarts. Missing or corrupt file → defaults (unmuted, 0.5). Volume is clamped to 0.0–1.0. Writes are atomic.

### 3. Acceptance Criteria
- [ ] `Settings { muted: bool, volume: f32 }` with `Default` = `false`, `0.5`.
- [ ] `Settings::load(path)` → defaults on missing file, unreadable file, bad JSON, or out-of-range values (volume clamped; unknown fields ignored; wrong types → defaults for the whole file).
- [ ] `Settings::save(path)` writes JSON via temp file in the same directory then `rename` (atomic); creates the parent directory if missing.
- [ ] Volume clamped on set: `-1.0 → 0.0`, `2.0 → 1.0`, `NaN → 0.5`.
- [ ] Path resolution: `$HOME/Library/Application Support/KoKeyboard/settings.json`, but tests inject a temp path (`SettingsStore::with_path`). A `KOKEYBOARD_SETTINGS_PATH` env override exists for QA.
- [ ] `kokeyboard settings show` prints the file path and the current values as `muted: false  volume: 0.50`.
- [ ] `kokeyboard settings set [--muted true|false] [--volume 0.0-1.0]` saves and prints the new values; rejects a volume outside 0..1 with exit 2 (does not clamp CLI input, clamp is for the file).
- [ ] `kokeyboard watch` loads settings at startup, applies volume and mute to the engine, and its header shows `sound: on|off | volume: 0.50`.

### 4. Data Model
* **Storage & Schema:** One JSON object: `{"muted": false, "volume": 0.5}` at the settings path. Per-user, single writer.
* **Transactions & Consistency:** Write to `settings.json.tmp` then rename → readers never see a half-written file. Last write wins; no cross-process locking needed (one agent process).
* **Lifecycle & Compliance:** No personal data; removed by uninstall (008). No migration needed yet; unknown JSON fields are ignored so new fields can be added later.

### 5. System Architecture
* **Design & Alignment:** Per design §3.5. `src/settings.rs` holds the struct and store; the menu bar (007) will call `save` on change.
* **Workload & Constraints:** Read once at startup; writes happen only on user action (rare).
* **Boundaries & State:** `SettingsStore { path }`. The running engine holds its own copy of mute/volume; `watch`/menu updates the engine and then saves.
* **Tech Stack & Dependencies:** `serde`, `serde_json`.
* **Modularity:** `Settings`, `SettingsStore::load`, `SettingsStore::save`, `Settings::set_volume` (clamping).

### 6. Reliability & Resilience
* **Known Risks:** Disk full or read-only folder on save; corrupt file from a crash; invalid values edited by hand.
* **Concurrency & Synchronization:** Temp + rename avoids torn files. A failed save returns an error; the in-memory value is still applied so sound keeps working.
* **Fault Tolerance & Fallbacks:** Load failure → defaults. Save failure → one stderr line, no crash, menu keeps the new value for the session.
* **Blast Radius Containment:** Settings failure never stops key handling or audio.
* **Observability & Logging:** `settings show` prints the path; save failure prints one clear line.

### 7. Design & User Interface (When applicable)
* **User Interaction & Flows:** `settings set --volume 0.3` → run `watch` → header shows `volume: 0.30`, sound is quieter. `settings set --muted true` → `watch` is silent, header shows `sound: off`.
* **Components & Layout:** CLI only (the menu controls come in 007).
* **State Handling:** Not applicable.
* **Accessibility (a11y):** Plain text.

### 8. Technical Context
* **Affected Areas:** `src/settings.rs`, `src/cli.rs` (`settings`), `src/tap.rs` (load + apply at `watch` start), `Cargo.toml` (`serde`, `serde_json`).
* **Implementation Approach:** TDD with temp directories (`std::env::temp_dir()` + unique name, cleaned up) for all store tests. Then wire into `watch`.
* **Dependencies & Blockers:** 001, 005 (watch header). 007 uses the store.
* **Refactoring & Reuse:** `Settings` is the single source of mute/volume for the menu and the engine.

### 9. Opportunities & Scope Expansion (Optional)
* **Future Capabilities:** Store the chosen sound pack or per-layout sounds later; JSON shape allows new fields.
* **Optimizations:** None needed.

### 10. Alternatives Considered
* **`NSUserDefaults` (macOS defaults):** rejected; needs AppKit and a bundle ID, harder to test, and the design named `settings.json`.
* **TOML config:** rejected; JSON with `serde_json` is already needed for one field set and is simple to validate.

### 11. Visuals & Logs (Optional)
Expected output:
```
$ kokeyboard settings show
path: /Users/korakot/Library/Application Support/KoKeyboard/settings.json
muted: false  volume: 0.50
$ kokeyboard settings set --volume 0.8 --muted false
muted: false  volume: 0.80
$ cat "/Users/korakot/Library/Application Support/KoKeyboard/settings.json"
{
  "muted": false,
  "volume": 0.8
}
$ KOKEYBOARD_SETTINGS_PATH=/tmp/qa.json kokeyboard settings set --muted true
muted: true  volume: 0.50
```

### 12. TDD Test Plan (write first)
1. Missing file → defaults (false, 0.5).
2. Save then load → same values.
3. Save creates missing parent directories.
4. Corrupt JSON (`"{not json"`) → defaults.
5. Bad field type (`{"muted": "yes"}`) → defaults.
6. Out-of-range volume in file (`9.0`) → clamped to 1.0; `-3.0` → 0.0.
7. Unknown field (`{"muted": true, "x": 1}`) → loads with muted true.
8. `set_volume(NaN)` → 0.5; `set_volume(2.0)` → 1.0.
9. No `.tmp` file remains after save.
10. `KOKEYBOARD_SETTINGS_PATH` overrides the default path.
11. CLI `settings set --volume 9` → stderr error, exit 2, file unchanged.
12. CLI `settings show` output format `muted: ...  volume: 0.50` (2 decimals).

### 13. QA — Visual Check
1. `cargo test` → settings tests pass.
2. `cargo run -- settings show` → shows the path and defaults (or current values).
3. `cargo run -- settings set --volume 0.9` → prints `volume: 0.90`; open the JSON file and see `0.9`.
4. `cargo run -- settings set --muted true` → run `cargo run -- watch` → header shows `sound: off`; typing makes HUD lines but no sound.
5. Set `--muted false` → `watch` makes sound again.
6. Write `not json` into the settings file → `settings show` prints defaults, no error crash.
