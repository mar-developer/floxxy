/// Calls back once per screen refresh while it runs.
public protocol FrameTicker: AnyObject {
    var onFrame: (() -> Void)? { get set }
    /// `interval` is how often the core would like to be stepped, in seconds.
    /// Zero means every refresh.
    func start(interval: Double)
    func stop()
    /// How long one refresh of the screen takes, in seconds.
    var refresh: Double { get }
}

/// Calls back once, after a while.
public protocol WakeTimer: AnyObject {
    func schedule(after seconds: Double, _ action: @escaping () -> Void)
    func cancel()
}

/// Decides when the core is stepped.
///
/// While the chicken moves, that is on a screen refresh. While it rests, it is
/// a timer set for when the core asked to be stepped next, a few times a
/// second, and nothing runs in between. Any input ends the wait, and the core
/// is stepped at the next refresh: a fast mouse reports far more often than
/// the screen shows anything.
///
/// It is never stepped twice in one refresh. The timer steps it directly, so
/// only waits well over a refresh are left to the timer.
public final class StepLoop {
    public enum State: Equatable {
        /// Nothing is scheduled. Steps happen again after `start`.
        case stopped
        /// Stepping with the screen.
        case moving
        /// Waiting for a timer, or for ever if the core asked for no more steps.
        case resting
    }

    /// Waits up to this long are kept in time with the screen. Longer ones use
    /// the timer, unless the screen is so slow that they are close to a refresh.
    /// A `Float`, like the core's waits: as a `Double`, 1/30 is a little less.
    static let longestFrame: Float = 1 / 30

    public private(set) var state = State.stopped
    public private(set) var stepCount = 0
    /// How long the core last asked to wait, in seconds.
    public private(set) var wait: Float = 0

    private let clock: () -> Double
    private let frames: any FrameTicker
    private let timer: any WakeTimer
    private let step: (_ dt: Float) -> Step
    private var lastStep: Double?
    /// While moving: when the core wants its next step.
    private var due = 0.0

    /// `step` does the actual work: it steps the core and shows the result.
    public init(
        clock: @escaping () -> Double, frames: any FrameTicker, timer: any WakeTimer,
        step: @escaping (_ dt: Float) -> Step
    ) {
        self.clock = clock
        self.frames = frames
        self.timer = timer
        self.step = step
        frames.onFrame = { [weak self] in self?.frameArrived() }
    }

    public func start() {
        guard state == .stopped else { return }
        // Time spent stopped is not time the chicken lived through.
        lastStep = nil
        state = .resting
        stepNow()
    }

    public func stop() {
        state = .stopped
        frames.stop()
        timer.cancel()
    }

    /// The pointer moved, a button changed, the wheel turned, or a setting
    /// changed what should be on screen.
    public func stepSoon() {
        guard state != .stopped else { return }
        // Sixty a second is soon enough, and a mouse in motion would switch
        // the screen's beat back and forth all the time.
        let isSlow = state == .resting || due - (lastStep ?? 0) > 0.02
        timer.cancel()
        state = .moving
        due = -.infinity
        if isSlow { frames.start(interval: 0) }
    }

    private func frameArrived() {
        // Refreshes don't come to the microsecond, so take the nearest one.
        guard state == .moving, clock() >= due - frames.refresh / 2 else { return }
        stepNow()
    }

    private func stepNow() {
        let now = clock()
        let dt = lastStep.map { max(0, now - $0) } ?? 0
        lastStep = now
        stepCount += 1
        let wanted = step(Float(dt)).nextIn
        wait = wanted.isNaN ? 0 : max(0, wanted)
        // The step may have led to a stop.
        guard state != .stopped else { return }
        plan(wait: wait, from: now)
    }

    /// The core counts its wait from the moment it was stepped, so the time
    /// the step itself took is part of it.
    private func plan(wait: Float, from start: Double) {
        if wait <= max(Self.longestFrame, Float(frames.refresh * 1.5)) {
            timer.cancel()
            state = .moving
            due = start + Double(wait)
            frames.start(interval: Double(wait))
        } else {
            frames.stop()
            state = .resting
            if wait.isFinite {
                timer.schedule(after: max(0, Double(wait) - (clock() - start))) { [weak self] in
                    guard let self, self.state == .resting else { return }
                    self.stepNow()
                }
            } else {
                timer.cancel()
            }
        }
    }
}
