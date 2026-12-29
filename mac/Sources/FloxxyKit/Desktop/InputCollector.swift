/// Holds on to what happens between two steps, so nothing is lost however far
/// apart the steps are.
nonisolated public struct InputCollector: Sendable {
    private var pressed: Buttons = []
    private var scroll: Float = 0

    public init() {}

    /// A button went down. `number` counts as AppKit does: 0 is left, 1 is
    /// right, 2 is middle. Side buttons are not part of the interface.
    public mutating func buttonDown(number: Int) {
        pressed.formUnion(Self.button(number: number))
    }

    public mutating func scrolled(notches: Float) {
        scroll += notches
    }

    /// Hands over everything collected and starts afresh.
    public mutating func take() -> (pressed: Buttons, scroll: Float) {
        defer { self = InputCollector() }
        return (pressed, scroll)
    }

    public static func button(number: Int) -> Buttons {
        switch number {
        case 0: .left
        case 1: .right
        case 2: .middle
        default: []
        }
    }

    /// `NSEvent.pressedMouseButtons` in the interface's terms.
    public static func held(fromMask mask: Int) -> Buttons {
        Buttons(rawValue: UInt8(truncatingIfNeeded: mask & 0b111))
    }

    /// Wheel movement in notches, positive away from the user.
    ///
    /// - A wheel that clicks sends one event per click. macOS speeds the
    ///   number up when the wheel turns fast, so only its direction is used.
    /// - A trackpad or a smooth wheel reports points. Core Graphics counts
    ///   about ten of them to a line (see `CGEventSource.pixelsPerLine`).
    /// - With "natural" scrolling macOS has already flipped the number. The
    ///   interface asks which way the user's hand went, so it is flipped back.
    public static func notches(delta: Double, precise: Bool, inverted: Bool) -> Float {
        guard delta != 0, delta.isFinite else { return 0 }
        let amount = precise ? delta / 10 : (delta > 0 ? 1 : -1)
        return Float(inverted ? -amount : amount)
    }
}
