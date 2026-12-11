import SwiftData
import SwiftUI

/// What the output droplet shows.
enum Outcome {
    case translation(TranslateReply)
    case composition(ComposeReply)
    case check(CheckReply)
    case failure(String)
}

struct InspectTarget: Identifiable {
    let word: String
    /// The sentence the word was tapped in, kept with a saved word.
    var context: String? = nil
    /// The reading the tagger chose, shown first (Greek → English).
    var tag: String? = nil
    var id: String { word + (context ?? "") }
}

struct ExplainContent: Identifiable {
    let id = UUID()
    let title: String
    let greek: [String]
    let steps: [TraceStep]
}

/// The one screen (PLAN §5.1): a direction toggle, the input droplet and the
/// output droplet that divides from it.
struct HomeView: View {
    @Environment(\.modelContext) private var context
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @AppStorage("inputScheme") private var scheme: InputScheme = .auto
    @AppStorage("mode") private var mode: Mode = .greek

    @State private var text = ""
    /// Text to show after the next direction change (history, demo);
    /// otherwise switching direction clears the input.
    @State private var pendingText: String?
    @State private var outcome: Outcome?
    /// Fluent rewrites by sentence index, for the current translation.
    @State private var polished: [Int: PolishResult] = [:]
    @State private var polishing = false
    @AppStorage("fluent") private var fluent = false
    @State private var busy = false
    @State private var field = DropletField()
    @State private var inputFrame: CGRect = .zero
    @State private var outputFrame: CGRect = .zero
    @Environment(\.inspect) private var inspect
    @State private var explaining: ExplainContent?
    @State private var showHistory = false
    @State private var showSettings = false
    @FocusState private var focused: Bool

    private let engine = Engine.shared

    var body: some View {
        NavigationStack {
            ScrollView {
                VStack(spacing: 30) {
                    Picker("Direction", selection: $mode) {
                        ForEach(Mode.allCases) { m in
                            Text(m.label).tag(m).accessibilityLabel(m.accessibilityName)
                        }
                    }
                    .pickerStyle(.segmented)
                    .padding(.horizontal, 8)

                    inputDroplet
                        .onGeometryChange(for: CGRect.self) { $0.frame(in: .named("home")) } action: {
                            inputFrame = $0
                            layoutBlobs()
                        }

                    if let outcome {
                        outputDroplet(outcome)
                            .onGeometryChange(for: CGRect.self) { $0.frame(in: .named("home")) } action: {
                                outputFrame = $0
                                layoutBlobs()
                            }
                            .transition(.liquid)
                    } else if text.isEmpty {
                        samples
                            .transition(.liquid)
                    }
                }
                .padding(.horizontal, 24)
                .padding(.top, 12)
                .padding(.bottom, 48)
                .background { DropletCanvas(field: field) }
                .coordinateSpace(.named("home"))
            }
            .scrollDismissesKeyboard(.interactively)
            .background(Theme.canvas.ignoresSafeArea())
            .navigationTitle("Epos")
            .navigationBarTitleDisplayMode(.inline)
            .referenceDestinations()
            .toolbar {
                ToolbarItem(placement: .topBarLeading) {
                    Button("History", systemImage: "clock") { showHistory = true }
                }
                ToolbarItem(placement: .topBarTrailing) {
                    Button("Settings", systemImage: "slider.horizontal.3") { showSettings = true }
                }
            }
            .task(id: RunKey(mode: mode, text: text)) { await run(debounce: true) }
            .onChange(of: text) { old, new in typed(old: old, new: new) }
            .onChange(of: mode) {
                // Greek and English input don't carry across directions.
                text = pendingText ?? ""
                pendingText = nil
                outcome = nil
                outputFrame = .zero
                layoutBlobs()
                field.pulse("a.input", grow: 0.8, glow: 0.4, energy: 0.6)
            }
            .onChange(of: busy) { layoutBlobs() }
            .onChange(of: fluent) {
                if fluent, case .translation(let r) = outcome { Task { await polish(r) } }
            }
            .sheet(item: $explaining) { e in ExplainView(content: e) }
            .sheet(isPresented: $showHistory) {
                HistoryView { entry in
                    show(entry.input, in: entry.modeValue)
                    showHistory = false
                }
            }
            .sheet(isPresented: $showSettings) { SettingsView() }
            .onAppear {
                field.reduceMotion = reduceMotion
                loadDemo()
            }
        }
    }

    // MARK: Input

    private var inputDroplet: some View {
        VStack(alignment: .leading, spacing: 10) {
            TextField(mode.placeholder, text: $text, axis: .vertical)
                .font(mode.greekInput ? Theme.greek(30) : Theme.englishLarge)
                .foregroundStyle(Theme.ink)
                .lineLimit(1...8)
                .focused($focused)
                .autocorrectionDisabled(mode.greekInput)
                .textInputAutocapitalization(mode.greekInput ? .never : .sentences)
                .submitLabel(.go)
                .accessibilityIdentifier("input")
            HStack {
                if busy {
                    ProgressView().controlSize(.small)
                }
                Spacer()
                if !text.isEmpty {
                    Button("Clear", systemImage: "xmark.circle.fill") {
                        text = ""
                        outcome = nil
                        layoutBlobs()
                    }
                    .labelStyle(.iconOnly)
                    .foregroundStyle(Theme.quiet)
                    .frame(minWidth: 44, minHeight: 44)
                    .contentShape(Rectangle())
                }
            }
            .frame(minHeight: 22)
        }
        .padding(.horizontal, 26)
        .padding(.top, 26)
        .padding(.bottom, 14)
        // The droplet grows as the learner writes.
        .frame(minHeight: 128 + min(CGFloat(text.count), 90) * 0.6, alignment: .top)
    }

    /// Latin letters become Greek as each word is finished (Beta Code
    /// diacritics follow the letter, so a word is converted only once it
    /// ends). A newline submits.
    private func typed(old: String, new: String) {
        // Every keystroke excites the input droplet: it swells, glows and
        // now and then lets out a bubble.
        if new.count > old.count {
            field.pulse("a.input", grow: 0.55, glow: 0.28, energy: 0.35)
            if new.count.isMultiple(of: 2) { field.bubble(from: "a.input") }
        } else if new.count < old.count {
            field.pulse("a.input", grow: -0.35, glow: 0.12, energy: 0.2)
        }
        if new.contains("\n") {
            text = new.replacingOccurrences(of: "\n", with: " ").trimmingCharacters(in: .whitespaces)
            focused = false
            convertLatin(force: true)
            return
        }
        guard new.count > old.count, let last = new.last else { return }
        if last.isWhitespace || ".,;:!?".contains(last) { convertLatin(force: false) }
    }

    private func convertLatin(force: Bool) {
        guard mode.greekInput, scheme != .off else { return }
        let current = text
        guard current.unicodeScalars.contains(where: { $0.isASCII && CharacterSet.letters.contains($0) }) else { return }
        Task {
            guard let greek = try? await engine.toGreek(current, scheme: scheme) else { return }
            if text == current, greek != current { text = greek }
        }
        _ = force
    }

    private var samples: some View {
        VStack(spacing: 14) {
            Text("ἔπος · word")
                .font(Theme.greek(20))
                .foregroundStyle(Theme.quiet)
            ForEach(Array(mode.samples.enumerated()), id: \.offset) { i, s in
                Button {
                    // The sample's droplet flows into the input.
                    field.remove("s.\(i)", into: Blob.circle(CGPoint(x: inputFrame.midX, y: inputFrame.maxY - 30), 18))
                    field.pulse("a.input", grow: 1, glow: 0.5, energy: 0.8)
                    text = s
                } label: {
                    Text(s)
                        .font(mode == .english ? Theme.englishBody : Theme.greek(19))
                        .foregroundStyle(Theme.ink)
                        .padding(.horizontal, 18)
                        .padding(.vertical, 10)
                }
                .buttonStyle(.plain)
                .onGeometryChange(for: CGRect.self) { $0.frame(in: .named("home")) } action: { f in
                    guard text.isEmpty, outcome == nil, inputFrame.width > 0 else { return }
                    field.set("s.\(i)", Blob(rect: f, radius: f.height / 2),
                              from: Blob.circle(CGPoint(x: inputFrame.midX, y: inputFrame.maxY - 8), 6))
                }
            }
        }
        .padding(.top, 8)
    }

    // MARK: Output

    @ViewBuilder
    private func outputDroplet(_ outcome: Outcome) -> some View {
        VStack(alignment: .leading, spacing: 18) {
            switch outcome {
            case .translation(let r):
                ForEach(Array(r.sentences.enumerated()), id: \.offset) { i, s in
                    VStack(alignment: .leading, spacing: 12) {
                        englishLine(s, polish: fluent ? polished[i] : nil)
                        FlowLayout(spacing: 4) {
                            ForEach(Array(s.words.enumerated()), id: \.offset) { _, w in
                                if w.isPunctuation {
                                    Text(w.form).font(Theme.greek(18)).foregroundStyle(Theme.quiet)
                                } else {
                                    WordButton(word: w.form, size: 18, color: Theme.quiet) {
                                        inspect(InspectTarget(word: w.form, context: s.greek, tag: w.tag))
                                    }
                                }
                            }
                        }
                    }
                }
                if Polisher.isAvailable {
                    Toggle(isOn: $fluent.animation(.jelly)) {
                        Label(polishing ? "Polishing…" : "Fluent English", systemImage: "wand.and.sparkles")
                    }
                    .toggleStyle(.button)
                    .buttonStyle(.glass)
                    .accessibilityIdentifier("fluent")
                }
                footer(ms: r.ms) {
                    let s = r.sentences
                    explaining = ExplainContent(
                        title: "Greek → English",
                        greek: s.flatMap { $0.words.map(\.form) },
                        steps: offsetSteps(s))
                }
            case .composition(let r):
                ForEach(Array(r.sentences.enumerated()), id: \.offset) { _, s in
                    if let greek = s.greek {
                        VStack(alignment: .leading, spacing: 8) {
                            FlowLayout(spacing: 7) {
                                ForEach(Array(greek.greekWords.enumerated()), id: \.offset) { _, w in
                                    WordButton(word: w, size: 28) { inspect(InspectTarget(word: w, context: greek)) }
                                }
                            }
                            HStack(spacing: 6) {
                                Text("Attic")
                                    .font(.caption.weight(.medium))
                                    .foregroundStyle(Theme.ink)
                                    .padding(.horizontal, 8).padding(.vertical, 3)
                                    .background(Capsule().fill(Theme.aetherStart.opacity(0.25)))
                                Text(greek)
                                    .font(.caption)
                                    .foregroundStyle(Theme.quiet)
                            }
                            .accessibilityElement(children: .combine)
                        }
                    } else {
                        Text(s.error ?? "Could not compose this sentence.")
                            .font(.callout)
                            .foregroundStyle(Theme.quiet)
                    }
                }
                footer(ms: r.ms) {
                    explaining = ExplainContent(
                        title: "English → Greek",
                        greek: r.sentences.compactMap(\.greek).flatMap(\.greekWords),
                        steps: r.sentences.flatMap { $0.trace ?? [] })
                }
            case .check(let r):
                checkResult(r)
            case .failure(let message):
                Label(message, systemImage: "exclamationmark.bubble")
                    .font(.callout)
                    .foregroundStyle(Theme.quiet)
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .padding(26)
    }

    private func checkResult(_ r: CheckReply) -> some View {
        VStack(alignment: .leading, spacing: 14) {
            let flagged = Dictionary(grouping: r.issues, by: \.word)
            FlowLayout(spacing: 6) {
                ForEach(Array(r.words.enumerated()), id: \.offset) { i, w in
                    let issues = flagged[i] ?? []
                    WordButton(
                        word: w, size: 24,
                        underline: issues.contains(where: \.isError) ? Theme.error
                            : (issues.isEmpty ? nil : Theme.warning),
                        flag: issues.contains(where: \.isError) ? "error" : (issues.isEmpty ? nil : "note")
                    ) { inspect(InspectTarget(word: w, context: r.input)) }
                }
            }
            if r.issues.isEmpty {
                Label("No errors found", systemImage: "checkmark.seal")
                    .foregroundStyle(Theme.ink)
            } else {
                ForEach(Array(r.issues.enumerated()), id: \.offset) { _, issue in
                    HStack(alignment: .firstTextBaseline, spacing: 10) {
                        Circle()
                            .fill(issue.isError ? Theme.error : Theme.warning)
                            .frame(width: 8, height: 8)
                            .accessibilityHidden(true)
                        VStack(alignment: .leading, spacing: 2) {
                            Text(r.words.indices.contains(issue.word) ? r.words[issue.word] : "")
                                .font(Theme.greek(17))
                                .fixedSize(horizontal: false, vertical: true)
                                .accessibilityLabel("\(issue.isError ? "Error" : "Note"): \(r.words.indices.contains(issue.word) ? r.words[issue.word] : "")")
                            Text(issue.message)
                                .font(.callout)
                                .foregroundStyle(Theme.quiet)
                                .fixedSize(horizontal: false, vertical: true)
                            if let s = issue.suggestion {
                                Text("→ \(s)").font(Theme.greek(17)).foregroundStyle(Theme.ink)
                                    .fixedSize(horizontal: false, vertical: true)
                            }
                            if let note = RuleNotes.note(for: issue.rule, checker: true) {
                                DisclosureGroup(note.title) { NoteText(note: note, rule: "check.\(issue.rule)") }
                                    .font(.footnote)
                                    .tint(Theme.ink)
                            }
                        }
                    }
                }
                if r.corrected != r.input {
                    Button("Apply suggestions") { text = r.corrected }
                        .buttonStyle(.glass)
                }
            }
            if !r.accentsChecked {
                Text("No accents typed, so accents were not checked.")
                    .font(.footnote)
                    .foregroundStyle(Theme.quiet)
            }
        }
    }

    /// The English of one sentence: the fluent rewrite when it passed
    /// validation, with the literal beneath; otherwise the literal, with the
    /// reason the rewrite was set aside.
    @ViewBuilder private func englishLine(_ s: GreekSentence, polish: PolishResult?) -> some View {
        VStack(alignment: .leading, spacing: 6) {
            Text(polish?.english ?? s.english)
                .font(Theme.englishLarge)
                .foregroundStyle(Theme.ink)
                .textSelection(.enabled)
                .contentTransition(.opacity)
            if let p = polish {
                if p.accepted {
                    if p.polished != p.literal {
                        Text("Literal: \(p.literal)").font(.footnote).foregroundStyle(Theme.quiet)
                    }
                } else if let f = p.failures.first {
                    Label("Kept the literal: \(f.detail)", systemImage: "checkmark.shield")
                        .font(.footnote)
                        .foregroundStyle(Theme.quiet)
                }
            }
        }
    }

    /// Polish each sentence of a translation in turn (fluent mode).
    private func polish(_ r: TranslateReply) async {
        guard fluent, Polisher.isAvailable else { return }
        polishing = true
        defer { polishing = false }
        for (i, s) in r.sentences.enumerated() where polished[i] == nil {
            guard let p = try? await Polisher.polish(s), !Task.isCancelled else { return }
            withAnimation(.jelly) { polished[i] = p }
            field.pulse("c.output", grow: 0.3, glow: 0.5, energy: 0.4)
        }
    }

    private func footer(ms: Double, explain: @escaping () -> Void) -> some View {
        HStack {
            Button("Explain", systemImage: "sparkles", action: explain)
                .buttonStyle(.glass)
                .accessibilityIdentifier("explain")
            Spacer()
            Text(String(format: "%.0f ms", ms))
                .font(.caption.monospacedDigit())
                .foregroundStyle(Theme.quiet)
                .fixedSize()
                .accessibilityLabel(String(format: "Took %.0f milliseconds", ms))
        }
    }

    /// Trace word numbers are per sentence; make them index the joined words.
    private func offsetSteps(_ sentences: [GreekSentence]) -> [TraceStep] {
        var base = 0
        var out: [TraceStep] = []
        for s in sentences {
            out += s.trace.map { TraceStep(rule: $0.rule, words: $0.words?.map { $0 + base }, note: $0.note) }
            base += s.words.count
        }
        return out
    }

    // MARK: Droplets

    private func layoutBlobs() {
        guard inputFrame.width > 0 else { return }
        let input = Blob(rect: inputFrame, radius: 34)
        field.set("a.input", input, spring: .swell)
        let bud = Blob.circle(CGPoint(x: inputFrame.midX, y: inputFrame.maxY - 6), 12)
        if !(text.isEmpty && outcome == nil) {
            for id in field.ids(withPrefix: "s.") {
                field.remove(id, into: Blob.circle(CGPoint(x: inputFrame.midX, y: inputFrame.maxY - 30), 14))
            }
        }
        if outcome != nil, outputFrame.width > 0 {
            let target = Blob(rect: outputFrame, radius: 34)
            if field.has("c.output") {
                field.set("c.output", target, spring: .swell)
            } else {
                // The answer buds off the input as a round bubble, drops
                // and opens out into the output bubble.
                let hang = Blob.circle(CGPoint(x: inputFrame.midX, y: inputFrame.maxY + 30), 22)
                let from = field.has("b.bud") ? Blob.circle(CGPoint(x: inputFrame.midX, y: inputFrame.maxY + 16), 13) : bud
                field.remove("b.bud")
                field.drip("c.output", from: from, via: hang, to: target)
            }
        } else {
            field.remove("c.output", into: bud)
            if busy {
                field.set("b.bud", Blob.circle(CGPoint(x: inputFrame.midX, y: inputFrame.maxY + 16), 13), from: bud)
            } else {
                field.remove("b.bud", into: bud)
            }
        }
    }

    // MARK: Running the engine

    private struct RunKey: Equatable {
        let mode: Mode
        let text: String
    }

    private func run(debounce: Bool) async {
        let input = text.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !input.isEmpty else {
            withAnimation(.jelly) { outcome = nil }
            outputFrame = .zero
            layoutBlobs()
            return
        }
        if debounce {
            try? await Task.sleep(for: .milliseconds(350))
            if Task.isCancelled { return }
        }
        busy = true
        defer { busy = false }
        let result: Outcome
        do {
            switch mode {
            case .greek:
                if engine.canTranslate {
                    result = .translation(try await engine.translate(input))
                } else {
                    result = .failure("Greek → English needs the trained tagger and parser. Tap a word in Check mode to inspect it, or see apps/ios/README.md to bundle the models.")
                }
            case .english:
                result = .composition(try await engine.compose(input))
            case .check:
                result = .check(try await engine.check(input))
            }
        } catch {
            result = .failure(error.localizedDescription)
        }
        if Task.isCancelled { return }
        let hadOutput = outcome != nil
        if !hadOutput { outputFrame = .zero }
        // The text rides in on the drop, a beat after it starts to fall.
        polished = [:]
        withAnimation(hadOutput ? .jelly : .jelly.delay(0.22)) { outcome = result }
        layoutBlobs()
        if hadOutput { field.pulse("c.output", grow: 0.5, glow: 0.45, energy: 0.6) }
        remember(input: input, result: result)
        // The literal shows at once; the fluent rewrite follows (PLAN §10).
        if case .translation(let r) = result { await polish(r) }
    }

    /// Keep one history entry per sentence: typing on extends the last entry.
    private func remember(input: String, result: Outcome) {
        let output: String
        switch result {
        case .translation(let r): output = r.sentences.map(\.english).joined(separator: " ")
        case .composition(let r): output = r.sentences.compactMap(\.greek).joined(separator: " ")
        case .check(let r): output = r.issues.isEmpty ? "No errors" : "\(r.issues.count) issue(s): \(r.corrected)"
        case .failure: return
        }
        var recent = FetchDescriptor<HistoryEntry>(sortBy: [SortDescriptor(\.date, order: .reverse)])
        recent.fetchLimit = 1
        if let last = try? context.fetch(recent).first,
           last.mode == mode.rawValue,
           Date.now.timeIntervalSince(last.date) < 120,
           input.hasPrefix(last.input) || last.input.hasPrefix(input) {
            last.input = input
            last.output = output
            last.date = .now
        } else {
            context.insert(HistoryEntry(mode: mode, input: input, output: output))
        }
    }

    /// Switch direction and show `input` in it.
    private func show(_ input: String, in m: Mode) {
        if m == mode {
            text = input
        } else {
            pendingText = input
            mode = m
        }
    }

    /// UI tests and screenshots: `-demoMode english -demoText "…"`.
    private func loadDemo() {
        let defaults = UserDefaults.standard
        let m = defaults.string(forKey: "demoMode").flatMap(Mode.init(rawValue:)) ?? mode
        if let t = defaults.string(forKey: "demoText") {
            show(t, in: m)
        } else {
            mode = m
        }
    }
}
