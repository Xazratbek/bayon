import AppKit
import Combine
import Sparkle

/// Updates of a released app (Sparkle). A build without a feed address and a key (`app/release.conf`) has no updater.
@MainActor
final class UpdaterManager: NSObject, ObservableObject, SPUStandardUserDriverDelegate {
    static let shared = UpdaterManager()

    @Published private(set) var canCheck = false
    private var controller: SPUStandardUpdaterController?

    var available: Bool { controller != nil }

    var automatic: Bool {
        get { controller?.updater.automaticallyChecksForUpdates ?? false }
        set {
            objectWillChange.send()
            controller?.updater.automaticallyChecksForUpdates = newValue
        }
    }

    private override init() {
        super.init()
        let info = Bundle.main.infoDictionary ?? [:]
        guard ["SUFeedURL", "SUPublicEDKey"].allSatisfy({ (info[$0] as? String)?.isEmpty == false }) else { return }
        let c = SPUStandardUpdaterController(startingUpdater: false, updaterDelegate: nil, userDriverDelegate: self)
        c.updater.publisher(for: \.canCheckForUpdates).assign(to: &$canCheck)
        controller = c
    }

    func start() { controller?.startUpdater() }

    /// A menu bar app has to come to the front, or the update window stays behind the others.
    func check() {
        NSApp.setActivationPolicy(.regular)
        NSApp.activate(ignoringOtherApps: true)
        controller?.checkForUpdates(nil)
    }

    nonisolated func standardUserDriverWillFinishUpdateSession() {
        Task { @MainActor in AppWindow.leaveDockIfDone() }
    }
}
