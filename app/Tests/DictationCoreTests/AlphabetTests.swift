import DictationCore
import XCTest

final class AlphabetTests: XCTestCase {
    func testOldAlphabet() {
        XCTAssertEqual(Alphabet.old.write("Şahar çiroyli, öz öğli"), "Shahar chiroyli, o'z o'g'li")
        XCTAssertEqual(Alphabet.old.write("ŞAHAR"), "SHAHAR")
        XCTAssertEqual(Alphabet.old.write("Ö"), "O'")
    }

    func testNewAlphabetLeavesTheText() {
        XCTAssertEqual(Alphabet.new.write("Şahar çiroyli"), "Şahar çiroyli")
    }
}
