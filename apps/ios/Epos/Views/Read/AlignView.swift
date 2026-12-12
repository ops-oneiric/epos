#if DEBUG
import SwiftUI

/// The developer's alignment tool (PLAN §5.5): play a recording and tap as
/// each word starts. The timings go to audio/align/ (audio/README.md).
struct AlignView: View {
    @State private var passages: [AudioPassage] = []
    @State private var loaded = false

    var body: some View {
        List {
            if loaded && passages.isEmpty {
                Text("No recordings are bundled. Add them to audio/aac and run tools/ios/bundle-assets.sh.")
                    .foregroundStyle(Theme.quiet)
            }
            ForEach(passages) { p in
                NavigationLink {
                    AlignPassageView(passage: p)
                } label: {
                    LabeledContent(p.name, value: p.timings.isEmpty ? "not aligned" : "\(p.timings.count) words")
                }
            }
        }
        .navigationTitle("Align audio")
        .task {
            let works = (try? await Engine.shared.library().map(\.id)) ?? []
            passages = AudioPassage.all(works: works)
            loaded = true
        }
    }
}

private struct AlignPassageView: View {
    let passage: AudioPassage

    struct Word: Hashable {
        let ref: String
        let index: Int
        let form: String
    }

    @State private var words: [Word] = []
    @State private var times: [Double] = []
    @State private var failure: String?
    @State private var saved: URL?
    @State private var player = PassagePlayer()

    private var done: Bool { !words.isEmpty && times.count == words.count }

    var body: some View {
        VStack(spacing: 20) {
            if let failure {
                Text(failure).foregroundStyle(Theme.error)
            }
            Text("\(times.count) of \(words.count) words")
                .font(.subheadline).foregroundStyle(Theme.quiet).monospacedDigit()
            ProgressView(value: player.progress)
            // The word to tap for next, with the two after it.
            VStack(spacing: 6) {
                ForEach(Array(upcoming.enumerated()), id: \.offset) { i, w in
                    Text(w.form)
                        .font(Theme.greek(i == 0 ? 40 : 24))
                        .foregroundStyle(i == 0 ? Theme.ink : Theme.quiet)
                }
            }
            .frame(maxWidth: .infinity, minHeight: 160)
            Button {
                mark()
            } label: {
                Text(done ? "Done" : "Tap as the word starts")
                    .font(.title3.weight(.medium))
                    .frame(maxWidth: .infinity, minHeight: 120)
            }
            .buttonStyle(.borderedProminent)
            .disabled(done || !player.isPlaying)
            HStack {
                Button("Undo", systemImage: "arrow.uturn.backward") { undo() }
                    .disabled(times.isEmpty)
                Spacer()
                Button(player.isPlaying ? "Pause" : "Play", systemImage: player.isPlaying ? "pause.fill" : "play.fill") {
                    player.toggle()
                }
                Spacer()
                Button("Restart", systemImage: "backward.end") {
                    times = []
                    saved = nil
                    player.seek(to: 0)
                }
            }
            if let saved {
                ShareLink(item: saved) { Label("Share \(saved.lastPathComponent)", systemImage: "square.and.arrow.up") }
            }
            Spacer()
        }
        .padding(24)
        .navigationTitle(passage.label)
        .navigationBarTitleDisplayMode(.inline)
        .task { await loadWords() }
        .onAppear { player.open(passage); player.pause() }
        .onDisappear { player.stop() }
    }

    private var upcoming: [Word] {
        Array(words.dropFirst(times.count).prefix(3))
    }

    private func mark() {
        guard times.count < words.count else { return }
        times.append(player.currentTime)
        if done { save() }
    }

    /// Step back one word and replay from a little before it.
    private func undo() {
        guard let last = times.popLast() else { return }
        saved = nil
        player.seek(to: last - 2)
    }

    private func save() {
        let timings = zip(words, times).map { WordTime(ref: $0.ref, word: $0.index, t: ($1 * 1000).rounded() / 1000) }
        let url = URL.documentsDirectory.appending(path: passage.name + ".json")
        do {
            let enc = JSONEncoder()
            enc.outputFormatting = [.sortedKeys]
            try enc.encode(Alignment(words: timings)).write(to: url)
            saved = url
            player.pause()
        } catch {
            failure = error.localizedDescription
        }
    }

    /// The passage's words, in order, from its first unit to its last.
    private func loadWords() async {
        do {
            let refs = try await Engine.shared.contents(passage.work).refs
            guard let a = AudioPassage.unit(of: passage.from, in: refs),
                  let b = AudioPassage.unit(of: passage.to, in: refs), a <= b
            else {
                failure = "Passage \(passage.label) is not in \(passage.work)."
                return
            }
            var out: [Word] = []
            var at: Int? = a
            while let from = at, from <= b {
                let r = try await Engine.shared.read(passage.work, from: from, count: b - from + 1)
                for u in r.units {
                    let text = u.text as NSString
                    for (i, w) in u.words.enumerated() {
                        out.append(Word(ref: u.ref, index: i, form: text.substring(with: NSRange(location: w.at, length: w.len))))
                    }
                }
                at = r.next
            }
            words = out
        } catch {
            failure = error.localizedDescription
        }
    }
}
#endif
