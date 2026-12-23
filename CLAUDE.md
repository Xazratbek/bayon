# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

Bayon: offline Uzbek speech-to-text (also English, Russian, Ukrainian). One Rust engine, three front ends:

- `bayon`: terminal CLI (microphone, WAV file, local server), macOS and Windows.
- `app/`: `Bayon.app`, a macOS menu bar app in Swift. Hold Option, speak, let go: the text is pasted where the cursor is.
- `windows/`: `Bayon.exe`, the same for Windows in Rust and Slint (a crate of its own that uses the engine directly).

User-facing strings, `README.md` and `CHANGELOG.md` are in Uzbek; code and comments in English.

## Commands

```sh
scripts/setup.sh                       # libraries (vendor/) and models (models/); neither is in git
cargo build --release                  # engine + CLI, also target/release/libbayon.a for the app
cargo test --release                   # one module: cargo test --release engine::tests; one test: … mixed::tests::<name>
cargo clippy --release --all-targets
(cd app && swift test -c release)      # needs libbayon.a; one test: --filter AccurateTests.AccurateTests/testChecksum
(cd windows && cargo run)              # the Windows app's windows also open on a Mac (no hotkey, no typing)
cargo clippy --manifest-path windows/Cargo.toml --target x86_64-pc-windows-msvc   # type-checks the real Windows code from a Mac
scripts/windows.sh                     # on Windows: dist/Bayon-Setup.exe
python3 scripts/charts.py              # README charts (docs/*.svg) from the numbers in that file
app/build.sh                           # dist/Bayon.app; --install also replaces /Applications/Bayon.app
scripts/fleurs.sh                      # labelled speech for the benchmark (bench/data)
cargo run --release --example bench -- bench/data/dev.tsv bench/data/dev   # word and character errors
```

Look at the UI without microphone and hotkey: `dist/Bayon.app/Contents/MacOS/Bayon --quiet --background --settings general`
(or `words`, `permissions`), `--quiet --overlay "matn"`, `--quiet --review "matn"`. A whole dictation from a 16-bit WAV:
`--quiet --say x.wav` writes the text and the wait for it to `~/Library/Logs/Bayon.log` and nowhere else; with
`-delivery jonli --type-into com.apple.TextEdit` live words go to that app (Accessibility path only, key presses need the app
in front). `BAYON_ACCURATE=folder` points to the accurate model. The Windows app has `--settings 0|1|2`, `--overlay`,
`--review`, `BAYON_MIC=x.wav` (instead of the microphone) and `BAYON_HOME`; `windows/try.py` uses them on a real Windows
in CI (installs, dictates into Notepad with key events, takes screenshots, uninstalls).

## Architecture

Audio -> `segment.rs` (Silero VAD, start and end of an utterance) -> `engine.rs` (TinyLID picks the language, then one
`tinyasr::Session` per utterance) -> `Output::{Language, Partial, Words, Commit}`.

- With automatic language no text appears for the first 1.6 s of speech (`LID_SPEECH`). A forced language streams at once;
  the app defaults to `uz`.
- `tinyasr::Options` in `engine.rs::talk` needs the real clock: without it decoding looks slow and partials lag.
- The engine takes 16 kHz mono f32; `resample.rs` converts for the CLI, `AudioCapture.swift` for the app.
- `capi.rs` and `app/Sources/CBayon/include/bayon.h` are kept in sync by hand. `bayon_open` leaks the models on purpose.
  One handle, one thread at a time; `bayon_share` gives another handle on the same models.
- App: `Hotkey` (listen-only event tap) -> `AppState` -> `AudioCapture` -> `STT` (serial queue) -> `Inserter` (clipboard +
  Cmd-V, then the old clipboard back) and `Overlay`/`OverlayView`/`CompanionHUD`.
- Alphabets (`src/alphabet.rs`; the names `eski`, `yangi`, `kirill` are shared with `DictationCore/Alphabet.swift`) apply to
  Uzbek utterances only (`write_in`). `cyrillic.rs` works by letters plus the word list `cyrillic.tsv` (from lotin-kirill,
  our own under `# own`; keys in the recognizer's letters); a final ь is dropped before an ending. On 31,520 words of
  Cyrillic news it had not been tuned on, 0.21% came out differently (lotin-kirill itself: 0.30%).
- `mixed.rs` finds phrases in another language: the language ID runs on 2 s windows along the utterance and phrases that are
  surely another language go to its recognizer. Only when all models are loaded, so the CLI with a forced language is not
  affected. The commit then comes as several `Language`, `Commit` groups.
- `app/Sources/Accurate` (no UI, tested): GigaAM-Multilingual-v2 in Core ML, downloaded on request. `STT.again` lets it write
  the final text of a recording in one language of up to 5 minutes, by default only when `Noise.isLoud`: it leaves words
  out of spontaneous speech (20.5% word errors against 12.3%) but makes a third fewer in noise.
- `level.rs` raises quiet speech to 0.01 RMS and leaves louder speech alone. `dictionary.rs` puts the user's names in by sound.
- `Trigger` (hold / tap) and `TriggerLogic` in `DictationCore` decide what Option, other keys and clicks mean; `Hotkey.swift`
  only listens. `Delivery`: at the end (paste), live (`LiveTyper`), confirm (box in `OverlayView`), clipboard.
- `LiveTyper` retypes only the changed end. Native fields: Accessibility selection + insert, checked by the cursor's place.
  Web pages (an attribute starting with `AXDOM`) and the rest: key presses posted to the process, with empty flags because
  Option is held. It stops for good at the user's own key, click or app switch, and the text then goes to the clipboard.

## Gotchas

- Permissions: Microphone, Accessibility (paste), Input Monitoring (hotkey). An ad hoc signature loses them on every
  build; `scripts/signing.sh create` makes a certificate that `app/build.sh` then uses. All releases must be signed with the
  certificate named in `app/release.conf` (`SIGN_CERT`) and in `scripts/install.sh`, or every user is asked again.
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
- Tried and dropped, no gain: beam 1/2/8, `target-cpu`, fat LTO, more than 4 threads, the library's context phrases.; for noise: spectral and
  neural denoisers (GTCRN, Wiener) and other VAD thresholds, all worse than nothing.
- `transcribe` cuts long recordings at quiet places about every minute and recognizes the parts in parallel.
- Finished recordings in a known language go through `engine::transcribe` (no live text, several times faster); only
  dictation and automatic language use `Engine`.
- The settings use a macOS 26 API behind `#available`, so building needs Xcode 26; the app runs on macOS 14.
- The app was called UzSTT until 0.2. The bundle id `uz.uzstt.app`, the certificate's name and `~/.config/uzstt-signing` keep
  the old name on purpose: with another id macOS and Sparkle see another app.
- Updates (Sparkle) read `appcast.xml` on `main`; `app/release.conf` names the repository and the public key.
  The release notes are the version's part of `CHANGELOG.md`. `Bayon-Setup.exe` comes from the
  `Windows` workflow of the released commit, so that has to pass first.
- Every accuracy change is measured with the `bench` example before it stays.
- Never commit models, recordings, signing keys or logs.
