//! Streaming windowed-sinc resampler (low-pass included, phase kept across chunks).

use std::f64::consts::PI;

/// Zero crossings of the sinc on each side of an output sample.
const ZEROS: f64 = 16.0;

pub struct Resampler {
    /// Input and output rates: positions are exact multiples of 1 / `to` input samples.
    from: usize,
    to: usize,
    cutoff: f64,
    half: usize,
    buf: Vec<f32>,
    /// Position of the next output sample in `buf`, times `to`.
    pos: usize,
}

impl Resampler {
    pub fn new(from: u32, to: u32) -> Resampler {
        let cutoff = if from > to {
            0.95 * to as f64 / from as f64
        } else {
            1.0
        };
        let half = if from == to {
            0
        } else {
            (ZEROS / cutoff).ceil() as usize
        };
        Resampler {
            from: from as usize,
            to: to as usize,
            cutoff,
            half,
            buf: vec![0.0; half],
            pos: half * to as usize,
        }
    }

    pub fn push(&mut self, input: &[f32]) -> Vec<f32> {
        if self.half == 0 {
            return input.to_vec();
        }
        self.buf.extend_from_slice(input);
        let mut out = Vec::with_capacity(input.len() * self.to / self.from + 1);
        while self.pos / self.to + self.half < self.buf.len() {
            out.push(self.sample(self.pos as f64 / self.to as f64));
            self.pos += self.from;
        }
        let keep_from = (self.pos / self.to)
            .saturating_sub(self.half)
            .min(self.buf.len());
        self.buf.drain(..keep_from);
        self.pos -= keep_from * self.to;
        out
    }

    /// The samples still held back by the filter's look-ahead.
    pub fn flush(&mut self) -> Vec<f32> {
        self.push(&vec![0.0; self.half])
    }

    fn sample(&self, t: f64) -> f32 {
        let center = t.floor() as usize;
        let lo = (center + 1).saturating_sub(self.half);
        let hi = (center + self.half).min(self.buf.len() - 1);
        let (mut sum, mut norm) = (0.0f64, 0.0f64);
        for i in lo..=hi {
            let d = i as f64 - t;
            let x = PI * self.cutoff * d;
            let sinc = if x.abs() < 1e-9 { 1.0 } else { x.sin() / x };
            let window = 0.5 + 0.5 * (PI * d / self.half as f64).cos();
            let w = sinc * window;
            sum += w * self.buf[i] as f64;
            norm += w;
        }
        if norm.abs() < 1e-9 {
            0.0
        } else {
            (sum / norm) as f32
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(hz: f64, rate: u32, n: usize) -> Vec<f32> {
        (0..n)
            .map(|i| (2.0 * PI * hz * i as f64 / rate as f64).sin() as f32)
            .collect()
    }

    fn rms(x: &[f32]) -> f32 {
        (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt()
    }

    fn all(from: u32, input: &[f32], chunk: usize) -> Vec<f32> {
        let mut r = Resampler::new(from, 16_000);
        let mut out: Vec<f32> = input.chunks(chunk).flat_map(|c| r.push(c)).collect();
        out.extend(r.flush());
        out
    }

    #[test]
    fn chunking_does_not_change_output() {
        for from in [44_100, 48_000, 22_050] {
            let x = tone(440.0, from, from as usize);
            let whole = all(from, &x, x.len());
            let parts = all(from, &x, 479);
            assert!((whole.len() as i64 - 16_000).abs() <= 2, "{}", whole.len());
            assert_eq!(whole.len(), parts.len());
            assert!(whole.iter().zip(&parts).all(|(a, b)| (a - b).abs() < 1e-4));
        }
    }

    #[test]
    fn keeps_speech_band_and_removes_aliases() {
        let pass = all(48_000, &tone(1_000.0, 48_000, 48_000), 512);
        assert!((rms(&pass[200..15_800]) - 0.707).abs() < 0.03);
        let stop = all(48_000, &tone(12_000.0, 48_000, 48_000), 512);
        assert!(rms(&stop[200..15_800]) < 0.02);
    }

    #[test]
    fn same_rate_is_identity() {
        let x = tone(300.0, 16_000, 1_000);
        assert_eq!(all(16_000, &x, 100), x);
    }
}
