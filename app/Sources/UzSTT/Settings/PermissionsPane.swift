import AVFoundation
import SwiftUI

struct PermissionsPane: View {
    @ObservedObject var state: AppState
    @State private var trusted = Inserter.hasAccessibility
    @State private var listen = CGPreflightListenEventAccess()
    @State private var mic = AVCaptureDevice.authorizationStatus(for: .audio) == .authorized

    var body: some View {
        Section {
            PermissionRow(title: "Mikrofon", reason: "Gapingizni eshitish uchun", symbol: "mic", ok: mic) {
                AVCaptureDevice.requestAccess(for: .audio) { _ in }
                SystemSettings.open("Privacy_Microphone")
            }
            PermissionRow(title: "Kiritishni kuzatish", reason: "Option tugmasi bosilganini bilish uchun", symbol: "keyboard", ok: listen) {
                CGRequestListenEventAccess()
                SystemSettings.open("Privacy_ListenEvent")
            }
            PermissionRow(title: "Accessibility", reason: "Matnni kursor turgan joyga kiritish uchun", symbol: "character.cursor.ibeam", ok: trusted) {
                Inserter.requestAccessibility()
                SystemSettings.open("Privacy_Accessibility")
            }
        }
        Section {
            LabeledContent("Til modellari") {
                switch state.phase {
                case .loading: ProgressView().controlSize(.small)
                case .failed: Label("Topilmadi", systemImage: "xmark.circle.fill").foregroundStyle(.red)
                default: Label("Tayyor", systemImage: "checkmark.circle.fill").foregroundStyle(.green)
                }
            }
        }
        .task { await watch() }
    }

    /// The permissions are given in another app, without any message to this one.
    private func watch() async {
        while !Task.isCancelled {
            trusted = Inserter.hasAccessibility
            let now = CGPreflightListenEventAccess()
            if now, !listen { state.startHotkey() }
            listen = now
            mic = AVCaptureDevice.authorizationStatus(for: .audio) == .authorized
            try? await Task.sleep(for: .seconds(1.5))
        }
    }
}

private struct PermissionRow: View {
    let title: String
    let reason: String
    let symbol: String
    let ok: Bool
    let grant: () -> Void

    var body: some View {
        LabeledContent {
            if ok {
                Label("Berilgan", systemImage: "checkmark.circle.fill").foregroundStyle(.green)
            } else {
                Button("Ruxsat berish", action: grant).buttonStyle(.borderedProminent).controlSize(.small)
            }
        } label: {
            Label(title, systemImage: symbol)
            Text(reason)
        }
    }
}
