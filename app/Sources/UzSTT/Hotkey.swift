import AppKit
import CoreGraphics

/// Hold Option alone = dictation. Any other key or modifier meanwhile means a normal shortcut, so we step aside.
final class HotkeyMonitor {
    var onStart: (() -> Void)?
    var onStop: (() -> Void)?
    var onCancel: (() -> Void)?
    /// Hold time before dictation starts, so a quick Option tap does nothing.
    var holdDelay: TimeInterval = 0.12

    private var tap: CFMachPort?
    private var optionDown = false
    private var recording = false
    private var pending: DispatchWorkItem?

    /// False when macOS does not allow it yet (Input Monitoring).
    @discardableResult
    func start() -> Bool {
        guard tap == nil else { return true }
        let mask = CGEventMask(1 << CGEventType.flagsChanged.rawValue)
            | CGEventMask(1 << CGEventType.keyDown.rawValue)
        let callback: CGEventTapCallBack = { _, type, event, refcon in
            guard let refcon else { return Unmanaged.passUnretained(event) }
            let me = Unmanaged<HotkeyMonitor>.fromOpaque(refcon).takeUnretainedValue()
            me.handle(type: type, event: event)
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
        switch type {
        case .tapDisabledByTimeout, .tapDisabledByUserInput:
            if let tap { CGEvent.tapEnable(tap: tap, enable: true) }
        case .keyDown:
            // Option+key is a shortcut or a special character, not dictation
            cancel()
        case .flagsChanged:
            let f = event.flags
            let option = f.contains(.maskAlternate)
            let others = f.intersection([.maskCommand, .maskShift, .maskControl, .maskSecondaryFn])
            if !option {
                optionDown = false
                pending?.cancel()
                pending = nil
                if recording {
                    recording = false
                    onStop?()
                }
            } else if !others.isEmpty {
                // Option has to be released first: letting go of Command in Command+Option starts nothing
                optionDown = true
                cancel()
            } else if !optionDown {
                optionDown = true
                let work = DispatchWorkItem { [weak self] in
                    guard let self, self.optionDown else { return }
                    self.recording = true
                    self.onStart?()
                }
                pending = work
                DispatchQueue.main.asyncAfter(deadline: .now() + holdDelay, execute: work)
            }
        default: break
        }
    }

    private func cancel() {
        pending?.cancel()
        pending = nil
        if recording {
            recording = false
            onCancel?()
        }
    }
}
