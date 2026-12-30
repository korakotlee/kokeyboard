# Design

## Context

See proposal.md for motivation. The project already has pure `TapMachine`, key filter, input source map, `AudioEngine`, and `SettingsStore`. `src/menubar.rs` is a placeholder. `run` is currently a stub in `src/cli.rs`. The tap setup and run loop live in `src/tap.rs::run_watch`.

## Goals / Non-Goals

**Goals:**
- Implement `kokeyboard run` as a menu bar app.
- Keep menu logic pure and unit tested.
- Reuse the shared tap and audio engine.

**Non-Goals:**
- No dock icon or settings window.
- No launch-at-login toggle from the menu (future).
- No per-layout sound options.

## Decisions

- **Capability split:** Pure logic in `src/menubar/model.rs`; AppKit code in `src/menubar/appkit.rs`. `src/menubar.rs` re-exports both.
- **Model types:** `MenuModel` holds an ordered list of `MenuItem` values and a `MenuAction` enum. `MenuModel::build(settings, permission, tap_state)` derives labels, enabled/checked state, and slider value. Tap and permission types are reused from `crate::tap`.
- **AppKit rendering:** Build `NSMenu` from the model on `menuWillOpen:`. Keep a retained delegate (`Retained<…>`) for the whole app lifetime so targets and selectors stay alive.
- **Icon:** Draw a simple key glyph into an `NSImage` with `NSBezierPath` and mark it as a template image.
- **Activation policy:** Use `NSApplicationActivationPolicyAccessory` so no dock icon appears and the status item shows.
- **Run loop:** Run on the main thread. `cli::run` opens the audio engine, sets up the tap, creates the status item, and calls `NSApplication::run()`. It returns `Outcome` with code 0 after quit.
- **Tap reuse:** Refactor `tap.rs` so tap creation and the run loop are separate from HUD printing. `run` uses the same callback (filter, map, play, `TapMachine` updates) but does not print per-event HUD lines.
- **Permission retry:** On `menuWillOpen:`, re-check `CGPreflightListenEventAccess()`. If access is now granted, update the tap machine and (re)create the tap; if still missing, show the grant rows.
- **Debounced save:** Slider action updates the engine immediately. A 200 ms timer coalesces saves while dragging. The final value is saved on timer fire or menu close.
- **Save failure:** Print one stderr line and keep the in-memory value.
- **Logging:** Print `mute -> on`, `mute -> off`, `volume -> 0.70`, and `quit` to stderr.
- **Default command:** `cli::run` with no arguments is treated as `run`.

## Risks / Trade-offs

- AppKit objects must live on the main thread → all AppKit work stays on the main thread; audio uses its own channel.
- Slider drag can flood saves → 200 ms debounce plus final save.
- Status item may not show without accessory activation policy → set the policy before running.
- Manual QA is required for rendering and permission flows → unit tests cover only the pure model.

## Migration Plan

Not applicable (new mode; no data migration).

## Open Questions

None.