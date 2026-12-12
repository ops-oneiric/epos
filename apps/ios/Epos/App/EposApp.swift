import SwiftData
import SwiftUI

@main
struct EposApp: App {
    init() {
        Engine.shared.warm()
    }

    var body: some Scene {
        WindowGroup {
            RootView()
        }
        .modelContainer(for: [HistoryEntry.self, VocabEntry.self, LessonProgress.self])
    }
}
