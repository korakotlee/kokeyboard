**Type:** [x] Feature Request  |  [ ] Bug / Defect  |  [ ] UI / UX  |  [ ] Backend / Performance  |  [ ] External Integration
**Phase:** [ ] 1. Foundation & Tooling  |  [ ] 2. Domain Modeling & Core Architecture  |  [ ] 3. Vertical Slice / Tracer Bullet  |  [ ] 4. MVP Feature Buildout  |  [ ] 5. Operational Readiness & Polish  |  [x] 6. Hardening & Launch

**Status:** Open
**Depends on:** 009
**Design reference:** `docs/kokeyboard-design.md` §4

---

### 1. Summary
Add `kokeyboard --install` and `kokeyboard --uninstall` commands so a user who receives only the binary can install or remove the app without cloning the repo or running `make`.

### 2. Context & Problem
* **Current Behavior:** Install and uninstall require `scripts/install.sh` and `scripts/uninstall.sh` (run via `make install` / `make uninstall`), which assumes the source tree and a Rust toolchain are present.
* **Expected Behavior:** The binary itself can install and uninstall itself: copy itself to `~/Library/Application Support/KoKeyboard/kokeyboard`, write the LaunchAgent plist, bootstrap the agent, and (on uninstall) bootout and remove all files.

### 3. Acceptance Criteria
- [ ] `kokeyboard --install` (and `kokeyboard install`) builds/places the binary, writes the plist, bootstraps the agent, requests Input Monitoring, and prints one PASS line per step, exiting non-zero on first failure.
- [ ] `kokeyboard --uninstall` (and `kokeyboard uninstall`) bootouts the agent, removes the plist, Application Support folder, and log, prints PASS lines, and leaves the Input Monitoring entry untouched (with a note).
- [ ] Re-running `--install` is idempotent: bootouts the old agent, replaces binary/plist, bootstraps once.
- [ ] `--help` lists `install` and `uninstall`.
- [ ] `cargo test`, `cargo clippy -- -D warnings`, `cargo fmt --check` all pass.
- [ ] README documents the new commands.

### 4. Data Model
* **Storage & Schema:** No schema change. Uses existing install path helpers in `src/install.rs`.
* **Transactions & Consistency:** No change.
* **Lifecycle & Compliance:** Uninstall removes all files created by install.

### 5. System Architecture
* **Design & Alignment:** Reuses `src/install.rs` (`render_plist`, `binary_path`, `plist_path`, `log_path`, `settings_path`) and `scripts/install.sh` logic, ported into the binary. A self-copy step uses the current executable path.
* **Workload & Constraints:** Install must work without a source tree or Rust toolchain.
* **Boundaries & State:** CLI command handlers in `src/cli.rs`; install logic in `src/install.rs`.
* **Tech Stack & Dependencies:** No new crates. Uses `std::env::current_exe`, `std::fs`, and `std::process::Command` for `launchctl`.
* **Modularity:** Keep install/uninstall logic testable via path injection where possible.

### 6. Reliability & Resilience
* **Known Risks:** Self-replace while running; partial failure leaving a half-installed state.
* **Concurrency & Synchronization:** Single-threaded CLI command.
* **Fault Tolerance & Fallbacks:** Print one error line and exit non-zero on first failure.
* **Blast Radius Containment:** Uninstall leaves Input Monitoring entry untouched.
* **Observability & Logging:** One PASS line per completed step.

### 7. Design & User Interface (When applicable)
* **User Interaction & Flows:** User runs `kokeyboard --install`, follows the Input Monitoring prompt, then quits/reopens. User runs `kokeyboard --uninstall` to remove everything.
* **Components & Layout:** CLI stdout PASS lines; stderr error lines.
* **State Handling:** N/A
* **Accessibility (a11y):** N/A

### 8. Technical Context
* **Affected Areas:** `src/cli.rs`, `src/install.rs`, `README.md`.
* **Implementation Approach:** Port the shell script steps into Rust functions `install()` and `uninstall()` in `src/install.rs`, expose as CLI subcommands, add tests for path/render helpers, update README and help text.
* **Dependencies & Blockers:** 009.
* **Refactoring & Reuse:** Reuse existing `render_plist` and path helpers.

### 9. Opportunities & Scope Expansion (Optional)
* **Future Capabilities:** A `--reinstall` alias.
* **Optimizations:** None required.

### 10. Alternatives Considered
* **Keep shell-script-only install:** rejected; users receiving only the binary cannot install.
* **Embed the shell script in the binary and exec it:** rejected; porting to Rust keeps behavior testable and crate-free.

### 11. Visuals & Logs (Optional)
Expected output:
```
PASS build (skipped, binary already built)
PASS copy binary to ~/Library/Application Support/KoKeyboard/kokeyboard
PASS write plist
PASS bootstrap agent
PASS open Input Monitoring settings
```