enum SettingsTab: String, CaseIterable, Identifiable {
    case general, permissions, about

    var id: Self { self }

    var title: String {
        switch self {
        case .general: "Umumiy"
        case .permissions: "Ruxsatlar"
        case .about: "Ilova haqida"
        }
    }

    var symbol: String {
        switch self {
        case .general: "gearshape"
        case .permissions: "lock.shield"
        case .about: "info.circle"
        }
    }
}
