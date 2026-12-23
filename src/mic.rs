//! Microphone capture: mono f32 at the device's own rate, sent over a channel.

use std::sync::mpsc::Sender;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, Sample, SampleFormat};

pub enum Input {
    Audio(Vec<f32>),
    Error(String),
}

pub struct Mic {
    pub name: String,
    pub rate: u32,
    _stream: cpal::Stream,
}

pub fn list() -> Result<Vec<String>, String> {
    let devices = cpal::default_host()
        .input_devices()
        .map_err(|e| e.to_string())?;
    Ok(devices.filter_map(|d| d.name().ok()).collect())
}

/// Start the default microphone, or the first one whose name contains `wanted`.
pub fn start(wanted: Option<&str>, tx: Sender<Input>) -> Result<Mic, String> {
    let host = cpal::default_host();
    let device = match wanted {
        None => host.default_input_device(),
        Some(w) => {
            let w = w.to_lowercase();
            host.input_devices()
                .map_err(|e| e.to_string())?
                .find(|d| d.name().is_ok_and(|n| n.to_lowercase().contains(&w)))
        }
    }
    .ok_or("mikrofon topilmadi (--list-devices)")?;

    let name = device.name().unwrap_or_else(|_| "?".into());
    let config = device
        .default_input_config()
        .map_err(|e| format!("mic config: {e}"))?;
    let rate = config.sample_rate().0;
    let format = config.sample_format();
    let config = config.into();
    let stream = match format {
        SampleFormat::F32 => build::<f32>(&device, &config, tx),
        SampleFormat::I16 => build::<i16>(&device, &config, tx),
        SampleFormat::I32 => build::<i32>(&device, &config, tx),
        SampleFormat::U16 => build::<u16>(&device, &config, tx),
        other => Err(format!("sample format {other:?} qo‘llanmaydi")),
    }?;
    stream.play().map_err(|e| e.to_string())?;
    Ok(Mic {
        name,
        rate,
        _stream: stream,
    })
}

fn build<T>(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    tx: Sender<Input>,
) -> Result<cpal::Stream, String>
where
    T: cpal::SizedSample,
    f32: FromSample<T>,
{
    let channels = (config.channels as usize).max(1);
    let errors = tx.clone();
    device
        .build_input_stream(
            config,
            move |data: &[T], _: &cpal::InputCallbackInfo| {
                let mono = data
                    .chunks_exact(channels)
                    .map(|f| f.iter().map(|&s| f32::from_sample(s)).sum::<f32>() / channels as f32)
                    .collect();
                let _ = tx.send(Input::Audio(mono));
            },
            move |e: cpal::StreamError| {
                let _ = errors.send(Input::Error(e.to_string()));
            },
            None,
        )
        .map_err(|e| e.to_string())
}
