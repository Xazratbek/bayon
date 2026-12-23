//! Two languages in one utterance. A recognizer knows only its own languages: it leaves out an English phrase between
//! Uzbek words, or spells a Russian one with Uzbek letters. So the language ID listens along, and the phrases that are in
//! another language are recognized again by the recognizer that knows it. Single foreign words stay as they are: Uzbek
//! speech is full of them, and the Uzbek recognizer writes them well.

use crate::engine::{LANGS, known};
use crate::models::{Models, script};
use tinyasr::Word;

/// The language ID hears this much at once, every `HOP` (samples).
const WINDOW: usize = 32_000;
const HOP: usize = 16_000;
/// A phrase is in another language where the languages that are not the speaker's have this much probability together, and
/// at least once this much.
const FOREIGN: f32 = 0.45;
const SURE: f32 = 0.7;
/// The border of a phrase is put into the quietest place this near to where the language changes (s).
const AROUND: f32 = 0.6;
/// Silence before the phrase: the recognizer can miss a first word that has none.
const LEAD: usize = 4_800;

#[derive(Clone, Copy, Debug)]
struct Guess {
    /// The most probable other language and the probability of all of them.
    lang: &'static str,
    foreign: f32,
    own: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Span {
    start: f32,
    end: f32,
    lang: &'static str,
}

pub struct Mixer<'m> {
    models: &'m Models,
    lang: &'static str,
    heard: Vec<f32>,
    /// One for each `HOP`.
    guesses: Vec<Guess>,
    closed: bool,
    /// Up to here everything has been given out (s).
    done: f32,
    /// Words inside a foreign phrase that is still being spoken.
    held: Vec<Word>,
}

impl<'m> Mixer<'m> {
    /// None unless all the models are loaded.
    pub fn new(models: &'m Models, lang: &'static str) -> Option<Mixer<'m>> {
        models.has(None).then(|| Mixer {
            models,
            lang,
            heard: Vec::new(),
            guesses: Vec::new(),
            closed: false,
            done: 0.0,
            held: Vec::new(),
        })
    }

    /// The same audio as the recognizer gets.
    pub fn push(&mut self, audio: &[f32]) {
        self.heard.extend_from_slice(audio);
        while self.guesses.len() * HOP + WINDOW <= self.heard.len() {
            self.guess();
        }
    }

    /// The audio is over.
    pub fn close(&mut self) {
        // what is left is worth a guess when it is most of a window
        if self.guesses.len() * HOP + WINDOW * 3 / 4 <= self.heard.len() {
            self.guess();
        }
        self.closed = true;
    }

    fn guess(&mut self) {
        let Some(lid) = &self.models.lid else { return };
        let from = self.guesses.len() * HOP;
        let audio = &self.heard[from..self.heard.len().min(from + WINDOW)];
        let probs = lid.predict(audio, tinyasr::lid::Mode::Fast);
        let mut guess = Guess {
            lang: self.lang,
            foreign: 0.0,
            own: 0.0,
        };
        // the most probable comes first
        for (code, p) in lid.top(&lid.restrict(&probs, LANGS), LANGS.len() + 1) {
            let Some(lang) = known(code) else { continue };
            if same(lang, self.lang) {
                guess.own += p;
            } else {
                if guess.foreign == 0.0 {
                    guess.lang = lang;
                }
                guess.foreign += p;
            }
        }
        self.guesses.push(guess);
    }

    /// The recognizer's new final words, and with them the phrases in other languages: groups in the order they were said.
    /// After `close`, an empty list gives out the rest.
    pub fn words(&mut self, new: Vec<Word>) -> Vec<(&'static str, Vec<Word>)> {
        let last = self.closed && new.is_empty();
        let mut words = std::mem::take(&mut self.held);
        words.extend(new);
        let length = self.heard.len() as f32 / 16_000.0;
        let to = match words.last() {
            Some(w) if !last => w.end,
            _ => length,
        };
        let mut out = Vec::new();
        for span in spans(&self.guesses, length, self.closed) {
            if span.end <= self.done + 0.5 || span.start >= to {
                continue;
            }
            let start = self.border(span.start).max(self.done);
            let own = take_before(&mut words, start);
            if !last && span.end > to {
                // still being spoken: everything from here on waits
                push(&mut out, self.lang, own);
                self.done = start;
                self.held = words;
                return out;
            }
            let end = self.border(span.end).max(start);
            let inside = take_before(&mut words, end);
            push(&mut out, self.lang, own);
            let phrase = self.recognize(start, end, span.lang);
            if phrase.is_empty() {
                push(&mut out, self.lang, inside);
            } else {
                push(&mut out, span.lang, phrase);
            }
            self.done = end;
        }
        push(&mut out, self.lang, words);
        self.done = self.done.max(to);
        out
    }

    /// The quietest place near `at`.
    fn border(&self, at: f32) -> f32 {
        const STEP: usize = 800;
        const QUIET: usize = 4;
        let samples = |s: f32| ((s.max(0.0) * 16_000.0) as usize).min(self.heard.len());
        let (from, to) = (samples(at - AROUND), samples(at + AROUND));
        // the ends of the audio are borders already
        if from == 0 || to == self.heard.len() {
            return if from == 0 { 0.0 } else { to as f32 / 16_000.0 };
        }
        let levels: Vec<f32> = self.heard[from..to]
            .chunks(STEP)
            .map(|c| c.iter().map(|v| v * v).sum())
            .collect();
        let quietest = levels
            .windows(QUIET)
            .map(|w| w.iter().sum::<f32>())
            .enumerate()
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map_or(0, |(i, _)| i);
        (from + (quietest + QUIET / 2) * STEP) as f32 / 16_000.0
    }

    fn recognize(&self, start: f32, end: f32, lang: &'static str) -> Vec<Word> {
        let range = (start * 16_000.0) as usize..((end * 16_000.0) as usize).min(self.heard.len());
        let asr = self.models.asr(lang);
        let code = script(&asr.langs(), lang);
        let mut pieces = tinyasr::Transcription::new(asr, &[code], tinyasr::DEFAULT_BEAM);
        pieces.push(&[0.0; LEAD]);
        pieces.push(&self.heard[range]);
        pieces.finish();
        let offset = start - LEAD as f32 / 16_000.0;
        pieces
            .flatten()
            .map(|w| Word {
                start: (w.start + offset).max(start),
                end: (w.end + offset).max(start),
                ..w
            })
            .collect()
    }
}

/// Russian and Ukrainian are too near to each other for guesses of two seconds.
fn same(a: &str, b: &str) -> bool {
    a == b || matches!((a, b), ("ru", "uk") | ("uk", "ru"))
}

fn push(out: &mut Vec<(&'static str, Vec<Word>)>, lang: &'static str, words: Vec<Word>) {
    if !words.is_empty() {
        out.push((lang, words));
    }
}

/// The words whose middle is before `at`, taken out of `words`.
fn take_before(words: &mut Vec<Word>, at: f32) -> Vec<Word> {
    let n = words.partition_point(|w| (w.start + w.end) / 2.0 < at);
    words.drain(..n).collect()
}

/// Where the guesses say another language, for `length` seconds of audio.
fn spans(guesses: &[Guess], length: f32, closed: bool) -> Vec<Span> {
    let hop = HOP as f32 / 16_000.0;
    let mut out = Vec::new();
    let mut i = 0;
    while i < guesses.len() {
        if guesses[i].foreign < FOREIGN {
            i += 1;
            continue;
        }
        let from = i;
        // one unsure guess does not end a phrase
        while i + 1 < guesses.len()
            && (guesses[i + 1].foreign >= FOREIGN
                || (guesses[i + 1].own < 0.3
                    && guesses.get(i + 2).is_some_and(|g| g.foreign >= FOREIGN)))
        {
            i += 1;
        }
        let run = &guesses[from..=i];
        i += 1;
        let best = run
            .iter()
            .max_by(|a, b| a.foreign.total_cmp(&b.foreign))
            .expect("not empty");
        if best.foreign < SURE || (run.len() < 2 && guesses.len() > 1) {
            continue;
        }
        // the guess before still heard the first language, so the change is near the beginning of the first window
        let start = if from == 0 {
            0.0
        } else {
            from as f32 * hop + 0.2
        };
        let end = if i == guesses.len() && closed {
            length
        } else {
            (i - 1) as f32 * hop + WINDOW as f32 / 16_000.0 - 0.2
        };
        out.push(Span {
            start,
            end,
            lang: best.lang,
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn guesses(foreign: &[f32]) -> Vec<Guess> {
        foreign
            .iter()
            .map(|&foreign| Guess {
                lang: "en",
                foreign,
                own: 0.9 - foreign,
            })
            .collect()
    }

    #[test]
    fn a_phrase_in_the_middle() {
        let s = spans(&guesses(&[0.0, 0.1, 0.8, 0.7, 0.9, 0.2, 0.0]), 8.0, true);
        assert_eq!(s.len(), 1);
        assert!((s[0].start - 2.2).abs() < 0.01 && (s[0].end - 5.8).abs() < 0.01);
    }

    #[test]
    fn one_guess_or_unsure_ones_change_nothing() {
        assert!(spans(&guesses(&[0.0, 0.9, 0.0, 0.0]), 5.0, true).is_empty());
        assert!(spans(&guesses(&[0.0, 0.5, 0.6, 0.0]), 5.0, true).is_empty());
        assert!(spans(&[], 1.0, true).is_empty());
    }

    #[test]
    fn all_of_it_and_up_to_the_end() {
        let s = spans(&guesses(&[0.9, 0.9, 0.9]), 4.4, true);
        assert_eq!((s[0].start, s[0].end), (0.0, 4.4));
        // a short recording has one guess
        assert_eq!(spans(&guesses(&[0.9]), 1.8, true).len(), 1);
        // while the phrase goes on its end is not known
        assert!(spans(&guesses(&[0.0, 0.9, 0.9]), 6.0, false)[0].end < 4.0);
    }

    #[test]
    fn words_belong_to_the_side_their_middle_is_on() {
        let word = |start, end| Word {
            text: "x".into(),
            start,
            end,
            join: false,
        };
        let mut words = vec![word(0.0, 0.5), word(0.6, 1.4), word(1.5, 2.0)];
        assert_eq!(take_before(&mut words, 1.1).len(), 2);
        assert_eq!(words.len(), 1);
    }
}
