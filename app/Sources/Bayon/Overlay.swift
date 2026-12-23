import AppKit
import SwiftUI

final class OverlayPanel: NSPanel {
    /// Only while the user may edit the text in the box; the app in front stays in front.
    var takesKeyboard = false
    override var canBecomeKey: Bool { takesKeyboard }
    override var canBecomeMain: Bool { false }
}

/// The panel under the notch while you speak.
@MainActor
final class OverlayController {
    private var panel: OverlayPanel?
    private let model = OverlayModel()
    private let size = NSSize(width: 600, height: 380)
    private var monitors: [Any] = []

    func show(state: AppState) {
        let panel = self.panel ?? makePanel(state: state)
        self.panel = panel
        if panel.takesKeyboard { giveKeyboardBack(panel) }
        watchPointer()
        place(panel)
        panel.orderFrontRegardless()
        // the panel has to be there before its content can grow
        DispatchQueue.main.async { self.model.visible = true }
    }

    /// Clicks go through the panel, except on the companion itself (its stop button):
    /// the page under the empty part of the panel stays usable.
    private func watchPointer() {
        guard monitors.isEmpty else { return }
        monitors.append(NSEvent.addGlobalMonitorForEvents(matching: [.mouseMoved, .leftMouseDragged]) { [weak self] _ in
            Task { @MainActor in self?.updateClicks() }
        } as Any)
        monitors.append(NSEvent.addLocalMonitorForEvents(matching: [.mouseMoved]) { [weak self] e in
            self?.updateClicks()
            return e
        } as Any)
    }

    private func updateClicks() {
        panel?.ignoresMouseEvents = !covers(NSEvent.mouseLocation)
    }

    /// `point` (on the screen) is on the companion.
    func covers(_ point: NSPoint) -> Bool {
        guard let panel, model.visible else { return false }
        // SwiftUI's frames have a top-left origin in the panel
        let p = CGPoint(x: point.x - panel.frame.minX, y: panel.frame.maxY - point.y)
        return model.hit.insetBy(dx: -4, dy: -4).contains(p)
    }

    func takeKeyboard() {
        guard let panel else { return }
        panel.takesKeyboard = true
        panel.ignoresMouseEvents = false
        panel.makeKey()
    }

    private func giveKeyboardBack(_ panel: OverlayPanel) {
        panel.takesKeyboard = false
        panel.orderOut(nil)
    }

    /// At once, so that the app in front has the keyboard again.
    func hideNow() {
        model.visible = false
        if let panel { giveKeyboardBack(panel) }
    }

    func hide() {
        model.visible = false
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.45) { [weak self] in
            guard let self, !self.model.visible else { return }
            self.panel?.orderOut(nil)
        }
    }

    private func place(_ panel: NSPanel) {
        let mouse = NSEvent.mouseLocation
        guard let s = NSScreen.screens.first(where: { $0.frame.contains(mouse) }) ?? NSScreen.main else { return }
        let bar = s.frame.maxY - s.visibleFrame.maxY
        if s.safeAreaInsets.top > 0, let left = s.auxiliaryTopLeftArea, let right = s.auxiliaryTopRightArea {
            model.notch = CGSize(width: s.frame.width - left.width - right.width, height: s.safeAreaInsets.top)
        } else {
            model.notch = nil
        }
        model.barHeight = bar
        panel.setFrame(NSRect(x: s.frame.midX - size.width / 2, y: s.frame.maxY - size.height,
                              width: size.width, height: size.height), display: true)
    }

    private func makePanel(state: AppState) -> OverlayPanel {
        let p = OverlayPanel(contentRect: NSRect(origin: .zero, size: size),
                             styleMask: [.borderless, .nonactivatingPanel],
                             backing: .buffered, defer: false)
        p.isOpaque = false
        p.backgroundColor = .clear
        p.hasShadow = false
        p.level = NSWindow.Level(rawValue: Int(CGShieldingWindowLevel()))
        p.ignoresMouseEvents = true
        p.hidesOnDeactivate = false
        p.sharingType = CommandLine.arguments.contains("--debug") ? .readOnly : .none
        p.collectionBehavior = [.stationary, .canJoinAllSpaces, .fullScreenAuxiliary, .ignoresCycle]
        p.contentView = NSHostingView(rootView: OverlayView(state: state, model: model))
        return p
    }
}

@MainActor
final class OverlayModel: ObservableObject {
    @Published var visible = false
    /// Size of the hardware notch, nil on a screen without one.
    var notch: CGSize?
    var barHeight: CGFloat = 0
    /// Where the companion is drawn, in the panel (top-left origin): the only part that takes clicks.
    var hit: CGRect = .zero
}
