import SwiftData
import SwiftUI

/// A drill on a lesson's forms: ten questions the engine deals from its own
/// paradigms. Parse questions are multiple choice; write questions take
/// Greek (or Beta Code / transliteration, converted as in Translate).
struct DrillView: View {
    let lessonID: String
    static let length = 10

    @Environment(\.modelContext) private var context
    @Query private var progress: [LessonProgress]
    @AppStorage("inputScheme") private var scheme: InputScheme = .auto
    @State private var items: [DrillItem] = []
    @State private var index = 0
    @State private var score = 0
    @State private var chosen: Int?
    @State private var typed = ""
    @State private var written: AnswerCheck?
    @State private var failure: String?
    @State private var round = 0
    @FocusState private var focused: Bool

    private var lesson: Lesson? { LessonBook.shared.lessons.first { $0.id == lessonID } }
    private var finished: Bool { !items.isEmpty && index >= items.count }
    private var answered: Bool { chosen != nil || written != nil }

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 22) {
                if let failure {
                    Text(failure).foregroundStyle(Theme.quiet)
                } else if items.isEmpty {
                    ProgressView().frame(maxWidth: .infinity)
                } else if finished {
                    summary
                } else {
                    Text("Question \(index + 1) of \(items.count)")
                        .font(.footnote)
                        .foregroundStyle(Theme.quiet)
                    question(items[index])
                }
            }
            .padding(24)
            .frame(maxWidth: .infinity, alignment: .leading)
        }
        .background(Theme.canvas.ignoresSafeArea())
        .navigationTitle(lesson?.title ?? "Drill")
        .navigationBarTitleDisplayMode(.inline)
        .task(id: round) { await deal() }
    }

    private func deal() async {
        await LessonBook.shared.load()
        // Screenshots and audits always see the same drill.
        let seed: UInt64? = ReadingPosition.demo ? 1 : nil
        do {
            items = try await Engine.shared.drill(lesson: lessonID, count: Self.length, seed: seed).items
            index = 0
            score = 0
            reset()
        } catch {
            failure = error.localizedDescription
        }
    }

    private func reset() {
        chosen = nil
        written = nil
        typed = ""
    }

    @ViewBuilder
    private func question(_ item: DrillItem) -> some View {
        if item.kind == "produce", let parse = item.parse {
            produce(item, parse)
        } else if let form = item.form, let options = item.options {
            parse(item, form, options)
        }
    }

    // MARK: Parse

    private func parse(_ item: DrillItem, _ form: String, _ options: [DrillParse]) -> some View {
        VStack(alignment: .leading, spacing: 14) {
            Text("What form is this?").font(.headline).foregroundStyle(Theme.ink)
            VStack(alignment: .leading, spacing: 2) {
                Text(form).font(Theme.greek(34)).foregroundStyle(Theme.ink)
                Text("from \(item.lemma)").font(Theme.greek(16)).foregroundStyle(Theme.quiet)
            }
            .accessibilityElement(children: .combine)
            ForEach(Array(options.enumerated()), id: \.offset) { i, o in
                Button {
                    guard chosen == nil else { return }
                    chosen = i
                    if i == item.answer { score += 1 }
                } label: {
                    HStack {
                        Text(o.parse).multilineTextAlignment(.leading)
                        Spacer(minLength: 8)
                        if let chosen, i == item.answer {
                            Image(systemName: "checkmark").accessibilityLabel(chosen == i ? "right" : "the answer")
                        } else if chosen == i {
                            Image(systemName: "xmark").accessibilityLabel("wrong")
                        }
                    }
                    .foregroundStyle(Theme.ink)
                    .padding(14)
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .background(optionFill(i, item), in: RoundedRectangle(cornerRadius: 14))
                }
                .buttonStyle(.plain)
            }
            if chosen != nil {
                if let also = item.also, also.count > 1 {
                    VStack(alignment: .leading, spacing: 4) {
                        Text("\(form) can also be").font(.footnote).foregroundStyle(Theme.quiet)
                        ForEach(also.filter { $0.tag != item.options?[item.answer ?? 0].tag }, id: \.tag) {
                            Text($0.parse).font(.footnote).foregroundStyle(Theme.ink)
                        }
                    }
                    .accessibilityElement(children: .combine)
                }
                nextButton
            }
        }
    }

    private func optionFill(_ i: Int, _ item: DrillItem) -> Color {
        guard let chosen else { return Theme.mist }
        if i == item.answer { return Theme.morphEnding }
        if i == chosen { return Theme.morphAffix }
        return Theme.mist
    }

    // MARK: Write

    private func produce(_ item: DrillItem, _ parse: DrillParse) -> some View {
        VStack(alignment: .leading, spacing: 14) {
            Text("Write this form").font(.headline).foregroundStyle(Theme.ink)
            VStack(alignment: .leading, spacing: 4) {
                Text(item.lemma).font(Theme.greek(30)).foregroundStyle(Theme.ink)
                Text(parse.parse).foregroundStyle(Theme.ink)
            }
            .accessibilityElement(children: .combine)
            TextField("Greek", text: $typed)
                .font(Theme.greek(24))
                .textInputAutocapitalization(.never)
                .autocorrectionDisabled()
                .focused($focused)
                .submitLabel(.done)
                .onSubmit { Task { await check(item) } }
                .disabled(written != nil)
                .padding(12)
                .background(Theme.mist, in: RoundedRectangle(cornerRadius: 14))
            if let written {
                VStack(alignment: .leading, spacing: 6) {
                    switch written {
                    case .right: Label("Right", systemImage: "checkmark")
                    case .accents: Label("The letters are right; check the accents and breathings", systemImage: "exclamationmark.circle")
                    case .wrong: Label("Not quite", systemImage: "xmark")
                    }
                    Text((item.answers ?? []).joined(separator: " or "))
                        .font(Theme.greek(24))
                        .foregroundStyle(Theme.ink)
                }
                .foregroundStyle(written == .right ? Theme.ink : Theme.accentInk)
                .accessibilityElement(children: .combine)
                nextButton
            } else {
                Button("Check") { Task { await check(item) } }
                    .buttonStyle(.borderedProminent)
                    .tint(Theme.accentInk)
                    .disabled(typed.trimmingCharacters(in: .whitespaces).isEmpty)
            }
        }
        .onAppear { focused = true }
    }

    private func check(_ item: DrillItem) async {
        guard written == nil, !typed.trimmingCharacters(in: .whitespaces).isEmpty else { return }
        var greek = typed
        if scheme != .off, typed.unicodeScalars.contains(where: { $0.isASCII && CharacterSet.letters.contains($0) }),
           let g = try? await Engine.shared.toGreek(typed, scheme: scheme) {
            greek = g
            typed = g
        }
        let result = AnswerCheck.check(greek, against: item.answers ?? [])
        if result == .right { score += 1 }
        written = result
    }

    private var nextButton: some View {
        Button(index + 1 < items.count ? "Next" : "Finish") {
            index += 1
            reset()
            if finished { record() } else { focused = true }
        }
        .buttonStyle(.borderedProminent)
        .tint(Theme.accentInk)
        .frame(maxWidth: .infinity, alignment: .trailing)
    }

    // MARK: End

    private func record() {
        let r = progress.first { $0.lesson == lessonID } ?? {
            let r = LessonProgress(lesson: lessonID)
            context.insert(r)
            return r
        }()
        r.record(score: score, of: items.count)
    }

    private var summary: some View {
        VStack(alignment: .leading, spacing: 16) {
            Text("\(score) of \(items.count) right")
                .font(.largeTitle.weight(.light))
                .foregroundStyle(Theme.ink)
            Text(Double(score) >= 0.8 * Double(items.count)
                 ? "This lesson is marked done."
                 : "Four in five right marks the lesson done.")
                .foregroundStyle(Theme.quiet)
            Button("Another drill") { round += 1 }
                .buttonStyle(.borderedProminent)
                .tint(Theme.accentInk)
        }
    }
}
