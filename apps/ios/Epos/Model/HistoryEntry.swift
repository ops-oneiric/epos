import Foundation
import SwiftData

/// One translation, composition or check, kept on the device only.
@Model
final class HistoryEntry {
    var date: Date
    var mode: String
    var input: String
    var output: String

    init(date: Date = .now, mode: Mode, input: String, output: String) {
        self.date = date
        self.mode = mode.rawValue
        self.input = input
        self.output = output
    }

    var modeValue: Mode { Mode(rawValue: mode) ?? .greek }
}
