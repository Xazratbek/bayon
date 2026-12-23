import AppKit
import AVFoundation
import SwiftUI

@main
struct Main {
    static func main() {
        let app = NSApplication.shared
        let delegate = AppDelegate()
        app.delegate = delegate
        app.setActivationPolicy(.accessory)
        app.run()
    }
}

@MainActor
final class AppDelegate: NSObject, NSApplicationDelegate {
    private let state = AppState()
    private var statusItem: NSStatusItem?
    private var settingsWindow: AppWindow?

    func applicationDidFinishLaunching(_ n: Notification) {
        // a look at the UI from the command line: no microphone, hotkey or menu
        if has("--quiet") {
            state.start(quiet: true)
            if has("--settings") { showSettings(SettingsTab(rawValue: argument("--settings") ?? "") ?? .general) }
            if let text = argument("--overlay") { state.showOverlay(text) }
            return
        }
        makeMenu()
        state.start()
        UpdaterManager.shared.start()
        // no system prompts at launch: if something is missing, show the settings instead
        let missing = !Inserter.hasAccessibility || !CGPreflightListenEventAccess()
            || AVCaptureDevice.authorizationStatus(for: .audio) != .authorized
        if missing { showSettings(.permissions) } else if has("--settings") { showSettings(.general) }
    }

    private func makeMenu() {
        let menu = NSMenu()
        menu.autoenablesItems = false
        let hint = NSMenuItem(title: "Option’ni bosib turib gapiring", action: nil, keyEquivalent: "")
        hint.isEnabled = false
        menu.addItem(hint)
        menu.addItem(.separator())
        let settings = NSMenuItem(title: "Sozlamalar…", action: #selector(openSettings), keyEquivalent: ",")
        settings.target = self
        settings.image = NSImage(systemSymbolName: "gearshape", accessibilityDescription: nil)
        menu.addItem(settings)
        if UpdaterManager.shared.available {
            let update = NSMenuItem(title: "Yangilanishni tekshirish…", action: #selector(checkUpdates), keyEquivalent: "")
            update.target = self
            update.image = NSImage(systemSymbolName: "arrow.down.circle", accessibilityDescription: nil)
            menu.addItem(update)
        }
        menu.addItem(NSMenuItem(title: "Chiqish", action: #selector(NSApplication.terminate(_:)), keyEquivalent: "q"))
        statusItem = NSStatusBar.system.statusItem(withLength: NSStatusItem.squareLength)
        let image = NSImage(systemSymbolName: "waveform", accessibilityDescription: "UzSTT")
        image?.isTemplate = true
        statusItem?.button?.image = image
        statusItem?.menu = menu
    }

    @objc private func openSettings() { showSettings(.general) }
    @objc private func checkUpdates() { UpdaterManager.shared.check() }

    private func showSettings(_ tab: SettingsTab) {
        let w = settingsWindow ?? AppWindow(SettingsView(state: state, tab: tab), title: "Sozlamalar",
                                            size: NSSize(width: 700, height: 560), name: "UzSTTSettings")
        settingsWindow = w
        w.show()
    }

    private func has(_ flag: String) -> Bool { CommandLine.arguments.contains(flag) }

    private func argument(_ flag: String) -> String? {
        let a = CommandLine.arguments
        guard let i = a.firstIndex(of: flag), i + 1 < a.count else { return nil }
        return a[i + 1]
    }
}
