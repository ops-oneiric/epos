import SwiftUI

/// The Reference section (PLAN §5.5): the grammar, the dictionary and the
/// model paradigms, one at a time under a segmented switch.
struct ReferenceView: View {
    enum Part: String, CaseIterable, Identifiable {
        case grammar, dictionary, paradigms
        var id: String { rawValue }
        var label: String { rawValue.capitalized }
    }

    @SceneStorage("reference.part") private var part: Part = .grammar
    @State private var query = ""

    var body: some View {
        NavigationStack {
            List {
                Section {
                    Picker("Part", selection: $part) {
                        ForEach(Part.allCases) { Text($0.label).tag($0) }
                    }
                    .pickerStyle(.segmented)
                    .listRowBackground(Color.clear)
                    .listRowInsets(EdgeInsets(top: 4, leading: 0, bottom: 4, trailing: 0))
                }
                switch part {
                case .grammar: GrammarContents()
                case .dictionary: DictionaryPart(query: $query)
                case .paradigms: ModelParadigms()
                }
            }
            .scrollContentBackground(.hidden)
            .background(Theme.canvas.ignoresSafeArea())
            .navigationTitle("Reference")
            .toolbar { ToolbarItem(placement: .topBarTrailing) { SettingsButton() } }
            .referenceDestinations()
        }
        .onAppear { Engine.shared.warmDictionary() }
    }
}

/// The dictionary inside Reference: a search field, then results; before
/// anything is typed, a short guide to what the field accepts.
private struct DictionaryPart: View {
    @Binding var query: String

    var body: some View {
        Section {
            TextField("λόγος, logos, lo/gos, word…", text: $query)
                .font(Theme.greek(19))
                .textInputAutocapitalization(.never)
                .autocorrectionDisabled()
                .submitLabel(.search)
                .frame(minHeight: 44)
                .listRowBackground(Theme.mist)
        } footer: {
            if query.isEmpty {
                Text("Type Greek with or without accents, Beta Code, transliteration, any inflected form, or an English meaning.")
            }
        }
        DictionaryResults(query: query)
    }
}

/// Dictionary results for a query, as list rows linking to entries.
struct DictionaryResults: View {
    let query: String
    @State private var words: [DictionaryWord] = []
    @State private var error: String?

    var body: some View {
        // While there is a query there is always a row, even before results
        // arrive: an empty Group or Section would never appear, and its task
        // would never run.
        Section {
            if !words.isEmpty {
                ForEach(words) { w in
                    NavigationLink(value: ReferenceRoute.entry(w.lemma)) { DictionaryRow(word: w) }
                        .listRowBackground(Theme.mist)
                }
            } else if let error {
                Text(error).foregroundStyle(Theme.quiet).listRowBackground(Color.clear)
            } else if !query.trimmingCharacters(in: .whitespaces).isEmpty {
                HStack(spacing: 8) {
                    ProgressView()
                    Text("Searching…").foregroundStyle(Theme.quiet)
                }
                .listRowBackground(Color.clear)
            }
        } header: {
            if !words.isEmpty { Text("Dictionary") }
        }
        .task(id: query) {
            let q = query.trimmingCharacters(in: .whitespaces)
            guard !q.isEmpty else { words = []; error = nil; return }
            error = nil
            try? await Task.sleep(for: .milliseconds(150))
            guard !Task.isCancelled else { return }
            do {
                words = try await Engine.shared.search(q).words
                error = words.isEmpty ? "Nothing found for “\(q)”." : nil
            } catch {
                self.error = error.localizedDescription
            }
        }
    }
}

struct DictionaryRow: View {
    let word: DictionaryWord

    var body: some View {
        VStack(alignment: .leading, spacing: 3) {
            HStack(alignment: .firstTextBaseline, spacing: 8) {
                Text(word.lemma).font(Theme.greek(21)).foregroundStyle(Theme.ink)
                if let form = word.form {
                    Text("from \(form)").font(.footnote).foregroundStyle(Theme.quiet)
                }
            }
            Text(word.gloss)
                .font(Theme.englishBody)
                .foregroundStyle(Theme.quiet)
                .lineLimit(2)
        }
        .padding(.vertical, 2)
        .accessibilityElement(children: .combine)
    }
}

/// The paradigms a grammar prints for each class of word, as links to the
/// paradigm explorer.
private struct ModelParadigms: View {
    static let groups: [(String, [(String, String)])] = [
        ("Nouns", [
            ("χώρα", "first declension, long α"), ("θάλαττα", "first declension, short α"),
            ("τιμή", "first declension, η"), ("πολίτης", "first declension, masculine"),
            ("λόγος", "second declension"), ("δῶρον", "second declension, neuter"),
            ("φύλαξ", "third declension, stop stem"), ("σῶμα", "third declension, neuter"),
            ("πόλις", "third declension, ι stem"), ("βασιλεύς", "third declension, ευ stem"),
            ("γένος", "third declension, σ stem"),
        ]),
        ("Adjectives", [
            ("ἀγαθός", "first and second declension"), ("ἀληθής", "third declension"),
            ("πᾶς", "mixed declension"),
        ]),
        ("Pronouns", [("αὐτός", "intensive and personal"), ("οὗτος", "demonstrative"), ("τίς", "interrogative")]),
        ("Verbs", [
            ("λύω", "thematic, ω verb"), ("τιμάω", "contract in α"), ("ποιέω", "contract in ε"),
            ("δηλόω", "contract in ο"), ("δίδωμι", "μι verb"), ("τίθημι", "μι verb"),
            ("ἵστημι", "μι verb"), ("εἰμί", "be"),
        ]),
    ]

    var body: some View {
        ForEach(Self.groups, id: \.0) { group in
            Section(group.0) {
                ForEach(group.1, id: \.0) { lemma, note in
                    NavigationLink(value: ReferenceRoute.paradigm(lemma)) {
                        VStack(alignment: .leading, spacing: 2) {
                            Text(lemma).font(Theme.greek(21)).foregroundStyle(Theme.ink)
                            Text(note).font(Theme.englishBody).foregroundStyle(Theme.quiet)
                        }
                        .accessibilityElement(children: .combine)
                    }
                    .listRowBackground(Theme.mist)
                }
            }
        }
    }
}
