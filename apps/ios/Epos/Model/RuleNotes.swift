import Foundation

/// A learner note for one engine or checker rule (grammar/notes/rules.json).
struct RuleNote: Decodable, Hashable {
    let title: String
    let note: String
    /// Sections of Smyth's *Greek Grammar* (1920).
    let smyth: [String]

    /// "Smyth §§ 1735, 1755".
    var citation: String? {
        switch smyth.count {
        case 0: nil
        case 1: "Smyth § \(smyth[0])"
        default: "Smyth §§ \(smyth.joined(separator: ", "))"
        }
    }
}

/// The notes are a small file in the bundled Grammar folder, read once.
/// Every rule the engine can name has one (a Rust test enforces it).
enum RuleNotes {
    private struct File: Decodable { let rules: [String: RuleNote] }

    static let all: [String: RuleNote] = {
        guard let url = Bundle.main.url(forResource: "rules", withExtension: "json", subdirectory: "Grammar/notes"),
              let data = try? Data(contentsOf: url),
              let file = try? JSONDecoder().decode(File.self, from: data)
        else { return [:] }
        return file.rules
    }()

    /// The note for a trace rule ("L5.verb") or a checker rule ("accent").
    static func note(for rule: String, checker: Bool = false) -> RuleNote? {
        all[checker ? "check.\(rule)" : rule]
    }
}
