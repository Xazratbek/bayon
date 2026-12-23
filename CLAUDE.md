# CLAUDE.md

Offline Uzbek speech-to-text for macOS (also English, Russian, Ukrainian). One Rust engine, two front ends:

- `uzstt`: terminal CLI (microphone, WAV file, local server).
- `UzSTT.app`: menu bar app. Hold Option, speak, let go: the text is pasted where the cursor is.

User-facing strings and `README.md` are in Uzbek; code and comments in English.

## Commands

```sh
scripts/setup.sh                       # libraries (vendor/) and models (models/); neither is in git
cargo build --release                  # engine + CLI, also target/release/libuzstt.a for the app
cargo test --release                   # cargo test --release engine::tests for one module
cargo clippy --release --all-targets
(cd app && swift test -c release)      # needs libuzstt.a
app/build.sh                           # dist/UzSTT.app; --install also replaces /Applications/UzSTT.app
scripts/fleurs.sh                      # labelled speech for the benchmark (bench/data)
cargo run --release --example bench -- bench/data/dev.tsv bench/data/dev   # word and character errors
```

Look at the UI without microphone and hotkey: `dist/UzSTT.app/Contents/MacOS/UzSTT --quiet --background --settings general`
(or `permissions`), `--quiet --overlay "matn"`.

## Architecture

Audio -> `segment.rs` (Silero VAD, start and end of an utterance) -> `engine.rs` (TinyLID picks the language, then one
`tinyasr::Session` per utterance) -> `Output::{Language, Partial, Words, Commit}`.

- With automatic language no text appears for the first 1.6 s of speech (`LID_SPEECH`). A forced language streams at once;
  the app defaults to `uz`.
- `tinyasr::Options` in `engine.rs::talk` needs the real clock: without it decoding looks slow and partials lag.
- The engine takes 16 kHz mono f32; `resample.rs` converts for the CLI, `AudioCapture.swift` for the app.
- `capi.rs` and `app/Sources/CUzSTT/include/uzstt.h` are kept in sync by hand. `uzstt_open` leaks the models on purpose.
  One handle, one thread at a time; `uzstt_share` gives another handle on the same models.
- App: `Hotkey` (listen-only event tap) -> `AppState` -> `AudioCapture` -> `STT` (serial queue) -> `Inserter` (clipboard +
  Cmd-V, then the old clipboard back) and `Overlay`/`OverlayView`/`CompanionHUD`.
- The alphabet table (ş ç ö ğ -> sh ch o' g') is in `src/alphabet.rs` and `DictationCore/Alphabet.swift`: change both.

## Gotchas

- Permissions: Microphone, Accessibility (paste), Input Monitoring (hotkey). An ad hoc signature loses them on every
  build; set `UZSTT_SIGN` to a signing identity of your own.
- Never touch `AVAudioEngine.inputNode` at launch: it blocks startup.
- SwiftPM writes the deployment target as the SDK version and macOS then draws the app in the old style; `app/build.sh`
  corrects it with `vtool`.
- The Uzbek model has a language per script (`uz-Latn`, `uz-Latin-Russian`, `uz-Cyrl`) and no plain `uz`. A code the model
  does not know means "any of them", and sentences come out in Cyrillic (39% word errors instead of 9.8%):
  `models::script` picks Latin. Check `Models::langs()` before changing a model.
- Measured on FLEURS `uz_uz` dev (2026-12-23): 9.80% word errors, 2.55% character errors in file mode; on 90 of the
  recordings dictation (`--live`) got 9.07% and file mode 9.64%, so a second pass after dictation is not worth its time.
- Finished recordings in a known language go through `engine::transcribe` (no live text, several times faster); only
  dictation and automatic language use `Engine`.
- The settings use a macOS 26 API behind `#available`, so building needs Xcode 26; the app runs on macOS 14.
- Updates (Sparkle) are off until `app/release.conf` is filled in.
- Every accuracy change is measured with the `bench` example before it stays.
- Never commit models, recordings, signing keys or logs.
