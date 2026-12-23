import DictationCore
import ServiceManagement
import SwiftUI

struct GeneralPane: View {
    @ObservedObject var state: AppState
    @State private var launchAtLogin = SMAppService.mainApp.status == .enabled
    @AppStorage(Alphabet.key) private var alphabet = Alphabet.old
    @AppStorage(LocalSTTServer.key) private var server = false

    var body: some View {
        Section {
            LabeledContent("Matn yozish", value: "Option’ni bosib turib gapiring")
            Picker("Gapirish tili", selection: $state.language) {
                Text("O‘zbekcha").tag("uz")
                Text("English").tag("en")
                Text("Русский").tag("ru")
                Text("Українська").tag("uk")
                Text("Avto").tag("auto")
            }
            .onChange(of: state.language) { state.applyLanguage() }
            Picker("Alifbo", selection: $alphabet) {
                Text("Eski lotin: sh, ch, o', g'").tag(Alphabet.old)
                Text("Yangi lotin: ş, ç, ö, ğ").tag(Alphabet.new)
            }
            Toggle("Matnni kursor turgan joyga kiritish", isOn: $state.insertText)
        } header: {
            Text("Diktovka")
        } footer: {
            Text("Til tanlansa matn darrov chiqadi. Avto rejimda birinchi soniyalarda kutish bor. Kiritish o‘chirilsa, matn buferga nusxalanadi.")
        }
        Section("Gapirayotganda") {
            Toggle("Jonli matnni ko‘rsatish", isOn: $state.liveText)
            Toggle("Boshlanganda tovush chiqarish", isOn: $state.startSound)
        }
        Section {
            Toggle("Boshqa ilovalar uchun lokal server", isOn: $server)
                .onChange(of: server) { state.applyServer() }
        } footer: {
            Text("http://127.0.0.1:\(String(LocalSTTServer.port))/v1/audio/transcriptions — OpenAI formatidagi o‘zbekcha STT. Faqat shu Mac’dan ochiladi.")
        }
        Section {
            Toggle("Kompyuter yonganda ochish", isOn: $launchAtLogin)
                .onChange(of: launchAtLogin) { setLaunchAtLogin() }
        }
    }

    private func setLaunchAtLogin() {
        do {
            if launchAtLogin { try SMAppService.mainApp.register() } else { try SMAppService.mainApp.unregister() }
        } catch {
            Log.write("login item: \(error)")
            launchAtLogin = SMAppService.mainApp.status == .enabled
        }
    }
}
