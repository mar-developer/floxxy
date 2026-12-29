// What Floxxy's own answers say about a resting chicken. An answer is what the
// app writes down when it is asked with SIGUSR1.

/// Tells whether she is asleep. The app does not know what she is doing, but it
/// knows how long the core asked to wait: a thirtieth of a second or more while
/// she sleeps, and less while she does anything else. Only when she watches the
/// pointer is it as long, and that is over well before `earliest`.
package enum SleepWatch {
    /// How often to ask. Longer would find out too late.
    package static let interval = 0.5
    /// A hen lays her first egg about ten seconds after she falls asleep, and
    /// rises a little before that. This much of it is plain sleep, found out late and all.
    package static let beforeTheEgg = 8.0
    /// No chicken sleeps sooner than this after the mouse was last used.
    package static let earliest = 45.0

    package static func isAsleep(_ report: [String: Any]) -> Bool {
        report["wait"] as? Double ?? 0 > 0.03
    }

    /// The same for a whole stretch, where the screen is fast enough to tell.
    /// No step at all is no sleep either: then the app stands still.
    package static func isAsleep(steps: Int, in seconds: Double) -> Bool {
        steps > 0 && Double(steps) / seconds < 45
    }
}

/// Who is on the screen. It belongs with every figure, because each of them
/// costs something.
package struct Company: Equatable, CustomStringConvertible {
    package let hatchlings: Int
    /// Or the shell, until it has faded.
    package let hasEgg: Bool

    package init(_ report: [String: Any]) {
        hatchlings = report["hatchlings"] as? Int ?? 0
        hasEgg = report["hasEgg"] as? Bool ?? false
    }

    package static func name(_ hatchlings: Int) -> String {
        switch hatchlings {
        case 1: "her hatchling"
        case 2: "her two hatchlings"
        case 3: "her three hatchlings"
        default: "her \(hatchlings) hatchlings"
        }
    }

    package var description: String {
        switch (hatchlings, hasEgg) {
        case (0, false): "the chicken alone"
        case (0, true): "the hen and her egg"
        case (_, false): "the hen and \(Self.name(hatchlings))"
        case (_, true): "the hen, \(Self.name(hatchlings)) and an egg"
        }
    }
}
