import Foundation

/// What the input droplet holds.
enum Mode: String, CaseIterable, Identifiable {
    /// Greek in, English out.
    case greek
    /// English in, Greek out.
    case english
    /// The learner's own Greek, checked.
    case check

    var id: String { rawValue }

    var label: String {
        switch self {
        case .greek: "Ἑλ → En"
        case .english: "En → Ἑλ"
        case .check: "Check"
        }
    }

    var accessibilityName: String {
        switch self {
        case .greek: "Greek to English"
        case .english: "English to Greek"
        case .check: "Check my Greek"
        }
    }

    var placeholder: String {
        switch self {
        case .greek: "Γράφε… or type a)/nqrwpos"
        case .english: "Write in English…"
        case .check: "Write your own Greek…"
        }
    }

    var greekInput: Bool { self != .english }

    /// Starter sentences for the empty state.
    var samples: [String] {
        switch self {
        case .greek: ["ὁ ἄνθρωπος βλέπει τὸν ἵππον.", "οἱ στρατιῶται οὐκ ἤθελον φεύγειν.", "λόγος"]
        case .english: ["The man sees the horse.", "The soldiers were not willing to flee.", "We must free the city."]
        case .check: ["ὁ ἀνὴρ λύει τὸν ἵππον.", "ἡ κόρη φιλεῖ τὸν πατήρ.", "οἱ παῖδες ἔλυσεν τοὺς ἵππους."]
        }
    }
}
