# Design

## Context

KoKeyboard has a design document (`docs/kokeyboard-design.md`) and a ticket plan (`_tickets/001` … `_tickets/009`) but no source code. Rust 1.96 is installed on macOS. Later tickets add macOS-specific modules (event tap, audio, menu bar, LaunchAgent), so this change must set the module boundaries and the test harness they plug into. See `proposal.md` for why.

## Goals / Non-Goals

**Goals:**
- A compiling Rust package with the module layout from design §5.
- A CLI entry that is testable in-process (no subprocess, no permissions, no audio device).
- A Makefile that gives one command each for build, test, run, and the ticket's QA check.

**Non-Goals:**
- No behaviour for `run`, `watch`, `play`, `current`, `map`, `explain-filter`, `settings`, or `plist` beyond the not-implemented error.
- No macOS frameworks, no external crates, no logging framework, no CI config.

## Decisions

### Single package with a library and a binary
`Cargo.toml` defines `[lib]` (`kokeyboard`) and `[[bin]]` (`kokeyboard`, at `src/main.rs`). Modules live in the library so unit tests can import them and later tickets (filter, map, mixer, menu model, plist renderer) stay testable without the app shell.

*Alternative:* one binary crate only. Rejected: integration tests cannot import from a binary crate.

### Hand-written argument parser
`src/cli.rs` exposes `pub fn run(args: &[String]) -> Outcome`, where `Outcome { code: i32, stdout: String, stderr: String }`. `main.rs` prints the strings and returns the code. Tests call `cli::run` directly and assert on all three fields.

First arguments handled: `--version` (also `-V`), `--help` (also `-h`), a known subcommand name (currently answered with the not-implemented error, code 2), an unknown command (usage on stderr, code 2), and no arguments (same as `run`).

*Alternative:* `clap`. Rejected for now: the command surface is small and fixed, and a struct result makes the tests trivial. Revisit if flag parsing grows complex (expected around ticket 004/006).

### Exit code convention
`0` = success, `2` = usage error or unavailable command. `3` is reserved for "no audio output device" (ticket 004). No other codes in this change.

*Alternative:* exit 1 for everything. Rejected: QA scripts need to tell a usage mistake from a later runtime failure.

### Stub modules are empty but documented
`filter`, `input_source`, `audio`, `tap`, `menubar`, `settings`, `install` exist as files with a module doc comment pointing at the design section and ticket that fills them. They contain no code, so the first real test in ticket 002 has a clear home.

### No external crates yet
`Cargo.toml` has no `[dependencies]`. `serde` / `serde_json` arrive with ticket 006, macOS crates with tickets 003–007.

*Alternative:* add all planned crates now. Rejected: unused dependencies slow builds and hide what each ticket needs.

### Makefile targets
- `make build` → `cargo build`
- `make test` → `cargo test`
- `make run` → `cargo run --`
- `make qa` → `cargo run -q -- --version` (the ticket 001 visual check)

`make test` must not need audio, network, or permissions, so it stays usable in every later ticket.

## Risks / Trade-offs

- [Hand parser becomes awkward] → The `Outcome`-based API keeps tests stable; switching to `clap` later changes only `cli.rs`.
- [Stub subcommands look like bugs to QA] → The error line is explicit: `kokeyboard: <cmd>: not implemented yet`, exit 2; the ticket QA lists the expected output.
- [No-argument default changes meaning later] → It is fixed in the spec now (same as `run`) so ticket 007 only fills in `run` behaviour.
- [Module stubs give false confidence] → Each stub names its ticket; no logic is duplicated or pre-written.

## Migration Plan

Additive only. Rollback: delete `Cargo.toml`, `Makefile`, `src/`, and `target/`. No existing files change.
