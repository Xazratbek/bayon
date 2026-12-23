import Accurate
import Foundation

/// The optional accurate model: whether it is here, downloading or switched on. It writes the final text again when a
/// recording ends.
@MainActor
final class AccurateState: ObservableObject {
    enum Status: Equatable {
        case absent, downloading(Double), loading, ready
        case failed(String)
    }

    static let key = "accurateModel"
    /// Off: only for noisy recordings.
    static let alwaysKey = "accurateAlways"
    static let megabytes = Int(AccurateFiles.size / 1_000_000)

    @Published private(set) var status = Status.absent
    private(set) var model: AccurateModel?
    /// Called when the model came or went.
    var changed: () -> Void = {}
    private var work: Task<Void, Never>?

    private let folder = ProcessInfo.processInfo.environment["BAYON_ACCURATE"].map { URL(fileURLWithPath: $0) }
        ?? FileManager.default.homeDirectoryForCurrentUser.appendingPathComponent("Library/Application Support/Bayon/Accurate")

    var on: Bool { UserDefaults.standard.object(forKey: Self.key) as? Bool ?? true }
    var always: Bool { UserDefaults.standard.bool(forKey: Self.alwaysKey) }

    /// Loads it when it is here and wanted, else lets it go.
    func apply() {
        guard work == nil else { return }
        guard AccurateFiles.present(in: folder) else { return set(nil, .absent) }
        guard on else { return set(nil, .ready) }
        guard model == nil else { return }
        status = .loading
        let folder = folder
        work = Task {
            let model = await Task.detached(priority: .userInitiated) { () -> AccurateModel? in
                do {
                    let model = try AccurateModel(folder: folder)
                    // the first use prepares the model for this Mac, which takes seconds
                    _ = try model.transcribe([Float](repeating: 0, count: 16_000), language: "uz")
                    return model
                } catch {
                    Log.write("accurate model: \(error)")
                    return nil
                }
            }.value
            work = nil
            Log.write("accurate model loaded: \(model != nil)")
            set(model, model == nil ? .failed("Model ochilmadi. O‘chirib, qayta yuklab oling.") : .ready)
            // switched off meanwhile
            if model != nil, !on { apply() }
        }
    }

    func download() {
        guard work == nil else { return }
        status = .downloading(0)
        let folder = folder
        work = Task {
            do {
                try await AccurateFiles.download(to: folder) { share in
                    Task { @MainActor in if case .downloading = self.status { self.status = .downloading(share) } }
                }
                work = nil
                UserDefaults.standard.set(true, forKey: Self.key)
                apply()
            } catch {
                work = nil
                Log.write("accurate model: \(error)")
                status = Task.isCancelled ? .absent : .failed("Yuklab bo‘lmadi. Internetni tekshirib, qayta urinib ko‘ring.")
            }
        }
    }

    func cancel() { work?.cancel() }

    func remove() {
        guard work == nil else { return }
        try? FileManager.default.removeItem(at: folder)
        set(nil, .absent)
    }

    private func set(_ model: AccurateModel?, _ status: Status) {
        self.model = model
        self.status = status
        changed()
    }
}
