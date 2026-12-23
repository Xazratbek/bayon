//! Word and character errors on a labelled speech set: `cargo run --release --example bench -- --help`.

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

#[path = "../src/wav.rs"]
#[allow(dead_code)]
mod wav;

use uzstt::alphabet::Alphabet;
use uzstt::engine::{Engine, Output, known, transcribe};
use uzstt::models::{Models, find_dir};
use uzstt::resample::Resampler;

const HELP: &str = "bench <set.tsv> <wav papkasi> [--lang uz] [--models PAPKA] [--limit N] [--jobs N] [--live] [--show]
set.tsv: FLEURS formati (2-ustun fayl nomi, 3-ustun matn). scripts/fleurs.sh yuklab beradi.
--live: diktovkadagi kabi jonli matn bilan (sekin); bo‘lmasa fayl rejimi.
--jobs: nechta yozuv bir vaqtda (4). Kechikish faqat --jobs 1 da o‘lchanadi.";

struct Clip {
    words: (usize, usize),
    chars: (usize, usize),
    secs: f64,
    finish: f64,
    diff: Option<String>,
}

fn main() -> Result<(), String> {
    let (mut paths, mut models, mut lang) = (Vec::<PathBuf>::new(), None, "uz");
    let (mut limit, mut jobs, mut live, mut show) = (usize::MAX, 4usize, false, false);
    let mut argv = std::env::args().skip(1);
    while let Some(a) = argv.next() {
        let mut value = || argv.next().ok_or(HELP);
        match a.as_str() {
            "--lang" => lang = known(&value()?).ok_or(HELP)?,
            "--models" => models = Some(PathBuf::from(value()?)),
            "--limit" => limit = value()?.parse().map_err(|_| HELP)?,
            "--jobs" => jobs = value()?.parse().map_err(|_| HELP)?,
            "--live" => live = true,
            "--show" => show = true,
            _ if a.starts_with('-') => return Err(HELP.into()),
            _ => paths.push(a.into()),
        }
    }
    let [tsv, dir] = paths.as_slice() else {
        return Err(HELP.into());
    };
    let models = Models::load(&find_dir(models)?, Some(lang))?;
    let list = std::fs::read_to_string(tsv).map_err(|e| format!("{}: {e}", tsv.display()))?;
    let list: Vec<(PathBuf, &str)> = list
        .lines()
        .filter_map(|line| {
            let mut cols = line.split('\t').skip(1);
            let path = dir.join(cols.next()?);
            Some((path, cols.next()?))
        })
        // the set lists a few recordings that are not in its archive
        .filter(|(path, _)| path.exists())
        .take(limit)
        .collect();

    let next = AtomicUsize::new(0);
    let clips = Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..jobs.max(1) {
            s.spawn(|| {
                while let Some((path, text)) = list.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let clip = measure(&models, lang, path, text, live);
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
        "{} ta yozuv, {:.0} daqiqa: so‘z xatosi {:.2}%, harf xatosi {:.2}%",
        clips.len(),
        clips.iter().map(|c| c.secs).sum::<f64>() / 60.0,
        rate(|c| c.words),
        rate(|c| c.chars)
    );
    if jobs == 1 {
        clips.sort_by(|a, b| a.finish.total_cmp(&b.finish));
        let at = |p: usize| clips[clips.len() * p / 100].finish * 1000.0;
        println!(
            "gap tugagach yakuniy matn: p50 {:.0} ms, p90 {:.0} ms",
            at(50),
            at(90)
        );
    }
    Ok(())
}

fn measure(
    models: &Models,
    lang: &'static str,
    path: &Path,
    text: &str,
    live: bool,
) -> Result<Clip, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let (samples, rate) = wav::read(&bytes)?;
    let (heard, finish) = recognize(models, lang, &samples, rate, live);
    let (want, got) = (normal(text), normal(&heard));
    let (w, g): (Vec<&str>, Vec<&str>) = (want.split(' ').collect(), got.split(' ').collect());
    let (cw, cg): (Vec<char>, Vec<char>) = (want.chars().collect(), got.chars().collect());
    let errors = distance(&w, &g);
    Ok(Clip {
        words: (errors, w.len()),
        chars: (distance(&cw, &cg), cw.len()),
        secs: samples.len() as f64 / rate as f64,
        finish,
        diff: (errors > 0).then(|| {
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            format!("{name}\n  kerak:  {want}\n  chiqdi: {got}")
        }),
    })
}

/// The text the app would write, and the time from the end of the audio to that text (s).
fn recognize(
    models: &Models,
    lang: &'static str,
    samples: &[f32],
    rate: u32,
    live: bool,
) -> (String, f64) {
    let mut resampler = Resampler::new(rate, 16_000);
    if !live {
        let mut audio = resampler.push(samples);
        audio.extend(resampler.flush());
        let (t0, mut said) = (Instant::now(), Vec::new());
        let _ = transcribe(models, lang, &audio, |o| {
            if let Output::Commit(t, _, _) = o {
                said.push(t);
            }
            Ok(())
        });
        return (said.join(" "), t0.elapsed().as_secs_f64());
    }
    let mut engine = Engine::new(models, Some(lang));
    let mut out = Vec::new();
    for chunk in samples.chunks(rate as usize / 10) {
        engine.push(&resampler.push(chunk), &mut out);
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
    (said.join(" "), finish)
}

/// Lower case, everyday letters, one kind of apostrophe, no punctuation.
fn normal(text: &str) -> String {
    let text = Alphabet::Old.write(text).to_lowercase();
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
