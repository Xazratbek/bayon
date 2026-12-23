import Foundation
import Network

/// Uzbek speech-to-text for other apps on this Mac: an OpenAI-compatible transcription endpoint on 127.0.0.1:8178.
/// `POST /v1/audio/transcriptions` with a WAV in the multipart field `file` answers `{"text": "..."}`; `GET /v1/models`
/// answers the clients' probe. Loopback only: the audio never leaves this Mac. Off unless turned on in the settings;
/// runs on the models the app has loaded anyway, one clip at a time.
final class LocalSTTServer: @unchecked Sendable {
    static let port: UInt16 = 8178
    static let key = "localServer"
    static var enabled: Bool { UserDefaults.standard.bool(forKey: key) }

    private var listener: NWListener?
    private var recorder: STT?
    private let queue = DispatchQueue(label: "uzstt.server")
    private let busy = DispatchSemaphore(value: 1)

    func start(models: SpeechModels) {
        guard Self.enabled, listener == nil, let rec = models.recorder(lang: "uz") else { return }
        recorder = rec
        let params = NWParameters.tcp
        params.requiredLocalEndpoint = .hostPort(host: "127.0.0.1", port: NWEndpoint.Port(rawValue: Self.port)!)
        params.allowLocalEndpointReuse = true
        guard let l = try? NWListener(using: params) else {
            Log.write("stt server: cannot listen on 127.0.0.1:\(Self.port)")
            return
        }
        l.newConnectionHandler = { [weak self] c in self?.accept(c) }
        l.stateUpdateHandler = { s in
            if case .failed(let e) = s { Log.write("stt server: \(e)") }
            if case .ready = s { Log.write("stt server: http://127.0.0.1:\(Self.port)/v1/audio/transcriptions") }
        }
        l.start(queue: queue)
        listener = l
    }

    func stop() {
        listener?.cancel()
        listener = nil
    }

    // MARK: - HTTP

    private func accept(_ c: NWConnection) {
        c.start(queue: queue)
        read(c, Data())
    }

    /// Reads until the headers and the whole body (Content-Length) are in.
    private func read(_ c: NWConnection, _ got: Data) {
        c.receive(minimumIncompleteLength: 1, maximumLength: 1 << 20) { [weak self] data, _, done, error in
            guard let self else { return }
            var all = got
            if let data { all.append(data) }
            if let head = all.range(of: Data("\r\n\r\n".utf8)) {
                let headers = String(decoding: all[..<head.lowerBound], as: UTF8.self)
                let length = Self.header("content-length", in: headers).flatMap(Int.init) ?? 0
                let body = all[head.upperBound...]
                if length > 50 << 20 { return self.reply(c, 413, #"{"error":"too large"}"#) }
                if body.count >= length {
                    return self.serve(c, headers: headers, body: Data(body.prefix(length)))
                }
            }
            if done || error != nil || all.count > 52 << 20 { c.cancel(); return }
            self.read(c, all)
        }
    }

    private func serve(_ c: NWConnection, headers: String, body: Data) {
        let first = headers.split(separator: "\r\n").first.map(String.init) ?? ""
        let parts = first.split(separator: " ").map(String.init)
        let (method, path) = (parts.first ?? "", parts.count > 1 ? parts[1] : "")
        if method == "GET" {
            return reply(c, 200, path.hasPrefix("/v1/models") ? #"{"object":"list","data":[{"id":"uzstt","object":"model"}]}"# : #"{"status":"ok"}"#)
        }
        guard method == "POST", path.hasSuffix("/audio/transcriptions") else { return reply(c, 404, #"{"error":"not found"}"#) }
        guard let type = Self.header("content-type", in: headers),
              let b = type.components(separatedBy: "boundary=").last?.trimmingCharacters(in: CharacterSet(charactersIn: "\" ")),
              let wav = Self.filePart(body, boundary: b),
              let samples = Self.pcm16k(wav) else {
            return reply(c, 400, #"{"error":"a 16-bit PCM WAV in the field file is needed"}"#)
        }
        transcribe(samples) { [weak self] text in
            self?.reply(c, 200, "{\"text\":\(Self.json(text))}")
        }
    }

    private func transcribe(_ samples: [Float], done: @escaping (String) -> Void) {
        guard let rec = recorder else { return done("") }
        queue.async {
            self.busy.wait()
            let t0 = Date()
            rec.setWords(UserDefaults.standard.string(forKey: WordsPane.key) ?? "")
            rec.transcribe(samples) { text in
                self.busy.signal()
                Log.write(String(format: "stt server: %.1f s of audio in %.0f ms", Double(samples.count) / 16_000, Date().timeIntervalSince(t0) * 1000))
                done(text)
            }
        }
    }

    private func reply(_ c: NWConnection, _ code: Int, _ body: String) {
        let status = [200: "OK", 400: "Bad Request", 404: "Not Found", 413: "Payload Too Large"][code] ?? "Error"
        let bytes = Data(body.utf8)
        var head = "HTTP/1.1 \(code) \(status)\r\nContent-Type: application/json; charset=utf-8\r\n"
        head += "Content-Length: \(bytes.count)\r\nConnection: close\r\n\r\n"
        c.send(content: Data(head.utf8) + bytes, completion: .contentProcessed { _ in c.cancel() })
    }

    // MARK: - Parsing (static, so they can be checked alone)

    static func header(_ name: String, in headers: String) -> String? {
        for line in headers.split(separator: "\r\n") {
            guard let colon = line.firstIndex(of: ":") else { continue }
            if line[..<colon].trimmingCharacters(in: .whitespaces).lowercased() == name {
                return line[line.index(after: colon)...].trimmingCharacters(in: .whitespaces)
            }
        }
        return nil
    }

    /// The bytes of the multipart part named `file`.
    static func filePart(_ body: Data, boundary: String) -> Data? {
        let delim = Data("--\(boundary)".utf8)
        var from = body.startIndex
        while let r = body.range(of: delim, in: from..<body.endIndex) {
            let start = r.upperBound
            guard let next = body.range(of: delim, in: start..<body.endIndex) else { return nil }
            let part = body[start..<next.lowerBound]
            if let h = part.range(of: Data("\r\n\r\n".utf8)) {
                let headers = String(decoding: part[part.startIndex..<h.lowerBound], as: UTF8.self)
                if headers.contains("name=\"file\"") {
                    var d = part[h.upperBound...]
                    if d.suffix(2) == Data("\r\n".utf8) { d = d.dropLast(2) }
                    return Data(d)
                }
            }
            from = next.lowerBound
        }
        return nil
    }

    /// A 16-bit PCM WAV as 16 kHz mono samples (channels mixed, other rates resampled linearly).
    static func pcm16k(_ wav: Data) -> [Float]? {
        let b = [UInt8](wav)
        guard b.count > 44, b[0..<4] == [0x52, 0x49, 0x46, 0x46], b[8..<12] == [0x57, 0x41, 0x56, 0x45] else { return nil }
        func u16(_ i: Int) -> Int { Int(b[i]) | Int(b[i + 1]) << 8 }
        func u32(_ i: Int) -> Int { u16(i) | u16(i + 2) << 16 }
        var i = 12, channels = 1, rate = 16_000, bits = 16
        var data: Range<Int>?
        while i + 8 <= b.count {
            let id = String(decoding: b[i..<i + 4], as: UTF8.self), size = u32(i + 4)
            let body = i + 8
            if id == "fmt " { channels = max(1, u16(body + 2)); rate = u32(body + 4); bits = u16(body + 14) }
            if id == "data" { data = body..<min(b.count, body + size); break }
            i = body + size + (size & 1)
        }
        guard bits == 16, let data, rate > 0 else { return nil }
        let frames = (data.count / 2) / channels
        var mono = [Float](repeating: 0, count: frames)
        for f in 0..<frames {
            var s = 0
            for ch in 0..<channels {
                let k = data.lowerBound + (f * channels + ch) * 2
                s += Int(Int16(bitPattern: UInt16(b[k]) | UInt16(b[k + 1]) << 8))
            }
            mono[f] = Float(s) / Float(channels) / 32_768
        }
        guard rate != 16_000, frames > 1 else { return mono }
        let n = Int(Double(frames) * 16_000 / Double(rate))
        return (0..<n).map { j in
            let x = Double(j) * Double(rate) / 16_000
            let k = min(Int(x), frames - 2)
            let t = Float(x - Double(k))
            return mono[k] * (1 - t) + mono[k + 1] * t
        }
    }

    static func json(_ s: String) -> String {
        var o = "\""
        for u in s.unicodeScalars {
            switch u {
            case "\"": o += "\\\""
            case "\\": o += "\\\\"
            case "\n": o += "\\n"
            case "\r": o += "\\r"
            case "\t": o += "\\t"
            default: o += u.value < 0x20 ? String(format: "\\u%04x", u.value) : String(u)
            }
        }
        return o + "\""
    }
}
