//! Offline terminal speech-to-text.
//! Silero VAD cuts utterances, TinyLID detects the language, TinyASR transcribes.

mod cli;
mod mic;
mod serve;
mod wav;

use uzstt::{alphabet::Alphabet, dictionary::Dictionary, engine, models, resample};

use std::fs::File;
use std::io::{self, IsTerminal, Write};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::time::Duration;

use engine::{Engine, Output, transcribe};
use resample::Resampler;

const SR: u32 = 16_000;

fn main() {
    if let Err(e) = run() {
        eprintln!("xato: {e}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let args = cli::parse(std::env::args().skip(1))?;
    if args.help {
        println!("{}", cli::HELP);
        return Ok(());
    }
    if args.list_devices {
        for name in mic::list()? {
            println!("{name}");
        }
        return Ok(());
    }

    // fail on a bad input or output file before the slow model load
    let recording = match &args.file {
        Some(path) => {
            let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
            Some(wav::read(&bytes)?)
        }
        None => None,
    };
    let log = match &args.output {
        Some(path) => Some(
            File::options()
                .create(true)
                .append(true)
                .open(path)
                .map_err(|e| format!("{}: {e}", path.display()))?,
        ),
        None => None,
    };

    let dictionary = match &args.dictionary {
        Some(path) => Dictionary::from_lines(
            &std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?,
        ),
        None => Dictionary::default(),
    };

    let dir = models::find_dir(args.models)?;
    eprintln!("modellar: {} — yuklanmoqda…", dir.display());
    let models = models::Models::load(&dir, args.lang)?;
    if let Some(lang) = args.lang {
        eprintln!("til qotirilgan: {lang}");
    }

    if let Some(port) = args.serve {
        return serve::run(&models, args.lang, port, args.alphabet, &dictionary);
    }

    let mut engine = Engine::new(&models, args.lang).with_words(&dictionary);
    let mut printer = Printer {
        log,
        timestamps: args.timestamps,
        alphabet: args.alphabet,
        lang: args.lang,
        live: io::stderr().is_terminal(),
    };
    let mut out = Vec::new();

    if let Some((samples, rate)) = recording {
        let mut resampler = Resampler::new(rate, SR);
        if let Some(lang) = args.lang {
            let mut audio = resampler.push(&samples);
            audio.extend(resampler.flush());
            return transcribe(&models, lang, &audio, &dictionary, |o| {
                printer.print(&mut vec![o])
            });
        }
        // the language is picked for every utterance
        for chunk in samples.chunks(rate as usize / 10) {
            engine.push(&resampler.push(chunk), &mut out);
            printer.print(&mut out)?;
        }
        engine.push(&resampler.flush(), &mut out);
    } else {
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        ctrlc::set_handler(move || flag.store(true, Ordering::SeqCst))
            .map_err(|e| e.to_string())?;

        let (tx, rx) = mpsc::channel();
        let mic = mic::start(args.device.as_deref(), tx)?;
        eprintln!("mic: {}  {} Hz", mic.name, mic.rate);
        eprintln!("gapiring. Ctrl+C — chiqish.\n");

        let mut resampler = Resampler::new(mic.rate, SR);
        while !stop.load(Ordering::SeqCst) {
            match rx.recv_timeout(Duration::from_millis(80)) {
                Ok(mic::Input::Audio(audio)) => {
                    engine.push(&resampler.push(&audio), &mut out);
                    printer.print(&mut out)?;
                }
                Ok(mic::Input::Error(e)) => {
                    // keep what was already said, then report
                    engine.finish(&mut out);
                    printer.print(&mut out)?;
                    return Err(format!("mic: {e}"));
                }
                Err(mpsc::RecvTimeoutError::Timeout) => {}
                Err(e) => return Err(e.to_string()),
            }
        }
        engine.push(&resampler.flush(), &mut out);
    }

    engine.finish(&mut out);
    printer.print(&mut out)
}

struct Printer {
    log: Option<File>,
    timestamps: bool,
    alphabet: Alphabet,
    /// Language of the utterance being printed.
    lang: Option<&'static str>,
    /// stderr is a terminal: show the words as they come.
    live: bool,
}

impl Printer {
    fn print(&mut self, out: &mut Vec<Output>) -> Result<(), String> {
        for o in out.drain(..) {
            match o {
                Output::Language(lang, candidates) => {
                    self.clear();
                    self.lang = Some(lang);
                    if candidates.is_empty() {
                        continue;
                    }
                    let list: Vec<String> = candidates
                        .iter()
                        .map(|(c, p)| format!("{c} {:.0}%", p * 100.0))
                        .collect();
                    eprintln!("til: {lang}  ({})", list.join(", "));
                }
                Output::Partial(text) => {
                    if self.live && !text.trim().is_empty() {
                        let text = self.alphabet.write_in(self.lang, &text);
                        let width = std::env::var("COLUMNS")
                            .ok()
                            .and_then(|c| c.parse().ok())
                            .unwrap_or(80usize);
                        eprint!(
                            "\r\x1b[K\x1b[2m{}\x1b[0m",
                            last_chars(&text, width - width.min(1))
                        );
                        let _ = io::stderr().flush();
                    }
                }
                Output::Words(_) => {}
                Output::Commit(text, start, end) => {
                    self.clear();
                    let text = self.alphabet.write_in(self.lang, &text);
                    let line = if self.timestamps {
                        format!("[{} – {}] {text}", clock(start), clock(end))
                    } else {
                        text
                    };
                    let mut stdout = io::stdout();
                    writeln!(stdout, "{line}")
                        .and_then(|()| stdout.flush())
                        .map_err(|e| format!("stdout: {e}"))?;
                    if let Some(log) = &mut self.log {
                        writeln!(log, "{line}").map_err(|e| format!("chiqish fayli: {e}"))?;
                    }
                }
            }
        }
        Ok(())
    }

    /// Erase the partial line.
    fn clear(&self) {
        if self.live {
            eprint!("\r\x1b[K");
        }
    }
}

/// The end of `text` that fits in one terminal line (a wrapped line can not be redrawn).
fn last_chars(text: &str, n: usize) -> &str {
    match text.char_indices().rev().nth(n.saturating_sub(1)) {
        Some((i, _)) if n > 0 => &text[i..],
        _ => text,
    }
}

fn clock(secs: f32) -> String {
    let tenths = (secs.max(0.0) * 10.0).round() as u64;
    format!(
        "{:02}:{:02}.{}",
        tenths / 600,
        tenths / 10 % 60,
        tenths % 10
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formatting() {
        assert_eq!(clock(75.25), "01:15.3");
        assert_eq!(last_chars("salom dunyo", 5), "dunyo");
        assert_eq!(last_chars("ўзбек", 3), "бек");
        assert_eq!(last_chars("ab", 10), "ab");
    }
}
