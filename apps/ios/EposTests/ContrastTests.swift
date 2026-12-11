import SwiftUI
import UIKit
import XCTest
@testable import Epos

/// WCAG 2 contrast of every text colour on every surface it is drawn on,
/// in light and dark, with and without Increase Contrast. AA asks 4.5:1 for
/// body text.
final class ContrastTests: XCTestCase {
    private let traits: [(String, UITraitCollection)] = [
        ("light", UITraitCollection(traitsFrom: [.init(userInterfaceStyle: .light), .init(accessibilityContrast: .normal)])),
        ("dark", UITraitCollection(traitsFrom: [.init(userInterfaceStyle: .dark), .init(accessibilityContrast: .normal)])),
        ("light high", UITraitCollection(traitsFrom: [.init(userInterfaceStyle: .light), .init(accessibilityContrast: .high)])),
        ("dark high", UITraitCollection(traitsFrom: [.init(userInterfaceStyle: .dark), .init(accessibilityContrast: .high)])),
    ]

    /// Text colour, then the surfaces it appears on.
    private let pairs: [(String, Color, [(String, Color)])] = [
        ("ink", Theme.ink, [("canvas", Theme.canvas), ("mist", Theme.mist), ("mistShade", Theme.mistShade),
                            ("morphStem", Theme.morphStem), ("morphAffix", Theme.morphAffix), ("morphEnding", Theme.morphEnding)]),
        ("quiet", Theme.quiet, [("canvas", Theme.canvas), ("mist", Theme.mist), ("mistShade", Theme.mistShade)]),
        ("accentInk", Theme.accentInk, [("canvas", Theme.canvas), ("mist", Theme.mist)]),
        ("error", Theme.error, [("canvas", Theme.canvas), ("mist", Theme.mist)]),
    ]

    func testTextColoursMeetAA() {
        for (mode, t) in traits {
            for (name, fg, surfaces) in pairs {
                for (surface, bg) in surfaces {
                    let r = ratio(UIColor(fg).resolvedColor(with: t), UIColor(bg).resolvedColor(with: t))
                    XCTAssertGreaterThanOrEqual(r, 4.5, "\(name) on \(surface), \(mode): \(String(format: "%.2f", r)):1")
                }
            }
        }
    }

    private func ratio(_ a: UIColor, _ b: UIColor) -> Double {
        let (la, lb) = (luminance(a), luminance(b))
        return (max(la, lb) + 0.05) / (min(la, lb) + 0.05)
    }

    private func luminance(_ c: UIColor) -> Double {
        var r: CGFloat = 0, g: CGFloat = 0, b: CGFloat = 0, a: CGFloat = 0
        c.getRed(&r, green: &g, blue: &b, alpha: &a)
        func lin(_ v: CGFloat) -> Double {
            let v = Double(v)
            return v <= 0.03928 ? v / 12.92 : pow((v + 0.055) / 1.055, 2.4)
        }
        return 0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b)
    }
}
