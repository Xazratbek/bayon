//! What is spoken: the default microphone, or for checks a recording played at real speed (`BAYON_MIC=file.wav`).

#[path = "../../src/mic.rs"]
#[allow(dead_code)]
mod device;
#[path = "../../src/wav.rs"]
mod wav;

use std::sync::mpsc::{Receiver, channel};
use std::time::Instant;

pub enum Source {
    Microphone(device::Mic, Receiver<device::Input>),
    File {
        samples: Vec<f32>,
        rate: u32,
        taken: usize,
        began: Instant,
    },
}

impl Source {
    pub fn open() -> Result<Source, String> {
        if let Some(path) = std::env::var_os("BAYON_MIC") {
            let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
            let (samples, rate) = wav::read(&bytes)?;
            return Ok(Source::File {
                samples,
                rate,
                taken: 0,
                began: Instant::now(),
            });
        }
        let (tx, rx) = channel();
        Ok(Source::Microphone(device::start(None, tx)?, rx))
    }

    pub fn rate(&self) -> u32 {
        match self {
            Source::Microphone(m, _) => m.rate,
            Source::File { rate, .. } => *rate,
        }
    }

    /// What was heard since the last call.
    pub fn take(&mut self) -> Result<Vec<f32>, String> {
        match self {
            Source::Microphone(_, rx) => {
                let mut heard = Vec::new();
                for input in rx.try_iter() {
                    match input {
                        device::Input::Audio(a) => heard.extend(a),
                        device::Input::Error(e) => return Err(e),
                    }
                }
                Ok(heard)
            }
            Source::File {
                samples,
                rate,
                taken,
                began,
            } => {
                let due = (began.elapsed().as_secs_f64() * *rate as f64) as usize;
                let to = due.clamp(*taken, samples.len());
                let heard = samples[*taken..to].to_vec();
                *taken = to;
                Ok(heard)
            }
        }
    }
}
