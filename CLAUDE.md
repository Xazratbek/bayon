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
(or `words`, `permissions`), `--quiet --overlay "matn"`, `--quiet --review "matn"`. A whole dictation from a 16-bit WAV:
`--quiet --say x.wav -delivery jonli -alphabet kirill` types into the app in front; `--type-into com.apple.TextEdit` sends
live words to that app in the background (Accessibility path only, key presses need the app in front).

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
- Alphabets (`src/alphabet.rs`; the names `eski`, `yangi`, `kirill` are shared with `DictationCore/Alphabet.swift`) apply to
  Uzbek utterances only (`write_in`). `cyrillic.rs` works by letters plus the word list `cyrillic.tsv` (from lotin-kirill,
  our own under `# own`; keys in the recognizer's letters); a final ь is dropped before an ending. On 31,520 words of
  Cyrillic news it had not been tuned on, 0.21% came out differently (lotin-kirill itself: 0.30%).
- `level.rs` raises quiet speech to 0.01 RMS and leaves louder speech alone. `dictionary.rs` puts the user's names in by sound.
- `Trigger` (hold / tap) and `TriggerLogic` in `DictationCore` decide what Option, other keys and clicks mean; `Hotkey.swift`
  only listens. `Delivery`: at the end (paste), live (`LiveTyper`), confirm (box in `OverlayView`), clipboard.
- `LiveTyper` retypes only the changed end. Native fields: Accessibility selection + insert, checked by the cursor's place.
  Web pages (an attribute starting with `AXDOM`) and the rest: key presses posted to the process, with empty flags because
  Option is held. It stops for good at the user's own key, click or app switch, and the text then goes to the clipboard.

## Gotchas

- Permissions: Microphone, Accessibility (paste), Input Monitoring (hotkey). An ad hoc signature loses them on every
  build; set `UZSTT_SIGN` to a signing identity of your own.
- Never touch `AVAudioEngine.inputNode` at launch: it blocks startup.
- SwiftPM writes the deployment target as the SDK version and macOS then draws the app in the old style; `app/build.sh`
  corrects it with `vtool`.
- The Uzbek model has a language per script (`uz-Latn`, `uz-Latin-Russian`, `uz-Cyrl`) and no plain `uz`. A code the model
  does not know means "any of them", and sentences come out in Cyrillic (39% word errors instead of 9.8%):
  `models::script` picks Latin. Check `Models::langs()` before changing a model.
- Measured (2026-12-23) on FLEURS `uz_uz` test, never used for tuning, 0.1 against 0.2: file mode on 172 recordings 10.63% and
  10.50% word errors, 35 dB quieter 17.65% and 10.75%, 45 dB quieter 47.46% and 10.75%; dictation (`--live`) on 61
  recordings 9.99% and 9.90%. The whole dev set with 0.1: 9.80%.
- `patches/tinyasr-live.patch` is our change to the library's live session (`live_window`, `ends_turn`, no second pass after a
  pause). `scripts/setup.sh` applies it. After editing `vendor/tinyasr`, write it again with `git -C vendor/tinyasr diff -- src`
  under the patch's own text.
- Tried and dropped, no gain: beam 1/2/8, `target-cpu`, fat LTO, more than 4 threads, the library's context phrases.
- `transcribe` cuts long recordings at quiet places about every minute and recognizes the parts in parallel.
- Finished recordings in a known language go through `engine::transcribe` (no live text, several times faster); only
  dictation and automatic language use `Engine`.
- The settings use a macOS 26 API behind `#available`, so building needs Xcode 26; the app runs on macOS 14.
- Updates (Sparkle) read `appcast.xml` on `main`; `app/release.conf` names the repository and the public key.
- Every accuracy change is measured with the `bench` example before it stays.
- Never commit models, recordings, signing keys or logs.
