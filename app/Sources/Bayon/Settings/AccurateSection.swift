import SwiftUI

/// Downloads the accurate model and switches it on and off.
struct AccurateSection: View {
    @ObservedObject var accurate: AccurateState
    @AppStorage(AccurateState.key) private var on = true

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
            Text("Shovqinda, shevada va ismlarda kamroq xato qiladi. Gap tugagach matnni qaytadan yozadi, shuning uchun yakuniy matn taxminan yarim soniya kechroq chiqadi. Uzoq erkin suhbatda oddiy model yaxshiroq. U ham internetsiz ishlaydi.")
        }
    }
}
