import SwiftUI

/// Lays words out left to right, wrapping like text.
struct FlowLayout: Layout {
    var spacing: CGFloat = 6
    var lineSpacing: CGFloat = 4

    func sizeThatFits(proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) -> CGSize {
        let rows = arrange(width: proposal.width ?? .infinity, subviews: subviews)
        let width = rows.map(\.width).max() ?? 0
        let height = rows.map(\.height).reduce(0, +) + lineSpacing * CGFloat(max(rows.count - 1, 0))
        return CGSize(width: proposal.width ?? width, height: height)
    }

    func placeSubviews(in bounds: CGRect, proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) {
        var y = bounds.minY
        for row in arrange(width: bounds.width, subviews: subviews) {
            var x = bounds.minX
            for i in row.items {
                let size = subviews[i].sizeThatFits(.unspecified)
                subviews[i].place(at: CGPoint(x: x, y: y + (row.height - size.height) / 2), proposal: .unspecified)
                x += size.width + spacing
            }
            y += row.height + lineSpacing
        }
    }

    private struct Row {
        var items: [Int] = []
        var width: CGFloat = 0
        var height: CGFloat = 0
    }

    private func arrange(width: CGFloat, subviews: Subviews) -> [Row] {
        var rows: [Row] = []
        var row = Row()
        for (i, view) in subviews.enumerated() {
            let size = view.sizeThatFits(.unspecified)
            let needed = row.items.isEmpty ? size.width : row.width + spacing + size.width
            if needed > width, !row.items.isEmpty {
                rows.append(row)
                row = Row()
            }
            row.width = row.items.isEmpty ? size.width : row.width + spacing + size.width
            row.height = max(row.height, size.height)
            row.items.append(i)
        }
        if !row.items.isEmpty { rows.append(row) }
        return rows
    }
}

/// A tappable Greek word.
struct WordButton: View {
    let word: String
    var size: CGFloat = 22
    var color: Color = Theme.ink
    var underline: Color? = nil
    /// Spoken with the word when it is underlined ("error", "note"), so the
    /// underline's meaning does not rest on colour alone.
    var flag: String? = nil
    let action: () -> Void

    var body: some View {
        Button(action: action) {
            Text(word)
                .font(Theme.greek(size))
                .foregroundStyle(color)
                .padding(.vertical, 3)
                .padding(.horizontal, 2)
                .frame(minWidth: 44, minHeight: 44)
                .overlay(alignment: .bottom) {
                    if let underline {
                        Capsule().fill(underline).frame(height: 2.5).offset(y: 1)
                    }
                }
                .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .accessibilityValue(flag ?? "")
        .accessibilityHint("Inspect this word")
    }
}

extension String {
    /// Greek words of a line, without punctuation.
    var greekWords: [String] {
        split(whereSeparator: { $0.isWhitespace })
            .map { $0.trimmingCharacters(in: CharacterSet(charactersIn: ".,;·:!?()“”\"«»")) }
            .filter { !$0.isEmpty }
    }
}
