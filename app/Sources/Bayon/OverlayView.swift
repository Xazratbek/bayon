import SwiftUI

/// The top of the screen while you speak: a glowing orb over a dark pill (`CompanionHUD`) just under the notch or the
/// menu bar, and under it the words as they are recognized.
struct OverlayView: View {
    @ObservedObject var state: AppState
    @ObservedObject var model: OverlayModel
    @Environment(\.accessibilityReduceMotion) private var still

    private var recording: Bool { state.phase == .recording }

    var body: some View {
        let notch = model.notch
        VStack(spacing: 0) {
            if let notch { Color.clear.frame(width: notch.width, height: notch.height) }
            if model.visible {
                hud
                    .padding(.top, 12)
                    .padding(.horizontal, 30)
                    .onGeometryChange(for: CGRect.self) { $0.frame(in: .global) } action: { model.hit = $0 }
                    .transition(.asymmetric(insertion: .scale(scale: 0.6, anchor: .top).combined(with: .opacity),
                                            removal: .scale(scale: 0.85, anchor: .top).combined(with: .opacity)))
            }
        }
        .padding(.top, notch == nil ? model.barHeight + 2 : 0)
        .animation(still ? .easeOut(duration: 0.2) : .spring(response: 0.4, dampingFraction: 0.78), value: model.visible)
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
        .environment(\.colorScheme, .dark)
    }

    private var label: String {
        switch state.phase {
        case .recording: "Yozyapman"
        case .idle: state.notice ?? "Tayyor"
        case .review: "Tekshiring"
        default: "Tayyorlanmoqda"
        }
    }

    private var hud: some View {
        let meter = state.meter
        let live = recording
        return CompanionStack(mode: state.phase == .finishing ? .thinking : .listening, label: label,
                              level: { live ? min(1, meter.value * 3) : 0 },
                              onStop: recording ? { state.endRecording(insert: true) } : nil) {
            if state.phase == .review {
                ReviewCard(state: state)
            } else if state.showsText, !state.text.isEmpty {
                CompanionCard {
                    Text(state.text).lineLimit(3).truncationMode(.head)
                }
            }
        }
    }
}

/// The words before they go into the field: they can be corrected here. ✓ or Return puts them in, ✕ or Escape
/// throws them away.
private struct ReviewCard: View {
    @ObservedObject var state: AppState
    @FocusState private var editing: Bool

    var body: some View {
        CompanionCard {
            VStack(spacing: 10) {
                TextEditor(text: $state.text)
                    .scrollContentBackground(.hidden)
                    .focused($editing)
                    .frame(width: 400)
                    .frame(minHeight: 40, maxHeight: 130)
                    .fixedSize(horizontal: false, vertical: true)
                    .accessibilityLabel("Aytilgan matn")
                    .onKeyPress(keys: [.return], phases: .down) { press in
                        // Shift+Return is a new line
                        if press.modifiers.contains(.shift) { return .ignored }
                        state.acceptReview()
                        return .handled
                    }
                HStack(spacing: 10) {
                    Text("Yana gapirsangiz, davomiga qo‘shiladi")
                        .font(.system(size: 11)).foregroundStyle(.secondary)
                    Spacer()
                    button("xmark", "Bekor qilish", .white.opacity(0.14)) { state.dropReview() }
                        .keyboardShortcut(.cancelAction)
                    button("checkmark", "Kiritish", Color(hex: 0x3D82EF)) { state.acceptReview() }
                }
            }
            .multilineTextAlignment(.leading)
        }
        .onAppear { editing = true }
    }

    private func button(_ symbol: String, _ label: String, _ color: Color, action: @escaping () -> Void) -> some View {
        Button(action: action) {
            Image(systemName: symbol).font(.system(size: 13, weight: .bold))
                .frame(width: 46, height: 30)
                .background(Capsule().fill(color))
                .contentShape(Capsule())
        }
        .buttonStyle(.plain)
        .accessibilityLabel(label)
        .help(label)
    }
}
