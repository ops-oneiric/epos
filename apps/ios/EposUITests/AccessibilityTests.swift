import XCTest

/// Xcode's accessibility audit (contrast, element descriptions, hit
/// regions, Dynamic Type, clipped text, traits) on each main screen, at the
/// default text size and at the largest accessibility size.
final class AccessibilityTests: XCTestCase {
    override func setUp() {
        continueAfterFailure = true
    }

    private func launch(_ mode: String, _ text: String, largeText: Bool) -> XCUIApplication {
        let app = XCUIApplication()
        app.launchArguments = ["-demoMode", mode, "-demoText", text]
        if largeText {
            app.launchArguments += ["-UIPreferredContentSizeCategoryName", "UICTContentSizeCategoryAccessibilityXXXL"]
        }
        app.launch()
        return app
    }

    private func audit(_ app: XCUIApplication, _ screen: String) {
        do {
            try app.performAccessibilityAudit { issue in
                // Every finding is printed and fails the test (none ignored).
                let e = issue.element
                let what = e.map { "\($0.elementType.rawValue) '\($0.label)' id=\($0.identifier) \($0.frame)" } ?? "-"
                print("audit \(screen): \(issue.compactDescription) [\(what)] \(issue.detailedDescription)")
                return false
            }
        } catch {
            XCTFail("audit \(screen): \(error)")
        }
    }

    private func screens(largeText: Bool) {
        let size = largeText ? "xxxl" : "default"
        var app = launch("english", "", largeText: largeText)
        sleep(1)
        audit(app, "empty/\(size)")
        app.terminate()

        app = launch("english", "The soldiers were not willing to flee.", largeText: largeText)
        sleep(3)
        audit(app, "compose/\(size)")
        if app.buttons["explain"].waitForExistence(timeout: 5) {
            app.buttons["explain"].tap()
            sleep(2)
            audit(app, "explain/\(size)")
            app.buttons["Done"].tap()
        }
        let word = app.buttons["στρατιῶται"]
        if word.waitForExistence(timeout: 5) {
            word.tap()
            sleep(3)
            audit(app, "inspector/\(size)")
        }
        app.terminate()

        app = launch("check", "οἱ παῖδες ἔλυσεν τοὺς ἵππους.", largeText: largeText)
        sleep(3)
        audit(app, "check/\(size)")
        if largeText {
            let shot = XCTAttachment(screenshot: app.screenshot())
            shot.name = "check-xxxl"
            shot.lifetime = .keepAlways
            add(shot)
            if let dir = ProcessInfo.processInfo.environment["SCREENSHOT_DIR"] {
                try? app.screenshot().pngRepresentation.write(
                    to: URL(fileURLWithPath: dir).appendingPathComponent("7-check-xxxl.png"))
            }
        }
        app.terminate()
    }

    func testAuditDefaultText() { screens(largeText: false) }

    func testAuditLargestText() { screens(largeText: true) }
}
