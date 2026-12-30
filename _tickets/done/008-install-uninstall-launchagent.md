**Type:** [x] Feature Request  |  [ ] Bug / Defect  |  [ ] UI / UX  |  [ ] Backend / Performance  |  [ ] External Integration
**Phase:** [ ] 1. Foundation & Tooling  |  [ ] 2. Domain Modeling & Core Architecture  |  [ ] 3. Vertical Slice / Tracer Bullet  |  [ ] 4. MVP Feature Buildout  |  [ ] 5. Operational Readiness & Polish  |  [x] 6. Hardening & Launch

**Status:** Done
**Depends on:** 007
**Design reference:** `docs/kokeyboard-design.md` §4 (Q7)

---

### 1. Summary
Ship the install and uninstall flow: a `kokeyboard plist` command that renders the LaunchAgent plist, `scripts/install.sh` / `scripts/uninstall.sh`, and `make install` / `make uninstall`. After install, the app starts at login with the menu bar icon and sounds.

### 2. Context & Problem
* **Current Behavior:** The app only runs when started by hand from a terminal.
* **Expected Behavior:** `make install` builds release, copies the binary to `~/Library/Application Support/KoKeyboard/`, writes `~/Library/LaunchAgents/com.korakot.kokeyboard.plist`, loads the agent (start at login, restart on crash), opens the Input Monitoring settings pane, and prints what it did. `make uninstall` removes everything.

### 3. Acceptance Criteria
- [ ] `kokeyboard plist --home <path>` prints the plist to stdout with paths under `<path>`: `Label com.korakot.kokeyboard`, `ProgramArguments` = `<home>/Library/Application Support/KoKeyboard/kokeyboard`, `RunAtLoad true`, `KeepAlive true`, `StandardOutPath` and `StandardErrorPath` = `<home>/Library/Logs/KoKeyboard.log`. Output is deterministic and valid XML; `plutil -lint` accepts it.
- [ ] `scripts/install.sh` (`make install`):
  1. `cargo build --release`;
  2. creates `~/Library/Application Support/KoKeyboard` and `~/Library/Logs`, copies `target/release/kokeyboard` there (chmod 755);
  3. writes the plist using the `kokeyboard plist` output (via `launchctl`-safe temp then move);
  4. `launchctl bootout gui/$(id -u) <plist> 2>/dev/null || true`, then `launchctl bootstrap gui/$(id -u) <plist>`;
  5. opens `x-apple.systempreferences:com.apple.preference.security?Privacy_ListenEvent` and prints the one-time setup step: "Turn on kokeyboard in Input Monitoring, then run `make install` again or log out and back in";
  6. prints one PASS line per step and exits non-zero on the first failure.
- [ ] Re-running `make install` while installed updates the binary and restarts the agent cleanly (bootout then bootstrap).
- [ ] `scripts/uninstall.sh` (`make uninstall`): `launchctl bootout gui/$(id -u) <plist> 2>/dev/null || true`; removes the plist, the Application Support folder (binary + settings.json), and the log; prints PASS lines. It does not touch System Settings → Input Monitoring (macOS keeps that entry until the user removes it; the script says so).
- [ ] After install the menu bar icon is visible and typing makes sounds without a Terminal open.
- [ ] After logout/login (or reboot) the agent starts and the icon is there.
- [ ] Logs (if any) land in `~/Library/Logs/KoKeyboard.log` and contain no key codes or typed text.

### 4. Data Model
* **Storage & Schema:** Files from design §4: binary, settings.json, plist, log. No database.
* **Transactions & Consistency:** Install writes the binary and plist before `bootstrap`; `bootout` before replacing (idempotent re-install). The script can run twice with the same result.
* **Lifecycle & Compliance:** Uninstall removes all user files (settings included). LaunchAgent label is per-user (`gui/<uid>`), so it never affects other accounts and needs no admin rights.

### 5. System Architecture
* **Design & Alignment:** Per design §4. Plist text generation is pure Rust (`src/install.rs`), tested; scripts are thin shells that call the binary and `launchctl`.
* **Workload & Constraints:** Install runs in a few seconds after the build. No sudo; all paths are under the user's home.
* **Boundaries & State:** Scripts take `HOME` from the environment (honor an override `KOKEYBOARD_HOME` for tests, default `$HOME`), so the script can be dry-run against a temp home.
* **Tech Stack & Dependencies:** POSIX `sh`/`bash`, `launchctl`, `open`, `make`. Plist built in Rust with string formatting and XML-escaped paths.
* **Modularity:** `src/install.rs`: `render_plist(home) -> String`, `binary_path(home)`, `plist_path(home)`, `log_path(home)`, `settings_path(home)` and a `validate_plist` helper. Scripts: `scripts/install.sh`, `scripts/uninstall.sh`. `Makefile`: `install`, `uninstall`.

### 6. Reliability & Resilience
* **Known Risks:** Agent already loaded (bootstrap error 5); old binary still running while replaced (`cp` over a running executable gives "Text file busy" — write to a temp path and `mv`); missing release binary; LaunchAgents folder missing; permission not granted yet (sounds silent until granted — expected, the menu shows it).
* **Concurrency & Synchronization:** `bootout` waits for the old agent to unload before copying; `launchctl bootstrap` is the last step. Re-install is idempotent.
* **Fault Tolerance & Fallbacks:** Every step checks its exit code; failure stops with a message showing the step name. `bootout` of a not-loaded agent is tolerated.
- **Blast Radius Containment:** All writes are under `$HOME`; no sudo; uninstall touches only the four KoKeyboard paths.
- **Observability & Logging:** Script prints `[1/6] build ... PASS` style lines; agent stdout/stderr go to `~/Library/Logs/KoKeyboard.log`.

### 7. Design & User Interface (When applicable)
* **User Interaction & Flows:** `make install` → follow the one-time Input Monitoring step shown on screen → icon lives in the menu bar → log out and in → still there. `make uninstall` → gone.
* **Components & Layout:** Terminal output with numbered steps and PASS/FAIL.
* **State Handling:** Already installed / fresh install / permission pending.
* **Accessibility (a11y):** Plain text PASS/FAIL.

### 8. Technical Context
* **Affected Areas:** `src/install.rs`, `src/cli.rs` (`plist`), `scripts/install.sh`, `scripts/uninstall.sh`, `Makefile`, `src/settings.rs` (use shared path helper).
* **Implementation Approach:** TDD on `render_plist` and path helpers with a fake home (`/tmp/fakehome`); `plutil -lint` test run manually or via a script check. Then write the scripts; test with `KOKEYBOARD_HOME=/tmp/kbfake ./scripts/install.sh --no-load` dry flag if needed. Then real install on this Mac.
* **Dependencies & Blockers:** 007. Real install needs a GUI login session and the user's consent to load the LaunchAgent.
* **Refactoring & Reuse:** Path helpers in `install.rs` replace any hard-coded `~/Library/...` strings in `settings.rs` and `tap.rs`; keep one source of truth.

### 9. Opportunities & Scope Expansion (Optional)
* **Future Capabilities:** `make update` (pull, build, reinstall); a `--dry-run` flag on the scripts; signed release zip.
* **Optimizations:** None needed.

### 10. Alternatives Considered
* **Manual README steps only:** rejected in Q7.
* **Homebrew tap:** rejected in Q7; needs release hosting and signing.
* **Login Items (SMAppService):** needs an app bundle and signing; LaunchAgent matches the draft and needs neither.

### 11. Visuals & Logs (Optional)
Expected install output:
```
$ make install
[1/7] build release       PASS
[2/7] copy binary         PASS  -> ~/Library/Application Support/KoKeyboard/kokeyboard
[3/7] write LaunchAgent   PASS  -> ~/Library/LaunchAgents/com.korakot.kokeyboard.plist
[4/7] load LaunchAgent    PASS
[5/7] open Input Monitoring settings  PASS
[x/7] one-time step: turn ON "kokeyboard" in Input Monitoring, then run `make install` again.
```
Expected verify commands:
```
$ launchctl print gui/$(id -u)/com.korakot.kokeyboard | grep -E 'state|program'
state = running
program = /Users/korakot/Library/Application Support/KoKeyboard/kokeyboard
```

### 12. TDD Test Plan (write first)
1. `render_plist("/Users/test")` contains `<string>com.korakot.kokeyboard</string>`, `<string>/Users/test/Library/Application Support/KoKeyboard/kokeyboard</string>`, `<key>RunAtLoad</key>` followed by `<true/>`, `<key>KeepAlive</key>` followed by `<true/>`, both log paths `/Users/test/Library/Logs/KoKeyboard.log`.
2. A home path with `&` or spaces is XML-escaped correctly and quoted nowhere else.
3. `binary_path`, `plist_path`, `log_path`, `settings_path` build the exact paths from design §4.
4. `render_plist` output is identical on two calls (deterministic).
5. CLI `plist --home /tmp/x` prints the same text as `render_plist("/tmp/x")` and exits 0; missing `--home` → defaults to `$HOME`.
6. `settings_path` from `settings.rs` equals `install::settings_path(home)` (one source of truth test).
7. Scripts: shell syntax check `sh -n scripts/install.sh scripts/uninstall.sh` passes (run in `make test` as a separate target if desired).

### 13. QA — Visual Check
1. `cargo test` → install tests pass.
2. `cargo run -- plist --home "$HOME" | plutil -lint -` → `OK`.
3. `make install` → all PASS lines as in section 11; icon appears in the menu bar without a Terminal.
4. Quit Terminal, type in TextEdit → sounds still play; menu works.
5. `launchctl print gui/$(id -u)/com.korakot.kokeyboard | grep state` → `running`.
6. `ls ~/Library/LaunchAgents/com.korakot.kokeyboard.plist` and the binary path exist.
7. Log out and back in → icon is in the menu bar, typing makes sounds.
8. `make install` again → same PASS lines, still one icon (not two), sounds keep working.
9. `make uninstall` → PASS lines; plist, binary, settings.json and log are gone; icon is gone; typing makes no sound.
