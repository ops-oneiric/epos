import SwiftUI

/// The Read section (PLAN §5.5, D14): the library by author, then a reader
/// where every word can be tapped.
struct ReadView: View {
    /// Authors in library order, with their Greek names.
    static let greekNames: [String: String] = [
        "Homer": "Ὅμηρος",
        "Aeschylus": "Αἰσχύλος",
        "Sophocles": "Σοφοκλῆς",
        "Euripides": "Εὐριπίδης",
        "Plato": "Πλάτων",
        "Xenophon": "Ξενοφῶν",
        "Aristotle": "Ἀριστοτέλης",
        "Septuagint": "Ἑβδομήκοντα",
        "New Testament": "Καινὴ Διαθήκη",
    ]

    @State private var works: [LibraryWork] = []
    @State private var failure: String?
    @State private var filter = ""
    @State private var path = NavigationPath()
    @AppStorage(ReadingPosition.lastWorkKey) private var lastWork = ""

    private var authors: [(String, [LibraryWork])] {
        let shown = filter.isEmpty ? works : works.filter {
            $0.title.localizedCaseInsensitiveContains(filter) || $0.author.localizedCaseInsensitiveContains(filter)
        }
        var order: [String] = []
        var by: [String: [LibraryWork]] = [:]
        for w in shown {
            if by[w.author] == nil { order.append(w.author) }
            by[w.author, default: []].append(w)
        }
        return order.map { ($0, by[$0] ?? []) }
    }

    var body: some View {
        NavigationStack(path: $path) {
            List {
                if !Engine.shared.hasLibrary {
                    Section {
                        Text("This build has no library. Run tools/ios/bundle-assets.sh to add it.")
                            .font(Theme.englishBody).foregroundStyle(Theme.quiet)
                            .listRowBackground(Theme.mist)
                    }
                } else if let failure {
                    Text(failure).foregroundStyle(Theme.error).listRowBackground(Theme.mist)
                }
                if filter.isEmpty, !ReadingPosition.demo, let w = works.first(where: { $0.id == lastWork }) {
                    Section("Continue reading") {
                        NavigationLink(value: w) { WorkRow(work: w, showAuthor: true) }
                            .listRowBackground(Theme.mist)
                    }
                }
                ForEach(authors, id: \.0) { author, list in
                    Section {
                        ForEach(list) { w in
                            NavigationLink(value: w) { WorkRow(work: w, showAuthor: false) }
                                .listRowBackground(Theme.mist)
                        }
                    } header: {
                        AuthorHeader(english: author, greek: Self.greekNames[author])
                    }
                }
            }
            .scrollContentBackground(.hidden)
            .background(Theme.canvas.ignoresSafeArea())
            .navigationTitle("Read")
            .searchable(text: $filter, placement: .navigationBarDrawer(displayMode: .automatic), prompt: "Works and authors")
            .toolbar { ToolbarItem(placement: .topBarTrailing) { SettingsButton() } }
            .navigationDestination(for: LibraryWork.self) { WorkView(work: $0) }
            .referenceDestinations()
            .task {
                guard Engine.shared.hasLibrary, works.isEmpty else { return }
                do { works = try await Engine.shared.library() } catch { failure = error.localizedDescription }
            }
        }
    }
}

private struct AuthorHeader: View {
    let english: String
    let greek: String?

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            if let greek {
                Text(greek).font(Theme.greek(20)).foregroundStyle(Theme.ink).textCase(nil)
            }
            Text(english).font(.subheadline).foregroundStyle(Theme.quiet).textCase(nil)
        }
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(english)
        .accessibilityAddTraits(.isHeader)
    }
}

private struct WorkRow: View {
    let work: LibraryWork
    let showAuthor: Bool

    var body: some View {
        VStack(alignment: .leading, spacing: 2) {
            Text(work.title).font(.body).foregroundStyle(Theme.ink)
            Text(detail).font(.footnote).foregroundStyle(Theme.quiet)
        }
        .padding(.vertical, 2)
        .accessibilityElement(children: .combine)
    }

    private var detail: String {
        let words = work.words.formatted(.number.notation(.compactName))
        return showAuthor ? "\(work.author) · \(words) words" : "\(words) words"
    }
}

/// Where the reader left each work, kept on the phone (D17: nothing else).
enum ReadingPosition {
    static let lastWorkKey = "read.lastWork"
    private static let key = "read.positions"

    /// Screenshot and audit runs (`-demoMode`) always start at the beginning.
    static let demo = ProcessInfo.processInfo.arguments.contains("-demoMode")

    static func get(_ work: String) -> Int {
        if demo { return 0 }
        return (UserDefaults.standard.dictionary(forKey: key)?[work] as? Int) ?? 0
    }

    static func set(_ work: String, _ unit: Int) {
        var d = UserDefaults.standard.dictionary(forKey: key) ?? [:]
        d[work] = unit
        UserDefaults.standard.set(d, forKey: key)
        UserDefaults.standard.set(work, forKey: lastWorkKey)
    }
}
