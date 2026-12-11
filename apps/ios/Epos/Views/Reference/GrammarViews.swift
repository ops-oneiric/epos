import SwiftUI

/// The grammar's contents inside Reference: each part a section, each
/// chapter a row.
struct GrammarContents: View {
    private let grammar = ReferenceGrammar.shared

    var body: some View {
        if grammar.parts.isEmpty {
            Section {
                Text("The reference grammar is not in this build. Run tools/ios/bundle-assets.sh.")
                    .foregroundStyle(Theme.quiet)
            }
        }
        ForEach(grammar.parts) { part in
            Section {
                ForEach(part.chapters) { chapter in
                    NavigationLink(value: ReferenceRoute.chapter(chapter.id)) {
                        VStack(alignment: .leading, spacing: 2) {
                            Text(chapter.title).font(.body).foregroundStyle(Theme.ink)
                            Text(chapter.topics.count == 1 ? "1 topic" : "\(chapter.topics.count) topics").font(.footnote).foregroundStyle(Theme.quiet)
                        }
                        .accessibilityElement(children: .combine)
                    }
                    .listRowBackground(Theme.mist)
                }
            } header: {
                Text(part.title).font(.headline).foregroundStyle(Theme.quiet)
            }
        }
    }
}

struct ChapterView: View {
    let chapter: ReferenceGrammar.Chapter

    var body: some View {
        List {
            if !chapter.intro.isEmpty {
                Section {
                    Text(chapter.intro).font(Theme.englishBody).foregroundStyle(Theme.ink)
                        .listRowBackground(Color.clear)
                }
            }
            Section {
                ForEach(chapter.topics) { t in
                    NavigationLink(value: ReferenceRoute.topic(t.id)) { TopicRow(topic: t) }
                        .listRowBackground(Theme.mist)
                }
            } footer: {
                Text(Smyth.cite(chapter.smyth)).font(.footnote).foregroundStyle(Theme.quiet)
            }
        }
        .scrollContentBackground(.hidden)
        .background(Theme.canvas.ignoresSafeArea())
        .navigationTitle(chapter.title)
        .navigationBarTitleDisplayMode(.inline)
    }
}

struct TopicRow: View {
    let topic: ReferenceGrammar.Topic

    var body: some View {
        VStack(alignment: .leading, spacing: 2) {
            Text(topic.title).font(.body).foregroundStyle(Theme.ink)
            Text(topic.citation).font(.footnote).foregroundStyle(Theme.quiet)
        }
        .accessibilityElement(children: .combine)
    }
}

/// One topic of the reference grammar.
struct TopicView: View {
    let id: String
    @Environment(\.inspect) private var inspect

    var body: some View {
        ScrollView {
            if let t = ReferenceGrammar.shared.topic(id) {
                VStack(alignment: .leading, spacing: 18) {
                    Text(t.title).font(.largeTitle.weight(.light)).foregroundStyle(Theme.ink)
                    ForEach(Array(t.blocks.enumerated()), id: \.offset) { _, b in
                        block(b)
                    }
                    VStack(alignment: .leading, spacing: 4) {
                        Text(t.citation)
                        if !t.isReviewed { Text("Draft, not yet reviewed") }
                    }
                    .font(.footnote)
                    .foregroundStyle(Theme.quiet)
                    .padding(.top, 8)
                }
                .padding(24)
                .frame(maxWidth: .infinity, alignment: .leading)
            } else {
                ContentUnavailableView("No such topic", systemImage: "book.closed")
            }
        }
        .background(Theme.canvas.ignoresSafeArea())
        .navigationBarTitleDisplayMode(.inline)
    }

    @ViewBuilder
    private func block(_ b: ReferenceGrammar.Block) -> some View {
        switch b {
        case .heading(let s):
            Text(s).font(.title3.weight(.medium)).foregroundStyle(Theme.ink).padding(.top, 6)
                .accessibilityAddTraits(.isHeader)
        case .paragraph(let s):
            Text(Self.inline(s)).font(Theme.englishBody).foregroundStyle(Theme.ink)
        case .aside(let s):
            Text(Self.inline(s)).font(.callout).foregroundStyle(Theme.ink)
                .padding(16)
                .frame(maxWidth: .infinity, alignment: .leading)
                .background(RoundedRectangle(cornerRadius: 22, style: .continuous).fill(Theme.mist))
        case .list(let items):
            VStack(alignment: .leading, spacing: 8) {
                ForEach(Array(items.enumerated()), id: \.offset) { _, item in
                    HStack(alignment: .firstTextBaseline, spacing: 10) {
                        Text("•").foregroundStyle(Theme.quiet).accessibilityHidden(true)
                        Text(Self.inline(item)).font(Theme.englishBody).foregroundStyle(Theme.ink)
                    }
                }
            }
        case .table(let head, let rows):
            ReferenceTable(head: head, rows: rows)
        case .example(let greek, let english, let cite):
            VStack(alignment: .leading, spacing: 2) {
                FlowLayout(spacing: 2, lineSpacing: 0) {
                    ForEach(Array(greek.split(separator: " ").enumerated()), id: \.offset) { _, w in
                        let word = String(w)
                        if word.contains(where: \.isGreekLetter) {
                            WordButton(word: word, size: 22) { inspect(InspectTarget(word: word.greekWords.first ?? word, context: greek)) }
                        } else {
                            Text(word).font(Theme.greek(22)).foregroundStyle(Theme.quiet)
                        }
                    }
                }
                HStack(spacing: 8) {
                    Text(Self.inline(english)).font(.callout).foregroundStyle(Theme.quiet)
                    if let cite { Text(cite).font(.caption).foregroundStyle(Theme.quiet) }
                }
            }
            .padding(.leading, 12)
        case .paradigm(let lemma, let table):
            InlineParadigm(lemma: lemma, table: table)
        }
    }

    /// Inline Markdown (*italic*, **bold**); plain text if it does not parse.
    static func inline(_ s: String) -> AttributedString {
        (try? AttributedString(markdown: s, options: .init(interpretedSyntax: .inlineOnlyPreservingWhitespace)))
            ?? AttributedString(s)
    }
}

/// A table from a topic. Greek cells are set in the Greek face; wide tables
/// scroll sideways rather than squeeze.
struct ReferenceTable: View {
    let head: [String]
    let rows: [[String]]

    var body: some View {
        ScrollView(.horizontal, showsIndicators: false) {
            Grid(alignment: .leading, horizontalSpacing: 18, verticalSpacing: 10) {
                GridRow {
                    ForEach(Array(head.enumerated()), id: \.offset) { _, h in
                        Text(h).font(.caption.weight(.medium)).foregroundStyle(Theme.quiet)
                    }
                }
                ForEach(Array(rows.enumerated()), id: \.offset) { _, row in
                    GridRow {
                        ForEach(Array(row.enumerated()), id: \.offset) { _, cell in
                            Text(TopicView.inline(cell))
                                .font(cell.contains(where: \.isGreekLetter) ? Theme.greek(19) : Theme.englishBody)
                                .foregroundStyle(Theme.ink)
                        }
                    }
                }
            }
            .padding(18)
        }
        .background(RoundedRectangle(cornerRadius: 24, style: .continuous).fill(Theme.mist))
    }
}

/// An engine-generated paradigm table inside a topic, with a link to the
/// full paradigm.
struct InlineParadigm: View {
    let lemma: String
    let table: String?
    @State private var tables: [ParadigmTable] = []
    @State private var failed = false

    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            ForEach(tables) { t in TableCard(table: t, current: "") }
            if failed {
                Text("The paradigm of \(lemma) could not be generated.").font(.footnote).foregroundStyle(Theme.quiet)
            }
            NavigationLink(value: ReferenceRoute.paradigm(lemma)) {
                Label("All forms of \(lemma)", systemImage: "tablecells")
                    .font(.footnote.weight(.medium))
                    .padding(.horizontal, 14)
                    .frame(minHeight: 44)
            }
            .buttonStyle(.plain)
            .glassEffect(.regular.interactive(), in: .capsule)
        }
        .task {
            do {
                let r = try await Engine.shared.paradigm(lemma)
                let wanted = table?.lowercased()
                tables = wanted.map { w in r.tables.filter { $0.title.lowercased() == w } } ?? Array(r.tables.prefix(1))
                failed = tables.isEmpty
            } catch { failed = true }
        }
    }
}

extension Character {
    /// Greek and Coptic or Greek Extended.
    var isGreekLetter: Bool {
        unicodeScalars.contains { (0x0370...0x03FF).contains($0.value) || (0x1F00...0x1FFF).contains($0.value) }
    }
}
