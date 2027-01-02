import CoreGraphics

/// The self-test's checks with more than one bird. With the real core they take
/// her eggs as they come, so they also pass in a copy that rests quickly.
extension SelfTest {
    /// Four birds, a shell and three bursts of two feathers is the most the core
    /// can show.
    static func eleven() throws {
        let sim = ScriptedSim(config: Config(seed: 0, pixelOrder: .bgra))
        var made: [PretendSurface] = []
        let board = PictureBoard {
            made.append(PretendSurface())
            return made[made.count - 1]
        }
        let space = DesktopSpace(screenToTheLeft.facts)
        func item(_ id: Int, _ turn: Int) -> ScriptedSim.Item {
            // From one screen to the other, a different way for each.
            let side = Float([168, 112, 112, 112, 75, 18][min(id, 5)])
            return ScriptedSim.Item(
                id: UInt32(id * 7 + 1),
                frame: Rect(
                    x: Float((id * 311 + turn * 97) % 3000) - 1400.3,
                    y: Float((id * 173 + turn * 41) % 900) + 0.6, w: side, h: side),
                changed: (id + turn).isMultiple(of: 3))
        }
        for turn in 0..<60 {
            sim.list = (0..<11).map { item(($0 * 3 + turn) % 11, turn) }
            // Some leave and come back.
            sim.list.removeLast(turn % 4)
            board.update(from: sim, in: space)
            let shown = sim.list.compactMap { board.surface(of: $0.id) as? PretendSurface }
            try expect(
                board.ids == sim.list.map(\.id).sorted() && shown.count == sim.list.count,
                "\(board.ids.count) pictures of \(sim.list.count)")
            try expect(isInOrder(shown), "stacked in the wrong order")
            try expect(
                shown.map(\.place) == sim.list.map { space.place(of: $0.frame) },
                "one is in the wrong place")
            try expect(
                made.filter { !$0.isRemoved }.count == sim.list.count, "a panel was left behind")
        }
    }

    static func firstEgg(_ core: any Sim.Type) throws {
        let app = PretendApp(core: core)
        defer { app.preferences.remove() }
        app.engine.start()
        app.time.run(for: 50)
        // An egg within half a minute is only for trying things out.
        try expect(app.shown.count == 1, "the app was built with quick rest")
        app.time.run(for: 20)
        try expect(app.shown.count == 2 && app.engine.hasEgg, "no egg after a minute")
    }

    /// Once the hen dashes off, her egg hatches soon and the hatchling follows.
    static func busyEgg(_ core: any Sim.Type) throws {
        let app = PretendApp(core: core)
        defer { app.preferences.remove() }
        app.engine.start()
        for _ in 1...70 where !app.engine.hasEgg { app.time.run(for: 1) }
        try expect(app.engine.hasEgg, "no egg after a rest")
        let laid = app.time.now
        // A mouse reports far more often than the screen refreshes.
        for report in 0..<2_500 where app.engine.hatchlings == 0 {
            let time = Double(report) / 250
            let corner = Int(time * 3) % 4
            app.mouse.move(
                to: CGPoint(
                    x: (corner % 3 == 0 ? 60 : 1380) + 20 * sin(time * 9),
                    y: (corner < 2 ? 60 : 840) + 20 * cos(time * 7)))
            if report % 200 == 0 { app.mouse.click() }
            if report % 310 == 0 { app.mouse.scroll(1) }
            app.time.run(for: 1.0 / 250)
        }
        try expect(app.engine.hatchlings == 1, "the egg has not hatched \(app.time.now - laid) s later")
        try expect(app.shown.count(where: \.hasVisiblePixels) >= 2, "the hatchling is not there")
        try expect(!app.engine.hasEgg, "the shell is still there")
        try expect(app.time.now - laid > 5, "hatched after only \(app.time.now - laid) s")
    }

    static func family(_ core: any Sim.Type) throws {
        WatchedSim.core = core
        let app = PretendApp(core: WatchedSim.self, desktop: DesktopSpace(oneScreen.facts))
        defer { app.preferences.remove() }
        app.engine.start()
        var watch = FamilyWatch()

        // One after the other, each while the ones before it sleep.
        for hatchlings in 1...3 {
            try watch.follow(app, for: 200) { app.engine.hasEgg }
            try expect(app.shown.count == hatchlings + 1, "\(app.shown.count) pictures with egg \(hatchlings)")
            try watch.follow(app, for: 100) { app.shown.count == hatchlings + 2 }
            try watch.follow(app, for: 5) { app.engine.hatchlings == hatchlings }
            try expect(app.shown.count == hatchlings + 1, "\(app.shown.count) pictures after hatching")
        }
        try watch.follow(app, for: 60) { app.engine.wait > 0.03 }
        try watch.follow(app, for: 2)
        let asleep = app.shown.map { (surface: $0, copies: $0.copies, moves: $0.moves) }
        try watch.follow(app, for: 3)
        for one in asleep {
            // Breathing alone needs about eight a second.
            try expect(one.surface.copies - one.copies > 80, "one has no letters rising")
            try expect(one.surface.moves == one.moves, "one moved in its sleep")
        }
        try watch.follow(app, for: 100)
        try expect(app.shown.count == 4 && !app.engine.hasEgg, "a fourth egg")
        try expect(watch.shifts >= 2, "only \(watch.shifts) hatchlings lay down")

        let orders = watch.orders
        let homes = app.shown.map(\.place)
        for tick in 1...600 {
            let angle = Double(tick) / 40
            app.mouse.move(to: CGPoint(x: 700 + 420 * cos(angle), y: 450 + 260 * sin(2 * angle)))
            try watch.follow(app, for: 1.0 / 60)
        }
        try expect(zip(homes, app.shown).allSatisfy { $0 != $1.place }, "one stayed behind")
        try expect(watch.orders > orders + 3, "none crossed another")

        // A click on her, for feathers.
        try watch.follow(app, for: 3)
        if let hen = app.engine.board.largest {
            app.mouse.move(to: CGPoint(x: Double(hen.x + hen.w / 2), y: 900 - Double(hen.y + hen.h * 0.6)))
            // Four quick ones startle her.
            for _ in 1...4 {
                app.mouse.click()
                try watch.follow(app, for: 0.1)
            }
        }
        try watch.follow(app, for: 1) { app.shown.count > 4 }
        try watch.follow(app, for: 2)

        app.engine.board.windowInFront = { _ in 7 }
        app.engine.windowsChanged()
        app.time.run(for: 0.2)
        try expect(app.shown.allSatisfy { $0.behind == 7 }, "one is in front of the picker")
        app.engine.board.windowInFront = nil
        app.engine.windowsChanged()
        app.time.run(for: 0.2)
        try expect(app.shown.allSatisfy { $0.behind == nil }, "one is still behind")

        try watch.follow(app, for: 5) { app.shown.count == 4 }
        for reason in [Engine.Absence.screensAsleep, .otherUser] {
            app.engine.setAbsent(reason, true)
            try expect(app.shown.isEmpty, "\(app.shown.count) pictures left while nobody can look")
            app.engine.setAbsent(reason, false)
            app.time.run(for: 0.2)
            try expect(app.shown.count == 4, "\(app.shown.count) of 4 came back")
            try expect(app.shown.allSatisfy(\.hasVisiblePixels), "one came back empty")
        }

        // Other screens, with the pointer on each of them in turn.
        for layout in [threeScreens, screenAbove, oneScreen] {
            app.desktop = DesktopSpace(layout.facts)
            app.engine.screensChanged()
            for facts in layout.facts {
                app.mouse.move(to: CGPoint(x: facts.frame.midX, y: facts.frame.midY))
                try watch.follow(app, for: 8)
                try expect(app.shown.count == 4, "\(app.shown.count) of 4 on other screens")
                try expect(
                    app.shown.allSatisfy { facts.frame.intersects($0.place ?? .zero) },
                    "one did not come along to another screen")
            }
        }
    }

    static func familyLeaves(_ core: any Sim.Type) throws {
        let ways: [(String, Int, (Engine) -> Void)] = [
            ("another was picked", 1, { $0.pick($0.catalog[$0.catalog.count - 1].id) }),
            ("she was paused", 0, { $0.setPaused(true) }),
            ("Floxxy quit", 0, { $0.shutDown() }),
        ]
        for (name, left, leave) in ways {
            let app = PretendApp(core: core)
            defer { app.preferences.remove() }
            app.engine.setSize(.small)
            app.engine.start()
            for _ in 1...400 where app.engine.hatchlings < 3 { app.time.run(for: 1) }
            try expect(app.shown.count == 4, "\(app.shown.count) pictures of a family of four")
            leave(app.engine)
            app.time.run(for: 0.2)
            try expect(app.shown.count == left, "\(app.shown.count) pictures after \(name)")
            try expect(app.engine.hatchlings == 0, "hatchlings are still counted after \(name)")
            guard left == 0 else { continue }
            app.engine.start()
            app.engine.setPaused(false)
            app.time.run(for: 0.2)
            if name == "she was paused" {
                try expect(app.shown.count == 1, "\(app.shown.count) pictures after a pause")
            }
        }
    }

    fileprivate static func isInOrder(_ surfaces: [PretendSurface]) -> Bool {
        surfaces.map(\.height) == surfaces.map(\.height).sorted()
    }
}

/// Looks after every step whether the panels show what the core listed, and how
/// they got there.
struct FamilyWatch {
    private struct Seen {
        let frame, inside, place: CGRect
        let copies: Int
        /// How far it went in the step before.
        let step: CGVector
    }
    private var last: [UInt32: Seen] = [:]
    private var order: [UInt32] = []
    private var steps = 0
    /// How often the pictures changed places from back to front.
    private(set) var orders = 0
    /// How often a picture shifted and was redrawn to make up for it.
    private(set) var shifts = 0

    /// Runs until something is so, or for the whole time if nothing is given.
    mutating func follow(
        _ app: PretendApp, for seconds: Double, until isDone: (() -> Bool)? = nil
    ) throws {
        for _ in 0..<Int((seconds * 60).rounded(.up)) {
            app.time.run(for: 1.0 / 60)
            try look(app)
            if isDone?() == true { return }
        }
        try SelfTest.expect(isDone == nil, "waited \(Int(seconds)) seconds in vain, with \(app.shown.count) pictures")
    }

    private mutating func look(_ app: PretendApp) throws {
        guard let sim = WatchedSim.latest, app.engine.stepCount != steps else { return }
        // More than one step since the last look says nothing about either.
        let isNext = app.engine.stepCount == steps + 1
        steps = app.engine.stepCount
        let listed = sim.listed
        let surfaces = listed.compactMap { app.engine.board.surface(of: $0.id) as? PretendSurface }
        try SelfTest.expect(
            surfaces.count == listed.count && app.shown.count == listed.count,
            "\(app.shown.count) pictures of \(listed.count)")
        try SelfTest.expect(SelfTest.isInOrder(surfaces), "stacked in the wrong order")
        if order.count == listed.count, order != listed.map(\.id) { orders += 1 }
        order = listed.map(\.id)

        var now: [UInt32: Seen] = [:]
        for (item, surface) in zip(listed, surfaces) {
            guard let frame = surface.frame, let inside = surface.picture, let place = surface.place
            else { throw SelfTest.Failure(reason: "a picture has no place") }
            try SelfTest.expect(
                place == app.desktop.place(of: item.frame) && frame.contains(place),
                "a picture is not where the core put it")
            let from = last[item.id]?.place ?? place
            let step = CGVector(dx: place.minX - from.minX, dy: place.minY - from.minY)
            now[item.id] = Seen(
                frame: frame, inside: inside, place: place, copies: surface.copies, step: step)
            guard isNext, let old = last[item.id], old.copies != surface.copies else { continue }
            // The core's own steps: 0.12 of the picture aside, 0.17 up or down. A
            // bird that runs can go as far, but not all at once and not just so.
            let aside = abs(place.minX - old.place.minX) / place.width
            let up = abs(place.minY - old.place.minY) / place.height
            let isSudden = hypot(step.dx - old.step.dx, step.dy - old.step.dy) > place.width / 10
            let isShift = isSudden && place.size == old.place.size && aside + up > 0.1
                && (aside < 0.005 || 0.11...0.13 ~= aside) && (up < 0.005 || 0.16...0.18 ~= up)
            if isShift { shifts += 1 }
            // Redrawn for a new place in its panel: then the panel must not move.
            // As it walks, a point or so inside its panel does not show.
            let isRedrawnForPlace = isShift || abs(inside.width - old.inside.width) >= 1
                || abs(inside.minX - old.inside.minX) >= 2 || abs(inside.minY - old.inside.minY) >= 2
            try SelfTest.expect(
                !isRedrawnForPlace || frame == old.frame,
                "a panel moved while its picture was redrawn for another place: \(old.frame) to \(frame)")
        }
        last = now
    }
}

/// The core, with a note of what it listed after each step.
nonisolated final class WatchedSim: Sim {
    nonisolated(unsafe) static var core: any Sim.Type = ScriptedSim.self
    nonisolated(unsafe) static var latest: WatchedSim?
    private let sim: any Sim

    var listed: [(id: UInt32, frame: Rect)] {
        (0..<sim.pictureCount()).map { (sim.picture($0).id, sim.picture($0).frame) }
    }

    init(config: Config) {
        sim = Self.core.init(config: config)
        Self.latest = self
    }

    static func catalog() -> [ChickenInfo] { core.catalog() }
    func chicken() -> ChickenId { sim.chicken() }
    func setChicken(_ id: ChickenId) { sim.setChicken(id) }
    func size() -> Size { sim.size() }
    func setSize(_ size: Size) { sim.setSize(size) }
    func setPaused(_ paused: Bool) { sim.setPaused(paused) }
    func paused() -> Bool { sim.paused() }
    func setQuickRest(_ quick: Bool) { sim.setQuickRest(quick) }
    func step(_ input: Input) -> Step { sim.step(input) }
    func pictureCount() -> Int { sim.pictureCount() }
    func picture(_ index: Int) -> Picture { sim.picture(index) }
    func takeCue() -> Cue? { sim.takeCue() }
    static func preview(id: ChickenId, time: Float, boxPx: Int, order: PixelOrder) -> [UInt8] {
        core.preview(id: id, time: time, boxPx: boxPx, order: order)
    }
}
