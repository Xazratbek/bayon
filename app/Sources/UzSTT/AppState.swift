import AppKit
import AVFoundation
import SwiftUI

enum Phase { case loading, idle, recording, finishing, failed }

@MainActor
final class AppState: ObservableObject {
    @Published var phase: Phase = .loading
    @Published var text = ""

    @AppStorage("language") var language = "uz"          // uz en ru uk auto
    @AppStorage("liveText") var liveText = true
    @AppStorage("insertText") var insertText = true
    @AppStorage("startSound") var startSound = true

    let meter = LevelMeter()
    /// Uzbek speech-to-text for other apps on this Mac; off unless turned on in the settings.
    private let server = LocalSTTServer()
    private var models: SpeechModels?
    private var dictation: STT?
    /// The one that is recording now; the language can be changed meanwhile.
    private var recorder: STT?
    private let capture = AudioCapture()
    private let hotkey = HotkeyMonitor()
    private let overlay = OverlayController()
    private var session = 0

    /// `quiet`: a check run from the command line, without microphone and hotkey.
    func start(quiet: Bool = false) {
        loadModels(serve: !quiet)
        if quiet { return }
        let meter = meter
        capture.onLevel = { l in DispatchQueue.main.async { meter.hear(l) } }
        hotkey.onStart = { [weak self] in self?.beginRecording() }
        hotkey.onStop = { [weak self] in self?.endRecording(insert: true) }
        hotkey.onCancel = { [weak self] in self?.endRecording(insert: false) }
        Log.write("start: AX=\(AXIsProcessTrusted()) listen=\(CGPreflightListenEventAccess()) mic=\(AVCaptureDevice.authorizationStatus(for: .audio).rawValue)")
        startHotkey()
        AVCaptureDevice.requestAccess(for: .audio) { _ in }
    }

    /// Works only once Input Monitoring is granted; the permissions pane calls it again then.
    func startHotkey() {
        Log.write("hotkey: \(hotkey.start())")
    }

    // MARK: - Models

    /// The app's own models, else the user's folder, else `UZSTT_MODELS` or `./models`.
    private var modelsDir: String {
        let own = Bundle.main.resourceURL?.appendingPathComponent("Models").path
        let support = FileManager.default.homeDirectoryForCurrentUser
            .appendingPathComponent("Library/Application Support/UzSTT/Models").path
        for dir in [own, support].compactMap({ $0 }) where FileManager.default.fileExists(atPath: dir) { return dir }
        return ProcessInfo.processInfo.environment["UZSTT_MODELS"]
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
                if self.phase == .loading { self.phase = self.dictation == nil ? .failed : .idle }
                if serve { self.applyServer() }
            }
        }
    }

    /// The language was changed in the settings. The models are already there.
    func applyLanguage() {
        guard let models else { return }
        dictation = models.recorder(lang: chosenLanguage)
    }

    /// The local server was turned on or off in the settings.
    func applyServer() {
        guard let models else { return }
        if LocalSTTServer.enabled { server.start(models: models) } else { server.stop() }
    }

    // MARK: - Recording

    func beginRecording() {
        guard phase == .idle, let engine = dictation else { return }
        recorder = engine
        session += 1
        text = ""
        meter.reset()
        engine.begin()
        capture.onSamples = { [weak self] samples in
            engine.push(samples) { t in
                MainActor.assumeIsolated {
                    guard let self, self.phase == .recording else { return }
                    self.text = t
                }
            }
        }
        do {
            try capture.start()
        } catch {
            Log.write("capture error: \(error)")
            capture.onSamples = nil
            recorder = nil
            return
        }
        phase = .recording
        if startSound { NSSound(named: "Tink")?.play() }
        overlay.show(state: self)
    }

    func endRecording(insert: Bool) {
        guard phase == .recording, let engine = recorder else { return }
        recorder = nil
        phase = .finishing
        capture.stop()
        capture.onSamples = nil
        let mine = session
        engine.end { [weak self] final in
            guard let self else { return }
            let result = final.trimmingCharacters(in: .whitespacesAndNewlines)
            self.text = result
            self.phase = .idle
            if insert, self.insertText { Inserter.insert(result) } else if insert { Clipboard.copy(result) }
            // let the user read the final text a moment
            let linger = result.isEmpty || !insert ? 0.1 : 0.5
            DispatchQueue.main.asyncAfter(deadline: .now() + linger) {
                if self.session == mine, self.phase == .idle { self.overlay.hide() }
            }
        }
    }

    // MARK: - Checks from the command line

    /// The overlay as it looks with `text` said (`--overlay`).
    func showOverlay(_ text: String) {
        self.text = text
        phase = .recording
        overlay.show(state: self)
        Timer.scheduledTimer(withTimeInterval: 0.05, repeats: true) { [meter] _ in
            MainActor.assumeIsolated { meter.hear(.random(in: 0...1)) }
        }
    }
}
