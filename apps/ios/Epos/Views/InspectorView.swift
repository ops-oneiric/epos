import SwiftData
import SwiftUI

/// The Word Inspector (PLAN §5.2.3): the word splits into its morphemes, then
/// parse, lemma, senses and the paradigm.
struct InspectorView: View {
    let word: String
    var context: String? = nil
    var preferredTag: String? = nil
    @Environment(\.modelContext) private var modelContext
    @Query private var saved: [VocabEntry]
    @State private var reply: InspectReply?
    @State private var error: String?
    @State private var selected = 0

    var body: some View {
        NavigationStack {
            ScrollView {
                VStack(alignment: .leading, spacing: 24) {
                    if let reply, !reply.analyses.isEmpty {
                        let a = reply.analyses[min(selected, reply.analyses.count - 1)]
                        MorphemeSplit(parts: a.parts)
                            .id(a.id)
                            .frame(maxWidth: .infinity)
                        if reply.analyses.count > 1 {
                            readingsPicker(reply.analyses)
                        }
                        details(a)
                    } else if let reply, reply.analyses.isEmpty {
                        ContentUnavailableView(
                            "Not recognised", systemImage: "questionmark.bubble",
                            description: Text("\(reply.word) is not in the lexicon yet."))
                    } else if let error {
                        ContentUnavailableView("Could not inspect", systemImage: "exclamationmark.bubble", description: Text(error))
                    } else {
                        ProgressView().frame(maxWidth: .infinity, minHeight: 160)
                    }
                }
                .padding(24)
            }
            .background(Theme.canvas)
            .navigationTitle(word)
            .navigationBarTitleDisplayMode(.inline)
            .referenceDestinations()
        }
        .presentationDetents(SheetDetents.standard)
        .presentationBackground(Theme.canvas)
        .task {
            do {
                let r = try await Engine.shared.inspect(word)
                if let t = preferredTag, let i = r.analyses.firstIndex(where: { $0.tag == t }) { selected = i }
                reply = r
            } catch { self.error = error.localizedDescription }
        }
    }

    private func readingsPicker(_ analyses: [Analysis]) -> some View {
        // Wraps rather than scrolling sideways, so every reading stays on
        // screen at large text sizes.
        FlowLayout(spacing: 8, lineSpacing: 8) {
            ForEach(Array(analyses.enumerated()), id: \.offset) { i, a in
                Button {
                    withAnimation(.jelly) { selected = i }
                } label: {
                    Text("\(a.lemma) · \(a.short)")
                        .font(.footnote)
                        .foregroundStyle(Theme.ink)
                        .fixedSize(horizontal: false, vertical: true)
                        .padding(.horizontal, 12)
                        .frame(minHeight: 44)
                        .contentShape(Capsule())
                }
                .buttonStyle(.plain)
                .glassEffect(i == selected ? .regular.tint(Theme.aetherStart.opacity(0.35)).interactive() : .regular.interactive(), in: .capsule)
                .accessibilityAddTraits(i == selected ? .isSelected : [])
            }
        }
        .accessibilityElement(children: .contain)
        .accessibilityLabel("\(analyses.count) possible readings")
    }

    private func saveButton(_ a: Analysis) -> some View {
        let entry = saved.first { $0.lemma == a.lemma }
        return Button {
            withAnimation(.jelly) {
                if let entry { modelContext.delete(entry) } else {
                    modelContext.insert(VocabEntry(analysis: a, context: context))
                }
            }
        } label: {
            Label(entry == nil ? "Add to My words" : "In My words", systemImage: entry == nil ? "plus" : "checkmark")
                .font(.footnote.weight(.medium))
                .padding(.horizontal, 12)
                .frame(minHeight: 44)
                .contentShape(Capsule())
                .contentTransition(.symbolEffect(.replace))
        }
        .buttonStyle(.plain)
        .glassEffect(entry == nil ? .regular.interactive() : .regular.tint(Theme.aetherStart.opacity(0.35)).interactive(), in: .capsule)
    }

    private func details(_ a: Analysis) -> some View {
        VStack(alignment: .leading, spacing: 18) {
            VStack(alignment: .leading, spacing: 4) {
                Text(a.parse.capitalizedFirst)
                    .font(.headline.weight(.regular))
                    .foregroundStyle(Theme.ink)
                    .fixedSize(horizontal: false, vertical: true)
                Text("from \(a.lemma)")
                    .font(Theme.greek(20))
                    .foregroundStyle(Theme.quiet)
                    .fixedSize(horizontal: false, vertical: true)
            }
            VStack(alignment: .leading, spacing: 6) {
                Text(a.gloss).font(.title3.weight(.light))
                ForEach(a.readings, id: \.self) { r in
                    HStack(alignment: .firstTextBaseline, spacing: 6) {
                        Text("→ \(r.text)").fixedSize(horizontal: false, vertical: true)
                        if let note = r.note {
                            Text(note).font(.caption).foregroundStyle(Theme.quiet)
                        }
                    }
                }
                if !a.alternatives.isEmpty {
                    Text("also: " + a.alternatives.joined(separator: ", "))
                        .font(.callout)
                        .foregroundStyle(Theme.quiet)
                }
            }
            if !a.lsj.isEmpty {
                DisclosureGroup("Liddell–Scott–Jones") {
                    VStack(alignment: .leading, spacing: 6) {
                        ForEach(Array(a.lsj.enumerated()), id: \.offset) { _, s in
                            HStack(alignment: .firstTextBaseline, spacing: 6) {
                                Text(s.n ?? "").font(.caption.weight(.semibold)).foregroundStyle(Theme.quiet)
                                Text(s.tr.joined(separator: "; ")).font(.callout)
                            }
                            .padding(.leading, CGFloat(max((s.level ?? 1) - 1, 0)) * 14)
                        }
                    }
                    .padding(.top, 8)
                }
                .tint(Theme.ink)
            }
            HStack(spacing: 10) {
                Text(a.band.label)
                    .font(.caption.weight(.medium))
                    .padding(.horizontal, 10)
                    .padding(.vertical, 5)
                    .background(Capsule().fill(Theme.mist))
                    .accessibilityLabel("Frequency: \(a.band.label)")
                saveButton(a)
            }
            FlowLayout(spacing: 10, lineSpacing: 10) {
                NavigationLink {
                    ParadigmView(lemma: a.lemma, current: a.form)
                } label: {
                    Label("Paradigm", systemImage: "tablecells")
                        .padding(.horizontal, 16)
                        .frame(minHeight: 44)
                }
                .buttonStyle(.plain)
                .glassEffect(.regular.interactive(), in: .capsule)
                NavigationLink(value: ReferenceRoute.entry(a.lemma)) {
                    Label("Dictionary", systemImage: "character.book.closed")
                        .padding(.horizontal, 16)
                        .frame(minHeight: 44)
                }
                .buttonStyle(.plain)
                .glassEffect(.regular.interactive(), in: .capsule)
            }
        }
    }
}

/// The word as one droplet that divides into morpheme droplets (PLAN §4.2).
struct MorphemeSplit: View {
    let parts: [String]
    @State private var split = false
    @State private var field = DropletField()
    @State private var frames: [Int: CGRect] = [:]
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @Environment(\.dynamicTypeSize) private var typeSize

    var body: some View {
        // At accessibility text sizes the morphemes stack, so none is clipped.
        let row = typeSize.isAccessibilitySize
            ? AnyLayout(VStackLayout(spacing: split ? 12 : 0))
            : AnyLayout(HStackLayout(spacing: split ? 16 : 0))
        VStack(spacing: 10) {
            row {
                ForEach(Array(parts.enumerated()), id: \.offset) { i, p in
                    VStack(spacing: 8) {
                        Text(p)
                            .font(Theme.greek(30))
                            .foregroundStyle(Theme.ink)
                            .padding(.horizontal, 14)
                            .padding(.vertical, 10)
                            .onGeometryChange(for: CGRect.self) { $0.frame(in: .named("morph")) } action: {
                                frames[i] = $0
                                layout()
                            }
                        // Spoken through the combined label below. In a row
                        // the capsule keeps its width; stacked, at accessibility
                        // sizes, it may wrap to the column instead.
                        Text(role(i))
                            .font(.caption.weight(.medium))
                            .fixedSize(horizontal: !typeSize.isAccessibilitySize, vertical: true)
                            .accessibilityHidden(true)
                            .foregroundStyle(Theme.ink)
                            .padding(.horizontal, 7)
                            .padding(.vertical, 2)
                            .background(Capsule().fill(tint(i)))
                            .opacity(split ? 1 : 0)
                    }
                    .accessibilityElement(children: .combine)
                    .accessibilityLabel("\(role(i)) \(p)")
                }
            }
            .padding(.vertical, 12)
            .padding(.horizontal, 20)
            .background { DropletCanvas(field: field, merge: 12) }
            .coordinateSpace(.named("morph"))
        }
        .onAppear {
            field.reduceMotion = reduceMotion
            guard parts.count > 1 else { return }
            Task {
                try? await Task.sleep(for: .milliseconds(350))
                withAnimation(.jelly) { split = true }
                UIImpactFeedbackGenerator(style: .soft).impactOccurred()
                for i in parts.indices { field.pulse("m\(i)", grow: 0.4, glow: 0.5, energy: 0.9) }
            }
        }
    }

    private func layout() {
        for (i, f) in frames {
            field.set("m\(i)", Blob(rect: f, radius: f.height / 2), spring: .swell)
        }
    }

    private func role(_ i: Int) -> String {
        if parts.count == 1 { return "word" }
        if i == 0 { return "stem" }
        if i == parts.count - 1 { return "ending" }
        return "suffix"
    }

    private func tint(_ i: Int) -> Color {
        if parts.count == 1 || i == 0 { return Theme.morphStem }
        if i == parts.count - 1 { return Theme.morphEnding }
        return Theme.morphAffix
    }
}

extension String {
    var capitalizedFirst: String { prefix(1).uppercased() + dropFirst() }
}
