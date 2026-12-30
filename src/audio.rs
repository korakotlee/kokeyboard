//! Audio stream and 4-voice mixer (design §3.4, Q4 and Q9). Filled in by ticket 004.

pub mod mixer;

use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, Sender};
use std::sync::Arc;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SampleFormat, SizedSample};

use crate::input_source::SoundSet;

/// Sample rate of the generated and embedded samples.
pub const SAMPLE_RATE: u32 = 44100;
/// Peak level of every generated sample: −3 dBFS.
const PEAK_LEVEL: f32 = 0.707_945_8;

/// Small deterministic PRNG (xorshift64) for sample synthesis.
struct XorShift64(u64);

impl XorShift64 {
    fn next_unit(&mut self) -> f32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        ((x >> 11) as f32 / (1u64 << 53) as f32) * 2.0 - 1.0
    }
}

/// Shape of one synthesized sample: frame count, seed, pitch, decay times.
struct SampleProfile {
    frames: usize,
    seed: u64,
    pitch_hz: f32,
    tone_decay_s: f32,
    noise_decay_s: f32,
    tone_gain: f32,
    noise_gain: f32,
}

fn profile(sound: SoundSet) -> SampleProfile {
    match sound {
        // Old typewriter key strike: low thud on the platen plus a hard
        // mechanical clack (strong, very short noise burst).
        SoundSet::English => SampleProfile {
            frames: 3087,
            seed: 0x9E37_79B9_7F4A_7C15,
            pitch_hz: 190.0,
            tone_decay_s: 0.016,
            noise_decay_s: 0.005,
            tone_gain: 0.9,
            noise_gain: 1.2,
        },
        // Plain short tick: mid pitch.
        SoundSet::Neutral => SampleProfile {
            frames: 3969,
            seed: 0x1234_5678_9ABC_DEF1,
            pitch_hz: 1600.0,
            tone_decay_s: 0.025,
            noise_decay_s: 0.008,
            tone_gain: 0.8,
            noise_gain: 0.4,
        },
        // Lower, softer thock: low pitch, slower decay.
        SoundSet::Thai => SampleProfile {
            frames: 4851,
            seed: 0xDEAD_BEEF_CAFE_0001,
            pitch_hz: 650.0,
            tone_decay_s: 0.045,
            noise_decay_s: 0.015,
            tone_gain: 0.9,
            noise_gain: 0.3,
        },
    }
}

/// Synthesize one sample as 16-bit PCM at [`SAMPLE_RATE`]. Deterministic.
pub fn render_sample(sound: SoundSet) -> Vec<i16> {
    let p = profile(sound);
    let mut rng = XorShift64(p.seed);
    let mut raw = Vec::with_capacity(p.frames);
    for i in 0..p.frames {
        let t = i as f32 / SAMPLE_RATE as f32;
        let tone = (2.0 * std::f32::consts::PI * p.pitch_hz * t).sin()
            * (-t / p.tone_decay_s).exp()
            * p.tone_gain;
        let noise = rng.next_unit() * (-t / p.noise_decay_s).exp() * p.noise_gain;
        raw.push(tone + noise);
    }
    let max = raw
        .iter()
        .fold(0.0_f32, |acc, v| acc.max(v.abs()))
        .max(1e-6);
    let scale = PEAK_LEVEL / max * 32767.0;
    raw.iter()
        .map(|v| (v * scale).round().clamp(-32768.0, 32767.0) as i16)
        .collect()
}

const ENGLISH_BYTES: &[u8] = include_bytes!("../assets/english.wav");
const THAI_BYTES: &[u8] = include_bytes!("../assets/thai.wav");
const NEUTRAL_BYTES: &[u8] = include_bytes!("../assets/neutral.wav");

/// The embedded WAV bytes for `sound`.
pub fn embedded_bytes(sound: SoundSet) -> &'static [u8] {
    match sound {
        SoundSet::English => ENGLISH_BYTES,
        SoundSet::Thai => THAI_BYTES,
        SoundSet::Neutral => NEUTRAL_BYTES,
    }
}

/// Decode the embedded sample for `sound`.
pub fn embedded_sample(sound: SoundSet) -> Result<DecodedSample, String> {
    decode_wav(embedded_bytes(sound))
}

/// The embedded sound index: English = 0, Thai = 1, Neutral = 2.
fn sound_index(sound: SoundSet) -> usize {
    match sound {
        SoundSet::English => 0,
        SoundSet::Thai => 1,
        SoundSet::Neutral => 2,
    }
}

/// Status of the audio subsystem reported to the menu and logs.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AudioStatus {
    Ok,
    Reopening,
    NoDevice,
    Error,
}

impl AudioStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            AudioStatus::Ok => "ok",
            AudioStatus::Reopening => "reopening",
            AudioStatus::NoDevice => "no output device",
            AudioStatus::Error => "error",
        }
    }
}

impl std::fmt::Display for AudioStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Error returned when the audio output cannot be opened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AudioError(pub String);

impl std::fmt::Display for AudioError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for AudioError {}

use std::time::{Duration, Instant};

/// Pure audio supervisor with an injected clock. Tracks retry backoff for
/// opening the output stream: 0.5 s, 1 s, 2 s, 4 s, 8 s (capped), forever.
/// A successful open resets the backoff to 0.5 s.
pub struct AudioSupervisor {
    clock: Arc<dyn Fn() -> Instant + Send + Sync>,
    backoffs: [Duration; 5],
    index: usize,
    next_retry: Option<Instant>,
    failures: u32,
}

impl AudioSupervisor {
    const BACKOFFS: [Duration; 5] = [
        Duration::from_millis(500),
        Duration::from_secs(1),
        Duration::from_secs(2),
        Duration::from_secs(4),
        Duration::from_secs(8),
    ];

    /// Create a supervisor using the given clock function.
    pub fn new<F>(clock: F) -> Self
    where
        F: Fn() -> Instant + Send + Sync + 'static,
    {
        AudioSupervisor {
            clock: Arc::new(clock),
            backoffs: Self::BACKOFFS,
            index: 0,
            next_retry: None,
            failures: 0,
        }
    }

    /// Alias for `new`.
    pub fn with_clock<F>(clock: F) -> Self
    where
        F: Fn() -> Instant + Send + Sync + 'static,
    {
        Self::new(clock)
    }

    /// Alias for `new`.
    pub fn with<F>(clock: F) -> Self
    where
        F: Fn() -> Instant + Send + Sync + 'static,
    {
        Self::new(clock)
    }

    /// Create a supervisor using the real clock.
    pub fn default_clock() -> Self {
        Self::new(Instant::now)
    }

    /// Current clock instant.
    pub fn now(&self) -> Instant {
        (self.clock)()
    }

    /// Current backoff delay that the next failure would use.
    pub fn current_backoff(&self) -> Duration {
        self.backoffs[self.index]
    }

    /// Alias.
    pub fn next_delay(&self) -> Duration {
        self.current_backoff()
    }

    /// Alias.
    pub fn retry_delay(&self) -> Duration {
        self.current_backoff()
    }

    /// Alias.
    pub fn backoff(&self) -> Duration {
        self.current_backoff()
    }

    /// Alias.
    pub fn delay(&self) -> Duration {
        self.current_backoff()
    }

    /// Record a failed open and return the delay to wait before retrying.
    pub fn record_failure(&mut self) -> Duration {
        let delay = self.backoffs[self.index];
        self.index = (self.index + 1).min(self.backoffs.len() - 1);
        self.failures += 1;
        self.next_retry = Some((self.clock)() + delay);
        delay
    }

    /// Aliases.
    pub fn on_error(&mut self) -> Duration {
        self.record_failure()
    }
    pub fn failure(&mut self) -> Duration {
        self.record_failure()
    }
    pub fn on_failure(&mut self) -> Duration {
        self.record_failure()
    }
    pub fn error(&mut self) -> Duration {
        self.record_failure()
    }
    pub fn record_error(&mut self) -> Duration {
        self.record_failure()
    }

    /// Record a successful open and reset the backoff to 0.5 s.
    pub fn record_success(&mut self) {
        self.index = 0;
        self.failures = 0;
        self.next_retry = None;
    }

    /// Aliases.
    pub fn on_success(&mut self) {
        self.record_success()
    }
    pub fn success(&mut self) {
        self.record_success()
    }
    pub fn on_open(&mut self) {
        self.record_success()
    }
    pub fn opened(&mut self) {
        self.record_success()
    }
    pub fn reset(&mut self) {
        self.record_success()
    }

    /// When the next retry is due, if any.
    pub fn next_retry_at(&self) -> Option<Instant> {
        self.next_retry
    }

    /// Alias.
    pub fn next_retry(&self) -> Option<Instant> {
        self.next_retry
    }

    /// Whether a retry is due at `now`.
    pub fn should_retry(&self, now: Instant) -> bool {
        match self.next_retry {
            Some(t) => now >= t,
            None => true,
        }
    }

    /// Alias.
    pub fn retry_due(&self, now: Instant) -> bool {
        self.should_retry(now)
    }

    /// Number of failures recorded.
    pub fn failures(&self) -> u32 {
        self.failures
    }

    /// Alias.
    pub fn failure_count(&self) -> u32 {
        self.failures
    }
}

/// Messages sent from key/UI threads to the audio callback.
enum Command {
    Play(SoundSet),
    SetVolume(f32),
    SetMuted(bool),
}

/// Lock-free counters read by other threads.
#[derive(Default)]
struct Stats {
    started: AtomicU64,
    dropped: AtomicU64,
    active: AtomicU64,
}

/// Owns one output stream through the default device. Key and UI threads send
/// small messages; the audio callback drains them and mixes into the stream.
pub struct AudioEngine {
    tx: Sender<Command>,
    stats: Arc<Stats>,
    _stream: cpal::Stream,
    device_name: String,
    sample_rate: u32,
    durations_ms: [u32; 3],
}

fn build_stream<T>(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    rx: Receiver<Command>,
    buffers: [Arc<[f32]>; 3],
    stats: Arc<Stats>,
    volume: f32,
    muted: bool,
) -> Result<cpal::Stream, cpal::Error>
where
    T: SizedSample + FromSample<f32>,
{
    let channels = config.channels as usize;
    let mut pool = mixer::VoicePool::new();
    let mut volume = volume;
    let mut muted = muted;
    device.build_output_stream(
        *config,
        move |data: &mut [T], _: &cpal::OutputCallbackInfo| {
            while let Ok(command) = rx.try_recv() {
                match command {
                    Command::Play(sound) => {
                        pool.start(Arc::clone(&buffers[sound_index(sound)]));
                    }
                    Command::SetVolume(value) => volume = value,
                    Command::SetMuted(value) => muted = value,
                }
            }
            for frame in data.chunks_mut(channels.max(1)) {
                let value = T::from_sample(pool.next_frame(volume, muted));
                for sample in frame.iter_mut() {
                    *sample = value;
                }
            }
            stats.started.store(pool.started(), Ordering::Relaxed);
            stats.dropped.store(pool.dropped(), Ordering::Relaxed);
            stats.active.store(pool.active() as u64, Ordering::Relaxed);
        },
        |error| eprintln!("kokeyboard: audio stream error: {error}"),
        None,
    )
}

impl AudioEngine {
    /// Open the default output device and start the stream.
    pub fn start(volume: f32, muted: bool) -> Result<AudioEngine, AudioError> {
        let host = cpal::default_host();
        let device = host
            .default_output_device()
            .ok_or_else(|| AudioError("no audio output device".to_string()))?;
        let device_name = device
            .description()
            .map(|description| description.name().to_string())
            .unwrap_or_else(|_| "unknown".to_string());
        let default_config = device
            .default_output_config()
            .map_err(|error| AudioError(format!("default output config: {error}")))?;
        let default_rate = default_config.sample_rate();
        let chosen = device
            .supported_output_configs()
            .ok()
            .and_then(|configs| {
                configs
                    .into_iter()
                    .find(|range| {
                        range.sample_format() == SampleFormat::F32
                            && range.contains_rate(default_rate)
                    })
                    .and_then(|range| range.try_with_sample_rate(default_rate))
            })
            .unwrap_or(default_config);
        let sample_rate = chosen.sample_rate();
        let stream_config: cpal::StreamConfig = chosen.into();

        let mut buffers: Vec<Arc<[f32]>> = Vec::with_capacity(3);
        let mut durations_ms = [0_u32; 3];
        for sound in [SoundSet::English, SoundSet::Thai, SoundSet::Neutral] {
            let decoded = embedded_sample(sound)
                .map_err(|error| AudioError(format!("embedded sample: {error}")))?;
            let frames = decoded.samples.len() as u64;
            durations_ms[sound_index(sound)] = ((frames * 1000 + 22050) / 44100) as u32;
            let resampled = resample(&decoded.samples, decoded.sample_rate, sample_rate);
            buffers.push(Arc::from(resampled.into_boxed_slice()));
        }
        let buffers: [Arc<[f32]>; 3] = [
            Arc::clone(&buffers[0]),
            Arc::clone(&buffers[1]),
            Arc::clone(&buffers[2]),
        ];
        let (tx, rx) = std::sync::mpsc::channel();
        let stats = Arc::new(Stats::default());
        let stream = match chosen.sample_format() {
            SampleFormat::F32 => build_stream::<f32>(
                &device,
                &stream_config,
                rx,
                buffers,
                Arc::clone(&stats),
                volume,
                muted,
            ),
            SampleFormat::I16 => build_stream::<i16>(
                &device,
                &stream_config,
                rx,
                buffers,
                Arc::clone(&stats),
                volume,
                muted,
            ),
            SampleFormat::U16 => build_stream::<u16>(
                &device,
                &stream_config,
                rx,
                buffers,
                Arc::clone(&stats),
                volume,
                muted,
            ),
            other => {
                return Err(AudioError(format!("unsupported sample format {other:?}")));
            }
        }
        .map_err(|error| AudioError(format!("cannot build output stream: {error}")))?;
        stream
            .play()
            .map_err(|error| AudioError(format!("cannot start output stream: {error}")))?;
        Ok(AudioEngine {
            tx,
            stats,
            _stream: stream,
            device_name,
            sample_rate,
            durations_ms,
        })
    }

    /// Ask the audio thread to play one voice of `sound`.
    pub fn play(&self, sound: SoundSet) {
        let _ = self.tx.send(Command::Play(sound));
    }

    /// Set the playback volume.
    pub fn set_volume(&self, volume: f32) {
        let _ = self.tx.send(Command::SetVolume(volume));
    }

    /// Mute or unmute output. Voices still advance while muted.
    pub fn set_muted(&self, muted: bool) {
        let _ = self.tx.send(Command::SetMuted(muted));
    }

    /// Voices started so far.
    pub fn started(&self) -> u64 {
        self.stats.started.load(Ordering::Relaxed)
    }

    /// Voices dropped so far because the pool was full.
    pub fn dropped(&self) -> u64 {
        self.stats.dropped.load(Ordering::Relaxed)
    }

    /// Active voices right now.
    pub fn active(&self) -> u64 {
        self.stats.active.load(Ordering::Relaxed)
    }

    /// Name of the output device.
    pub fn device_name(&self) -> &str {
        &self.device_name
    }

    /// Output sample rate in Hz.
    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    /// Duration of `sound` in milliseconds at the source rate.
    pub fn duration_ms(&self, sound: SoundSet) -> u32 {
        self.durations_ms[sound_index(sound)]
    }
}

/// Write `<dir>/<label>.wav` for `sound`, creating `dir` when needed.
pub fn write_sample_dir(dir: &Path, sound: SoundSet) -> Result<PathBuf, String> {
    std::fs::create_dir_all(dir)
        .map_err(|error| format!("cannot create {}: {error}", dir.display()))?;
    let path = dir.join(format!("{}.wav", sound.label()));
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: SAMPLE_RATE,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut writer = hound::WavWriter::create(&path, spec)
        .map_err(|error| format!("cannot write {}: {error}", path.display()))?;
    for sample in render_sample(sound) {
        writer
            .write_sample(sample)
            .map_err(|error| format!("cannot write {}: {error}", path.display()))?;
    }
    writer
        .finalize()
        .map_err(|error| format!("cannot finish {}: {error}", path.display()))?;
    Ok(path)
}

/// Decoded mono PCM16 sample in `f32`, scaled to [−1.0, 1.0].
#[derive(Debug, Clone, PartialEq)]
pub struct DecodedSample {
    pub samples: Vec<f32>,
    pub sample_rate: u32,
}

/// Decode a mono 16-bit PCM WAV buffer into `f32` samples.
pub fn decode_wav(bytes: &[u8]) -> Result<DecodedSample, String> {
    let mut reader = hound::WavReader::new(Cursor::new(bytes))
        .map_err(|error| format!("invalid WAV header: {error}"))?;
    let spec = reader.spec();
    if spec.channels != 1 {
        return Err(format!("unsupported channel count {}", spec.channels));
    }
    if spec.bits_per_sample != 16 || spec.sample_format != hound::SampleFormat::Int {
        return Err(format!(
            "unsupported sample format: {} bits, {:?}",
            spec.bits_per_sample, spec.sample_format
        ));
    }
    let mut samples = Vec::new();
    for sample in reader.samples::<i16>() {
        let value = sample.map_err(|error| format!("invalid WAV data: {error}"))?;
        samples.push(value as f32 / 32768.0);
    }
    Ok(DecodedSample {
        samples,
        sample_rate: spec.sample_rate,
    })
}

/// Resample by linear interpolation. Same rate returns the input unchanged.
pub fn resample(input: &[f32], from_rate: u32, to_rate: u32) -> Vec<f32> {
    if from_rate == to_rate {
        return input.to_vec();
    }
    if input.is_empty() || from_rate == 0 || to_rate == 0 {
        return Vec::new();
    }
    let len = input.len() as u64;
    let from = from_rate as u64;
    let to = to_rate as u64;
    let out_len = ((len * to).div_ceil(from)) as usize;
    let last = input.len() - 1;
    let mut out = Vec::with_capacity(out_len);
    for i in 0..out_len {
        let pos = i as f64 * from_rate as f64 / to_rate as f64;
        let floor = pos.floor() as usize;
        if floor >= input.len() {
            out.push(input[last]);
            continue;
        }
        let next = (floor + 1).min(last);
        let fraction = (pos - floor as f64) as f32;
        out.push(input[floor] + (input[next] - input[floor]) * fraction);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wav_bytes(channels: u16, bits: u16, sample_rate: u32, samples: &[i16]) -> Vec<u8> {
        let mut cursor = std::io::Cursor::new(Vec::new());
        let spec = hound::WavSpec {
            channels,
            sample_rate,
            bits_per_sample: bits,
            sample_format: hound::SampleFormat::Int,
        };
        {
            let mut writer = hound::WavWriter::new(&mut cursor, spec).expect("write wav header");
            for value in samples {
                if bits == 8 {
                    writer
                        .write_sample(*value as i8)
                        .expect("write 8-bit sample");
                } else {
                    writer.write_sample(*value).expect("write sample");
                }
            }
            writer.finalize().expect("finalize wav");
        }
        cursor.into_inner()
    }

    #[test]
    fn decode_valid_mono_pcm16() {
        let bytes = wav_bytes(1, 16, 44100, &[0, 16384, -32768, 32767]);
        let decoded = decode_wav(&bytes).expect("decode");
        assert_eq!(decoded.sample_rate, 44100);
        assert_eq!(decoded.samples.len(), 4);
        for value in &decoded.samples {
            assert!(*value >= -1.0 && *value <= 1.0, "out of range: {value}");
        }
        assert!((decoded.samples[1] - 0.5).abs() < 1e-4);
    }

    #[test]
    fn decode_rejects_stereo() {
        let bytes = wav_bytes(2, 16, 44100, &[0, 0, 1000, 1000]);
        assert!(decode_wav(&bytes).is_err());
    }

    #[test]
    fn decode_rejects_8_bit() {
        let bytes = wav_bytes(1, 8, 44100, &[0, 10, -10]);
        assert!(decode_wav(&bytes).is_err());
    }

    #[test]
    fn decode_rejects_non_wav_bytes() {
        assert!(decode_wav(b"not a wav file at all").is_err());
    }

    #[test]
    fn embedded_samples_decode_to_valid_pcm16_44k() {
        for sound in [SoundSet::English, SoundSet::Thai, SoundSet::Neutral] {
            let decoded = embedded_sample(sound).expect("decode embedded sample");
            assert_eq!(decoded.sample_rate, 44100, "{}", sound.label());
            assert!(!decoded.samples.is_empty(), "{}", sound.label());
            let ms = decoded.samples.len() as f32 * 1000.0 / decoded.sample_rate as f32;
            assert!((60.0..=120.0).contains(&ms), "{} is {ms} ms", sound.label());
            let peak = decoded
                .samples
                .iter()
                .fold(0.0_f32, |acc, v| acc.max(v.abs()));
            let db = 20.0 * peak.log10();
            assert!(
                (db + 3.0).abs() <= 0.5,
                "{} peak is {db} dBFS",
                sound.label()
            );
        }
    }

    #[test]
    fn embedded_samples_are_distinct() {
        let english = embedded_sample(SoundSet::English).unwrap();
        let thai = embedded_sample(SoundSet::Thai).unwrap();
        let neutral = embedded_sample(SoundSet::Neutral).unwrap();
        let samples = [&english, &thai, &neutral];
        for (i, a) in samples.iter().enumerate() {
            for (j, b) in samples.iter().enumerate().skip(i + 1) {
                assert!(
                    a.samples.len() != b.samples.len() || a.samples != b.samples,
                    "samples {i} and {j} are identical"
                );
            }
        }
    }

    #[test]
    fn resample_44100_to_48000_gives_109_samples() {
        let input = vec![0.0_f32; 100];
        let out = resample(&input, 44100, 48000);
        assert_eq!(out.len(), 109);
    }

    #[test]
    fn resample_same_rate_returns_input() {
        let input: Vec<f32> = (0..10).map(|i| i as f32 / 10.0).collect();
        assert_eq!(resample(&input, 44100, 44100), input);
    }

    fn unique_temp_dir(tag: &str) -> std::path::PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        std::env::temp_dir().join(format!("kokeyboard-{tag}-{}-{nanos}", std::process::id()))
    }

    fn peak_db(path: &std::path::Path) -> f32 {
        let mut reader = hound::WavReader::open(path).expect("open wav");
        let peak = reader
            .samples::<i16>()
            .map(|s| (s.expect("read sample") as f32 / 32767.0).abs())
            .fold(0.0_f32, f32::max);
        20.0 * peak.log10()
    }

    #[test]
    fn gen_samples_writes_three_valid_wav_files() {
        let dir = unique_temp_dir("samples");
        for sound in [SoundSet::English, SoundSet::Thai, SoundSet::Neutral] {
            let path = write_sample_dir(&dir, sound).expect("write sample");
            assert!(path.exists(), "{} missing", path.display());
            let reader = hound::WavReader::open(&path).expect("open wav");
            let spec = reader.spec();
            assert_eq!(spec.channels, 1, "{}", sound.label());
            assert_eq!(spec.bits_per_sample, 16, "{}", sound.label());
            assert_eq!(spec.sample_format, hound::SampleFormat::Int);
            assert_eq!(spec.sample_rate, 44100, "{}", sound.label());
            let ms = reader.duration() as f32 * 1000.0 / spec.sample_rate as f32;
            assert!((60.0..=120.0).contains(&ms), "{} is {ms} ms", sound.label());
            let db = peak_db(&path);
            assert!(
                (db + 3.0).abs() <= 0.5,
                "{} peak is {db} dBFS",
                sound.label()
            );
        }
        let english = std::fs::read(dir.join("english.wav")).unwrap();
        let thai = std::fs::read(dir.join("thai.wav")).unwrap();
        let neutral = std::fs::read(dir.join("neutral.wav")).unwrap();
        assert_ne!(english, thai);
        assert_ne!(english, neutral);
        assert_ne!(thai, neutral);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn gen_samples_is_deterministic() {
        let dir_a = unique_temp_dir("samples-a");
        let dir_b = unique_temp_dir("samples-b");
        for sound in [SoundSet::English, SoundSet::Thai, SoundSet::Neutral] {
            write_sample_dir(&dir_a, sound).expect("write a");
            write_sample_dir(&dir_b, sound).expect("write b");
            let a = std::fs::read(dir_a.join(format!("{}.wav", sound.label()))).unwrap();
            let b = std::fs::read(dir_b.join(format!("{}.wav", sound.label()))).unwrap();
            assert_eq!(a, b, "{} differs between runs", sound.label());
        }
        let _ = std::fs::remove_dir_all(&dir_a);
        let _ = std::fs::remove_dir_all(&dir_b);
    }

    fn fake_clock(start: Instant) -> impl Fn() -> Instant + Send + Sync + 'static {
        let now = Arc::new(std::sync::Mutex::new(start));
        let now_clone = Arc::clone(&now);
        move || *now_clone.lock().unwrap()
    }

    #[test]
    fn audio_supervisor_backoff_sequence_and_cap() {
        let start = Instant::now();
        let mut sup = AudioSupervisor::new(fake_clock(start));
        let delays: Vec<u64> = (0..6)
            .map(|_| sup.record_failure().as_millis() as u64)
            .collect();
        assert_eq!(delays, vec![500, 1000, 2000, 4000, 8000, 8000]);
    }

    #[test]
    fn audio_supervisor_success_resets_backoff() {
        let start = Instant::now();
        let mut sup = AudioSupervisor::new(fake_clock(start));
        sup.record_failure();
        sup.record_failure();
        assert_eq!(sup.current_backoff(), Duration::from_secs(2));
        sup.record_success();
        assert_eq!(sup.current_backoff(), Duration::from_millis(500));
        assert_eq!(sup.record_failure(), Duration::from_millis(500));
    }

    #[test]
    fn audio_supervisor_next_retry_at_uses_clock() {
        let start = Instant::now();
        let mut sup = AudioSupervisor::new(fake_clock(start));
        assert!(sup.next_retry_at().is_none());
        let delay = sup.record_failure();
        assert_eq!(delay, Duration::from_millis(500));
        assert_eq!(
            sup.next_retry_at(),
            Some(start + Duration::from_millis(500))
        );
        assert!(sup.should_retry(start + Duration::from_millis(500)));
        assert!(!sup.should_retry(start));
    }

    #[test]
    fn resample_constant_stays_flat() {
        let input = vec![0.25_f32; 100];
        let out = resample(&input, 44100, 48000);
        assert_eq!(out.len(), 109);
        for value in out {
            assert!((value - 0.25).abs() < 0.0001, "value {value}");
        }
    }
}
