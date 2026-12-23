//! VAD -> utterances -> language ID -> TinyASR session.

use std::collections::BTreeMap;
use std::ops::Range;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc;

use crate::alphabet::Alphabet;
use crate::dictionary::Dictionary;
use crate::level::{Leveler, gain_of};
use crate::mixed::Mixer;
use crate::models::{Models, script};
use crate::segment::{CHUNK, Segmenter, Step};

/// Languages offered to the user.
pub const LANGS: &[&str] = &["uz", "en", "ru", "uk"];

/// Speech collected before the language is identified (s).
const LID_SPEECH: f32 = 1.6;
/// Below this much speech or this probability the previous utterance's language is kept.
const LID_MIN_SPEECH: f32 = 0.8;
const LID_MIN_PROB: f32 = 0.5;
/// While somebody speaks only about this much of the newest audio is recognized again (s); the final text still comes
/// from the whole sentence.
const LIVE_WINDOW: f32 = 6.0;
/// Silence put before each utterance (0.5 s).
const LEAD: usize = 8_000;

#[derive(Debug)]
pub enum Output {
    /// The utterance's language and, unless it was forced, the language ID's candidates.
    Language(&'static str, Vec<(String, f32)>),
    Partial(String),
    /// The words of the `Commit` that follows, each with its own times.
    Words(Vec<Timed>),
    /// Final text with its start and end (s from the beginning of the input).
    Commit(String, f32, f32),
}

/// A final word with its start and end (s from the beginning of the input).
#[derive(Debug, Clone, PartialEq)]
pub struct Timed {
    pub text: String,
    pub start: f32,
    pub end: f32,
}

enum State<'m> {
    Idle,
    /// Speech heard, language not decided yet.
    Pending(Vec<f32>),
    Talk(Box<tinyasr::Session<'m>>),
}

pub struct Engine<'m> {
    models: &'m Models,
    words: Dictionary,
    forced: Option<&'static str>,
    previous: Option<&'static str>,
    segmenter: Segmenter,
    leveler: Leveler,
    vad_state: tinyasr::VadState,
    state: State<'m>,
    /// Finds the phrases of an utterance that are in another language.
    mixer: Option<Mixer<'m>>,
    rest: Vec<f32>,
    /// Samples processed so far.
    pos: usize,
    /// Start of the current utterance (s).
    offset: f32,
}

impl<'m> Engine<'m> {
    pub fn new(models: &'m Models, forced: Option<&'static str>) -> Engine<'m> {
        Engine {
            models,
            words: Dictionary::default(),
            forced,
            previous: None,
            segmenter: Segmenter::default(),
            leveler: Leveler::default(),
            vad_state: tinyasr::VadState::new(),
            state: State::Idle,
            mixer: None,
            rest: Vec::new(),
            pos: 0,
            offset: 0.0,
        }
    }

    /// The user's names and terms, put into the text where it sounds like them.
    pub fn with_words(mut self, words: &Dictionary) -> Engine<'m> {
        self.words = words.clone();
        self
    }

    /// Feed 16 kHz mono audio of any length.
    pub fn push(&mut self, audio: &[f32], out: &mut Vec<Output>) {
        self.rest.extend_from_slice(audio);
        let whole = self.rest.len() / CHUNK * CHUNK;
        let mut chunks: Vec<f32> = self.rest.drain(..whole).collect();
        self.leveler.apply(&mut chunks);
        for chunk in chunks.chunks_exact(CHUNK) {
            self.chunk(chunk, out);
        }
    }

    /// End of input: close the open utterance.
    pub fn finish(&mut self, out: &mut Vec<Output>) {
        if !self.rest.is_empty() {
            let pad = vec![0.0; CHUNK - self.rest.len()];
            self.push(&pad, out);
        }
        self.end(out);
    }

    fn chunk(&mut self, chunk: &[f32], out: &mut Vec<Output>) {
        self.pos += CHUNK;
        let p = self.models.vad.chunk(&mut self.vad_state, chunk);
        match self.segmenter.push(chunk, p) {
            Step::Idle => {}
            Step::Start(audio) => {
                self.offset = (self.pos - audio.len()) as f32 / 16_000.0;
                self.state = State::Pending(audio);
                if self.forced.is_some() {
                    self.talk(out);
                }
            }
            Step::Audio => self.audio(chunk, out),
            Step::End => {
                self.audio(chunk, out);
                self.end(out);
            }
        }
    }

    fn audio(&mut self, chunk: &[f32], out: &mut Vec<Output>) {
        match &mut self.state {
            State::Idle => {}
            State::Pending(buf) => {
                buf.extend_from_slice(chunk);
                if self.segmenter.voiced_secs() >= LID_SPEECH {
                    self.talk(out);
                }
            }
            State::Talk(session) => {
                if let Some(m) = &mut self.mixer {
                    m.push(chunk);
                }
                let events = session.push(chunk);
                self.events(events, out);
            }
        }
    }

    /// Pick the language of the pending audio and start recognizing it.
    fn talk(&mut self, out: &mut Vec<Output>) {
        // a running session must stay in place
        if !matches!(self.state, State::Pending(_)) {
            return;
        }
        let State::Pending(audio) = std::mem::replace(&mut self.state, State::Idle) else {
            return;
        };
        let (lang, candidates) = match self.forced {
            Some(lang) => (lang, Vec::new()),
            None => self.identify(&audio),
        };
        self.previous = Some(lang);
        out.push(Output::Language(lang, candidates));

        let asr = self.models.asr(lang);
        let code = script(&asr.langs(), lang);
        let options = tinyasr::Options {
            start_lang: code.into(),
            // real clock: re-decodes are paced by measured time, so partials refresh fast
            clock: Some(Box::new(clock_secs)),
            decode_rtf: 0.03,
            // the key was let go, or the segmenter heard the end: no need to ask the model whether the speaker is done
            ends_turn: true,
            live_window: LIVE_WINDOW,
            ..Default::default()
        };
        let mut session = Box::new(tinyasr::Session::new(asr, &[code], options));
        // the recognizer can miss a first word that has no silence before it
        let mut events = session.push(&[0.0; LEAD]);
        events.extend(session.push(&audio));
        self.offset -= LEAD as f32 / 16_000.0;
        self.mixer = Mixer::new(self.models, lang);
        if let Some(m) = &mut self.mixer {
            m.push(&[0.0; LEAD]);
            m.push(&audio);
        }
        self.state = State::Talk(session);
        self.events(events, out);
    }

    fn identify(&self, audio: &[f32]) -> (&'static str, Vec<(String, f32)>) {
        let Some(lid) = &self.models.lid else {
            return (self.previous.unwrap_or(LANGS[0]), Vec::new());
        };
        let probs = lid.predict(audio, tinyasr::lid::Mode::Fast);
        let top = lid.top(&lid.restrict(&probs, LANGS), LANGS.len());
        let candidates: Vec<(String, f32)> = top
            .iter()
            .filter(|(_, p)| *p > 0.02)
            .map(|(c, p)| (c.to_string(), *p))
            .collect();
        let best = top.first().and_then(|(code, p)| Some((known(code)?, *p)));
        let lang = choose(best, self.previous, self.segmenter.voiced_secs());
        (lang, candidates)
    }

    fn end(&mut self, out: &mut Vec<Output>) {
        // an utterance shorter than the language ID window is still recognized
        self.talk(out);
        if let State::Talk(mut session) = std::mem::replace(&mut self.state, State::Idle) {
            let events = session.finish();
            if let Some(m) = &mut self.mixer {
                m.close();
            }
            self.events(events, out);
            if let Some(mut m) = self.mixer.take() {
                let rest = m.words(Vec::new());
                self.commit(rest, out);
            }
        }
    }

    fn events(&mut self, events: Vec<tinyasr::Event>, out: &mut Vec<Output>) {
        for event in events {
            match event {
                tinyasr::Event::Partial { open, tail } => {
                    let mut words = open;
                    words.extend(tail);
                    out.push(Output::Partial(self.words.correct(&join(&words))));
                }
                tinyasr::Event::Commit(words) => {
                    let own = self.previous.unwrap_or(LANGS[0]);
                    let groups = match &mut self.mixer {
                        Some(m) => m.words(words),
                        None => vec![(own, words)],
                    };
                    self.commit(groups, out);
                }
                tinyasr::Event::Eou { p, .. } => self.segmenter.set_done(p > 0.5),
                // Replace comes only with a paragraph model, which is not loaded
                tinyasr::Event::Language(_) | tinyasr::Event::Replace(_) => {}
            }
        }
    }

    /// Final words, in groups of one language. The language of the utterance is set again after the others.
    fn commit(&mut self, groups: Vec<(&'static str, Vec<tinyasr::Word>)>, out: &mut Vec<Output>) {
        let own = self.previous.unwrap_or(LANGS[0]);
        for (lang, words) in groups {
            let text = self.words.correct(&join(&words));
            let (Some(first), Some(last)) = (words.first(), words.last()) else {
                continue;
            };
            if text.trim().is_empty() {
                continue;
            }
            let (start, end) = (self.offset + first.start, self.offset + last.end);
            if lang != own {
                out.push(Output::Language(lang, Vec::new()));
            }
            out.push(Output::Words(timed(&words, self.offset)));
            out.push(Output::Commit(text, start, end));
            if lang != own {
                out.push(Output::Language(own, Vec::new()));
            }
        }
    }
}

/// A finished recording (16 kHz mono) in one language: only the full-context pass, no live text, so it is much faster
/// than [`Engine`]. A long one is cut in quiet places and its parts are recognized at the same time. Calls `out` with
/// the `Commit`s in order, each as soon as everything before it is known.
pub fn transcribe(
    models: &Models,
    lang: &'static str,
    audio: &[f32],
    dictionary: &Dictionary,
    mut out: impl FnMut(Output) -> Result<(), String>,
) -> Result<(), String> {
    let gain = gain_of(audio);
    let parts = quiet_cuts(audio);
    if let [whole] = &parts[..] {
        return part(models, lang, &audio[whole.clone()], gain, |said, words| {
            say(said, lang, commit(words, dictionary, 0.0), &mut out)
        });
    }
    let next = AtomicUsize::new(0);
    // set when `out` failed: the workers stop early
    let stop = AtomicBool::new(false);
    std::thread::scope(|s| {
        let (send, receive) = mpsc::channel();
        for _ in 0..workers().min(parts.len()) {
            let (send, next, stop, parts) = (send.clone(), &next, &stop, &parts);
            s.spawn(move || {
                while !stop.load(Ordering::Relaxed) {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    let Some(range) = parts.get(i) else { break };
                    let mut said = Vec::new();
                    let _ = part(models, lang, &audio[range.clone()], gain, |lang, words| {
                        said.push((lang, words));
                        Ok(())
                    });
                    if send.send((i, said)).is_err() {
                        break;
                    }
                }
            });
        }
        drop(send);
        let (mut early, mut due) = (BTreeMap::new(), 0);
        for (i, said) in receive {
            early.insert(i, said);
            while let Some(said) = early.remove(&due) {
                let offset = parts[due].start as f32 / 16_000.0;
                for (said, words) in said {
                    let sent = say(said, lang, commit(words, dictionary, offset), &mut out);
                    if sent.is_err() {
                        stop.store(true, Ordering::Relaxed);
                        return sent;
                    }
                }
                due += 1;
            }
        }
        Ok(())
    })
}

/// The text of a finished recording (16 kHz mono) in `alphabet`; `lang` None: picked for every utterance, which is
/// slower.
pub fn recognize(
    models: &Models,
    lang: Option<&'static str>,
    audio: &[f32],
    dictionary: &Dictionary,
    alphabet: Alphabet,
) -> String {
    let mut out = Vec::new();
    if let Some(lang) = lang {
        // collecting cannot fail
        let _ = transcribe(models, lang, audio, dictionary, |o| {
            out.push(o);
            Ok(())
        });
    } else {
        let mut engine = Engine::new(models, None).with_words(dictionary);
        engine.push(audio, &mut out);
        engine.finish(&mut out);
    }
    let (mut said, mut now) = (Vec::new(), lang);
    for o in out {
        match o {
            Output::Language(lang, _) => now = Some(lang),
            Output::Commit(t, _, _) if !t.trim().is_empty() => {
                said.push(alphabet.write_in(now, t.trim()));
            }
            _ => {}
        }
    }
    said.join(" ")
}

/// How many parts of a recording at once: about the fast cores of an Apple chip.
fn workers() -> usize {
    std::thread::available_parallelism().map_or(2, |n| (n.get() * 6 / 10).clamp(1, 8))
}

fn part(
    models: &Models,
    lang: &'static str,
    audio: &[f32],
    gain: f32,
    mut out: impl FnMut(&'static str, Vec<tinyasr::Word>) -> Result<(), String>,
) -> Result<(), String> {
    let asr = models.asr(lang);
    let code = script(&asr.langs(), lang);
    let mut pieces = tinyasr::Transcription::new(asr, &[code], tinyasr::DEFAULT_BEAM);
    let mut mixer = Mixer::new(models, lang);
    let mut give = |mixer: &mut Option<Mixer>, words| match mixer {
        Some(m) => m.words(words).into_iter().try_for_each(|(l, w)| out(l, w)),
        None => out(lang, words),
    };
    // a second at a time, so that a long recording is not copied whole
    for second in audio.chunks(16_000) {
        let second: Vec<f32> = second.iter().map(|v| (v * gain).clamp(-1.0, 1.0)).collect();
        pieces.push(&second);
        if let Some(m) = &mut mixer {
            m.push(&second);
        }
        for words in pieces.by_ref() {
            give(&mut mixer, words)?;
        }
    }
    pieces.finish();
    if let Some(m) = &mut mixer {
        m.close();
    }
    for words in pieces {
        give(&mut mixer, words)?;
    }
    if mixer.is_some() {
        give(&mut mixer, Vec::new())?;
    }
    Ok(())
}

/// `text`, between two notes of its language when it is not the recording's.
fn say(
    said: &'static str,
    lang: &'static str,
    text: Output,
    out: &mut impl FnMut(Output) -> Result<(), String>,
) -> Result<(), String> {
    if said == lang {
        return out(text);
    }
    out(Output::Language(said, Vec::new()))?;
    out(text)?;
    out(Output::Language(lang, Vec::new()))
}

fn commit(words: Vec<tinyasr::Word>, dictionary: &Dictionary, offset: f32) -> Output {
    let start = words.first().map_or(0.0, |w| w.start);
    let end = words.last().map_or(0.0, |w| w.end);
    Output::Commit(
        dictionary.correct(&join(&words)),
        offset + start,
        offset + end,
    )
}

/// Parts of about a minute, cut in the middle of the quietest 0.8 s near each minute.
fn quiet_cuts(audio: &[f32]) -> Vec<Range<usize>> {
    const PART: usize = 60 * 16_000;
    const AROUND: usize = 15 * 16_000;
    const STEP: usize = 1_600;
    const QUIET: usize = 8;
    let (mut parts, mut start) = (Vec::new(), 0);
    while audio.len() - start > PART + 2 * AROUND {
        let from = start + PART - AROUND;
        let levels: Vec<f32> = audio[from..from + 2 * AROUND]
            .chunks(STEP)
            .map(|c| c.iter().map(|v| v * v).sum())
            .collect();
        let quietest = levels
            .windows(QUIET)
            .map(|w| w.iter().sum::<f32>())
            .enumerate()
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map_or(0, |(i, _)| i);
        let cut = from + (quietest + QUIET / 2) * STEP;
        parts.push(start..cut);
        start = cut;
    }
    parts.push(start..audio.len());
    parts
}

pub fn known(code: &str) -> Option<&'static str> {
    LANGS.iter().copied().find(|l| l.eq_ignore_ascii_case(code))
}

/// A short or unsure guess does not override the language spoken a moment ago.
fn choose(
    best: Option<(&'static str, f32)>,
    previous: Option<&'static str>,
    speech_secs: f32,
) -> &'static str {
    match (best, previous) {
        (Some((_, p)), Some(prev)) if p < LID_MIN_PROB || speech_secs < LID_MIN_SPEECH => prev,
        (Some((lang, _)), _) => lang,
        (None, prev) => prev.unwrap_or(LANGS[0]),
    }
}

/// Words moved to the input's clock; a piece written without a space is added to the word before it.
fn timed(words: &[tinyasr::Word], offset: f32) -> Vec<Timed> {
    let mut out: Vec<Timed> = Vec::with_capacity(words.len());
    for w in words {
        let text = w.text.trim();
        if text.is_empty() {
            continue;
        }
        let (start, end) = ((w.start + offset).max(0.0), (w.end + offset).max(0.0));
        match out.last_mut() {
            Some(last) if w.join => {
                last.text.push_str(text);
                last.end = end;
            }
            _ => out.push(Timed {
                text: text.to_string(),
                start,
                end,
            }),
        }
    }
    out
}

fn join(words: &[tinyasr::Word]) -> String {
    let mut s = String::new();
    for (i, w) in words.iter().enumerate() {
        if i > 0 && !w.join {
            s.push(' ');
        }
        s.push_str(&w.text);
    }
    s
}

fn clock_secs() -> f64 {
    use std::sync::OnceLock;
    use std::time::Instant;
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_secs_f64()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unsure_or_short_keeps_previous_language() {
        assert_eq!(choose(Some(("ru", 0.9)), Some("uz"), 1.6), "ru");
        assert_eq!(choose(Some(("ru", 0.4)), Some("uz"), 1.6), "uz");
        assert_eq!(choose(Some(("ru", 0.9)), Some("uz"), 0.3), "uz");
        assert_eq!(choose(Some(("ru", 0.4)), None, 0.3), "ru");
        assert_eq!(choose(None, None, 1.0), "uz");
    }

    #[test]
    fn long_recordings_are_cut_where_it_is_quiet() {
        let minutes = |n: usize| vec![0.1f32; n * 60 * 16_000];
        assert_eq!(quiet_cuts(&[]).len(), 1);
        assert_eq!(quiet_cuts(&minutes(1)).len(), 1);
        let mut audio = minutes(3);
        audio[55 * 16_000..56 * 16_000].fill(0.0);
        let parts = quiet_cuts(&audio);
        assert!(
            (55 * 16_000..56 * 16_000).contains(&parts[0].end),
            "{parts:?}"
        );
        // nothing lost, nothing twice
        assert!(parts.windows(2).all(|p| p[0].end == p[1].start));
        assert_eq!(parts.last().unwrap().end, audio.len());
    }

    fn word(text: &str, start: f32, end: f32, join: bool) -> tinyasr::Word {
        tinyasr::Word {
            text: text.into(),
            start,
            end,
            join,
        }
    }

    #[test]
    fn timed_words_are_shifted_and_joined_pieces_merged() {
        let words = [
            word("reliz", 0.5, 0.9, false),
            word("juma", 1.0, 1.3, false),
            word(",", 1.3, 1.4, true),
        ];
        let t = timed(&words, 10.0);
        assert_eq!(t.len(), 2);
        assert_eq!(
            (t[0].text.as_str(), t[0].start, t[0].end),
            ("reliz", 10.5, 10.9)
        );
        assert_eq!(
            (t[1].text.as_str(), t[1].start, t[1].end),
            ("juma,", 11.0, 11.4)
        );
    }

    #[test]
    fn timed_words_never_start_before_the_input_and_skip_blanks() {
        // the silence put before an utterance can push the first word below zero
        let t = timed(
            &[word("ha", 0.1, 0.4, false), word(" ", 0.4, 0.5, false)],
            -0.5,
        );
        assert_eq!(t.len(), 1);
        assert_eq!((t[0].start, t[0].end), (0.0, 0.0));
    }
}
