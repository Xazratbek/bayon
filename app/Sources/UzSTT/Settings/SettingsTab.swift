enum SettingsTab: String, CaseIterable, Identifiable {
    case general, words, permissions, about

    var id: Self { self }

    var title: String {
        switch self {
        case .general: "Umumiy"
        case .words: "Lug‘at"
        case .permissions: "Ruxsatlar"
        case .about: "Ilova haqida"
        }
    }

    var symbol: String {
        switch self {
        case .general: "gearshape"
        case .words: "character.book.closed"
        case .permissions: "lock.shield"
        case .about: "info.circle"
        }
    }
}
