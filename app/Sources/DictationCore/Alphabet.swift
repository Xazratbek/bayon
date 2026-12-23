import Foundation

/// The alphabet Uzbek text is written in. The engine does the writing (`src/alphabet.rs`), which knows these names.
public enum Alphabet: String, CaseIterable, Identifiable, Sendable {
    /// sh, ch, o', g': what most people type.
    case old = "eski"
    /// ş, ç, ö, ğ
    case new = "yangi"
    /// ш, ч, ў, ғ
    case cyrillic = "kirill"

    public var id: String { rawValue }
    public static let key = "alphabet"

    /// The one chosen in the settings; old when nothing was chosen.
    public static var chosen: Alphabet {
        UserDefaults.standard.string(forKey: key).flatMap(Alphabet.init(rawValue:)) ?? .old
    }

    public var title: String {
        switch self {
        case .old: "Eski lotin: sh, ch, o', g'"
        case .new: "Yangi lotin: ş, ç, ö, ğ"
        case .cyrillic: "Кирилл: ш, ч, ў, ғ"
        }
    }
}
