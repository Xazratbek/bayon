import Foundation

/// The Uzbek Latin letters the recognizer writes (ş ç ö ğ) or the ones in everyday use (sh ch o' g').
public enum Alphabet: String, CaseIterable, Identifiable, Sendable {
    /// sh, ch, o', g': what most people type.
    case old = "eski"
    /// ş, ç, ö, ğ: what the recognizer writes, left as it is.
    case new = "yangi"

    public var id: String { rawValue }
    public static let key = "alphabet"

    /// The one chosen in the settings; old when nothing was chosen.
    public static var chosen: Alphabet {
        UserDefaults.standard.string(forKey: key).flatMap(Alphabet.init(rawValue:)) ?? .old
    }

    public func write(_ text: String) -> String {
        guard self == .old, text.contains(where: { Self.letters[$0] != nil }) else { return text }
        let chars = Array(text)
        var out = ""
        out.reserveCapacity(text.utf8.count + 8)
        for (i, c) in chars.enumerated() {
            guard let (first, second) = Self.letters[c] else { out.append(c); continue }
            out.append(first)
            // all capitals ("ŞAHAR") keep the second letter capital too; "Şahar" does not
            let next = i + 1 < chars.count ? chars[i + 1] : " "
            let previous = i > 0 ? chars[i - 1] : " "
            let shout = c.isUppercase && (next.isUppercase || (!next.isLetter && previous.isUppercase))
            out.append(contentsOf: shout ? second.uppercased() : second)
        }
        return out
    }

    private static let letters: [Character: (String, String)] = [
        "ş": ("s", "h"), "Ş": ("S", "h"),
        "ç": ("c", "h"), "Ç": ("C", "h"),
        "ö": ("o", "'"), "Ö": ("O", "'"),
        "ğ": ("g", "'"), "Ğ": ("G", "'"),
    ]
}
