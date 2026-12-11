import XCTest

/// Drives the app through its main screens and saves screenshots: as test
/// attachments, and as PNGs in $SCREENSHOT_DIR when it is set (CI passes
/// TEST_RUNNER_SCREENSHOT_DIR).
final class ScreenshotTests: XCTestCase {
    override func setUp() {
        continueAfterFailure = true
    }

    private func launch(_ mode: String, _ text: String) -> XCUIApplication {
        let app = XCUIApplication()
        app.launchArguments = ["-demoMode", mode, "-demoText", text]
        app.launch()
        return app
    }

    private func shot(_ app: XCUIApplication, _ name: String) {
        let image = app.screenshot()
        let a = XCTAttachment(screenshot: image)
        a.name = name
        a.lifetime = .keepAlways
        add(a)
        if let dir = ProcessInfo.processInfo.environment["SCREENSHOT_DIR"] {
            let url = URL(fileURLWithPath: dir).appendingPathComponent("\(name).png")
            try? FileManager.default.createDirectory(at: url.deletingLastPathComponent(), withIntermediateDirectories: true)
            try? image.pngRepresentation.write(to: url)
        }
    }

    func testScreens() {
        var app = launch("english", "")
        sleep(1)
        shot(app, "1-empty")

        app.terminate()
        app = launch("english", "The soldiers were not willing to flee.")
        sleep(3)
        shot(app, "2-compose")

        if app.buttons["explain"].waitForExistence(timeout: 5) {
            app.buttons["explain"].tap()
            sleep(2)
            shot(app, "3-explain")
            app.buttons["Done"].tap()
        }

        let word = app.buttons["στρατιῶται"]
        if word.waitForExistence(timeout: 5) {
            word.tap()
            sleep(3)
            shot(app, "4-inspector")
        }

        app.terminate()
        app = launch("check", "οἱ παῖδες ἔλυσεν τοὺς ἵππους.")
        sleep(3)
        shot(app, "5-check")

        app.terminate()
        app = launch("greek", "ὁ ἄνθρωπος βλέπει τὸν ἵππον.")
        sleep(4)
        shot(app, "6-translate")
    }
}
