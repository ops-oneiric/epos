import XCTest

final class KeyboardTests: XCTestCase {
    private func type(_ c: Character, _ marks: Diacritic...) -> Character? {
        var out: Character? = c
        for m in marks { out = out.flatMap { GreekComposer.apply(m, to: $0) } }
        return out
    }

    func testComposesInAnyOrder() {
        XCTAssertEqual(type("α", .acute, .rough), "ἅ")
        XCTAssertEqual(type("α", .rough, .acute), "ἅ")
        XCTAssertEqual(type("ω", .circumflex, .iotaSubscript, .smooth), "ᾦ")
        XCTAssertEqual(type("ι", .acute, .diaeresis), "ΐ")
        XCTAssertEqual(type("Ω", .iotaSubscript, .circumflex, .rough), "ᾯ")
        XCTAssertEqual(type("ρ", .rough), "ῥ")
    }

    func testTogglesAndReplaces() {
        XCTAssertEqual(type("ε", .acute, .acute), "ε")
        XCTAssertEqual(type("ἄ", .grave), "ἂ")
        XCTAssertEqual(type("η", .smooth, .rough), "ἡ")
    }

    func testRejectsWhatGreekDoesNotWrite() {
        XCTAssertNil(type("ε", .circumflex))
        XCTAssertNil(type("ο", .iotaSubscript))
        XCTAssertNil(type("τ", .acute))
        XCTAssertNil(type("α", .diaeresis))
    }

    func testHeldKeyVariants() {
        let a = GreekComposer.variants(of: "α")
        XCTAssertEqual(Array(a.prefix(5)), ["ά", "ὰ", "ᾶ", "ἀ", "ἁ"])
        XCTAssertTrue(a.contains("ᾳ") && a.contains("ἅ") && a.contains("ᾷ"))
        XCTAssertFalse(GreekComposer.variants(of: "ε").contains("ᾳ"))
        XCTAssertEqual(GreekComposer.variants(of: "ρ"), ["ῤ", "ῥ"])
        XCTAssertTrue(GreekComposer.variants(of: "ι").contains("ΐ"))
        XCTAssertTrue(GreekComposer.variants(of: "τ").isEmpty)
    }

    func testFinalSigma() {
        XCTAssertEqual(GreekComposer.finalSigma(before: " ", previous: "σ"), "ς")
        XCTAssertEqual(GreekComposer.finalSigma(before: ".", previous: "σ"), "ς")
        XCTAssertNil(GreekComposer.finalSigma(before: "α", previous: "σ"))
        XCTAssertNil(GreekComposer.finalSigma(before: " ", previous: "α"))
    }
}
