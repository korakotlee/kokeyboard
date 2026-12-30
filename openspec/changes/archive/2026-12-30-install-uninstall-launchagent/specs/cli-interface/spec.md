# Spec Delta

## ADDED Requirements

### Requirement: plist prints the LaunchAgent plist
`kokeyboard plist` SHALL print the LaunchAgent plist for the resolved home to
standard output and exit with code 0.

#### Scenario: plist with no options uses $HOME
- **WHEN** the user runs `kokeyboard plist` with no `--home`
- **THEN** standard output equals `render_plist($HOME)` and the exit code is 0

### Requirement: plist honors --home
`kokeyboard plist --home <path>` SHALL print `render_plist(<path>)` to standard
output and exit with code 0.

#### Scenario: plist with --home
- **WHEN** the user runs `kokeyboard plist --home /tmp/x`
- **THEN** standard output equals `render_plist("/tmp/x")` and the exit code is 0

### Requirement: plist rejects a missing --home value
`kokeyboard plist --home` with no following value SHALL write one error line to
standard error and exit with code 2.

#### Scenario: Missing home value
- **WHEN** the user runs `kokeyboard plist --home`
- **THEN** standard error has one error line, standard output is empty, and the
  exit code is 2

## REMOVED Requirements

### Requirement: Unavailable subcommand fails cleanly
**Reason**: All subcommands are now implemented; no known subcommand remains
unimplemented after `plist` is added.
**Migration**: None. Future unimplemented subcommands should follow the same
convention if reintroduced.