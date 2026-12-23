import Foundation

/// Whether there is much noise under the speech.
public enum Noise {
    /// Speech with street or café noise 0 to 5 dB below it measured 9 to 14 here, speech in a quiet room 19 to 60.
    static let loud = 15.0

    public static func isLoud(in samples: [Float]) -> Bool { range(of: samples) < loud }

    /// How many dB the loud 25 ms pieces (words) are above the quiet ones (pauses).
    static func range(of samples: [Float]) -> Double {
        let piece = 400
        guard samples.count >= 20 * piece else { return .infinity }
        let levels = stride(from: 0, to: samples.count - piece + 1, by: piece).map { at in
            10 * log10(Double(samples[at..<at + piece].reduce(Float(0)) { $0 + $1 * $1 }) / Double(piece) + 1e-10)
        }.sorted()
        return levels[(levels.count - 1) * 9 / 10] - levels[(levels.count - 1) / 10]
    }
}
