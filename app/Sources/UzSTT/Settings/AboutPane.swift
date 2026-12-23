import SwiftUI

struct AboutPane: View {
    @ObservedObject private var updater = UpdaterManager.shared
    private let version = Bundle.main.object(forInfoDictionaryKey: "CFBundleShortVersionString") as? String ?? "–"

    var body: some View {
        Section {
            LabeledContent("Versiya", value: version)
            LabeledContent("Litsenziya", value: "GPL-3.0")
        } footer: {
            Text("Ovoz va matn Mac’dan chiqmaydi: nutq shu yerda, internetsiz matnga aylanadi.")
        }
        if updater.available {
            Section {
                Toggle("Yangilanishni avtomatik tekshirish", isOn: Binding(get: { updater.automatic }, set: { updater.automatic = $0 }))
                Button("Hozir tekshirish…") { updater.check() }.disabled(!updater.canCheck)
            } header: {
                Text("Yangilanish")
            } footer: {
                Text("Faqat GitHub’dan yangi versiya bor-yo‘qligi so‘raladi.")
            }
        }
        Section("Ishlatilgan loyihalar") {
            Link("tinyasr — nutqni va tilni aniqlash, modellar (GPL-3.0)", destination: URL(string: "https://github.com/dkaraush/tinyasr")!)
            Link("lotin-kirill — kirill imlosi so‘zlari (MIT)", destination: URL(string: "https://github.com/diyorbek/lotin-kirill")!)
            Link("Silero VAD — nutq va jimlik (MIT)", destination: URL(string: "https://github.com/snakers4/silero-vad")!)
            Link("Sparkle — yangilanish (MIT)", destination: URL(string: "https://github.com/sparkle-project/Sparkle")!)
        }
    }
}
