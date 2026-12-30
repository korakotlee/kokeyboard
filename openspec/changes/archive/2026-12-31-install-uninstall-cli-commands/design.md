# Design

## Context

See proposal.md - Why. `src/install.rs` already holds pure helpers
(`render_plist`, `validate_plist`, `binary_path`, `plist_path`, `log_path`,
`settings_path`). The install/uninstall steps live only in
`scripts/install.sh` and `scripts/uninstall.sh`. `src/cli.rs` has a
`SUBCOMMANDS` table and a `run()` dispatcher that returns an `Outcome` with
`code`, `stdout`, and `stderr`. Ticket 010 §4 and §5 constrain the change:
reuse the existing helpers, no new crates, logic in `src/install.rs`, CLI in
`src/cli.rs`.

## Goals / Non-Goals

**Goals:**
- Binary-driven install and uninstall reusing the existing path helpers and
  `render_plist`.
- Injectable paths and an injectable command runner so the flow is unit-testable
  without touching the real home or running `launchctl`.

**Non-Goals:**
- No removal or change of the shell scripts or Makefile targets; they stay as
  the source-tree workflow.
- No code signing, notarization, or app bundle.
- No `--reinstall` alias (listed as future work in the ticket).
- No change to the event tap, audio, or menu bar code.

## Decisions

### Port the shell steps into `install()` and `uninstall()` in `src/install.rs`
The binary runs the same ordered steps as the scripts: copy the current
executable to the install path (via a temp file in the same directory and a
rename, so replacing a running binary is safe), write the plist, bootout the old
agent (failure tolerated), bootstrap the agent, then open the Input Monitoring
settings pane. Uninstall boots out the agent (failure tolerated), removes the
plist, the Application Support folder, and the log, and prints the Input
Monitoring note. Each successful step yields a line such as
`PASS copy binary to <path>`; a failure yields `kokeyboard: install: <step>: <reason>`
on stderr and stops the flow. A leading `PASS build (skipped, binary already built)`
line is emitted because the binary is already built.

*Alternative:* embed `install.sh` in the binary and exec it. Rejected: harder to
test and needs a shell; the ticket rejects it too.

### Path injection through a home argument, plus `KOKEYBOARD_HOME`
`install(home, exe, runner)` and `uninstall(home, runner)` take the home
directory explicitly. The CLI resolves home from `KOKEYBOARD_HOME` when set,
else `$HOME`, the same rule as the scripts, so a test or a user can point the
flow at a temporary home. The current executable comes from
`std::env::current_exe()` at the call site.

### Injectable runner for external commands
External commands (`launchctl bootout`, `launchctl bootstrap`, `open`) go
through a small runner closure/trait with a default implementation using
`std::process::Command`. The user id comes from `libc::getuid()` (already a
dependency). Tests supply a fake runner that records commands and can fail on
demand, and a temp home, so they assert the step order, idempotent bootout
tolerance, PASS output, and stop-on-first-failure behavior with no system side
effects.

### CLI forms and exit codes
`cli::run` maps both `--install` and `install` to the install handler, and
`--uninstall` and `uninstall` to the uninstall handler. Extra arguments are a
usage error (exit 2, one stderr line, no stdout), matching `map` and
`gen-samples`. A failed step exits 1. Both forms appear in `SUBCOMMANDS` so
`--help` lists them and the usage line names them.

### Keep the scripts unchanged
`scripts/install.sh` and `scripts/uninstall.sh` still build the release binary
and remain the `make install` / `make uninstall` path from a source tree. No
shared code is extracted from the shell scripts; the two flows stay in sync by
reusing the same Rust path helpers only where the binary controls the paths.

## Risks / Trade-offs

- [Replacing a running binary still executing from the install path] → copy to
  a temp file in the same directory and rename over the target.
- [Agent not loaded when booting out] → ignore a non-zero `launchctl bootout`
  exit, as the scripts do.
- [Partial failure leaves a half-installed state] → fail fast on the first
  failed step, report it, exit non-zero; the user can re-run `--install`
  (idempotent) or `--uninstall`.
- [`open` unavailable or returns non-zero in a headless environment] → the step
  is checked like the others; the failure is reported and exits 1.
- [Input Monitoring entry survives uninstall] → accepted macOS behavior; the
  uninstall output prints a note.

## Migration Plan

Additive. Rollback: revert the commit that adds the handlers and README text; no
existing files or user data are removed.

## Open Questions

None.
