**Type:** [x] Feature Request  |  [ ] Bug / Defect  |  [ ] UI / UX  |  [ ] Backend / Performance  |  [ ] External Integration
**Phase:** [x] 1. Foundation & Tooling  |  [ ] 2. Domain Modeling & Core Architecture  |  [ ] 3. Vertical Slice / Tracer Bullet  |  [ ] 4. MVP Feature Buildout  |  [ ] 5. Operational Readiness & Polish  |  [ ] 6. Hardening & Launch

**Status:** Done
**Depends on:** — (none)
**Design reference:** `docs/kokeyboard-design.md` §5, §7

---

### 1. Summary
Create the Rust crate `kokeyboard`, its module layout, the Makefile with TDD and QA targets, and the first CLI entry (`--version`, `--help`). This is the base every later ticket builds on.

### 2. Context & Problem
* **Current Behavior:** The repo has only `draft.md` and `docs/kokeyboard-design.md`. There is no code, no build file, no test harness.
* **Expected Behavior:** `cargo test` runs unit tests, `cargo run -- --version` prints the version, and `make test` / `make build` / `make run` work. Every later ticket adds tests to the same crate and a QA command the user can see.

### 3. Acceptance Criteria
- [ ] `Cargo.toml` names the package and binary `kokeyboard` (edition 2021, version 0.1.0).
- [ ] `src/lib.rs` declares the module stubs from the design: `cli`, `filter`, `input_source`, `audio`, `tap`, `menubar`, `settings`, `install`. Each stub compiles.
- [ ] `src/main.rs` is a thin wrapper around `cli::run(args) -> ExitCode`.
- [ ] `kokeyboard --version` prints `kokeyboard 0.1.0` and exits 0.
- [ ] `kokeyboard --help` prints usage and the planned subcommands (`run`, `watch`, `play`, `current`, `map`, `explain-filter`, `settings`, `plist`).
- [ ] An unknown command prints usage to stderr and exits 2.
- [ ] `Makefile` has `build`, `test`, `run`, `qa` targets. `make test` runs the full unit suite (no audio device, no permissions, no network).
- [ ] `cargo test` passes with zero warnings.

### 4. Data Model
* **Storage & Schema:** None yet.
* **Transactions & Consistency:** Not applicable.
* **Lifecycle & Compliance:** No user data is stored or logged in this ticket.

### 5. System Architecture
* **Design & Alignment:** Matches the module list in design §5. Pure logic (filter, map, mixer, settings, menu model, plist text) lives in library modules with unit tests; macOS APIs (CGEventTap, TIS, cpal, AppKit) sit behind small functions called by the CLI or the app shell.
* **Workload & Constraints:** macOS only (Apple silicon and Intel). No network. Startup target: interactive CLI output under 1 s.
* **Boundaries & State:** `lib.rs` holds no global state. `main.rs` parses args and dispatches.
* **Tech Stack & Dependencies:** Rust stable (1.96 installed). Start with `clap`-free hand-written arg parsing (few subcommands, no extra dependency) and `serde` + `serde_json` for later settings. Add macOS crates (`core-foundation`, `core-graphics`, `objc2*`, `cpal`) in the tickets that need them.
* **Modularity:** One file per concern in `src/`. Library crate `kokeyboard` plus binary `kokeyboard` in the same package so tests can import modules.

### 6. Reliability & Resilience
* **Known Risks:** Wrong exit codes or panics on bad input would break later QA scripts.
* **Concurrency & Synchronization:** None yet.
* **Fault Tolerance & Fallbacks:** Unknown args and missing values return `ExitCode::from(2)` with a message, never a panic.
* **Blast Radius Containment:** Not applicable.
* **Observability & Logging:** Errors go to stderr as one plain line. No logging framework yet; a small `log` helper (`log_line!` to stderr with timestamp) is added when the agent runs in the background.

### 7. Design & User Interface (When applicable)
* **User Interaction & Flows:** Developer/QA runs `make test`, `make build`, `kokeyboard --help`.
* **Components & Layout:** Plain terminal output. One line per fact, so QA can compare with the expected output.
* **State Handling:** Not applicable.
* **Accessibility (a11y):** Plain text output, no color-only signals (use words like `PASS`/`FAIL`).

### 8. Technical Context
* **Affected Areas:** New files: `Cargo.toml`, `Makefile`, `src/main.rs`, `src/lib.rs`, `src/cli.rs`, stub modules `src/{filter,input_source,audio,tap,menubar,settings,install}.rs`.
* **Implementation Approach:** TDD: write the CLI tests first (a `cli::run` function takes args and a writer, so tests can call it without spawning a process). Then implement until green. `make qa` = `cargo run -- --version`.
* **Dependencies & Blockers:** None. All other tickets depend on this one.
* **Refactoring & Reuse:** `cli::run` signature must stay testable (args in, output writer + exit code out) for all later tickets.

### 9. Opportunities & Scope Expansion (Optional)
* **Future Capabilities:** `cargo clippy` and `cargo fmt --check` targets can be added under `make test` later.
* **Optimizations:** None needed.

### 10. Alternatives Considered
* **Use `clap` now:** rejected; 9 subcommands with simple flags do not need it, and hand parsing keeps tests trivial. Revisit if the CLI grows.
* **Multiple crates (workspace):** rejected; one crate with a lib + bin is enough for this size.

### 11. Visuals & Logs (Optional)
Expected QA output:
```
$ cargo run -q -- --version
kokeyboard 0.1.0
$ cargo run -q -- bogus; echo "exit=$?"
usage: kokeyboard <run|watch|play|current|map|explain-filter|settings|plist> [options]
exit=2
```

### 12. TDD Test Plan (write first)
1. `--version` → stdout `kokeyboard 0.1.0\n`, exit 0.
2. `--help` → contains each planned subcommand name, exit 0.
3. unknown command → usage on stderr, exit 2.
4. `play` with no sound argument → usage error on stderr, exit 2. (Placeholder handler errors clearly until ticket 004.)

### 13. QA — Visual Check
1. `make test` → all tests pass.
2. `cargo run -- --version` → prints `kokeyboard 0.1.0`.
3. `cargo run -- --help` → lists the subcommands.
4. `cargo run -- bogus` → usage message and exit code 2.
(Expected output is shown in section 11.)
