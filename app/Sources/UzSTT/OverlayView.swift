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
        case .idle: "Tayyor"
        default: "Tayyorlanmoqda"
        }
    }

    private var hud: some View {
        let meter = state.meter
        let live = recording
        return CompanionStack(mode: state.phase == .finishing ? .thinking : .listening, label: label,
                              level: { live ? min(1, meter.value * 3) : 0 },
                              onStop: { state.endRecording(insert: true) }) {
            if state.liveText, !state.text.isEmpty {
                CompanionCard {
                    Text(state.text).lineLimit(3).truncationMode(.head)
                }
            }
        }
    }
}
