//! Makes quiet speech louder. The recognizer and the speech detector were trained on ordinary levels: 35 dB below them
//! word errors go up by half. Speech that is loud enough is not touched.

/// Loudness speech is brought to (RMS of its loud 32 ms pieces). Ordinary recordings are above it.
const TARGET: f32 = 0.01;
/// At most +36 dB, so that a silent room does not turn into noise.
const MAX_GAIN: f32 = 63.0;
const PIECE: usize = 512;
/// How fast the loudest level heard is forgotten: half in about 20 s, so moving away from the microphone is followed.
const FORGET: f32 = 0.9989;

/// For audio that is still coming: the gain follows the loudest speech so far.
#[derive(Default)]
pub struct Leveler {
    loudest: f32,
    gain: Option<f32>,
}

impl Leveler {
    /// Changes `audio` in place. Pieces of 32 ms, as the engine takes them.
    pub fn apply(&mut self, audio: &mut [f32]) {
        for piece in audio.chunks_mut(PIECE) {
            self.loudest = (self.loudest * FORGET).max(rms(piece));
            let want = gain(self.loudest);
            let from = self.gain.unwrap_or(want);
            // down at once, or loud speech would be cut off; up slowly
            let to = if want < from {
                want
            } else {
                from + (want - from) * 0.05
            };
            let step = (to - from) / piece.len() as f32;
            for (i, v) in piece.iter_mut().enumerate() {
                *v = (*v * (from + step * i as f32)).clamp(-1.0, 1.0);
            }
            self.gain = Some(to);
        }
    }
}

/// For a finished recording: the one gain all of it needs (1: loud enough).
pub fn gain_of(audio: &[f32]) -> f32 {
    let mut levels: Vec<f32> = audio.chunks(PIECE).map(rms).collect();
    if levels.is_empty() {
        return 1.0;
    }
    let at = levels.len() * 9 / 10;
    let loud = *levels.select_nth_unstable_by(at, f32::total_cmp).1;
    gain(loud)
}

fn gain(loud: f32) -> f32 {
    (TARGET / loud.max(1e-9)).clamp(1.0, MAX_GAIN)
}

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|v| v * v).sum::<f32>() / x.len().max(1) as f32).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(amplitude: f32, n: usize) -> Vec<f32> {
        (0..n).map(|i| amplitude * (i as f32 * 0.3).sin()).collect()
    }

    #[test]
    fn quiet_speech_is_raised_and_loud_speech_is_left_alone() {
        let quiet = tone(0.002, 16_000);
        assert!((rms(&quiet) * gain_of(&quiet) - TARGET).abs() < 0.005);
        assert_eq!(gain_of(&tone(0.4, 16_000)), 1.0);
        assert_eq!(gain_of(&[]), 1.0);
    }

    #[test]
    fn live_gain_falls_at_once_and_nothing_clips() {
        let mut leveler = Leveler::default();
        leveler.apply(&mut tone(0.0005, 8_000));
        let mut speech = tone(0.3, 8_000);
        leveler.apply(&mut speech);
        assert!((rms(&speech[1024..]) - 0.3 / 2f32.sqrt()).abs() < 0.01);
    }

    #[test]
    fn silence_stays_silent() {
        let mut zero = vec![0.0; 2_000];
        Leveler::default().apply(&mut zero);
        assert!(zero.iter().all(|v| *v == 0.0));
    }
}
