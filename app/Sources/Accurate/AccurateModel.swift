import Accelerate
import CoreML
import Foundation

/// GigaAM-Multilingual-v2 (MIT) in Core ML: a much larger recognizer for the final text. It makes fewer errors in noise,
/// dialects and names than the built-in one, but does not work while somebody speaks.
/// One recording at a time; not for the main thread.
public final class AccurateModel {
    /// The model's numbers for the languages the app has.
    private static let languages = ["ru": 1, "en": 2, "uz": 5]
    private static let slots = 32
    private static let blank = 4026
    private static let hidden = 320
    private static let mostPerStep = 3
    /// The encoder always hears 30 s.
    private static let window = 480_000
    private static let frames = 2999

    private let encoder: MLModel
    private let decoder: MLModel
    private let joint: MLModel
    private let pieces: [String]
    private let mel = Mel()

    public static func knows(_ language: String) -> Bool { languages[language] != nil }

    public init(folder: URL) throws {
        func load(_ name: String, _ units: MLComputeUnits) throws -> MLModel {
            let configuration = MLModelConfiguration()
            configuration.computeUnits = units
            return try MLModel(contentsOf: folder.appendingPathComponent(name + ".mlmodelc"), configuration: configuration)
        }
        encoder = try load("GigaAMMultilingualEncoder", .cpuAndGPU)
        // one step is too little work to hand over to the GPU
        decoder = try load("GigaAMMultilingualDecoderStep", .cpuOnly)
        joint = try load("GigaAMMultilingualJointStep", .cpuOnly)
        pieces = try JSONDecoder().decode([String].self, from: Data(contentsOf: folder.appendingPathComponent("tokens.json")))
    }

    /// The text of a 16 kHz recording in "uz", "en" or "ru".
    public func transcribe(_ samples: [Float], language: String) throws -> String {
        guard let slot = Self.languages[language] else { return "" }
        return try Cuts.parts(samples, longest: Self.window)
            .map { try part(samples[$0], slot: slot) }
            .filter { !$0.isEmpty }
            .joined(separator: " ")
    }

    private func part(_ samples: ArraySlice<Float>, slot: Int) throws -> String {
        guard samples.count >= 2 * Mel.window else { return "" }
        let features = MLShapedArray<Float>(scalars: mel.spectrum(samples, frames: Self.frames), shape: [1, Mel.bands, Self.frames])
        let heard = Int32((samples.count - Mel.window) / Mel.hop + 1)
        let language = (0..<Self.slots).map { Float($0 == slot ? 1 : 0) }
        let encoded = try encoder.prediction(from: Self.input([
            "features": MLMultiArray(features),
            "length": MLMultiArray(MLShapedArray<Int32>(scalars: [min(heard, Int32(Self.frames))], shape: [1])),
            "language_vector": MLMultiArray(MLShapedArray<Float>(scalars: language, shape: [1, Self.slots])),
        ]))
        guard let all = encoded.featureValue(for: "encoded")?.multiArrayValue,
              let length = encoded.featureValue(for: "encoded_len")?.multiArrayValue else { return "" }
        let size = all.shape[1].intValue, steps = min(length[0].intValue, all.shape[2].intValue)
        let numbers = MLShapedArray<Float>(converting: all).scalars, across = all.shape[2].intValue
        let now = try MLMultiArray(shape: [1, NSNumber(value: size)], dataType: .float32)
        let token = try MLMultiArray(shape: [1, 1], dataType: .int32)

        let nothing = MLMultiArray(MLShapedArray<Float>(repeating: 0, shape: [1, 1, Self.hidden]))
        var state = try step(token, Self.blank, nothing, nothing)
        var text = ""
        for t in 0..<steps {
            now.withUnsafeMutableBufferPointer(ofType: Float.self) { to, _ in
                for i in 0..<size { to[i] = numbers[i * across + t] }
            }
            for _ in 0..<Self.mostPerStep {
                guard let said = state.featureValue(for: "dec_out")?.multiArrayValue,
                      let h = state.featureValue(for: "h_out")?.multiArrayValue,
                      let c = state.featureValue(for: "c_out")?.multiArrayValue,
                      let logits = try joint.prediction(from: Self.input(["enc_t": now, "dec_t": said]))
                          .featureValue(for: "logits")?.multiArrayValue else { return text }
                let best = Self.largest(logits)
                if best == Self.blank { break }
                if best > 0, best < pieces.count { text += pieces[best] }
                state = try step(token, best, h, c)
            }
        }
        return text.replacingOccurrences(of: "\u{2581}", with: " ").trimmingCharacters(in: .whitespaces)
    }

    private func step(_ token: MLMultiArray, _ said: Int, _ h: MLMultiArray, _ c: MLMultiArray) throws -> MLFeatureProvider {
        token[0] = NSNumber(value: said)
        return try decoder.prediction(from: Self.input(["token": token, "h_in": h, "c_in": c]))
    }

    private static func input(_ arrays: [String: MLMultiArray]) throws -> MLFeatureProvider {
        try MLDictionaryFeatureProvider(dictionary: arrays)
    }

    private static func largest(_ numbers: MLMultiArray) -> Int {
        numbers.withUnsafeBufferPointer(ofType: Float.self) { p in
            var value: Float = 0, best: vDSP_Length = 0
            vDSP_maxvi(p.baseAddress!, 1, &value, &best, vDSP_Length(p.count))
            return Int(best)
        }
    }
}
