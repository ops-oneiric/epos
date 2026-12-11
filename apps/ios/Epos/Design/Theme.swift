import SwiftUI
import UIKit

/// Design tokens from PLAN §4.3 ("Liquid Whitespace").
enum Theme {
    static let canvas = dynamic(light: 0xFFFFFF, dark: 0x0B0B0D)
    static let ink = dynamic(light: 0x111114, dark: 0xF2F2F5)
    static let quiet = dynamic(light: 0x6B6E78, dark: 0x9A9DA8)
    static let mist = dynamic(light: 0xF3F4F7, dark: 0x1C1C21)
    static let mistShade = dynamic(light: 0xE6E8EE, dark: 0x26262D)
    static let aetherStart = Color(hex: 0x7FA7FF)
    static let aetherEnd = Color(hex: 0xB8A2FF)
    static let aether = LinearGradient(colors: [aetherStart, aetherEnd], startPoint: .leading, endPoint: .trailing)
    static let error = dynamic(light: 0xC2410C, dark: 0xFB923C)

    /// Morpheme tints: stem, middle (theme vowel, augment, suffix), ending.
    static let morphStem = dynamic(light: 0xDCE6FF, dark: 0x27324D)
    static let morphAffix = dynamic(light: 0xEDE4FF, dark: 0x352B4D)
    static let morphEnding = dynamic(light: 0xDDF3EC, dark: 0x1F3A33)

    static let spring = Animation.spring(response: 0.45, dampingFraction: 0.72)

    static func greek(_ size: CGFloat) -> Font { .system(size: size, weight: .regular, design: .serif) }

    private static func dynamic(light: UInt32, dark: UInt32) -> Color {
        Color(uiColor: UIColor { $0.userInterfaceStyle == .dark ? UIColor(hex: dark) : UIColor(hex: light) })
    }
}

extension UIColor {
    convenience init(hex: UInt32) {
        self.init(red: CGFloat((hex >> 16) & 0xFF) / 255, green: CGFloat((hex >> 8) & 0xFF) / 255,
                  blue: CGFloat(hex & 0xFF) / 255, alpha: 1)
    }
}

extension Color {
    init(hex: UInt32) { self.init(uiColor: UIColor(hex: hex)) }
}
