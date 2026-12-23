import SwiftUI

// The top of the screen while you speak: a glowing blue orb (a waveform in it while listening, three dots while the last
// words are recognized) over a dark pill with a stop button. Proportions: pill height = 1; orb 1.36, core 1.18, gap
// 0.32, words 0.48, stop button 0.72.

enum CompanionMode: Equatable {
    case listening, thinking
}

// MARK: - The orb

struct OrbPalette {
    let light: Color, deep: Color, lobe: Color, lobeEdge: Color, glow: Color

    static func of(_ m: CompanionMode) -> OrbPalette {
        switch m {
        case .thinking:
            OrbPalette(light: Color(hex: 0xB3CBFB), deep: Color(hex: 0x5B72EE), lobe: Color(hex: 0x8AA4F7),
                       lobeEdge: Color(hex: 0xA9BEFA), glow: Color(hex: 0x6E84F4))
        case .listening:
            OrbPalette(light: Color(hex: 0x95D3FB), deep: Color(hex: 0x3D82EF), lobe: Color(hex: 0x6FB3F8),
                       lobeEdge: Color(hex: 0x8FC6FA), glow: Color(hex: 0x3A93F5))
        }
    }
}

struct OrbView: View {
    var mode: CompanionMode
    /// The microphone, 0…1, read every frame while listening.
    var level: () -> Float = { 0 }
    var size: CGFloat = 54
    @Environment(\.accessibilityReduceMotion) private var still

    var body: some View {
        TimelineView(.animation(minimumInterval: 1 / 60, paused: still)) { ctx in
            let t = ctx.date.timeIntervalSinceReferenceDate
            let lvl = CGFloat(min(1, max(0, level())))
            orb(t: still ? 0 : t, level: lvl)
        }
        .frame(width: size * 1.7, height: size * 1.7)
        .animation(.easeInOut(duration: 0.35), value: mode)
        .accessibilityHidden(true)
    }

    private func orb(t: Double, level: CGFloat) -> some View {
        let d = size
        let p = OrbPalette.of(mode)
        // thinking breathes; listening swells with the voice
        let scale: CGFloat = switch mode {
        case .thinking: 1 + 0.045 * CGFloat(sin(t * 2 * .pi / 1.5))
        case .listening: 1 + 0.07 * level
        }
        let turn = t * 40 // degrees per second: once round in 9 s
        return ZStack {
            // the halo: wide, soft, a little lower than the orb
            Circle().fill(p.glow).frame(width: d * 1.3, height: d * 1.3)
                .blur(radius: d * 0.42).opacity(0.5 + 0.08 * sin(t * 1.7) + 0.2 * level).offset(y: d * 0.06)
            // the lobes: four soft circles turning slowly behind the core give the scalloped edge
            ForEach(0..<4, id: \.self) { i in
                let a = Angle.degrees(-62 + Double(i) * 90 + turn + 7 * sin(t * 0.9 + Double(i) * 1.7))
                let r = d * (0.11 + 0.012 * CGFloat(sin(t * 1.3 + Double(i) * 2.1)))
                Circle()
                    .fill(LinearGradient(colors: [p.lobeEdge, p.lobe], startPoint: .topLeading, endPoint: .bottomTrailing))
                    .frame(width: d * 0.8, height: d * 0.8)
                    .offset(x: cos(a.radians) * r, y: sin(a.radians) * r)
            }
            // the core: a lit sphere, light at the top left
            Circle()
                .fill(LinearGradient(colors: [p.light, p.deep], startPoint: UnitPoint(x: 0.18, y: 0.08),
                                     endPoint: UnitPoint(x: 0.82, y: 0.95)))
                .overlay(Circle().fill(RadialGradient(colors: [.white.opacity(0.38), .white.opacity(0)],
                                                      center: UnitPoint(x: 0.32, y: 0.24), startRadius: 0, endRadius: d * 0.34)))
                .overlay(Circle().fill(RadialGradient(colors: [.clear, p.deep.opacity(0.28)],
                                                      center: UnitPoint(x: 0.4, y: 0.35), startRadius: d * 0.2, endRadius: d * 0.5)))
                .overlay(Circle().strokeBorder(.white.opacity(0.18), lineWidth: 0.6))
                .frame(width: d * 0.84, height: d * 0.84)
                .shadow(color: p.deep.opacity(0.3), radius: d * 0.03, y: d * 0.015)
            icon(t: t, level: level)
        }
        .compositingGroup()
        .scaleEffect(scale)
    }

    @ViewBuilder private func icon(t: Double, level: CGFloat) -> some View {
        let ink = Color(hex: 0x172540)
        if mode == .listening {
            // seven bars, tallest in the middle, moving with the voice
            let base: [CGFloat] = [0.26, 0.52, 0.74, 1.0, 0.7, 0.5, 0.26]
            let h = size * 0.38
            HStack(spacing: size * 0.036) {
                ForEach(0..<7, id: \.self) { i in
                    let wave = 0.5 + 0.5 * sin(t * 7 + Double(i) * 0.9)
                    let k = 0.55 + 0.45 * min(1, level * 2.2 + 0.18 * CGFloat(wave))
                    Capsule().fill(ink).frame(width: size * 0.031, height: max(size * 0.05, h * base[i] * k))
                }
            }
            .frame(height: h)
            .transition(.opacity.combined(with: .scale(scale: 0.6)))
        } else {
            // three dots lighting up in turn
            HStack(spacing: size * 0.075) {
                ForEach(0..<3, id: \.self) { i in
                    let k = 0.5 + 0.5 * sin(t * 2 * .pi / 1.1 - Double(i) * 0.9)
                    Circle().fill(ink)
                        .frame(width: size * 0.095, height: size * 0.095)
                        .scaleEffect(0.7 + 0.35 * k)
                        .opacity(0.45 + 0.55 * k)
                }
            }
            .transition(.opacity.combined(with: .scale(scale: 0.6)))
        }
    }
}

// MARK: - The pill

struct StatusPill: View {
    var label: String
    var height: CGFloat = 40
    var onStop: (() -> Void)?

    var body: some View {
        let h = height
        HStack(spacing: h * 0.3) {
            Text(label)
                .font(.system(size: h * 0.5, weight: .semibold))
                .kerning(-0.2)
                .foregroundStyle(.white)
                .lineLimit(1)
                .truncationMode(.tail)
                .frame(maxWidth: 300, alignment: .leading)
                .fixedSize(horizontal: true, vertical: false)
                .contentTransition(.opacity)
            if let onStop {
                Button(action: onStop) {
                    ZStack {
                        Circle().fill(LinearGradient(colors: [.white, Color(hex: 0xE6E7EB)], startPoint: .top, endPoint: .bottom))
                        RoundedRectangle(cornerRadius: h * 0.08, style: .continuous)
                            .fill(Color(hex: 0x15171E))
                            .frame(width: h * 0.27, height: h * 0.27)
                    }
                    .frame(width: h * 0.72, height: h * 0.72)
                    .shadow(color: .black.opacity(0.25), radius: 1, y: 0.5)
                }
                .buttonStyle(.plain)
                .accessibilityLabel("To‘xtatish")
            }
        }
        .padding(.leading, h * 0.42)
        .padding(.trailing, onStop == nil ? h * 0.42 : h * 0.14)
        .frame(height: h)
        .background(
            Capsule().fill(LinearGradient(colors: [Color(hex: 0x2A2D35), Color(hex: 0x16181E)], startPoint: .top, endPoint: .bottom))
        )
        .overlay(
            Capsule().strokeBorder(LinearGradient(colors: [.white.opacity(0.16), .white.opacity(0.04)], startPoint: .top, endPoint: .bottom),
                                   lineWidth: 1)
        )
        .shadow(color: .black.opacity(0.26), radius: h * 0.36, y: h * 0.22)
        .shadow(color: .black.opacity(0.16), radius: 1.5, y: 1)
    }
}

/// Words under the pill: what is being heard.
struct CompanionCard<Content: View>: View {
    @ViewBuilder var content: Content

    var body: some View {
        content
            .font(.system(size: 14, weight: .medium))
            .foregroundStyle(.white)
            .multilineTextAlignment(.center)
            .padding(.horizontal, 16).padding(.vertical, 12)
            .frame(maxWidth: 440)
            .fixedSize(horizontal: false, vertical: true)
            .background(
                RoundedRectangle(cornerRadius: 18, style: .continuous)
                    .fill(LinearGradient(colors: [Color(hex: 0x2A2D35).opacity(0.97), Color(hex: 0x16181E).opacity(0.97)],
                                         startPoint: .top, endPoint: .bottom))
            )
            .overlay(RoundedRectangle(cornerRadius: 18, style: .continuous).strokeBorder(.white.opacity(0.08), lineWidth: 1))
            .shadow(color: .black.opacity(0.24), radius: 14, y: 8)
    }
}

// MARK: - The three, together

struct CompanionStack<Card: View>: View {
    var mode: CompanionMode
    var label: String
    var level: () -> Float = { 0 }
    var height: CGFloat = 40
    var onStop: (() -> Void)?
    @ViewBuilder var card: Card

    var body: some View {
        VStack(spacing: height * 0.3) {
            OrbView(mode: mode, level: level, size: height * 1.4)
                .padding(.top, -height * 1.4 * 0.12).padding(.bottom, -height * 1.4 * 0.3) // the halo spills past its frame
            StatusPill(label: label, height: height, onStop: onStop)
            card
        }
        .animation(.spring(response: 0.32, dampingFraction: 0.82), value: label)
        .animation(.spring(response: 0.32, dampingFraction: 0.82), value: mode)
    }
}

extension Color {
    init(hex: UInt32) {
        self.init(.sRGB, red: Double((hex >> 16) & 0xFF) / 255, green: Double((hex >> 8) & 0xFF) / 255,
                  blue: Double(hex & 0xFF) / 255, opacity: 1)
    }
}
