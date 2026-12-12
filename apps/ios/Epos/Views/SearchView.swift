import SwiftUI

/// Search across the app (PLAN §5.1): dictionary words and grammar topics
/// now; passages of the library from M9.
struct SearchView: View {
    @State private var query = ""

    var body: some View {
        NavigationStack {
            List {
                if query.isEmpty {
                    Section {
                        Text("Search Greek words in any form, English meanings and grammar topics. Greek can be typed with or without accents, in Beta Code or in transliteration.")
                            .font(Theme.englishBody)
                            .foregroundStyle(Theme.quiet)
                            .listRowBackground(Color.clear)
                    }
                } else {
                    // Topics about the query first, then words, then topics
                    // that only mention it.
                    let found = ReferenceGrammar.shared.search(query)
                    topicSection("Grammar", found.titled)
                    DictionaryResults(query: query)
                    topicSection("Mentioned in the grammar", found.mentioned)
                }
            }
            .scrollContentBackground(.hidden)
            .background(Theme.canvas.ignoresSafeArea())
            .navigationTitle("Search")
            .searchable(text: $query, prompt: "λόγος, logos, word, accent…")
            .textInputAutocapitalization(.never)
            .autocorrectionDisabled()
            .referenceDestinations()
        }
        .onAppear { Engine.shared.warmDictionary() }
    }

    @ViewBuilder
    private func topicSection(_ title: String, _ topics: [ReferenceGrammar.Topic]) -> some View {
        if !topics.isEmpty {
            Section(title) {
                ForEach(topics.prefix(8)) { t in
                    NavigationLink(value: ReferenceRoute.topic(t.id)) { TopicRow(topic: t) }
                        .listRowBackground(Theme.mist)
                }
            }
        }
    }
}
