//! Minimal WAV reader: PCM 16/24/32 bit and 32-bit float, mixed down to mono.

pub fn read(bytes: &[u8]) -> Result<(Vec<f32>, u32), String> {
    if bytes.len() < 12 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return Err("WAV emas (afconvert -f WAVE -d LEI16 kirish chiqish.wav)".into());
    }
    let u16le = |b: &[u8]| u16::from_le_bytes([b[0], b[1]]);
    let u32le = |b: &[u8]| u32::from_le_bytes([b[0], b[1], b[2], b[3]]);

    let mut fmt: Option<(u16, usize, u32, u16)> = None;
    let mut data: Option<&[u8]> = None;
    let mut at = 12;
    while at + 8 <= bytes.len() {
        let id = &bytes[at..at + 4];
        let len = u32le(&bytes[at + 4..]) as usize;
        let body = &bytes[at + 8..bytes.len().min(at.saturating_add(8).saturating_add(len))];
        if id == b"fmt " && body.len() >= 16 {
            let mut kind = u16le(body);
            // WAVE_FORMAT_EXTENSIBLE: the real format starts the sub-format GUID
            if kind == 0xFFFE && body.len() >= 26 {
                kind = u16le(&body[24..]);
            }
            fmt = Some((
                kind,
                u16le(&body[2..]) as usize,
                u32le(&body[4..]),
                u16le(&body[14..]),
            ));
        } else if id == b"data" {
            data = Some(body);
        }
        at = at
            .saturating_add(8)
            .saturating_add(len)
            .saturating_add(len & 1);
    }

    let (kind, channels, rate, bits) = fmt.ok_or("WAV: fmt bo‘limi yo‘q")?;
    let data = data.ok_or("WAV: data bo‘limi yo‘q")?;
    if channels == 0 || !(4_000..=384_000).contains(&rate) {
        return Err(format!(
            "WAV: noto‘g‘ri header ({channels} kanal, {rate} Hz)"
        ));
    }
    let decode: fn(&[u8]) -> f32 = match (kind, bits) {
        (1, 16) => |b| i16::from_le_bytes([b[0], b[1]]) as f32 / 32768.0,
        (1, 24) => |b| i32::from_le_bytes([0, b[0], b[1], b[2]]) as f32 / 2147483648.0,
        (1, 32) => |b| i32::from_le_bytes([b[0], b[1], b[2], b[3]]) as f32 / 2147483648.0,
        (3, 32) => |b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]),
        _ => return Err(format!("WAV: format {kind}/{bits} bit qo‘llanmaydi")),
    };
    let width = bits as usize / 8;
    let samples = data
        .chunks_exact(width * channels)
        .map(|f| f.chunks_exact(width).map(decode).sum::<f32>() / channels as f32)
        .collect();
    Ok((samples, rate))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wav(channels: u16, rate: u32, samples: &[i16]) -> Vec<u8> {
        let data: Vec<u8> = samples.iter().flat_map(|s| s.to_le_bytes()).collect();
        let mut v = b"RIFF\0\0\0\0WAVEfmt \x10\0\0\0\x01\0".to_vec();
        v.extend(channels.to_le_bytes());
        v.extend(rate.to_le_bytes());
        v.extend((rate * 2 * channels as u32).to_le_bytes());
        v.extend((2 * channels).to_le_bytes());
        v.extend(16u16.to_le_bytes());
        v.extend(b"data");
        v.extend((data.len() as u32).to_le_bytes());
        v.extend(data);
        v
    }

    #[test]
    fn stereo_pcm16_is_mixed_to_mono() {
        let (x, rate) = read(&wav(2, 8_000, &[16384, 0, -16384, -16384])).unwrap();
        assert_eq!(rate, 8_000);
        assert_eq!(x, vec![0.25, -0.5]);
    }

    #[test]
    fn rejects_garbage_and_truncation_is_safe() {
        assert!(read(b"not a wav file").is_err());
        let full = wav(1, 16_000, &[1, 2, 3]);
        for n in 0..full.len() {
            let _ = read(&full[..n]);
        }
    }
}
