import CoreGraphics

/// What the app needs to know about one screen, in AppKit's coordinates.
nonisolated public struct ScreenFacts: Equatable, Sendable {
    public var frame: CGRect
    public var scale: CGFloat

    public init(frame: CGRect, scale: CGFloat) {
        self.frame = frame
        self.scale = scale
    }
}

/// Converts between AppKit's desktop (origin at the bottom left of the main
/// screen, y up) and the core's (origin at the top left of it, y down).
///
/// Both are measured in points and share the main screen as their reference,
/// so screens to the left of it or above it simply have negative coordinates.
nonisolated public struct DesktopSpace: Equatable, Sendable {
    /// The main screen comes first, as it does in `NSScreen.screens`.
    public let facts: [ScreenFacts]

    public init(_ facts: [ScreenFacts]) {
        self.facts = facts
    }

    private var mainHeight: CGFloat { facts.first?.frame.maxY ?? 0 }

    public func point(fromAppKit point: CGPoint) -> Point {
        Point(x: Float(point.x), y: Float(mainHeight - point.y))
    }

    public func rect(fromAppKit rect: CGRect) -> Rect {
        Rect(
            x: Float(rect.minX), y: Float(mainHeight - rect.maxY), w: Float(rect.width),
            h: Float(rect.height))
    }

    /// Where a picture goes, in AppKit's coordinates: on the nearest whole
    /// pixels of the screen it is on.
    public func place(of picture: Rect) -> CGRect {
        let centre = Point(x: picture.x + picture.w / 2, y: picture.y + picture.h / 2)
        let screen = screenIndex(at: centre).map { facts[$0] } ?? facts.first
        let scale = max(1, screen?.scale ?? 1)
        let origin = screen.map { rect(fromAppKit: $0.frame) }
        func snap(_ value: Float, _ start: Float) -> CGFloat {
            CGFloat(start) + (CGFloat(value - start) * scale).rounded() / scale
        }
        let (width, height) = (CGFloat(picture.w), CGFloat(picture.h))
        return CGRect(
            x: snap(picture.x, origin?.x ?? 0),
            y: mainHeight - snap(picture.y, origin?.y ?? 0) - height, width: width, height: height)
    }

    /// The screens as the core wants them. A desktop unit is a point on a Mac.
    public var screens: [Screen] {
        facts.map {
            Screen(
                frame: rect(fromAppKit: $0.frame), unitsPerPoint: 1, pixelsPerUnit: Float($0.scale))
        }
    }

    /// The position in `facts` of the screen a point is on.
    public func screenIndex(at point: Point) -> Int? {
        facts.firstIndex { rect(fromAppKit: $0.frame).contains(point) }
    }
}
