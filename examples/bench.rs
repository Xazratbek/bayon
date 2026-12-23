//! Word and character errors on a labelled speech set: `cargo run --release --example bench -- --help`.

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

#[path = "../src/wav.rs"]
#[allow(dead_code)]
mod wav;

use bayon::alphabet::Alphabet;
use bayon::dictionary::Dictionary;
use bayon::engine::{Engine, Output, known, transcribe};
use bayon::models::{Models, find_dir};
use bayon::resample::Resampler;

const HELP: &str = "bench <set.tsv> <wav papkasi> [--lang uz] [--models PAPKA] [--limit N] [--jobs N] [--live] [--repeat N] [--cut] [--gain dB] [--noise dB] [--noise-file WAV] [--words FAYL] [--score] [--mix] [--show]
set.tsv: FLEURS formati (2-ustun fayl nomi, 3-ustun matn). scripts/fleurs.sh yuklab beradi.
--live: diktovkadagi kabi jonli matn bilan (sekin); bo‘lmasa fayl rejimi.
--repeat: har yozuvni N marta o‘lchab, eng tez vaqtini oladi.
--cut: yozuv gap tugagan joyda uziladi (tugma darhol qo‘yib yuborilgandek).
--gain dB, --noise dB: ovozni pasaytirish, nutqdan shuncha dB past oq shovqin qo‘shish.
--noise-file: oq shovqin o‘rniga shu yozuv (kafe, ko‘cha) qo‘shiladi, --noise bilan birga.
--words: har qatorda bitta atama, ular afzal ko‘riladi.
--mix: hamma modellar bilan: boshqa tildagi bo‘laklar ham taniladi (ilovadagi kabi).
--score: tanimaydi, set.tsv ning 4-ustunidagi tayyor matnni (boshqa dastur natijasi) baholaydi.
--jobs: nechta yozuv bir vaqtda (4). Kechikish faqat --jobs 1 da o‘lchanadi.";

/// What is done to a recording before it is recognized.
#[derive(Clone, Default)]
struct Sound {
    /// End it where the speech ends: the key is let go at once.
    cut: bool,
    /// dB.
    gain: f32,
    /// White noise this many dB under the speech.
    noise: Option<f32>,
    /// A recording of real noise instead of white noise, 16 kHz; each clip gets another piece of it.
    real: Vec<f32>,
}

impl Sound {
    /// The changed recording and where its speech begins (s).
    fn apply(&self, models: &Models, mut x: Vec<f32>, rate: u32, clip: usize) -> (Vec<f32>, f64) {
        let mut state = tinyasr::VadState::new();
        let heard: Vec<bool> = Resampler::new(rate, 16_000)
            .push(&x)
            .chunks_exact(512)
            .map(|c| models.vad.chunk(&mut state, c) > 0.5)
            .collect();
        let secs = |chunk: usize| chunk as f64 * 512.0 / 16_000.0;
        let onset = secs(heard.iter().position(|v| *v).unwrap_or(0));
        if let (true, Some(last)) = (self.cut, heard.iter().rposition(|v| *v)) {
            x.truncate((secs(last + 1) * rate as f64) as usize);
        }
        let power = x.iter().map(|v| v * v).sum::<f32>() / x.len().max(1) as f32;
        let gain = 10f32.powf(self.gain / 20.0);
        let hiss = self
            .noise
            .map_or(0.0, |db| (3.0 * power).sqrt() * 10f32.powf(-db / 20.0));
        if let (Some(db), false) = (self.noise, self.real.is_empty()) {
            let from = clip * 7919 * 160 % self.real.len();
            let piece: Vec<f32> = self
                .real
                .iter()
                .cycle()
                .skip(from)
                .take(x.len())
                .copied()
                .collect();
            let loud = piece.iter().map(|v| v * v).sum::<f32>() / piece.len().max(1) as f32;
            let scale = (power / loud.max(1e-12)).sqrt() * 10f32.powf(-db / 20.0);
            for (v, n) in x.iter_mut().zip(piece) {
                *v = (*v + n * scale) * gain;
            }
            return (x, onset);
        }
        let mut seed = 1u32;
        for v in &mut x {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            *v = (*v + hiss * (seed as f32 / u32::MAX as f32 * 2.0 - 1.0)) * gain;
        }
        (x, onset)
    }
}

struct Clip {
    words: (usize, usize),
    /// The same with da, ku, mi and the like written together with the word before: both ways are in use.
    joined: (usize, usize),
    chars: (usize, usize),
    secs: f64,
    /// Time spent recognizing, and the part of it after the audio ended (s).
    work: f64,
    finish: f64,
    /// From the first speech to the first text shown, in audio time (s).
    first: Option<f64>,
    diff: Option<String>,
}

fn main() -> Result<(), String> {
    let (mut paths, mut models, mut lang) = (Vec::<PathBuf>::new(), None, "uz");
    let (mut limit, mut jobs, mut live, mut show) = (usize::MAX, 4usize, false, false);
    let (mut score, mut mix) = (false, false);
    let mut repeat = 1usize;
    let mut sound = Sound::default();
    let mut words = Dictionary::default();
    let mut argv = std::env::args().skip(1);
    while let Some(a) = argv.next() {
        let mut value = || argv.next().ok_or(HELP);
        match a.as_str() {
            "--lang" => lang = known(&value()?).ok_or(HELP)?,
            "--models" => models = Some(PathBuf::from(value()?)),
            "--limit" => limit = value()?.parse().map_err(|_| HELP)?,
            "--jobs" => jobs = value()?.parse().map_err(|_| HELP)?,
            "--repeat" => repeat = value()?.parse().map_err(|_| HELP)?,
            "--cut" => sound.cut = true,
            "--gain" => sound.gain = value()?.parse().map_err(|_| HELP)?,
            "--noise" => sound.noise = Some(value()?.parse().map_err(|_| HELP)?),
            "--noise-file" => {
                let (x, rate) = wav::read(&std::fs::read(value()?).map_err(|e| e.to_string())?)?;
                let mut r = Resampler::new(rate, 16_000);
                sound.real = r.push(&x);
            }
            "--words" => {
                let list = std::fs::read_to_string(value()?).map_err(|e| e.to_string())?;
                words = Dictionary::from_lines(&list);
            }
            "--live" => live = true,
            "--score" => score = true,
            "--mix" => mix = true,
            "--show" => show = true,
            _ if a.starts_with('-') => return Err(HELP.into()),
            _ => paths.push(a.into()),
        }
    }
    let [tsv, dir] = paths.as_slice() else {
        return Err(HELP.into());
    };
    let models = Models::load(&find_dir(models)?, (!mix).then_some(lang))?;
    let list = std::fs::read_to_string(tsv).map_err(|e| format!("{}: {e}", tsv.display()))?;
    let list: Vec<(PathBuf, &str, Option<&str>)> = list
        .lines()
        .filter_map(|line| {
            let mut cols = line.split('\t').skip(1);
            let path = dir.join(cols.next()?);
            Some((path, cols.next()?, score.then(|| cols.next().unwrap_or(""))))
        })
        // the set lists a few recordings that are not in its archive
        .filter(|(path, ..)| path.exists())
        .take(limit)
        .collect();

    let next = AtomicUsize::new(0);
    let clips = Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..jobs.max(1) {
            s.spawn(|| {
                loop {
                    let at = next.fetch_add(1, Ordering::Relaxed);
                    let Some((path, text, ready)) = list.get(at) else {
                        break;
                    };
                    // other programs only ever make a run slower: the fastest of several is the true time
                    let clip = (0..repeat.max(1))
                        .map(|_| match ready {
                            Some(heard) => compare(path, text, heard),
                            None => measure(&models, lang, path, text, live, (&sound, at), &words),
                        })
                        .reduce(|a, b| {
                            let (mut a, b) = (a?, b?);
                            a.work = a.work.min(b.work);
                            a.finish = a.finish.min(b.finish);
                            Ok(a)
                        })
                        .unwrap();
                    clips.lock().unwrap().push(clip);
                }
            });
        }
    });
    let mut clips = clips
        .into_inner()
        .unwrap()
        .into_iter()
        .collect::<Result<Vec<Clip>, String>>()?;
    if clips.is_empty() {
        return Err("birorta ham fayl topilmadi".into());
    }
    if show {
        clips
            .iter()
            .filter_map(|c| c.diff.as_ref())
            .for_each(|d| println!("{d}"));
    }
    let rate = |of: fn(&Clip) -> (usize, usize)| {
        let (errors, total) = clips
            .iter()
            .map(of)
            .fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1));
        100.0 * errors as f64 / total.max(1) as f64
    };
    println!(
        "{} ta yozuv, {:.0} daqiqa: so‘z xatosi {:.2}% (da, ku, mi qo‘shib yozilsa {:.2}%), harf xatosi {:.2}%",
        clips.len(),
        clips.iter().map(|c| c.secs).sum::<f64>() / 60.0,
        rate(|c| c.words),
        rate(|c| c.joined),
        rate(|c| c.chars)
    );
    if jobs == 1 {
        let audio: f64 = clips.iter().map(|c| c.secs).sum();
        let work: f64 = clips.iter().map(|c| c.work).sum();
        println!("tezlik: ovozdan {:.1} marta tez", audio / work);
        clips.sort_by(|a, b| a.finish.total_cmp(&b.finish));
        let at = |p: usize| clips[clips.len() * p / 100].finish * 1000.0;
        println!(
            "gap tugagach yakuniy matn: p50 {:.0} ms, p90 {:.0} ms",
            at(50),
            at(90)
        );
        let mut first: Vec<f64> = clips.iter().filter_map(|c| c.first).collect();
        first.sort_by(f64::total_cmp);
        if let Some(p50) = first.get(first.len() / 2) {
            println!("gap boshidan birinchi matngacha: p50 {p50:.2} s");
        }
    }
    Ok(())
}

fn measure(
    models: &Models,
    lang: &'static str,
    path: &Path,
    text: &str,
    live: bool,
    (sound, at): (&Sound, usize),
    words: &Dictionary,
) -> Result<Clip, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let (samples, rate) = wav::read(&bytes)?;
    let (samples, onset) = sound.apply(models, samples, rate, at);
    let (heard, work, finish, first) = recognize(models, lang, &samples, rate, live, words);
    Ok(Clip {
        secs: samples.len() as f64 / rate as f64,
        work,
        finish,
        first: first.map(|f| f - onset),
        ..compare(path, text, &heard)?
    })
}

/// The errors of `heard`, without any times.
fn compare(path: &Path, text: &str, heard: &str) -> Result<Clip, String> {
    let (want, got) = (normal(text), normal(heard));
    let (w, g): (Vec<&str>, Vec<&str>) = (want.split(' ').collect(), got.split(' ').collect());
    let (cw, cg): (Vec<char>, Vec<char>) = (want.chars().collect(), got.chars().collect());
    let errors = distance(&w, &g);
    let (jw, jg) = (joined(&w), joined(&g));
    Ok(Clip {
        words: (errors, w.len()),
        joined: (distance(&jw, &jg), jw.len()),
        chars: (distance(&cw, &cg), cw.len()),
        secs: 0.0,
        work: 0.0,
        finish: 0.0,
        first: None,
        diff: (errors > 0).then(|| {
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            format!("{name}\n  kerak:  {want}\n  chiqdi: {got}")
        }),
    })
}

/// The text the app would write, the time it took, the part of it after the end of the audio, and how much audio was
/// heard before the first text (s).
fn recognize(
    models: &Models,
    lang: &'static str,
    samples: &[f32],
    rate: u32,
    live: bool,
    words: &Dictionary,
) -> (String, f64, f64, Option<f64>) {
    let mut resampler = Resampler::new(rate, 16_000);
    if !live {
        let mut audio = resampler.push(samples);
        audio.extend(resampler.flush());
        let (t0, mut said) = (Instant::now(), Vec::new());
        let _ = transcribe(models, lang, &audio, words, |o| {
            if let Output::Commit(t, _, _) = o {
                said.push(t);
            }
            Ok(())
        });
        let secs = t0.elapsed().as_secs_f64();
        return (said.join(" "), secs, secs, None);
    }
    let mut engine = Engine::new(models, Some(lang)).with_words(words);
    let mut out = Vec::new();
    let (begun, mut first) = (Instant::now(), None);
    for (i, chunk) in samples.chunks(rate as usize / 10).enumerate() {
        engine.push(&resampler.push(chunk), &mut out);
        if first.is_none()
            && out
                .iter()
                .any(|o| matches!(o, Output::Partial(t) if !t.trim().is_empty()))
        {
            first = Some((i + 1) as f64 / 10.0);
        }
    }
    engine.push(&resampler.flush(), &mut out);
    let t0 = Instant::now();
    engine.finish(&mut out);
    let finish = t0.elapsed().as_secs_f64();
    let said: Vec<String> = out
        .into_iter()
        .filter_map(|o| match o {
            Output::Commit(t, _, _) => Some(t),
            _ => None,
        })
        .collect();
    (said.join(" "), begun.elapsed().as_secs_f64(), finish, first)
}

/// `words` with the particles joined to the word before them.
fn joined(words: &[&str]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for w in words {
        match out.last_mut() {
            Some(last) if matches!(*w, "da" | "ku" | "chi" | "mi" | "yu" | "ya" | "ta") => {
                last.push_str(w)
            }
            _ => out.push(w.to_string()),
        }
    }
    out
}

/// Lower case, everyday letters, one kind of apostrophe, no punctuation.
fn normal(text: &str) -> String {
    // the reference has sh already: no mark between s and h
    let text = Alphabet::Old
        .write(text)
        .to_lowercase()
        .replace("s'h", "sh");
    let mut s = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '\'' | '‘' | '’' | 'ʻ' | 'ʼ' | '`' | '´' => s.push('\''),
            c if c.is_alphanumeric() => s.push(c),
            _ => s.push(' '),
        }
    }
    s.split_whitespace()
        .map(|w| w.trim_matches('\''))
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Levenshtein distance.
fn distance<T: PartialEq>(a: &[T], b: &[T]) -> usize {
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.iter().enumerate() {
        let mut diagonal = row[0];
        row[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let up = row[j + 1];
            row[j + 1] = (diagonal + usize::from(x != y)).min(up + 1).min(row[j] + 1);
            diagonal = up;
        }
    }
    row[b.len()]
}
