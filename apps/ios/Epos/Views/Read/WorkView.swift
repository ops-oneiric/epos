import SwiftUI

/// One work in the reader (PLAN §5.5): its Greek, a page at a time, with
/// every word a link to the Word Inspector. Epos's own translation appears
/// only when asked for, labelled as machine translation (D14).
struct WorkView: View {
    let work: LibraryWork

    @Environment(\.inspect) private var inspect
    @State private var units: [ReadUnit] = []
    /// The library index of `units[0]`.
    @State private var first = 0
    @State private var next: Int?
    @State private var loading = false
    @State private var failure: String?
    @State private var top: Int?
    @State private var showContents = false
    @State private var translating = false

    var body: some View {
        ScrollView {
            LazyVStack(alignment: .leading, spacing: work.isVerse ? 4 : 18) {
                if first > 0 {
                    Button("Earlier", systemImage: "chevron.up") { Task { await loadEarlier() } }
                        .font(.subheadline)
                        .frame(maxWidth: .infinity)
                        .padding(.vertical, 8)
                        .disabled(loading)
                }
                ForEach(units.indices.map { first + $0 }, id: \.self) { g in
                    let u = units[g - first]
                    UnitView(unit: u, verse: work.isVerse, translating: translating) { w in
                        open(u, word: w)
                    }
                    .onAppear { if g == first + units.count - 1 { Task { await loadMore() } } }
                }
                if loading {
                    ProgressView().frame(maxWidth: .infinity).padding()
                } else if let failure {
                    Text(failure).foregroundStyle(Theme.error)
                } else if next == nil, !units.isEmpty {
                    Text("End of \(work.title)")
                        .font(.footnote).foregroundStyle(Theme.quiet)
                        .frame(maxWidth: .infinity).padding(.vertical, 24)
                }
            }
            .scrollTargetLayout()
            .padding(.horizontal, 20)
            .padding(.vertical, 12)
        }
        .scrollPosition(id: $top, anchor: .top)
        .background(Theme.canvas.ignoresSafeArea())
        .navigationTitle(work.title)
        .navigationBarTitleDisplayMode(.inline)
        .toolbar {
            ToolbarItem(placement: .topBarTrailing) {
                Button("Contents", systemImage: "list.bullet") { showContents = true }
            }
            ToolbarItem(placement: .topBarTrailing) {
                Menu("Options", systemImage: "ellipsis") {
                    Toggle("Translate passage", systemImage: "character.bubble", isOn: $translating)
                        .disabled(!Engine.shared.canTranslate)
                }
            }
        }
        .sheet(isPresented: $showContents) {
            ContentsView(work: work) { index in
                showContents = false
                Task { await load(at: index) }
            }
        }
        .onChange(of: top) { _, t in
            if let t { ReadingPosition.set(work.id, t) }
        }
        .task {
            if units.isEmpty { await load(at: ReadingPosition.get(work.id)) }
        }
    }

    // MARK: Loading

    private func load(at index: Int) async {
        loading = true
        failure = nil
        defer { loading = false }
        do {
            let r = try await Engine.shared.read(work.id, from: min(index, max(work.units - 1, 0)))
            first = r.from
            units = r.units
            next = r.next
            top = r.from
            ReadingPosition.set(work.id, r.from)
        } catch {
            failure = error.localizedDescription
        }
    }

    private func loadMore() async {
        guard let n = next, !loading else { return }
        loading = true
        defer { loading = false }
        do {
            let r = try await Engine.shared.read(work.id, from: n)
            guard r.from == first + units.count else { return }
            units += r.units
            next = r.next
        } catch {
            failure = error.localizedDescription
        }
    }

    /// The units just before the first one shown. A page stops at about
    /// 4,000 words, so ask for fewer units until they all arrive.
    private func loadEarlier() async {
        guard first > 0, !loading else { return }
        loading = true
        defer { loading = false }
        var want = min(first, 20)
        do {
            while want > 0 {
                let start = first - want
                let r = try await Engine.shared.read(work.id, from: start, count: want)
                if r.units.count == want {
                    let keep = first
                    units = r.units + units
                    first = start
                    top = keep
                    return
                }
                want = max(1, r.units.count)
            }
        } catch {
            failure = error.localizedDescription
        }
    }

    // MARK: Words

    private func open(_ unit: ReadUnit, word i: Int) {
        guard unit.words.indices.contains(i) else { return }
        let w = unit.words[i]
        let text = unit.text as NSString
        let form = text.substring(with: NSRange(location: w.at, length: w.len))
        inspect(InspectTarget(word: form, context: Self.sentence(in: text, around: w.at), tag: w.tag))
    }

    /// The sentence a word stands in, for the inspector and a saved word.
    static func sentence(in text: NSString, around at: Int) -> String {
        let stops = CharacterSet(charactersIn: ".;·!")
        var start = at
        while start > 0, let s = UnicodeScalar(text.character(at: start - 1)), !stops.contains(s) { start -= 1 }
        var end = at
        while end < text.length, let s = UnicodeScalar(text.character(at: end)) {
            end += 1
            if stops.contains(s) { break }
        }
        return text.substring(with: NSRange(location: start, length: end - start))
            .trimmingCharacters(in: .whitespacesAndNewlines)
    }
}

/// A unit (line, verse, section or chapter) as speaker names and
/// paragraphs, with words as links and page numbers as small labels.
struct UnitView: View {
    let unit: ReadUnit
    let verse: Bool
    let translating: Bool
    let onWord: (Int) -> Void

    enum Block: Hashable {
        case speaker(String)
        case text(AttributedString)
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            if verse {
                HStack(alignment: .firstTextBaseline, spacing: 12) {
                    blocksView
                    Spacer(minLength: 0)
                    if let n = lineNumber, n % 5 == 0 {
                        Text(String(n)).font(.caption2).foregroundStyle(Theme.quiet).monospacedDigit()
                            .accessibilityLabel("line \(n)")
                    }
                }
            } else {
                blocksView
            }
            if translating {
                TranslationView(greek: unit.text)
            }
        }
        .environment(\.openURL, OpenURLAction { url in
            if url.scheme == "epos-word", let i = Int(url.host() ?? "") { onWord(i) }
            return .handled
        })
    }

    private var blocksView: some View {
        VStack(alignment: .leading, spacing: 6) {
            ForEach(Array(Self.blocks(unit, verse: verse).enumerated()), id: \.offset) { _, b in
                switch b {
                case .speaker(let name):
                    Text(name).font(.footnote.smallCaps()).foregroundStyle(Theme.quiet)
                        .padding(.top, 6)
                case .text(let s):
                    Text(s).font(Theme.greek(21)).foregroundStyle(Theme.ink).tint(Theme.ink)
                        .lineSpacing(verse ? 2 : 6)
                        .fixedSize(horizontal: false, vertical: true)
                }
            }
        }
    }

    private var lineNumber: Int? { unit.ref.split(separator: ".").last.flatMap { Int($0) } }

    /// Split a unit at its paragraph and speaker marks; link every word.
    static func blocks(_ u: ReadUnit, verse: Bool) -> [Block] {
        let text = u.text as NSString
        var blocks: [Block] = []
        var cur = AttributedString()
        var pos = 0
        var wi = 0
        if !verse { cur += label(u.ref + " ") }

        func plain(_ a: Int, _ b: Int) -> AttributedString {
            AttributedString(text.substring(with: NSRange(location: a, length: b - a)))
        }
        func flush(to end: Int) {
            let end = min(end, text.length)
            while pos < end {
                if wi < u.words.count, u.words[wi].at < end {
                    let w = u.words[wi]
                    if w.at > pos {
                        cur += plain(pos, w.at)
                        pos = w.at
                    }
                    let e = min(max(w.at + w.len, pos), text.length)
                    var link = plain(pos, e)
                    link.link = URL(string: "epos-word://\(wi)")
                    cur += link
                    pos = e
                    wi += 1
                } else {
                    cur += plain(pos, end)
                    pos = end
                }
            }
        }
        func close() {
            if !String(cur.characters).trimmingCharacters(in: .whitespaces).isEmpty { blocks.append(.text(cur)) }
            cur = AttributedString()
        }
        for m in u.marks.sorted(by: { $0.at < $1.at }) {
            switch m.kind {
            case "para":
                flush(to: m.at)
                close()
            case "speaker":
                flush(to: m.at)
                close()
                if !m.label.isEmpty { blocks.append(.speaker(m.label)) }
            case "page" where !m.label.isEmpty && m.label != u.ref:
                flush(to: m.at)
                cur += label(" " + m.label + " ")
            default:
                break
            }
        }
        flush(to: text.length)
        close()
        return blocks
    }

    /// A citation inside the text: small and quiet, and read out as such.
    private static func label(_ s: String) -> AttributedString {
        var a = AttributedString(s)
        a.font = .caption2
        a.foregroundColor = Theme.quiet
        return a
    }
}

/// Epos's translation of one unit, labelled as machine translation.
private struct TranslationView: View {
    let greek: String
    @State private var english: String?
    @State private var failed = false

    var body: some View {
        VStack(alignment: .leading, spacing: 2) {
            Text("Machine translation").font(.caption2).foregroundStyle(Theme.quiet)
            if let english {
                Text(english).font(Theme.englishBody).foregroundStyle(Theme.ink)
            } else if failed {
                Text("No translation").font(Theme.englishBody).foregroundStyle(Theme.quiet)
            } else {
                ProgressView()
            }
        }
        .padding(10)
        .frame(maxWidth: .infinity, alignment: .leading)
        .background(Theme.mist, in: RoundedRectangle(cornerRadius: 12))
        .accessibilityElement(children: .combine)
        .task(id: greek) {
            do {
                let r = try await Engine.shared.translate(greek)
                english = r.sentences.map(\.english).joined(separator: " ")
            } catch {
                failed = true
            }
        }
    }
}
