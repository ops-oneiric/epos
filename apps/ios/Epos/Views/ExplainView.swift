import SwiftUI

/// "Explain" (PLAN §5.4): the rule trace as a few short cards, each
/// highlighting the Greek words it concerns.
struct ExplainView: View {
    let content: ExplainContent
    @Environment(\.dismiss) private var dismiss

    var body: some View {
        let cards = ExplainCard.group(content.steps)
        NavigationStack {
            Group {
                if cards.isEmpty {
                    ContentUnavailableView("Nothing to explain", systemImage: "sparkles")
                } else {
                    TabView {
                        ForEach(Array(cards.enumerated()), id: \.offset) { i, card in
                            cardView(card, index: i, of: cards.count)
                                .padding(.horizontal, 24)
                                .padding(.bottom, 48)
                        }
                    }
                    .tabViewStyle(.page(indexDisplayMode: .always))
                    .indexViewStyle(.page(backgroundDisplayMode: .always))
                }
            }
            .background(Theme.canvas)
            .navigationTitle(content.title)
            .navigationBarTitleDisplayMode(.inline)
            .referenceDestinations()
            .toolbar {
                ToolbarItem(placement: .confirmationAction) {
                    Button("Done") { dismiss() }
                }
            }
        }
        .presentationDetents(SheetDetents.standard)
    }

    private func cardView(_ card: ExplainCard, index: Int, of count: Int) -> some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 16) {
                Text("\(index + 1) of \(count)")
                    .font(.caption.monospacedDigit())
                    .foregroundStyle(Theme.quiet)
                Text(card.title)
                    .font(.title2.weight(.light))
                    .fixedSize(horizontal: false, vertical: true)
                if !content.greek.isEmpty {
                    FlowLayout(spacing: 5) {
                        ForEach(Array(content.greek.enumerated()), id: \.offset) { i, w in
                            let lit = card.words.contains(i + 1)
                            Text(w)
                                .font(Theme.greek(20))
                                .foregroundStyle(lit ? Theme.ink : Theme.quiet)
                                .padding(.horizontal, lit ? 6 : 0)
                                .padding(.vertical, 2)
                                .background {
                                    if lit { Capsule().fill(Theme.aetherStart.opacity(0.22)) }
                                }
                        }
                    }
                }
                ForEach(Array(card.steps.enumerated()), id: \.offset) { _, step in
                    StepView(step: step)
                }
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            .padding(26)
            .background(RoundedRectangle(cornerRadius: 34, style: .continuous).fill(Theme.mist))
            .padding(.top, 12)
        }
    }
}

/// One trace step: what the engine did, and the grammar behind it on demand.
private struct StepView: View {
    let step: TraceStep
    @State private var open = false

    var body: some View {
        let note = RuleNotes.note(for: step.rule)
        VStack(alignment: .leading, spacing: 4) {
            Text(note?.title ?? ExplainCard.name(of: step.rule))
                .font(.caption.weight(.semibold))
                .foregroundStyle(Theme.ink)
                .fixedSize(horizontal: false, vertical: true)
            Text(step.note)
                .font(.body)
                .foregroundStyle(Theme.ink)
                .fixedSize(horizontal: false, vertical: true)
            if let note {
                if open {
                    NoteText(note: note, rule: step.rule)
                        .transition(.liquid)
                } else {
                    Button { withAnimation(.jelly) { open = true } } label: {
                        Text("Why?").frame(minWidth: 44, minHeight: 44, alignment: .leading).contentShape(Rectangle())
                    }
                        .font(.footnote.weight(.medium))
                        .buttonStyle(.plain)
                        .foregroundStyle(Theme.accentInk)
                }
            }
        }
    }
}

/// A grammar note and its Smyth reference.
struct NoteText: View {
    let note: RuleNote
    /// The rule's name, to link the reference topic that explains it.
    var rule: String? = nil

    var body: some View {
        VStack(alignment: .leading, spacing: 4) {
            Text(note.note)
                .font(.callout)
                .foregroundStyle(Theme.ink)
            if let c = note.citation {
                Text(c)
                    .font(.caption2.monospacedDigit())
                    .foregroundStyle(Theme.quiet)
            }
            if let rule, let topic = ReferenceGrammar.shared.topic(forRule: rule) {
                NavigationLink(value: ReferenceRoute.topic(topic.id)) {
                    Text("Read more: \(topic.title)")
                        .font(.footnote.weight(.medium))
                        .foregroundStyle(Theme.accentInk)
                        .frame(minHeight: 44, alignment: .leading)
                        .contentShape(Rectangle())
                }
                .buttonStyle(.plain)
            }
        }
        .padding(12)
        .frame(maxWidth: .infinity, alignment: .leading)
        .background(RoundedRectangle(cornerRadius: 18, style: .continuous).fill(Theme.canvas.opacity(0.7)))
    }
}

struct ExplainCard {
    let title: String
    let steps: [TraceStep]
    var words: Set<Int> { Set(steps.flatMap { $0.words ?? [] }) }

    /// Learner-facing stages, in the order a reader works through a sentence.
    private static let stages: [(title: String, rules: [String])] = [
        ("Find the verb", ["L5.verb", "L5.mood"]),
        ("Find its subject", ["L5.subject", "E4.pro-drop"]),
        ("Choose the Greek words", ["E3"]),
        ("Cases and prepositions", ["L5.article", "L5.preposition", "L5.genitive", "L5.substantive", "L5.demonstrative",
                                    "E4.object-case", "E4.indirect-object", "E4.dative-of-means", "E4.genitive",
                                    "E4.preposition", "E4.possessive", "E4.predicate", "E4.vocative"]),
        ("Agreement", ["E4.agreement", "E4.demonstrative", "E4.substantive"]),
        ("Constructions", ["L5.participle", "L5.infinitive", "L5.relative-clause", "L5.subordinate",
                           "L5.genitive-absolute", "L5.question", "L5.interrogative", "L5.negation",
                           "E4.modal", "E4.passive", "E4.infinitive", "E4.purpose", "E4.condition", "E4.temporal",
                           "E4.subordinate", "E4.relative", "E4.question", "E4.interrogative", "E4.negation"]),
        ("Meanings", ["L4", "L5.name"]),
        ("Connectives", ["L5.particle", "L3"]),
        ("Inflection", ["E5"]),
    ]

    static func group(_ steps: [TraceStep]) -> [ExplainCard] {
        var buckets: [[TraceStep]] = Array(repeating: [], count: stages.count + 1)
        for s in steps {
            let i = stages.firstIndex { stage in
                stage.rules.contains { s.rule == $0 || s.rule.hasPrefix($0 + ".") || s.rule.hasPrefix($0 + "-") }
            } ?? stages.count
            buckets[i].append(s)
        }
        return buckets.enumerated().compactMap { i, b in
            b.isEmpty ? nil : ExplainCard(title: i < stages.count ? stages[i].title : "Other rules", steps: b)
        }
    }

    /// "L5.genitive-absolute" → "Genitive absolute".
    static func name(of rule: String) -> String {
        let tail = rule.split(separator: ".").dropFirst().joined(separator: ".")
        return (tail.isEmpty ? rule : tail).replacingOccurrences(of: "-", with: " ").capitalizedFirst
    }
}
