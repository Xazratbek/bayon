import DictationCore
import XCTest

final class DeliveryTests: XCTestCase {
    func testOnlyTheChangedEndIsTypedAgain() {
        XCTAssertEqual(LiveEdit(from: "", to: "salom"), LiveEdit(from: "a", to: "asalom"))
        let edit = LiveEdit(from: "bugun hava", to: "bugun havo yaxshi")
        XCTAssertEqual(edit.erase, 1)
        XCTAssertEqual(edit.type, "o yaxshi")
        let less = LiveEdit(from: "шаҳар эди", to: "шаҳар")
        XCTAssertEqual(less.erase, 4)
        XCTAssertEqual(less.type, "")
        XCTAssertEqual(LiveEdit(from: "bir", to: "bir").erase, 0)
    }

    func testTheOldSwitchIsUnderstood() throws {
        let name = "bayon-tests"
        let d = try XCTUnwrap(UserDefaults(suiteName: name))
        defer { d.removePersistentDomain(forName: name) }
        XCTAssertEqual(Delivery.chosen(in: d), .end)
        d.set(false, forKey: "insertText")
        XCTAssertEqual(Delivery.chosen(in: d), .clipboard)
        d.set(Delivery.live.rawValue, forKey: Delivery.key)
        XCTAssertEqual(Delivery.chosen(in: d), .live)
    }
}

final class TriggerTests: XCTestCase {
    private func run(_ trigger: Trigger, live: Bool = false, _ events: [(TriggerLogic.Event, TimeInterval)]) -> [TriggerLogic.Action] {
        var logic = TriggerLogic()
        logic.trigger = trigger
        logic.typesLive = live
        var recording = false
        return events.compactMap { event, time in
            let action = logic.handle(event, at: time, recording: recording)
            switch action {
            case .start: recording = true
            case .stop, .cancel, .interrupt: recording = false
            case .none: return nil
            }
            return action
        }
    }

    func testHold() {
        XCTAssertEqual(run(.hold, [(.optionDown, 0), (.held, 0.12), (.optionUp, 3)]), [.start, .stop])
        // a quick tap, a shortcut before and during it
        XCTAssertEqual(run(.hold, [(.optionDown, 0), (.optionUp, 0.05), (.held, 0.12)]), [])
        XCTAssertEqual(run(.hold, [(.optionDown, 0), (.key, 0.05), (.held, 0.12), (.optionUp, 1)]), [])
        XCTAssertEqual(run(.hold, [(.optionDown, 0), (.held, 0.12), (.key, 1), (.optionUp, 2)]), [.start, .cancel])
    }

    func testTap() {
        let tap: [(TriggerLogic.Event, TimeInterval)] = [(.optionDown, 0), (.held, 0.12), (.optionUp, 0.2)]
        let again: [(TriggerLogic.Event, TimeInterval)] = [(.optionDown, 5), (.held, 5.12), (.optionUp, 5.2)]
        XCTAssertEqual(run(.tap, tap + again), [.start, .stop])
        // typing meanwhile is fine, Escape throws the words away
        XCTAssertEqual(run(.tap, tap + [(.key, 2), (.click, 3)] + again), [.start, .stop])
        XCTAssertEqual(run(.tap, tap + [(.escape, 2)]), [.start, .cancel])
        // Option+key and a long press are not taps
        XCTAssertEqual(run(.tap, [(.optionDown, 0), (.key, 0.1), (.optionUp, 0.2)]), [])
        XCTAssertEqual(run(.tap, [(.optionDown, 0), (.optionUp, 0.9)]), [])
    }

    func testLiveTypingEndsWhenTheUserDoesSomethingElse() {
        let tap: [(TriggerLogic.Event, TimeInterval)] = [(.optionDown, 0), (.optionUp, 0.2)]
        XCTAssertEqual(run(.tap, live: true, tap + [(.key, 2)]), [.start, .interrupt])
        XCTAssertEqual(run(.tap, live: true, tap + [(.click, 2)]), [.start, .interrupt])
        XCTAssertEqual(run(.hold, live: true, [(.optionDown, 0), (.held, 0.12), (.click, 1)]), [.start, .interrupt])
    }
}
