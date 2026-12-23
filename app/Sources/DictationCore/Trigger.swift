import Foundation

/// How Option starts and ends dictation.
public enum Trigger: String, CaseIterable, Identifiable, Sendable {
    /// Speak while it is held.
    case hold = "bosib"
    /// Press and let go, speak, press again.
    case tap = "bosib-qoyib"

    public var id: String { rawValue }
    public static let key = "trigger"

    public static var chosen: Trigger {
        UserDefaults.standard.string(forKey: key).flatMap(Trigger.init(rawValue:)) ?? .hold
    }

    public var title: String {
        switch self {
        case .hold: "Option’ni bosib turib"
        case .tap: "Option’ni bosib qo‘yib"
        }
    }

    /// One line on how to dictate, for the menu.
    public var hint: String {
        switch self {
        case .hold: "Option’ni bosib turib gapiring"
        case .tap: "Option’ni bir marta bosib gapiring, yana bossangiz tugaydi"
        }
    }
}

/// What the keyboard and the mouse mean for dictation. Option alone is ours; with any other key it is a normal
/// shortcut or a special character.
public struct TriggerLogic: Sendable {
    public enum Event: Sendable {
        case optionDown, optionUp, otherModifier, key, escape, click
        /// Option has been down for a moment.
        case held
    }

    public enum Action: Equatable, Sendable {
        case none, start, stop, cancel
        /// The user went on by hand while words were being typed: end, and touch the field no more.
        case interrupt
    }

    /// A longer press of Option is not a tap.
    static let longestTap: TimeInterval = 0.5

    public var trigger = Trigger.hold
    /// The words are being typed into a field: the user's own keys and clicks have to end it.
    public var typesLive = false
    /// When Option went down, nil when it is up or was used with something else.
    private var down: TimeInterval?

    public init() {}

    public mutating func handle(_ event: Event, at time: TimeInterval, recording: Bool) -> Action {
        switch event {
        case .optionDown:
            down = time
            return .none
        case .held:
            return trigger == .hold && down != nil && !recording ? .start : .none
        case .optionUp:
            let began = down
            down = nil
            if trigger == .hold { return recording ? .stop : .none }
            guard let began, time - began <= Self.longestTap else { return .none }
            return recording ? .stop : .start
        case .otherModifier, .key:
            down = nil
            guard recording else { return .none }
            if trigger == .hold { return .cancel }
            return typesLive && event == .key ? .interrupt : .none
        case .escape:
            down = nil
            return recording ? .cancel : .none
        case .click:
            return recording && typesLive ? .interrupt : .none
        }
    }
}
