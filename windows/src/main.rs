//! Bayon for Windows: speak, and the text is typed where the cursor is. Everything happens on this computer.
//!
//! For checks: `--settings [0|1|2]`, `--overlay TEXT`, `--review TEXT` show one window; `BAYON_MIC=file.wav` is heard
//! instead of the microphone, `BAYON_HOME` holds the settings and the log.
#![cfg_attr(windows, windows_subsystem = "windows")]

mod dictation;
mod edit;
mod mic;
mod platform;
mod settings;
mod trigger;

use std::cell::RefCell;
use std::io::Write;
use std::path::PathBuf;
use std::sync::mpsc::Sender;
use std::time::Duration;

use slint::{ComponentHandle, Global, SharedString, Timer};

use dictation::{Msg, Show};
use settings::{Delivery, Settings};
use trigger::{Key, Trigger};

slint::include_modules!();

const VERSION: &str = env!("CARGO_PKG_VERSION");
const LANGUAGES: [&str; 5] = ["uz", "en", "ru", "uk", "auto"];
const ALPHABETS: [&str; 3] = ["eski", "yangi", "kirill"];
const KEYS: [Key; 3] = [Key::RightCtrl, Key::RightAlt, Key::F9];
const TRIGGERS: [Trigger; 2] = [Trigger::Hold, Trigger::Tap];
const DELIVERIES: [Delivery; 4] = [
    Delivery::Oxirida,
    Delivery::Jonli,
    Delivery::Tasdiq,
    Delivery::Bufer,
];

/// One line in the log: starts and failures, never what was said.
pub fn log(line: &str) {
    let path = settings::folder().join("bayon.log");
    let old = std::fs::metadata(&path).is_ok_and(|m| m.len() > 500_000);
    let file = std::fs::File::options()
        .create(true)
        .write(true)
        .append(!old)
        .truncate(old)
        .open(path);
    if let Ok(mut f) = file {
        let _ = writeln!(f, "{line}");
    }
}

struct App {
    settings: Settings,
    window: SettingsWindow,
    tray: Tray,
    overlay: Overlay,
    messages: Sender<Msg>,
    hide: Timer,
}

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

/// On the thread of the windows.
fn with_app(f: impl FnOnce(&mut App) + Send + 'static) {
    let _ = slint::invoke_from_event_loop(move || {
        APP.with_borrow_mut(|a| a.as_mut().map(f))
            .unwrap_or_default()
    });
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let value = |flag: &str| {
        let i = args.iter().position(|a| a == flag)?;
        Some(args.get(i + 1).cloned().unwrap_or_default())
    };
    let _ = std::fs::create_dir_all(settings::folder());
    std::panic::set_hook(Box::new(|p| log(&format!("panic: {p}"))));
    let look = ["--settings", "--overlay", "--review"]
        .iter()
        .any(|f| value(f).is_some());
    if !look && !platform::only_one() {
        return;
    }
    if let Err(e) = run(look, value) {
        log(&format!("windows: {e}"));
    }
}

fn run(look: bool, value: impl Fn(&str) -> Option<String>) -> Result<(), slint::PlatformError> {
    log(&format!("start {VERSION}"));
    let (messages, inbox) = dictation::messages();
    let mut app = App {
        settings: Settings::load(),
        window: SettingsWindow::new()?,
        tray: Tray::new()?,
        overlay: Overlay::new()?,
        messages: messages.clone(),
        hide: Timer::default(),
    };
    app.connect();
    app.fill();

    if look {
        if let Some(tab) = value("--settings") {
            app.window.set_tab(tab.parse().unwrap_or(0));
            app.window.show()?;
        }
        if let Some(text) = value("--overlay") {
            app.show(Show::Recording);
            app.show(Show::Level(0.4));
            app.show(Show::Text(text));
        }
        if let Some(text) = value("--review") {
            app.show(Show::Review(text));
        }
    } else {
        let first = app.settings.clone();
        std::thread::spawn(move || {
            let models = std::env::var_os("BAYON_MODELS")
                .map(PathBuf::from)
                .unwrap_or_else(|| {
                    let exe = std::env::current_exe().unwrap_or_default();
                    exe.with_file_name("models")
                });
            dictation::run(&models, first, inbox, |s| with_app(|a| a.show(s)));
        });
        platform::watch_keys(messages);
        if !app.settings.welcomed {
            // how to dictate is on the first page
            app.settings.welcomed = true;
            app.settings.save();
            app.open_settings();
        }
        look_for_updates();
    }
    APP.set(Some(app));
    slint::run_event_loop_until_quit()
}

/// Now and then asks GitHub for the newest version, if the user lets it.
fn look_for_updates() {
    std::thread::spawn(|| {
        loop {
            if Settings::load().check_updates
                && let Some(v) = platform::newest_release()
                && newer(&v, VERSION)
            {
                with_app(move |a| Ui::get(&a.window).set_newer(v.as_str().into()));
            }
            std::thread::sleep(Duration::from_secs(24 * 3600));
        }
    });
}

/// "0.10.0" is newer than "0.9.2".
fn newer(a: &str, b: &str) -> bool {
    let parts = |v: &str| {
        v.split('.')
            .map(|p| p.parse::<u32>().unwrap_or(0))
            .collect::<Vec<_>>()
    };
    parts(a) > parts(b)
}

fn index<T: PartialEq>(all: &[T], one: T) -> i32 {
    all.iter().position(|a| *a == one).unwrap_or(0) as i32
}

fn choice<T: Copy>(all: &[T], i: i32) -> T {
    all.get(i as usize).copied().unwrap_or(all[0])
}

impl App {
    /// The settings window and the tray have each a copy of the choices.
    fn each_ui(&self, f: impl Fn(Ui)) {
        f(Ui::get(&self.window));
        f(Ui::get(&self.tray));
    }

    fn connect(&self) {
        let window = self.window.as_weak();
        Ui::get(&self.window).on_changed(move || {
            if let Some(w) = window.upgrade() {
                let s = chosen(&Ui::get(&w));
                with_app(move |a| a.change(s));
            }
        });
        let tray = self.tray.as_weak();
        Ui::get(&self.tray).on_changed(move || {
            if let Some(t) = tray.upgrade() {
                let s = chosen(&Ui::get(&t));
                with_app(move |a| a.change(s));
            }
        });
        self.each_ui(|ui| ui.on_open(|target| platform::open(&target)));
        self.tray.on_settings(|| with_app(|a| a.open_settings()));
        self.tray.on_quit(|| {
            let _ = slint::quit_event_loop();
        });
        let tell = |m: fn(SharedString) -> Msg| {
            let to = self.messages.clone();
            move |text: SharedString| {
                let _ = to.send(m(text));
            }
        };
        let (stop, drop_it) = (tell(|_| Msg::Stop), tell(|_| Msg::Drop));
        self.overlay.on_stop(move || stop(SharedString::new()));
        self.overlay.on_drop(move || drop_it(SharedString::new()));
        self.overlay.on_accept(tell(|t| Msg::Accept(t.into())));
    }

    /// The choices into the windows.
    fn fill(&self) {
        let s = &self.settings;
        self.each_ui(|ui| {
            ui.set_key(index(&KEYS, s.key));
            ui.set_trigger(index(&TRIGGERS, s.trigger));
            ui.set_delivery(index(&DELIVERIES, s.delivery));
            ui.set_language(index(&LANGUAGES, s.language.as_str()));
            ui.set_alphabet(index(&ALPHABETS, s.alphabet.as_str()));
            ui.set_live_text(s.live_text);
            ui.set_sound(s.sound);
            ui.set_check_updates(s.check_updates);
            if ui.get_words() != s.words.as_str() {
                ui.set_words(s.words.as_str().into());
            }
            ui.set_autostart(platform::starts_with_windows());
            ui.set_version(VERSION.into());
        });
    }

    fn change(&mut self, (mut s, autostart): (Settings, bool)) {
        s.welcomed = self.settings.welcomed;
        if autostart != platform::starts_with_windows() {
            platform::start_with_windows(autostart);
        }
        if s != self.settings {
            self.settings = s.clone();
            s.save();
            let _ = self.messages.send(Msg::Settings(s));
        }
        self.fill();
    }

    fn open_settings(&self) {
        let _ = self.window.show();
        platform::focus(self.window.window());
    }

    fn show(&mut self, s: Show) {
        let o = &self.overlay;
        let words = |text: &str| o.set_words(text.into());
        match s {
            Show::Ready(Ok(())) => return log("models: ready"),
            Show::Ready(Err(_)) => {
                Ui::get(&self.window)
                    .set_problem("Nutq modellari topilmadi. Bayon’ni qayta o‘rnating.".into());
                return self.open_settings();
            }
            Show::Level(l) => return o.set_level(l),
            Show::Text(text) => {
                // the end is what is being said
                let from = text.chars().count().saturating_sub(180);
                let end: String = text.chars().skip(from).collect();
                return words(&if from > 0 { format!("…{end}") } else { end });
            }
            Show::Hidden => return self.hide_after(Duration::ZERO),
            Show::Recording => {
                words("");
                o.set_level(0.0);
                o.set_label("Yozyapman".into());
            }
            Show::Finishing => o.set_label("Tayyorlanmoqda".into()),
            Show::Done(ref notice) => {
                o.set_label(notice.unwrap_or("Tayyor").into());
                self.hide_after(Duration::from_millis(if notice.is_some() {
                    1800
                } else {
                    500
                }));
            }
            Show::Problem(ref text) => {
                words(text);
                o.set_label("Bo‘lmadi".into());
                self.hide_after(Duration::from_secs(4));
            }
            Show::Review(ref text) => {
                words(text);
                o.set_label("Tekshiring".into());
            }
        }
        let review = matches!(s, Show::Review(_));
        o.set_recording(s == Show::Recording);
        o.set_thinking(s == Show::Finishing);
        o.set_review(review);
        if matches!(s, Show::Recording | Show::Review(_)) {
            self.hide.stop();
        }
        if matches!(s, Show::Recording | Show::Review(_) | Show::Problem(_)) {
            let _ = o.show();
            platform::show_overlay(o.window(), review);
            if review {
                o.invoke_edit();
            }
        }
    }

    fn hide_after(&self, time: Duration) {
        let overlay = self.overlay.as_weak();
        let hide = move || {
            if let Some(o) = overlay.upgrade() {
                platform::hide_overlay(o.window());
                let _ = o.hide();
            }
        };
        if time.is_zero() {
            self.hide.stop();
            hide();
        } else {
            self.hide.start(slint::TimerMode::SingleShot, time, hide);
        }
    }
}

/// What the user has chosen in a window, and whether Bayon starts with Windows.
fn chosen(ui: &Ui) -> (Settings, bool) {
    let s = Settings {
        key: choice(&KEYS, ui.get_key()),
        trigger: choice(&TRIGGERS, ui.get_trigger()),
        delivery: choice(&DELIVERIES, ui.get_delivery()),
        language: choice(&LANGUAGES, ui.get_language()).into(),
        alphabet: choice(&ALPHABETS, ui.get_alphabet()).into(),
        live_text: ui.get_live_text(),
        sound: ui.get_sound(),
        words: ui.get_words().into(),
        check_updates: ui.get_check_updates(),
        welcomed: true,
    };
    (s, ui.get_autostart())
}

#[cfg(test)]
mod tests {
    #[test]
    fn versions() {
        assert!(super::newer("0.10.0", "0.9.2"));
        assert!(!super::newer("0.3.0", "0.3.0"));
        assert!(!super::newer("", "0.3.0"));
    }
}
