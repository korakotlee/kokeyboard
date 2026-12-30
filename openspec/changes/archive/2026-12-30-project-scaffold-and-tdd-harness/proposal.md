# Proposal

## Why

KoKeyboard is designed (`docs/kokeyboard-design.md`) but has no code. Every later ticket needs a compiling crate, a test harness that runs without audio devices or macOS permissions, and a CLI entry point that QA can run. Without this foundation, each ticket would invent its own build and test setup.

## What Changes

- Create the Rust package `kokeyboard` (library + binary, edition 2021, version 0.1.0).
- Add the module layout from design §5 (`cli`, `filter`, `input_source`, `audio`, `tap`, `menubar`, `settings`, `install`) as compiling stubs.
- Add a thin CLI entry in `src/cli.rs` with `--version`, `--help`, and usage errors for unknown or incomplete commands. The CLI is testable without spawning a process (args in, output writer and exit code out).
- Add a `Makefile` with `build`, `test`, `run`, and `qa` targets. `make test` runs the unit suite offline, with no permissions and no audio device.
- Stub subcommands (`run`, `watch`, `play`, `current`, `map`, `explain-filter`, `settings`, `plist`) are listed in `--help` and exit 2 with a clear "not implemented yet" message until later tickets add them.

## Capabilities

### New Capabilities
- `cli-interface`: the `kokeyboard` command surface — `--version`, `--help`, the list of subcommands, and the convention that bad input prints usage to stderr and exits 2.

### Modified Capabilities
<!-- none: no existing specs -->

## Impact

- New files: `Cargo.toml`, `Makefile`, `src/main.rs`, `src/lib.rs`, `src/cli.rs`, and the stub modules `src/{filter,input_source,audio,tap,menubar,settings,install}.rs`.
- No external crates in this ticket; later tickets add the crates they need. No macOS frameworks are linked in this ticket.
- No audio, permissions, background agents, or user data.
- Ticket reference: `_tickets/001-project-scaffold-and-tdd-harness.md`.
