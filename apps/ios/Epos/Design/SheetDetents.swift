import SwiftUI

/// Detents for the app's half-height sheets. UI tests and screenshots
/// (`-demoMode`) open them full height: a medium-detent sheet is drawn
/// scaled, which the accessibility audit reads as clipped text.
enum SheetDetents {
    static let standard: Set<PresentationDetent> =
        ProcessInfo.processInfo.arguments.contains("-demoMode") ? [.large] : [.medium, .large]
}
