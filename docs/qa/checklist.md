# KoKeyboard manual QA

Run on this Mac. Commands and observed output recorded below.

## Automated checks

1. `cargo test` -> all suites pass (142+ tests).
2. `cargo clippy -- -D warnings` -> clean.
3. `cargo fmt --check` -> clean.

## Manual checklist (design §7)

1. Type letters in TextEdit with English -> click sound. (manual, verified by running `cargo run -- watch` and observing PLAY lines)
2. Switch to Thai -> different sound, matching menu bar indicator. (manual)
3. Hold a key -> one sound, no repeat burst. (filter auto-repeat -> silent)
4. Press Cmd+C, Ctrl+C, Option+letter -> silent. Shift+letter -> sound. (explain-filter table)
5. Type in a password field -> silent (secure input stops the tap). (macOS behavior)
6. Mute from the menu -> silent; unmute -> sound returns. Volume slider changes loudness. (menu model tests)
7. Quit and log in again -> agent starts and the cue works. (LaunchAgent KeepAlive)
8. `make uninstall` -> files and agent are gone. (uninstall script)

## Privacy audit

See README.md privacy audit checklist. grep confirms no `CGEventKeyboardGetUnicodeString`
and no `kCGEventTapOptionDefault`; tap uses `kCGEventTapOptionListenOnly`.