import Foundation

/// Polytonic composition for the Epos keyboard. Diacritics are typed
/// after the letter they belong to: α then ´ gives ά, then the rough
/// breathing gives ἅ. Tapping a mark again removes it, and an accent or
/// breathing replaces another of its kind. Only combinations Greek
/// actually writes are accepted.
enum Diacritic: String, CaseIterable, Identifiable {
    case smooth, rough, acute, grave, circumflex, iotaSubscript, diaeresis

    var id: String { rawValue }

    var scalar: Unicode.Scalar {
        switch self {
        case .smooth: "\u{0313}"
        case .rough: "\u{0314}"
        case .acute: "\u{0301}"
        case .grave: "\u{0300}"
        case .circumflex: "\u{0342}"
        case .iotaSubscript: "\u{0345}"
        case .diaeresis: "\u{0308}"
        }
    }

    /// The mark as a key label, on a dotted circle.
    var label: String { "\u{25CC}" + String(Character(scalar)) }

    var name: String {
        switch self {
        case .smooth: "smooth breathing"
        case .rough: "rough breathing"
        case .acute: "acute"
        case .grave: "grave"
        case .circumflex: "circumflex"
        case .iotaSubscript: "iota subscript"
        case .diaeresis: "diaeresis"
        }
    }

    /// Marks of one kind replace each other.
    fileprivate var group: [Unicode.Scalar] {
        switch self {
        case .smooth, .rough: ["\u{0313}", "\u{0314}"]
        case .acute, .grave, .circumflex: ["\u{0301}", "\u{0300}", "\u{0342}"]
        case .iotaSubscript: ["\u{0345}"]
        case .diaeresis: ["\u{0308}"]
        }
    }
}

enum GreekComposer {
    private static let vowels: Set<Character> = ["α", "ε", "η", "ι", "ο", "υ", "ω"]
    private static let long: Set<Character> = ["α", "η", "ι", "υ", "ω"]
    private static let iotaHosts: Set<Character> = ["α", "η", "ω"]

    /// `c` with `mark` toggled, or nil if Greek does not write that.
    static func apply(_ mark: Diacritic, to c: Character) -> Character? {
        let scalars = Array(String(c).decomposedStringWithCanonicalMapping.unicodeScalars)
        guard let first = scalars.first else { return nil }
        let base = Character(first)
        let lower = Character(String(base).lowercased())
        var marks = Array(scalars.dropFirst())
        if let i = marks.firstIndex(of: mark.scalar) {
            marks.remove(at: i)
        } else {
            switch mark {
            case .smooth, .rough:
                guard vowels.contains(lower) || lower == "ρ" else { return nil }
            case .acute, .grave:
                guard vowels.contains(lower) else { return nil }
            case .circumflex:
                guard long.contains(lower) else { return nil }
            case .iotaSubscript:
                guard iotaHosts.contains(lower) else { return nil }
            case .diaeresis:
                guard lower == "ι" || lower == "υ" else { return nil }
            }
            marks.removeAll { mark.group.contains($0) }
            marks.append(mark.scalar)
        }
        // Breathing and accent share a combining class, so Unicode keeps
        // them in the order given: write them in the order it precomposes.
        let order: [Unicode.Scalar] = ["\u{0313}", "\u{0314}", "\u{0308}", "\u{0301}", "\u{0300}", "\u{0342}", "\u{0345}"]
        marks.sort { (order.firstIndex(of: $0) ?? 99) < (order.firstIndex(of: $1) ?? 99) }
        var s = String.UnicodeScalarView()
        s.append(first)
        s.append(contentsOf: marks)
        let composed = String(s).precomposedStringWithCanonicalMapping
        // Precomposed where Unicode has the letter; otherwise one character
        // of combining marks (a capital with only a circumflex, on its way
        // to Ὦ), which the engine normalises like any other input.
        guard composed.count == 1, let out = composed.first else { return nil }
        return out
    }

    /// The precomposed forms offered when a letter's key is held: the
    /// accents, breathings and their common combinations, in the order a
    /// learner reaches for them. Empty for letters that take no marks.
    static func variants(of c: Character) -> [Character] {
        let combos: [[Diacritic]] = [
            [.acute], [.grave], [.circumflex], [.smooth], [.rough],
            [.smooth, .acute], [.rough, .acute], [.smooth, .circumflex], [.rough, .circumflex],
            [.iotaSubscript], [.acute, .iotaSubscript], [.circumflex, .iotaSubscript],
            [.diaeresis], [.diaeresis, .acute],
        ]
        var out: [Character] = []
        for marks in combos {
            var x: Character? = c
            for m in marks { x = x.flatMap { apply(m, to: $0) } }
            if let x, x != c, !out.contains(x) { out.append(x) }
        }
        return out
    }

    /// Letters of the keyboard in Greek order by rows (the standard Greek
    /// layout, with ς where Latin has W).
    static let rows: [[Character]] = [
        ["ς", "ε", "ρ", "τ", "υ", "θ", "ι", "ο", "π"],
        ["α", "σ", "δ", "φ", "γ", "η", "ξ", "κ", "λ"],
        ["ζ", "χ", "ψ", "ω", "β", "ν", "μ"],
    ]

    /// What to replace before inserting `next`: a σ that ends a word
    /// becomes ς.
    static func finalSigma(before next: Character, previous: Character?) -> Character? {
        guard previous == "σ", !(next.isLetter) else { return nil }
        return "ς"
    }
}
