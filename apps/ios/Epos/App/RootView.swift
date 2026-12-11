import SwiftUI

/// The app's sections (PLAN §5.1): four tabs and search, in a floating
/// glass tab bar. One Word Inspector serves them all: any view asks for it
/// through the `inspect` environment action.
enum AppSection: String, Hashable {
    case translate, read, learn, reference, search
}

struct RootView: View {
    @SceneStorage("section") private var section: AppSection = .translate
    @State private var inspecting: InspectTarget?

    var body: some View {
        TabView(selection: $section) {
            Tab("Translate", systemImage: "character.bubble", value: .translate) {
                HomeView()
            }
            Tab("Read", systemImage: "book", value: .read) {
                ReadView()
            }
            Tab("Learn", systemImage: "graduationcap", value: .learn) {
                LearnView()
            }
            Tab("Reference", systemImage: "books.vertical", value: .reference) {
                ReferenceView()
            }
            Tab(value: .search, role: .search) {
                SearchView()
            }
        }
        .tint(Theme.accentInk)
        .environment(\.inspect, InspectAction { inspecting = $0 })
        .sheet(item: $inspecting) { t in
            InspectorView(word: t.word, context: t.context, preferredTag: t.tag)
        }
        .onAppear {
            // Screenshot and audit runs start from Translate.
            if ProcessInfo.processInfo.arguments.contains("-demoMode") { section = .translate }
        }
    }
}

/// Opens the shared Word Inspector for a word.
struct InspectAction {
    let run: (InspectTarget) -> Void
    func callAsFunction(_ target: InspectTarget) { run(target) }
}

extension EnvironmentValues {
    @Entry var inspect = InspectAction { _ in }
}

/// Places the Reference and Search sections link to; every navigation stack
/// that shows dictionary or grammar links registers these destinations.
enum ReferenceRoute: Hashable {
    case entry(String)
    case paradigm(String)
    case topic(String)
    case chapter(String)
}

extension View {
    func referenceDestinations() -> some View {
        navigationDestination(for: ReferenceRoute.self) { route in
            switch route {
            case .entry(let lemma): EntryView(lemma: lemma)
            case .paradigm(let lemma): ParadigmView(lemma: lemma, current: "")
            case .topic(let id): TopicView(id: id)
            case .chapter(let id):
                if let chapter = ReferenceGrammar.shared.chapter(id) { ChapterView(chapter: chapter) }
            }
        }
    }
}

/// The gear at the top of each section's first screen.
struct SettingsButton: View {
    @State private var showing = false

    var body: some View {
        Button("Settings", systemImage: "gearshape") { showing = true }
            .sheet(isPresented: $showing) { SettingsView() }
    }
}
