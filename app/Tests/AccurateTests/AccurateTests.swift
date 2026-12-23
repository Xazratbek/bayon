@testable import Accurate
import XCTest

final class AccurateTests: XCTestCase {
    /// The numbers of the model's own preprocessing (numpy) for the same two tones.
    func testSpectrumIsTheOneTheModelLearnedWith() {
        let tones = (0..<16_000).map { Float(sin(Double($0) * 0.3) * 0.3 + sin(Double($0) * 0.05) * 0.1) }
        let s = Mel().spectrum(tones[...], frames: 99)
        for (band, value) in [(0, -1.2906), (5, 0.5128), (20, 0.4593), (33, -14.79), (63, -20.7233)] {
            XCTAssertEqual(Double(s[band * 99 + 10]), value, accuracy: 0.001)
        }
    }

    func testLongRecordingsAreCutWhereItIsQuiet() {
        XCTAssertEqual(Cuts.parts([], longest: 100), [0..<0])
        var samples = [Float](repeating: 0.1, count: 1_000_000)
        for i in 400_000..<410_000 { samples[i] = 0 }
        let parts = Cuts.parts(samples, longest: 480_000)
        XCTAssert((400_000..<410_000).contains(parts[0].upperBound), "\(parts)")
        XCTAssert(parts.allSatisfy { $0.count <= 480_000 })
        // nothing lost, nothing twice
        XCTAssertEqual(parts.reduce(0) { $0 + $1.count }, samples.count)
        XCTAssert(zip(parts, parts.dropFirst()).allSatisfy { $0.upperBound == $1.lowerBound })
    }

    func testFilesThatAreMissingAreNoticed() {
        XCTAssertFalse(AccurateFiles.present(in: URL(fileURLWithPath: "/nowhere")))
        XCTAssertEqual(AccurateFiles.size / 1_000_000, 842)
    }

    func testNoiseIsTheSmallDistanceBetweenWordsAndPauses() {
        func recording(pause: Float) -> [Float] {
            (0..<64_000).map { i in sin(Float(i) * 0.3) * (i % 16_000 < 10_000 ? 0.1 : pause) }
        }
        XCTAssertFalse(Noise.isLoud(in: recording(pause: 0.001)))
        XCTAssert(Noise.isLoud(in: recording(pause: 0.04)))
        XCTAssertFalse(Noise.isLoud(in: []))
    }

    func testChecksum() throws {
        let file = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try Data("abc".utf8).write(to: file)
        defer { try? FileManager.default.removeItem(at: file) }
        XCTAssertEqual(try AccurateFiles.sha256(of: file), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad")
    }
}
