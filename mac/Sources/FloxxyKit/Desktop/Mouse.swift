import AppKit

/// Where the pointer is and what the buttons are doing at this moment.
public protocol MouseReading: AnyObject {
    /// In AppKit's coordinates.
    func pointer() -> CGPoint
    func heldButtons() -> Buttons
    /// What happened since the last call.
    func takeCollected() -> (pressed: Buttons, scroll: Float)
    func startListening(onInput: @escaping () -> Void)
    func stopListening()
}

/// Reads the mouse without asking the user for anything.
///
/// - `NSEvent.mouseLocation` and `NSEvent.pressedMouseButtons` are plain reads.
/// - Global event monitors need permission for key events only. This one asks
///   for mouse events and nothing else.
/// - A global monitor never sees events sent to Floxxy itself, such as clicks
///   in the picker, so there is a local one as well.
///
/// It only listens. It never changes, holds back or posts an event. The App
/// Store copy doesn't count them either.
public final class Mouse: MouseReading {
    #if !APP_STORE
    public struct Counts: Codable, Equatable, Sendable {
        public var moves = 0
        public var downs = 0
        public var ups = 0
        public var scrolls = 0
        public var notches: Float = 0
    }

    /// For the diagnostics file.
    public private(set) var counts = Counts()
    #endif
    public var isListening: Bool { !monitors.isEmpty }

    private var collector = InputCollector()
    private var monitors: [Any] = []
    private var onInput: (() -> Void)?

    public init() {}

    public func pointer() -> CGPoint { NSEvent.mouseLocation }

    public func heldButtons() -> Buttons {
        InputCollector.held(fromMask: NSEvent.pressedMouseButtons)
    }

    public func takeCollected() -> (pressed: Buttons, scroll: Float) { collector.take() }

    /// Calls `onInput` each time the pointer moves, a button changes or the wheel turns.
    public func startListening(onInput: @escaping () -> Void) {
        guard monitors.isEmpty else { return }
        self.onInput = onInput
        let mask: NSEvent.EventTypeMask = [
            .mouseMoved, .leftMouseDragged, .rightMouseDragged, .otherMouseDragged,
            .leftMouseDown, .rightMouseDown, .otherMouseDown,
            .leftMouseUp, .rightMouseUp, .otherMouseUp,
            .scrollWheel,
        ]
        let global = NSEvent.addGlobalMonitorForEvents(matching: mask) { [weak self] event in
            self?.received(event)
        }
        let local = NSEvent.addLocalMonitorForEvents(matching: mask) { [weak self] event in
            self?.received(event)
            return event
        }
        monitors = [global, local].compactMap { $0 }
    }

    public func stopListening() {
        monitors.forEach(NSEvent.removeMonitor)
        monitors = []
        onInput = nil
        _ = collector.take()
    }

    private func received(_ event: NSEvent) {
        switch event.type {
        case .leftMouseDown, .rightMouseDown, .otherMouseDown:
            #if !APP_STORE
                counts.downs += 1
            #endif
            collector.buttonDown(number: event.buttonNumber)
        case .leftMouseUp, .rightMouseUp, .otherMouseUp:
            #if !APP_STORE
                counts.ups += 1
            #endif
            break
        case .scrollWheel:
            let notches = InputCollector.notches(
                delta: event.scrollingDeltaY, precise: event.hasPreciseScrollingDeltas,
                inverted: event.isDirectionInvertedFromDevice)
            // The start and end of a trackpad scroll arrive as events that
            // move nothing. A resting chicken need not wake for them.
            guard notches != 0 else { return }
            #if !APP_STORE
                counts.scrolls += 1
                counts.notches += notches
            #endif
            collector.scrolled(notches: notches)
        default:
            #if !APP_STORE
                counts.moves += 1
            #endif
            break
        }
        onInput?()
    }
}

extension DesktopSpace {
    /// The screens connected right now.
    public static func current() -> DesktopSpace {
        DesktopSpace(
            NSScreen.screens.map { ScreenFacts(frame: $0.frame, scale: $0.backingScaleFactor) })
    }
}
