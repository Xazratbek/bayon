import CUzSTT
import DictationCore
import Foundation

/// One recorder on the shared models. All engine calls run on one serial queue.
final class STT: @unchecked Sendable {
    private let handle: OpaquePointer
    private let queue = DispatchQueue(label: "uzstt.engine", qos: .userInteractive)
    private var buffer = [CChar](repeating: 0, count: 65_536)
    private var shown = ""

    init(handle: OpaquePointer) { self.handle = handle }

    deinit { uzstt_close(handle) }

    func begin() {
        queue.async {
            self.shown = ""
            uzstt_begin(self.handle)
        }
    }

    /// Pushes audio; `text` is called on the main queue when the running text changed.
    func push(_ samples: [Float], text: @escaping (String) -> Void) {
        queue.async {
            samples.withUnsafeBufferPointer { uzstt_push(self.handle, $0.baseAddress, $0.count) }
            let s = self.string(uzstt_text(self.handle, &self.buffer, self.buffer.count))
            guard s != self.shown else { return }
            self.shown = s
            DispatchQueue.main.async { text(s) }
        }
    }

    func end(done: @escaping (String) -> Void) {
        queue.async {
            let s = self.string(uzstt_end(self.handle, &self.buffer, self.buffer.count))
            DispatchQueue.main.async { done(s) }
        }
    }

    /// The engine's text in the alphabet chosen in the settings.
    private func string(_ n: Int) -> String {
        Alphabet.chosen.write(String(decoding: buffer[0..<n].map { UInt8(bitPattern: $0) }, as: UTF8.self))
    }
}
