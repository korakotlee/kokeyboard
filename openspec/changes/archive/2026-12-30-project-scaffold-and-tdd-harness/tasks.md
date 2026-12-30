# Tasks

## 1. Package and module stubs

- [x] 1.1 Create `Cargo.toml` for package `kokeyboard` (edition 2021, version 0.1.0) with a library `src/lib.rs` and a binary `src/main.rs`, no dependencies; verify `cargo build` succeeds with no warnings.
- [x] 1.2 Create `src/lib.rs` declaring `pub mod cli; pub mod filter; pub mod input_source; pub mod audio; pub mod tap; pub mod menubar; pub mod settings; pub mod install;` and create each stub file with a module doc comment that names its design section and follow-up ticket; verify `cargo build` succeeds and every listed file exists under `src/`.

## 2. CLI entry (TDD)

- [x] 2.1 Write failing tests in `src/cli.rs` for: `--version` prints `kokeyboard 0.1.0\n` to stdout with exit 0; `--help` lists `run`, `watch`, `play`, `current`, `map`, `explain-filter`, `settings`, `plist` with exit 0; `bogus` writes usage to stderr with empty stdout and exit 2; `play` writes a line naming `play` and "not implemented yet" to stderr with empty stdout and exit 2; no arguments gives the same result as `run`; verify `cargo test` fails on these tests before any implementation exists.
- [x] 2.2 Implement `pub fn run(args: &[String]) -> Outcome` (`Outcome { code, stdout, stderr }`) handling `--version`/`-V` and `--help`/`-h`; verify the version and help tests pass with `cargo test`.
- [x] 2.3 Implement the known-subcommand check (the eight names answer `kokeyboard: <cmd>: not implemented yet` on stderr, exit 2), unknown-command usage on stderr with exit 2, and the empty-args → `run` mapping; verify all `cli` tests pass with `cargo test`.
- [x] 2.4 Make `src/main.rs` a thin wrapper that calls `cli::run(&args)`, prints `stdout` to stdout and `stderr` to stderr, and exits with the returned code; verify `cargo test` passes and `cargo run -q -- bogus; echo "exit=$?"` prints the usage line and `exit=2`.

## 3. Makefile and QA check

- [x] 3.1 Add a `Makefile` with `build` (`cargo build`), `test` (`cargo test`), `run` (`cargo run --`), and `qa` (`cargo run -q -- --version`) targets; verify `make test` passes and `make qa` prints `kokeyboard 0.1.0`.
- [x] 3.2 Run the ticket 001 QA check: `make test` green; `cargo run -q -- --version` prints `kokeyboard 0.1.0`; `cargo run -q -- --help` lists all eight subcommands; `cargo run -q -- bogus; echo "exit=$?"` prints usage and `exit=2`; `cargo run -q -- play; echo "exit=$?"` prints the not-implemented line for `play` and `exit=2`; verify all four outputs match `_tickets/001-project-scaffold-and-tdd-harness.md` section 11.

## Workflow follow-up

- Mark ticket 001 done in `_tickets/` after implementation and QA pass (per project convention).
- Archive this OpenSpec change after review.
