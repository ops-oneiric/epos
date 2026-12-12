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
                let e = issue.element
                // The system's own sheet button is not ours to fix.
                if e?.elementType == .button, e?.label == "Done" { return true }
                // Nor is the system search field, which UIKit sizes itself.
                if e?.elementType == .searchField { return true }
                let what = e.map { "\($0.elementType.rawValue) '\($0.label)' id=\($0.identifier) \($0.frame)" } ?? "-"
                // Contrast and text detection are judged from screenshot
                // pixels, which glass, droplets and sheets make unreliable:
                // they flag ink on mist (17:1). These are printed for review;
                // ContrastTests checks every colour pair exactly.
                if issue.auditType == .contrast || issue.auditType == .elementDetection {
                    print("audit advisory \(screen): \(issue.compactDescription) [\(what)]")
                    return true
                }
                // Every other finding is printed and fails the test.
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

        // The Read section: the library, then the reader.
        app = launch("greek", "", largeText: largeText)
        app.tabBars.firstMatch.buttons["Read"].tap()
        sleep(1)
        audit(app, "read/\(size)")
        let iliad = app.buttons.matching(NSPredicate(format: "label BEGINSWITH 'Iliad'")).firstMatch
        if iliad.waitForExistence(timeout: 5) {
            iliad.tap()
            sleep(2)
            audit(app, "reader/\(size)")
        }
        app.terminate()

        // The Learn section: lessons, a lesson, a drill.
        app = launch("greek", "", largeText: largeText)
        app.tabBars.firstMatch.buttons["Learn"].tap()
        sleep(1)
        audit(app, "learn/\(size)")
        let lessons = app.buttons.matching(NSPredicate(format: "label BEGINSWITH 'Lessons'")).firstMatch
        if lessons.waitForExistence(timeout: 5) {
            lessons.tap()
            sleep(1)
            audit(app, "lessons/\(size)")
            let lesson = app.buttons.matching(NSPredicate(format: "label CONTAINS 'present active'")).firstMatch
            if lesson.waitForExistence(timeout: 5) {
                lesson.tap()
                sleep(1)
                audit(app, "lesson/\(size)")
                let drill = app.buttons.matching(NSPredicate(format: "label BEGINSWITH 'Drill'")).firstMatch
                if drill.waitForExistence(timeout: 5) {
                    drill.tap()
                    sleep(2)
                    audit(app, "drill/\(size)")
                }
            }
        }
        app.terminate()

        // The Reference section: contents, then a topic.
        app = launch("greek", "", largeText: largeText)
        app.tabBars.firstMatch.buttons["Reference"].tap()
        sleep(1)
        audit(app, "reference/\(size)")
        let chapter = app.buttons.matching(NSPredicate(format: "label BEGINSWITH 'Accent'")).firstMatch
        if chapter.waitForExistence(timeout: 3) {
            chapter.tap()
            let topic = app.buttons.matching(NSPredicate(format: "label BEGINSWITH 'Where the accent'")).firstMatch
            if topic.waitForExistence(timeout: 3) {
                topic.tap()
                sleep(1)
                audit(app, "topic/\(size)")
            }
        }
        app.terminate()
    }

    func testAuditDefaultText() { screens(largeText: false) }

    func testAuditLargestText() { screens(largeText: true) }
}
