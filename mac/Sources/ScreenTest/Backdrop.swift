import AppKit

/// An ordinary window under the chicken. It counts what reaches it.
final class Backdrop: NSView {
    enum Style { case checks, light, dark }

    /// What it looks like. The last two are busy, to show what glass does.
    var style = Style.checks {
        didSet { needsDisplay = true }
    }
    private(set) var clicks: [CGPoint] = []
    private(set) var scrolls = 0
    private(set) var keys = 0
    /// How often the window has finished going into full screen, and out of it.
    private(set) var entries = 0
    private(set) var exits = 0
    let window_: NSWindow

    init() {
        let screen = NSScreen.main?.visibleFrame ?? .zero
        window_ = NSWindow(
            contentRect: screen.insetBy(dx: 40, dy: 40),
            styleMask: [.titled, .closable, .resizable], backing: .buffered, defer: false)
        super.init(frame: .zero)
        window_.title = "An ordinary window under the chicken"
        window_.collectionBehavior = .fullScreenPrimary
        window_.contentView = self
        for (name, action) in [
            (NSWindow.didEnterFullScreenNotification, #selector(entered)),
            (NSWindow.didExitFullScreenNotification, #selector(left)),
        ] {
            NotificationCenter.default.addObserver(
                self, selector: action, name: name, object: window_)
        }
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) { fatalError("Not made from a nib") }

    @objc private func entered() { entries += 1 }
    @objc private func left() { exits += 1 }

    override var acceptsFirstResponder: Bool { true }
    override func acceptsFirstMouse(for event: NSEvent?) -> Bool { true }
    override func mouseDown(with event: NSEvent) { clicks.append(Hands.pointer) }
    override func scrollWheel(with event: NSEvent) { scrolls += 1 }
    // Not passed on, or macOS would beep.
    override func keyDown(with event: NSEvent) { keys += 1 }

    override func draw(_ dirtyRect: NSRect) {
        style == .checks ? drawChecks() : drawShapes(isDark: style == .dark)
    }

    private func drawChecks() {
        NSColor(white: 0.93, alpha: 1).setFill()
        bounds.fill()
        NSColor(white: 0.86, alpha: 1).setFill()
        for x in stride(from: 0, to: bounds.width, by: 80) {
            for y in stride(from: 0, to: bounds.height, by: 80)
            where (Int(x) + Int(y)) / 80 % 2 == 0 {
                NSRect(x: x, y: y, width: 80, height: 80).fill()
            }
        }
    }

    /// Big discs, and lines like those of a text.
    private func drawShapes(isDark: Bool) {
        func colour(_ light: Int, _ dark: Int) -> NSColor {
            let value = isDark ? dark : light
            return NSColor(
                srgbRed: CGFloat(value >> 16 & 255) / 255, green: CGFloat(value >> 8 & 255) / 255,
                blue: CGFloat(value & 255) / 255, alpha: 1)
        }
        colour(0xE8E1D2, 0x22201E).setFill()
        bounds.fill()
        let discs = [
            (0.12, 0.35, 0.5, colour(0x9DB79A, 0x3C5C4D)),
            (0.85, 0.8, 0.45, colour(0x8EA7BA, 0x7B4A32)),
            (0.62, 0.05, 0.4, colour(0xD3A66F, 0x3A4B60)),
        ]
        for (x, y, size, fill) in discs {
            let side = bounds.height * size
            fill.setFill()
            NSBezierPath(
                ovalIn: NSRect(
                    x: bounds.width * x - side / 2, y: bounds.height * y - side / 2, width: side,
                    height: side)
            ).fill()
        }
        for x in [bounds.width * 0.2, bounds.width * 0.58] {
            colour(0xFBFAF7, 0x2C2D30).setFill()
            NSRect(x: x, y: bounds.height * 0.3, width: 230, height: 260).fill()
            colour(0x8D887D, 0x8B8E95).setFill()
            for line in 0..<9 {
                NSRect(
                    x: x + 16, y: bounds.height * 0.3 + 24 + Double(line) * 24,
                    width: line % 3 == 0 ? 130 : 196, height: 8
                ).fill()
            }
        }
    }
}
