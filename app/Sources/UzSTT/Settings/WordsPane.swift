import SwiftUI

/// The user's own names and terms. What sounds almost like one of them is written this way.
struct WordsPane: View {
    static let key = "words"

    @ObservedObject var state: AppState
    @AppStorage(key) private var words = ""

    var body: some View {
        Section {
            TextEditor(text: $words)
                .font(.body)
                .scrollContentBackground(.hidden)
                .frame(minHeight: 220)
                .accessibilityLabel("Ism va atamalar")
                .onChange(of: words) { state.applyWords() }
        } header: {
            Text("Ism va atamalar, har qatorda bittadan")
        } footer: {
            Text("Ismlar, joylar, mahsulot nomlari. Qo‘shimchasiz yozing: “Dilnoza” yetarli, “Dilnozaga” ham to‘g‘ri chiqadi. Oddiy so‘zlarni qo‘shmang, ularga o‘xshash so‘zlar almashib ketadi. 4 harfdan qisqasi hisobga olinmaydi.")
        }
    }
}
