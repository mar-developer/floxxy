import AppKit
import SwiftUI

/// One sheet of the system's own glass with a window's content on it.
///
/// That is the glass of macOS 26 where it exists, and the older see-through
/// material before that. If the user wants less transparency or more
/// contrast, it is a solid surface instead.
final class GlassSheet: NSView {
    enum Kind { case glass, material, solid }

    private(set) var kind = Kind.solid
    private let content: NSView
    private let options: DisplayOptions

    init(content: NSView, options: DisplayOptions) {
        self.content = content
        self.options = options
        super.init(frame: NSRect(origin: .zero, size: content.fittingSize))
        wantsLayer = true
        layUp()
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) { fatalError("Not made from a nib") }

    private func layUp() {
        content.removeFromSuperview()
        subviews.forEach { $0.removeFromSuperview() }
        let isSolid = withObservationTracking {
            options.isSolid
        } onChange: { [weak self] in
            // Called just before the change, so look again after it.
            Task { @MainActor in self?.layUp() }
        }
        if isSolid {
            kind = .solid
            fill(with: SolidSurface())
            fill(with: content)
        } else if #available(macOS 26, *) {
            kind = .glass
            let glass = NSGlassEffectView()
            glass.cornerRadius = 16
            glass.tintColor = Look.tint
            glass.contentView = content
            fill(with: glass)
        } else {
            kind = .material
            let material = NSVisualEffectView()
            material.material = .popover
            material.blendingMode = .behindWindow
            material.state = .active
            fill(with: material)
            fill(with: content)
        }
    }

    private func fill(with view: NSView) {
        view.frame = bounds
        view.autoresizingMask = [.width, .height]
        addSubview(view)
    }
}

private final class SolidSurface: NSView {
    override func draw(_ dirtyRect: NSRect) {
        NSColor.windowBackgroundColor.setFill()
        dirtyRect.fill()
    }
}

/// A window that is nothing but its sheet of glass and the usual buttons.
final class GlassWindow: NSWindow {
    /// How much of the top the window's buttons and title take up.
    static let titleBarHeight = NSWindow.frameRect(forContentRect: .zero, styleMask: .titled).height

    init(title: String, content: some View, options: DisplayOptions) {
        // macOS puts the title of a window like this next to the buttons.
        let titled = content.overlay(alignment: .top) {
            Text(title).fontWeight(.semibold)
                .frame(height: Self.titleBarHeight)
                .allowsHitTesting(false)
                .accessibilityHidden(true)
        }
        let host = NSHostingView(rootView: titled)
        // The content leaves room for the title bar itself.
        host.safeAreaRegions = []
        let sheet = GlassSheet(content: host, options: options)
        super.init(
            contentRect: sheet.frame, styleMask: [.titled, .closable, .fullSizeContentView],
            backing: .buffered, defer: true)
        self.title = title
        titleVisibility = .hidden
        titlebarAppearsTransparent = true
        isOpaque = false
        backgroundColor = .clear
        isMovableByWindowBackground = true
        isReleasedWhenClosed = false
        isRestorable = false
        // `Arrival` does this part.
        animationBehavior = .none
        // Opens on the Space the user is on, not the one it was last on.
        collectionBehavior = [.moveToActiveSpace, .fullScreenAuxiliary]
        contentView = sheet
        setContentSize(sheet.frame.size)
    }

    /// Escape closes the window.
    override func cancelOperation(_ sender: Any?) { performClose(sender) }

    override func keyDown(with event: NSEvent) {
        let escape = 53
        if event.keyCode == escape { performClose(nil) } else { super.keyDown(with: event) }
    }
}
