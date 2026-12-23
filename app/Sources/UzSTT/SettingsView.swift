import SwiftUI

struct SettingsView: View {
    @ObservedObject var state: AppState
    @State private var tab: SettingsTab?
    @State private var history: [SettingsTab]
    @State private var place = 0

    init(state: AppState, tab: SettingsTab = .general) {
        self.state = state
        _tab = State(initialValue: tab)
        _history = State(initialValue: [tab])
    }

    var body: some View {
        NavigationSplitView(columnVisibility: .constant(.all)) {
            List(SettingsTab.allCases, selection: $tab) { t in
                Label(t.title, systemImage: t.symbol)
            }
            .listStyle(.sidebar)
            .softScrollEdge()
            .navigationSplitViewColumnWidth(180)
            .toolbar(removing: .sidebarToggle)
        } detail: {
            Form {
                switch tab ?? .general {
                case .general: GeneralPane(state: state)
                case .words: WordsPane(state: state)
                case .permissions: PermissionsPane(state: state)
                case .about: AboutPane()
                }
            }
            .formStyle(.grouped)
            // lets the window's own material show through
            .scrollContentBackground(.hidden)
            .contentMargins(.top, 8, for: .scrollContent)
            .navigationTitle((tab ?? .general).title)
        }
        .navigationSplitViewStyle(.balanced)
        .frame(minWidth: 640, minHeight: 480)
        .toolbar {
            ToolbarItemGroup(placement: .navigation) {
                Button("Orqaga", systemImage: "chevron.left") { go(-1) }.disabled(place == 0)
                Button("Oldinga", systemImage: "chevron.right") { go(1) }.disabled(place == history.count - 1)
            }
        }
        .onChange(of: tab) {
            guard let tab, tab != history[place] else { return }
            history = history.prefix(place + 1) + [tab]
            place += 1
        }
    }

    private func go(_ step: Int) {
        place += step
        tab = history[place]
    }
}

private extension View {
    /// macOS 26: content fades under the edge of the sidebar.
    @ViewBuilder func softScrollEdge() -> some View {
        if #available(macOS 26.0, *) { scrollEdgeEffectStyle(.soft, for: .all) } else { self }
    }
}
