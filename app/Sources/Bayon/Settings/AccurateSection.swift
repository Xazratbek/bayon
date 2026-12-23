import SwiftUI

/// Downloads the accurate model and switches it on and off.
struct AccurateSection: View {
    @ObservedObject var accurate: AccurateState
    @AppStorage(AccurateState.key) private var on = true
    @AppStorage(AccurateState.alwaysKey) private var always = false

    var body: some View {
        Section {
            switch accurate.status {
            case .absent:
                LabeledContent("Aniqroq model") {
                    Button("Yuklab olish (\(AccurateState.megabytes) MB)") { accurate.download() }
                }
            case .downloading(let share):
                LabeledContent("Yuklanmoqda") {
                    HStack {
                        ProgressView(value: share).frame(width: 140)
                        Text("\(Int(share * 100))%").monospacedDigit()
                        Button("Bekor qilish") { accurate.cancel() }
                    }
                }
            case .loading:
                LabeledContent("Aniqroq model") { ProgressView().controlSize(.small) }
            case .ready:
                Toggle("Aniqroq model", isOn: $on).onChange(of: on) { accurate.apply() }
                Picker("Qachon", selection: $always) {
                    Text("Faqat shovqinda").tag(false)
                    Text("Har doim").tag(true)
                }
                .disabled(!on)
                .onChange(of: always) { accurate.changed() }
                LabeledContent("Diskdagi joyi: \(AccurateState.megabytes) MB") {
                    Button("O‘chirib tashlash", role: .destructive) { accurate.remove() }
                }
            case .failed(let why):
                LabeledContent("Aniqroq model") {
                    HStack {
                        Button("Qayta urinish") { accurate.download() }
                        Button("O‘chirib tashlash", role: .destructive) { accurate.remove() }
                    }
                }
                Text(why).foregroundStyle(.red)
            }
        } footer: {
            Text("Shovqinda uchdan bir kamroq xato qiladi. Gap tugagach matnni qaytadan yozadi, yakuniy matn taxminan yarim soniya kechroq chiqadi. “Har doim” adabiy tilda diktovka qilganda va shevada foydali, lekin erkin suhbatda so‘zlarni tashlab ketadi. U ham internetsiz ishlaydi.")
        }
    }
}
