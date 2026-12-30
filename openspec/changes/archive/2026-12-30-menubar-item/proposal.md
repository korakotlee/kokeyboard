# Proposal

## Why

Only the headless `watch` CLI exists today, so mute and volume can only be changed by editing settings and restarting. This change adds the normal app mode `kokeyboard run`: a macOS menu bar item that runs the event tap and audio engine with live mute, volume, previews, permission status, and quit.

## What Changes

- Add the `menu-bar` capability:
  - An `NSStatusItem` with a template icon drawn in code (a simple key glyph).
  - A menu with `KoKeyboard` header, English/Thai preview rows, Mute/Unmute with `⌘M`, a volume slider (0–1, default 0.5), layout legend, Input Monitoring status and grant action, and Quit with `⌘Q`.
  - A pure `MenuModel::build(settings, permission, tap_state)` plus an AppKit rendering layer.
  - Immediate engine updates and debounced settings saves on mute toggle and slider drag.
  - Tap retry on menu open when permission is missing.
- Update `cli-interface`: `run` is implemented (no longer a stub) and is the default when no subcommand is given.

## Capabilities

### New Capabilities

- `menu-bar`: macOS menu bar item, its menu model and rendering, mute/volume actions, permission rows, previews, and quit.

### Modified Capabilities

- `cli-interface`: `run` is implemented and no longer reports "not implemented yet"; running with no arguments starts the menu bar app.

## Impact

- Changed files: `src/menubar.rs` (pure model plus AppKit layer), `src/menubar/model.rs`, `src/menubar/appkit.rs`, `src/cli.rs` (`run` dispatch and default), `src/main.rs` (NSApplication for `run`), `Cargo.toml` (objc2, objc2-app-kit, objc2-foundation).
- Reuses `TapMachine`, filter, input source map, `AudioEngine`, and `SettingsStore`; no duplicated event logic.
- Manual QA on a Mac is required for AppKit rendering.