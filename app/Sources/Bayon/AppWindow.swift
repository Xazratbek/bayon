import AppKit
import SwiftUI

/// A normal window of a menu-bar app: while one is open the app is in the Dock and in Cmd-Tab.
@MainActor
final class AppWindow: NSObject, NSWindowDelegate {
    private static var open = Set<ObjectIdentifier>()
    private let window: NSWindow

    init(_ view: some View, title: String, size: NSSize, name: String) {
        window = NSWindow(contentRect: NSRect(origin: .zero, size: size),
                          styleMask: [.titled, .closable, .miniaturizable, .resizable, .fullSizeContentView],
                          backing: .buffered, defer: false)
        super.init()
        window.contentViewController = NSHostingController(rootView: view)
        window.title = title
        window.toolbarStyle = .unified
        window.isReleasedWhenClosed = false
        window.setContentSize(size)
        window.center()
        // keeps the size and place the user chose
        window.setFrameAutosaveName(name)
        window.delegate = self
    }

    /// Checks from the command line (`--background`) show the window without taking focus from the user's app.
    static let background = CommandLine.arguments.contains("--background")

    func show() {
        Self.open.insert(ObjectIdentifier(self))
        if Self.background {
            window.orderBack(nil)
            return
        }
        NSApp.setActivationPolicy(.regular)
        NSApp.activate(ignoringOtherApps: true)
        window.makeKeyAndOrderFront(nil)
    }

    /// Back to the menu bar only, once no window is open.
    static func leaveDockIfDone() {
        if open.isEmpty { NSApp.setActivationPolicy(.accessory) }
    }

    func windowWillClose(_ notification: Notification) {
        Self.open.remove(ObjectIdentifier(self))
        DispatchQueue.main.async { Self.leaveDockIfDone() }
    }
}
