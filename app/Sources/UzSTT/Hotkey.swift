import AppKit
import CoreGraphics
import DictationCore

/// Listens to Option, and to the keys and clicks that end dictation. What they mean is in `TriggerLogic`.
@MainActor
final class HotkeyMonitor {
    var onAction: ((TriggerLogic.Action) -> Void)?
    var isRecording: () -> Bool = { false }
    /// A click here is on our own buttons.
    var isOurs: (NSPoint) -> Bool = { _ in false }
    /// Hold time before dictation starts, so a quick Option tap does nothing.
    private let holdDelay: TimeInterval = 0.12

    private var tap: CFMachPort?
    private var logic = TriggerLogic()
    private var optionDown = false
    private var presses = 0

    /// False when macOS does not allow it yet (Input Monitoring).
    @discardableResult
    func start() -> Bool {
        guard tap == nil else { return true }
        let types: [CGEventType] = [.flagsChanged, .keyDown, .leftMouseDown, .rightMouseDown]
        let mask = types.reduce(CGEventMask(0)) { $0 | CGEventMask(1 << $1.rawValue) }
        let callback: CGEventTapCallBack = { _, type, event, refcon in
            guard let refcon else { return Unmanaged.passUnretained(event) }
            // the tap's source is on the main run loop
            MainActor.assumeIsolated {
                Unmanaged<HotkeyMonitor>.fromOpaque(refcon).takeUnretainedValue().handle(type: type, event: event)
            }
            return Unmanaged.passUnretained(event)
        }
        guard let tap = CGEvent.tapCreate(
            tap: .cgSessionEventTap, place: .headInsertEventTap, options: .listenOnly,
            eventsOfInterest: mask, callback: callback,
            userInfo: Unmanaged.passUnretained(self).toOpaque())
        else { return false }
        self.tap = tap
        let source = CFMachPortCreateRunLoopSource(nil, tap, 0)
        CFRunLoopAddSource(CFRunLoopGetMain(), source, .commonModes)
        CGEvent.tapEnable(tap: tap, enable: true)
        return true
    }

    private func handle(type: CGEventType, event: CGEvent) {
        guard event.getIntegerValueField(.eventSourceUserData) != LiveTyper.tag else { return }
        switch type {
        case .tapDisabledByTimeout, .tapDisabledByUserInput:
            if let tap { CGEvent.tapEnable(tap: tap, enable: true) }
        case .keyDown:
            send(event.getIntegerValueField(.keyboardEventKeycode) == 53 ? .escape : .key)
        case .leftMouseDown, .rightMouseDown:
            if !isOurs(NSEvent.mouseLocation) { send(.click) }
        case .flagsChanged:
            let f = event.flags
            let option = f.contains(.maskAlternate)
            let others = f.intersection([.maskCommand, .maskShift, .maskControl, .maskSecondaryFn])
            if !option {
                if optionDown { send(.optionUp) }
                optionDown = false
            } else if !others.isEmpty {
                // Option has to be released first: letting go of Command in Command+Option starts nothing
                optionDown = true
                send(.otherModifier)
            } else if !optionDown {
                optionDown = true
                presses += 1
                let press = presses
                send(.optionDown)
                DispatchQueue.main.asyncAfter(deadline: .now() + holdDelay) { [weak self] in
                    guard let self, self.presses == press else { return }
                    self.send(.held)
                }
            }
        default: break
        }
    }

    private func send(_ event: TriggerLogic.Event) {
        logic.trigger = .chosen
        logic.typesLive = Delivery.chosen == .live
        let action = logic.handle(event, at: ProcessInfo.processInfo.systemUptime, recording: isRecording())
        if action != .none { onAction?(action) }
    }
}
