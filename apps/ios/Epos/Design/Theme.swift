import SwiftUI
import UIKit

/// Design tokens from PLAN §4.3 ("Liquid Whitespace").
enum Theme {
    static let canvas = dynamic(light: 0xFFFFFF, dark: 0x0B0B0D)
    static let ink = dynamic(light: 0x111114, dark: 0xF2F2F5)
    // Secondary text keeps ≥ 4.5:1 on the bubble's shaded rim (WCAG AA);
    // with Increase Contrast it darkens further.
    static let quiet = dynamic(light: 0x5F626C, dark: 0x9A9DA8, lightHigh: 0x3E4049, darkHigh: 0xC4C6CE)
    static let mist = dynamic(light: 0xF3F4F7, dark: 0x1C1C21)
    static let mistShade = dynamic(light: 0xE6E8EE, dark: 0x26262D)
    static let aetherStart = Color(hex: 0x7FA7FF)
    static let aetherEnd = Color(hex: 0xB8A2FF)
    static let aether = LinearGradient(colors: [aetherStart, aetherEnd], startPoint: .leading, endPoint: .trailing)
    static let error = dynamic(light: 0xC2410C, dark: 0xFB923C, lightHigh: 0x9A3412, darkHigh: 0xFDBA74)
    /// The aether violet dark enough for text and thin marks (≥ 4.5:1 on the
    /// canvas; aetherEnd itself is 2.2:1 on white, so it stays decorative).
    static let accentInk = dynamic(light: 0x6D4FD6, dark: 0xB8A2FF, lightHigh: 0x5B3CC4, darkHigh: 0xCDBEFF)
    /// Non-error findings in Check my Greek.
    static let warning = accentInk

    /// Morpheme tints: stem, middle (theme vowel, augment, suffix), ending.
    static let morphStem = dynamic(light: 0xDCE6FF, dark: 0x27324D)
    static let morphAffix = dynamic(light: 0xEDE4FF, dark: 0x352B4D)
    static let morphEnding = dynamic(light: 0xDDF3EC, dark: 0x1F3A33)

    static let spring = Animation.spring(response: 0.45, dampingFraction: 0.72)

    /// Greek text: Gentium Plus (SIL OFL 1.1, bundled unmodified), scaling
    /// with Dynamic Type from its size at the default text size.
    static func greek(_ size: CGFloat) -> Font {
        .custom("GentiumPlus", size: size, relativeTo: size >= 26 ? .title : size >= 19 ? .title3 : .body)
    }

    /// Large light English text (the translation and the English input).
    static let englishLarge = Font.system(.title2, weight: .light)
    static let englishBody = Font.system(.body, weight: .light)

    private static func dynamic(light: UInt32, dark: UInt32, lightHigh: UInt32? = nil, darkHigh: UInt32? = nil) -> Color {
        Color(uiColor: UIColor { t in
            let high = t.accessibilityContrast == .high
            if t.userInterfaceStyle == .dark { return UIColor(hex: high ? darkHigh ?? dark : dark) }
            return UIColor(hex: high ? lightHigh ?? light : light)
        })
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
