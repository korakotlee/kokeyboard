//! Pure 4-voice mixer (design §3.4, Q9). No audio device, no OS calls.

use std::sync::Arc;

/// Maximum number of voices that can play at the same time.
pub const MAX_VOICES: usize = 4;

struct Voice {
    id: u64,
    buffer: Arc<[f32]>,
    position: usize,
}

/// Fixed pool of up to [`MAX_VOICES`] voices. A new voice replaces the oldest
/// voice when all slots are full.
#[derive(Default)]
pub struct VoicePool {
    voices: [Option<Voice>; MAX_VOICES],
    next_id: u64,
    started: u64,
    dropped: u64,
}

impl VoicePool {
    pub fn new() -> Self {
        VoicePool {
            voices: [None, None, None, None],
            next_id: 0,
            started: 0,
            dropped: 0,
        }
    }

    /// Start a voice for `buffer` and return its id. Drops the oldest voice
    /// when all slots are full.
    pub fn start(&mut self, buffer: Arc<[f32]>) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        self.started += 1;
        let voice = Voice {
            id,
            buffer,
            position: 0,
        };
        if let Some(slot) = self.voices.iter_mut().find(|slot| slot.is_none()) {
            *slot = Some(voice);
            return id;
        }
        let oldest = self
            .voices
            .iter()
            .enumerate()
            .filter_map(|(index, slot)| slot.as_ref().map(|active| (index, active.id)))
            .min_by_key(|(_, id)| *id)
            .map(|(index, _)| index);
        if let Some(index) = oldest {
            self.voices[index] = Some(voice);
            self.dropped += 1;
        }
        id
    }

    /// Number of active voices.
    pub fn active(&self) -> usize {
        self.voices.iter().filter(|slot| slot.is_some()).count()
    }

    /// Ids of the active voices, in slot order.
    pub fn active_ids(&self) -> Vec<u64> {
        self.voices
            .iter()
            .filter_map(|slot| slot.as_ref().map(|voice| voice.id))
            .collect()
    }

    /// Total number of voices started.
    pub fn started(&self) -> u64 {
        self.started
    }

    /// Total number of voices dropped because the pool was full.
    pub fn dropped(&self) -> u64 {
        self.dropped
    }

    /// Produce one mixed frame and advance every active voice. A voice is
    /// freed when it reaches the end of its buffer.
    pub fn next_frame(&mut self, volume: f32, muted: bool) -> f32 {
        let mut sum = 0.0_f32;
        for slot in self.voices.iter_mut() {
            let Some(voice) = slot else { continue };
            if let Some(value) = voice.buffer.get(voice.position) {
                sum += *value;
            }
            voice.position += 1;
            if voice.position >= voice.buffer.len() {
                *slot = None;
            }
        }
        if muted || volume <= 0.0 {
            0.0
        } else {
            (sum * volume).clamp(-1.0, 1.0)
        }
    }

    /// Mix into every slot of `out`.
    pub fn mix_into(&mut self, out: &mut [f32], volume: f32, muted: bool) {
        for frame in out.iter_mut() {
            *frame = self.next_frame(volume, muted);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    fn buf(values: &[f32]) -> Arc<[f32]> {
        Arc::from(values.to_vec())
    }

    #[test]
    fn starting_one_to_four_voices_keeps_all_with_no_drops() {
        for count in 1..=4 {
            let mut pool = VoicePool::new();
            for _ in 0..count {
                pool.start(buf(&[0.1]));
            }
            assert_eq!(pool.active(), count, "count {count}");
            assert_eq!(pool.dropped(), 0, "count {count}");
            assert_eq!(pool.started(), count as u64, "count {count}");
        }
    }

    #[test]
    fn fifth_voice_drops_oldest() {
        let mut pool = VoicePool::new();
        let ids: Vec<u64> = (0..4).map(|_| pool.start(buf(&[0.1]))).collect();
        pool.start(buf(&[0.1]));
        assert_eq!(pool.active(), 4);
        assert_eq!(pool.dropped(), 1);
        assert_eq!(pool.started(), 5);
        let active = pool.active_ids();
        assert_eq!(active.len(), 4);
        assert!(!active.contains(&ids[0]), "oldest id must be gone");
        for id in &ids[1..] {
            assert!(active.contains(id), "voice {id} must stay active");
        }
    }

    #[test]
    fn finished_voice_is_freed_and_does_not_count_toward_limit() {
        let mut pool = VoicePool::new();
        let ids: Vec<u64> = (0..4).map(|_| pool.start(buf(&[0.5]))).collect();
        // One frame: all voices (length 1) finish.
        let _ = pool.next_frame(1.0, false);
        assert_eq!(pool.active(), 0, "finished voices must be freed");
        let new_id = pool.start(buf(&[0.5]));
        assert_eq!(pool.active(), 1);
        assert_eq!(pool.dropped(), 0);
        assert!(new_id > ids[3]);
    }

    #[test]
    fn mix_into_with_no_voices_writes_zeros() {
        let mut pool = VoicePool::new();
        let mut out = [1.0_f32; 8];
        pool.mix_into(&mut out, 1.0, false);
        assert_eq!(out, [0.0_f32; 8]);
    }

    #[test]
    fn overlapping_voices_sum_and_clamp() {
        let mut pool = VoicePool::new();
        for _ in 0..4 {
            pool.start(buf(&[0.8, 0.8]));
        }
        let mut out = [0.0_f32; 2];
        pool.mix_into(&mut out, 1.0, false);
        assert_eq!(out, [1.0, 1.0]);

        let mut pool = VoicePool::new();
        pool.start(buf(&[0.2, 0.2]));
        pool.start(buf(&[0.3, 0.3]));
        let mut out = [0.0_f32; 2];
        pool.mix_into(&mut out, 1.0, false);
        assert!((out[0] - 0.5).abs() < 1e-6);
        assert!((out[1] - 0.5).abs() < 1e-6);
    }

    #[test]
    fn negative_sum_clamps_to_minus_one() {
        let mut pool = VoicePool::new();
        for _ in 0..4 {
            pool.start(buf(&[-0.8]));
        }
        let mut out = [0.0_f32; 1];
        pool.mix_into(&mut out, 1.0, false);
        assert_eq!(out, [-1.0]);
    }

    #[test]
    fn volume_scales_the_sound() {
        for (volume, expected) in [(0.0, 0.0), (0.5, 0.25), (1.0, 0.5)] {
            let mut pool = VoicePool::new();
            pool.start(buf(&[0.5]));
            let mut out = [1.0_f32; 1];
            pool.mix_into(&mut out, volume, false);
            assert!(
                (out[0] - expected).abs() < 1e-6,
                "volume {volume}: got {}, want {expected}",
                out[0]
            );
        }
    }

    #[test]
    fn mute_is_silent_but_voices_still_advance() {
        let mut pool = VoicePool::new();
        pool.start(buf(&[0.6, 0.7, 0.8]));
        let mut out = [1.0_f32; 2];
        pool.mix_into(&mut out, 1.0, true);
        assert_eq!(out, [0.0, 0.0]);
        assert_eq!(pool.active(), 1, "voice still active mid-sample");
        // Unmute: the third sample is next, no stale burst from the start.
        let mut out = [0.0_f32; 1];
        pool.mix_into(&mut out, 1.0, false);
        assert!((out[0] - 0.8).abs() < 1e-6, "got {}", out[0]);
        let _ = pool.next_frame(1.0, false);
        assert_eq!(pool.active(), 0);
    }
}
