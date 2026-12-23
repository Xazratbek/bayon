import Accurate
import CBayon
import DictationCore
import Foundation

/// One recorder on the shared models. All engine calls run on one serial queue.
final class STT: @unchecked Sendable {
    private let handle: OpaquePointer
    private let queue = DispatchQueue(label: "bayon.engine", qos: .userInteractive)
    private var buffer = [CChar](repeating: 0, count: 65_536)
    private var shown = ""
    /// The recording, for the accurate model.
    private var heard: [Float] = []
    /// For this recording. A model that comes while somebody speaks has not heard the beginning, so it waits.
    private var accurate: AccurateModel?
    private var next: AccurateModel?
    /// Also when there is no noise.
    private var always = false
    /// Longer recordings keep the quick model's text: nobody waits half a minute after speaking.
    private static let longest = 5 * 60 * 16_000

    init(handle: OpaquePointer) { self.handle = handle }

    deinit { bayon_close(handle) }

    /// The user's names, one a line; from the next recording on.
    func setWords(_ lines: String) {
        queue.async { bayon_set_words(self.handle, lines) }
    }

    /// Writes the final text again from the next recording on; nil for the quick model's text.
    func setAccurate(_ model: AccurateModel?, always: Bool) {
        queue.async { (self.next, self.always) = (model, always) }
    }

    /// A finished recording at once, much faster than pushing it. `done` is called on the main queue.
    func transcribe(_ samples: [Float], done: @escaping (String) -> Void) {
        queue.async {
            bayon_set_alphabet(self.handle, Alphabet.chosen.rawValue)
            let n = samples.withUnsafeBufferPointer {
                bayon_transcribe(self.handle, $0.baseAddress, $0.count, &self.buffer, self.buffer.count)
            }
            let s = self.string(n)
            DispatchQueue.main.async { done(s) }
        }
    }

    func begin() {
        queue.async {
            self.shown = ""
            self.heard = []
            self.accurate = self.next
            bayon_set_alphabet(self.handle, Alphabet.chosen.rawValue)
            bayon_begin(self.handle)
        }
    }

    /// Pushes audio; `text` is called on the main queue when the running text changed.
    func push(_ samples: [Float], text: @escaping (String) -> Void) {
        queue.async {
            if self.accurate != nil, self.heard.count <= Self.longest { self.heard += samples }
            samples.withUnsafeBufferPointer { bayon_push(self.handle, $0.baseAddress, $0.count) }
            let s = self.string(bayon_text(self.handle, &self.buffer, self.buffer.count))
            guard s != self.shown else { return }
            self.shown = s
            DispatchQueue.main.async { text(s) }
        }
    }

    func end(done: @escaping (String) -> Void) {
        queue.async {
            let quick = self.string(bayon_end(self.handle, &self.buffer, self.buffer.count))
            let s = self.again(quick) ?? quick
            DispatchQueue.main.async { done(s) }
        }
    }

    /// The accurate model's text of the recording. Nil when the quick one has to do: the model is not there, the
    /// recording is long, it has several languages (the model leaves out the shorter one), or it is free of noise and the
    /// user did not ask for the model always: it leaves words out of spontaneous speech.
    private func again(_ quick: String) -> String? {
        let samples = heard
        heard = []
        let language = string(bayon_spoken(handle, &buffer, buffer.count))
        guard let accurate, !quick.isEmpty, samples.count <= Self.longest, AccurateModel.knows(language),
              always || Noise.isLoud(in: samples) else { return nil }
        do {
            let text = try accurate.transcribe(samples, language: language)
            // much less than the quick model heard: something was left out
            guard text.count * 10 >= quick.count * 6 else { return nil }
            return string(bayon_write(handle, text, language, &buffer, buffer.count))
        } catch {
            Log.write("accurate model: \(error)")
            return nil
        }
    }

    private func string(_ n: Int) -> String {
        String(decoding: buffer[0..<n].map { UInt8(bitPattern: $0) }, as: UTF8.self)
    }
}
