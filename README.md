# KoKeyboard

A macOS menu bar utility that plays a typewriter-like sound on each keypress. The
sound depends on the current input source, so English and Thai each get a distinct
sound. The cue is heard without looking at the screen.

## Requirements

- macOS 13 or later
- Rust (stable toolchain)
- English and Thai input sources (for the two signature sounds)

## Install

From the source tree:

```sh
make install
```

This builds the release binary, copies it to
`~/Library/Application Support/KoKeyboard/kokeyboard`, writes the LaunchAgent plist,
and starts the agent.

With only the `kokeyboard` binary (no source tree or Rust toolchain):

```sh
kokeyboard --install    # or: kokeyboard install
```

This copies the running binary to
`~/Library/Application Support/KoKeyboard/kokeyboard`, writes the LaunchAgent plist,
loads the agent, opens the Input Monitoring settings pane, and prints one PASS line
per step. The command exits non-zero on the first failed step. Run it again to
reinstall: the old agent is booted out, the binary and plist are replaced, and the
agent is loaded once. Set `KOKEYBOARD_HOME` to use a home directory other than the
default.

## One-time Input Monitoring step

On first run the app requests Input Monitoring permission. Open
System Settings -> Privacy & Security -> Input Monitoring and enable KoKeyboard.
After granting, quit and reopen the app (or log out and back in) so the event tap
starts. The app keeps running without permission so the menu stays reachable.

## Menu usage

Click the menu bar icon to open the menu:

- `English — click` / `Thai — thock`: preview rows (play once, even when muted)
- `Mute sound` (Cmd+M): toggle mute
- `Volume` slider: adjust loudness (disabled while muted)
- Layout legend: English = click, Thai = thock, Other = neutral
- `Input Monitoring: OK` or `Input Monitoring: missing` plus `Grant Input Monitoring…`
- `Audio: no output device` appears only when no output device is available
- `Quit KoKeyboard` (Cmd+Q)

## Uninstall

From the source tree:

```sh
make uninstall
```

With only the binary:

```sh
kokeyboard --uninstall    # or: kokeyboard uninstall
```

Both unload the agent and remove the binary, plist, settings, and log. macOS keeps
the Input Monitoring entry; remove it manually in System Settings if you want.

## Dev commands

```sh
make test        # cargo test + shell syntax checks
make build       # cargo build
make run         # run the menu bar app from source
cargo run -- watch       # terminal HUD of key events
cargo run -- play english --volume 0.6
cargo run -- settings show
cargo run -- settings set --volume 0.8 --muted false
cargo run -- current     # current input source
cargo run -- map <id>    # map an input source ID to a sound
cargo watch is not provided; use cargo run -- watch for the HUD
```

## Troubleshooting

- No sound: check the menu volume and mute; check the output device in System
  Settings; unplug and replug headphones.
- Permission missing: open System Settings -> Input Monitoring, enable KoKeyboard,
  then quit and reopen the app.
- Quit restarts when installed: the LaunchAgent has `KeepAlive`, so quitting
  restarts the agent. Use `make uninstall` to stop it for good.
- Corrupt settings: delete or fix `settings.json`; the app loads defaults
  (unmuted, volume 0.5) on next start.

## Privacy

KoKeyboard does not read, store, or log typed text. The event tap is listen-only
(`kCGEventTapOptionListenOnly`) and reads only the key code and flags needed to
decide whether to play a sound. No key code is written to disk or to logs. The
privacy audit confirms no call to `CGEventKeyboardGetUnicodeString`.

## Privacy audit checklist

- [x] No call to `CGEventKeyboardGetUnicodeString`
- [x] No use of `kCGEventTapOptionDefault` (active tap)
- [x] Event tap created with `kCGEventTapOptionListenOnly`
- [x] No key code written to disk or logs
- [x] Logs use `audio:` / `tap:` prefixes only