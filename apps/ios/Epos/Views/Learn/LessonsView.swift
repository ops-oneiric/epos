import SwiftData
import SwiftUI

/// The lessons, loaded once from the engine (`build/lessons.json`).
@Observable @MainActor
final class LessonBook {
    static let shared = LessonBook()
    private(set) var lessons: [Lesson] = []
    private(set) var failure: String?

    func load() async {
        guard lessons.isEmpty else { return }
        do {
            lessons = try await Engine.shared.lessons()
        } catch {
            failure = error.localizedDescription
        }
    }
}

/// Epos's path through the grammar (D13): numbered lessons, each ticked
/// when done.
struct LessonsView: View {
    @State private var book = LessonBook.shared
    @Query private var progress: [LessonProgress]

    var body: some View {
        let done = Set(progress.filter(\.done).map(\.lesson))
        List {
            if let failure = book.failure {
                Text(failure).foregroundStyle(Theme.quiet).listRowBackground(Theme.mist)
            }
            Section {
                ForEach(Array(book.lessons.enumerated()), id: \.element.id) { i, lesson in
                    NavigationLink(value: LearnRoute.lesson(lesson.id)) {
                        LessonRow(number: i + 1, lesson: lesson, done: done.contains(lesson.id))
                    }
                    .listRowBackground(Theme.mist)
                }
            } footer: {
                ListNote("Each lesson links its grammar, drills the forms it teaches and shows them in the library's texts.")
            }
        }
        .scrollContentBackground(.hidden)
        .background(Theme.canvas.ignoresSafeArea())
        .navigationTitle("Lessons")
        .navigationBarTitleDisplayMode(.inline)
        .task { await book.load() }
    }
}

private struct LessonRow: View {
    let number: Int
    let lesson: Lesson
    let done: Bool

    var body: some View {
        HStack(spacing: 12) {
            Text("\(number)")
                .font(.callout.monospacedDigit())
                .foregroundStyle(Theme.quiet)
                .frame(minWidth: 24, alignment: .trailing)
            Text(lesson.title).foregroundStyle(Theme.ink).fixedSize(horizontal: false, vertical: true)
            Spacer(minLength: 4)
            if done {
                Image(systemName: "checkmark.circle.fill")
                    .foregroundStyle(Theme.accentInk)
                    .accessibilityLabel("done")
            }
        }
        .accessibilityElement(children: .combine)
    }
}

/// Places inside Learn.
enum LearnRoute: Hashable {
    case lessons
    case lesson(String)
    case drill(String)
    case review
    case words
}

extension View {
    func learnDestinations() -> some View {
        navigationDestination(for: LearnRoute.self) { route in
            switch route {
            case .lessons: LessonsView()
            case .lesson(let id): LessonView(id: id)
            case .drill(let id): DrillView(lessonID: id)
            case .review: ReviewView()
            case .words: VocabularyView()
            }
        }
    }
}

/// One lesson: its grammar, a drill and sentences from the library.
struct LessonView: View {
    let id: String
    @State private var book = LessonBook.shared
    @Environment(\.modelContext) private var context
    @Query private var progress: [LessonProgress]

    var body: some View {
        if let i = book.lessons.firstIndex(where: { $0.id == id }) {
            content(book.lessons[i], number: i + 1)
        } else {
            ProgressView().task { await book.load() }
        }
    }

    private func content(_ lesson: Lesson, number: Int) -> some View {
        let record = progress.first { $0.lesson == lesson.id }
        return List {
            Section {
                VStack(alignment: .leading, spacing: 4) {
                    Text("Lesson \(number)").font(.footnote).foregroundStyle(Theme.quiet)
                    Text(lesson.title).font(.title2.weight(.light)).foregroundStyle(Theme.ink)
                }
                .listRowBackground(Color.clear)
            }
            Section {
                ForEach(lesson.topics, id: \.id) { t in
                    NavigationLink(value: ReferenceRoute.topic(t.id)) {
                        HStack(alignment: .firstTextBaseline, spacing: 12) {
                            Image(systemName: "book.pages").foregroundStyle(Theme.accentInk).accessibilityHidden(true)
                            Text(t.title).foregroundStyle(Theme.ink).fixedSize(horizontal: false, vertical: true)
                        }
                    }
                    .listRowBackground(Theme.mist)
                }
            } header: {
                ListHeader("Grammar")
            }
            if lesson.hasDrill {
                Section {
                    NavigationLink(value: LearnRoute.drill(lesson.id)) {
                        LearnRow(title: "Drill", detail: drillSummary(lesson), icon: "square.stack.3d.up")
                    }
                    .listRowBackground(Theme.mist)
                } header: {
                    ListHeader("Practice")
                } footer: {
                    if let r = record, r.answered > 0 {
                        ListNote("\(r.drills) \(r.drills == 1 ? "drill" : "drills"), \(r.right) of \(r.answered) right")
                    }
                }
            }
            if !lesson.examples.isEmpty {
                Section {
                    ForEach(lesson.examples) { ExampleRow(example: $0) }
                } header: {
                    ListHeader("In the library")
                } footer: {
                    ListNote("Tap the marked word to see it in the inspector.")
                }
            }
            Section {
                Toggle("Done", isOn: Binding(
                    get: { record?.done ?? false },
                    set: { on in
                        let r = record ?? {
                            let r = LessonProgress(lesson: lesson.id)
                            context.insert(r)
                            return r
                        }()
                        r.done = on
                    }))
                .tint(Theme.accentInk)
                .listRowBackground(Theme.mist)
            }
        }
        .scrollContentBackground(.hidden)
        .background(Theme.canvas.ignoresSafeArea())
        .navigationBarTitleDisplayMode(.inline)
    }

    private func drillSummary(_ lesson: Lesson) -> String {
        // Short, on one line at the default text size.
        var parts: [String] = []
        if let d = lesson.drill {
            let kinds = d.kinds.map { $0 == "produce" ? "write" : "parse" }.joined(separator: " and ")
            parts.append(kinds.prefix(1).uppercased() + kinds.dropFirst())
        }
        if !lesson.sentences.isEmpty { parts.append(parts.isEmpty ? "Translate" : "translate") }
        return parts.joined(separator: ", ")
    }
}

/// A library sentence with the lesson's word marked; the translation only
/// when asked for (D14).
private struct ExampleRow: View {
    let example: LessonExample
    @Environment(\.inspect) private var inspect
    @State private var translating = false

    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            Text(attributed)
                .font(Theme.greek(19))
                .foregroundStyle(Theme.ink)
                .environment(\.openURL, OpenURLAction { _ in
                    inspect(InspectTarget(word: word, context: example.text, tag: example.tag))
                    return .handled
                })
            HStack {
                Text("\(example.author), \(example.title)")
                    .font(.footnote)
                    .foregroundStyle(Theme.quiet)
                Spacer()
                if Engine.shared.canTranslate {
                    Button(translating ? "Hide translation" : "Translation") { translating.toggle() }
                        .font(.footnote)
                        .buttonStyle(.borderless)
                }
            }
            if translating { TranslationView(greek: example.text) }
        }
        .padding(.vertical, 4)
        .listRowBackground(Theme.mist)
    }

    private var range: Range<String.Index>? {
        let u = example.text.utf16
        guard let a = u.index(u.startIndex, offsetBy: example.at, limitedBy: u.endIndex),
              let b = u.index(a, offsetBy: example.len, limitedBy: u.endIndex),
              let lo = a.samePosition(in: example.text), let hi = b.samePosition(in: example.text)
        else { return nil }
        return lo..<hi
    }

    private var word: String {
        range.map { String(example.text[$0]) } ?? example.lemma
    }

    private var attributed: AttributedString {
        var s = AttributedString(example.text)
        if let r = range, let lo = AttributedString.Index(r.lowerBound, within: s),
           let hi = AttributedString.Index(r.upperBound, within: s) {
            s[lo..<hi].foregroundColor = Theme.accentInk
            s[lo..<hi].underlineStyle = .single
            s[lo..<hi].link = URL(string: "epos-word://0")
        }
        return s
    }
}

/// A list section header and footer in explicit styles (the audit flags
/// the system's uppercased headers as only partly scaling).
struct ListHeader: View {
    let text: String
    init(_ text: String) { self.text = text }

    var body: some View {
        Text(text)
            .font(.subheadline.weight(.semibold))
            .foregroundStyle(Theme.quiet)
            .textCase(nil)
            .fixedSize(horizontal: false, vertical: true)
    }
}

struct ListNote: View {
    let text: String
    init(_ text: String) { self.text = text }

    var body: some View {
        Text(text)
            .font(.footnote)
            .foregroundStyle(Theme.quiet)
            .fixedSize(horizontal: false, vertical: true)
    }
}
