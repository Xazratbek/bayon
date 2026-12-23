/// The microphone's loudness, 0...1. The waveform reads it on its own clock, so a new value (about 90 a second)
/// does not redraw any view.
@MainActor
final class LevelMeter {
    private(set) var value: Float = 0

    /// Fast attack, slow release.
    func hear(_ level: Float) { value = max(level, value * 0.82) }

    func reset() { value = 0 }
}
