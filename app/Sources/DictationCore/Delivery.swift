import Foundation

/// Where the words go.
public enum Delivery: String, CaseIterable, Identifiable, Sendable {
    /// Into the field with the cursor, once the user has finished speaking.
    case end = "oxirida"
    /// Into the field while the user speaks.
    case live = "jonli"
    /// Into a box on the screen first; into the field when the user agrees.
    case confirm = "tasdiq"
    case clipboard = "bufer"

    public var id: String { rawValue }
    public static let key = "delivery"

    public static var chosen: Delivery { chosen(in: .standard) }

    public static func chosen(in defaults: UserDefaults) -> Delivery {
        if let d = defaults.string(forKey: key).flatMap(Delivery.init(rawValue:)) { return d }
        // the switch of version 0.1
        return defaults.object(forKey: "insertText") as? Bool == false ? .clipboard : .end
    }

    public var title: String {
        switch self {
        case .end: "Gapirib bo‘lgach kiritish"
        case .live: "Gapirayotganda jonli yozish"
        case .confirm: "Avval ko‘rsatib, ✓ bosilganda kiritish"
        case .clipboard: "Faqat buferga nusxalash"
        }
    }
}

/// What turns one text into the next at the cursor: so many characters erased, then this typed.
public struct LiveEdit: Equatable, Sendable {
    public let erase: Int
    public let type: String

    public init(from old: String, to new: String) {
        let same = zip(old, new).prefix { $0 == $1 }.count
        erase = old.count - same
        type = String(new.dropFirst(same))
    }
}
