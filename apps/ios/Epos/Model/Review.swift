import Foundation
import SwiftData

/// How a review went, as the learner judges it.
enum Grade: Int, CaseIterable, Identifiable {
    case again, hard, good, easy

    var id: Int { rawValue }

    var label: String {
        switch self {
        case .again: "Again"
        case .hard: "Hard"
        case .good: "Good"
        case .easy: "Easy"
        }
    }
}

/// Where a saved word stands (D17: counts only, no streaks or goals).
enum WordStage: CaseIterable {
    case new, practising, known

    var label: String {
        switch self {
        case .new: "New"
        case .practising: "In practice"
        case .known: "Known"
        }
    }
}

/// Spaced review of My words: an SM-2 schedule in days. A word whose next
/// review is three weeks or more away counts as known.
enum Review {
    static let knownAfter: Double = 21
    /// New words brought into one session.
    static let newPerSession = 10

    struct State: Equatable {
        var interval: Double
        var ease: Double
        var reps: Int
        var lapses: Int
    }

    static func next(_ s: State, _ grade: Grade) -> State {
        var n = s
        switch grade {
        case .again:
            n.reps = 0
            n.lapses += 1
            n.interval = 0
            n.ease = max(1.3, s.ease - 0.2)
        case .hard:
            n.reps += 1
            n.interval = max(1, s.interval * 1.2)
            n.ease = max(1.3, s.ease - 0.15)
        case .good:
            n.reps += 1
            n.interval = s.reps == 0 ? 1 : s.reps == 1 ? 3 : (s.interval * s.ease).rounded()
        case .easy:
            n.reps += 1
            n.interval = s.reps == 0 ? 4 : (s.interval * s.ease * 1.3).rounded()
            n.ease = s.ease + 0.15
        }
        return n
    }

    /// When a word is next due: "again" comes back in ten minutes.
    static func due(after s: State, from now: Date) -> Date {
        s.interval == 0 ? now.addingTimeInterval(600) : now.addingTimeInterval(s.interval * 86_400)
    }

    /// Today's words: those due, oldest first, then up to `newPerSession`
    /// never reviewed, commonest first. Words marked learned by hand stay out.
    static func queue(_ words: [VocabEntry], now: Date = .now) -> [VocabEntry] {
        let open = words.filter { !$0.learned }
        let due = open.filter { $0.reps > 0 || $0.lapses > 0 }
            .filter { ($0.due ?? .distantPast) <= now }
            .sorted { ($0.due ?? .distantPast) < ($1.due ?? .distantPast) }
        let fresh = open.filter { $0.reps == 0 && $0.lapses == 0 && $0.due == nil }
            .sorted { ($0.rank ?? .max, $0.added) < ($1.rank ?? .max, $1.added) }
            .prefix(newPerSession)
        return due + fresh
    }
}

extension VocabEntry {
    var reviewState: Review.State {
        get { .init(interval: interval, ease: ease, reps: reps, lapses: lapses) }
        set {
            interval = newValue.interval
            ease = newValue.ease
            reps = newValue.reps
            lapses = newValue.lapses
        }
    }

    func review(_ grade: Grade, now: Date = .now) {
        let n = Review.next(reviewState, grade)
        reviewState = n
        due = Review.due(after: n, from: now)
        if n.interval >= Review.knownAfter { learned = true }
    }

    var stage: WordStage {
        if learned { return .known }
        return reps == 0 && lapses == 0 ? .new : .practising
    }
}

/// A lesson's record on this device: drills done, questions answered and
/// answered right, and whether the learner has finished it.
@Model
final class LessonProgress {
    @Attribute(.unique) var lesson: String
    var opened: Date
    var drills: Int = 0
    var answered: Int = 0
    var right: Int = 0
    var done: Bool = false

    init(lesson: String) {
        self.lesson = lesson
        opened = .now
    }

    /// A drill of `total` questions with `score` right; four in five right
    /// finishes the lesson.
    func record(score: Int, of total: Int) {
        drills += 1
        answered += total
        right += score
        if total > 0, Double(score) / Double(total) >= 0.8 { done = true }
    }
}
