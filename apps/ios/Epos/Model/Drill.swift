import Foundation

/// How a written answer compares with the forms a drill accepts.
enum AnswerCheck: Equatable {
    /// One of the accepted forms, accents and breathings too.
    case right
    /// The right letters, but an accent, breathing or iota subscript differs.
    case accents
    case wrong

    /// A grave counts as an acute (a form on its own takes the acute), and
    /// spaces and final punctuation are ignored.
    static func check(_ typed: String, against answers: [String]) -> AnswerCheck {
        let t = exact(typed)
        guard !t.isEmpty else { return .wrong }
        if answers.contains(where: { exact($0) == t }) { return .right }
        let bare = letters(t)
        if answers.contains(where: { letters(exact($0)) == bare }) { return .accents }
        return .wrong
    }

    static func exact(_ s: String) -> String {
        let trimmed = s.trimmingCharacters(in: .whitespacesAndNewlines.union(.punctuationCharacters))
        let nfd = trimmed.decomposedStringWithCanonicalMapping.lowercased()
        return String(String.UnicodeScalarView(nfd.unicodeScalars.map { $0 == "\u{300}" ? "\u{301}" : $0 }))
            .precomposedStringWithCanonicalMapping
    }

    static func letters(_ s: String) -> String {
        s.folding(options: [.diacriticInsensitive, .caseInsensitive], locale: nil)
            .replacingOccurrences(of: "ς", with: "σ")
    }
}
