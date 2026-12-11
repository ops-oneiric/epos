import SwiftUI

/// Measures fluent mode on this device (PLAN §13.2, exit criterion: Tier 3
/// rejects fewer than 15% of rewrites). It translates the bundled
/// development sentences, polishes each one and validates it, then reports the
/// rejection rate, the time taken and every rejection with its reason. The
/// report can be shared as text.
struct PolishEvalView: View {
    struct Row: Identifiable {
        let id: Int
        let greek: String
        let result: PolishResult?
        let error: String?
    }

    @State private var rows: [Row] = []
    @State private var total = 0
    @State private var running = false
    @State private var task: Task<Void, Never>?

    private static func sentences() -> [String] {
        guard let url = Bundle.main.url(forResource: "sentences", withExtension: "txt", subdirectory: "Grammar/polish"),
              let text = try? String(contentsOf: url, encoding: .utf8)
        else { return [] }
        return text.split(separator: "\n").map(String.init).filter { !$0.hasPrefix("#") && !$0.isEmpty }
    }

    private var done: [PolishResult] { rows.compactMap(\.result) }
    private var rejected: Int { done.filter { !$0.accepted }.count }
    private var rate: Double { done.isEmpty ? 0 : Double(rejected) / Double(done.count) }

    var body: some View {
        List {
            Section {
                if let reason = Polisher.unavailableReason {
                    Text(reason).foregroundStyle(Theme.quiet)
                } else if !Engine.shared.canTranslate {
                    Text("Greek → English models are not bundled.").foregroundStyle(Theme.quiet)
                } else {
                    Button(running ? "Stop" : (rows.isEmpty ? "Run \(Self.sentences().count) sentences" : "Run again")) {
                        running ? stop() : start()
                    }
                }
                if !rows.isEmpty {
                    LabeledContent("Progress", value: "\(rows.count) of \(total)")
                    LabeledContent("Rejected", value: String(format: "%d (%.1f%%)", rejected, rate * 100))
                        .foregroundStyle(rate < 0.15 ? Theme.ink : Theme.error)
                    if !done.isEmpty {
                        LabeledContent("Median time", value: String(format: "%.0f ms", median(done.map(\.ms))))
                    }
                    ShareLink(item: report()) { Label("Share report", systemImage: "square.and.arrow.up") }
                }
            } footer: {
                Text("The target is fewer than 15% rejected. Rejected rewrites fall back to the literal translation.")
            }
            if !rows.isEmpty {
                Section("Sentences") {
                    ForEach(rows.reversed()) { r in row(r) }
                }
            }
        }
        .navigationTitle("Fluent mode check")
        .onDisappear { stop() }
    }

    private func row(_ r: Row) -> some View {
        VStack(alignment: .leading, spacing: 4) {
            Text(r.greek).font(Theme.greek(16))
            if let p = r.result {
                Text(p.polished).font(.callout)
                if !p.accepted {
                    Text("Literal: \(p.literal)").font(.caption).foregroundStyle(Theme.quiet)
                    ForEach(p.failures, id: \.self) { f in
                        Text("✗ \(f.check): \(f.detail)").font(.caption).foregroundStyle(Theme.error)
                    }
                }
            } else if let e = r.error {
                Text(e).font(.caption).foregroundStyle(Theme.error)
            }
        }
    }

    private func start() {
        let sentences = Self.sentences()
        rows = []
        total = sentences.count
        running = true
        task = Task {
            for (i, g) in sentences.enumerated() {
                if Task.isCancelled { break }
                do {
                    guard let s = try await Engine.shared.translate(g).sentences.first else { continue }
                    let p = try await Polisher.polish(s)
                    rows.append(Row(id: i, greek: g, result: p, error: nil))
                } catch {
                    rows.append(Row(id: i, greek: g, result: nil, error: error.localizedDescription))
                }
            }
            running = false
        }
    }

    private func stop() {
        task?.cancel()
        running = false
    }

    private func median(_ v: [Double]) -> Double {
        let s = v.sorted()
        return s.isEmpty ? 0 : s[s.count / 2]
    }

    private func report() -> String {
        var out = [String(format: "Epos fluent mode check: %d sentences, %d rejected (%.1f%%), median %.0f ms",
                          done.count, rejected, rate * 100, median(done.map(\.ms)))]
        for r in rows {
            guard let p = r.result else { out.append("! \(r.greek)\t\(r.error ?? "")"); continue }
            let mark = p.accepted ? "✓" : "✗"
            let why = p.failures.map { "\($0.check): \($0.detail)" }.joined(separator: "; ")
            out.append("\(mark) \(r.greek)\t\(p.literal)\t\(p.polished)\t\(why)")
        }
        return out.joined(separator: "\n")
    }
}
