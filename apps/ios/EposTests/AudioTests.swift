import SwiftUI
import XCTest
@testable import Epos

/// Recording names and citations (audio/README.md).
final class AudioTests: XCTestCase {
    let works = ["homer.iliad", "plato.apology", "nt.john", "nt.1-john"]

    func testParseNames() {
        XCTAssertEqual(AudioPassage.parse("homer.iliad.1.1-7", works: works).map { [$0.0, $0.1, $0.2] },
                       ["homer.iliad", "1.1", "1.7"])
        XCTAssertEqual(AudioPassage.parse("nt.john.1.1-2.5", works: works).map { [$0.0, $0.1, $0.2] },
                       ["nt.john", "1.1", "2.5"])
        XCTAssertEqual(AudioPassage.parse("nt.1-john.1.1-4", works: works).map { [$0.0, $0.1, $0.2] },
                       ["nt.1-john", "1.1", "1.4"])
        XCTAssertEqual(AudioPassage.parse("plato.apology.17a-18a", works: works).map { [$0.0, $0.1, $0.2] },
                       ["plato.apology", "17a", "18a"])
        XCTAssertEqual(AudioPassage.parse("homer.iliad.24.1", works: works).map { [$0.1, $0.2] }, ["24.1", "24.1"])
        XCTAssertNil(AudioPassage.parse("homer.odyssey.1.1-10", works: works))
    }

    func testUnitOfCitation() {
        let refs = ["17", "18", "19"]
        XCTAssertEqual(AudioPassage.unit(of: "18", in: refs), 1)
        XCTAssertEqual(AudioPassage.unit(of: "17a", in: refs), 0)
        XCTAssertNil(AudioPassage.unit(of: "20b", in: refs))
    }

    func testSpokenWordIsMarked() {
        let unit = ReadUnit(ref: "1.1", text: "μῆνιν ἄειδε θεά", marks: [],
                            words: [ReadWord(at: 0, len: 5, lemma: nil, tag: nil),
                                    ReadWord(at: 6, len: 5, lemma: nil, tag: nil),
                                    ReadWord(at: 12, len: 3, lemma: nil, tag: nil)])
        guard case .text(let s) = UnitView.blocks(unit, verse: true, spoken: 1).first else {
            return XCTFail("no text block")
        }
        let marked = s.runs.filter { $0.backgroundColor != nil }.map { String(s[$0.range].characters) }
        XCTAssertEqual(marked, ["ἄειδε"])
        XCTAssertEqual(s.runs.filter { $0.link != nil }.count, 3)
    }

    func testSentenceAroundWord() {
        let text = "ὁ μὲν ἦλθεν. ὁ δὲ ἔμενεν· καὶ τότε" as NSString
        XCTAssertEqual(WorkView.sentence(in: text, around: 15), "ὁ δὲ ἔμενεν·")
    }
}
