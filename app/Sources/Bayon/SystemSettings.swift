import AppKit

enum SystemSettings {
    /// Opens a page of Privacy & Security, for example `Privacy_Microphone`.
    @MainActor
    static func open(_ page: String) {
        if let u = URL(string: "x-apple.systempreferences:com.apple.preference.security?\(page)") {
            NSWorkspace.shared.open(u)
        }
    }
}

enum Clipboard {
    @MainActor
    static func copy(_ text: String) {
        NSPasteboard.general.clearContents()
        NSPasteboard.general.setString(text, forType: .string)
    }
}
