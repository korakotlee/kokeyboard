# Design

## Context

See proposal.md - Why. The app currently has no install flow. `src/install.rs`
is an empty stub; `src/cli.rs` lists `plist` as unimplemented. `settings.rs`
hard-codes its path. There is no `scripts/` directory and the Makefile has no
install/uninstall targets. Design reference: `docs/kokeyboard-design.md` §4.

## Goals / Non-Goals

**Goals:**
- Pure Rust plist rendering and path helpers, testable with a fake home.
- `kokeyboard plist [--home <path>]` CLI command.
- POSIX shell install/uninstall scripts that honor `KOKEYBOARD_HOME`.
- Makefile `install` and `uninstall` targets.

**Non-Goals:**
- No code signing, no Homebrew, no app bundle.
- No dry-run flag (listed as future work).
- No changes to the event tap or audio code.

## Decisions

### Pure Rust plist rendering with manual XML escaping
`render_plist(home)` builds the plist by string formatting and escapes the home
path with a small XML-escape helper (`&`, `<`, `>`, `"`, `'`). This keeps the
output deterministic and avoids a plist crate dependency.

*Alternative:* use a plist serialization crate. Rejected: adds a dependency for
a fixed template and complicates deterministic output tests.

### Path helpers as the single source of truth
`binary_path`, `plist_path`, `log_path`, and `settings_path` live in
`install.rs`. `settings.rs`'s `default_settings_path` delegates to
`install::settings_path(&home)` (honoring `KOKEYBOARD_SETTINGS_PATH` and
`HOME`), so there is one place that knows the layout.

*Alternative:* keep a separate path table in `settings.rs`. Rejected: drift
risk; the ticket asks for one source of truth.

### Scripts honor `KOKEYBOARD_HOME` for testability
Both scripts resolve `HOME_DIR="${KOKEYBOARD_HOME:-$HOME}"` and operate under
it. This lets QA dry-run against a temp home without touching the real one.

### Atomic binary replacement
Install writes the binary to a temp path in the same directory and `mv`s it
into place, avoiding "Text file busy" when replacing a running executable.

### launchctl sequence
`bootout gui/$(id -u) <plist> 2>/dev/null || true` before `bootstrap`, so
re-install is idempotent and a not-loaded agent does not fail the run.

### Error handling
Each step checks its exit code; the script prints `[n/N] ... PASS` on success
and exits non-zero on the first failure.

## Risks / Trade-offs

- [Agent already loaded] → `bootout` first, tolerate failure.
- [Old binary still running] → temp + `mv`.
- [LaunchAgents dir missing] → `mkdir -p`.
- [Permission not granted] → agent runs but stays silent; menu shows the
  warning and the script opens the Input Monitoring pane.
- [Home path with special chars] → XML escaping in Rust; shell scripts quote
  paths.

## Migration Plan

Additive. Rollback: revert the commit; remove `scripts/`, the Makefile targets,
and the new module code. No existing user data changes.

## Open Questions

None.