import SwiftData
import SwiftUI

/// Past translations, on the device only.
struct HistoryView: View {
    let open: (HistoryEntry) -> Void
    @Environment(\.modelContext) private var context
    @Environment(\.dismiss) private var dismiss
    @Query(sort: \HistoryEntry.date, order: .reverse) private var entries: [HistoryEntry]

    var body: some View {
        NavigationStack {
            List {
                ForEach(entries) { e in
                    Button {
                        open(e)
                    } label: {
                        VStack(alignment: .leading, spacing: 4) {
                            Text(e.input)
                                .font(e.modeValue.greekInput ? Theme.greek(19) : .system(size: 17, weight: .light))
                                .foregroundStyle(Theme.ink)
                                .lineLimit(2)
                            Text(e.output)
                                .font(e.modeValue == .english ? Theme.greek(16) : .subheadline)
                                .foregroundStyle(Theme.quiet)
                                .lineLimit(2)
                            Text("\(e.modeValue.label) · \(e.date.formatted(.relative(presentation: .named)))")
                                .font(.caption2)
                                .foregroundStyle(Theme.quiet)
                        }
                    }
                    .buttonStyle(.plain)
                }
                .onDelete { idx in for i in idx { context.delete(entries[i]) } }
            }
            .overlay {
                if entries.isEmpty {
                    ContentUnavailableView("No history yet", systemImage: "clock",
                                           description: Text("Translations stay on this iPhone."))
                }
            }
            .navigationTitle("History")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button("Done") { dismiss() }
                }
                ToolbarItem(placement: .destructiveAction) {
                    Button("Clear", role: .destructive) {
                        for e in entries { context.delete(e) }
                    }
                    .disabled(entries.isEmpty)
                }
            }
        }
    }
}
