//! Cuts the audio into utterances from per-chunk speech probabilities.

use std::collections::VecDeque;

/// Silero's chunk: 32 ms at 16 kHz.
pub const CHUNK: usize = 512;

const ON: f32 = 0.5;
const OFF: f32 = 0.35;
/// Audio kept before the speech onset (~0.32 s).
const PRE_ROLL: usize = 10;
/// Voiced chunks in a row that start an utterance.
const ONSET: usize = 2;
/// Silence that ends an utterance the model says is finished (~0.7 s).
const SILENCE_DONE: usize = 22;
/// Silence that ends any utterance (~2 s).
const SILENCE_MAX: usize = 62;
/// Hard limit of one utterance (~60 s).
const LENGTH_MAX: usize = 1875;

#[derive(Debug, PartialEq)]
pub enum Step {
    Idle,
    /// A new utterance; the audio includes the pre-roll.
    Start(Vec<f32>),
    Audio,
    /// The current chunk is the utterance's last one.
    End,
}

#[derive(Default)]
pub struct Segmenter {
    pre: VecDeque<Vec<f32>>,
    run: usize,
    speaking: bool,
    voiced_now: bool,
    silent: usize,
    length: usize,
    voiced: usize,
    done: bool,
}

impl Segmenter {
    pub fn push(&mut self, chunk: &[f32], p: f32) -> Step {
        self.voiced_now = p > ON || (self.voiced_now && p > OFF);
        if !self.speaking {
            self.pre.push_back(chunk.to_vec());
            if self.pre.len() > PRE_ROLL {
                self.pre.pop_front();
            }
            self.run = if self.voiced_now { self.run + 1 } else { 0 };
            if self.run < ONSET {
                return Step::Idle;
            }
            self.speaking = true;
            self.silent = 0;
            self.done = false;
            self.voiced = self.run;
            self.length = self.pre.len();
            return Step::Start(self.pre.drain(..).flatten().collect());
        }
        self.length += 1;
        if self.voiced_now {
            self.voiced += 1;
            self.silent = 0;
            self.done = false;
        } else {
            self.silent += 1;
        }
        let limit = if self.done { SILENCE_DONE } else { SILENCE_MAX };
        if self.silent >= limit || self.length >= LENGTH_MAX {
            self.speaking = false;
            self.voiced_now = false;
            self.run = 0;
            return Step::End;
        }
        Step::Audio
    }

    /// The end-of-turn head's verdict at the latest pause.
    pub fn set_done(&mut self, done: bool) {
        self.done = done;
    }

    /// Speech heard in the current (or just ended) utterance, in seconds.
    pub fn voiced_secs(&self) -> f32 {
        (self.voiced * CHUNK) as f32 / 16_000.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn feed(s: &mut Segmenter, p: f32, n: usize) -> Vec<Step> {
        (0..n).map(|_| s.push(&[0.0; CHUNK], p)).collect()
    }

    #[test]
    fn long_silence_stays_idle_and_bounded() {
        let mut s = Segmenter::default();
        assert!(feed(&mut s, 0.0, 10_000).iter().all(|x| *x == Step::Idle));
        assert_eq!(s.pre.len(), PRE_ROLL);
    }

    #[test]
    fn start_carries_pre_roll_and_single_click_is_ignored() {
        let mut s = Segmenter::default();
        feed(&mut s, 0.0, 50);
        assert_eq!(feed(&mut s, 0.9, 1), vec![Step::Idle]);
        assert_eq!(feed(&mut s, 0.0, 1), vec![Step::Idle]);
        feed(&mut s, 0.9, 1);
        match s.push(&[0.0; CHUNK], 0.9) {
            Step::Start(a) => assert_eq!(a.len(), PRE_ROLL * CHUNK),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn short_word_ends_after_silence() {
        let mut s = Segmenter::default();
        feed(&mut s, 0.9, 5);
        let steps = feed(&mut s, 0.0, SILENCE_MAX);
        assert_eq!(steps.last(), Some(&Step::End));
        assert_eq!(steps.iter().filter(|x| **x == Step::End).count(), 1);
    }

    #[test]
    fn finished_turn_ends_sooner() {
        let mut s = Segmenter::default();
        feed(&mut s, 0.9, 20);
        feed(&mut s, 0.0, 8);
        s.set_done(true);
        let steps = feed(&mut s, 0.0, SILENCE_DONE - 8);
        assert_eq!(steps.last(), Some(&Step::End));
    }

    #[test]
    fn endless_speech_is_cut() {
        let mut s = Segmenter::default();
        assert!(feed(&mut s, 0.9, LENGTH_MAX + 1).contains(&Step::End));
    }
}
