//! `uzstt --serve PORT`: an OpenAI-compatible transcription server on 127.0.0.1, so that apps which speak to a
//! local Whisper server (whisper.cpp clients and the like) hear Uzbek through these models.
//!
//! `POST /v1/audio/transcriptions` (multipart, field `file` = a 16-bit PCM WAV) answers `{"text": "..."}`;
//! `GET /v1/models` and `GET /` answer so that a client's probe sees the server. The models are loaded once; one
//! request at a time. Only loopback is bound: the audio never leaves this Mac.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::time::Instant;

use uzstt::alphabet::Alphabet;
use uzstt::engine::{Engine, Output, transcribe};
use uzstt::models::Models;
use uzstt::resample::Resampler;

use crate::wav;

const SR: u32 = 16_000;
/// A push-to-talk clip is seconds long; 50 MB is minutes of audio.
const MAX_BODY: usize = 50 * 1024 * 1024;

pub fn run(
    models: &Models,
    lang: Option<&'static str>,
    port: u16,
    alphabet: Alphabet,
) -> Result<(), String> {
    let listener =
        TcpListener::bind(("127.0.0.1", port)).map_err(|e| format!("127.0.0.1:{port}: {e}"))?;
    eprintln!(
        "tayyor: http://127.0.0.1:{port}/v1/audio/transcriptions (til: {})",
        lang.unwrap_or("avtomatik")
    );
    for stream in listener.incoming() {
        let Ok(stream) = stream else { continue };
        if let Err(e) = handle(stream, models, lang, alphabet) {
            eprintln!("so‘rov: {e}");
        }
    }
    Ok(())
}

fn handle(
    mut stream: TcpStream,
    models: &Models,
    lang: Option<&'static str>,
    alphabet: Alphabet,
) -> Result<(), String> {
    stream
        .set_read_timeout(Some(std::time::Duration::from_secs(30)))
        .ok();
    let mut reader = BufReader::new(stream.try_clone().map_err(|e| e.to_string())?);
    let mut first = String::new();
    reader.read_line(&mut first).map_err(|e| e.to_string())?;
    let mut parts = first.split_whitespace();
    let method = parts.next().unwrap_or("").to_string();
    let path = parts.next().unwrap_or("").to_string();

    let mut length = 0usize;
    let mut content_type = String::new();
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).map_err(|e| e.to_string())? == 0 {
            break;
        }
        let line = line.trim_end();
        if line.is_empty() {
            break;
        }
        if let Some((k, v)) = line.split_once(':') {
            match k.trim().to_ascii_lowercase().as_str() {
                "content-length" => length = v.trim().parse().unwrap_or(0),
                "content-type" => content_type = v.trim().to_string(),
                _ => {}
            }
        }
    }

    if method == "GET" {
        let body = if path.starts_with("/v1/models") {
            r#"{"object":"list","data":[{"id":"uzstt","object":"model"}]}"#
        } else {
            r#"{"status":"ok"}"#
        };
        return reply(&mut stream, 200, body);
    }
    if method != "POST" || !path.ends_with("/audio/transcriptions") {
        return reply(&mut stream, 404, r#"{"error":"not found"}"#);
    }
    if length == 0 || length > MAX_BODY {
        return reply(&mut stream, 413, r#"{"error":"body size"}"#);
    }
    let mut body = vec![0u8; length];
    reader.read_exact(&mut body).map_err(|e| e.to_string())?;

    let Some(boundary) = content_type
        .split(';')
        .find_map(|p| p.trim().strip_prefix("boundary="))
    else {
        return reply(&mut stream, 400, r#"{"error":"multipart expected"}"#);
    };
    let boundary = boundary.trim_matches('"');
    let Some(audio) = file_part(&body, boundary) else {
        return reply(&mut stream, 400, r#"{"error":"no file"}"#);
    };
    let (samples, rate) = match wav::read(audio) {
        Ok(x) => x,
        Err(e) => return reply(&mut stream, 400, &format!("{{\"error\":{}}}", json(&e))),
    };

    let t0 = Instant::now();
    let text = alphabet.write(&recognize(models, lang, &samples, rate));
    eprintln!(
        "{:.2} s audio -> {} ms",
        samples.len() as f32 / rate as f32,
        t0.elapsed().as_millis()
    );
    reply(&mut stream, 200, &format!("{{\"text\":{}}}", json(&text)))
}

/// The whole clip: every final piece of text, joined.
fn recognize(models: &Models, lang: Option<&'static str>, samples: &[f32], rate: u32) -> String {
    let mut resampler = Resampler::new(rate, SR);
    if let Some(lang) = lang {
        let mut audio = resampler.push(samples);
        audio.extend(resampler.flush());
        let mut said = Vec::new();
        let _ = transcribe(models, lang, &audio, |o| {
            if let Output::Commit(t, _, _) = o {
                said.push(t.trim().to_string());
            }
            Ok(())
        });
        return said.join(" ");
    }
    let mut engine = Engine::new(models, lang);
    let mut out = Vec::new();
    let mut said: Vec<String> = Vec::new();
    let mut take = |out: &mut Vec<Output>| {
        for o in out.drain(..) {
            if let Output::Commit(t, _, _) = o {
                let t = t.trim().to_string();
                if !t.is_empty() {
                    said.push(t);
                }
            }
        }
    };
    for chunk in samples.chunks((rate as usize / 10).max(1)) {
        engine.push(&resampler.push(chunk), &mut out);
        take(&mut out);
    }
    engine.push(&resampler.flush(), &mut out);
    engine.finish(&mut out);
    take(&mut out);
    said.join(" ")
}

/// The bytes of the multipart part named `file`.
fn file_part<'a>(body: &'a [u8], boundary: &str) -> Option<&'a [u8]> {
    let delim = format!("--{boundary}");
    let d = delim.as_bytes();
    let mut i = find(body, d, 0)?;
    loop {
        let start = i + d.len();
        let next = find(body, d, start)?;
        let part = &body[start..next];
        if let Some(h) = find(part, b"\r\n\r\n", 0) {
            let headers = String::from_utf8_lossy(&part[..h]);
            if headers.contains("name=\"file\"") {
                let mut data = &part[h + 4..];
                if data.ends_with(b"\r\n") {
                    data = &data[..data.len() - 2];
                }
                return Some(data);
            }
        }
        i = next;
    }
}

fn find(hay: &[u8], needle: &[u8], from: usize) -> Option<usize> {
    if needle.is_empty() || hay.len() < needle.len() {
        return None;
    }
    (from..=hay.len() - needle.len()).find(|&i| &hay[i..i + needle.len()] == needle)
}

fn json(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 2);
    o.push('"');
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            c if (c as u32) < 0x20 => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

fn reply(stream: &mut TcpStream, code: u16, body: &str) -> Result<(), String> {
    let status = match code {
        200 => "OK",
        400 => "Bad Request",
        404 => "Not Found",
        413 => "Payload Too Large",
        _ => "Error",
    };
    let head = format!(
        "HTTP/1.1 {code} {status}\r\nContent-Type: application/json; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    stream
        .write_all(head.as_bytes())
        .and_then(|_| stream.write_all(body.as_bytes()))
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_file_part_is_found() {
        let body = b"--XY\r\nContent-Disposition: form-data; name=\"model\"\r\n\r\nwhisper\r\n--XY\r\nContent-Disposition: form-data; name=\"file\"; filename=\"audio.wav\"\r\nContent-Type: audio/wav\r\n\r\nRIFFDATA\r\n--XY--\r\n";
        assert_eq!(file_part(body, "XY"), Some(&b"RIFFDATA"[..]));
        assert_eq!(
            file_part(b"--XY\r\nname=\"model\"\r\n\r\nx\r\n--XY--", "XY"),
            None
        );
    }

    #[test]
    fn text_is_escaped() {
        assert_eq!(json("a \"b\"\n"), "\"a \\\"b\\\"\\n\"");
    }
}
