import SwiftUI

/// The paradigm explorer (PLAN §13.2): principal parts, then every form
/// laid out in the tables a grammar prints, with the word the learner came
/// from highlighted. Tables are filtered by tense (or degree); the dual is
/// hidden unless asked for, as in most Attic courses.
struct ParadigmView: View {
    let lemma: String
    let current: String
    @State private var reply: ParadigmReply?
    @State private var error: String?
    @State private var section: String?
    @AppStorage("paradigm.showDual") private var showDual = false

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 22) {
                if let error {
                    ContentUnavailableView("No paradigm", systemImage: "tablecells", description: Text(error))
                } else if let reply {
                    if reply.principalParts.contains(where: { !$0.forms.isEmpty }) {
                        principalParts(reply.principalParts)
                    }
                    let sections = Self.sections(reply.tables)
                    if sections.count > 1 { sectionPicker(sections.map(\.name)) }
                    let chosen = sections.first { $0.name == section } ?? sections.first
                    ForEach(chosen?.tables ?? []) { t in
                        TableCard(table: visible(t), current: current)
                            .transition(.liquid)
                    }
                    .id(chosen?.name)
                } else {
                    ProgressView().frame(maxWidth: .infinity, minHeight: 160)
                }
            }
            .padding(20)
        }
        .background(Theme.canvas)
        .navigationTitle(lemma)
        .toolbar {
            ToolbarItem(placement: .topBarTrailing) {
                Toggle("Dual", isOn: $showDual.animation(.jelly)).toggleStyle(.button)
            }
        }
        .task {
            do {
                let r = try await Engine.shared.paradigm(lemma)
                reply = r
                section = Self.sections(r.tables).first { s in
                    s.tables.contains { $0.cells.joined().joined().contains(current) }
                }?.name
            } catch {
                self.error = error.localizedDescription
            }
        }
    }

    private func principalParts(_ parts: [PrincipalPart]) -> some View {
        VStack(alignment: .leading, spacing: 8) {
            Text("Principal parts").font(.caption.weight(.semibold)).foregroundStyle(Theme.quiet)
            FlowLayout(spacing: 8) {
                ForEach(parts, id: \.label) { p in
                    VStack(spacing: 2) {
                        Text(p.forms.first ?? "—")
                            .font(Theme.greek(19))
                            .foregroundStyle(p.forms.contains(current) ? AnyShapeStyle(Theme.aether) : AnyShapeStyle(Theme.ink))
                        Text(p.label).font(.caption2).foregroundStyle(Theme.quiet)
                    }
                    .padding(.horizontal, 12)
                    .padding(.vertical, 8)
                    .glassEffect(.regular, in: .rect(cornerRadius: 18))
                    .accessibilityElement(children: .combine)
                }
            }
        }
    }

    private func sectionPicker(_ names: [String]) -> some View {
        ScrollView(.horizontal, showsIndicators: false) {
            HStack(spacing: 8) {
                ForEach(names, id: \.self) { n in
                    let on = n == (section ?? names.first)
                    Button {
                        withAnimation(.jelly) { section = n }
                    } label: {
                        Text(n.capitalizedFirst).font(.footnote).padding(.horizontal, 12).padding(.vertical, 7)
                    }
                    .buttonStyle(.plain)
                    .glassEffect(on ? .regular.tint(Theme.aetherStart.opacity(0.35)).interactive() : .regular.interactive(), in: .capsule)
                }
            }
        }
    }

    /// The table without its dual rows and columns, unless they are wanted.
    private func visible(_ t: ParadigmTable) -> ParadigmTable {
        guard !showDual else { return t }
        let rows = t.rows.indices.filter { !t.rows[$0].contains("du.") }
        let cols = t.cols.indices.filter { t.cols[$0] != "dual" }
        return ParadigmTable(
            title: t.title, rows: rows.map { t.rows[$0] }, cols: cols.map { t.cols[$0] },
            cells: rows.map { r in cols.map { t.cells[r][$0] } })
    }

    struct TenseGroup {
        let name: String
        var tables: [ParadigmTable]
    }

    /// Verb tables by tense ("present", "aorist" …); others by their title.
    static func sections(_ tables: [ParadigmTable]) -> [TenseGroup] {
        let tenses = ["present", "imperfect", "future perfect", "future", "aorist", "perfect", "pluperfect"]
        var out: [TenseGroup] = []
        for t in tables {
            let name = tenses.first { t.title.hasPrefix($0 + " ") } ?? t.title
            if let i = out.firstIndex(where: { $0.name == name }) {
                out[i].tables.append(t)
            } else {
                out.append(TenseGroup(name: name, tables: [t]))
            }
        }
        return out
    }
}

/// One table on a mist card. A cell with variants shows the first and a
/// count; the current form, wherever it falls, is drawn in the aether tint.
private struct TableCard: View {
    let table: ParadigmTable
    let current: String

    var body: some View {
        VStack(alignment: .leading, spacing: 12) {
            Text(table.title.capitalizedFirst).font(.subheadline.weight(.medium)).foregroundStyle(Theme.ink)
            ScrollView(.horizontal, showsIndicators: false) {
                Grid(alignment: .leading, horizontalSpacing: 16, verticalSpacing: 8) {
                    if table.cols.count > 1 || !(table.cols.first ?? "").isEmpty {
                        GridRow {
                            Text("")
                            ForEach(table.cols, id: \.self) { c in
                                Text(c).font(.caption2).foregroundStyle(Theme.quiet)
                            }
                        }
                    }
                    ForEach(Array(table.rows.enumerated()), id: \.offset) { r, label in
                        GridRow {
                            Text(label).font(.caption).foregroundStyle(Theme.quiet)
                            ForEach(Array(table.cells[r].enumerated()), id: \.offset) { _, forms in
                                cell(forms)
                            }
                        }
                    }
                }
            }
        }
        .padding(18)
        .frame(maxWidth: .infinity, alignment: .leading)
        .background(RoundedRectangle(cornerRadius: 28, style: .continuous).fill(Theme.mist))
    }

    @ViewBuilder private func cell(_ forms: [String]) -> some View {
        if forms.isEmpty {
            Text("—").foregroundStyle(Theme.quiet.opacity(0.5))
        } else {
            let lit = forms.contains(current)
            let first = lit ? current : forms[0]
            HStack(alignment: .firstTextBaseline, spacing: 3) {
                Text(first)
                    .font(Theme.greek(18))
                    .foregroundStyle(lit ? AnyShapeStyle(Theme.aether) : AnyShapeStyle(Theme.ink))
                if forms.count > 1 {
                    Text("+\(forms.count - 1)").font(.caption2).foregroundStyle(Theme.quiet)
                }
            }
            .padding(.horizontal, lit ? 6 : 0)
            .background { if lit { Capsule().fill(Theme.aetherStart.opacity(0.18)) } }
            .contextMenu {
                ForEach(forms, id: \.self) { Text($0) }
            }
            .accessibilityLabel(forms.joined(separator: ", "))
        }
    }
}
