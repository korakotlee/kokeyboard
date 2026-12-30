# audio-engine Specification

## Purpose

Plays the KoKeyboard typing sounds: three embedded WAV samples (English, Thai, Neutral), WAV decoding, linear resampling, a 4-voice mixer with volume and mute, and an output stream through the default audio device. It also defines the `play` and `gen-samples` commands.

## Requirements

### Requirement: Three embedded sound samples
The binary SHALL embed three samples: `english`, `thai`, and `neutral`. Each SHALL be mono 16-bit PCM at 44.1 kHz, last 60–120 ms, and have a peak level of −3 dBFS (within 0.5 dB). The three samples SHALL be clearly different from each other in length or pitch.

#### Scenario: Sample format and level
- **WHEN** the embedded `english`, `thai`, and `neutral` samples are decoded
- **THEN** each is mono, 16-bit PCM, 44100 Hz, between 60 and 120 ms long, and has a peak amplitude of `10^(-3/20)` (within 0.5 dB)

#### Scenario: Samples are distinct
- **WHEN** the three embedded samples are compared
- **THEN** no two are byte-identical, and they differ in length or dominant frequency

### Requirement: gen-samples writes the sample files
`kokeyboard gen-samples <dir>` SHALL write `<dir>/english.wav`, `<dir>/thai.wav`, and `<dir>/neutral.wav`, creating `<dir>` if needed. The output SHALL be deterministic: the same bytes on every run. It SHALL print one line per file with its path to standard output and exit with code 0.

#### Scenario: Generate into a directory
- **WHEN** the user runs `kokeyboard gen-samples assets`
- **THEN** the three WAV files exist, standard output has three lines with the file paths, and the exit code is 0

#### Scenario: Repeat run is byte-identical
- **WHEN** the user runs `kokeyboard gen-samples` twice into two directories
- **THEN** the matching files in the two directories have identical bytes

#### Scenario: Bad arguments
- **WHEN** the user runs `kokeyboard gen-samples` with no directory or with an unknown option
- **THEN** standard error has one error line, standard output is empty, and the exit code is 2

#### Scenario: Directory cannot be written
- **WHEN** the target path cannot be created or written
- **THEN** standard error has one error line and the exit code is 1

### Requirement: WAV decoding
Decoding SHALL turn a mono 16-bit PCM WAV byte buffer into `f32` samples scaled to [−1.0, 1.0]. It SHALL return an error for a bad header, for stereo, and for any sample format other than 16-bit integer PCM.

#### Scenario: Valid mono PCM16 file
- **WHEN** a valid mono 16-bit PCM WAV buffer is decoded
- **THEN** the result is a non-empty `f32` buffer with every sample between −1.0 and 1.0 and the file's sample rate

#### Scenario: Stereo file is rejected
- **WHEN** a WAV buffer with two channels is decoded
- **THEN** decoding returns an error

#### Scenario: 8-bit file is rejected
- **WHEN** a WAV buffer with 8 bits per sample is decoded
- **THEN** decoding returns an error

#### Scenario: Bad header is rejected
- **WHEN** a buffer that is not a WAV file is decoded
- **THEN** decoding returns an error

### Requirement: Linear resampling
Resampling SHALL convert a sample buffer from one rate to another by linear interpolation. When the rates are equal, the buffer SHALL be returned unchanged. The output length SHALL be `ceil(len * to_rate / from_rate)`, and a constant signal SHALL stay constant within a small epsilon.

#### Scenario: 44100 to 48000
- **WHEN** a 100-sample buffer is resampled from 44100 Hz to 48000 Hz
- **THEN** the result has `ceil(100 * 48000 / 44100)` = 109 samples

#### Scenario: Same rate
- **WHEN** a buffer is resampled from 44100 Hz to 44100 Hz
- **THEN** the result equals the input

#### Scenario: Constant signal stays flat
- **WHEN** a buffer filled with 0.25 is resampled from 44100 Hz to 48000 Hz
- **THEN** every output sample is within 0.0001 of 0.25

### Requirement: Voice pool keeps at most four voices
The mixer SHALL hold at most 4 active voices. Starting voices 1 to 4 SHALL keep all of them active with zero drops. Starting a 5th voice while 4 are active SHALL drop the oldest voice and count one drop. A voice that has reached the end of its sample SHALL be freed and SHALL NOT count toward the limit.

#### Scenario: Up to four voices
- **WHEN** four voices are started and none has finished
- **THEN** the active count is 4 and the dropped count is 0

#### Scenario: Fifth voice drops the oldest
- **WHEN** a fifth voice starts while four are active
- **THEN** the active count is 4, the dropped count is 1, and the oldest voice is no longer active

#### Scenario: Finished voice frees its slot
- **WHEN** one of four voices has played its last sample and a new voice starts
- **THEN** the active count stays 4, the dropped count stays 0, and the finished voice is gone

### Requirement: Mixing, volume, and mute
Mixing SHALL sum all active voices per output frame, multiply by the volume, and clamp the result to [−1.0, 1.0]. With no active voices the output SHALL be zeros. Volume 0.0 or muted SHALL produce silence, and a muted pool SHALL still advance its voices so unmuting does not replay old sound.

#### Scenario: No voices
- **WHEN** the pool has no active voices and mixes a buffer
- **THEN** the output buffer is all zeros

#### Scenario: Clamping
- **WHEN** four voices each output 0.8 at the same frame
- **THEN** the mixed frame is clamped to 1.0, not 3.2

#### Scenario: Volume scales the sound
- **WHEN** a voice with sample value 0.5 is mixed at volume 0.0, 0.5, and 1.0
- **THEN** the output is 0.0, 0.25, and 0.5

#### Scenario: Mute is silent but advances
- **WHEN** a voice is mixed while muted
- **THEN** the output is zeros and the voice position still advances

### Requirement: play command
`kokeyboard play <english|thai|neutral> [--volume 0.0-1.0] [--repeat N] [--interval-ms M] [--stats]` SHALL play the chosen sample through the default output device and print one summary line to standard output, then exit with code 0. The line SHALL contain the sample name, its duration in ms, the output device name, the output sample rate in Hz, `voices started: <n>`, and `voices dropped: <n>`. Defaults are volume 0.5, repeat 1, interval 0 ms.

#### Scenario: Single play
- **WHEN** the user runs `kokeyboard play english --volume 0.6`
- **THEN** the sample plays once and standard output has a line with `sound: english`, `duration:`, `device:`, the rate in `Hz`, `voices started: 1`, and `voices dropped: 0`

#### Scenario: Repeat hits the voice cap
- **WHEN** the user runs `kokeyboard play thai --repeat 5 --interval-ms 10 --stats`
- **THEN** five voices start, the summary line shows `voices started: 5` and `voices dropped: 1`, and `--stats` adds one progress line per start

#### Scenario: Volume zero and mute state
- **WHEN** the user runs `kokeyboard play english --volume 0`
- **THEN** the command exits with code 0 and no sound is audible, and the counts still show the voice as started

### Requirement: play rejects bad arguments
`kokeyboard play` SHALL write one error line to standard error, write nothing to standard output, and exit with code 2 when the sample name is missing or unknown, `--volume` is not a number in 0.0–1.0, `--repeat` is not a positive integer, `--interval-ms` is not a non-negative integer, or an option is missing its value or unknown.

#### Scenario: Unknown sample name
- **WHEN** the user runs `kokeyboard play klingon`
- **THEN** standard error names `klingon`, standard output is empty, and the exit code is 2

#### Scenario: Volume out of range
- **WHEN** the user runs `kokeyboard play english --volume 1.5`
- **THEN** standard error names the bad value, standard output is empty, and the exit code is 2

#### Scenario: Missing sample name
- **WHEN** the user runs `kokeyboard play`
- **THEN** standard error reports the missing sample name, standard output is empty, and the exit code is 2

### Requirement: No audio device fails cleanly
When no output device can be opened or the stream cannot be built, `play` SHALL write one clear error line to standard error, write nothing to standard output, and exit with code 3. It SHALL NOT panic.

#### Scenario: No output device
- **WHEN** the user runs `kokeyboard play english` on a machine with no usable audio output device
- **THEN** standard error has one error line about the audio output, standard output is empty, and the exit code is 3

### Requirement: Output device change reopens the stream
When the default output device changes (headphones plugged or unplugged, output switched), KoKeyboard SHALL reopen the audio stream on the new default device within 1 second. Typing SHALL continue without interruption, and sounds SHALL play again on the new device.

#### Scenario: Headphones plugged while typing
- **WHEN** the default output device changes while the app is running
- **THEN** the stream reopens on the new default device within 1 second and subsequent key presses play sound

#### Scenario: Typing continues during reopen
- **WHEN** the output device changes
- **THEN** key handling is not blocked and no key event is dropped

### Requirement: AudioSupervisor retries with backoff
A pure `AudioSupervisor` with an injected clock SHALL retry opening the output stream after a failure using backoff delays of 0.5 s, 1 s, 2 s, 4 s, then 8 s capped, repeating at 8 s. A successful open SHALL reset the backoff to 0.5 s.

#### Scenario: First failure retries in 0.5 s
- **WHEN** an open attempt fails
- **THEN** the next retry is scheduled after 0.5 s

#### Scenario: Repeated failures back off
- **WHEN** open attempts fail repeatedly
- **THEN** the retry delays are 0.5 s, 1 s, 2 s, 4 s, 8 s, 8 s

#### Scenario: Success resets backoff
- **WHEN** an open attempt succeeds after failures
- **THEN** the backoff resets to 0.5 s for the next failure

### Requirement: No output device at startup degrades cleanly
When no output device is available at startup, the app and menu SHALL keep working. The menu and standard error SHALL report `audio: no output device`. When a device later appears, sound SHALL resume without a restart, via the device-change check or the next key press retry.

#### Scenario: Startup with no device
- **WHEN** the app starts with no usable output device
- **THEN** the app and menu bar item still run and stderr or the menu reports `audio: no output device`

#### Scenario: Device appears later
- **WHEN** an output device becomes available after a no-device startup
- **THEN** sound resumes without restarting the app

### Requirement: Audio status is reported to stderr
State changes SHALL print one timestamped stderr line prefixed `audio:`, such as `audio: opened "<device>" <rate> Hz`, `audio: device lost — retrying in <delay>`, and `audio: no output device`. No key data SHALL appear in these lines.

#### Scenario: Opened line format
- **WHEN** a stream opens successfully
- **THEN** stderr contains a line matching `audio: opened "<device>" <rate> Hz`

#### Scenario: No key data in audio logs
- **WHEN** audio status lines are inspected
- **THEN** every line starts with `audio:` and contains no key code or typed text
