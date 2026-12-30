# Design

## Context

The app already has pure `TapMachine` and `VoicePool` state machines plus AppKit wiring. Hardening adds two more supervisors (`AudioSupervisor`, `TapMachine` retry backoff) and a shared `StatusSnapshot`. See proposal.md for motivation. The run loop and audio callback must never block; status is a `Mutex<StatusSnapshot>` written by workers and read by the menu on open.

## Goals / Non-Goals

**Goals:**
- Reopen audio on device change within 1 s without blocking typing.
- Retry audio open and tap re-enable with bounded backoff, forever.
- Surface audio and tap state in the menu from a single snapshot.
- Handle corrupt settings and save failures without crashing.
- Document install, use, QA, uninstall, and privacy in README.

**Non-Goals:**
- Replacing placeholder samples (design §8 open item).
- CoreAudio device-change notifications (polling is chosen).
- Automated end-to-end tests for hardware permission flows.

## Decisions

1. **AudioSupervisor with injected clock.** A pure struct holds the next retry instant and backoff index. A worker thread owns device open/retry and sleeps between attempts. The clock is injected (closure returning `Instant`) so tests use a fake clock. Alternative: run-loop timers; rejected because the audio worker already owns a thread and sleep is simpler to test.

2. **Poll device list every 2 s.** Compare the default device name to the last opened name; reopen on change. Alternative: CoreAudio property listeners; more code and harder to test, not needed for a typing tool.

3. **StatusSnapshot under `Mutex`, read on menu open.** Workers write; menu reads on `menuWillOpen`. No lock in the audio callback. Alternative: atomic fields; rejected because three related fields need a consistent snapshot.

4. **Tap retry on menu open.** The menu-open handler checks the snapshot and, if degraded or permission missing, attempts one retry and refreshes the menu. Permission revocation is detected by re-checking `CGPreflightListenEventAccess()` on a 2 s timer in the tap thread.

5. **Settings handling unchanged in shape.** Corrupt file already returns defaults on load; save failure already prints one stderr line and keeps the in-memory value (menu-bar spec). No new crate.

## Risks / Trade-offs

- [Reopen loop hammering CoreAudio on a broken device] → backoff capped at 8 s; reopen only on device-name change or timer.
- [Stale menu state] → snapshot written on every state change; menu reads on open.
- [CoreAudio callbacks after stream drop] → drop the old stream before building the new one; keep the new stream in the supervisor.
- [Permission change not noticed until next tap event] → 2 s polling timer in the tap thread.
- [README followed as a new user] → manual read-through in QA.

## Migration Plan

No data migration. Existing settings files load as before. New binary replaces the old one via `make install`.

## Open Questions

None. Permission-recovery behavior (restart required or not) will be stated in README based on observed macOS behavior during QA.