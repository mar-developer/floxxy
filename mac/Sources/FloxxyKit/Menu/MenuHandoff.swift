/// Opens the menu after a click on the menu bar item, once Floxxy is no longer
/// the app in front.
///
/// With one of Floxxy's windows in front, macOS 27 answers such a click by
/// giving focus back to another app. A menu that is open by then closes at
/// once. So there the click first gives focus back, and the menu opens after
/// that, whichever app came forward.
///
/// One click opens it once. Nothing brings back a menu that has closed.
final class MenuHandoff {
    struct Parts {
        /// Whether Floxxy itself takes itself for the app in front.
        var isActive: () -> Bool
        /// Whether macOS says that some other app is in front. It does not
        /// always say so at the same moment.
        var isOtherInFront: () -> Bool
        /// Asks the app from before to come to the front.
        var stepBack: () -> Void
        var open: () -> Void
        /// What became of a click, for diagnostics.
        var onDecision: (String) -> Void
        var clock: () -> Double
        var timer: any WakeTimer
    }

    /// How long to wait for the other app. After that the menu opens anyway:
    /// an app that hangs must not keep it shut.
    static let patience = 0.5

    private struct Click {
        /// When the button went down.
        let made: Double
        let deadline: Double
    }

    private let parts: Parts
    private var click: Click?
    /// When the user last clicked somewhere else or pressed a key.
    private var lastInput = -Double.infinity

    init(_ parts: Parts) { self.parts = parts }

    var isWaiting: Bool { click != nil }

    func clicked(at made: Double) {
        if isWaiting { decide("no menu yet, because the hen was clicked again") }
        guard lastInput <= made else {
            return decide("no menu, because of a later click or key")
        }
        click = Click(made: made, deadline: parts.clock() + Self.patience)
        if parts.isActive() { parts.stepBack() }
        wait()
    }

    /// Floxxy lost the front, or another app got it.
    func frontChanged() { if isWaiting { wait() } }

    /// A click somewhere else, or a key meant for Floxxy, and when it was made.
    /// The app may hear of it late, and even after a click that came later.
    func otherInput(at made: Double) {
        lastInput = max(lastInput, made)
        if let click, made > click.made { decide("no menu, because of a later click or key") }
    }

    /// Nobody is there to see the menu.
    func cancel(because reason: @autoclosure () -> String) {
        if isWaiting { decide("no menu, because \(reason())") }
    }

    private var isDone: Bool { !parts.isActive() && parts.isOtherInFront() }

    /// Never opens the menu in the middle of a click or of a change of apps.
    private func wait() {
        guard let click else { return }
        parts.timer.schedule(after: isDone ? 0 : max(0, click.deadline - parts.clock())) {
            [weak self] in self?.look()
        }
    }

    private func look() {
        guard let click else { return }
        let isDone = isDone
        guard isDone || parts.clock() >= click.deadline else { return wait() }
        decide(
            isDone
                ? "the menu opens, now that another app is in front"
                : "the menu opens, though no other app has come to the front")
        parts.open()
    }

    private func decide(_ what: @autoclosure () -> String) {
        click = nil
        parts.timer.cancel()
        parts.onDecision(forDiagnostics(what()))
    }
}

/// What happened, in words. The App Store copy has no diagnostics, so there the
/// words are left out.
func forDiagnostics(_ what: @autoclosure () -> String) -> String {
    #if APP_STORE
        ""
    #else
        what()
    #endif
}
