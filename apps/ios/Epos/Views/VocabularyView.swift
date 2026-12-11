import SwiftData
import SwiftUI

/// Saved words, grouped by frequency band so the commonest come first.
struct VocabularyView: View {
    @Environment(\.dismiss) private var dismiss
    @Environment(\.modelContext) private var context
    @Query(sort: \VocabEntry.added, order: .reverse) private var entries: [VocabEntry]
    @AppStorage("vocab.hideLearned") private var hideLearned = false
    @State private var inspecting: InspectTarget?

    var body: some View {
        let shown = entries.filter { !(hideLearned && $0.learned) }
        let bands = Dictionary(grouping: shown, by: \.band)
        NavigationStack {
            Group {
                if entries.isEmpty {
                    ContentUnavailableView(
                        "No words yet", systemImage: "character.book.closed",
                        description: Text("Tap a Greek word, then Save to vocabulary."))
                } else {
                    List {
                        ForEach(FrequencyBand.allCases) { band in
                            if let rows = bands[band], !rows.isEmpty {
                                Section {
                                    ForEach(rows.sorted { ($0.rank ?? .max, $0.lemma) < ($1.rank ?? .max, $1.lemma) }) { e in
                                        row(e)
                                    }
                                } header: {
                                    Text("\(band.label) · \(rows.count)")
                                }
                            }
                        }
                    }
                    .scrollContentBackground(.hidden)
                }
            }
            .background(Theme.canvas)
            .navigationTitle("Vocabulary")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .topBarLeading) {
                    Toggle(isOn: $hideLearned) { Label("Hide learned", systemImage: "eye.slash") }
                        .toggleStyle(.button)
                }
                ToolbarItem(placement: .confirmationAction) {
                    Button("Done") { dismiss() }
                }
            }
            .sheet(item: $inspecting) { t in InspectorView(word: t.word, context: t.context) }
        }
    }

    private func row(_ e: VocabEntry) -> some View {
        Button {
            inspecting = InspectTarget(word: e.lemma, context: e.context)
        } label: {
            VStack(alignment: .leading, spacing: 3) {
                HStack(alignment: .firstTextBaseline) {
                    Text(e.lemma).font(Theme.greek(21)).foregroundStyle(e.learned ? Theme.quiet : Theme.ink)
                    Spacer()
                    Text(e.gloss).font(.callout).foregroundStyle(Theme.quiet).lineLimit(1)
                }
                if let c = e.context {
                    Text(c).font(Theme.greek(14)).foregroundStyle(Theme.quiet).lineLimit(2)
                }
            }
        }
        .buttonStyle(.plain)
        .listRowBackground(Theme.mist)
        .swipeActions(edge: .leading) {
            Button(e.learned ? "Unlearn" : "Learned", systemImage: e.learned ? "arrow.uturn.backward" : "checkmark") {
                e.learned.toggle()
            }
            .tint(Theme.aetherStart)
        }
        .swipeActions(edge: .trailing) {
            Button("Delete", systemImage: "trash", role: .destructive) { context.delete(e) }
        }
    }
}
