import AppKit
import QuartzCore

/// Ticks in time with one screen, and moves to another when told to.
public final class ScreenTicker: NSObject, FrameTicker {
    public var onFrame: (() -> Void)?

    private var link: CADisplayLink?
    private var linkedScreen: CGDirectDisplayID?
    /// Used only when there is no screen to keep time with.
    private var fallback: Timer?
    private var isRunning = false
    private var interval = 0.0

    public override init() { super.init() }

    public func start(interval: Double) {
        if isRunning, interval == self.interval { return }
        self.interval = interval
        isRunning = true
        if link == nil { makeLink(on: NSScreen.main) }
        if let link {
            link.preferredFrameRateRange = Self.range(for: interval)
            link.isPaused = false
        } else if fallback == nil {
            let timer = Timer(timeInterval: 1.0 / 60, repeats: true) { [weak self] _ in
                MainActor.assumeIsolated { self?.onFrame?() }
            }
            RunLoop.main.add(timer, forMode: .common)
            fallback = timer
        }
    }

    public func stop() {
        isRunning = false
        link?.isPaused = true
        fallback?.invalidate()
        fallback = nil
    }

    public private(set) var refresh = 1.0 / 60

    /// Keeps time with the screen the chicken is on.
    public func follow(_ screen: NSScreen?) {
        guard let screen, screen.displayID != linkedScreen else { return }
        makeLink(on: screen)
        restartIfRunning()
    }

    /// Screens were connected, removed or rearranged.
    public func screensChanged() {
        dropLink()
        restartIfRunning()
    }

    private func restartIfRunning() {
        guard isRunning else { return }
        let wanted = interval
        stop()
        start(interval: wanted)
    }

    private func makeLink(on screen: NSScreen?) {
        dropLink()
        guard let screen = screen ?? NSScreen.screens.first else { return }
        let link = screen.displayLink(target: self, selector: #selector(tick))
        link.isPaused = true
        // The common modes keep the chicken moving while a menu is open.
        link.add(to: .main, forMode: .common)
        self.link = link
        linkedScreen = screen.displayID
        let shortest = screen.minimumRefreshInterval
        refresh = shortest > 0 ? shortest : 1.0 / 60
    }

    private func dropLink() {
        link?.invalidate()
        link = nil
        linkedScreen = nil
    }

    @objc private func tick() { onFrame?() }

    private static func range(for interval: Double) -> CAFrameRateRange {
        guard interval > 0 else { return .default }
        let wanted = Float(min(120, max(30, 1 / interval)))
        return CAFrameRateRange(minimum: 30, maximum: 120, preferred: wanted)
    }
}

public final class SystemWakeTimer: WakeTimer {
    private var timer: Timer?
    private var action: (() -> Void)?

    public init() {}

    public func schedule(after seconds: Double, _ action: @escaping () -> Void) {
        cancel()
        self.action = action
        let timer = Timer(timeInterval: seconds, repeats: false) { [weak self] _ in
            MainActor.assumeIsolated { self?.fired() }
        }
        // Lets macOS bundle this with other work instead of waking up just for
        // it. No more than that: the core drops the part of a wait that is
        // longer than it asked for.
        timer.tolerance = min(seconds / 20, 0.005)
        RunLoop.main.add(timer, forMode: .common)
        self.timer = timer
    }

    public func cancel() {
        timer?.invalidate()
        timer = nil
        action = nil
    }

    private func fired() {
        let action = action
        cancel()
        action?()
    }
}

extension NSScreen {
    var displayID: CGDirectDisplayID? {
        (deviceDescription[NSDeviceDescriptionKey("NSScreenNumber")] as? NSNumber)?.uint32Value
    }
}
