import SwiftData
import SwiftUI

/// Spaced review of My words (Model/Review.swift): the Greek first, then
/// the meaning and the sentence it was saved from; the learner grades how
/// well they knew it.
struct ReviewView: View {
    @Query private var words: [VocabEntry]
    @State private var queue: [VocabEntry] = []
    @State private var started = false
    @State private var shown = false
    @State private var reviewed = 0
    @Environment(\.inspect) private var inspect

    var body: some View {
        VStack(spacing: 24) {
            if let word = queue.first {
                card(word)
            } else if started {
                ContentUnavailableView(
                    reviewed == 0 ? "Nothing to review" : "Review done",
                    systemImage: "checkmark.circle",
                    description: Text(reviewed == 0
                                      ? "Save words from the inspector or the dictionary; they come up here."
                                      : "\(reviewed) \(reviewed == 1 ? "word" : "words") reviewed. The next come up when they are due."))
            }
        }
        .padding(24)
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .background(Theme.canvas.ignoresSafeArea())
        .navigationTitle("Review")
        .navigationBarTitleDisplayMode(.inline)
        .onAppear {
            guard !started else { return }
            queue = Review.queue(words)
            started = true
        }
    }

    private func card(_ word: VocabEntry) -> some View {
        VStack(spacing: 20) {
            Text("\(queue.count) to go")
                .font(.footnote)
                .foregroundStyle(Theme.quiet)
            Spacer(minLength: 0)
            Text(word.lemma)
                .font(Theme.greek(44))
                .foregroundStyle(Theme.ink)
                .multilineTextAlignment(.center)
            if shown {
                VStack(spacing: 10) {
                    Text(word.gloss)
                        .font(Theme.englishLarge)
                        .foregroundStyle(Theme.ink)
                        .multilineTextAlignment(.center)
                    if let c = word.context {
                        Text(c)
                            .font(Theme.greek(17))
                            .foregroundStyle(Theme.quiet)
                            .multilineTextAlignment(.center)
                    }
                    Button("Open in the inspector") {
                        inspect(InspectTarget(word: word.lemma, context: word.context))
                    }
                    .font(.footnote)
                }
                .accessibilityElement(children: .contain)
            }
            Spacer(minLength: 0)
            if shown {
                HStack(spacing: 10) {
                    ForEach(Grade.allCases) { g in
                        Button(g.label) { grade(word, g) }
                            .buttonStyle(.bordered)
                            .tint(g == .again ? Theme.error : Theme.accentInk)
                            .frame(maxWidth: .infinity)
                    }
                }
            } else {
                Button("Show") { withAnimation(Theme.spring) { shown = true } }
                    .buttonStyle(.borderedProminent)
                    .tint(Theme.accentInk)
            }
        }
    }

    private func grade(_ word: VocabEntry, _ g: Grade) {
        word.review(g)
        reviewed += 1
        shown = false
        queue.removeFirst()
        // "Again" comes back at the end of this session.
        if g == .again { queue.append(word) }
    }
}
