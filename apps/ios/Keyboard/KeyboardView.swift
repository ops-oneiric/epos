import SwiftUI

struct KeyboardActions {
    let insert: (String) -> Void
    let mark: (Diacritic) -> Void
    let delete: () -> Void
    let nextKeyboard: () -> Void
    let needsGlobe: () -> Bool
}

/// Letters in the standard Greek layout, a strip of diacritics that apply
/// to the letter just typed, and a row of Greek punctuation (· ; ’).
struct KeyboardView: View {
    let actions: KeyboardActions
    @State private var shift = false
    @State private var symbols = false

    private let symbolRows: [[String]] = [
        ["1", "2", "3", "4", "5", "6", "7", "8", "9", "0"],
        ["·", ";", ",", ".", "’", "!", "(", ")", "\"", "-"],
    ]

    var body: some View {
        VStack(spacing: 8) {
            HStack(spacing: 5) {
                ForEach(Diacritic.allCases) { d in
                    key(d.label, font: .system(size: 22), tint: true) { actions.mark(d) }
                        .accessibilityLabel(d.name)
                }
            }
            if symbols {
                ForEach(symbolRows, id: \.self) { row in
                    HStack(spacing: 5) {
                        ForEach(row, id: \.self) { s in key(s) { actions.insert(s) } }
                    }
                }
            } else {
                ForEach(Array(GreekComposer.rows.enumerated()), id: \.offset) { i, row in
                    HStack(spacing: 5) {
                        if i == 2 {
                            key(shift ? "⇧" : "⇪", wide: 1.3) { shift.toggle() }
                                .accessibilityLabel("Shift")
                        }
                        ForEach(row, id: \.self) { c in
                            let s = shift ? String(c).uppercased() : String(c)
                            key(s) {
                                actions.insert(s)
                                shift = false
                            }
                        }
                        if i == 2 {
                            key("⌫", wide: 1.3, action: actions.delete).accessibilityLabel("Delete")
                        }
                    }
                }
            }
            HStack(spacing: 5) {
                key(symbols ? "αβγ" : "123", wide: 1.6) { symbols.toggle() }
                if actions.needsGlobe() {
                    key("🌐", wide: 1.2, action: actions.nextKeyboard).accessibilityLabel("Next keyboard")
                }
                key("·", action: { actions.insert("·") }).accessibilityLabel("Raised dot")
                key("διάστημα", wide: 4.5, font: .system(size: 15)) { actions.insert(" ") }
                    .accessibilityLabel("Space")
                key(";", action: { actions.insert(";") }).accessibilityLabel("Question mark")
                key("⏎", wide: 1.6) { actions.insert("\n") }.accessibilityLabel("Return")
            }
        }
        .padding(.horizontal, 4)
        .padding(.vertical, 8)
    }

    private func key(
        _ label: String, wide: CGFloat = 1, font: Font = .system(size: 22), tint: Bool = false,
        action: @escaping () -> Void
    ) -> some View {
        Button(action: action) {
            Text(label)
                .font(font)
                .frame(maxWidth: .infinity, minHeight: 42)
                .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .foregroundStyle(.primary)
        .background(
            RoundedRectangle(cornerRadius: 9, style: .continuous)
                .fill(tint ? Color(red: 0.72, green: 0.64, blue: 1).opacity(0.28) : Color(uiColor: .secondarySystemBackground)))
        .frame(maxWidth: 36 * wide * 2)
        .layoutPriority(wide)
    }
}
