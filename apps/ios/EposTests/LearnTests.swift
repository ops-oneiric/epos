import XCTest
@testable import Epos

/// Learn (M10): answer checking, the review schedule, and the engine's
/// lessons and drills.
final class LearnTests: XCTestCase {
    func testAnswerCheck() {
        XCTAssertEqual(AnswerCheck.check("λύουσιν", against: ["λύουσι", "λύουσιν"]), .right)
        XCTAssertEqual(AnswerCheck.check(" λόγὸν ", against: ["λόγον"]), .accents)
        XCTAssertEqual(AnswerCheck.check("λόγον.", against: ["λόγον"]), .right)
        // A grave is read as an acute.
        XCTAssertEqual(AnswerCheck.check("τιμὴν", against: ["τιμήν"]), .right)
        XCTAssertEqual(AnswerCheck.check("λογον", against: ["λόγον"]), .accents)
        XCTAssertEqual(AnswerCheck.check("ελυσα", against: ["ἔλυσα"]), .accents)
        XCTAssertEqual(AnswerCheck.check("ἔλυσε", against: ["ἔλυσα"]), .wrong)
        XCTAssertEqual(AnswerCheck.check("", against: ["ἔλυσα"]), .wrong)
    }

    func testReviewSchedule() {
        var s = Review.State(interval: 0, ease: 2.5, reps: 0, lapses: 0)
        s = Review.next(s, .good)
        XCTAssertEqual(s.interval, 1)
        s = Review.next(s, .good)
        XCTAssertEqual(s.interval, 3)
        s = Review.next(s, .good)
        XCTAssertEqual(s.interval, 8)
        s = Review.next(s, .good)
        XCTAssertEqual(s.interval, 20)
        let lapsed = Review.next(s, .again)
        XCTAssertEqual(lapsed.interval, 0)
        XCTAssertEqual(lapsed.reps, 0)
        XCTAssertEqual(lapsed.lapses, 1)
        XCTAssertLessThan(lapsed.ease, s.ease)
        XCTAssertGreaterThanOrEqual(Review.next(s, .good).interval, Review.knownAfter)
        let now = Date(timeIntervalSince1970: 0)
        XCTAssertEqual(Review.due(after: lapsed, from: now), now.addingTimeInterval(600))
        XCTAssertEqual(Review.due(after: s, from: now), now.addingTimeInterval(20 * 86_400))
    }

    func testLessonsAndDrills() async throws {
        let engine = Engine.shared
        try XCTSkipUnless(engine.hasAssets, "engine assets not bundled (tools/ios/bundle-assets.sh)")
        let lessons = try await engine.lessons()
        XCTAssertGreaterThanOrEqual(lessons.count, 30)
        XCTAssertEqual(lessons.first?.id, "alphabet")
        XCTAssertTrue(lessons.allSatisfy { !$0.topics.isEmpty })
        if engine.hasLibrary {
            XCTAssertGreaterThan(lessons.reduce(0) { $0 + $1.examples.count }, 30)
        }
        XCTAssertGreaterThan(lessons.reduce(0) { $0 + $1.sentences.count }, 60)
        for lesson in lessons where lesson.hasDrill {
            let d = try await engine.drill(lesson: lesson.id, count: 6, seed: 9)
            XCTAssertFalse(d.items.isEmpty, lesson.id)
            for item in d.items {
                switch item.kind {
                case "parse":
                    let options = try XCTUnwrap(item.options)
                    XCTAssertEqual(options.count, 4, lesson.id)
                    XCTAssertTrue(options.indices.contains(try XCTUnwrap(item.answer)), lesson.id)
                case "produce":
                    XCTAssertFalse(try XCTUnwrap(item.answers).isEmpty, lesson.id)
                    XCTAssertNotNil(item.parse)
                case "to-greek":
                    XCTAssertNotNil(item.english)
                    XCTAssertFalse(try XCTUnwrap(item.answers).isEmpty, lesson.id)
                case "to-english":
                    XCTAssertNotNil(item.greek)
                    XCTAssertNotNil(item.english)
                default:
                    XCTFail("\(lesson.id): kind \(item.kind)")
                }
            }
        }
        let m = try await engine.mark("τοὺς ἵππους ἔχουσι οἱ στρατιῶται", answers: ["οἱ στρατιῶται τοὺς ἵππους ἔχουσιν."])
        XCTAssertEqual(m.verdict, "right")
    }
}
