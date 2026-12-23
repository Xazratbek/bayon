//! The thread that dictates: it owns the models and the microphone, decides what the keys mean, and puts the text where
//! the user wants it. The windows only show what it says.

use std::path::Path;
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::time::{Duration, Instant};

use bayon::alphabet::Alphabet;
use bayon::capi::Handle;
use bayon::dictionary::Dictionary;
use bayon::engine::known;
use bayon::models::Models;
use bayon::resample::Resampler;

use crate::edit::change;
use crate::mic;
use crate::platform as os;
use crate::settings::{Delivery, Settings};
use crate::trigger::{Action, Event, Key, Logic};

pub enum Msg {
    Key(Event, Instant),
    Settings(Settings),
    /// The stop button.
    Stop,
    /// The box: put the text in, or throw it away.
    Accept(String),
    Drop,
}

/// What the overlay shows.
#[derive(Debug, Clone, PartialEq)]
pub enum Show {
    /// The models are there, or not.
    Ready(Result<(), String>),
    Recording,
    Level(f32),
    Text(String),
    Finishing,
    /// The text is where it belongs; a word when something needs saying.
    Done(Option<&'static str>),
    Problem(String),
    /// The text waits for the user's yes.
    Review(String),
    Hidden,
}

/// How often the microphone is read and the running text is shown.
const TICK: Duration = Duration::from_millis(30);
/// Speech that was still on its way when the key was let go.
const TAIL: Duration = Duration::from_millis(120);
const NO_MIC: &str = "Mikrofon ochilmadi. Sozlamalar → Maxfiylik → Mikrofon bo‘limini tekshiring";

struct Recording {
    mic: mic::Source,
    resampler: Resampler,
    /// The window in front when it began: the words belong there.
    window: isize,
    /// What the box already had.
    before: String,
    /// Live: what has been typed into the field, None once it is not ours any more.
    typed: Option<String>,
    shown: String,
}

struct Dictation<F: Fn(Show)> {
    show: F,
    settings: Settings,
    models: &'static Models,
    handle: Handle,
    logic: Logic,
    recording: Option<Recording>,
    /// The text in the box that waits, and the window it is for.
    review: Option<(String, isize)>,
}

/// Runs until the sender is gone.
pub fn run(models: &Path, settings: Settings, messages: Receiver<Msg>, show: impl Fn(Show)) {
    let models = match Models::load(models, None) {
        // they live as long as the app
        Ok(m) => &*Box::leak(Box::new(m)),
        Err(e) => {
            crate::log(&format!("models: {e}"));
            return show(Show::Ready(Err(e)));
        }
    };
    show(Show::Ready(Ok(())));
    let mut d = Dictation {
        show,
        handle: Handle::new(models, None),
        settings: Settings::default(),
        models,
        logic: Logic::default(),
        recording: None,
        review: None,
    };
    d.apply(settings);
    loop {
        let now = Instant::now();
        let held = d.logic.held_at(d.recording.is_some());
        let wait = match (&d.recording, held) {
            (Some(_), _) => TICK,
            (None, Some(at)) => at.saturating_duration_since(now),
            (None, None) => Duration::from_secs(3600),
        };
        match messages.recv_timeout(wait) {
            Ok(m) => d.message(m),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
        if held.is_some_and(|at| at <= Instant::now()) {
            d.key(Event::Held, Instant::now());
        }
        d.listen();
    }
}

impl<F: Fn(Show)> Dictation<F> {
    fn message(&mut self, m: Msg) {
        match m {
            Msg::Key(e, at) => self.key(e, at),
            Msg::Settings(s) => self.apply(s),
            Msg::Stop => self.stop(),
            Msg::Accept(text) => {
                if let Some((_, window)) = self.review.take() {
                    (self.show)(Show::Hidden);
                    os::bring_back(window);
                    os::type_text(0, text.trim());
                }
            }
            Msg::Drop => {
                if let Some((_, window)) = self.review.take() {
                    (self.show)(Show::Hidden);
                    os::bring_back(window);
                }
            }
        }
    }

    fn apply(&mut self, s: Settings) {
        if s.language != self.settings.language {
            self.handle = Handle::new(self.models, known(&s.language));
        } else if self.recording.is_none() && s.language == Settings::default().language {
            // the first time: the handle made at the start hears every language
            self.handle = Handle::new(self.models, known(&s.language));
        }
        self.logic.trigger = s.trigger;
        os::listen_for(s.key);
        self.settings = s;
    }

    fn key(&mut self, event: Event, at: Instant) {
        if event == Event::Down && self.settings.key == Key::RightAlt {
            // Alt alone would open the menu of the window in front
            os::hide_alt();
        }
        self.logic.types_live = self.recording.as_ref().is_some_and(|r| r.typed.is_some())
            && self.settings.delivery == Delivery::Jonli;
        match self.logic.handle(event, at, self.recording.is_some()) {
            Action::None => {}
            Action::Start => self.start(),
            Action::Stop => self.stop(),
            Action::Cancel => self.cancel(),
            Action::Interrupt => {
                if let Some(r) = self.recording.as_mut() {
                    r.typed = None;
                }
                self.stop();
            }
        }
    }

    fn start(&mut self) {
        // speaking again while the box waits goes on after what is in it
        let (before, window) = self.review.take().unwrap_or_default();
        let window = if window == 0 { os::front() } else { window };
        let mic = match mic::Source::open() {
            Ok(m) => m,
            Err(e) => {
                crate::log(&format!("mic: {e}"));
                return (self.show)(Show::Problem(NO_MIC.into()));
            }
        };
        let alphabet = Alphabet::named(&self.settings.alphabet).unwrap_or_default();
        self.handle
            .write_with(Dictionary::from_lines(&self.settings.words), alphabet);
        self.handle.begin();
        // Ctrl or Alt that is held would turn what we type into shortcuts
        os::set_recording(true);
        os::let_go(self.settings.key);
        (self.show)(Show::Recording);
        if self.settings.sound {
            os::tick();
        }
        if !before.is_empty() {
            (self.show)(Show::Text(before.clone()));
        }
        self.recording = Some(Recording {
            resampler: Resampler::new(mic.rate(), 16_000),
            mic,
            window,
            before: if before.is_empty() {
                before
            } else {
                before + " "
            },
            typed: (self.settings.delivery == Delivery::Jonli).then(String::new),
            shown: String::new(),
        });
    }

    /// Everything the microphone has heard since the last time.
    fn listen(&mut self) {
        let Some(r) = self.recording.as_mut() else {
            return;
        };
        let heard = match r.mic.take() {
            Ok(a) => a,
            Err(e) => {
                crate::log(&format!("mic: {e}"));
                return self.stop();
            }
        };
        if heard.is_empty() {
            return;
        }
        let level = heard.iter().fold(0f32, |m, s| m.max(s.abs()));
        self.handle.push(&r.resampler.push(&heard));
        (self.show)(Show::Level(level));
        let text = self.handle.text();
        if text == r.shown {
            return;
        }
        Self::type_live(r, &text);
        r.shown = text;
        let words = r.typed.is_none() && self.settings.live_text;
        if words || self.settings.delivery == Delivery::Tasdiq {
            (self.show)(Show::Text(format!("{}{}", r.before, r.shown)));
        }
    }

    /// Makes what we typed read `text`, unless the user went to another window.
    fn type_live(r: &mut Recording, text: &str) {
        if os::front() != r.window {
            r.typed = None;
        }
        if let Some(typed) = r.typed.as_mut() {
            let (erase, new) = change(typed, text);
            if erase > 0 || !new.is_empty() {
                os::type_text(erase, new);
            }
            *typed = text.to_string();
        }
    }

    fn stop(&mut self) {
        let Some(mut r) = self.recording.take() else {
            return;
        };
        (self.show)(Show::Finishing);
        std::thread::sleep(TAIL);
        let mut audio = r.resampler.push(&r.mic.take().unwrap_or_default());
        audio.extend(r.resampler.flush());
        self.handle.push(&audio);
        let said = self.handle.end();
        let said = said.trim();
        let text = format!("{}{said}", r.before);
        let text = text.trim();
        let mut notice = None;
        match self.settings.delivery {
            Delivery::Tasdiq if !text.is_empty() => {
                self.review = Some((text.to_string(), r.window));
                os::set_recording(false);
                return (self.show)(Show::Review(text.to_string()));
            }
            _ if text.is_empty() => {
                os::set_recording(false);
                return (self.show)(Show::Hidden);
            }
            Delivery::Jonli => {
                Self::type_live(&mut r, said);
                if r.typed.is_none() {
                    os::copy(text);
                    notice = Some("Matn buferda: Ctrl+V");
                }
            }
            Delivery::Oxirida if os::front() == r.window => os::type_text(0, text),
            // the user is somewhere else by now
            _ => {
                os::copy(text);
                notice = Some("Matn buferda: Ctrl+V");
            }
        }
        os::set_recording(false);
        (self.show)(Show::Done(notice));
    }

    fn cancel(&mut self) {
        let Some(r) = self.recording.take() else {
            return;
        };
        self.handle.end();
        os::set_recording(false);
        let before = r.before.trim().to_string();
        if before.is_empty() {
            return (self.show)(Show::Hidden);
        }
        // the new words are thrown away, not the ones the box already had
        self.review = Some((before.clone(), r.window));
        (self.show)(Show::Review(before));
    }
}

/// A channel for `run`.
pub fn messages() -> (std::sync::mpsc::Sender<Msg>, Receiver<Msg>) {
    channel()
}
