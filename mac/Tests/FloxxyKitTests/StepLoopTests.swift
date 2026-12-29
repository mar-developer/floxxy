import Testing

@testable import FloxxyKit

@MainActor
struct StepLoopTests {
    /// A loop around a core that always asks for the same wait.
    final class Rig {
        let time: PretendTime
        var wait: Float
        var gaps: [Float] = []
        var loop: StepLoop!

        /// The refresh of the screen each step happened in.
        var refreshes: [Int] = []

        init(wait: Float, refresh: Double = 1.0 / 60) {
            time = PretendTime(refresh: refresh)
            self.wait = wait
            loop = StepLoop(clock: { [time] in time.now }, frames: time.frames, timer: time.timer) {
                [unowned self] dt in
                gaps.append(dt)
                refreshes.append(Int(((time.now - 1000) / time.refresh + 1e-6).rounded(.down)))
                return Step(nextIn: self.wait)
            }
        }
    }

    @Test func `the first step has no time behind it`() {
        let rig = Rig(wait: 1)
        rig.loop.start()
        #expect(rig.gaps == [0])
    }

    @Test func `a rest waits as long as the core asked`() {
        let rig = Rig(wait: 2)
        rig.loop.start()
        rig.time.run(for: 1.9)
        #expect(rig.gaps.count == 1)
        rig.time.run(for: 0.2)
        #expect(rig.gaps == [0, 2])
        #expect(!rig.time.frames.isRunning)
    }

    @Test func `short waits keep time with the screen`() {
        let rig = Rig(wait: 1.0 / 60)
        rig.loop.start()
        #expect(rig.loop.state == .moving && rig.time.timer.due == nil)
        rig.time.run(for: 1)
        #expect((59...62).contains(rig.gaps.count))
    }

    @Test func `a core that never wants another step is left alone until input`() {
        let rig = Rig(wait: .infinity)
        rig.loop.start()
        rig.time.run(for: 10_000)
        #expect(rig.gaps.count == 1 && rig.time.timer.due == nil)
        rig.loop.stepSoon()
        #expect(rig.gaps.count == 1)
        rig.time.run(for: 0.02)
        #expect(rig.gaps.count == 2)
    }

    @Test func `a flood of input is stepped once a frame`() {
        let rig = Rig(wait: 5)
        rig.loop.start()
        rig.time.run(for: 1)
        for _ in 0..<1000 {
            rig.loop.stepSoon()
            rig.time.run(for: 0.001)
        }
        // The first step, and then a second at 60 refreshes a second.
        #expect((60...63).contains(rig.gaps.count))
    }

    @Test func `the time a step takes is part of the wait`() {
        let time = PretendTime()
        let loop = StepLoop(clock: { time.now }, frames: time.frames, timer: time.timer) { _ in
            time.pass(0.03)
            return Step(nextIn: 0.1)
        }
        loop.start()
        #expect(abs((time.timer.due ?? 0) - 1000.1) < 1e-6)
    }

    @Test func `nothing happens after a stop, and the time away is not counted`() {
        let rig = Rig(wait: 1)
        rig.loop.start()
        rig.loop.stop()
        rig.time.run(for: 50)
        rig.loop.stepSoon()
        rig.time.run(for: 1)
        #expect(rig.gaps.count == 1)
        rig.loop.start()
        #expect(rig.gaps == [0, 0])
    }

    nonisolated static let screens: [Double] = [1.0 / 120, 1.0 / 60, 1.0 / 50, 1.0 / 30, 1.0 / 24]
    nonisolated static let waits: [Float] = [0, 1 / 60, 1 / 30, 0.034, 0.042, 0.05, 0.1]

    @Test(arguments: screens, waits)
    func `no refresh is ever stepped twice`(refresh: Double, wait: Float) {
        let rig = Rig(wait: wait, refresh: refresh)
        rig.loop.start()
        rig.time.run(for: 1)
        let alone = rig.gaps.count
        #expect(Set(rig.refreshes).count == alone)
        #expect(Double(alone) <= 1 / max(refresh, Double(wait) * 0.7) + 2)
        #expect(Double(alone) >= 1 / (Double(wait) + refresh) - 1)
        // Input just before, at and just after the end of a wait.
        for offset in [-0.0011, 0, 0.0007, 0.004, 0.013] {
            for _ in 0..<20 {
                rig.time.run(for: max(0.001, Double(wait) + offset))
                rig.loop.stepSoon()
            }
        }
        #expect(Set(rig.refreshes).count == rig.gaps.count)
    }

    @Test func `a thirtieth of a second counts as in time with a thirty hertz screen`() {
        let rig = Rig(wait: 1 / 30, refresh: 1.0 / 30)
        rig.loop.start()
        #expect(rig.loop.state == .moving && rig.time.timer.due == nil)
        rig.time.run(for: 1)
        #expect((30...31).contains(rig.gaps.count))
    }

    @Test func `the core is not stepped before it asked on a faster screen`() {
        let rig = Rig(wait: 1 / 30, refresh: 1.0 / 120)
        rig.loop.start()
        rig.time.run(for: 1)
        #expect((29...32).contains(rig.gaps.count))
        // Input does not wait for that.
        let before = rig.gaps.count
        rig.loop.stepSoon()
        rig.time.run(for: 1.01 / 120)
        #expect(rig.gaps.count == before + 1)
    }

    @Test func `nonsense from the core does not stop the loop`() {
        let rig = Rig(wait: .nan)
        rig.loop.start()
        #expect(rig.loop.state == .moving)
        rig.wait = -3
        rig.time.run(for: 0.1)
        #expect(rig.loop.state == .moving)
    }
}
