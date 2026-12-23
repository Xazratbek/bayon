//! What the keyboard and the mouse mean for dictation. The chosen key alone is ours; with any other key it is a normal
//! shortcut. The same rules as `TriggerLogic` of the macOS app.

use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

/// The key that starts dictation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Key {
    #[default]
    RightCtrl,
    RightAlt,
    F9,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Trigger {
    /// Speak while it is held.
    #[default]
    #[serde(rename = "bosib")]
    Hold,
    /// Press and let go, speak, press again.
    #[serde(rename = "bosib-qoyib")]
    Tap,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Down,
    Up,
    /// The key has been down for `HOLD`.
    Held,
    OtherKey,
    Escape,
    Click,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    None,
    Start,
    Stop,
    Cancel,
    /// The user went on by hand while words were being typed: end, and touch the field no more.
    Interrupt,
}

/// Shorter presses do not start dictation.
pub const HOLD: Duration = Duration::from_millis(120);
/// A longer press is not a tap.
const LONGEST_TAP: Duration = Duration::from_millis(500);

#[derive(Default)]
pub struct Logic {
    pub trigger: Trigger,
    /// The words are being typed into a field: the user's own keys and clicks have to end it.
    pub types_live: bool,
    /// When the key went down, None when it is up or was used with something else.
    down: Option<Instant>,
}

impl Logic {
    /// When `Event::Held` is due.
    pub fn held_at(&self, recording: bool) -> Option<Instant> {
        self.down
            .filter(|_| self.trigger == Trigger::Hold && !recording)
            .map(|d| d + HOLD)
    }

    pub fn handle(&mut self, event: Event, at: Instant, recording: bool) -> Action {
        let hold = self.trigger == Trigger::Hold;
        match event {
            Event::Down => {
                self.down = Some(at);
                Action::None
            }
            Event::Held if hold && self.down.is_some() && !recording => Action::Start,
            Event::Held => Action::None,
            Event::Up => {
                let began = self.down.take();
                match (hold, recording) {
                    (true, true) => Action::Stop,
                    (true, false) => Action::None,
                    (false, _) if began.is_none_or(|b| at - b > LONGEST_TAP) => Action::None,
                    (false, true) => Action::Stop,
                    (false, false) => Action::Start,
                }
            }
            Event::OtherKey => {
                self.down = None;
                match (recording, hold) {
                    (false, _) => Action::None,
                    (true, true) => Action::Cancel,
                    (true, false) if self.types_live => Action::Interrupt,
                    (true, false) => Action::None,
                }
            }
            Event::Escape => {
                self.down = None;
                if recording {
                    Action::Cancel
                } else {
                    Action::None
                }
            }
            Event::Click if recording && self.types_live => Action::Interrupt,
            Event::Click => Action::None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(ms: u64) -> Instant {
        // one start for all the times of a test
        static START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
        *START.get_or_init(Instant::now) + Duration::from_millis(ms)
    }

    #[test]
    fn holding() {
        let mut l = Logic::default();
        assert_eq!(l.handle(Event::Down, at(0), false), Action::None);
        assert_eq!(l.held_at(false), Some(at(120)));
        assert_eq!(l.handle(Event::Held, at(120), false), Action::Start);
        assert_eq!(l.held_at(true), None);
        assert_eq!(l.handle(Event::Up, at(900), true), Action::Stop);
    }

    #[test]
    fn a_shortcut_is_not_dictation() {
        let mut l = Logic::default();
        l.handle(Event::Down, at(0), false);
        assert_eq!(l.handle(Event::OtherKey, at(50), false), Action::None);
        assert_eq!(l.held_at(false), None);
        assert_eq!(l.handle(Event::Held, at(120), false), Action::None);
        assert_eq!(l.handle(Event::OtherKey, at(300), true), Action::Cancel);
    }

    #[test]
    fn tapping() {
        let mut l = Logic {
            trigger: Trigger::Tap,
            ..Logic::default()
        };
        l.handle(Event::Down, at(0), false);
        assert_eq!(l.held_at(false), None);
        assert_eq!(l.handle(Event::Up, at(100), false), Action::Start);
        // going on in the meantime is allowed, unless words are being typed
        assert_eq!(l.handle(Event::OtherKey, at(200), true), Action::None);
        l.types_live = true;
        assert_eq!(l.handle(Event::OtherKey, at(200), true), Action::Interrupt);
        assert_eq!(l.handle(Event::Click, at(200), true), Action::Interrupt);
        assert_eq!(l.handle(Event::Escape, at(300), true), Action::Cancel);
        l.handle(Event::Down, at(400), true);
        assert_eq!(l.handle(Event::Up, at(450), true), Action::Stop);
        l.handle(Event::Down, at(1000), false);
        assert_eq!(l.handle(Event::Up, at(1900), false), Action::None);
    }
}
