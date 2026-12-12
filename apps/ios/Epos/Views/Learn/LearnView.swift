import SwiftData
import SwiftUI

/// The Learn section (PLAN §5.5): lessons with drills, review of My words,
/// and progress as plain counts (D17: no streaks, goals or badges).
struct LearnView: View {
    @Query private var words: [VocabEntry]
    @Query private var progress: [LessonProgress]
    @State private var book = LessonBook.shared

    var body: some View {
        NavigationStack {
            List {
                Section {
                    NavigationLink(value: LearnRoute.lessons) {
                        row("Lessons", detail: lessonsDetail, icon: "point.topleft.down.to.point.bottomright.curvepath")
                    }
                    .listRowBackground(Theme.mist)
                    if let next = nextLesson {
                        NavigationLink(value: LearnRoute.lesson(next.id)) {
                            row("Next: \(next.title)", detail: "Lesson \(number(of: next))", icon: "arrow.forward.circle")
                        }
                        .listRowBackground(Theme.mist)
                    }
                }
                Section {
                    NavigationLink(value: LearnRoute.review) {
                        row("Review", detail: reviewDetail, icon: "rectangle.on.rectangle.angled")
                    }
                    .listRowBackground(Theme.mist)
                    NavigationLink {
                        VocabularyView()
                    } label: {
                        row("My words", detail: words.isEmpty ? "Save words from the inspector or the dictionary" : "\(words.count) saved", icon: "character.book.closed")
                    }
                    .listRowBackground(Theme.mist)
                }
                Section("Progress") {
                    LabeledContent("Lessons done", value: "\(doneCount) of \(book.lessons.count)")
                        .listRowBackground(Theme.mist)
                    ForEach(WordStage.allCases, id: \.self) { stage in
                        LabeledContent("Words: \(stage.label.lowercased())", value: "\(words.filter { $0.stage == stage }.count)")
                            .listRowBackground(Theme.mist)
                    }
                }
            }
            .scrollContentBackground(.hidden)
            .background(Theme.canvas.ignoresSafeArea())
            .navigationTitle("Learn")
            .toolbar { ToolbarItem(placement: .topBarTrailing) { SettingsButton() } }
            .referenceDestinations()
            .learnDestinations()
            .task { await book.load() }
        }
    }

    private var done: Set<String> { Set(progress.filter(\.done).map(\.lesson)) }
    private var doneCount: Int { book.lessons.filter { done.contains($0.id) }.count }

    /// The first lesson not done.
    private var nextLesson: Lesson? { book.lessons.first { !done.contains($0.id) } }

    private func number(of lesson: Lesson) -> Int {
        (book.lessons.firstIndex(of: lesson) ?? 0) + 1
    }

    private var lessonsDetail: String {
        book.lessons.isEmpty ? "A path through the grammar, with drills" : "\(book.lessons.count) lessons, \(doneCount) done"
    }

    private var reviewDetail: String {
        let n = Review.queue(words).count
        if words.isEmpty { return "Saved words come up here to review" }
        return n == 0 ? "Nothing due" : "\(n) \(n == 1 ? "word" : "words") to review"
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
