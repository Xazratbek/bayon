import AVFoundation

struct AudioError: LocalizedError {
    let message: String
    var errorDescription: String? { message }
}

/// Any format -> 16 kHz mono Float32, what the recognizer takes.
final class To16k {
    private let inFormat: AVAudioFormat
    private let outFormat: AVAudioFormat
    private let converter: AVAudioConverter

    init?(from inFormat: AVAudioFormat) {
        guard inFormat.sampleRate > 0,
              let out = AVAudioFormat(commonFormat: .pcmFormatFloat32, sampleRate: 16_000, channels: 1, interleaved: false),
              let c = AVAudioConverter(from: inFormat, to: out) else { return nil }
        self.inFormat = inFormat
        outFormat = out
        converter = c
    }

    func convert(_ buf: AVAudioPCMBuffer) -> [Float] {
        let cap = AVAudioFrameCount(Double(buf.frameLength) * 16_000 / inFormat.sampleRate) + 32
        guard let out = AVAudioPCMBuffer(pcmFormat: outFormat, frameCapacity: cap) else { return [] }
        var fed = false
        var error: NSError?
        converter.convert(to: out, error: &error) { _, status in
            if fed {
                status.pointee = .noDataNow
                return nil
            }
            fed = true
            status.pointee = .haveData
            return buf
        }
        guard error == nil, let ch = out.floatChannelData?[0], out.frameLength > 0 else { return [] }
        return Array(UnsafeBufferPointer(start: ch, count: Int(out.frameLength)))
    }
}

enum AudioFile {
    /// The whole file as 16 kHz mono.
    static func read(_ url: URL) throws -> [Float] {
        let file = try AVAudioFile(forReading: url)
        guard let converter = To16k(from: file.processingFormat),
              let buf = AVAudioPCMBuffer(pcmFormat: file.processingFormat, frameCapacity: AVAudioFrameCount(file.length))
        else { throw AudioError(message: "format mos emas") }
        try file.read(into: buf)
        return converter.convert(buf)
    }
}

/// Microphone -> 16 kHz mono Float32 chunks plus a 0...1 level.
final class AudioCapture {
    private let engine = AVAudioEngine()
    private var observer: NSObjectProtocol?
    /// Set by `finish`: the recording ends once audio up to this host time has come.
    private var ending: (at: UInt64, done: () -> Void)?
    var onSamples: (([Float]) -> Void)?
    var onLevel: ((Float) -> Void)?

    func prewarm() { engine.prepare() }

    /// `keepAlive`: start again by itself when the input device changes (headphones plugged in).
    func start(keepAlive: Bool = false) throws {
        try run()
        guard keepAlive, observer == nil else { return }
        observer = NotificationCenter.default.addObserver(
            forName: .AVAudioEngineConfigurationChange, object: engine, queue: .main
        ) { [weak self] _ in
            guard let self, self.observer != nil else { return }
            self.engine.stop()
            do { try self.run() } catch { Log.write("mic restart error: \(error)") }
        }
    }

    private func run() throws {
        let input = engine.inputNode
        let inFormat = input.outputFormat(forBus: 0)
        guard let converter = To16k(from: inFormat) else { throw AudioError(message: "mikrofon formati mos emas") }
        input.removeTap(onBus: 0)
        input.installTap(onBus: 0, bufferSize: 512, format: inFormat) { [weak self] buf, when in
            guard let self else { return }
            let samples = converter.convert(buf)
            guard !samples.isEmpty else { return }
            var sum: Float = 0
            for s in samples { sum += s * s }
            let rms = (sum / Float(samples.count)).squareRoot()
            // ~ -50 dB .. -10 dB -> 0...1
            let db = 20 * log10(max(rms, 1e-6))
            let level = max(0, min(1, (db + 50) / 40))
            self.onLevel?(level)
            self.onSamples?(samples)
            let end = when.hostTime + AVAudioTime.hostTime(forSeconds: Double(buf.frameLength) / inFormat.sampleRate)
            DispatchQueue.main.async { self.heard(until: end) }
        }
        engine.prepare()
        try engine.start()
    }

    /// Ends the recording at this moment. The microphone hands its sound over in pieces of about 0.1 s, so the last word
    /// is still on its way when the key is let go: `done` is called when it has arrived (at most 0.2 s later).
    func finish(_ done: @escaping () -> Void) {
        ending = (mach_absolute_time(), done)
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.2) { [weak self] in self?.heard(until: .max) }
    }

    private func heard(until time: UInt64) {
        guard let ending, time >= ending.at else { return }
        self.ending = nil
        stop()
        ending.done()
    }

    func stop() {
        ending = nil
        if let o = observer { NotificationCenter.default.removeObserver(o) }
        observer = nil
        engine.inputNode.removeTap(onBus: 0)
        engine.stop()
    }
}
