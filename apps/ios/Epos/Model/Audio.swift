import AVFoundation
import Foundation
import Observation

/// One word's start in a recording (audio/README.md, "Alignment format").
struct WordTime: Codable, Hashable {
    let ref: String
    let word: Int
    let t: Double
}

struct Alignment: Codable {
    var version = 1
    var words: [WordTime]
}

/// A bundled recording of a passage, found by its file name:
/// `homer.iliad.1.1-7.m4a` is the Iliad, 1.1 to 1.7.
struct AudioPassage: Identifiable, Hashable {
    let name: String
    let work: String
    let from: String
    let to: String
    let url: URL
    let timings: [WordTime]

    var id: String { name }
    var label: String { from == to ? from : "\(from)–\(to)" }

    /// Every bundled recording whose name starts with a known work id.
    static func all(works: [String]) -> [AudioPassage] {
        guard let dir = Bundle.main.url(forResource: "Grammar", withExtension: nil)?.appending(path: "audio"),
              let files = try? FileManager.default.contentsOfDirectory(at: dir, includingPropertiesForKeys: nil)
        else { return [] }
        return files.filter { $0.pathExtension == "m4a" }.compactMap { url in
            let name = url.deletingPathExtension().lastPathComponent
            guard let (work, a, b) = parse(name, works: works) else { return nil }
            let json = url.deletingPathExtension().appendingPathExtension("json")
            let timings = (try? JSONDecoder().decode(Alignment.self, from: Data(contentsOf: json)).words) ?? []
            return AudioPassage(name: name, work: work, from: a, to: b, url: url, timings: timings)
        }
        .sorted { $0.name < $1.name }
    }

    /// Split a name into work id, first and last citation. A short end keeps
    /// the start's leading parts: "1.1-7" is 1.1 to 1.7.
    static func parse(_ name: String, works: [String]) -> (String, String, String)? {
        guard let work = works.sorted(by: { $0.count > $1.count }).first(where: { name.hasPrefix($0 + ".") })
        else { return nil }
        let rest = String(name.dropFirst(work.count + 1))
        let parts = rest.split(separator: "-", maxSplits: 1).map(String.init)
        guard let a = parts.first, !a.isEmpty else { return nil }
        guard parts.count == 2 else { return (work, a, a) }
        let s = a.split(separator: "."), e = parts[1].split(separator: ".")
        let b = e.count < s.count ? (s.prefix(s.count - e.count) + e).joined(separator: ".") : parts[1]
        return (work, a, b)
    }

    /// The unit a citation falls in: itself, or its page without the letter
    /// ("17a" in the unit "17").
    static func unit(of ref: String, in refs: [String]) -> Int? {
        if let i = refs.firstIndex(of: ref) { return i }
        let bare = ref.trimmingCharacters(in: .letters)
        return bare == ref ? nil : refs.firstIndex(of: bare)
    }
}

/// Plays one passage and says which word is being spoken.
@Observable
@MainActor
final class PassagePlayer {
    private(set) var passage: AudioPassage?
    private(set) var isPlaying = false
    /// The word being spoken: its unit's citation and its index there.
    private(set) var current: (ref: String, word: Int)?
    private(set) var progress: Double = 0

    @ObservationIgnored private var player: AVAudioPlayer?
    @ObservationIgnored private var timer: Timer?

    var currentTime: TimeInterval { player?.currentTime ?? 0 }

    func open(_ p: AudioPassage) {
        stop()
        try? AVAudioSession.sharedInstance().setCategory(.playback, mode: .spokenAudio)
        try? AVAudioSession.sharedInstance().setActive(true)
        player = try? AVAudioPlayer(contentsOf: p.url)
        player?.prepareToPlay()
        passage = p
        play()
    }

    func play() {
        guard let player else { return }
        player.play()
        isPlaying = true
        timer?.invalidate()
        timer = Timer.scheduledTimer(withTimeInterval: 0.05, repeats: true) { [weak self] _ in
            Task { @MainActor in self?.tick() }
        }
    }

    func pause() {
        player?.pause()
        isPlaying = false
        timer?.invalidate()
        tick()
    }

    func toggle() { isPlaying ? pause() : play() }

    func stop() {
        player?.stop()
        player = nil
        timer?.invalidate()
        passage = nil
        isPlaying = false
        current = nil
        progress = 0
    }

    /// Start from a word, when the passage has timings for it.
    @discardableResult
    func seek(ref: String, word: Int) -> Bool {
        guard let t = passage?.timings.first(where: { $0.ref == ref && $0.word == word }) else { return false }
        seek(to: t.t)
        return true
    }

    func seek(to t: TimeInterval) {
        player?.currentTime = max(0, t)
        tick()
    }

    private func tick() {
        guard let player, let p = passage else { return }
        if !player.isPlaying, isPlaying {
            // Reached the end.
            isPlaying = false
            timer?.invalidate()
        }
        progress = player.duration > 0 ? player.currentTime / player.duration : 0
        let now = player.currentTime
        current = p.timings.last(where: { $0.t <= now }).map { ($0.ref, $0.word) }
    }
}
