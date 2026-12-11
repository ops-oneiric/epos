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

/// How a blob follows its target. Lower damping wobbles more.
struct LiquidSpring {
    var response: CGFloat
    var damping: CGFloat

    /// The default: bubbly, a visible overshoot and a wobble back.
    static let jelly = LiquidSpring(response: 0.55, damping: 0.5)
    /// Layout changes (the input growing line by line).
    static let swell = LiquidSpring(response: 0.6, damping: 0.42)
    /// The output droplet landing after a drip.
    static let drop = LiquidSpring(response: 0.68, damping: 0.52)
    /// Small bubbles.
    static let fizz = LiquidSpring(response: 0.32, damping: 0.55)

    fileprivate var stiffness: CGFloat { pow(2 * .pi / response, 2) }
    fileprivate var friction: CGFloat { 2 * damping * (2 * .pi / response) }
}

/// Blobs that follow their targets on springs, wobble, glow and fizz.
///
/// Everything is driven by one display link that runs only while something
/// moves, glows, or for a few seconds after the last touch, so the shader is
/// idle at rest (PLAN §4.5): the shapes then freeze in an organic pose. With
/// Reduce Motion, blobs jump and neither wobble nor fizz.
@Observable
final class DropletField {
    /// Shader arguments: 8 floats per blob (see Droplets.metal).
    private(set) var data: [Float] = DropletField.empty
    /// Seconds of animated time, for the shader's travelling waves.
    private(set) var time: Float = 0

    @ObservationIgnored var reduceMotion = false
    @ObservationIgnored private var states: [String: BlobState] = [:]
    @ObservationIgnored private var link: CADisplayLink?
    @ObservationIgnored private var last: CFTimeInterval = 0
    @ObservationIgnored private var lastActivity: CFTimeInterval = 0
    @ObservationIgnored private var bubbleCount = 0

    private static let empty: [Float] = [-1000, -1000, 0.5, 0.5, 0, 0, 0, 0]
    /// Wobble at rest, and per unit of energy (points of outline warp).
    private let restWobble: CGFloat = 1.5
    private let energyWobble: CGFloat = 6
    /// Seconds the surface keeps breathing after the last change.
    private let ambientHold: CFTimeInterval = 3

    private struct BlobState {
        var x: [CGFloat]
        var v: [CGFloat] = [0, 0, 0, 0, 0]
        var target: Blob
        var spring: LiquidSpring
        var glow: CGFloat = 0
        var energy: CGFloat = 0
        var seed: Float
        var leaving = false
        /// A drip: the next target, applied when the first phase lands.
        var next: (Blob, LiquidSpring, CFTimeInterval)?
    }

    func has(_ id: String) -> Bool { states[id].map { !$0.leaving } ?? false }

    func ids(withPrefix p: String) -> [String] { states.keys.filter { $0.hasPrefix(p) } }

    /// Move (or create) a blob. A new blob grows out of `from`.
    func set(_ id: String, _ target: Blob, from: Blob? = nil, spring: LiquidSpring = .jelly) {
        if var s = states[id] {
            if s.next != nil {
                // Mid-drip: the drip lands on the newest target.
                s.next?.0 = target
                states[id] = s
                return
            }
            guard s.target != target || s.leaving else { return }
            s.target = target
            s.spring = spring
            s.leaving = false
            if reduceMotion { s.x = target.vector; s.v = [0, 0, 0, 0, 0] }
            states[id] = s
        } else {
            let start = (reduceMotion ? nil : from) ?? target
            states[id] = BlobState(x: start.vector, target: target, spring: spring, seed: Float.random(in: 0...6.28))
        }
        touch()
    }

    /// Shrink a blob into `into` and remove it.
    func remove(_ id: String, into: Blob? = nil, spring: LiquidSpring = .jelly) {
        guard var s = states[id], !s.leaving else { return }
        guard let into, !reduceMotion else {
            states[id] = nil
            touch()
            return
        }
        s.target = into
        s.spring = spring
        s.leaving = true
        s.next = nil
        states[id] = s
        touch()
    }

    func removeAll() {
        states = [:]
        publish()
    }

    /// A drip: the blob forms as a hanging drop under `from`, stretches to
    /// `via`, then falls and spreads into `to`, wobbling as it lands.
    func drip(_ id: String, from: Blob, via: Blob, to: Blob) {
        guard !reduceMotion else { return set(id, to) }
        var s = BlobState(x: from.vector, target: via, spring: .fizz, seed: Float.random(in: 0...6.28))
        s.energy = 1
        s.glow = 0.6
        s.next = (to, .drop, CACurrentMediaTime() + 0.2)
        states[id] = s
        // Two droplets follow the drop down and merge into it.
        for (i, dx) in [CGFloat(-14), 16].enumerated() {
            let fid = "\(id).trail\(i)"
            let start = Blob.circle(CGPoint(x: from.center.x + dx, y: from.center.y), 4)
            var t = BlobState(x: start.vector, target: Blob.circle(CGPoint(x: via.center.x + dx * 0.6, y: via.center.y - 4), 9),
                              spring: .fizz, seed: Float.random(in: 0...6.28))
            t.next = (Blob.circle(CGPoint(x: to.center.x + dx * 2, y: to.center.y - to.size.height * 0.3), 2),
                      .jelly, CACurrentMediaTime() + 0.28 + 0.06 * Double(i))
            t.leaving = true
            states[fid] = t
        }
        touch()
    }

    /// Excite a blob: it swells for a moment, glows and wobbles.
    func pulse(_ id: String, grow: CGFloat = 1, glow: CGFloat = 0.35, energy: CGFloat = 0.5) {
        guard var s = states[id], !reduceMotion else { return }
        s.v[2] += 150 * grow
        s.v[3] += 110 * grow
        s.glow = min(1, s.glow + glow)
        s.energy = min(1.4, s.energy + energy)
        states[id] = s
        touch()
    }

    /// Let a small bubble out of a blob's edge; it drifts off and is drawn
    /// back in.
    func bubble(from id: String) {
        guard let p = states[id], !reduceMotion, ids(withPrefix: "z.").count < 5 else { return }
        let b = Blob(p.x)
        let top = Bool.random()
        let x = b.center.x + CGFloat.random(in: -0.4...0.4) * b.size.width
        let edgeY = b.center.y + (top ? -1 : 1) * (b.size.height / 2 - 4)
        let out = CGFloat.random(in: 18...34) * (top ? -1 : 1)
        bubbleCount += 1
        let bid = "z.\(bubbleCount)"
        set(bid, Blob.circle(CGPoint(x: x + CGFloat.random(in: -10...10), y: edgeY + out), CGFloat.random(in: 6...11)),
            from: Blob.circle(CGPoint(x: x, y: edgeY), 3), spring: .fizz)
        DispatchQueue.main.asyncAfter(deadline: .now() + .milliseconds(Int.random(in: 380...620))) { [weak self] in
            self?.remove(bid, into: Blob.circle(CGPoint(x: x, y: edgeY - (top ? -6 : 6)), 2), spring: .fizz)
        }
    }

    // MARK: Simulation

    private func touch() {
        lastActivity = CACurrentMediaTime()
        publish()
        guard link == nil, !reduceMotion else { return }
        last = CACurrentMediaTime()
        let l = CADisplayLink(target: Proxy(self), selector: #selector(Proxy.tick(_:)))
        l.preferredFrameRateRange = CAFrameRateRange(minimum: 60, maximum: 120, preferred: 120)
        l.add(to: .main, forMode: .common)
        link = l
    }

    fileprivate func step() {
        let now = CACurrentMediaTime()
        let frame = min(now - last, 1.0 / 30)
        last = now
        time += Float(frame)
        var moving = false
        for id in Array(states.keys) {
            guard var s = states[id] else { continue }
            if let nx = s.next, now >= nx.2 {
                s.target = nx.0
                s.spring = nx.1
                s.next = nil
                s.energy = min(1.4, s.energy + 0.6)
            }
            let t = s.target.vector
            let k = s.spring.stiffness, c = s.spring.friction
            var dt = frame
            while dt > 0 {
                let h = min(dt, 1.0 / 240)
                dt -= h
                for i in 0..<5 {
                    s.v[i] += (-k * (s.x[i] - t[i]) - c * s.v[i]) * h
                    s.x[i] += s.v[i] * h
                }
            }
            s.glow *= CGFloat(exp(-frame / 0.9))
            s.energy *= CGFloat(exp(-frame / 1.3))
            let settled = s.next == nil
                && zip(s.x, t).allSatisfy { abs($0.0 - $0.1) < 0.3 }
                && s.v.allSatisfy { abs($0) < 2 }
            if settled {
                if s.leaving {
                    states[id] = nil
                    continue
                }
                s.x = t
                s.v = [0, 0, 0, 0, 0]
            } else {
                moving = true
            }
            if s.glow > 0.01 || s.energy > 0.03 { moving = true }
            states[id] = s
        }
        publish()
        if !moving && now - lastActivity > ambientHold {
            link?.invalidate()
            link = nil
        }
    }

    private func publish() {
        guard !states.isEmpty else {
            data = DropletField.empty
            return
        }
        var out: [Float] = []
        out.reserveCapacity(states.count * 8)
        for key in states.keys.sorted() {
            let s = states[key]!
            var hw = s.x[2] / 2, hh = s.x[3] / 2
            // Squash and stretch along the direction of travel.
            let vx = s.v[0], vy = s.v[1]
            let speed = max(hypot(vx, vy), 1)
            let e = min(speed / 1700, 0.32)
            let fx = abs(vx) / speed, fy = abs(vy) / speed
            hw *= 1 + e * (fx - 0.6 * fy)
            hh *= 1 + e * (fy - 0.6 * fx)
            // Small bubbles stay round; big ones breathe.
            let scale = min(1, min(hw, hh) / 22)
            let wobble = reduceMotion ? 0 : (restWobble + energyWobble * s.energy) * scale
            out += [Float(s.x[0]), Float(s.x[1]), Float(max(hw, 0.5)), Float(max(hh, 0.5)), Float(max(s.x[4], 0)),
                    Float(wobble), Float(reduceMotion ? 0 : s.glow), s.seed]
        }
        data = out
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

/// Renders a field's blobs with the Metal liquid-glass shader.
struct DropletCanvas: View {
    var field: DropletField
    var merge: CGFloat = 40
    @Environment(\.colorScheme) private var scheme

    var body: some View {
        let data = field.data
        let time = field.time
        GeometryReader { geo in
            Rectangle()
                .fill(Color.white)
                .colorEffect(
                    ShaderLibrary.droplets(
                        .floatArray(data),
                        .color(Theme.mist),
                        .color(Theme.mistShade),
                        .color(Theme.aetherStart),
                        .color(Theme.aetherEnd),
                        .color(Color.black.opacity(scheme == .dark ? 0.35 : 0.075)),
                        .float(merge),
                        .float(time),
                        .float(geo.size.width)
                    )
                )
        }
        .allowsHitTesting(false)
        .accessibilityHidden(true)
    }
}

extension Animation {
    /// Text that rides on the liquid: bouncier than the system spring.
    static let jelly = Animation.spring(response: 0.62, dampingFraction: 0.55)
}

/// Text appearing out of a droplet: from blurred and small to sharp, with
/// a bounce.
struct LiquidReveal: ViewModifier {
    let active: Bool

    func body(content: Content) -> some View {
        content
            .opacity(active ? 0 : 1)
            .blur(radius: active ? 16 : 0)
            .scaleEffect(active ? 0.82 : 1, anchor: .top)
            .offset(y: active ? -26 : 0)
    }
}

extension AnyTransition {
    static var liquid: AnyTransition {
        .modifier(active: LiquidReveal(active: true), identity: LiquidReveal(active: false))
    }
}
