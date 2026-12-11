import Foundation

/// The reference grammar (PLAN §5.5), built from grammar/reference by
/// tools/reference/build.py into the bundled Grammar/build/reference.json.
struct ReferenceGrammar: Decodable {
    let parts: [Part]

    struct Part: Decodable, Identifiable, Hashable {
        let id: String
        let title: String
        let smyth: [String]
        let chapters: [Chapter]
    }

    struct Chapter: Decodable, Identifiable, Hashable {
        let id: String
        let title: String
        let smyth: [String]
        let intro: String
        let topics: [Topic]
    }

    struct Topic: Decodable, Identifiable, Hashable {
        let id: String
        let title: String
        let smyth: [String]
        /// Engine rules this topic explains (trace and checker rule names).
        let rules: [String]
        /// "draft" until the reviewer has read it, then "reviewed".
        let status: String
        let blocks: [Block]

        var isReviewed: Bool { status == "reviewed" }
        var citation: String { Smyth.cite(smyth) }

        /// All the text of the topic, for search.
        var searchText: String {
            ([title] + blocks.map(\.text)).joined(separator: " ")
        }
    }

    enum Block: Decodable, Hashable {
        case heading(String)
        case paragraph(String)
        case list([String])
        case table(head: [String], rows: [[String]])
        case example(greek: String, english: String, cite: String?)
        case paradigm(lemma: String, table: String?)
        case aside(String)

        private enum Key: String, CodingKey { case h, p, list, table, ex, paradigm, aside }
        private struct Table: Decodable { let head: [String]; let rows: [[String]] }
        private struct Example: Decodable { let greek: String; let english: String; let cite: String? }
        private struct Paradigm: Decodable { let lemma: String; let table: String? }

        init(from decoder: Decoder) throws {
            let c = try decoder.container(keyedBy: Key.self)
            if let s = try c.decodeIfPresent(String.self, forKey: .h) { self = .heading(s) }
            else if let s = try c.decodeIfPresent(String.self, forKey: .p) { self = .paragraph(s) }
            else if let l = try c.decodeIfPresent([String].self, forKey: .list) { self = .list(l) }
            else if let t = try c.decodeIfPresent(Table.self, forKey: .table) { self = .table(head: t.head, rows: t.rows) }
            else if let e = try c.decodeIfPresent(Example.self, forKey: .ex) { self = .example(greek: e.greek, english: e.english, cite: e.cite) }
            else if let p = try c.decodeIfPresent(Paradigm.self, forKey: .paradigm) { self = .paradigm(lemma: p.lemma, table: p.table) }
            else if let s = try c.decodeIfPresent(String.self, forKey: .aside) { self = .aside(s) }
            else { throw DecodingError.dataCorrupted(.init(codingPath: decoder.codingPath, debugDescription: "unknown block")) }
        }

        var text: String {
            switch self {
            case .heading(let s), .paragraph(let s), .aside(let s): s
            case .list(let l): l.joined(separator: " ")
            case .table(let head, let rows): (head + rows.flatMap { $0 }).joined(separator: " ")
            case .example(let g, let e, _): g + " " + e
            case .paradigm(let lemma, _): lemma
            }
        }
    }

    /// Loaded once from the bundle; empty if the file is missing.
    static let shared: ReferenceGrammar = {
        guard let url = Bundle.main.url(forResource: "reference", withExtension: "json", subdirectory: "Grammar/build"),
              let data = try? Data(contentsOf: url),
              let g = try? JSONDecoder().decode(ReferenceGrammar.self, from: data)
        else { return ReferenceGrammar(parts: []) }
        return g
    }()

    var topics: [Topic] { parts.flatMap { $0.chapters.flatMap(\.topics) } }

    func topic(_ id: String) -> Topic? { topics.first { $0.id == id } }

    func chapter(_ id: String) -> Chapter? {
        parts.lazy.flatMap(\.chapters).first { $0.id == id }
    }

    /// The topic that explains an engine rule, for "Read more" links.
    func topic(forRule rule: String) -> Topic? { topics.first { $0.rules.contains(rule) } }

    /// Topics whose title contains every word of the query, and topics
    /// whose text does (only for queries of three letters or more, since
    /// shorter ones match almost everything).
    func search(_ query: String) -> (titled: [Topic], mentioned: [Topic]) {
        let words = query.lowercased().split(separator: " ").map(String.init)
        guard !words.isEmpty else { return ([], []) }
        let titled = topics.filter { t in words.allSatisfy { t.title.lowercased().contains($0) } }
        guard query.count >= 3 else { return (titled, []) }
        let mentioned = topics.filter { t in
            !titled.contains(t) && words.allSatisfy { t.searchText.lowercased().contains($0) }
        }
        return (titled, mentioned)
    }
}

enum Smyth {
    /// "Smyth §§ 149–156, 159" (or § for a single section).
    static func cite(_ sections: [String]) -> String {
        let many = sections.count > 1 || sections.contains { $0.contains("–") }
        return sections.isEmpty ? "" : "Smyth \(many ? "§§" : "§") \(sections.joined(separator: ", "))"
    }
}
