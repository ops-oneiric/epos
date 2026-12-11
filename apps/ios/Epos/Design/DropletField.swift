import QuartzCore
import SwiftUI

/// A liquid shape: a rounded rectangle (a circle when square and fully round).
struct Blob: Equatable {
    var center: CGPoint
    var size: CGSize
    var radius: CGFloat

    static func circle(_ c: CGPoint, _ r: CGFloat) -> Blob {
        Blob(center: c, size: CGSize(width: 2 * r, height: 2 * r), radius: r)
    }

    init(center: CGPoint, size: CGSize, radius: CGFloat) {
        self.center = center
        self.size = size
        self.radius = radius
    }

    init(rect: CGRect, radius: CGFloat) {
        self.init(center: CGPoint(x: rect.midX, y: rect.midY), size: rect.size, radius: radius)
    }

    fileprivate var vector: [CGFloat] { [center.x, center.y, size.width, size.height, radius] }

    fileprivate init(_ v: [CGFloat]) {
        self.init(center: CGPoint(x: v[0], y: v[1]), size: CGSize(width: v[2], height: v[3]), radius: v[4])
    }
}

/// Blobs that follow their targets on a spring (response 0.45 s, damping
/// 0.72; PLAN §4.3). The display link runs only while something moves, so
/// the shader is idle at rest (§4.5). With Reduce Motion, blobs jump.
@Observable
final class DropletField {
    private(set) var blobs: [String: Blob] = [:]
    @ObservationIgnored private var targets: [String: Blob] = [:]
    @ObservationIgnored private var velocity: [String: [CGFloat]] = [:]
    @ObservationIgnored private var leaving: Set<String> = []
    @ObservationIgnored private var link: CADisplayLink?
    @ObservationIgnored private var last: CFTimeInterval = 0
    @ObservationIgnored var reduceMotion = false

    private let stiffness: CGFloat = pow(2 * .pi / 0.45, 2)
    private var damping: CGFloat { 2 * 0.72 * (2 * .pi / 0.45) }

    /// Move (or create) a blob. A new blob grows out of `from`, so the
    /// output droplet divides from the input like a cell.
    func set(_ id: String, _ target: Blob, from: Blob? = nil) {
        leaving.remove(id)
        if blobs[id] == nil {
            blobs[id] = (reduceMotion ? nil : from) ?? target
            velocity[id] = [0, 0, 0, 0, 0]
        }
        guard targets[id] != target else { return }
        targets[id] = target
        if reduceMotion { blobs[id] = target } else { start() }
    }

    /// Shrink a blob into `into` and remove it.
    func remove(_ id: String, into: Blob? = nil) {
        guard blobs[id] != nil else { return }
        if reduceMotion || into == nil {
            blobs[id] = nil
            targets[id] = nil
            return
        }
        leaving.insert(id)
        targets[id] = into
        start()
    }

    func removeAll() {
        blobs = [:]
        targets = [:]
        velocity = [:]
        leaving = []
    }

    /// Shader arguments: 5 floats per blob (centre, half size, radius).
    var shaderData: [Float] {
        // Never empty: a tiny blob far off-screen stands in.
        if blobs.isEmpty { return [-1000, -1000, 0.5, 0.5, 0] }
        return blobs.keys.sorted().flatMap { key -> [Float] in
            let b = blobs[key]!
            return [Float(b.center.x), Float(b.center.y), Float(b.size.width / 2), Float(b.size.height / 2), Float(b.radius)]
        }
    }

    private func start() {
        guard link == nil else { return }
        last = CACurrentMediaTime()
        let l = CADisplayLink(target: Proxy(self), selector: #selector(Proxy.tick(_:)))
        l.preferredFrameRateRange = CAFrameRateRange(minimum: 60, maximum: 120, preferred: 120)
        l.add(to: .main, forMode: .common)
        link = l
    }

    fileprivate func step() {
        let now = CACurrentMediaTime()
        var dt = min(now - last, 1.0 / 30)
        last = now
        var next = blobs
        var moving = false
        while dt > 0 {
            let h = min(dt, 1.0 / 240)
            dt -= h
            for (id, target) in targets {
                guard let b = next[id] else { continue }
                var x = b.vector
                let t = target.vector
                var v = velocity[id] ?? [0, 0, 0, 0, 0]
                for i in 0..<5 {
                    v[i] += (-stiffness * (x[i] - t[i]) - damping * v[i]) * h
                    x[i] += v[i] * h
                }
                velocity[id] = v
                next[id] = Blob(x)
            }
        }
        for (id, target) in targets {
            guard let b = next[id] else { continue }
            let x = b.vector, t = target.vector, v = velocity[id] ?? []
            let settled = zip(x, t).allSatisfy { abs($0.0 - $0.1) < 0.3 } && v.allSatisfy { abs($0) < 2 }
            if settled {
                if leaving.contains(id) {
                    next[id] = nil
                    targets[id] = nil
                    leaving.remove(id)
                } else {
                    next[id] = target
                }
            } else {
                moving = true
            }
        }
        blobs = next
        if !moving {
            link?.invalidate()
            link = nil
        }
    }

    /// Breaks the retain cycle between the display link and the field.
    private final class Proxy: NSObject {
        weak var field: DropletField?
        init(_ f: DropletField) { field = f }
        @objc func tick(_ link: CADisplayLink) {
            if let field { field.step() } else { link.invalidate() }
        }
    }
}

/// Renders a field's blobs with the Metal droplet shader.
struct DropletCanvas: View {
    var field: DropletField
    var merge: CGFloat = 36
    @Environment(\.colorScheme) private var scheme

    var body: some View {
        let data = field.shaderData
        Rectangle()
            .fill(Color.clear)
            .contentShape(Rectangle())
            .overlay {
                Rectangle()
                    .fill(Color.white)
                    .colorEffect(
                        ShaderLibrary.droplets(
                            .floatArray(data),
                            .color(Theme.mist),
                            .color(Theme.mistShade),
                            .color(Color.black.opacity(scheme == .dark ? 0.35 : 0.07)),
                            .float(merge)
                        )
                    )
            }
            .allowsHitTesting(false)
            .accessibilityHidden(true)
    }
}
