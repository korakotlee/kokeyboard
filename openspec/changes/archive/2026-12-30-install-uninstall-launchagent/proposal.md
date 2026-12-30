# Proposal

## Why

KoKeyboard only runs when started by hand from a terminal. This change ships the
install and uninstall flow so the app starts at login as a per-user LaunchAgent,
shows its menu bar icon, and plays sounds without a Terminal open, and can be
removed cleanly.

## What Changes

- Add the `install` capability: pure Rust LaunchAgent plist rendering
  (`render_plist`), path helpers (`binary_path`, `plist_path`, `log_path`,
  `settings_path`), XML escaping of paths, and a `validate_plist` helper in
  `src/install.rs`.
- Update `cli-interface`: implement `kokeyboard plist [--home <path>]`, printing
  the plist to standard output (default home `$HOME`), exit 0.
- Refactor `settings.rs` so its settings path comes from `install::settings_path`
  (one source of truth).
- Add `scripts/install.sh` and `scripts/uninstall.sh`, plus `install` and
  `uninstall` Makefile targets.
- Update the Makefile `test` target to run the shell syntax check.

## Capabilities

### New Capabilities

- `install`: LaunchAgent plist rendering, install path helpers, and the
  install/uninstall flow (build, copy binary, write plist, load agent, open
  Input Monitoring settings; uninstall removes all files).

### Modified Capabilities

- `cli-interface`: `plist` is implemented and no longer reports "not
  implemented yet"; add requirements for its output and `--home` option.

## Impact

- Affected code: `src/install.rs`, `src/cli.rs`, `src/settings.rs`,
  `Makefile`, new `scripts/install.sh` and `scripts/uninstall.sh`.
- No new dependencies.
- Ticket reference: `_tickets/008-install-uninstall-launchagent.md` (depends on
  007).