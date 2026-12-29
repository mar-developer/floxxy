import CoreGraphics
import FloxxyCore
import Testing
import Watching

@testable import FloxxyKit

/// What the measuring tool relies on, tried with the real core.
struct SleepWatchTests {
    /// What the tool reads from the app.
    private func report(_ app: PretendApp) -> [String: Any] {
        [
            "hatchlings": app.engine.hatchlings, "hasEgg": app.engine.hasEgg,
            "wait": Double(app.engine.wait),
        ]
    }

    private func company(_ app: PretendApp) -> String { "\(Company(report(app)))" }

    /// Goes on as the tool does until she sleeps.
    private func fallAsleep(_ app: PretendApp) throws {
        for _ in 1...60 {
            if SleepWatch.isAsleep(report(app)) { return }
            app.time.run(for: SleepWatch.interval)
        }
        Issue.record("she never fell asleep")
    }

    @Test(arguments: [30.0, 60, 144], [0.0, 0.13, 0.26, 0.39])
    func `a hen's sleep is measured before she lays`(rate: Double, late: Double) throws {
        let app = PretendApp(core: RustSim.self, refresh: 1 / rate)
        defer { app.preferences.remove() }
        app.time.unevenness = 0.001
        app.engine.start()
        app.mouse.move(to: CGPoint(x: 300, y: 300))
        app.time.run(for: SleepWatch.earliest + late)
        #expect(app.engine.board.ids.count == 1)
        try fallAsleep(app)
        #expect(company(app) == "the chicken alone")
        let (steps, pictures) = (app.engine.stepCount, app.engine.board.ids)

        app.time.run(for: SleepWatch.beforeTheEgg)
        #expect(app.engine.board.ids == pictures)
        #expect(company(app) == "the chicken alone")
        #expect(SleepWatch.isAsleep(steps: app.engine.stepCount - steps, in: SleepWatch.beforeTheEgg))

        // The egg is what cut it short.
        app.time.run(for: 3)
        #expect(company(app) == "the hen and her egg" && app.engine.board.ids.count == 2)
    }

    @Test func `each egg and each hatchling is counted, and all sleep long enough to measure`() throws {
        let app = PretendApp(core: RustSim.self)
        defer { app.preferences.remove() }
        app.engine.setSoundsOn(false)
        app.engine.start()
        app.time.run(for: 70)
        var said = [company(app)]
        for hatchling in 1...3 {
            // As the tool waits: until it has hatched, and ten seconds more.
            for _ in 1...60 where app.engine.hatchlings < hatchling { app.time.run(for: 3) }
            app.time.run(for: 10)
            try fallAsleep(app)
            let steps = app.engine.stepCount
            said.append(company(app))
            app.time.run(for: 20)
            #expect(company(app) == said.last)
            #expect(SleepWatch.isAsleep(steps: app.engine.stepCount - steps, in: 20))
            #expect(app.engine.board.ids.count == hatchling + 1)
            if hatchling == 2 {
                app.time.run(for: 50)
                said.append(company(app))
            }
        }
        #expect(said == [
            "the hen and her egg", "the hen and her hatchling", "the hen and her two hatchlings",
            "the hen, her two hatchlings and an egg", "the hen and her three hatchlings",
        ])

        // Sending her away and back leaves her alone.
        let arrivals = app.engine.arrivals
        app.engine.setPaused(true)
        app.engine.setPaused(false)
        app.time.run(for: 1)
        #expect(app.engine.board.ids.count == 1)
        #expect(company(app) == "the chicken alone" && app.engine.arrivals > arrivals)
    }

    @Test func `feathers are no eggs, and picking her again changes nothing`() throws {
        let app = PretendApp(core: RustSim.self)
        defer { app.preferences.remove() }
        app.engine.start()
        app.time.run(for: 3)
        let hen = try #require(app.shown.first?.place)
        app.mouse.move(to: CGPoint(x: hen.midX, y: hen.midY))
        for _ in 1...4 {
            app.mouse.click()
            app.time.run(for: 0.1)
        }
        #expect(app.engine.board.ids.count > 1 && company(app) == "the chicken alone")
        app.time.run(for: 75)
        #expect(company(app) == "the hen and her egg")
        app.engine.pick(app.engine.settings.chicken)
        app.time.run(for: 1)
        #expect(company(app) == "the hen and her egg")
    }

    @Test func `standing still is not sleep`() {
        #expect(!SleepWatch.isAsleep(steps: 0, in: 8))
        #expect(!SleepWatch.isAsleep(steps: -5, in: 8))
        #expect(SleepWatch.isAsleep(steps: 80, in: 8))
        #expect(SleepWatch.isAsleep(steps: 240, in: 8))
        #expect(!SleepWatch.isAsleep(steps: 480, in: 8))
        #expect(!SleepWatch.isAsleep([:]))
    }
}
