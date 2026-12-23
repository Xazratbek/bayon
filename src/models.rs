//! Finds and loads the model files (`models/`, put there by `scripts/setup.sh`).

use std::path::{Path, PathBuf};

pub struct Models {
    pub vad: tinyasr::Vad,
    /// Only when the language is not forced.
    pub lid: Option<tinyasr::lid::Model>,
    slavic: Option<tinyasr::Models>,
    uzbek: Option<tinyasr::Models>,
}

impl Models {
    /// Load what `forced` needs: one recognizer, or both and the language ID.
    pub fn load(dir: &Path, forced: Option<&str>) -> Result<Models, String> {
        let vad_bytes = read(dir, "silero-vad")?;
        let threads = std::thread::available_parallelism()
            .map(|n| n.get().clamp(2, 4))
            .unwrap_or(2);
        let asr = |prefix: &str| -> Result<tinyasr::Models, String> {
            let bytes = read(dir, prefix)?;
            let mut m = tinyasr::Models::load(tinyasr::Files {
                asr: &bytes,
                vad: &vad_bytes,
            })
            .map_err(|e| format!("{prefix}: {e}"))?;
            m.set_threads(threads);
            Ok(m)
        };
        // the recognizers are the slow part, so they are read at the same time
        let (slavic, uzbek) = std::thread::scope(|s| {
            let uzbek = s.spawn(|| {
                matches!(forced, None | Some("uz"))
                    .then(|| asr("uz"))
                    .transpose()
            });
            let slavic = (forced != Some("uz")).then(|| asr("en-ru-uk")).transpose();
            let uzbek = uzbek
                .join()
                .unwrap_or_else(|_| Err("uz-: model yuklanmadi".into()));
            (slavic, uzbek)
        });
        Ok(Models {
            vad: tinyasr::Vad::from_onnx(&vad_bytes).map_err(str::to_string)?,
            lid: match forced {
                Some(_) => None,
                None => Some(
                    tinyasr::lid::Model::from_bytes(&read(dir, "tinylid")?)
                        .map_err(|e| format!("tinylid: {e}"))?,
                ),
            },
            slavic: slavic?,
            uzbek: uzbek?,
        })
    }

    /// Whether everything `forced` needs was loaded.
    pub fn has(&self, forced: Option<&str>) -> bool {
        match forced {
            None => self.lid.is_some() && self.slavic.is_some() && self.uzbek.is_some(),
            Some("uz") => self.uzbek.is_some(),
            Some(_) => self.slavic.is_some(),
        }
    }

    /// The recognizer for `lang`; `load` was given the same choice, so it is present.
    pub fn asr(&self, lang: &str) -> &tinyasr::Models {
        let m = if lang == "uz" {
            &self.uzbek
        } else {
            &self.slavic
        };
        m.as_ref()
            .expect("recognizer loaded for the chosen language")
    }
}

/// The model's own code for `lang`. The Uzbek model has one per script and no plain "uz": left to choose among them it
/// writes some sentences in Cyrillic, so Latin is asked for.
pub fn script<'a>(langs: &[&'a str], lang: &'a str) -> &'a str {
    let latin = format!("{lang}-Latn");
    let has = |code: &str| langs.iter().copied().find(|l| l.eq_ignore_ascii_case(code));
    has(lang).or_else(|| has(&latin)).unwrap_or(lang)
}

/// `explicit` or `BAYON_MODELS`, else `models` in the first of: current folder, the program's folder, the one above it, the source folder.
pub fn find_dir(explicit: Option<PathBuf>) -> Result<PathBuf, String> {
    if let Some(dir) = explicit.or_else(|| std::env::var_os("BAYON_MODELS").map(PathBuf::from)) {
        return Ok(dir);
    }
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf));
    [
        std::env::current_dir().ok(),
        exe_dir.clone(),
        exe_dir.and_then(|d| d.parent().map(Path::to_path_buf)),
        Some(PathBuf::from(env!("CARGO_MANIFEST_DIR"))),
    ]
    .into_iter()
    .flatten()
    .map(|d| d.join("models"))
    .find(|d| find(d, "silero-vad").is_some())
    .ok_or_else(|| {
        "modellar topilmadi: scripts/setup.sh ni ishga tushiring (yoki --models <papka>, BAYON_MODELS)".into()
    })
}

/// `<prefix>*.model` in `dir` (the last by name when there are several).
fn find(dir: &Path, prefix: &str) -> Option<PathBuf> {
    std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .filter(|e| {
            let name = e.file_name();
            let name = name.to_string_lossy();
            name.starts_with(prefix) && name.ends_with(".model")
        })
        .map(|e| e.path())
        .max()
}

fn read(dir: &Path, prefix: &str) -> Result<Vec<u8>, String> {
    let path = find(dir, prefix)
        .ok_or_else(|| format!("{} ichida {prefix}*.model yo‘q", dir.display()))?;
    std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uzbek_is_written_in_latin() {
        let own = ["en", "uz-Latn", "uz-Latin-Russian", "uz-Cyrl"];
        assert_eq!(script(&own, "uz"), "uz-Latn");
        assert_eq!(script(&["en", "ru", "uz"], "uz"), "uz");
        assert_eq!(script(&["en", "ru", "uk"], "ru"), "ru");
    }
}
