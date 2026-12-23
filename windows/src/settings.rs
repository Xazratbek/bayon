//! The user's choices, in `%APPDATA%\Bayon\settings.json`.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::trigger::{Key, Trigger};

/// Where the text goes. The names are the ones of the macOS app.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Delivery {
    /// Into the field at the end.
    #[default]
    Oxirida,
    /// Into the field while speaking.
    Jonli,
    /// Into a box first.
    Tasdiq,
    /// To the clipboard only.
    Bufer,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub key: Key,
    pub trigger: Trigger,
    pub delivery: Delivery,
    /// "uz", "en", "ru", "uk", or "auto".
    pub language: String,
    /// "eski", "yangi" or "kirill".
    pub alphabet: String,
    pub live_text: bool,
    pub sound: bool,
    /// Names and terms, one a line.
    pub words: String,
    pub check_updates: bool,
    /// The settings were shown once: how to dictate has been read.
    pub welcomed: bool,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            key: Key::default(),
            trigger: Trigger::default(),
            delivery: Delivery::default(),
            language: "uz".into(),
            alphabet: "eski".into(),
            live_text: true,
            sound: true,
            words: String::new(),
            check_updates: true,
            welcomed: false,
        }
    }
}

/// `%APPDATA%\Bayon`, or `BAYON_HOME` (checks).
pub fn folder() -> PathBuf {
    std::env::var_os("BAYON_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("APPDATA").map(|d| PathBuf::from(d).join("Bayon")))
        .unwrap_or_else(|| std::env::temp_dir().join("Bayon"))
}

impl Settings {
    /// A missing or broken file gives the defaults, an unknown setting is ignored.
    pub fn load() -> Settings {
        std::fs::read_to_string(folder().join("settings.json"))
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        let dir = folder();
        let text = serde_json::to_string_pretty(self).expect("plain data");
        // whole or not at all
        let part = dir.join("settings.json.part");
        let saved = std::fs::create_dir_all(&dir)
            .and_then(|()| std::fs::write(&part, text))
            .and_then(|()| std::fs::rename(&part, dir.join("settings.json")));
        if let Err(e) = saved {
            crate::log(&format!("settings: {e}"));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_and_new_files() {
        let s: Settings =
            serde_json::from_str(r#"{"delivery":"jonli","trigger":"bosib-qoyib","new":1}"#)
                .unwrap();
        assert_eq!(s.delivery, Delivery::Jonli);
        assert_eq!(s.trigger, Trigger::Tap);
        assert_eq!(s.key, Key::RightCtrl);
        assert_eq!(s.language, "uz");
        let text = serde_json::to_string(&s).unwrap();
        assert_eq!(serde_json::from_str::<Settings>(&text).unwrap(), s);
    }
}
