import SwiftData
import SwiftUI

/// A drill on a lesson: ten questions the engine deals. Forms come from its
/// own paradigms: parse by choice, or write the form. Translation items
/// come from the lesson's sentences: Greek written by the learner is marked
/// by the engine (word order free); Greek → English is judged by the
/// learner against the model answer. Greek may be typed as Beta Code or
/// transliteration, converted as in Translate.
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
    /// Translation: the engine's marking, or (Greek → English) the model
    /// answer shown.
    @State private var marked: MarkReply?
    @State private var revealed = false
    @State private var marking = false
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
        marked = nil
        revealed = false
    }

    @ViewBuilder
    private func question(_ item: DrillItem) -> some View {
        if item.kind == "to-greek", let english = item.english {
            toGreek(item, english)
        } else if item.kind == "to-english", let greek = item.greek {
            toEnglish(item, greek)
        } else if item.kind == "produce", let parse = item.parse {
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
                Text("from \(item.lemma ?? "")").font(Theme.greek(16)).foregroundStyle(Theme.quiet)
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

    // MARK: Translate

    private func toGreek(_ item: DrillItem, _ english: String) -> some View {
        VStack(alignment: .leading, spacing: 14) {
            Text("Put into Greek").font(.headline).foregroundStyle(Theme.ink)
            Text(english).font(Theme.englishLarge).foregroundStyle(Theme.ink)
            TextField("Greek", text: $typed, axis: .vertical)
                .font(Theme.greek(22))
                .textInputAutocapitalization(.never)
                .autocorrectionDisabled()
                .focused($focused)
                .disabled(marked != nil)
                .padding(12)
                .background(Theme.mist, in: RoundedRectangle(cornerRadius: 14))
            if let m = marked {
                VStack(alignment: .leading, spacing: 8) {
                    switch m.verdict {
                    case "right": Label("Right", systemImage: "checkmark")
                    case "accents": Label("The words are right; check the accents and breathings", systemImage: "exclamationmark.circle")
                    case "errors": Label("Check my Greek finds errors", systemImage: "xmark")
                    default: Label("No errors, but not the model answer", systemImage: "questionmark.circle")
                    }
                    ForEach(Array((m.issues ?? []).filter(\.isError).enumerated()), id: \.offset) { _, issue in
                        Text(issue.message).font(.footnote)
                    }
                    Text("Model answer").font(.footnote).foregroundStyle(Theme.quiet)
                    Text(m.answer).font(Theme.greek(22)).foregroundStyle(Theme.ink)
                }
                .foregroundStyle(m.verdict == "right" ? Theme.ink : Theme.accentInk)
                .accessibilityElement(children: .combine)
                if m.verdict == "different" {
                    HStack {
                        Button("Count it as right") { score += 1; advance() }
                            .buttonStyle(.bordered)
                            .tint(Theme.accentInk)
                        Spacer()
                        nextButton
                    }
                } else {
                    nextButton
                }
            } else {
                Button("Check") { Task { await markGreek(item) } }
                    .buttonStyle(.borderedProminent)
                    .tint(Theme.accentInk)
                    .disabled(marking || typed.trimmingCharacters(in: .whitespaces).isEmpty)
            }
        }
        .onAppear { focused = true }
    }

    private func markGreek(_ item: DrillItem) async {
        guard marked == nil, !typed.trimmingCharacters(in: .whitespaces).isEmpty else { return }
        marking = true
        defer { marking = false }
        var greek = typed
        if scheme != .off, typed.unicodeScalars.contains(where: { $0.isASCII && CharacterSet.letters.contains($0) }),
           let g = try? await Engine.shared.toGreek(typed, scheme: scheme) {
            greek = g
            typed = g
        }
        guard let m = try? await Engine.shared.mark(greek, answers: item.answers ?? []) else { return }
        if m.verdict == "right" || m.verdict == "accents" { score += 1 }
        marked = m
    }

    /// Greek → English: English cannot be marked word by word, so the
    /// learner compares with the model answer and says how it went.
    private func toEnglish(_ item: DrillItem, _ greek: String) -> some View {
        VStack(alignment: .leading, spacing: 14) {
            Text("Put into English").font(.headline).foregroundStyle(Theme.ink)
            Text(greek).font(Theme.greek(26)).foregroundStyle(Theme.ink)
            TextField("Your translation (optional)", text: $typed, axis: .vertical)
                .font(Theme.englishBody)
                .focused($focused)
                .padding(12)
                .background(Theme.mist, in: RoundedRectangle(cornerRadius: 14))
            if revealed {
                VStack(alignment: .leading, spacing: 4) {
                    Text("Model answer").font(.footnote).foregroundStyle(Theme.quiet)
                    Text(item.english ?? "").font(Theme.englishLarge).foregroundStyle(Theme.ink)
                }
                .accessibilityElement(children: .combine)
                HStack {
                    Button("I missed it") { advance() }
                        .buttonStyle(.bordered)
                        .tint(Theme.accentInk)
                    Spacer()
                    Button("I had it") { score += 1; advance() }
                        .buttonStyle(.borderedProminent)
                        .tint(Theme.accentInk)
                }
            } else {
                Button("Show the answer") { revealed = true; focused = false }
                    .buttonStyle(.borderedProminent)
                    .tint(Theme.accentInk)
            }
        }
    }

    // MARK: Write

    private func produce(_ item: DrillItem, _ parse: DrillParse) -> some View {
        VStack(alignment: .leading, spacing: 14) {
            Text("Write this form").font(.headline).foregroundStyle(Theme.ink)
            VStack(alignment: .leading, spacing: 4) {
                Text(item.lemma ?? "").font(Theme.greek(30)).foregroundStyle(Theme.ink)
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
        Button(index + 1 < items.count ? "Next" : "Finish") { advance() }
        .buttonStyle(.borderedProminent)
        .tint(Theme.accentInk)
        .frame(maxWidth: .infinity, alignment: .trailing)
    }

    private func advance() {
        index += 1
        reset()
        if finished { record() } else { focused = true }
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
