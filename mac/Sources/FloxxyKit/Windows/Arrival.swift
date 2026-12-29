import AppKit
import QuartzCore

/// Lets a window grow a little out of the menu bar item while it fades in,
/// and leave the same way.
///
/// Either can interrupt the other. Each starts from what is on screen at that
/// moment, so nothing jumps and nothing has to be waited for.
final class Arrival {
    private static let duration = 0.24
    private static let startScale = 0.95
    private static let key = "arrival"

    private let window: NSWindow
    private let options: DisplayOptions
    /// Where the window comes from, in screen coordinates.
    private let source: () -> NSPoint?
    /// Counts the comings and goings, so an interrupted one knows it is over.
    private var turn = 0
    private(set) var isLeaving = false

    init(window: NSWindow, options: DisplayOptions, source: @escaping () -> NSPoint?) {
        self.window = window
        self.options = options
        self.source = source
    }

    func arrive() {
        let isNew = !window.isVisible
        guard isNew || isLeaving else { return }
        isLeaving = false
        turn += 1
        if isNew { window.alphaValue = 0 }
        grow(from: isNew ? away : current, to: CATransform3DIdentity)
        fade(to: 1) {}
    }

    func leave(then finish: @escaping () -> Void) {
        guard !isLeaving else { return }
        isLeaving = true
        turn += 1
        let mine = turn
        grow(from: current, to: away)
        fade(to: 0) { [weak self] in
            guard let self, turn == mine else { return }
            isLeaving = false
            finish()
        }
    }

    private func fade(to alpha: CGFloat, then finish: @escaping @MainActor () -> Void) {
        NSAnimationContext.runAnimationGroup { context in
            context.duration = Self.duration
            context.timingFunction = CAMediaTimingFunction(name: .easeOut)
            window.animator().alphaValue = alpha
        } completionHandler: {
            MainActor.assumeIsolated { finish() }
        }
    }

    private func grow(from start: CATransform3D, to end: CATransform3D) {
        guard !options.reducesMotion, let layer = window.contentView?.layer else { return }
        let spring = CASpringAnimation(perceptualDuration: Self.duration, bounce: 0)
        spring.keyPath = "transform"
        spring.fromValue = start
        spring.toValue = end
        spring.duration = spring.settlingDuration
        // Holds the last frame until the window is gone or arrives again.
        spring.fillMode = .forwards
        spring.isRemovedOnCompletion = CATransform3DIsIdentity(end)
        layer.add(spring, forKey: Self.key)
    }

    private var current: CATransform3D {
        guard let layer = window.contentView?.layer, layer.animation(forKey: Self.key) != nil
        else { return CATransform3DIdentity }
        return layer.presentation()?.transform ?? CATransform3DIdentity
    }

    /// Slightly smaller, and drawn towards where it came from.
    private var away: CATransform3D {
        guard let layer = window.contentView?.layer else { return CATransform3DIdentity }
        let size = layer.bounds.size
        var origin = source().map(window.convertPoint(fromScreen:))
            ?? NSPoint(x: size.width / 2, y: size.height / 2)
        if layer.superlayer?.contentsAreFlipped() == true { origin.y = size.height - origin.y }
        // Layers scale around their anchor point, so move by the difference.
        let anchor = CGPoint(
            x: layer.anchorPoint.x * size.width, y: layer.anchorPoint.y * size.height)
        let left = 1 - Self.startScale
        let move = CATransform3DMakeTranslation(
            (origin.x - anchor.x) * left, (origin.y - anchor.y) * left, 0)
        return CATransform3DScale(move, Self.startScale, Self.startScale, 1)
    }
}
