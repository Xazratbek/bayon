import AppKit
import ApplicationServices
import DictationCore

/// Types the words into the focused field while they are being recognized, and corrects them there. Only the end that
/// changed is typed again. Native fields take the text through Accessibility, where nothing "corrects" it on the way;
/// web pages, terminals and the rest get key presses.
final class LiveTyper: @unchecked Sendable {
    /// Marks our own key presses, so that they do not count as the user's.
    static let tag: Int64 = 0x757A

    private let queue = DispatchQueue(label: "uzstt.typer", qos: .userInteractive)
    private let lock = NSLock()
    private var stopped = false
    /// Asks for the newest text only: older ones waiting in the queue are skipped.
    private var newest = 0

    // on `queue`
    private var typed = ""
    private var pid: pid_t = 0
    private var field: AXUIElement?
    /// Where our text begins in `field` (UTF-16), nil when we use key presses.
    private var start: Int?

    /// Into the app in front; `target` is only for checks from the command line.
    func begin(target: pid_t? = nil) {
        lock.withLock { stopped = false; newest = 0 }
        let pid = target ?? NSWorkspace.shared.frontmostApplication?.processIdentifier ?? 0
        queue.async {
            self.typed = ""
            self.pid = pid
            self.field = Self.focusedField(pid)
            self.start = self.field.flatMap(Self.selection)?.location
            Log.write("live typing: \(self.start == nil ? "keys" : "accessibility")")
        }
    }

    /// False once the user has gone on by hand or to another app: the field is not ours any more.
    var working: Bool { lock.withLock { !stopped } }

    func stop() { lock.withLock { stopped = true } }

    /// Makes what we typed read `text`. `done` comes on the main queue when it is there.
    func write(_ text: String, inFront: pid_t?, done: (() -> Void)? = nil) {
        let mine = lock.withLock { newest += 1; return newest }
        queue.async {
            defer { if let done { DispatchQueue.main.async(execute: done) } }
            if let inFront, inFront != self.pid { self.stop() }
            guard self.lock.withLock({ !self.stopped && (done != nil || self.newest == mine) }) else { return }
            let edit = LiveEdit(from: self.typed, to: text)
            guard edit.erase > 0 || !edit.type.isEmpty else { return }
            if self.start != nil, !self.replace(edit) {
                // nothing was changed in the field: key presses from now on
                self.start = nil
            }
            if self.start == nil { self.press(edit) }
            self.typed = text
        }
    }

    // MARK: - Accessibility

    private static func focusedField(_ pid: pid_t) -> AXUIElement? {
        let app = AXUIElementCreateApplication(pid)
        AXUIElementSetMessagingTimeout(app, 0.3)
        guard let field = value(app, kAXFocusedUIElementAttribute), CFGetTypeID(field) == AXUIElementGetTypeID() else { return nil }
        let element = field as! AXUIElement
        AXUIElementSetMessagingTimeout(element, 0.3)
        // browsers and Electron say yes to a change and then ignore it, or do it later
        var names: CFArray?
        AXUIElementCopyAttributeNames(element, &names)
        let web = (names as? [String])?.contains { $0.hasPrefix("AXDOM") } ?? false
        var settable = DarwinBoolean(false)
        AXUIElementIsAttributeSettable(element, kAXSelectedTextAttribute as CFString, &settable)
        return !web && settable.boolValue ? element : nil
    }

    private static func value(_ e: AXUIElement, _ name: String) -> CFTypeRef? {
        var v: CFTypeRef?
        return AXUIElementCopyAttributeValue(e, name as CFString, &v) == .success ? v : nil
    }

    private static func selection(_ e: AXUIElement) -> CFRange? {
        guard let v = value(e, kAXSelectedTextRangeAttribute), CFGetTypeID(v) == AXValueGetTypeID() else { return nil }
        var range = CFRange()
        return AXValueGetValue(v as! AXValue, .cfRange, &range) ? range : nil
    }

    /// False when the field did not take it.
    private func replace(_ edit: LiveEdit) -> Bool {
        guard let field, let start, let now = Self.selection(field) else { return false }
        let end = start + typed.utf16.count
        // before the first words the user's own selection is still there, and is replaced
        if !typed.isEmpty {
            guard now.location == end, now.length == 0 else {
                // the cursor was moved: not ours any more
                stop()
                return true
            }
            var range = CFRange(location: end - String(typed.suffix(edit.erase)).utf16.count, length: 0)
            range.length = end - range.location
            guard let v = AXValueCreate(.cfRange, &range) else { return false }
            if range.length > 0 { AXUIElementSetAttributeValue(field, kAXSelectedTextRangeAttribute as CFString, v) }
        }
        guard AXUIElementSetAttributeValue(field, kAXSelectedTextAttribute as CFString, edit.type as CFString) == .success else {
            return false
        }
        let expected = end - String(typed.suffix(edit.erase)).utf16.count + edit.type.utf16.count
        return Self.selection(field)?.location == expected
    }

    // MARK: - Key presses

    private func press(_ edit: LiveEdit) {
        for _ in 0..<edit.erase { key(51, nil) }
        // one event carries about 20 UTF-16 units
        var piece: [UInt16] = []
        for c in edit.type {
            let units = Array(String(c).utf16)
            if piece.count + units.count > 20 { key(0, piece); piece = [] }
            piece += units
        }
        if !piece.isEmpty { key(0, piece) }
    }

    private func key(_ code: CGKeyCode, _ text: [UInt16]?) {
        guard working else { return }
        for down in [true, false] {
            guard let e = CGEvent(keyboardEventSource: CGEventSource(stateID: .privateState), virtualKey: code, keyDown: down) else { return }
            if let text { e.keyboardSetUnicodeString(stringLength: text.count, unicodeString: text) }
            // Option is held down while dictating: with it Delete would take whole words
            e.flags = []
            e.setIntegerValueField(.eventSourceUserData, value: Self.tag)
            e.postToPid(pid)
        }
        // some apps lose events that come all at once
        usleep(1_500)
    }
}
