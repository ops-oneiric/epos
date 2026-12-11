import SwiftUI

/// The Read section (PLAN §5.5). The library and reader arrive in M9; until
/// then this shows what the library will hold.
struct ReadView: View {
    static let authors: [(String, String, String)] = [
        ("Ὅμηρος", "Homer", "Iliad, Odyssey"),
        ("Πλάτων", "Plato", "the dialogues"),
        ("Ἀριστοτέλης", "Aristotle", "the treatises"),
        ("Ξενοφῶν", "Xenophon", "Anabasis, Hellenica, Memorabilia and more"),
        ("Αἰσχύλος", "Aeschylus", "the tragedies"),
        ("Σοφοκλῆς", "Sophocles", "the tragedies"),
        ("Εὐριπίδης", "Euripides", "the tragedies"),
        ("Καινὴ Διαθήκη", "New Testament", "Nestle 1904"),
        ("Ἑβδομήκοντα", "Septuagint", "Swete"),
    ]

    var body: some View {
        NavigationStack {
            List {
                Section {
                    ForEach(Self.authors, id: \.1) { greek, english, works in
                        VStack(alignment: .leading, spacing: 2) {
                            Text(greek).font(Theme.greek(22)).foregroundStyle(Theme.ink)
                            Text("\(english) · \(works)").font(Theme.englishBody).foregroundStyle(Theme.quiet)
                        }
                        .padding(.vertical, 2)
                        .accessibilityElement(children: .combine)
                        .listRowBackground(Theme.mist)
                    }
                } footer: {
                    Text("The library is being built. Each text will open in a reader where every word can be tapped.")
                }
            }
            .scrollContentBackground(.hidden)
            .background(Theme.canvas.ignoresSafeArea())
            .navigationTitle("Read")
            .toolbar { ToolbarItem(placement: .topBarTrailing) { SettingsButton() } }
        }
    }
}
