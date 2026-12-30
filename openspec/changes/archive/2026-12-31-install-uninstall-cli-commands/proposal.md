# Proposal

## Why

A user who receives only the `kokeyboard` binary cannot install or remove the app
today: install and uninstall exist only as `make install` / `make uninstall`
shell scripts that require the source tree and a Rust toolchain. Making the
binary install and uninstall itself lets a single file set up or remove the app.

## What Changes

- Add `kokeyboard --install` and `kokeyboard install` to install the app from the
  running binary: copy itself to
  `~/Library/Application Support/KoKeyboard/kokeyboard`, write the LaunchAgent
  plist, bootstrap the agent, open the Input Monitoring settings pane, and print
  one PASS line per completed step. Exit non-zero on the first failure.
- Add `kokeyboard --uninstall` and `kokeyboard uninstall` to remove the agent and
  files: bootout the agent, remove the plist, the Application Support folder, and
  the log, print PASS lines, and leave the Input Monitoring entry untouched with
  a note.
- Make `--install` idempotent: bootout the old agent, replace the binary and
  plist, bootstrap once.
- Port the shell script steps into testable functions `install()` and
  `uninstall()` in `src/install.rs`, honoring `KOKEYBOARD_HOME` (same override
  the scripts use) so paths can be injected in tests.
- Update `--help` and the README to list and document `install` and `uninstall`.
- Keep `scripts/install.sh`, `scripts/uninstall.sh`, and the Makefile targets
  working; they remain the source-tree workflow.

## Capabilities

### New Capabilities

- None.

### Modified Capabilities

- `install`: the install and uninstall flow can be run from the binary itself
  (`kokeyboard --install` / `kokeyboard install`, `kokeyboard --uninstall` /
  `kokeyboard uninstall`), without the source tree or Rust toolchain; adds
  self-copy from the current executable and a path-injectable home override.
- `cli-interface`: adds the `install` and `uninstall` commands and their
  `--install` / `--uninstall` flag forms, and lists them in `--help`.

## Impact

- Affected code: `src/install.rs`, `src/cli.rs`, `README.md`.
- Affected tests: unit tests in `src/install.rs` and `src/cli.rs`.
- No new dependencies, no data or schema changes.
- Ticket reference: `_tickets/010-install-uninstall-cli-commands.md` (depends on
  009).
