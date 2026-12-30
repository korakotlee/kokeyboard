# menu-bar Specification

## Purpose

Provides the normal macOS menu bar app mode for KoKeyboard: an NSStatusItem with mute, volume, sound previews, layout legend, Input Monitoring status, and quit, driven by a pure menu model and the shared tap and audio engine.

## Requirements

### Requirement: Menu bar item is shown on run
`kokeyboard run` SHALL show an `NSStatusItem` with a template image drawn in code (a simple key glyph that adapts to light and dark menu bars).

#### Scenario: Run shows status item
- **WHEN** the user runs `kokeyboard run`
- **THEN** an `NSStatusItem` with a template image appears in the menu bar

### Requirement: Menu items appear in the specified order
The menu SHALL list items top to bottom as: disabled `KoKeyboard` header; `English — click`; `Thai — thock`; separator; `Mute sound` checkbox; `Volume` with a horizontal slider; separator; `Layout: English = click, Thai = thock, Other = neutral`; Input Monitoring status line; separator; `Quit KoKeyboard`.

#### Scenario: Default menu order
- **WHEN** the menu is opened with permission granted and tap ok
- **THEN** the items appear in the order listed above

### Requirement: Preview rows play a sound once
Selecting a preview row SHALL play that sound once, ignoring mute.

#### Scenario: Preview while muted
- **WHEN** the user selects `English — click` while muted
- **THEN** the English sound plays once

### Requirement: Mute item keeps a fixed label and shortcut
The mute item SHALL always be titled `Mute sound`, carry the `⌘M` shortcut, and show a checkbox whose state reflects the mute state.

#### Scenario: Muted shows checked
- **WHEN** settings are muted
- **THEN** the `Mute sound` item is checked

#### Scenario: Unmuted shows unchecked
- **WHEN** settings are unmuted
- **THEN** the `Mute sound` item is unchecked

### Requirement: Volume slider range and default
The volume slider SHALL range from 0 to 1 and default to 0.5, showing the current volume.

#### Scenario: Default volume
- **WHEN** settings use the default volume
- **THEN** the slider value is 0.5

### Requirement: Volume slider is disabled while muted
The volume slider SHALL be disabled while muted and enabled while unmuted.

#### Scenario: Muted disables slider
- **WHEN** settings are muted
- **THEN** the volume slider is disabled

#### Scenario: Unmuted enables slider
- **WHEN** settings are unmuted
- **THEN** the volume slider is enabled

### Requirement: Mute toggle updates engine and settings
Toggling mute SHALL update the engine immediately, save settings, disable the slider when muted, and enable it when unmuted while restoring the saved volume.

#### Scenario: Toggle to muted
- **WHEN** the user toggles mute on
- **THEN** the engine is muted immediately, settings are saved, and the slider is disabled

#### Scenario: Toggle to unmuted
- **WHEN** the user toggles mute off
- **THEN** the engine is unmuted immediately, settings are saved, and the slider is enabled with the saved volume

### Requirement: Slider change updates engine and settings
Dragging the volume slider SHALL update the engine volume immediately and save settings, debounced to one save per 200 ms during dragging, with the final value always saved.

#### Scenario: Drag updates volume
- **WHEN** the user drags the slider
- **THEN** the engine volume changes during dragging and the final value is saved

### Requirement: Missing permission shows grant rows
When Input Monitoring is missing, the menu SHALL show `Input Monitoring: missing`, an enabled `Grant Input Monitoring…` row that opens `x-apple.systempreferences:com.apple.preference.security?Privacy_ListenEvent`, and no `Input Monitoring: OK` line.

#### Scenario: Permission missing
- **WHEN** Input Monitoring is not granted
- **THEN** `Input Monitoring: missing` is present, `Grant Input Monitoring…` is enabled, and `Input Monitoring: OK` is absent

### Requirement: Granted permission shows OK line
When Input Monitoring is granted, the menu SHALL show `Input Monitoring: OK` and no `Grant Input Monitoring…` row.

#### Scenario: Permission granted
- **WHEN** Input Monitoring is granted
- **THEN** `Input Monitoring: OK` is present and no grant row appears

### Requirement: Tap degraded state is shown
When the tap is degraded, the Input Monitoring info line SHALL mention `degraded`.

#### Scenario: Degraded tap
- **WHEN** the tap is degraded
- **THEN** the info line mentions `degraded`

### Requirement: Layout legend text is exact
The layout legend item SHALL be disabled and titled exactly `Layout: English = click, Thai = thock, Other = neutral`.

#### Scenario: Legend text
- **WHEN** the menu is built
- **THEN** the legend item text is exactly `Layout: English = click, Thai = thock, Other = neutral`

### Requirement: Quit exits with code 0
Choosing `Quit KoKeyboard` or pressing `⌘Q` SHALL exit the process with code 0.

#### Scenario: Quit from menu
- **WHEN** the user chooses `Quit KoKeyboard`
- **THEN** the process exits with code 0

### Requirement: Run reuses the shared tap and event handling
`run` SHALL use the same tap and event handling as `watch`. If permission is missing, the app SHALL still show the menu item with the missing-permission rows and retry the tap when the menu is opened.

#### Scenario: Missing permission still shows menu
- **WHEN** `kokeyboard run` starts without Input Monitoring
- **THEN** the menu item appears with the missing-permission rows

#### Scenario: Retry on menu open
- **WHEN** the menu is opened while permission was missing
- **THEN** the tap is retried

### Requirement: Save failure keeps in-memory value
If saving settings fails, the app SHALL print one stderr line and keep the in-memory value.

#### Scenario: Save failure
- **WHEN** a settings save fails
- **THEN** one stderr line is printed and the in-memory value is unchanged

### Requirement: Actions are logged
Mute, volume, and quit actions SHALL each print one stderr line: `mute -> on` or `mute -> off` as applicable, `volume -> 0.70`, and `quit`.

#### Scenario: Mute logged
- **WHEN** mute is toggled on
- **THEN** `mute -> on` is printed to stderr

### Requirement: Pure menu model is unit tested
A pure `MenuModel::build(settings, permission, tap_state)` SHALL produce the menu items, labels, enabled state, checked state, and slider value, and SHALL be unit tested.

#### Scenario: Model builds items
- **WHEN** `MenuModel::build` is called with default settings, permission granted, and tap ok
- **THEN** it returns the menu items in the specified order with the expected labels and states

### Requirement: Accessibility labels describe state in text
The status item button SHALL have an accessibility label of `KoKeyboard, sound on` or `KoKeyboard, sound off` matching mute state, and state SHALL be conveyed in text rather than color only.

#### Scenario: Accessibility label when unmuted
- **WHEN** settings are unmuted
- **THEN** the status item accessibility label is `KoKeyboard, sound on`

### Requirement: Menu shows audio no-output-device line
When the audio status is an error (no output device), the menu SHALL include an `Audio: no output device` info line. The line SHALL appear only in that state.

#### Scenario: No device shows line
- **WHEN** the audio status is an error with no output device
- **THEN** the menu contains an `Audio: no output device` line

#### Scenario: Device present omits line
- **WHEN** an output device is available
- **THEN** the menu does not contain an `Audio: no output device` line

### Requirement: Menu retries tap when opened
When the menu is opened while the tap was degraded or permission was missing, the app SHALL retry the tap, using the retry-backoff schedule, and refresh the menu from the status snapshot.

#### Scenario: Degraded tap retried on open
- **WHEN** the menu is opened while the tap is degraded
- **THEN** a retry is attempted and the menu reflects the updated state

#### Scenario: Missing permission retried on open
- **WHEN** the menu is opened while permission was missing
- **THEN** the tap creation is retried

### Requirement: Menu reflects permission recovery
Granting Input Monitoring and reopening the menu SHALL update the permission state and tap state in the menu without requiring a restart, or the README SHALL document the required restart step.

#### Scenario: Grant then reopen
- **WHEN** permission is granted and the menu is reopened
- **THEN** the menu reflects the granted state and retries the tap

### Requirement: Status snapshot is the menu's runtime source
The menu model SHALL be built from a `StatusSnapshot` containing audio, tap, and permission state, rather than re-querying macOS directly for tap state.

#### Scenario: Model built from snapshot
- **WHEN** the menu is built
- **THEN** its tap and permission state come from the status snapshot
