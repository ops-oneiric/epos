import EposCore
import Foundation

enum EngineError: LocalizedError {
    case failed(String)

    var errorDescription: String? {
        switch self {
        case .failed(let message): message
        }
    }
}

/// The Rust engine behind its C ABI (core/epos-ffi): JSON requests in, JSON
/// replies out. Calls run on one serial queue, off the main thread; the
/// engine loads its parts on first use.
final class Engine: @unchecked Sendable {
    static let shared = Engine()

    /// The bundled grammar folder holds the compiled morphology.
    let hasAssets: Bool
    /// Greek → English also needs the trained tagger and parser.
    let canTranslate: Bool
    /// The reader's library (`build/library.bin`).
    let hasLibrary: Bool

    private let queue = DispatchQueue(label: "org.epos.engine", qos: .userInitiated)
    private let decoder: JSONDecoder = {
        let d = JSONDecoder()
        d.keyDecodingStrategy = .convertFromSnakeCase
        return d
    }()

    private init() {
        let fm = FileManager.default
        if let root = Bundle.main.url(forResource: "Grammar", withExtension: nil) {
            hasAssets = fm.fileExists(atPath: root.appending(path: "build/morph.bin").path(percentEncoded: false))
            canTranslate = fm.fileExists(atPath: root.appending(path: "models/parser.bin").path(percentEncoded: false))
            hasLibrary = fm.fileExists(atPath: root.appending(path: "build/library.bin").path(percentEncoded: false))
            _ = epos_init(root.path(percentEncoded: false))
        } else {
            hasAssets = false
            canTranslate = false
            hasLibrary = false
        }
    }

    /// Send a request and decode the reply.
    func call<Reply: Decodable>(_ request: [String: Any], as _: Reply.Type = Reply.self) async throws -> Reply {
        guard hasAssets else {
            throw EngineError.failed("Engine assets are missing. Run tools/ios/bundle-assets.sh and rebuild.")
        }
        let body = try JSONSerialization.data(withJSONObject: request)
        let text = String(decoding: body, as: UTF8.self)
        let data: Data = await withCheckedContinuation { cont in
            queue.async {
                let reply = epos_call(text)
                let data = reply.map { Data(bytes: $0, count: strlen($0)) } ?? Data()
                epos_free(reply)
                cont.resume(returning: data)
            }
        }
        let status = try decoder.decode(Status.self, from: data)
        guard status.ok else { throw EngineError.failed(status.error ?? "The engine could not answer.") }
        return try decoder.decode(Reply.self, from: data)
    }

    /// Load the engines ahead of first use, in the background.
    func warm() {
        guard hasAssets else { return }
        let parts = canTranslate ? ["compose", "translate"] : ["compose"]
        Task.detached(priority: .utility) {
            let _: Status? = try? await self.call(["op": "warm", "parts": parts])
        }
    }

    /// Build the dictionary's search index, when a section that searches
    /// first appears.
    func warmDictionary() {
        guard hasAssets else { return }
        Task.detached(priority: .utility) {
            let _: Status? = try? await self.call(["op": "warm", "parts": ["dictionary"]])
        }
    }

    // MARK: Requests

    func search(_ query: String) async throws -> SearchReply {
        try await call(["op": "search", "query": query])
    }

    func entry(_ lemma: String) async throws -> EntryReply {
        try await call(["op": "entry", "lemma": lemma])
    }

    func library() async throws -> [LibraryWork] {
        try await call(["op": "library"], as: LibraryReply.self).works
    }

    func contents(_ work: String) async throws -> ContentsReply {
        try await call(["op": "contents", "work": work])
    }

    /// Units `from`… of a work; a page ends after `count` units or about
    /// 4,000 words, and `next` says where the following one starts.
    func read(_ work: String, from: Int, count: Int = 60) async throws -> ReadReply {
        try await call(["op": "read", "work": work, "from": from, "count": count])
    }

    func lessons() async throws -> [Lesson] {
        try await call(["op": "lessons"], as: LessonsReply.self).lessons
    }

    /// `count` questions on a lesson's forms; the same seed deals the same.
    func drill(lesson: String, count: Int = 10, seed: UInt64? = nil) async throws -> DrillReply {
        var req: [String: Any] = ["op": "drill", "lesson": lesson, "count": count]
        if let seed { req["seed"] = seed }
        return try await call(req)
    }

    /// Mark a Greek translation: word order is free; Check my Greek judges
    /// what differs from every model answer.
    func mark(_ text: String, answers: [String]) async throws -> MarkReply {
        try await call(["op": "mark", "text": text, "answers": answers])
    }

    func toGreek(_ text: String, scheme: InputScheme) async throws -> String {
        var req: [String: Any] = ["op": "input", "text": text]
        if let s = scheme.engineName { req["scheme"] = s }
        return try await call(req, as: InputReply.self).greek
    }

    func translate(_ text: String) async throws -> TranslateReply {
        try await call(["op": "translate", "text": text])
    }

    func compose(_ text: String) async throws -> ComposeReply {
        try await call(["op": "compose", "text": text])
    }

    func check(_ text: String) async throws -> CheckReply {
        try await call(["op": "check", "text": text])
    }

    func inspect(_ word: String) async throws -> InspectReply {
        try await call(["op": "inspect", "word": word])
    }

    func paradigm(_ lemma: String) async throws -> ParadigmReply {
        try await call(["op": "paradigm", "lemma": lemma])
    }

    /// Tier 3: check a fluent rewrite against the engine's own analysis.
    func validate(_ greek: String, polished: String) async throws -> ValidateReply {
        try await call(["op": "validate", "text": greek, "polished": polished])
    }
}

/// How Latin letters typed in a Greek field are read.
enum InputScheme: String, CaseIterable, Identifiable {
    case auto, betaCode, transliteration, off

    var id: String { rawValue }

    var label: String {
        switch self {
        case .auto: "Automatic"
        case .betaCode: "Beta Code"
        case .transliteration: "Transliteration"
        case .off: "Off"
        }
    }

    var example: String {
        switch self {
        case .auto: "lo/gos or logos → λόγος / λογος"
        case .betaCode: "mh=nin a)/eide qea/ → μῆνιν ἄειδε θεά"
        case .transliteration: "mēnin aeide thea → μηνιν ἀειδε θεα"
        case .off: "Type with a Greek keyboard"
        }
    }

    var engineName: String? {
        switch self {
        case .betaCode: "beta"
        case .transliteration: "translit"
        default: nil
        }
    }
}
