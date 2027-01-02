import AppKit

/// The see-through panel a picture is shown in.
///
/// It takes no focus, lets every mouse event through, and sits above other
/// apps on every Space, full-screen ones included.
public final class FloatingPanel: NSPanel, PictureSurface {
    /// Above normal windows, the Dock and the menu bar, so the chicken can
    /// follow the pointer to any of them.
    private static let above = NSWindow.Level.statusBar

    private let imageLayer = CALayer()

    public init() {
        super.init(
            contentRect: .zero, styleMask: [.borderless, .nonactivatingPanel], backing: .buffered,
            defer: true)
        isOpaque = false
        backgroundColor = .clear
        hasShadow = false
        ignoresMouseEvents = true
        level = Self.above
        collectionBehavior = [
            .canJoinAllSpaces, .canJoinAllApplications, .fullScreenAuxiliary, .stationary,
            .ignoresCycle,
        ]
        // Panels hide when their app is not in front, and Floxxy never is.
        hidesOnDeactivate = false
        // "Hide Others" in another app should not take the chicken away.
        canHide = false
        isReleasedWhenClosed = false
        isExcludedFromWindowsMenu = true
        isRestorable = false
        animationBehavior = .none
        setAccessibilityElement(false)

        let view = NSView()
        view.wantsLayer = true
        view.layerContentsRedrawPolicy = .never
        // Without this every new picture would fade in over the last one.
        imageLayer.actions = ["contents": NSNull(), "bounds": NSNull(), "position": NSNull()]
        imageLayer.contentsGravity = .resize
        imageLayer.anchorPoint = .zero
        contentView = view
        view.layer?.addSublayer(imageLayer)
    }

    public override var canBecomeKey: Bool { false }
    public override var canBecomeMain: Bool { false }

    /// AppKit would otherwise push the panel back onto the screen, and the
    /// chicken may stand half outside it.
    public override func constrainFrameRect(_ frameRect: NSRect, to screen: NSScreen?) -> NSRect {
        frameRect
    }

    public func show(pixels: UnsafeRawBufferPointer, widthPx: Int, heightPx: Int) {
        imageLayer.contents = CGImage.fromCore(pixels, widthPx: widthPx, heightPx: heightPx)
    }

    public func place(frame: CGRect, picture: CGRect) {
        let corner = CGPoint(x: picture.minX, y: frame.height - picture.maxY)
        // While a bird walks on a screen with one pixel to a point, only the
        // panel moves, and the layer can be left alone.
        if imageLayer.position != corner || imageLayer.bounds.size != picture.size {
            imageLayer.bounds = CGRect(origin: .zero, size: picture.size)
            imageLayer.position = corner
        }
        if frame == self.frame { return }
        if frame.size == self.frame.size {
            setFrameOrigin(frame.origin)
        } else {
            setFrame(frame, display: false)
        }
    }

    public func stack(behind window: Int?) {
        if let window {
            level = .normal
            order(.below, relativeTo: window)
        } else {
            level = Self.above
            orderFrontRegardless()
        }
    }

    /// Some recording tools ignore this, and macOS has no way to make them.
    public func show(inScreenshots: Bool) { sharingType = inScreenshots ? .readOnly : .none }

    public func remove() {
        orderOut(nil)
        close()
    }
}

extension CGImage {
    /// An image from the core's pixels: four bytes each, blue first, with the
    /// colour already multiplied by alpha. That is the order macOS shows them
    /// in, so it need not convert them. The bytes are copied.
    nonisolated static func fromCore(
        _ pixels: UnsafeRawBufferPointer, widthPx: Int, heightPx: Int
    ) -> CGImage? {
        guard let base = pixels.baseAddress, pixels.count == widthPx * heightPx * 4,
            let data = CFDataCreate(
                nil, base.assumingMemoryBound(to: UInt8.self), pixels.count),
            let provider = CGDataProvider(data: data),
            let colours = CGColorSpace(name: CGColorSpace.sRGB)
        else { return nil }
        return CGImage(
            width: widthPx, height: heightPx, bitsPerComponent: 8, bitsPerPixel: 32,
            bytesPerRow: widthPx * 4, space: colours,
            bitmapInfo: CGBitmapInfo(alpha: .premultipliedFirst, component: .integer, byteOrder: .order32Little),
            provider: provider, decode: nil, shouldInterpolate: true, intent: .defaultIntent)
    }
}
