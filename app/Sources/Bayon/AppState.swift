import AppKit
import AVFoundation
import DictationCore
import SwiftUI

enum Phase {
    case loading, idle, recording, finishing, failed
    /// The text waits in its box for the user's yes (`Delivery.confirm`).
    case review
}

@MainActor
final class AppState: ObservableObject {
    @Published var phase: Phase = .loading
    @Published var text = ""
    /// Said instead of "Tayyor" when something needs saying.
    @Published private(set) var notice: String?

    @AppStorage("language") var language = "uz"          // uz en ru uk auto
    @AppStorage("liveText") var liveText = true
    @AppStorage("startSound") var startSound = true

    let meter = LevelMeter()
    /// The larger model for the final text, if the user has downloaded it.
    let accurate = AccurateState()
    /// Uzbek speech-to-text for other apps on this Mac; off unless turned on in the settings.
    private let server = LocalSTTServer()
    private var models: SpeechModels?
    private var dictation: STT?
    /// The one that is recording now; the language can be changed meanwhile.
    private var recorder: STT?
    private let capture = AudioCapture()
    private let hotkey = HotkeyMonitor()
    private let overlay = OverlayController()
    private let typer = LiveTyper()
    private var session = 0
    /// How the recording that is running gives its text.
    private var delivery = Delivery.end
    /// What was in the box when the user went on speaking.
    private var before = ""
    private var quiet = false
    /// A check from the command line types into this app, not into the one in front.
    private var typeInto: pid_t?
    /// `--say` without `--type-into`: the text only goes to the log, not to the user's app or clipboard.
    private var onlyLog = false

    /// `quiet`: a check run from the command line, without microphone and hotkey.
    func start(quiet: Bool = false) {
        self.quiet = quiet
        loadModels(serve: !quiet)
        if quiet { return }
        let meter = meter
        capture.onLevel = { l in DispatchQueue.main.async { meter.hear(l) } }
        hotkey.onAction = { [weak self] in self?.handle($0) }
        hotkey.isRecording = { [weak self] in self?.phase == .recording }
        hotkey.isOurs = { [weak self] in self?.overlay.covers($0) ?? false }
        Log.write("start: AX=\(AXIsProcessTrusted()) listen=\(CGPreflightListenEventAccess()) mic=\(AVCaptureDevice.authorizationStatus(for: .audio).rawValue)")
        startHotkey()
        AVCaptureDevice.requestAccess(for: .audio) { _ in }
    }

    /// Works only once Input Monitoring is granted; the permissions pane calls it again then.
    func startHotkey() {
        Log.write("hotkey: \(hotkey.start())")
    }

    // MARK: - Models

    /// The app's own models, else the user's folder, else `BAYON_MODELS` or `./models`.
    private var modelsDir: String {
        let own = Bundle.main.resourceURL?.appendingPathComponent("Models").path
        let support = FileManager.default.homeDirectoryForCurrentUser
            .appendingPathComponent("Library/Application Support/Bayon/Models").path
        for dir in [own, support].compactMap({ $0 }) where FileManager.default.fileExists(atPath: dir) { return dir }
        return ProcessInfo.processInfo.environment["BAYON_MODELS"]
            ?? FileManager.default.currentDirectoryPath + "/models"
    }

    private var chosenLanguage: String? { language == "auto" ? nil : language }

    private func loadModels(serve: Bool) {
        let dir = modelsDir
        let began = Date()
        DispatchQueue.global(qos: .userInitiated).async {
            let models = SpeechModels(dir: dir)
            DispatchQueue.main.async {
                Log.write("models loaded: \(models != nil) in \(String(format: "%.2f", Date().timeIntervalSince(began)))s")
                self.models = models
                self.dictation = models?.recorder(lang: self.chosenLanguage)
                self.applyWords()
                self.accurate.changed = { [weak self] in self?.applyAccurate() }
                self.accurate.apply()
                if self.phase == .loading { self.phase = self.dictation == nil ? .failed : .idle }
                if serve { self.applyServer() }
            }
        }
    }

    /// The language was changed in the settings. The models are already there.
    func applyLanguage() {
        guard let models else { return }
        dictation = models.recorder(lang: chosenLanguage)
        applyWords()
        applyAccurate()
    }

    /// The user's names and terms were changed in the settings.
    func applyWords() {
        dictation?.setWords(UserDefaults.standard.string(forKey: WordsPane.key) ?? "")
    }

    private func applyAccurate() { dictation?.setAccurate(accurate.model, always: accurate.always) }

    /// The local server was turned on or off in the settings.
    func applyServer() {
        guard let models else { return }
        if LocalSTTServer.enabled { server.start(models: models) } else { server.stop() }
    }

    // MARK: - Recording

    private func handle(_ action: TriggerLogic.Action) {
        switch action {
        case .none: break
        case .start: beginRecording()
        case .stop: endRecording(insert: true)
        case .cancel: endRecording(insert: false)
        case .interrupt:
            typer.stop()
            endRecording(insert: true)
        }
    }

    func beginRecording() {
        guard phase == .idle || phase == .review, let engine = dictation else { return }
        // speaking again while the box waits goes on after what is in it
        let kept = phase == .review && !text.isEmpty ? text + " " : ""
        recorder = engine
        session += 1
        before = kept
        text = kept
        notice = nil
        delivery = .chosen
        meter.reset()
        engine.begin()
        if typesLive { typer.begin(target: typeInto) }
        capture.onSamples = { [weak self] samples in self?.hear(samples, engine) }
        do {
            if !quiet { try capture.start() }
        } catch {
            Log.write("capture error: \(error)")
            capture.onSamples = nil
            recorder = nil
            text = kept.trimmingCharacters(in: .whitespaces)
            return
        }
        phase = .recording
        if startSound { NSSound(named: "Tink")?.play() }
        overlay.show(state: self)
    }

    private nonisolated func hear(_ samples: [Float], _ engine: STT) {
        engine.push(samples) { t in
            MainActor.assumeIsolated {
                guard self.phase == .recording else { return }
                self.text = self.before + t
                if self.typesLive { self.typer.write(t, inFront: self.frontmost) }
            }
        }
    }

    /// Typing into the field while speaking needs the Accessibility permission; without it the text goes to the
    /// clipboard at the end, as in the other ways.
    private var typesLive: Bool { delivery == .live && Inserter.hasAccessibility }
    private var frontmost: pid_t? { typeInto ?? NSWorkspace.shared.frontmostApplication?.processIdentifier }

    /// The words are already in the field: no need to show them twice.
    var showsText: Bool {
        if delivery == .confirm { return true }
        return liveText && !(typesLive && typer.working)
    }

    func endRecording(insert: Bool) {
        guard phase == .recording, let engine = recorder else { return }
        recorder = nil
        phase = .finishing
        guard insert else {
            typer.stop()
            capture.stop()
            return finish(engine, insert: false)
        }
        if quiet { return finish(engine, insert: true) }
        capture.finish { [weak self] in self?.finish(engine, insert: true) }
    }

    private func finish(_ engine: STT, insert: Bool) {
        capture.onSamples = nil
        engine.end { [weak self] final in
            guard let self else { return }
            let said = final.trimmingCharacters(in: .whitespacesAndNewlines)
            let result = insert ? self.before + said : self.before.trimmingCharacters(in: .whitespaces)
            self.text = result
            if self.onlyLog { return self.finished(linger: 0.5) }
            switch self.delivery {
            // cancelled words are thrown away, but not the ones the box already had
            case .confirm where !result.isEmpty: return self.review()
            case _ where !insert || result.isEmpty: break
            case .confirm, .clipboard: Clipboard.copy(result)
            case .end: Inserter.insert(result)
            case .live:
                guard self.typesLive else { Clipboard.copy(result); break }
                return self.typer.write(result, inFront: self.frontmost) {
                    if !self.typer.working {
                        Clipboard.copy(result)
                        self.notice = "Matn buferda"
                    }
                    self.finished(linger: self.notice == nil ? 0.5 : 1.5)
                }
            }
            self.finished(linger: result.isEmpty || !insert ? 0.1 : 0.5)
        }
    }

    /// Lets the user read the final text for a moment.
    private func finished(linger: TimeInterval) {
        phase = .idle
        let mine = session
        DispatchQueue.main.asyncAfter(deadline: .now() + linger) {
            if self.session == mine, self.phase == .idle { self.overlay.hide() }
        }
    }

    // MARK: - The box that waits for the user's yes

    private func review() {
        phase = .review
        overlay.takeKeyboard()
    }

    func acceptReview() {
        guard phase == .review else { return }
        let result = text.trimmingCharacters(in: .whitespacesAndNewlines)
        phase = .idle
        overlay.hideNow()
        // the keyboard goes back to the app in front first
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.1) { Inserter.insert(result) }
    }

    func dropReview() {
        guard phase == .review else { return }
        phase = .idle
        text = ""
        overlay.hideNow()
    }

    // MARK: - Checks from the command line

    /// The overlay as it looks with `text` said (`--overlay`), or waiting for the user's yes (`--review`).
    func showOverlay(_ text: String, review: Bool = false) {
        self.text = text
        delivery = review ? .confirm : .end
        phase = review ? .review : .recording
        overlay.show(state: self)
        if review { return }
        Timer.scheduledTimer(withTimeInterval: 0.05, repeats: true) { [meter] _ in
            MainActor.assumeIsolated { meter.hear(.random(in: 0...1)) }
        }
    }

    /// Dictates a 16 kHz recording at real speed without the microphone (`--say FILE`). The text goes to the
    /// log, with `--type-into BUNDLE` to that app, whatever is in front. The box is accepted after 2 s.
    func say(_ file: String, into bundle: String?) {
        if let bundle {
            typeInto = NSRunningApplication.runningApplications(withBundleIdentifier: bundle).first?.processIdentifier
            guard typeInto != nil else { return Log.write("say: \(bundle) is not running") }
        }
        guard phase == .idle, let wav = FileManager.default.contents(atPath: file), let samples = LocalSTTServer.pcm16k(wav) else {
            Log.write("say: not ready, or not a 16-bit PCM WAV")
            return NSApp.terminate(nil)
        }
        onlyLog = bundle == nil
        Task {
            while accurate.status == .loading { try? await Task.sleep(for: .milliseconds(100)) }
            beginRecording()
            guard let engine = recorder else { return }
            for from in stride(from: 0, to: samples.count, by: 1_600) {
                hear(Array(samples[from..<min(from + 1_600, samples.count)]), engine)
                try? await Task.sleep(for: .milliseconds(100))
            }
            let released = Date()
            endRecording(insert: true)
            while phase == .finishing { try? await Task.sleep(for: .milliseconds(5)) }
            Log.write("say: \(Int(Date().timeIntervalSince(released) * 1000)) ms to the final text")
            try? await Task.sleep(for: .seconds(2))
            acceptReview()
            try? await Task.sleep(for: .seconds(1))
            Log.write("say: \(text)")
            NSApp.terminate(nil)
        }
    }
}
