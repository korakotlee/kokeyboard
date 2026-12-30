# KoKeyboard — Design

A macOS menu bar utility that plays a typewriter-like sound on each keypress. The sound
depends on the current **input source**: English and Thai each get a distinct sound, so the
wrong layout is heard at once instead of noticed after a sentence of garbled text.

- Source draft: `draft.md`
- Language: Rust
- Runs as a per-user **LaunchAgent** that starts at login.

## 1. Problem and goal

A MacBook user switches between English and Thai. Sometimes the wrong layout is active and
the user keeps typing. The menu bar indicator is easy to miss while looking at the text.

**Goal:** while typing, every character key makes a sound that says which layout is active.
The cue must be heard without looking at the screen, must match the menu bar input source,
and must not get in the way of typing.

**Non-goals (this version):**
- Detecting or correcting wrong-layout text.
- Changing or blocking keystrokes.
- Recording, logging, or sending typed text anywhere.
- A settings window, per-app rules, or a sound picker for every layout.

## 2. Decisions (grill results)

| # | Decision | Choice |
|---|----------|--------|
| Q1 | What makes a sound | Every **character** key plays the current layout's sound. Modifier-only keys (Shift, Cmd, Ctrl, Option, Caps Lock alone) are silent. |
| Q2 | Which signal picks the sound | The macOS **current input source** (ABC, Thai, ...), not the frontmost app's layout and not the typed character. |
| Q3 | Turning the sound off | A **menu bar item** with Mute/Unmute, a volume slider, a layout legend, and Quit. |
| Q4 | Where the sound comes from | **Bundled audio samples** (short typewriter recordings) embedded in the binary. One signature sound for English, one for Thai. |
| Q5 | Seeing keypresses | A listen-only **event tap** (`CGEventTap`) with a one-time Input Monitoring permission. It reads only which key was pressed, never the text. |
| Q6 | Other input sources | Every input source gets a sound. English and Thai use the signature sounds; any other source falls back to one neutral click. |
| Q7 | Install and login start | One **install script**: build release, copy binary, write LaunchAgent plist (start at login, restart on crash), load it, open the permission prompt. A companion uninstall removes all of it. |
| Q8 | Keyboard shortcuts | Character keys held with **Cmd, Ctrl, or Option are silent** (Cmd+C, Ctrl+C, Option combos). Plain keys and Shift combos play. |
| Q9 | Very fast typing | Up to **4 voices overlap**; a fifth simultaneous press cuts the oldest voice. |

### Vocabulary

- **Input source** — the macOS keyboard layout or input method currently selected
  (e.g. ABC, Thai), shown by the indicator in the menu bar.
- **LaunchAgent** — a per-user macOS background service defined by a plist in
  `~/Library/LaunchAgents` that starts at login.
- **Event tap** — a macOS API that observes keyboard events. A listen-only tap sees keys
  without blocking or changing them.

## 3. How it works

```
keyboard ──► listen-only event tap (CGEventTap, kCGEventKeyDown)
                 │  key code + event flags
                 ▼
           key filter (Q1, Q8) ── silent for modifiers, shortcuts, repeats
                 │
                 ▼
        current input source (TIS API, Q2)
                 │  input source ID
                 ▼
        sound map (Q4, Q6) ── ABC → english, Thai → thai, other → neutral
                 │
                 ▼
        4-voice mixer (Q9) ──► default output device (CoreAudio via cpal)
                 │
           muted / volume from settings (Q3)
```

### 3.1 Observing keys (Q5)

- One thread creates a listen-only event tap:
  `CGEventTapCreate(kCGSessionEventTap, kCGHeadInsertEventTap,
  kCGEventTapOptionListenOnly, mask, callback, ctx)` with `mask = (1 << kCGEventKeyDown)`.
- The tap is added to the main run loop with `CFRunLoopAddSource`.
- The callback reads only `kCGKeyboardEventKeycode` and the event flags. It does **not**
  read `CGEventKeyboardGetUnicodeString`, does not store the key code, and does not call
  `CGEventTapEnable` to alter anything. The tap cannot block or rewrite a keystroke.
- If the tap is disabled by the system (`kCGEventTapDisabledByTimeout` or
  `kCGEventTapDisabledByUserInput`), the callback re-enables it. If it still fails after
  several tries, the menu bar item shows an error state.
- **Secure input:** while any app enables secure keyboard entry (password fields, login
  windows), macOS stops delivering events to the tap. Passwords are silent with no extra
  code. This is the required behavior, not a bug.

### 3.2 Key filter (Q1, Q8)

A `KeyDown` event plays a sound only if all of these hold:

1. It is a real key press for text, not a modifier-only event. Virtual key codes
   `55` (Cmd), `54` (Rcmd), `56` (Shift), `60` (Rshift), `58` (Option), `61` (Roption),
   `59` (Ctrl), `62` (Rctrl), `57` (Caps Lock), and `63` (Fn) never play.
2. None of Cmd, Ctrl, or Option is held (`kCGEventFlagMaskCommand`,
   `kCGEventFlagMaskControl`, `kCGEventFlagMaskAlternate` are all clear). Shift
   (`kCGEventFlagMaskShift`) is allowed.
3. It is the first press, not an auto-repeat (`kCGKeyboardEventAutorepeat` is 0). Holding a
   key does not machine-gun the sound.
4. Sound is not muted (Q3).

Keys pressed in the KoKeyboard menu bar menu itself are filtered out with the same Cmd/Ctrl/
Option rule; menu clicks do not send `KeyDown` events, so no extra check is needed.

The filter is a pure function over a small event struct (`keycode`, `flags`, `autorepeat`)
so it can be unit-tested with no event tap.

### 3.3 Choosing the sound (Q2, Q4, Q6)

- Once at startup and then on every key, read the current input source with the Text Input
  Source API:
  `TISCopyCurrentKeyboardInputSource()` → `TISGetInputSourceProperty(src, kTISPropertyInputSourceID)`
  gives an ID such as `com.apple.keylayout.ABC` or `com.apple.keylayout.Thai`.
  (The API is cheap enough to call per key; it is also possible to cache it and refresh on
  `kTISNotifySelectedKeyboardInputSourceChanged`, which is a later optimization.)
- Map the ID to a sound set:

  | Input source ID | Sound |
  |-----------------|-------|
  | `com.apple.keylayout.ABC`, `com.apple.keylayout.US` (and other Latin IDs listed in `sounds.toml`) | English signature sound |
  | `com.apple.keylayout.Thai`, `com.apple.keylayout.Thai-Puthai` | Thai signature sound |
  | Anything else (Japanese, Emoji, ...) | Neutral click |

  The mapping is a small table in the code (`input source ID → sound set`), not a user
  setting, per Q6. An ID is matched exactly and case-sensitively, with no prefix matching:
  `com.apple.keylayout.ThaiExtra` and `COM.APPLE.KEYLAYOUT.THAI` both use the neutral click.
  If the input source cannot be read, use the neutral click.

### 3.4 Playing the sound (Q4, Q9)

- The samples are short mono 16-bit WAV files, 60–120 ms, bundled with `include_bytes!`:
  `assets/english.wav`, `assets/thai.wav`, `assets/neutral.wav`. All are normalized to the
  same peak level so the volume slider means the same thing for each sound.
- At startup the samples are decoded once into `f32` buffers and resampled by linear
  interpolation to the output device's sample rate, if it differs.
- One audio output stream runs for the life of the process (CoreAudio through the `cpal`
  crate). The stream callback mixes active voices: each keypress hands the sound buffer to
  the audio thread through a bounded lock-free channel; the callback keeps at most 4
  voices, starts the new one at position 0, and drops the oldest voice when a fifth would
  start (Q9).
- Volume: `sample × volume` where volume comes from the menu bar slider (0.0–1.0, default
  0.5). The stream plays through the system default output device, so the system volume
  and mute apply on top.
- If no output device exists (or it changes, e.g. headphones are plugged), playback
  continues with the new default device; a failed device open is logged and retried when
  the device list changes.

### 3.5 Menu bar item (Q3)

An `NSStatusItem` with a template icon (a small key or speaker glyph, adapts to light/dark
menu bar). Its menu:

```
[icon] KoKeyboard
──────────────────────────────
● English  — click (preview)
○ Thai     — ding (preview)
──────────────────────────────
Mute sound        ⌘M checkbox   (or "Unmute" when muted)
Volume            [────●───]    (slider; disabled while muted)
──────────────────────────────
Input Monitoring: OK   (or "Grant Input Monitoring…" → opens System Settings)
Layout legend: English = click, Thai = ding, Other = neutral
──────────────────────────────
Quit KoKeyboard
```

- The legend is part of the menu so the user can learn which sound means which layout.
- When the Input Monitoring permission is missing or revoked, the item shows a warning
  and the "Grant Input Monitoring…" entry opens
  `x-apple.systempreferences:com.apple.preference.security?Privacy_ListenEvent`.
  The app keeps running so the menu is still reachable.
- Mute state and volume are saved to `~/Library/Application Support/KoKeyboard/settings.json`
  on change and loaded at startup; defaults are unmuted, volume 0.5.

## 4. Install, login start, and permissions (Q7)

### Files on disk

| Path | Purpose |
|------|---------|
| `~/Library/Application Support/KoKeyboard/kokeyboard` | release binary (sounds embedded) |
| `~/Library/Application Support/KoKeyboard/settings.json` | mute + volume |
| `~/Library/LaunchAgents/com.korakot.kokeyboard.plist` | LaunchAgent |
| `~/Library/Logs/KoKeyboard.log` | stderr/stdout from the agent (no key data logged) |

### LaunchAgent plist

```xml
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN"
  "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key>              <string>com.korakot.kokeyboard</string>
  <key>ProgramArguments</key>   <array>
                                  <string>/Users/USER/Library/Application Support/KoKeyboard/kokeyboard</string>
                                </array>
  <key>RunAtLoad</key>          <true/>
  <key>KeepAlive</key>          <true/>
  <key>StandardOutPath</key>    <string>/Users/USER/Library/Logs/KoKeyboard.log</string>
  <key>StandardErrorPath</key>  <string>/Users/USER/Library/Logs/KoKeyboard.log</string>
</dict>
</plist>
```

`USER` is expanded by the install script.

### Scripts

- `make install` (or `scripts/install.sh`):
  1. `cargo build --release`
  2. Create `~/Library/Application Support/KoKeyboard/` and copy the binary there.
  3. Write the plist with the real home path.
  4. `launchctl bootout gui/$(id -u) <plist> 2>/dev/null || true`, then
     `launchctl bootstrap gui/$(id -u) <plist>`.
  5. Request the Input Monitoring permission (the app calls
     `CGRequestListenEventAccess()` on first run, which shows the system prompt);
     the script then opens the Input Monitoring pane so the user can turn the toggle on.
     The user must quit and reopen the app (or log out and back in) after granting it.
- `make uninstall` (or `scripts/uninstall.sh`): `launchctl bootout`, delete the plist,
  delete the Application Support folder, delete the log. Settings are removed with the
  folder.

## 5. Rust project layout

```
Cargo.toml
Makefile                  # build, install, uninstall, test
assets/english.wav
assets/thai.wav
assets/neutral.wav
scripts/install.sh
scripts/uninstall.sh
src/main.rs               # startup, threads, run loop
src/tap.rs                # CGEventTap setup and callback
src/filter.rs             # pure key filter (Q1, Q8)
src/input_source.rs       # TIS input source lookup and ID → sound map (Q2, Q6)
src/audio.rs              # cpal stream and 4-voice mixer (Q4, Q9)
src/menubar.rs            # NSStatusItem menu, mute, volume, legend (Q3)
src/settings.rs           # load/save settings.json
```

Crates to start with (all current, small, and macOS-friendly):
`core-foundation`, `core-graphics`, `objc2` + `objc2-app-kit` + `objc2-foundation` for the
status item, `cpal` for audio. The input source API is called through a few foreign-function
lines against the Carbon framework (`TISCopyCurrentKeyboardInputSource`,
`TISGetInputSourceProperty`); no wrapper crate is required.

## 6. Error handling and privacy

- No key content is read, stored, or logged. The event callback touches only key code and
  flags in memory.
- The tap is listen-only; it cannot suppress or rewrite events.
- Missing Input Monitoring permission: the menu shows the warning and a shortcut to the
  Settings pane; typing is unaffected.
- Event tap disabled by timeout: re-enable inside the callback; count failures and surface
  a menu warning if it cannot be re-enabled.
- A lost audio device is retried when the device list changes; if none is available, key
  handling still runs.
- Settings file missing or corrupt: start with defaults (unmuted, volume 0.5).

## 7. Testing

- Unit tests (`cargo test`): key filter (modifier keys, Cmd/Ctrl/Option chords, Shift
  combos, auto-repeat), input source ID → sound map, voice pool (4 voices, oldest dropped),
  settings round-trip.
- Manual checklist on a Mac with English and Thai input sources:
  1. Type letters in TextEdit with English → click sound.
  2. Switch to Thai → different sound, matching the menu bar indicator.
  3. Hold a key → one sound, no repeat burst.
  4. Press Cmd+C, Ctrl+C, Option+letter → silent. Shift+letter → sound.
  5. Type in a password field → silent.
  6. Mute from the menu → silent; unmute → sound returns. Volume slider changes loudness.
  7. Quit and log in again → agent starts and the cue works.
  8. `make uninstall` → files and agent are gone.

## 8. Open items before implementation

- Choose the two signature samples and the neutral click (self-recorded or CC0/public-domain
  recordings). They are not in the repo yet; any short WAV pair works for development.
- Confirm the bundle identifier `com.korakot.kokeyboard` (used for the plist label and file
  names).
- Decide the app icon glyph for the menu bar (a key, a speaker, or two overlapping speech
  marks for EN/TH).
