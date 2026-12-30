# Design

## Context

Tickets 001–003 gave the project a CLI, a pure key filter (`src/filter.rs`), and the input source map (`src/input_source.rs`). `src/audio.rs` is still a doc-comment stub, the repo has no `assets/` folder, and `play` is one of the not-implemented stubs. Design §3.4 fixes the audio behavior; ticket 004 fixes the sample format, the 4-voice cap, and the CLI surface. See `proposal.md` for why.

## Goals / Non-Goals

**Goals:**
- Pure, testable pieces: WAV decode, linear resample, voice pool with mix/volume/mute.
- Deterministic offline sample generation (`gen-samples`), committed `assets/*.wav`, embedded with `include_bytes!`.
- One `cpal` output stream through the default device, driven by a message channel, with lock-free stats.
- `play` and `gen-samples` commands with clear exit codes (0 ok, 2 usage, 3 no audio device, 1 write failure).

**Non-Goals:**
- No real recorded typewriter samples (placeholders are generated and can be swapped later).
- No device-change listener or retry loop (ticket 009 / later); a failed open is reported and retried on the next `play` call.
- No settings file or menu bar wiring (tickets 006, 007). `AudioEngine` still exposes `set_volume` and `set_muted`.
- No `watch` command changes.

## Decisions

### Module layout
`src/audio.rs` can own child modules in `src/audio/`:
- `src/audio/mixer.rs` — pure `VoicePool`, `MAX_VOICES = 4`. No `cpal`, no OS calls.
- `src/audio.rs` — `decode_wav`, `DecodedSample`, `resample`, sample synthesis, `AudioEngine` (the only file that touches `cpal`), and the embedded sample table.

`SoundSet` comes from `crate::input_source` (ticket 003). Index: English = 0, Thai = 1, Neutral = 2.

### Sample generation
`render_sample(sound: SoundSet) -> Vec<i16>` is pure and deterministic:
- Lengths: English 70 ms (3087 frames), Neutral 90 ms (3969), Thai 110 ms (4851). All are inside 60–120 ms and all differ, which alone makes the three sounds distinct; pitches also differ.
- A small xorshift64 PRNG with a fixed seed per sound shapes a noise burst plus a decaying sine at the sound's pitch (English ~3200 Hz, sharp decay; Neutral ~1600 Hz; Thai ~650 Hz, slower decay).
- Normalize so the peak `f32` value equals `10^(-3/20)` (≈ 0.7079458), then `round(x * 32767.0)` to `i16`, so the decoded peak is within 0.5 dB of −3 dBFS.
- Written with `hound::WavWriter` (`channels: 1`, `sample_rate: 44100`, `bits_per_sample: 16`, `sample_format: Int`). No timestamps or random data, so two runs give identical bytes.

`assets/*.wav` are generated once by `cargo run -q -- gen-samples assets` and committed. `audio.rs` embeds them with `include_bytes!("../assets/english.wav")` etc.

### WAV decode
```rust
pub struct DecodedSample { pub samples: Vec<f32>, pub sample_rate: u32 }
pub fn decode_wav(bytes: &[u8]) -> Result<DecodedSample, String>
```
Uses `hound::WavReader` over a `Cursor<&[u8]>`. Rejects any `spec` that is not `channels == 1`, `bits_per_sample == 16`, `sample_format == Int` (so 8-bit, 24-bit, float, and stereo fail). Every sample is divided by `32768.0` → range [−1.0, 1.0). Header errors from `hound` become `Err(String)`.

### Linear resample
```rust
pub fn resample(input: &[f32], from_rate: u32, to_rate: u32) -> Vec<f32>
```
- Same rate → `input.to_vec()`.
- Output length = `(input.len() * to_rate + from_rate - 1) / from_rate` in `u64` (ceil).
- For index `i`, source position `pos = i as f64 * from_rate as f64 / to_rate as f64`; blend `input[floor]` and `input[min(floor+1, len-1)]` by `pos - floor`. Empty input → empty output.
- A constant signal stays constant, because every blend of equal values is equal.

### Voice pool and mixing
```rust
pub const MAX_VOICES: usize = 4;
pub struct VoicePool { /* fixed [Option<Voice>; 4], next_id, started, dropped */ }
impl VoicePool {
    pub fn new() -> Self
    pub fn start(&mut self, buffer: Arc<[f32]>) -> u64      // returns voice id
    pub fn active(&self) -> usize
    pub fn active_ids(&self) -> Vec<u64>
    pub fn started(&self) -> u64
    pub fn dropped(&self) -> u64
    pub fn next_frame(&mut self, volume: f32, muted: bool) -> f32
    pub fn mix_into(&mut self, out: &mut [f32], volume: f32, muted: bool)
}
```
- `start`: if any slot is `None`, use it; else replace the active voice with the smallest `id` (the oldest) and increment `dropped`. Increment `started`; the new voice gets `next_id` and position 0. `Arc::clone` does not allocate.
- `next_frame`: sum `buffer[position]` over active voices; advance every voice, and set the slot to `None` when `position == buffer.len()` (freed before the next start is counted). If `muted` or volume ≤ 0 → result 0.0, but positions still advance. Else `(sum * volume).clamp(-1.0, 1.0)`.
- `mix_into` calls `next_frame` per slot of `out`, so tests and the callback share one code path. No heap allocation during mixing.
- A voice sample slice shorter than a callback just frees its slot mid-buffer; the remaining frames see fewer voices.

### Audio engine
```rust
pub struct AudioError(pub String);
pub struct AudioEngine { tx: Sender<Command>, stats: Arc<Stats>, /* stream, names, rate */ }
enum Command { Play(SoundSet), SetVolume(f32), SetMuted(bool) }
```
- `AudioEngine::start(volume: f32, muted: bool) -> Result<AudioEngine, AudioError>`:
  1. Open `cpal::default_host().default_output_device()`; `None` → `Err(AudioError("no audio output device"))`.
  2. Pick a config: try `supported_output_configs()` for an `F32` format at the device default rate; else use `default_output_config()`. Supported sample formats in this ticket: `F32`, `I16`, `U16`; anything else → `Err`. Channels come from the chosen config; sample rate and device name are stored for `play` output.
  3. Decode the three embedded samples and `resample` each to the device rate. Buffers are `Arc<[f32]>` held by the callback closure (fixed array, no allocation in the callback).
  4. `std::sync::mpsc::channel()` for `Command`. The stream data callback drains `rx.try_recv()` until empty: `Play(s)` → `pool.start(Arc::clone(&buffers[index(s)]))`; `SetVolume(v)` / `SetMuted(m)` update plain locals. Then for each frame, call `pool.next_frame(volume, muted)` and write the same value to every channel of that frame (via generic `S: cpal::SizedSample + cpal::FromSample<f32>`). After draining, store `pool.started()`, `pool.dropped()`, `pool.active()` into `Stats` (`AtomicU64`, `Relaxed`).
  5. Call `stream.play()`; store the stream in the engine so it lives as long as the engine.
- Methods: `play(&self, sound: SoundSet)` (sends `Play`, ignores send error), `set_volume(&self, f32)`, `set_muted(&self, bool)`, `started()/dropped()/active() -> u64` (load atomics), `device_name() -> &str`, `sample_rate() -> u32`, `duration_ms(sound) -> u32`.
- `cpal` version: `cargo search` gives 0.18.2 as the current stable release; use `cpal = "0.18"`. Exact trait/type names (`SizedSample`, `FromSample`, `SampleFormat`, `build_output_stream` callback signature) are confirmed against the crate at implementation; any adaptation stays inside `src/audio.rs`.
- The callback never locks and never allocates. Dropping the engine stops the stream (cpal stream drop).

### CLI

`gen-samples`:
- Add `("gen-samples", "write the sample WAV files to a directory")` to `SUBCOMMANDS` and `gen-samples` to `USAGE`. `EXIT_FAILURE = 1` is added for write errors.
- `kokeyboard gen-samples <dir>`: exactly one argument; missing, extra, or an option-like argument (`--x`) → one stderr line, exit 2. On success, write each file and print `wrote <dir>/<label>.wav` per sound, exit 0. Any `create_dir_all`/`hound` error → `kokeyboard: gen-samples: <message>`, exit 1.

`play`:
- `kokeyboard play <english|thai|neutral> [--volume 0.0-1.0] [--repeat N] [--interval-ms M] [--stats]`.
- Validation (before touching audio): first argument must be one of the three labels (missing → `missing sound name (english, thai, neutral)`; unknown → `unknown sound '<x>'`). `--volume` parses as `f32` in `0.0..=1.0` (default 0.5). `--repeat` parses as `usize` ≥ 1 (default 1). `--interval-ms` parses as `u64` (default 0). `--stats` takes no value. Any bad value, missing value, or unknown option → `kokeyboard: play: <message>` on stderr, exit 2.
- Run: `AudioEngine::start(volume, false)`. On `Err(e)` → `kokeyboard: play: audio output unavailable: <e>`, exit 3, empty stdout.
- Start loop: for `i` in `0..repeat`: `engine.play(sound)`; sleep `interval_ms`; if `--stats`, sleep 2 ms more so the callback has processed the message, then print `start <i+1>: active: <a>  started: <s>  dropped: <d>`. After the loop, sleep `duration_ms + 250 ms` so the sample and any pending callback work finish, then print the summary:
  `sound: <label>  duration: <ms> ms  device: "<name>"  <rate> Hz  voices started: <s>  voices dropped: <d>`
  Everything in `play` output is ASCII (ticket §11 shows a curly arrow in the prose only; QA checks substrings like `dropped: 1`).
- At 10 ms spacing, 5 starts of the 110 ms Thai sample finish within the sample length, so the 5th start evicts the oldest and the summary shows `voices started: 5  voices dropped: 1`.
- Total run time is bounded: `repeat * interval + duration + 250 + stats*2 ms`.

`cli.rs` test change: the ticket 001 test `stubbed_subcommand_is_not_implemented` uses `play`; it moves to `watch`, as the modified `cli-interface` delta says. The help test adds `gen-samples`.

### Tests
- `src/audio/mixer.rs`: tests 3–9 from ticket §12 (1–4 active, dropped 0; 5th drops oldest by id; finished voice freed; no voices → zeros; sum and clamp; volume 0.0/0.5/1.0; mute silent and positions advance).
- `src/audio.rs`: decode (valid mono → range and rate; stereo rejected; 8-bit rejected; bad header rejected), resample (100 frames 44100→48000 = 109; same rate unchanged; flat 0.25 stays within 1e-4), synthesis (temp dir output: three files, mono/16-bit/44.1 kHz, 60–120 ms, peak within 0.5 dB of −3 dBFS, bytes differ, repeat run identical), embedded samples (decode each, check format, length, peak, distinctness).
- `src/cli.rs`: `play` argument errors (missing sound, unknown sound, volume out of range, non-numeric volume, repeat 0, non-numeric repeat, interval non-numeric, unknown option, missing value), `play` with bad args never opens audio; summary/progress text helpers with fake stats; `gen-samples` errors (missing dir, extra arg) and help lists `gen-samples`; stub test now uses `watch`. Tests never open an audio device.

## Risks / Trade-offs

- [cpal 0.18 API differs from memory] → All device code sits in `audio.rs`; fix compile errors there; pure modules and tests do not depend on cpal.
- [Real device rate differs from 44.1 kHz] → resample runs at engine start for both channels and durations stay the same; `duration_ms` comes from the 44.1 kHz source length, rounded.
- [Debug-build callback underruns] → The callback does no allocation, no locks, at most 4 voices; underrun just repeats silence, not a failure.
- [Clipping with 4 loud voices] → `clamp(-1.0, 1.0)` after volume; peak is −3 dBFS so overlaps stay musical.
- [Synthesis changes after samples are committed] → `gen-samples` determinism test guards repeat runs; if the profile changes on purpose, regenerate `assets/*.wav` with the command and commit both.
- [Summary wording differs from ticket §11] → Acceptance criteria says `voices dropped: 1`, QA checks `dropped: 1`; both are substrings of `voices dropped: 1`.
- [Tests leaving temp files] → `gen-samples` tests use a unique directory under `std::env::temp_dir()` and remove it at the end.

## Migration Plan

Additive, except `play` stops being a stub and `--help` gains `gen-samples`. Rollback: remove `assets/`, `src/audio/mixer.rs`, restore the `src/audio.rs` stub, drop the `play`/`gen-samples` dispatch arms, revert `Cargo.toml` dependencies, restore the old stub test and help list.
