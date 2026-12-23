/// A long recording in parts the model can hear at once, cut where it is quiet.
public enum Cuts {
    /// Parts of at most `longest` samples; a cut is in the quietest 0.4 s of a part's last third.
    public static func parts(_ samples: [Float], longest: Int) -> [Range<Int>] {
        let step = 1_600, quiet = 4
        var parts: [Range<Int>] = [], start = 0
        while samples.count - start > longest {
            let from = start + longest * 2 / 3
            let levels = stride(from: from, to: start + longest - step + 1, by: step).map { at in
                samples[at..<at + step].reduce(Float(0)) { $0 + $1 * $1 }
            }
            let sums = (0...max(0, levels.count - quiet)).map { levels[$0..<min($0 + quiet, levels.count)].reduce(0, +) }
            let best = sums.indices.min { sums[$0] < sums[$1] } ?? 0
            let cut = from + (best + quiet / 2) * step
            parts.append(start..<cut)
            start = cut
        }
        parts.append(start..<samples.count)
        return parts
    }
}
