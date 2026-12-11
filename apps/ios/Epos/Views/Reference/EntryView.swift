import SwiftData
import SwiftUI

/// A dictionary entry: the headline gloss and its alternatives, how common
/// the word is, LSJ's senses, and links to the paradigm and My words.
struct EntryView: View {
    let lemma: String
    @Environment(\.modelContext) private var modelContext
    @Query private var saved: [VocabEntry]
    @State private var reply: EntryReply?
    @State private var error: String?

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 22) {
                if let reply {
                    content(reply)
                } else if let error {
                    ContentUnavailableView("No entry", systemImage: "character.book.closed", description: Text(error))
                } else {
                    ProgressView().frame(maxWidth: .infinity, minHeight: 160)
                }
            }
            .padding(24)
            .frame(maxWidth: .infinity, alignment: .leading)
        }
        .background(Theme.canvas.ignoresSafeArea())
        .navigationTitle(lemma)
        .navigationBarTitleDisplayMode(.inline)
        .task {
            do { reply = try await Engine.shared.entry(lemma) } catch { self.error = error.localizedDescription }
        }
    }

    @ViewBuilder
    private func content(_ e: EntryReply) -> some View {
        VStack(alignment: .leading, spacing: 6) {
            Text(e.lemma).font(Theme.greek(40)).foregroundStyle(Theme.ink)
            if let pos = e.partOfSpeech {
                Text(pos).font(.subheadline).foregroundStyle(Theme.quiet)
            }
        }
        VStack(alignment: .leading, spacing: 6) {
            Text(e.gloss).font(Theme.englishLarge).foregroundStyle(Theme.ink)
            if !e.alternatives.isEmpty {
                Text("also: " + e.alternatives.joined(separator: ", "))
                    .font(Theme.englishBody).foregroundStyle(Theme.quiet)
            }
            ForEach(e.frames, id: \.self) { f in
                Text(f).font(.callout).foregroundStyle(Theme.quiet)
            }
        }
        FlowLayout(spacing: 8, lineSpacing: 8) {
            Chip(text: e.band.label).accessibilityLabel("Frequency: \(e.band.label)")
            if e.source == "draft" {
                Chip(text: "Gloss not yet reviewed")
            }
        }
        HStack(spacing: 10) {
            if e.pos == "n" || e.pos == "v" || e.pos == "a" || e.pos == "p" || e.pos == nil {
                NavigationLink(value: ReferenceRoute.paradigm(e.lemma)) {
                    Label("Paradigm", systemImage: "tablecells")
                        .padding(.horizontal, 16)
                        .frame(minHeight: 44)
                }
                .buttonStyle(.plain)
                .glassEffect(.regular.interactive(), in: .capsule)
            }
            saveButton(e)
        }
        if !e.lsj.isEmpty {
            VStack(alignment: .leading, spacing: 8) {
                Text("Liddell–Scott–Jones").font(.headline.weight(.regular)).foregroundStyle(Theme.ink)
                ForEach(Array(e.lsj.enumerated()), id: \.offset) { _, s in
                    HStack(alignment: .firstTextBaseline, spacing: 6) {
                        Text(s.n ?? "").font(.caption.weight(.semibold)).foregroundStyle(Theme.quiet)
                        Text(s.tr.joined(separator: "; ")).font(.callout).foregroundStyle(Theme.ink)
                    }
                    .padding(.leading, CGFloat(max((s.level ?? 1) - 1, 0)) * 14)
                }
            }
        }
    }

    private func saveButton(_ e: EntryReply) -> some View {
        let entry = saved.first { $0.lemma == e.lemma }
        return Button {
            withAnimation(.jelly) {
                if let entry { modelContext.delete(entry) } else { modelContext.insert(VocabEntry(entry: e)) }
            }
        } label: {
            Label(entry == nil ? "Add to My words" : "In My words", systemImage: entry == nil ? "plus" : "checkmark")
                .padding(.horizontal, 16)
                .frame(minHeight: 44)
                .contentShape(Capsule())
                .contentTransition(.symbolEffect(.replace))
        }
        .buttonStyle(.plain)
        .glassEffect(entry == nil ? .regular.interactive() : .regular.tint(Theme.aetherStart.opacity(0.35)).interactive(), in: .capsule)
    }
}

/// A small label in a soft capsule.
struct Chip: View {
    let text: String

    var body: some View {
        Text(text)
            .font(.caption.weight(.medium))
            .foregroundStyle(Theme.ink)
            .padding(.horizontal, 10)
            .padding(.vertical, 5)
            .background(Capsule().fill(Theme.mist))
    }
}
