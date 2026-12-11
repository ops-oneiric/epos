import SwiftData
import SwiftUI

/// The Learn section (PLAN §5.5): My words now; lessons, drills and review
/// arrive in M10. Progress is counts only (D17).
struct LearnView: View {
    @Query private var words: [VocabEntry]

    var body: some View {
        NavigationStack {
            List {
                Section {
                    NavigationLink {
                        VocabularyView()
                    } label: {
                        row("My words", detail: words.isEmpty ? "Save words from the inspector or the dictionary" : "\(words.count) saved", icon: "character.book.closed")
                    }
                    .listRowBackground(Theme.mist)
                }
                Section {
                    row("Lessons", detail: "A path through the grammar, with drills", icon: "point.topleft.down.to.point.bottomright.curvepath")
                        .listRowBackground(Theme.mist)
                    row("Drills", detail: "Parse, form and translate", icon: "square.stack.3d.up")
                        .listRowBackground(Theme.mist)
                } footer: {
                    Text("Lessons and drills are on their way.")
                }
                Section("Progress") {
                    let learned = words.filter(\.learned).count
                    LabeledContent("Words saved", value: "\(words.count)")
                        .listRowBackground(Theme.mist)
                    LabeledContent("Words known", value: "\(learned)")
                        .listRowBackground(Theme.mist)
                }
            }
            .scrollContentBackground(.hidden)
            .background(Theme.canvas.ignoresSafeArea())
            .navigationTitle("Learn")
            .toolbar { ToolbarItem(placement: .topBarTrailing) { SettingsButton() } }
            .referenceDestinations()
        }
    }

    private func row(_ title: String, detail: String, icon: String) -> some View {
        Label {
            VStack(alignment: .leading, spacing: 2) {
                Text(title).foregroundStyle(Theme.ink)
                Text(detail).font(.footnote).foregroundStyle(Theme.quiet)
            }
        } icon: {
            Image(systemName: icon).foregroundStyle(Theme.accentInk)
        }
        .accessibilityElement(children: .combine)
    }
}
