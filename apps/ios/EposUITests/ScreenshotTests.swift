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
        sections(app)
    }

    /// The reader: the Iliad's opening, a word in the inspector, contents.
    private func reader(_ app: XCUIApplication) {
        let iliad = app.buttons.matching(NSPredicate(format: "label BEGINSWITH 'Iliad'")).firstMatch
        guard iliad.waitForExistence(timeout: 5) else { return }
        iliad.tap()
        sleep(2)
        shot(app, "8a-reader")
        let word = app.links["μῆνιν"].firstMatch
        if word.waitForExistence(timeout: 5) {
            word.tap()
            sleep(2)
            shot(app, "8b-reader-word")
            app.swipeDown(velocity: .fast)
            sleep(1)
        }
        let contents = app.buttons["Contents"].firstMatch
        if contents.waitForExistence(timeout: 3) {
            contents.tap()
            sleep(2)
            shot(app, "8c-contents")
            app.buttons["Done"].firstMatch.tap()
        }
        app.navigationBars.buttons.element(boundBy: 0).tap()
        sleep(1)
    }

    /// Learn: the lessons, a lesson, its drill before and after an answer.
    private func learn(_ app: XCUIApplication) {
        let lessons = app.buttons.matching(NSPredicate(format: "label BEGINSWITH 'Lessons'")).firstMatch
        guard lessons.waitForExistence(timeout: 5) else { return }
        lessons.tap()
        sleep(1)
        shot(app, "9a-lessons")
        let lesson = app.buttons.matching(NSPredicate(format: "label CONTAINS 'present active'")).firstMatch
        guard lesson.waitForExistence(timeout: 5) else { return }
        lesson.tap()
        sleep(1)
        shot(app, "9b-lesson")
        let drill = app.buttons.matching(NSPredicate(format: "label BEGINSWITH 'Drill'")).firstMatch
        guard drill.waitForExistence(timeout: 5) else { return }
        drill.tap()
        sleep(2)
        shot(app, "9c-drill")
        let option = app.buttons.matching(NSPredicate(format: "label BEGINSWITH 'present'")).firstMatch
        if option.waitForExistence(timeout: 3) {
            option.tap()
            sleep(1)
            shot(app, "9d-drill-answered")
        }
    }

    /// The four sections and search (PLAN §5.1).
    private func sections(_ app: XCUIApplication) {
        let tabs = app.tabBars.firstMatch
        tabs.buttons["Read"].tap()
        sleep(1)
        shot(app, "8-read")
        reader(app)

        tabs.buttons["Learn"].tap()
        sleep(1)
        shot(app, "9-learn")
        learn(app)

        tabs.buttons["Reference"].tap()
        sleep(1)
        shot(app, "10-reference")
        let chapter = app.buttons.matching(NSPredicate(format: "label BEGINSWITH 'Accent'")).firstMatch
        if chapter.waitForExistence(timeout: 3) {
            chapter.tap()
            sleep(1)
            let topic = app.buttons.matching(NSPredicate(format: "label BEGINSWITH 'Where the accent'")).firstMatch
            if topic.waitForExistence(timeout: 3) {
                topic.tap()
                sleep(1)
                shot(app, "11-topic")
            }
        }

        let search = app.buttons["Search"].firstMatch
        if search.waitForExistence(timeout: 3) {
            search.tap()
            sleep(1)
            let field = app.searchFields.firstMatch
            if field.waitForExistence(timeout: 3) {
                field.tap()
                field.typeText("horse")
                sleep(3)
                shot(app, "12-search")
                let row = app.buttons.matching(NSPredicate(format: "label BEGINSWITH 'ἵππος'")).firstMatch
                if row.waitForExistence(timeout: 5) {
                    row.tap()
                    sleep(2)
                    shot(app, "13-entry")
                }
            }
        }
    }
}
