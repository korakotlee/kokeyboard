# Tasks

## 1. Install and uninstall functions in `src/install.rs`

- [x] 1.1 Write failing tests in `src/install.rs` using a temp home and a fake
      command runner: fresh install copies the binary and writes the plist,
      bootouts then bootstraps the agent, opens the Input Monitoring pane, and
      prints one PASS line per step; verify `cargo test` fails before
      implementation.
- [x] 1.2 Implement `install(home, exe, runner)` with the temp-file-and-rename
      copy, plist write via `render_plist`, bootout (tolerated), bootstrap, and
      settings pane open, returning per-step PASS lines or the first error;
      verify the install tests pass.
- [x] 1.3 Write failing tests for idempotent re-install (old agent booted out
      first, bootstrapped once), stop-on-first-failure (no later steps run, one
      error returned), and `install` honoring the passed home; verify they fail
      before implementation, then implement and verify they pass.
- [x] 1.4 Write failing tests for `uninstall(home, runner)`: bootout tolerated,
      plist/app folder/log removed, PASS lines and Input Monitoring note
      printed, stop on first failed removal; implement and verify they pass.

## 2. CLI commands and help

- [x] 2.1 Write failing tests in `src/cli.rs`: `--install` and `install` both
      dispatch to install, `--uninstall` and `uninstall` both dispatch to
      uninstall, extra arguments are a usage error (exit 2, one stderr line, no
      stdout), step failure exits 1 with one stderr line and no stdout, and
      `--help` lists `install` and `uninstall`; verify `cargo test` fails before
      implementation.
- [x] 2.2 Implement `run_install`/`run_uninstall` in `src/cli.rs`, resolve home
      from `KOKEYBOARD_HOME` then `$HOME`, use `std::env::current_exe()`, wire
      `--install`/`install`/`--uninstall`/`uninstall` in `run()`, and add both
      to `SUBCOMMANDS` and `USAGE`; verify the CLI tests pass.
- [x] 2.3 Update the existing help test to include `install` and `uninstall`;
      verify `cargo test` passes.

## 3. Documentation

- [x] 3.1 Update `README.md` Install and Uninstall sections to document
      `kokeyboard --install` / `kokeyboard install` and `kokeyboard --uninstall`
      / `kokeyboard uninstall` for users with only the binary, keeping the
      `make` commands; verify the documented commands match the help text.

## 4. Quality gates and integration check

- [x] 4.1 Run `cargo fmt --check` and `cargo clippy -- -D warnings` and fix any
      issue; verify both exit 0.
- [x] 4.2 Run `cargo test` and verify all tests pass.
- [x] 4.3 Run the built binary with `KOKEYBOARD_HOME` set to a temp directory
      (`install` then `uninstall`, skipping real launchctl effects only if
      unavailable) and confirm files are created then removed and PASS lines
      print; verify exit codes. (Manual check on a real Mac follows for the
      LaunchAgent and Input Monitoring prompt.)

## Workflow follow-up

- Mark ticket 010 done in `_tickets/` after implementation and QA pass.
- Archive this OpenSpec change after review.
