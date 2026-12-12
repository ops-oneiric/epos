import XCTest
@testable import Epos

/// The engine through its C ABI, inside the app bundle. Also times the
/// PLAN §10.3 budgets on the simulator or device.
final class EngineTests: XCTestCase {
    let engine = Engine.shared

    override func setUp() async throws {
        try XCTSkipUnless(engine.hasAssets, "engine assets not bundled (tools/ios/bundle-assets.sh)")
    }

    func testInputConversion() async throws {
        let beta = try await engine.toGreek("mh=nin a)/eide qea/", scheme: .auto)
        XCTAssertEqual(beta, "μῆνιν ἄειδε θεά")
        let translit = try await engine.toGreek("anthrōpos", scheme: .transliteration)
        XCTAssertEqual(translit, "ἀνθρωπος")
    }

    func testInspect() async throws {
        let r = try await engine.inspect("λόγου")
        let a = try XCTUnwrap(r.analyses.first { $0.lemma == "λόγος" })
        XCTAssertEqual(a.parse, "noun, singular masculine genitive")
        XCTAssertEqual(a.parts, ["λογ", "ου"])
        XCTAssertFalse(a.lsj.isEmpty)
    }

    func testComposeAndCheck() async throws {
        let c = try await engine.compose("The man sees the horse.")
        XCTAssertEqual(c.sentences.first?.greek, "ὁ ἀνὴρ τὸν ἵππον ὁρᾷ.")
        let ok = try await engine.check("ὁ ἀνὴρ λύει τὸν ἵππον.")
        XCTAssertEqual(ok.errors, 0)
        let bad = try await engine.check("ἡ κόρη φιλεῖ τὸν πατήρ.")
        XCTAssertGreaterThan(bad.errors, 0)
    }

    func testParadigm() async throws {
        let p = try await engine.paradigm("λύω")
        XCTAssertTrue(p.forms.contains { $0.form == "ἔλυσαν" })
        XCTAssertEqual(p.principalParts.first?.forms.first, "λύω")
        XCTAssertEqual(p.tables.first?.title, "present indicative active")
        XCTAssertGreaterThan(ParadigmView.sections(p.tables).count, 4)
    }

    func testTranslate() async throws {
        try XCTSkipUnless(engine.canTranslate, "tagger and parser models not bundled")
        let r = try await engine.translate("ὁ ἄνθρωπος βλέπει τὸν ἵππον.")
        XCTAssertTrue(r.sentences.first?.english.contains("horse") ?? false)
    }

    /// The reader's library: works, contents and a page with analyses.
    func testLibrary() async throws {
        try XCTSkipUnless(engine.hasLibrary, "library not bundled")
        let works = try await engine.library()
        let iliad = try XCTUnwrap(works.first { $0.id == "homer.iliad" })
        XCTAssertTrue(iliad.isVerse)
        let contents = try await engine.contents("homer.iliad")
        XCTAssertEqual(contents.refs.first, "1.1")
        XCTAssertEqual(ContentsView.matches(contents, "1.100").first?.label, "1.100")
        let clock = ContinuousClock()
        var page: ReadReply?
        let elapsed = try await clock.measure { page = try await engine.read("homer.iliad", from: 0) }
        print("read: \(elapsed) for the first page")
        XCTAssertLessThan(elapsed, .milliseconds(300))
        let first = try XCTUnwrap(page?.units.first)
        XCTAssertEqual(first.ref, "1.1")
        let w = try XCTUnwrap(first.words.first)
        XCTAssertEqual((first.text as NSString).substring(with: NSRange(location: w.at, length: w.len)), "μῆνιν")
        // The full library is tagged in context; the sample of builds
        // without models takes each word's first analysis.
        if engine.canTranslate { XCTAssertEqual(w.lemma, "μῆνις") } else { XCTAssertNotNil(w.lemma) }
        let blocks = UnitView.blocks(first, verse: true)
        XCTAssertEqual(blocks.count, 1)
    }

    /// Single-word analysis budget: < 5 ms once loaded.
    func testWordBudget() async throws {
        _ = try await engine.inspect("λόγος")
        let clock = ContinuousClock()
        let words = ["ἔλυσαν", "ἀνθρώπων", "πόλεως", "ἐποίησε", "καλῶν", "ἦλθον", "δόξα", "φιλεῖ"]
        let elapsed = try await clock.measure {
            for w in words { _ = try await engine.inspect(w) }
        }
        let perWord = elapsed / words.count
        print("inspect: \(perWord) per word")
        XCTAssertLessThan(perWord, .milliseconds(5))
    }
}
