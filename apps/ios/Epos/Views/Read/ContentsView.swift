import SwiftUI

/// A work's contents: its books or chapters, or ranges of lines, and a
/// field to go straight to a citation ("1.100", "312b", "3.16").
struct ContentsView: View {
    let work: LibraryWork
    let onPick: (Int) -> Void

    @Environment(\.dismiss) private var dismiss
    @State private var contents: ContentsReply?
    @State private var failure: String?
    @State private var query = ""

    struct Entry: Hashable {
        let label: String
        let index: Int
    }

    var body: some View {
        NavigationStack {
            List {
                if let failure {
                    Text(failure).foregroundStyle(Theme.error)
                }
                if let c = contents {
                    let rows = query.isEmpty ? Self.groups(c) : Self.matches(c, query)
                    if rows.isEmpty {
                        Text("No passage \(query)").foregroundStyle(Theme.quiet)
                    }
                    ForEach(rows, id: \.self) { e in
                        Button(e.label) { onPick(e.index) }
                            .foregroundStyle(Theme.ink)
                            .listRowBackground(Theme.mist)
                    }
                }
            }
            .scrollContentBackground(.hidden)
            .background(Theme.canvas.ignoresSafeArea())
            .navigationTitle(work.title)
            .navigationBarTitleDisplayMode(.inline)
            .searchable(text: $query, placement: .navigationBarDrawer(displayMode: .always), prompt: "Go to a passage")
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button("Done") { dismiss() } }
            }
            .task {
                do { contents = try await Engine.shared.contents(work.id) } catch { failure = error.localizedDescription }
            }
        }
        .presentationDetents(SheetDetents.standard)
    }

    /// Books or chapters for a work cited at two levels or more; else
    /// every unit, or ranges of 100 when there are many.
    static func groups(_ c: ContentsReply) -> [Entry] {
        let level = c.levels.first.map { $0.prefix(1).uppercased() + $0.dropFirst() } ?? ""
        if c.levels.count > 1 {
            var out: [Entry] = []
            var seen = Set<Substring>()
            for (i, r) in c.refs.enumerated() {
                let head = r.split(separator: ".").first ?? Substring(r)
                if seen.insert(head).inserted { out.append(Entry(label: "\(level) \(head)", index: i)) }
            }
            return out
        }
        if c.refs.count <= 200 {
            return c.refs.enumerated().map { Entry(label: "\(level) \($1)", index: $0) }
        }
        return stride(from: 0, to: c.refs.count, by: 100).map { i in
            let last = c.refs[min(i + 99, c.refs.count - 1)]
            return Entry(label: "\(level)s \(c.refs[i])–\(last)", index: i)
        }
    }

    /// Citations matching what was typed: exact first, then those under it.
    static func matches(_ c: ContentsReply, _ query: String) -> [Entry] {
        let q = query.trimmingCharacters(in: .whitespaces).replacingOccurrences(of: ",", with: ".")
            .replacingOccurrences(of: ":", with: ".").replacingOccurrences(of: " ", with: ".")
        guard !q.isEmpty else { return [] }
        var out: [Entry] = []
        if let i = c.refs.firstIndex(of: q) { out.append(Entry(label: q, index: i)) }
        // A Stephanus or Bekker page with its letter falls inside a unit
        // cited by the page alone ("312b" in "312").
        let page = q.trimmingCharacters(in: .letters)
        if out.isEmpty, page != q, let i = c.refs.firstIndex(of: page) {
            out.append(Entry(label: page, index: i))
        }
        for (i, r) in c.refs.enumerated() where r.hasPrefix(q + ".") {
            out.append(Entry(label: r, index: i))
            if out.count >= 50 { break }
        }
        return out
    }
}
