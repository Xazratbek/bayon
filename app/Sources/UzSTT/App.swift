import AppKit
import AVFoundation
import DictationCore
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
    private let hint = NSMenuItem(title: "", action: nil, keyEquivalent: "")
    private var submenus: [NSMenu] = []

    func applicationDidFinishLaunching(_ n: Notification) {
        NSApp.mainMenu = editMenu()
        // a look at the UI from the command line: no microphone, hotkey or menu
        if has("--quiet") {
            state.start(quiet: true)
            if has("--settings") { showSettings(SettingsTab(rawValue: argument("--settings") ?? "") ?? .general) }
            if let text = argument("--overlay") { state.showOverlay(text) }
            if let text = argument("--review") { state.showOverlay(text, review: true) }
            if let file = argument("--say") {
                DispatchQueue.main.asyncAfter(deadline: .now() + 2) { self.state.say(file, into: self.argument("--type-into")) }
            }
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
        menu.delegate = self
        hint.isEnabled = false
        menu.addItem(hint)
        menu.addItem(.separator())
        menu.addItem(choices("Gapirish", "hand.tap", Trigger.key, Trigger.allCases.map { ($0.title, $0.rawValue) }))
        menu.addItem(choices("Matn", "text.cursor", Delivery.key, Delivery.allCases.map { ($0.title, $0.rawValue) }))
        menu.addItem(choices("Alifbo", "character", Alphabet.key, Alphabet.allCases.map { ($0.title, $0.rawValue) }))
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

    /// A submenu that sets the setting `key`; the pane in the settings has the same choices.
    private func choices(_ title: String, _ symbol: String, _ key: String, _ values: [(String, String)]) -> NSMenuItem {
        let sub = NSMenu(title: key)
        sub.autoenablesItems = false
        for (title, value) in values {
            let item = NSMenuItem(title: title, action: #selector(choose(_:)), keyEquivalent: "")
            item.target = self
            item.representedObject = value
            sub.addItem(item)
        }
        submenus.append(sub)
        let item = NSMenuItem(title: title, action: nil, keyEquivalent: "")
        item.image = NSImage(systemSymbolName: symbol, accessibilityDescription: nil)
        item.submenu = sub
        return item
    }

    @objc private func choose(_ item: NSMenuItem) {
        guard let key = item.menu?.title else { return }
        UserDefaults.standard.set(item.representedObject, forKey: key)
    }

    /// Never seen (the app has no menu bar of its own), but without it ⌘C, ⌘V and ⌘Z do nothing in our text fields.
    private func editMenu() -> NSMenu {
        let edit = NSMenu(title: "Tahrirlash")
        for (title, action, key) in [
            ("Bekor qilish", "undo:", "z"), ("Kesish", "cut:", "x"), ("Nusxalash", "copy:", "c"),
            ("Qo‘yish", "paste:", "v"), ("Hammasini tanlash", "selectAll:", "a"),
        ] {
            edit.addItem(NSMenuItem(title: title, action: Selector((action)), keyEquivalent: key))
        }
        let main = NSMenu()
        for sub in [NSMenu(), edit] {
            let item = NSMenuItem()
            item.submenu = sub
            main.addItem(item)
        }
        return main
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

extension AppDelegate: NSMenuDelegate {
    func menuNeedsUpdate(_ menu: NSMenu) {
        hint.title = Trigger.chosen.hint
        let chosen = [Trigger.key: Trigger.chosen.rawValue, Delivery.key: Delivery.chosen.rawValue,
                      Alphabet.key: Alphabet.chosen.rawValue]
        for sub in submenus {
            for item in sub.items { item.state = item.representedObject as? String == chosen[sub.title] ? .on : .off }
        }
    }
}
