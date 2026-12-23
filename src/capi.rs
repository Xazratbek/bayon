//! C API for the macOS app, and `Handle` itself for the Windows app. 16 kHz mono f32 in, UTF-8 text out. One handle, one
//! thread at a time.

use std::ffi::{CStr, c_char};
use std::fmt::Write as _;

use crate::alphabet::{Alphabet, recognizer_spelling};
use crate::dictionary::Dictionary;
use crate::engine::{Engine, Output, known, recognize};
use crate::models::Models;

/// One recording after another on shared models.
pub struct Handle {
    models: &'static Models,
    lang: Option<&'static str>,
    engine: Option<Engine<'static>>,
    dictionary: Dictionary,
    alphabet: Alphabet,
    /// Words of more than one language were heard in this recording.
    several: bool,
    /// Language of the utterance being recognized.
    spoken: Option<&'static str>,
    committed: String,
    partial: String,
    /// Final words not taken yet, one `start \t end \t text` per line.
    words: String,
    out: Vec<Output>,
}

// handles made by `bayon_share` use the same models from different threads
const _: () = {
    const fn shared_between_threads<T: Sync>() {}
    shared_between_threads::<Models>();
};

impl Handle {
    pub fn new(models: &'static Models, lang: Option<&'static str>) -> Handle {
        Handle {
            models,
            lang,
            engine: None,
            dictionary: Dictionary::default(),
            alphabet: Alphabet::New,
            several: false,
            spoken: lang,
            committed: String::new(),
            partial: String::new(),
            words: String::new(),
            out: Vec::new(),
        }
    }

    /// From the next recording on.
    pub fn write_with(&mut self, dictionary: Dictionary, alphabet: Alphabet) {
        self.dictionary = dictionary;
        self.alphabet = alphabet;
    }

    pub fn begin(&mut self) {
        self.committed.clear();
        self.partial.clear();
        self.words.clear();
        self.out.clear();
        self.spoken = self.lang;
        self.several = false;
        self.engine = Some(Engine::new(self.models, self.lang).with_words(&self.dictionary));
    }

    pub fn push(&mut self, audio: &[f32]) {
        if let Some(e) = self.engine.as_mut() {
            e.push(audio, &mut self.out);
        }
        self.drain();
    }

    /// Ends the recording: its final text.
    pub fn end(&mut self) -> String {
        if let Some(mut e) = self.engine.take() {
            e.finish(&mut self.out);
        }
        self.drain();
        // anything still partial after finish is kept
        let text = self.text();
        self.committed.clear();
        self.partial.clear();
        text
    }

    fn drain(&mut self) {
        for o in self.out.drain(..) {
            match o {
                Output::Words(words) => {
                    for w in words {
                        let _ = writeln!(self.words, "{:.2}\t{:.2}\t{}", w.start, w.end, w.text);
                    }
                }
                Output::Partial(t) => self.partial = self.alphabet.write_in(self.spoken, &t),
                Output::Commit(t, _, _) => {
                    if !self.committed.is_empty() {
                        self.committed.push(' ');
                    }
                    self.committed
                        .push_str(&self.alphabet.write_in(self.spoken, &t));
                    self.partial.clear();
                }
                Output::Language(lang, _) => {
                    self.several |= self.spoken.is_some_and(|s| s != lang);
                    self.spoken = Some(lang);
                }
            }
        }
    }

    /// Text so far, final and still changing.
    pub fn text(&self) -> String {
        let p = self.partial.trim();
        match (self.committed.is_empty(), p.is_empty()) {
            (_, true) => self.committed.clone(),
            (true, false) => p.to_string(),
            _ => format!("{} {p}", self.committed),
        }
    }
}

/// # Safety
/// `lang` is NULL or a valid C string.
unsafe fn language(lang: *const c_char) -> Option<&'static str> {
    if lang.is_null() {
        None
    } else {
        known(&unsafe { CStr::from_ptr(lang) }.to_string_lossy())
    }
}

/// Loads models from `dir`. `lang`: "uz", "en", "ru", "uk" or NULL/"" for automatic. Returns NULL on failure.
///
/// # Safety
/// `dir` and `lang` must be NULL or valid C strings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bayon_open(dir: *const c_char, lang: *const c_char) -> *mut Handle {
    if dir.is_null() {
        return std::ptr::null_mut();
    }
    let dir = unsafe { CStr::from_ptr(dir) }
        .to_string_lossy()
        .into_owned();
    let lang = unsafe { language(lang) };
    match Models::load(std::path::Path::new(&dir), lang) {
        // models live as long as the app
        Ok(m) => Box::into_raw(Box::new(Handle::new(Box::leak(Box::new(m)), lang))),
        Err(e) => {
            eprintln!("bayon_open: {e}");
            std::ptr::null_mut()
        }
    }
}

/// Another handle on the models of `h`, with its own language (as in `bayon_open`), for a recording at the same
/// time. Costs no memory for models. NULL when `h` was opened without the models for `lang`. Free it with
/// `bayon_close`.
///
/// # Safety
/// `h` comes from `bayon_open` or `bayon_share`, no other call on `h` runs meanwhile; `lang` is NULL or a C string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bayon_share(h: *const Handle, lang: *const c_char) -> *mut Handle {
    if h.is_null() {
        return std::ptr::null_mut();
    }
    let models = unsafe { &*h }.models;
    let lang = unsafe { language(lang) };
    if !models.has(lang) {
        return std::ptr::null_mut();
    }
    Box::into_raw(Box::new(Handle::new(models, lang)))
}

/// Frees a handle. The models stay loaded, other handles may use them.
///
/// # Safety
/// `h` is NULL or a handle that is not used any more.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bayon_close(h: *mut Handle) {
    if !h.is_null() {
        drop(unsafe { Box::from_raw(h) });
    }
}

/// The user's names and terms, one a line, for recordings begun after this. NULL or "" for none.
///
/// # Safety
/// `h` from `bayon_open` or `bayon_share`; `lines` is NULL or a valid C string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bayon_set_words(h: *mut Handle, lines: *const c_char) {
    unsafe { &mut *h }.dictionary = if lines.is_null() {
        Dictionary::default()
    } else {
        Dictionary::from_lines(&unsafe { CStr::from_ptr(lines) }.to_string_lossy())
    };
}

/// The alphabet of Uzbek text from now on: "eski" (sh ch), "yangi" (ş ç, as recognized: the default), "kirill".
///
/// # Safety
/// `h` from `bayon_open` or `bayon_share`; `name` is NULL or a valid C string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bayon_set_alphabet(h: *mut Handle, name: *const c_char) {
    if !name.is_null()
        && let Some(a) = Alphabet::named(&unsafe { CStr::from_ptr(name) }.to_string_lossy())
    {
        unsafe { &mut *h }.alphabet = a;
    }
}

/// Text of a whole recording (16 kHz mono f32) at once: many times faster than feeding it with `bayon_push`.
/// A recording begun with `bayon_begin` is not touched.
///
/// # Safety
/// `h` as above; `samples` points to `n` floats; `buf` has room for `cap` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bayon_transcribe(
    h: *mut Handle,
    samples: *const f32,
    n: usize,
    buf: *mut c_char,
    cap: usize,
) -> usize {
    let h = unsafe { &*h };
    if samples.is_null() || n == 0 {
        return write("", buf, cap);
    }
    let audio = unsafe { std::slice::from_raw_parts(samples, n) };
    let text = recognize(h.models, h.lang, audio, &h.dictionary, h.alphabet);
    write(&text, buf, cap)
}

/// The language of the last recording ("uz", …), "" when there were several or none.
///
/// # Safety
/// `h` as above; `buf` has room for `cap` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bayon_spoken(h: *mut Handle, buf: *mut c_char, cap: usize) -> usize {
    let h = unsafe { &*h };
    let lang = h.spoken.filter(|_| !h.several).unwrap_or("");
    write(lang, buf, cap)
}

/// `text` of another recognizer, in everyday spelling, with the user's names and in the chosen alphabet.
///
/// # Safety
/// `h` as above; `text` and `lang` are valid C strings; `buf` has room for `cap` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bayon_write(
    h: *mut Handle,
    text: *const c_char,
    lang: *const c_char,
    buf: *mut c_char,
    cap: usize,
) -> usize {
    let h = unsafe { &*h };
    let text = unsafe { CStr::from_ptr(text) }.to_string_lossy();
    let text = if unsafe { CStr::from_ptr(lang) } == c"uz" {
        let own = h.dictionary.correct(&recognizer_spelling(&text));
        h.alphabet.write(&own)
    } else {
        h.dictionary.correct(&text)
    };
    write(&text, buf, cap)
}

/// Starts a new recording.
///
/// # Safety
/// `h` comes from `bayon_open`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bayon_begin(h: *mut Handle) {
    unsafe { &mut *h }.begin();
}

/// Feeds `n` samples (16 kHz mono f32).
///
/// # Safety
/// `h` from `bayon_open`; `samples` points to `n` floats.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bayon_push(h: *mut Handle, samples: *const f32, n: usize) {
    let audio = unsafe { std::slice::from_raw_parts(samples, n) };
    unsafe { &mut *h }.push(audio);
}

fn write(text: &str, buf: *mut c_char, cap: usize) -> usize {
    if cap == 0 {
        return 0;
    }
    let mut n = text.len().min(cap - 1);
    while !text.is_char_boundary(n) {
        n -= 1;
    }
    unsafe {
        std::ptr::copy_nonoverlapping(text.as_ptr(), buf as *mut u8, n);
        *buf.add(n) = 0;
    }
    n
}

/// Text so far (final + still changing part) as NUL-terminated UTF-8. Returns bytes written.
///
/// # Safety
/// `buf` has room for `cap` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bayon_text(h: *mut Handle, buf: *mut c_char, cap: usize) -> usize {
    write(&unsafe { &*h }.text(), buf, cap)
}

/// Removes as many whole lines as fit in `max` bytes. A line that is longer than `max` is dropped.
fn take_lines(s: &mut String, max: usize) -> String {
    while let Some(first) = s.find('\n')
        && first + 1 > max
    {
        s.drain(..=first);
    }
    let end = s
        .match_indices('\n')
        .map(|(i, _)| i + 1)
        .take_while(|&e| e <= max)
        .last()
        .unwrap_or(0);
    s.drain(..end).collect()
}

/// Final words since the last call, one `start \t end \t text` line each (s from the beginning of the
/// recording). Call again until it returns 0. Words are kept after `bayon_end`, until `bayon_begin`.
///
/// # Safety
/// `buf` has room for `cap` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bayon_words(h: *mut Handle, buf: *mut c_char, cap: usize) -> usize {
    let lines = take_lines(&mut unsafe { &mut *h }.words, cap.saturating_sub(1));
    write(&lines, buf, cap)
}

/// Only the part of the text that may still change.
///
/// # Safety
/// `buf` has room for `cap` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bayon_partial(h: *mut Handle, buf: *mut c_char, cap: usize) -> usize {
    write(unsafe { &*h }.partial.trim(), buf, cap)
}

/// Ends the recording and writes the final text.
///
/// # Safety
/// `buf` has room for `cap` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bayon_end(h: *mut Handle, buf: *mut c_char, cap: usize) -> usize {
    write(&unsafe { &mut *h }.end(), buf, cap)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn take_lines_returns_whole_lines_and_keeps_the_rest() {
        let mut s = String::from("0.50\t0.90\treliz\n1.00\t1.40\tjuma\n");
        assert_eq!(take_lines(&mut s, 20), "0.50\t0.90\treliz\n");
        assert_eq!(s, "1.00\t1.40\tjuma\n");
        assert_eq!(take_lines(&mut s, 100), "1.00\t1.40\tjuma\n");
        assert_eq!(take_lines(&mut s, 100), "");
    }

    #[test]
    fn take_lines_drops_a_line_that_can_never_fit() {
        let mut s = String::from("a very long line\nok\n");
        assert_eq!(take_lines(&mut s, 5), "ok\n");
        assert_eq!(s, "");
    }
}
