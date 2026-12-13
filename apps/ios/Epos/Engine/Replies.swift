import Foundation

// Replies from core/epos-ffi. Keys arrive in snake_case.

struct Status: Decodable {
    let ok: Bool
    let error: String?
}

struct InputReply: Decodable {
    let greek: String
}

struct TranslateReply: Decodable {
    let input: String
    let sentences: [GreekSentence]
    let ms: Double
}

struct GreekSentence: Decodable, Hashable {
    let greek: String
    let english: String
    let words: [ParsedWord]
    let trace: [TraceStep]
}

struct ParsedWord: Decodable, Hashable {
    let form: String
    let lemma: String
    let tag: String
    let parse: String
    let head: Int
    let rel: String
    let source: String
    let gloss: String

    var isPunctuation: Bool { tag.hasPrefix("u") || form.allSatisfy { $0.isPunctuation } }
}

struct TraceStep: Decodable, Hashable {
    let rule: String
    /// 1-based indices of the Greek words involved (Greek → English only).
    let words: [Int]?
    let note: String
}

struct ComposeReply: Decodable {
    let sentences: [Composed]
    let ms: Double
}

struct Composed: Decodable, Hashable {
    let english: String?
    let greek: String?
    let frame: String?
    let trace: [TraceStep]?
    let error: String?
}

struct CheckReply: Decodable {
    let input: String
    let words: [String]
    let issues: [Issue]
    let errors: Int
    let corrected: String
    let accentsChecked: Bool
    let ms: Double
}

struct Issue: Decodable, Hashable {
    let word: Int
    let severity: String
    let rule: String
    let message: String
    let suggestion: String?

    var isError: Bool { severity == "error" }
}

struct InspectReply: Decodable {
    let word: String
    let analyses: [Analysis]
}

struct Analysis: Decodable, Hashable, Identifiable {
    var id: String { lemma + "|" + tag }
    let form: String
    let lemma: String
    let tag: String
    let parse: String
    let short: String
    let morphemes: String
    let exact: Bool
    let gloss: String
    let alternatives: [String]
    let readings: [ReadingItem]
    let lsj: [LsjSense]
    /// Frequency rank of the lemma in the treebanks (1 = ὁ), if attested.
    let rank: Int?

    var band: FrequencyBand { FrequencyBand(rank: rank) }

    /// Morphemes as the engine marks them: stem-ending ("λογ-ου").
    var parts: [String] {
        let p = morphemes.split(separator: "-").map(String.init).filter { !$0.isEmpty }
        return p.isEmpty ? [form] : p
    }
}

struct ReadingItem: Decodable, Hashable {
    let text: String
    let note: String?
}

struct LsjSense: Decodable, Hashable {
    let n: String?
    let level: Int?
    let tr: [String]
}

struct ParadigmReply: Decodable {
    let lemma: String
    let forms: [ParadigmForm]
    let tables: [ParadigmTable]
    let principalParts: [PrincipalPart]
}

/// A paradigm laid out as a grammar prints it; `cells[row][col]` lists the
/// forms of that cell (more than one where the lexicon has variants).
struct ParadigmTable: Decodable, Hashable, Identifiable {
    let title: String
    let rows: [String]
    let cols: [String]
    let cells: [[[String]]]
    var id: String { title }
}

struct PrincipalPart: Decodable, Hashable {
    let label: String
    let forms: [String]
}

struct ParadigmForm: Decodable, Hashable {
    let form: String
    let tag: String
    let parse: String
    let short: String
    let morphemes: String
}

/// Tier 3 validation of a fluent rewrite (op `validate`).
struct ValidateReply: Decodable {
    let accepted: Bool
    let failures: [ValidationFailure]
    let literal: String
}

struct ValidationFailure: Decodable, Hashable {
    let check: String
    let detail: String
}

struct SearchReply: Decodable {
    let query: String
    let words: [DictionaryWord]
}

/// One dictionary search result.
struct DictionaryWord: Decodable, Hashable, Identifiable {
    let lemma: String
    let gloss: String
    let pos: String?
    let rank: Int?
    /// How it matched: lemma, form, meaning, prefix, gloss or alternative.
    let match: String
    /// The inflected form typed, when the match is a form of this lemma.
    let form: String?

    var id: String { lemma }
    var band: FrequencyBand { FrequencyBand(rank: rank) }
}

struct EntryReply: Decodable {
    let lemma: String
    let gloss: String
    let alternatives: [String]
    let frames: [String]
    let pos: String?
    /// reviewed, draft (curated, not yet reviewed), lsj or wiktionary.
    let source: String
    let rank: Int?
    let lsj: [LsjSense]

    var band: FrequencyBand { FrequencyBand(rank: rank) }

    var partOfSpeech: String? {
        switch pos ?? "" {
        case "n": "noun"
        case "v": "verb"
        case "a": "adjective"
        case "p": "pronoun"
        case "d": "adverb"
        case "r": "preposition"
        case "c": "conjunction"
        case "g": "particle"
        case "i": "interjection"
        case "l": "article"
        default: nil
        }
    }
}

// MARK: Library (PLAN §5.5)

struct LibraryReply: Decodable {
    let works: [LibraryWork]
}

struct LibraryWork: Decodable, Hashable, Identifiable {
    let id: String
    let author: String
    let title: String
    let levels: [String]
    let units: Int
    let words: Int

    /// Verse is cited by line and shown line by line.
    var isVerse: Bool { levels.last?.lowercased() == "line" }
}

struct ContentsReply: Decodable {
    let work: String
    let levels: [String]
    let refs: [String]
}

struct ReadReply: Decodable {
    let work: String
    let units: [ReadUnit]
    let total: Int
    let from: Int
    let next: Int?
}

struct ReadUnit: Decodable, Hashable {
    let ref: String
    let text: String
    let marks: [ReadMark]
    let words: [ReadWord]
}

/// A paragraph, page, line or speaker inside a unit; `at` counts UTF-16
/// code units of the unit's text.
struct ReadMark: Decodable, Hashable {
    let at: Int
    let kind: String
    let label: String
}

/// A word of a unit: where it is (UTF-16) and the lemma and tag worked out
/// for it in context when the library was built.
struct ReadWord: Decodable, Hashable {
    let at: Int
    let len: Int
    let lemma: String?
    let tag: String?
}

// MARK: Learn (M10)

struct LessonsReply: Decodable {
    let lessons: [Lesson]
}

/// A lesson of grammar/learn/lessons.toml, with its reference topics and
/// example sentences from the library.
struct Lesson: Decodable, Identifiable, Hashable {
    let id: String
    let title: String
    let topics: [LessonTopic]
    let drill: DrillSpec?
    let examples: [LessonExample]
    let sentences: [LessonSentence]

    /// A drill of forms, of translation, or both.
    var hasDrill: Bool { drill != nil || !sentences.isEmpty }
}

/// A translation sentence: the English and every accepted Greek answer;
/// `composes` says whether Epos's own composer reaches one of them.
struct LessonSentence: Decodable, Hashable {
    let english: String
    let greek: [String]
    let composes: Bool
}

struct LessonTopic: Decodable, Hashable {
    let id: String
    let title: String
}

struct DrillSpec: Decodable, Hashable {
    let lemmas: [String]
    let tags: [String]
    let kinds: [String]
}

/// A library sentence for a lesson; the word it shows is at `at` (UTF-16)
/// for `len`.
struct LessonExample: Decodable, Hashable, Identifiable {
    let work: String
    let author: String
    let title: String
    let unit: Int
    let text: String
    let at: Int
    let len: Int
    let lemma: String
    let tag: String

    var id: String { "\(work)/\(unit)/\(at)/\(text.prefix(12))" }
}

struct DrillReply: Decodable {
    let items: [DrillItem]
    let cells: Int
}

struct DrillParse: Decodable, Hashable {
    let tag: String
    let parse: String
    let short: String
}

/// One question: `parse` (name `form`: `options`, of which `answer` is
/// right; `also` lists every parse the form has) or `produce` (write the
/// form of `lemma` for `parse`; any of `answers` is right).
/// Translation items: `to-greek` (write the Greek of `english`; marked
/// against `answers`) and `to-english` (put `greek` into English; the
/// learner compares with `english`).
struct DrillItem: Decodable, Hashable {
    let kind: String
    let lemma: String?
    let english: String?
    let greek: String?
    let form: String?
    let options: [DrillParse]?
    let answer: Int?
    let also: [DrillParse]?
    let parse: DrillParse?
    let answers: [String]?
}

/// How a Greek translation compares with the model answers (`mark`).
struct MarkReply: Decodable {
    /// right, accents, errors or different.
    let verdict: String
    let answer: String
    let issues: [Issue]?
    let corrected: String?
}
