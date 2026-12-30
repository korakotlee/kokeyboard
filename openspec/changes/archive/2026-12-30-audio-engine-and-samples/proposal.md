# Proposal

## Why

KoKeyboard must play a short sound for each character key (design §3.4, Q4 and Q9), with up to 4 overlapping voices. Today `src/audio.rs` is an empty stub, the repo has no sound files, and `kokeyboard play` answers "not implemented yet". Ticket 004 adds the samples, the audio engine, and CLI commands so the user can hear the sounds and see mixer stats.

## What Changes

- Add the `audio-engine` capability:
  - Three short WAV samples: `assets/english.wav` (sharp bright click), `assets/thai.wav` (lower, softer thock), `assets/neutral.wav` (plain short tick). Mono 16-bit PCM, 44.1 kHz, 60–120 ms, peak −3 dBFS. They are generated offline by `kokeyboard gen-samples <dir>` (deterministic seeds, no network), then committed to the repo.
  - Samples are embedded with `include_bytes!` and decoded once by `decode_wav(bytes) -> Result<DecodedSample, String>`.
  - Linear `resample(input, from_rate, to_rate)` to the output device rate.
  - Pure `VoicePool` in `src/audio/mixer.rs`: max 4 voices, a 5th start drops the oldest, finished voices are freed, mixing sums voices, scales by volume, clamps to [−1.0, 1.0], and mute outputs silence while voices still advance.
  - `AudioEngine` in `src/audio.rs` owns one `cpal` output stream through the default output device. Key and UI threads send small messages (`Play { sound }`, `SetVolume`, `SetMuted`) over a `std::sync::mpsc` channel; the callback drains messages, mixes, and updates lock-free counters (started, dropped).
  - CLI `play <english|thai|neutral> [--volume 0.0-1.0] [--repeat N] [--interval-ms M] [--stats]`: plays the sound, prints one summary line with sample, duration, device, rate, voices started, and voices dropped. No output device → one error line on stderr, exit 3, no panic.
  - CLI `gen-samples <dir>`: writes the three WAV files to `<dir>` with the same bytes on every run.
- Add dependencies: `cpal = "0.18"` (output stream) and `hound = "3.5"` (WAV encode/decode).
- Update `cli-interface`: `--help` and the usage line now list `gen-samples` (9 subcommands, not 8). The "stubbed subcommand" example moves from `play` to `watch`, because `play` will work after this change.

## Capabilities

### New Capabilities
- `audio-engine`: embedded sound samples, WAV decode, resampling, the 4-voice mixer, the audio output stream, and the `play` and `gen-samples` commands.

### Modified Capabilities
- `cli-interface`: help and usage list `gen-samples`; the unimplemented-subcommand example uses `watch` instead of `play`.

## Impact

- Changed files: `assets/english.wav`, `assets/thai.wav`, `assets/neutral.wav`, `src/audio.rs`, new `src/audio/mixer.rs`, `src/cli.rs`, `Cargo.toml`, `Cargo.lock`.
- Ticket reference: `_tickets/004-audio-engine-and-samples.md`.
- No event tap, no Input Monitoring permission, no settings file, no menu bar. Manual listening is in QA; unit tests run with no audio device.
