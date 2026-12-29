import Darwin

/// Counts how much processor time each part of the app takes, for the
/// diagnostics file. Without `--diagnostics` there is none, and nothing is timed.
nonisolated public final class Costs: @unchecked Sendable {
    // Only ever touched on the main thread. Drawing the previews happens
    // elsewhere and hands its times over.
    public struct Seconds: Codable, Sendable {
        /// The core: moving the chicken on and drawing its pictures.
        public var step = 0.0
        /// The app: copying the pixels, and moving and stacking the panels.
        public var copy = 0.0
        public var place = 0.0
        /// macOS, on the app's behalf: getting the changes on screen.
        public var commit = 0.0
        /// The core again, for the picker and About, and the app's part of that.
        public var previewDrawing = 0.0
        public var previewCopying = 0.0
    }

    public var seconds = Seconds()

    public init() {}

    /// The processor time this thread has used.
    static func now() -> Double { Double(clock_gettime_nsec_np(CLOCK_THREAD_CPUTIME_ID)) / 1e9 }
}

nonisolated extension Costs? {
    func measure<Result>(
        _ part: WritableKeyPath<Costs.Seconds, Double>, _ work: () -> Result
    ) -> Result {
        guard let self else { return work() }
        let start = Costs.now()
        defer { self.seconds[keyPath: part] += Costs.now() - start }
        return work()
    }
}
