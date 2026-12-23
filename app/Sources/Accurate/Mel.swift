import Accelerate

/// The spectrum the model hears: 64 bands of 20 ms every 10 ms, as in GigaAM's own preprocessing (HTK bands, no padding).
final class Mel {
    static let bands = 64
    static let window = 320
    static let hop = 160
    private static let bins = window / 2 + 1

    private let hann: [Float]
    /// Row by row: a band's weight for every frequency.
    private let filters: [Float]
    private let setup: vDSP_DFT_Setup

    init() {
        hann = (0..<Self.window).map { 0.5 - 0.5 * cos(2 * .pi * Float($0) / Float(Self.window)) }
        func mel(_ hz: Double) -> Double { 2595 * log10(1 + hz / 700) }
        func hz(_ mel: Double) -> Double { 700 * (pow(10, mel / 2595) - 1) }
        let points = (0..<Self.bands + 2).map { hz(mel(8000) * Double($0) / Double(Self.bands + 1)) }
        filters = (0..<Self.bands).flatMap { band in
            (0..<Self.bins).map { bin in
                let f = Double(bin) * 8000 / Double(Self.bins - 1)
                let up = (f - points[band]) / (points[band + 1] - points[band])
                let down = (points[band + 2] - f) / (points[band + 2] - points[band + 1])
                return Float(max(0, min(up, down)))
            }
        }
        setup = vDSP_DFT_zrop_CreateSetup(nil, vDSP_Length(Self.window), .FORWARD)!
    }

    deinit { vDSP_DFT_DestroySetup(setup) }

    /// Band by band, `frames` numbers each. What is missing in `samples` is silence.
    func spectrum(_ samples: ArraySlice<Float>, frames: Int) -> [Float] {
        let half = Self.window / 2
        var audio = Array(samples)
        audio.append(contentsOf: repeatElement(0, count: max(0, frames * Self.hop + Self.window - audio.count)))
        var power = [Float](repeating: 0, count: frames * Self.bins)
        var frame = [Float](repeating: 0, count: Self.window)
        var even = [Float](repeating: 0, count: half), odd = even, real = even, imaginary = even
        for t in 0..<frames {
            audio.withUnsafeBufferPointer {
                vDSP_vmul($0.baseAddress! + t * Self.hop, 1, hann, 1, &frame, 1, vDSP_Length(Self.window))
            }
            for i in 0..<half {
                even[i] = frame[2 * i]
                odd[i] = frame[2 * i + 1]
            }
            vDSP_DFT_Execute(setup, even, odd, &real, &imaginary)
            // twice the usual scale; the last frequency is kept in the first imaginary number
            let row = t * Self.bins
            power[row] = real[0] * real[0] / 4
            power[row + half] = imaginary[0] * imaginary[0] / 4
            for i in 1..<half { power[row + i] = (real[i] * real[i] + imaginary[i] * imaginary[i]) / 4 }
        }
        var out = [Float](repeating: 0, count: Self.bands * frames)
        var turned = [Float](repeating: 0, count: power.count)
        vDSP_mtrans(power, 1, &turned, 1, vDSP_Length(Self.bins), vDSP_Length(frames))
        vDSP_mmul(filters, 1, turned, 1, &out, 1, vDSP_Length(Self.bands), vDSP_Length(frames), vDSP_Length(Self.bins))
        return out.map { log(min(max($0, 1e-9), 1e9)) }
    }
}
