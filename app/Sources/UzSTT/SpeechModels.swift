import CUzSTT
import Foundation

/// The speech models, loaded once and shared by dictation and the local server.
/// Another language is another recorder, so changing it does not load anything.
final class SpeechModels: @unchecked Sendable {
    /// Holds the models and never records itself.
    private let base: OpaquePointer

    /// Reads the files: call it off the main thread.
    init?(dir: String) {
        guard let h = uzstt_open(dir, nil) else { return nil }
        base = h
    }

    deinit { uzstt_close(base) }

    /// `lang`: "uz", "en", "ru", "uk", or nil when the language has to be heard first.
    func recorder(lang: String?) -> STT? {
        uzstt_share(base, lang).map(STT.init(handle:))
    }
}
