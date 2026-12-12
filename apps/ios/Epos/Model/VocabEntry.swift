import Foundation
import SwiftData

/// How common a lemma is in the treebanks, in the bands a learner works
/// through: the first 250 words cover about half of running text.
enum FrequencyBand: Int, CaseIterable, Comparable, Identifiable {
    case core, common, useful, rare

    init(rank: Int?) {
        switch rank ?? .max {
        case ...250: self = .core
        case ...1000: self = .common
        case ...5000: self = .useful
        default: self = .rare
        }
    }

    var id: Int { rawValue }
    static func < (a: Self, b: Self) -> Bool { a.rawValue < b.rawValue }

    var label: String {
        switch self {
        case .core: "Top 250"
        case .common: "Top 1,000"
        case .useful: "Top 5,000"
        case .rare: "Rarer"
        }
    }
}

/// A word the learner saved from the Inspector, with the sense and the
/// sentence it was met in. Kept on the device only.
@Model
final class VocabEntry {
    var lemma: String
    /// The form first saved, its parse and the gloss chosen.
    var form: String
    var parse: String
    var gloss: String
    var rank: Int?
    var context: String?
    var added: Date
    var learned: Bool
    /// Spaced review (Model/Review.swift). Defaults let stores saved before
    /// review existed open unchanged.
    var due: Date? = nil
    var interval: Double = 0
    var ease: Double = 2.5
    var reps: Int = 0
    var lapses: Int = 0

    init(analysis a: Analysis, context: String?) {
        lemma = a.lemma
        form = a.form
        parse = a.parse
        gloss = a.gloss
        rank = a.rank
        self.context = context
        added = .now
        learned = false
    }

    /// A word saved from its dictionary entry, with no form or sentence.
    init(entry e: EntryReply) {
        lemma = e.lemma
        form = e.lemma
        parse = ""
        gloss = e.gloss
        rank = e.rank
        context = nil
        added = .now
        learned = false
    }

    var band: FrequencyBand { FrequencyBand(rank: rank) }
}
