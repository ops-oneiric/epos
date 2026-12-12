import SwiftUI

struct SettingsView: View {
    @AppStorage("inputScheme") private var scheme: InputScheme = .auto
    @AppStorage("fluent") private var fluent = false
    @Environment(\.dismiss) private var dismiss

    var body: some View {
        NavigationStack {
            Form {
                Section {
                    Picker("Latin letters", selection: $scheme) {
                        ForEach(InputScheme.allCases) { Text($0.label).tag($0) }
                    }
                    Text(scheme.example)
                        .font(Theme.greek(15))
                        .foregroundStyle(Theme.quiet)
                } header: {
                    Text("Greek input")
                } footer: {
                    Text("Words typed in Beta Code or transliteration become Greek as each word ends. Transliteration has no accents; the engine restores them when it analyses the word.")
                }
                Section {
                    Toggle("Fluent English", isOn: $fluent)
                        .disabled(!Polisher.isAvailable)
                    NavigationLink("Fluent mode check") { PolishEvalView() }
                } header: {
                    Text("Greek → English")
                } footer: {
                    Text(Polisher.unavailableReason ?? "Apple Intelligence rewrites the literal translation as natural English, on this iPhone. Epos checks every rewrite against its own analysis and keeps the literal translation if anything was lost.")
                }
                Section("Dialect") {
                    LabeledContent("Composition", value: "Attic")
                }
                Section("Engine") {
                    LabeledContent("Morphology", value: Engine.shared.hasAssets ? "Bundled" : "Missing")
                    LabeledContent("Greek → English models", value: Engine.shared.canTranslate ? "Bundled" : "Missing")
                    LabeledContent("Library", value: Engine.shared.hasLibrary ? "Bundled" : "Missing")
                    LabeledContent("Version", value: Bundle.main.infoDictionary?["CFBundleShortVersionString"] as? String ?? "")
                }
                #if DEBUG
                Section {
                    NavigationLink("Align audio") { AlignView() }
                } header: {
                    Text("Developer")
                } footer: {
                    Text("Tap along with a recording to time its words. Debug builds only.")
                }
                #endif
                Section {
                    NavigationLink("Data and credits") { CreditsView() }
                } footer: {
                    Text("Epos runs entirely on this iPhone. Nothing you type leaves it.")
                }
            }
            .navigationTitle("Settings")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .confirmationAction) {
                    Button("Done") { dismiss() }
                }
            }
        }
    }
}

struct CreditsView: View {
    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 14) {
                Text(credits)
                Divider()
                Text(licence).font(.footnote).foregroundStyle(Theme.quiet)
            }
            .padding(24)
        }
        .navigationTitle("Data and credits")
    }

    private var credits: AttributedString {
        (try? AttributedString(markdown: """
        **Lexicon:** Wiktionary contributors (CC BY-SA 4.0), extracted with Wiktextract.

        **Dictionary:** Liddell–Scott–Jones, *A Greek–English Lexicon*, digitised by the Perseus Digital Library, Tufts University (CC BY-SA 4.0).

        **Treebanks** for the tagger and parser: the Ancient Greek and Latin Dependency Treebank v2.1 (Perseus, CC BY-SA 3.0) and Vanessa Gorman's Greek dependency trees (CC BY-SA 4.0).

        **Library texts:** Homer, the tragedians, Plato, Xenophon and Aristotle from the Perseus Digital Library's canonical Greek literature (CC BY-SA 4.0); the Septuagint (Swete) and further Aristotle from the Open Greek and Latin Project's First Thousand Years of Greek (CC BY-SA 4.0); the New Testament from the Nestle 1904 text (public domain), XML by biblicalhumanities.org (CC BY-SA 4.0). The analyses of every word are Epos's own.

        **Recordings:** read by Epos's author in restored Attic (CC BY-SA 4.0).

        Epos's linguistic data is CC BY-SA 4.0; its code is Apache 2.0.
        """, options: .init(interpretedSyntax: .inlineOnlyPreservingWhitespace))) ?? AttributedString("")
    }

    private var licence: String {
        guard let url = Bundle.main.url(forResource: "LICENSE-DATA", withExtension: "md", subdirectory: "Grammar"),
              let text = try? String(contentsOf: url, encoding: .utf8) else { return "" }
        return text
    }
}
