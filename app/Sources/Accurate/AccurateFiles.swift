import CryptoKit
import Foundation

/// The accurate model's files: downloaded once, when the user asks for them, and checked against what they were when the
/// model was measured. Nothing about the user is sent.
public enum AccurateFiles {
    struct File: Sendable {
        let path: String, size: Int64, sha256: String
        init(_ path: String, _ size: Int64, _ sha256: String) { (self.path, self.size, self.sha256) = (path, size, sha256) }
    }

    /// Core ML conversion of ai-sage/GigaAM-Multilingual-v2.
    static let revision = "8ee71e116efaeef497562c970d561d6ecaeb0a7c"
    static let source = URL(string: "https://huggingface.co/smkrv/gigaam-multilingual-v2-e2e-rnnt-int8-coreml/resolve/\(revision)/")!
    static let all = [
        File("GigaAMMultilingualDecoderStep.mlmodelc/analytics/coremldata.bin", 243, "ad9380721dc7348f377c5bce38dbb1b1a21ef536f29b74c769e33f6a4199c920"),
        File("GigaAMMultilingualDecoderStep.mlmodelc/coremldata.bin", 461, "04932083a2273bbd174e50a3a110f34775cbb0702fd45690de3d57a1030e0e42"),
        File("GigaAMMultilingualDecoderStep.mlmodelc/metadata.json", 2970, "529877aa0fe9796154c70db73088b43d84f721d3406a76fdd0918e2937f38cf6"),
        File("GigaAMMultilingualDecoderStep.mlmodelc/model.mil", 4753, "5df202d0925cbe428177198ef424d9b334643b0a17a42cedf7d890a3b28fe555"),
        File("GigaAMMultilingualDecoderStep.mlmodelc/weights/weight.bin", 8436800, "89c43903bd7668fb7e4c6e93299462fe46e49b94df772287a6358ec46411fee0"),
        File("GigaAMMultilingualEncoder.mlmodelc/analytics/coremldata.bin", 243, "2f310ba8c45f7276195d1cc18651eee2d046c9e7d6ff6b32a2abae5b1a34bfd4"),
        File("GigaAMMultilingualEncoder.mlmodelc/coremldata.bin", 456, "c75bd3c745f72b830b8d2d18b3b1379fce303cef392a23a5aea617531a4e0548"),
        File("GigaAMMultilingualEncoder.mlmodelc/metadata.json", 3356, "12460939ddbce89c52d77da21c145577ee4c0bf65c9729b0bc513bf563b3451e"),
        File("GigaAMMultilingualEncoder.mlmodelc/model.mil", 5865318, "5ee9299817b280ce96a27b7cc256ff199c9405ec5235181471240fcebadf4ac0"),
        File("GigaAMMultilingualEncoder.mlmodelc/weights/weight.bin", 821448512, "55f9404fa11479c234ddc884b5ea31268d10e34c8b8db7c7690d2d9deff77b93"),
        File("GigaAMMultilingualJointStep.mlmodelc/analytics/coremldata.bin", 243, "40a5c154831b1020fdaa1658c635ca65c627a02ba522018ccfc90f9b54cdf833"),
        File("GigaAMMultilingualJointStep.mlmodelc/coremldata.bin", 393, "95d70fabf22e6c49d40117a9ad664a5dcf6ed666ca8fe63750a75eafc1b42adc"),
        File("GigaAMMultilingualJointStep.mlmodelc/metadata.json", 1920, "68396f9fc6e814f2335f5a92ead51fcbb0b3d19e27406e57f7fcec8923b45411"),
        File("GigaAMMultilingualJointStep.mlmodelc/model.mil", 2163, "15dd0586113e0acc0539a73e6cc38ffabea470cb69b128d32ccb31d9e42a7e91"),
        File("GigaAMMultilingualJointStep.mlmodelc/weights/weight.bin", 6894016, "0675042d1346b0c3135a9f73950b3e80b8ab92197b1acfafa8da60e15321c204"),
        File("LICENSE", 1061, "d02ed0afc408cb4ed5eb34b233096ad8c3db8b6751cd9385276a6725dbf92925"),
        File("tokens.json", 33449, "bb6d45fe0d6d5c3c5df0fb1a07c654b54039d4c664da84c347b8314b37d5b7e5"),
    ]

    public static var size: Int64 { all.reduce(0) { $0 + $1.size } }

    public enum Failure: Error { case answer(Int), changed(String) }

    /// Whether everything is in `folder`.
    public static func present(in folder: URL) -> Bool {
        all.allSatisfy { size(of: folder.appendingPathComponent($0.path)) == $0.size }
    }

    /// Downloads what `folder` does not have yet; `progress` gets the share that is there (0...1). Cancelling the task
    /// keeps the files that are complete.
    public static func download(to folder: URL, progress: @escaping @Sendable (Double) -> Void) async throws {
        var done: Int64 = 0
        for file in all {
            let to = folder.appendingPathComponent(file.path)
            if size(of: to) != file.size {
                let before = done
                let temporary = try await fetch(file) { progress(Double(before + $0) / Double(size)) }
                defer { try? FileManager.default.removeItem(at: temporary) }
                guard try sha256(of: temporary) == file.sha256 else { throw Failure.changed(file.path) }
                try FileManager.default.createDirectory(at: to.deletingLastPathComponent(), withIntermediateDirectories: true)
                try? FileManager.default.removeItem(at: to)
                try FileManager.default.moveItem(at: temporary, to: to)
            }
            done += file.size
            progress(Double(done) / Double(size))
        }
    }

    /// One file, going on where it stopped when the connection breaks.
    private static func fetch(_ file: File, received: @escaping @Sendable (Int64) -> Void) async throws -> URL {
        var rest: Data?, tries = 0
        while true {
            do {
                return try await Transfer(received: received).run(source.appendingPathComponent(file.path), resuming: rest)
            } catch let error as URLError where error.code != .cancelled && tries < 20 {
                tries += 1
                rest = error.downloadTaskResumeData
                try await Task.sleep(for: .seconds(min(tries, 5)))
            }
        }
    }

    static func sha256(of file: URL) throws -> String {
        let handle = try FileHandle(forReadingFrom: file)
        defer { try? handle.close() }
        var hash = SHA256()
        while let part = try handle.read(upToCount: 4 << 20), !part.isEmpty { hash.update(data: part) }
        return hash.finalize().map { String(format: "%02x", $0) }.joined()
    }

    private static func size(of file: URL) -> Int64? {
        (try? FileManager.default.attributesOfItem(atPath: file.path))?[.size] as? Int64
    }
}

/// One download with its progress.
private final class Transfer: NSObject, URLSessionDownloadDelegate, @unchecked Sendable {
    private let received: @Sendable (Int64) -> Void
    private var waiting: CheckedContinuation<URL, Error>?
    private var result: Result<URL, Error>?

    init(received: @escaping @Sendable (Int64) -> Void) { self.received = received }

    func run(_ url: URL, resuming rest: Data?) async throws -> URL {
        let session = URLSession(configuration: .ephemeral, delegate: self, delegateQueue: nil)
        defer { session.finishTasksAndInvalidate() }
        let task = rest.map { session.downloadTask(withResumeData: $0) } ?? session.downloadTask(with: url)
        return try await withTaskCancellationHandler {
            try await withCheckedThrowingContinuation {
                waiting = $0
                task.resume()
            }
        } onCancel: {
            task.cancel()
        }
    }

    func urlSession(_: URLSession, downloadTask _: URLSessionDownloadTask, didWriteData _: Int64,
                    totalBytesWritten: Int64, totalBytesExpectedToWrite _: Int64) {
        received(totalBytesWritten)
    }

    func urlSession(_: URLSession, downloadTask task: URLSessionDownloadTask, didFinishDownloadingTo location: URL) {
        let status = (task.response as? HTTPURLResponse)?.statusCode ?? 0
        guard (200..<300).contains(status) else { return result = .failure(AccurateFiles.Failure.answer(status)) }
        // the file is gone when this returns
        let kept = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        result = Result { try FileManager.default.moveItem(at: location, to: kept) }.map { kept }
    }

    func urlSession(_: URLSession, task _: URLSessionTask, didCompleteWithError error: Error?) {
        waiting?.resume(with: error.map { .failure($0) } ?? result ?? .failure(URLError(.unknown)))
        waiting = nil
    }
}
