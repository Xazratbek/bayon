import CBayon
import DictationCore
import Foundation

/// One recorder on the shared models. All engine calls run on one serial queue.
final class STT: @unchecked Sendable {
    private let handle: OpaquePointer
    private let queue = DispatchQueue(label: "bayon.engine", qos: .userInteractive)
    private var buffer = [CChar](repeating: 0, count: 65_536)
    private var shown = ""

    init(handle: OpaquePointer) { self.handle = handle }

    deinit { bayon_close(handle) }

    /// The user's names, one a line; from the next recording on.
    func setWords(_ lines: String) {
        queue.async { bayon_set_words(self.handle, lines) }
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
            bayon_set_alphabet(self.handle, Alphabet.chosen.rawValue)
            bayon_begin(self.handle)
        }
    }

    /// Pushes audio; `text` is called on the main queue when the running text changed.
    func push(_ samples: [Float], text: @escaping (String) -> Void) {
        queue.async {
            samples.withUnsafeBufferPointer { bayon_push(self.handle, $0.baseAddress, $0.count) }
            let s = self.string(bayon_text(self.handle, &self.buffer, self.buffer.count))
            guard s != self.shown else { return }
            self.shown = s
            DispatchQueue.main.async { text(s) }
        }
    }

    func end(done: @escaping (String) -> Void) {
        queue.async {
            let s = self.string(bayon_end(self.handle, &self.buffer, self.buffer.count))
            DispatchQueue.main.async { done(s) }
        }
    }

    private func string(_ n: Int) -> String {
        String(decoding: buffer[0..<n].map { UInt8(bitPattern: $0) }, as: UTF8.self)
    }
}
