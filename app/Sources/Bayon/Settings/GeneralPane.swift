import DictationCore
import ServiceManagement
import SwiftUI

struct GeneralPane: View {
    @ObservedObject var state: AppState
    @State private var launchAtLogin = SMAppService.mainApp.status == .enabled
    @AppStorage(Alphabet.key) private var alphabet = Alphabet.old
    @AppStorage(Trigger.key) private var trigger = Trigger.hold
    @State private var delivery = Delivery.chosen
    @AppStorage(LocalSTTServer.key) private var server = false

    var body: some View {
        Section {
            Picker("Gapirish", selection: $trigger) {
                ForEach(Trigger.allCases) { Text($0.title).tag($0) }
            }
            .pickerStyle(.radioGroup)
            Picker("Matn", selection: $delivery) {
                ForEach(Delivery.allCases) { Text($0.title).tag($0) }
            }
            .pickerStyle(.radioGroup)
            .onChange(of: delivery) { UserDefaults.standard.set(delivery.rawValue, forKey: Delivery.key) }
        } header: {
            Text("Diktovka")
        } footer: {
            Text(note)
        }
        Section {
            Picker("Gapirish tili", selection: $state.language) {
                Text("O‘zbekcha").tag("uz")
                Text("English").tag("en")
                Text("Русский").tag("ru")
                Text("Українська").tag("uk")
                Text("Avto").tag("auto")
            }
            .onChange(of: state.language) { state.applyLanguage() }
            Picker("Alifbo", selection: $alphabet) {
                ForEach(Alphabet.allCases) { Text($0.title).tag($0) }
            }
        } header: {
            Text("Til")
        } footer: {
            Text("Til tanlansa matn darrov chiqadi. Avto rejimda birinchi soniyalarda kutish bor. Alifbo faqat o‘zbekcha matnga tegishli.")
        }
        AccurateSection(accurate: state.accurate)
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

    private var note: String {
        let speak = switch trigger {
        case .hold: "Option’ni bosib turib gapiring, qo‘yib yuborsangiz tugaydi."
        case .tap: "Option’ni bir marta bosib qo‘ying va gapiring, yana bossangiz tugaydi. Esc bekor qiladi."
        }
        let text = switch delivery {
        case .end: "Matn kursor turgan joyga birdaniga kiritiladi."
        case .live: "So‘zlar kursor turgan joyga darrov yoziladi va gap davomida to‘g‘rilanib boradi. Tugma yoki sichqoncha bosilsa, yozish to‘xtaydi."
        case .confirm: "Matn ekrandagi katakda chiqadi, uni tuzatish mumkin. ✓ yoki Enter kiritadi, Esc bekor qiladi."
        case .clipboard: "Matnni o‘zingiz ⌘V bilan qo‘yasiz."
        }
        return speak + " " + text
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
