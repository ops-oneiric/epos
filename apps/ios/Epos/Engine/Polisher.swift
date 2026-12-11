import Foundation
import FoundationModels

/// What the on-device model is asked to produce: one sentence of English.
@Generable
struct FluentEnglish {
    @Guide(description: "The literal translation rewritten as natural English, with exactly the same meaning")
    var english: String
}

struct ValidationFailure: Decodable, Hashable {
    let check: String
    let detail: String
}

struct ValidateReply: Decodable {
    let accepted: Bool
    let failures: [ValidationFailure]
    let literal: String
}

/// The outcome of polishing one sentence. When validation rejects the
/// rewrite, `english` is the literal translation and `failures` says why.
struct PolishResult: Hashable {
    let literal: String
    let polished: String
    let accepted: Bool
    let failures: [ValidationFailure]
    let ms: Double

    var english: String { accepted ? polished : literal }
}

/// Fluent mode (PLAN §9.4). Tier 2: Apple's on-device Foundation Model
/// rewrites the literal English idiomatically, guided by the Greek and the
/// senses the engine chose. Tier 3: the engine checks the rewrite against
/// its own analysis, and the literal stands if anything was lost. Nothing
/// leaves the device. Rejections are logged locally, for the evaluation
/// screen and for improving the synonym lists.
enum Polisher {
    /// Whether the system model can run, and if not, why, in plain words.
    static var unavailableReason: String? {
        switch SystemLanguageModel.default.availability {
        case .available: nil
        case .unavailable(.deviceNotEligible): "This device does not support Apple Intelligence."
        case .unavailable(.appleIntelligenceNotEnabled): "Turn on Apple Intelligence in Settings to use fluent mode."
        case .unavailable(.modelNotReady): "The Apple Intelligence model is still downloading."
        case .unavailable: "Apple Intelligence is not available."
        }
    }

    static var isAvailable: Bool { unavailableReason == nil }

    static let instructions = """
        You polish literal English translations of Ancient Greek sentences for students. \
        Rewrite the literal translation as natural, idiomatic English. \
        Keep every person, thing, action, name and number, keep negations, and keep the tense. \
        Do not add anything that is not in the literal translation, and do not explain. \
        Change only word choice, articles and word order.
        """

    static func prompt(greek: String, literal: String, words: [ParsedWord]) -> String {
        let senses = words
            .filter { !$0.gloss.isEmpty && !$0.isPunctuation }
            .map { "\($0.form) (\($0.lemma)) = \($0.gloss)" }
            .joined(separator: "\n")
        return """
            Greek: \(greek)
            Literal translation: \(literal)
            Word senses:
            \(senses)
            """
    }

    static func polish(_ s: GreekSentence) async throws -> PolishResult {
        let start = Date()
        let session = LanguageModelSession(instructions: instructions)
        let response = try await session.respond(
            to: prompt(greek: s.greek, literal: s.english, words: s.words),
            generating: FluentEnglish.self,
            options: GenerationOptions(temperature: 0.2))
        let polished = response.content.english.trimmingCharacters(in: .whitespacesAndNewlines)
        let check = try await Engine.shared.validate(s.greek, polished: polished)
        let result = PolishResult(
            literal: s.english, polished: polished, accepted: check.accepted,
            failures: check.failures, ms: Date().timeIntervalSince(start) * 1000)
        if !result.accepted { PolishLog.record(greek: s.greek, result: result) }
        return result
    }
}

/// Rejected rewrites, kept on the device (Application Support) as JSON
/// lines, newest last and capped, so a learner can share them if they like.
enum PolishLog {
    static var url: URL {
        URL.applicationSupportDirectory.appending(path: "polish-rejections.jsonl")
    }

    static func record(greek: String, result: PolishResult) {
        let line: [String: Any] = [
            "date": ISO8601DateFormatter().string(from: .now),
            "greek": greek, "literal": result.literal, "polished": result.polished,
            "failures": result.failures.map { "\($0.check): \($0.detail)" },
        ]
        guard let data = try? JSONSerialization.data(withJSONObject: line) else { return }
        let fm = FileManager.default
        try? fm.createDirectory(at: URL.applicationSupportDirectory, withIntermediateDirectories: true)
        var lines = (try? String(contentsOf: url, encoding: .utf8))?.split(separator: "\n").map(String.init) ?? []
        lines.append(String(decoding: data, as: UTF8.self))
        try? lines.suffix(500).joined(separator: "\n").write(to: url, atomically: true, encoding: .utf8)
    }
}
