import SwiftUI
import AppKit

struct Icon: View {
    var body: some View {
        ZStack {
            RoundedRectangle(cornerRadius: 230, style: .continuous)
                .fill(LinearGradient(colors: [Color(white: 0.17), Color(white: 0.09)], startPoint: .top, endPoint: .bottom))
            HStack(spacing: 38) {
                ForEach(Array([0.22, 0.46, 0.80, 1.0, 0.62, 0.34, 0.16].enumerated()), id: \.offset) { i, h in
                    Capsule()
                        .fill(i == 3 ? Color(red: 0.53, green: 0.81, blue: 0.98) : Color(white: 0.94))
                        .frame(width: 56, height: 560 * h)
                }
            }
            RoundedRectangle(cornerRadius: 230, style: .continuous)
                .strokeBorder(Color.white.opacity(0.10), lineWidth: 4)
        }
        .frame(width: 1024, height: 1024)
        .clipShape(RoundedRectangle(cornerRadius: 230, style: .continuous))
    }
}

@MainActor func render(to path: String) {
    let r = ImageRenderer(content: Icon())
    r.scale = 1
    guard let cg = r.cgImage else { fatalError("render") }
    let rep = NSBitmapImageRep(cgImage: cg)
    try! rep.representation(using: .png, properties: [:])!.write(to: URL(fileURLWithPath: path))
}

MainActor.assumeIsolated { render(to: CommandLine.arguments[1]) }
