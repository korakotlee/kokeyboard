# Tasks

## 1. Rust install module (TDD)

- [x] 1.1 Write failing tests in `src/install.rs` for `render_plist`, path helpers,
      XML escaping, determinism, and `validate_plist`; verify `cargo test`
      fails before implementation.
- [x] 1.2 Implement `render_plist(home) -> String` with XML-escaped paths and
      the required keys; verify the render tests pass.
- [x] 1.3 Implement `binary_path`, `plist_path`, `log_path`, `settings_path`,
      and `validate_plist`; verify the path and validate tests pass.
- [x] 1.4 Run `cargo test` for the install module and verify all pass.

## 2. CLI `plist` command

- [x] 2.1 Write failing tests in `src/cli.rs` for `plist` with and without
      `--home` and for a missing `--home` value; verify `cargo test` fails
      before implementation.
- [x] 2.2 Implement `run_plist` parsing `--home` (default `$HOME`) and
      printing `render_plist`; wire it into `cli::run`; verify the tests pass.
- [x] 2.3 Update the `stubbed_subcommand_is_not_implemented` test and any
      references to `plist` as unimplemented; verify `cargo test` passes.

## 3. Settings path source of truth

- [x] 3.1 Refactor `default_settings_path` in `src/settings.rs` to delegate
      to `install::settings_path`; verify the existing settings tests still pass.
- [x] 3.2 Add a test asserting `settings_path()` equals
      `install::settings_path(home)`; verify it passes.

## 4. Scripts and Makefile

- [x] 4.1 Create `scripts/install.sh` implementing build, copy, plist write,
      bootout/bootstrap, and opening Input Monitoring settings, with PASS lines
      and non-zero exit on first failure; verify `sh -n` passes.
- [x] 4.2 Create `scripts/uninstall.sh` implementing bootout, removal of
      plist/binary/settings/log, PASS lines, and the Input Monitoring note;
      verify `sh -n` passes.
- [x] 4.3 Update the Makefile with `install` and `uninstall` targets and a
      shell syntax check in `test`; verify `make test` passes.

## 5. Integration and QA

- [x] 5.1 Run `cargo test` and `cargo run -- plist --home /tmp/x | plutil -lint -`
      and verify both succeed.
- [x] 5.2 Run `KOKEYBOARD_HOME=/tmp/kbfake ./scripts/install.sh` against a temp
      home and verify files are created; then run uninstall and verify removal.
- [x] 5.3 Real install on this Mac (`make install`) and verify the menu bar
      icon and sounds; verify `launchctl print` shows running.

## Workflow follow-up

- Mark ticket 008 done in `_tickets/` after implementation and QA pass.
- Archive this OpenSpec change after review.