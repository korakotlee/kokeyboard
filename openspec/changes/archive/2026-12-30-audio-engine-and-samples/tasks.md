# Tasks

## 1. Voice pool and mixing (TDD)

- [x] 1.1 Create `src/audio/mixer.rs` with failing tests for: starting 1 to 4 voices → active 1 to 4 and dropped 0; a 5th start → active 4, dropped 1, oldest voice id gone from `active_ids`; a finished voice is freed and does not count toward the 4; `mix_into` with no voices writes zeros; overlapping voices sum and clamp to [−1.0, 1.0]; volume 0.0 → 0.0, 0.5 → half amplitude, 1.0 → full; muted → silence while voice positions still advance; verify `cargo test` fails before the pool exists.
- [x] 1.2 Implement `MAX_VOICES = 4`, `VoicePool` (`new`, `start`, `active`, `active_ids`, `started`, `dropped`, `next_frame`, `mix_into`) in `src/audio/mixer.rs` and expose `pub mod mixer;` from `src/audio.rs`; verify all mixer tests pass and `RUSTFLAGS="-D warnings" cargo test` is clean.

## 2. Decode and resample (TDD)

- [x] 2.1 Add failing tests in `src/audio.rs` for `decode_wav` (valid mono PCM16 → non-empty `f32` samples in [−1.0, 1.0] and the file's sample rate; stereo rejected; 8-bit rejected; non-WAV bytes rejected) and `resample` (100 frames 44100→48000 gives 109 samples; same rate returns input; constant 0.25 stays within 0.0001 of 0.25); verify `cargo test` fails before the functions exist.
- [x] 2.2 Implement `DecodedSample`, `decode_wav` with `hound`, and `resample` with linear interpolation in `src/audio.rs`; verify all decode and resample tests pass with `RUSTFLAGS="-D warnings" cargo test`.

## 3. Sample synthesis and gen-samples (TDD)

- [x] 3.1 Write failing tests for `render_sample`/WAV output in a unique temp directory: `english.wav`, `thai.wav`, `neutral.wav` exist; each is mono, 16-bit PCM, 44100 Hz, 60–120 ms long, peak within 0.5 dB of −3 dBFS; the three files differ in bytes; a second run into another directory gives identical bytes; verify `cargo test` fails before the code exists.
- [x] 3.2 Implement deterministic `render_sample(SoundSet)` (fixed seeds, xorshift noise burst plus decaying sine at distinct pitches, lengths 70/90/110 ms, peak `10^(-3/20)`), WAV writing with `hound`, and the `gen-samples <dir>` command in `src/cli.rs` (add `gen-samples` to `SUBCOMMANDS` and `USAGE`, `EXIT_FAILURE = 1`, usage errors exit 2, write errors exit 1, print `wrote <path>` per file); add `hound = "3.5"` to `Cargo.toml`; verify tests pass, then run `cargo run -q -- gen-samples assets` to create the three committed WAV files.

## 4. Embedded samples

- [x] 4.1 Add failing tests in `src/audio.rs` that the embedded `english`, `thai`, and `neutral` samples decode to mono 16-bit 44.1 kHz buffers of 60–120 ms with peak within 0.5 dB of −3 dBFS, and that the three differ in length or bytes; verify the tests fail before embedding exists.
- [x] 4.2 Embed the three files with `include_bytes!("../assets/<label>.wav")`, add the `SoundSet` → embedded bytes table and `decode_wav`-based loader, and expose `embedded_sample(SoundSet) -> Result<DecodedSample, String>`; verify all embedded sample tests pass.

## 5. Audio engine

- [x] 5.1 Add `cpal = "0.18"` to `Cargo.toml` (verify the current API against the crate source while implementing). Implement in `src/audio.rs`: `AudioError`, `Command { Play(SoundSet), SetVolume(f32), SetMuted(bool) }`, `Stats` with `AtomicU64` counters, and `AudioEngine::start(volume, muted)` that opens the default output device, picks an F32/I16/U16 config, decodes and resamples the embedded samples to the device rate, builds the stream with an allocation-free callback (drain commands with `try_recv`, `VoicePool::next_frame` per frame, write to every channel, store started/dropped/active), and starts it; add `play`, `set_volume`, `set_muted`, `started`, `dropped`, `active`, `device_name`, `sample_rate`, `duration_ms`; return `AudioError` when there is no device or the stream cannot build; verify `RUSTFLAGS="-D warnings" cargo build` succeeds and all existing tests still pass without an audio device.

## 6. play command (TDD)

- [x] 6.1 Write failing tests in `src/cli.rs` for: `play` with no sound, `play klingon`, `--volume 1.5`, `--volume abc`, `--repeat 0`, `--repeat x`, `--interval-ms -1`, `--interval-ms x`, an unknown option, and an option missing its value all give one stderr line, empty stdout, exit 2 (and never open audio); the summary and progress line formatters produce `sound: english  duration: ...  device: "..."  ... Hz  voices started: N  voices dropped: M` and `start 1: active: ...  started: ...  dropped: ...`; `--help` lists `gen-samples`; change `stubbed_subcommand_is_not_implemented` to use `watch`; verify `cargo test` fails before the command exists.
- [x] 6.2 Implement `play` parsing and run logic in `src/cli.rs`: validate the sound label and options (defaults volume 0.5, repeat 1, interval 0), start `AudioEngine` (map `Err` to `kokeyboard: play: audio output unavailable: <detail>`, exit 3, empty stdout), run the repeat/interval/stats loop, wait `duration_ms + 250 ms`, print the summary, exit 0; remove `play` from the stub path; verify all `cli` tests pass, including tickets 001–003, with `RUSTFLAGS="-D warnings" cargo test`.

## 7. QA — visual and audio check

- [x] 7.1 Run the ticket 004 QA check: `cargo test` is green; `cargo run -q -- gen-samples /tmp/kb-samples-a` and again into `/tmp/kb-samples-b` give identical bytes and match `assets/`; `cargo run -q -- play english --volume 0.6`, `play thai`, and `play neutral` each print one summary line with sample, duration, device, rate, `voices started: 1`, `voices dropped: 0` and exit 0; `play thai --repeat 5 --interval-ms 10 --stats` shows progress lines and `voices started: 5  voices dropped: 1`; `play english --volume 0` exits 0; report which checks were run and note that "sounds clearly different" and the no-device case (exit 3) need manual checking by the user (delete the temp sample dirs after the check).
- [x] 7.2 Confirm scope: `src/audio/mixer.rs` has no `cpal`, OS, or audio device calls; `Cargo.toml` adds only `cpal` and `hound`; `cargo test` passes with no audio device; `RUSTFLAGS="-D warnings" cargo build` is clean; `assets/english.wav`, `assets/thai.wav`, `assets/neutral.wav` exist.

## Workflow follow-up

- Mark ticket 004 done in `_tickets/` after implementation and QA pass (per project convention).
- Archive this OpenSpec change after review.
