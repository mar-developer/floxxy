import AppKit

/// Runs the app's own code with nothing on screen, no sound and none of the
/// user's settings touched. Started with `Floxxy --self-test`.
enum SelfTest {
    struct Failure: Error {
        let reason: String
    }

    static func run(core: any Sim.Type) -> Bool {
        var checks: [(String, () throws -> Void)] = [
            ("stepping: follows the screen while moving, then rests", { try stepping(core) }),
            ("stepping: a sleeping chicken is stepped thirty times a second", { try resting(core) }),
            ("stepping: input ends a rest at the next refresh", { try waking(core) }),
            ("input: a click between two steps reaches the core once", quickClick),
            ("pictures: made, updated, moved and removed", pictures),
            ("pictures: pausing clears the screen, resuming fills it", { try pausing(core) }),
            ("pictures: nothing stays up while nobody can see it", { try absence(core) }),
            ("pictures: the chicken goes behind the picker and comes back", { try covering(core) }),
            ("pictures: eleven at once, on two kinds of screen", eleven),
            ("pictures: in screenshots only when the user wants them", { try screenshots(core) }),
            ("family: the first egg takes a minute", { try firstEgg(core) }),
            ("family: an egg hatches soon after the hen leaves it", { try busyEgg(core) }),
            ("family: a hen and three hatchlings, hatching, asleep and running", { try family(core) }),
            ("family: all four go when she does", { try familyLeaves(core) }),
            ("coordinates: one screen", { try coordinates(oneScreen) }),
            ("coordinates: a sharper screen to the left", { try coordinates(screenToTheLeft) }),
            ("coordinates: a screen above", { try coordinates(screenAbove) }),
            ("coordinates: three screens, three scales", { try coordinates(threeScreens) }),
            ("settings: saved and read back", { try settings(core) }),
            ("settings: nonsense on disk is ignored", { try damagedSettings(core) }),
            ("sound: every cue has its clip, volume and mute hold", sound),
            ("menu: the right items in the right order", menu),
            ("panel: takes no focus, no clicks, casts no shadow", panel),
            ("picker: every chicken can be drawn", { try previews(core) }),
        ]
        // Only the finished app has its clips with it.
        if Bundle.main.bundleURL.pathExtension == "app" {
            checks.append(("sound: every clip is in the app and opens", clipsInTheApp))
            checks.append(("icon: the app and the menu bar have theirs", icons))
        }
        var failures = 0
        for (name, check) in checks {
            do {
                try check()
                print("ok      \(name)")
            } catch let failure as Failure {
                failures += 1
                print("FAILED  \(name): \(failure.reason)")
            } catch {
                failures += 1
                print("FAILED  \(name): \(error)")
            }
        }
        print("\(checks.count - failures) of \(checks.count) checks passed")
        return failures == 0
    }

    static func expect(_ condition: Bool, _ reason: @autoclosure () -> String) throws {
        if !condition { throw Failure(reason: reason()) }
    }

    // MARK: Stepping

    /// Long enough for any chicken to give up waiting and fall asleep, which
    /// takes most of a minute.
    private static let longRest = 120.0

    /// The app with a chick in it. Chicks are small, so they are drawn fastest,
    /// and a long rest is thousands of pictures.
    private static func appWithChick(_ core: any Sim.Type) -> PretendApp {
        let app = PretendApp(core: core)
        if let chick = app.engine.catalog.first(where: { $0.body == .chick }) {
            app.engine.pick(chick.id)
        }
        return app
    }

    private static func stepping(_ core: any Sim.Type) throws {
        let app = appWithChick(core)
        defer { app.preferences.remove() }
        app.engine.start()
        try expect(app.shown.count >= 1, "no picture after the first step")
        app.mouse.move(to: CGPoint(x: 100, y: 100))
        app.time.run(for: 0.1)
        try expect(app.engine.state == .moving, "not in time with the screen during a chase")
        let before = app.engine.stepCount
        app.time.run(for: 0.5)
        let steps = app.engine.stepCount - before
        try expect((28...32).contains(steps), "\(steps) steps in half a second at 60 a second")
        app.time.run(for: longRest)
        try expect(app.time.frames.interval > 0.03, "still at full speed after a long rest")
    }

    private static func resting(_ core: any Sim.Type) throws {
        let app = appWithChick(core)
        defer { app.preferences.remove() }
        app.engine.start()
        app.time.run(for: longRest)
        let before = app.engine.stepCount
        app.time.run(for: 60)
        let steps = app.engine.stepCount - before
        // What the core asks for while letters rise from a sleeper.
        try expect((1790...1810).contains(steps), "\(steps) steps in a minute of sleep")
    }

    private static func waking(_ core: any Sim.Type) throws {
        let app = appWithChick(core)
        defer { app.preferences.remove() }
        app.engine.start()
        let inputs: [(String, () -> Void)] = [
            ("moving the pointer", { app.mouse.move(to: CGPoint(x: 90, y: 90)) }),
            ("a click", { app.mouse.click() }),
            ("the wheel", { app.mouse.scroll(1) }),
        ]
        for (name, act) in inputs {
            app.time.run(for: longRest)
            let before = app.engine.stepCount
            act()
            try expect(app.engine.stepCount == before, "\(name) did not wait for the screen")
            app.time.run(for: 1.0 / 60)
            try expect(
                app.engine.stepCount - before == 1,
                "\(name) led to \(app.engine.stepCount - before) steps in one refresh")
        }
    }

    private static func quickClick() throws {
        let app = PretendApp(core: ScriptedSim.self)
        defer { app.preferences.remove() }
        guard let sim = ScriptedSim.latest else { throw Failure(reason: "there is no core") }
        app.engine.start()
        app.time.run(for: 0.25)
        let before = sim.inputs.count
        // Down and up again before the core is stepped.
        app.mouse.click()
        app.mouse.scroll(1.5)
        app.mouse.scroll(-0.5)
        app.time.run(for: 1)
        let after = sim.inputs[before...]
        try expect(after.first?.pressed == .left, "the next step did not get the click")
        try expect(after.first?.held == [], "the button is still held")
        try expect(after.first?.scroll == 1, "the wheel gave \(after.first?.scroll ?? 0)")
        try expect(
            after.dropFirst().allSatisfy { $0.pressed == [] && $0.scroll == 0 },
            "the core got the same input twice")
    }

    // MARK: Pictures

    private static func pictures() throws {
        let sim = ScriptedSim(config: Config(seed: 0, pixelOrder: .rgba))
        var made: [PretendSurface] = []
        var commits = 0
        let board = PictureBoard(commit: { commits += 1 }) {
            made.append(PretendSurface())
            return made[made.count - 1]
        }
        let chicken = Rect(x: 100, y: 50, w: 40, h: 30)

        sim.list = [ScriptedSim.Item(id: 1, frame: chicken, changed: true)]
        board.update(from: sim, in: .pretend)
        try expect(board.ids == [1] && made.count == 1, "no surface was made")
        try expect(
            made[0].place == CGRect(x: 100, y: 820, width: 40, height: 30),
            "placed at \(String(describing: made[0].place))")

        sim.list = [ScriptedSim.Item(id: 1, frame: chicken, changed: false)]
        board.update(from: sim, in: .pretend)
        try expect(
            made[0].copies == 1 && made[0].moves == 1 && made[0].stacks == 1 && commits == 1,
            "did work when nothing had changed")

        var moved = chicken
        moved.x = 130
        sim.list = [
            ScriptedSim.Item(id: 1, frame: moved, changed: false),
            ScriptedSim.Item(id: 9, frame: chicken, changed: true),
        ]
        board.update(from: sim, in: .pretend)
        try expect(made[0].place?.minX == 130 && made[0].copies == 1, "a move went wrong")
        try expect(commits == 2, "the move was not shown")
        try expect(board.ids == [1, 9], "the second picture is missing")

        try expect(made[1].height > made[0].height, "the last picture listed is not in front")

        // An egg behind the hen, a hatchling in front of her, and a feather.
        sim.list = [9, 1, 12, 13].map { ScriptedSim.Item(id: $0, frame: chicken, changed: false) }
        board.update(from: sim, in: .pretend)
        try expect(board.ids == [1, 9, 12, 13], "there are \(board.ids.count) pictures of four")
        let heights = [made[1], made[0], made[2], made[3]].map(\.height)
        try expect(heights == heights.sorted(), "stacked in the wrong order")

        // The hen steps behind the egg, and not a pixel changes.
        let copies = made.map(\.copies)
        sim.list = [1, 9, 12, 13].map { ScriptedSim.Item(id: $0, frame: chicken, changed: false) }
        board.update(from: sim, in: .pretend)
        try expect(made.map(\.height) == made.map(\.height).sorted(), "the new order was not followed")
        try expect(made.map(\.copies) == copies, "copied pixels that had not changed")

        // The picker covers the hen only, and the egg touches her.
        var far = chicken
        far.x += 900
        sim.list = [1, 9, 12].map {
            ScriptedSim.Item(id: $0, frame: $0 == 12 ? far : chicken, changed: false)
        }
        sim.list[1].frame.x += chicken.w / 2
        let hen = made[0].place ?? .zero
        func cover(_ number: Int, _ frame: CGRect) -> Cover.Window {
            Cover.Window(number: number, frame: frame) { [] }
        }
        let onHen = cover(7, CGRect(x: hen.minX - 90, y: hen.minY, width: 100, height: hen.height))
        board.windowInFront = { Cover.window(for: $0, among: [onHen]) }
        board.update(from: sim, in: .pretend)
        try expect(
            made[0].behind == 7 && made[1].behind == 7 && made[2].behind == nil,
            "pictures that touch were pulled apart")

        // The picker reaches under the hen and About under the egg only.
        let end = made[1].place?.maxX ?? 0
        let onEgg = cover(8, CGRect(x: end - 10, y: hen.minY, width: 100, height: hen.height))
        for (windows, back) in [
            ([onHen, onEgg], 8), ([onEgg, onHen], 7), ([onHen], 7), ([onEgg], 8), ([], nil),
        ] {
            board.windowInFront = windows.isEmpty ? nil : { Cover.window(for: $0, among: windows) }
            board.update(from: sim, in: .pretend)
            try expect(
                made[0].behind == back && made[1].behind == back,
                "two that touch went behind different windows")
            try expect(made[0].height < made[1].height, "they changed places")
            try expect(made[2].behind == nil, "a picture far away went along")
        }

        sim.list = [ScriptedSim.Item(id: 9, frame: chicken, changed: true)]
        board.update(from: sim, in: .pretend)
        try expect(made[0].isRemoved && board.ids == [9], "a picture outlived its id")
        try expect(made[1].copies == 2, "changed pixels were not copied")
        let moves = made[1].moves
        board.forgetPlaces()
        board.update(from: sim, in: .pretend)
        try expect(made[1].moves == moves + 1, "not put back after a change of screens")

        board.removeAll()
        try expect(made.allSatisfy(\.isRemoved) && board.ids.isEmpty, "something was left behind")
    }

    private static func pausing(_ core: any Sim.Type) throws {
        let app = PretendApp(core: core)
        defer { app.preferences.remove() }
        app.engine.start()
        app.time.run(for: 2)
        app.engine.setPaused(true)
        try expect(app.shown.isEmpty, "\(app.shown.count) pictures left while paused")
        try expect(app.engine.state == .stopped && !app.mouse.isListening, "still busy while paused")
        let before = app.engine.stepCount
        app.time.run(for: 60)
        try expect(app.engine.stepCount == before, "stepped while paused")
        app.engine.setPaused(false)
        try expect(!app.shown.isEmpty, "nothing came back")
        try expect(app.shown.allSatisfy(\.hasVisiblePixels), "came back empty")
    }

    private static func absence(_ core: any Sim.Type) throws {
        let app = appWithChick(core)
        defer { app.preferences.remove() }
        app.engine.start()
        app.time.run(for: 1)
        func isGone() -> Bool {
            app.shown.isEmpty && app.engine.state == .stopped && !app.mouse.isListening
        }
        func isBack() -> Bool {
            app.shown.count == 1 && app.shown.allSatisfy(\.hasVisiblePixels)
                && app.engine.state != .stopped && app.mouse.isListening
        }
        let reasons: [Engine.Absence] = [.screensAsleep, .otherUser]
        for (first, second) in [(reasons[0], reasons[1]), (reasons[1], reasons[0])] {
            let stops = app.player.stops
            app.engine.setAbsent(first, true)
            try expect(isGone(), "still there after the first reason to go")
            try expect(app.player.stops > stops, "a sound may still be playing")
            app.engine.setAbsent(second, true)
            app.engine.setAbsent(first, false)
            try expect(isGone(), "back while there is still a reason to be away")
            app.engine.setAbsent(second, false)
            try expect(isBack(), "did not come back")
        }
        let screens = app.desktop
        app.desktop = DesktopSpace([])
        app.engine.screensChanged()
        try expect(isGone(), "still there without a screen")
        app.engine.setAbsent(.screensAsleep, true)
        app.engine.setAbsent(.screensAsleep, false)
        try expect(isGone(), "woke up without a screen")
        app.desktop = screens
        app.engine.screensChanged()
        try expect(isBack(), "did not come back with the screen")
    }

    private static func covering(_ core: any Sim.Type) throws {
        let app = appWithChick(core)
        defer { app.preferences.remove() }
        app.engine.start()
        app.time.run(for: 1)
        let picker = CGRect(x: 0, y: 0, width: 4000, height: 4000)
        let isUp = PretendFlag()
        app.engine.board.windowInFront = { places in
            isUp.isSet && places.contains { $0.intersects(picker) } ? 7 : nil
        }
        try expect(app.shown[0].behind == nil, "behind a window that is not there")
        for isOpen in [true, false] {
            isUp.isSet = isOpen
            app.engine.windowsChanged()
            app.time.run(for: 1.0 / 60)
            try expect(
                app.shown[0].behind == (isOpen ? 7 : nil),
                isOpen ? "in front of the picker" : "still behind the closed picker")
        }
    }

    private static func icons() throws {
        try expect(Bundle.main.image(forResource: "Floxxy.icns") != nil, "the app has no icon")
        try expect(MenuBarIcon.image?.representations.count == 3, "the menu bar has no icon")
    }

    // MARK: Coordinates

    struct Layout {
        var facts: [ScreenFacts]
        /// The same screens as the core should see them.
        var expected: [Screen]
        /// Spots in AppKit's coordinates, and where they are for the core.
        var points: [(CGPoint, Point)]
    }

    static let oneScreen = Layout(
        facts: [ScreenFacts(frame: CGRect(x: 0, y: 0, width: 1440, height: 900), scale: 2)],
        expected: [
            Screen(frame: Rect(x: 0, y: 0, w: 1440, h: 900), unitsPerPoint: 1, pixelsPerUnit: 2)
        ],
        points: [
            (CGPoint(x: 0, y: 900), Point(x: 0, y: 0)),
            (CGPoint(x: 1440, y: 0), Point(x: 1440, y: 900)),
            (CGPoint(x: 10.5, y: 899), Point(x: 10.5, y: 1)),
        ])

    static let screenToTheLeft = Layout(
        facts: [
            ScreenFacts(frame: CGRect(x: 0, y: 0, width: 1920, height: 1080), scale: 1),
            ScreenFacts(frame: CGRect(x: -1512, y: 98, width: 1512, height: 982), scale: 2),
        ],
        expected: [
            Screen(frame: Rect(x: 0, y: 0, w: 1920, h: 1080), unitsPerPoint: 1, pixelsPerUnit: 1),
            Screen(frame: Rect(x: -1512, y: 0, w: 1512, h: 982), unitsPerPoint: 1, pixelsPerUnit: 2),
        ],
        points: [(CGPoint(x: -1512, y: 1080), Point(x: -1512, y: 0))])

    static let screenAbove = Layout(
        facts: [
            ScreenFacts(frame: CGRect(x: 0, y: 0, width: 1512, height: 982), scale: 2),
            ScreenFacts(frame: CGRect(x: -200, y: 982, width: 2560, height: 1440), scale: 1),
        ],
        expected: [
            Screen(frame: Rect(x: 0, y: 0, w: 1512, h: 982), unitsPerPoint: 1, pixelsPerUnit: 2),
            Screen(
                frame: Rect(x: -200, y: -1440, w: 2560, h: 1440), unitsPerPoint: 1, pixelsPerUnit: 1),
        ],
        points: [(CGPoint(x: 0, y: 983), Point(x: 0, y: -1))])

    static let threeScreens = Layout(
        facts: [
            ScreenFacts(frame: CGRect(x: 0, y: 0, width: 1728, height: 1117), scale: 2),
            ScreenFacts(frame: CGRect(x: 1728, y: -300, width: 1920, height: 1080), scale: 1),
            ScreenFacts(frame: CGRect(x: -1080, y: 200, width: 1080, height: 1920), scale: 1.5),
        ],
        expected: [
            Screen(frame: Rect(x: 0, y: 0, w: 1728, h: 1117), unitsPerPoint: 1, pixelsPerUnit: 2),
            Screen(
                frame: Rect(x: 1728, y: 337, w: 1920, h: 1080), unitsPerPoint: 1, pixelsPerUnit: 1),
            Screen(
                frame: Rect(x: -1080, y: -1003, w: 1080, h: 1920), unitsPerPoint: 1,
                pixelsPerUnit: 1.5),
        ],
        points: [(CGPoint(x: 1728, y: -300), Point(x: 1728, y: 1417))])

    static func coordinates(_ layout: Layout) throws {
        let space = DesktopSpace(layout.facts)
        try expect(space.screens == layout.expected, "screens came out as \(space.screens)")
        for (appKit, core) in layout.points {
            let result = space.point(fromAppKit: appKit)
            try expect(result == core, "\(appKit) became \(result), not \(core)")
        }
        // A picture in the middle of each screen has to land on that screen.
        for (index, screen) in space.screens.enumerated() {
            let picture = Rect(
                x: screen.frame.x + screen.frame.w / 2, y: screen.frame.y + screen.frame.h / 2,
                w: 40, h: 40)
            let place = space.place(of: picture)
            try expect(
                layout.facts[index].frame.contains(place), "a picture on screen \(index) went astray")
            try expect(
                space.screenIndex(at: Point(x: picture.x, y: picture.y)) == index,
                "screen \(index) was not recognised")
        }
    }

    private static func screenshots(_ core: any Sim.Type) throws {
        let app = PretendApp(core: core)
        defer { app.preferences.remove() }
        func expectAll(_ wanted: Bool, _ engine: Engine, _ run: String) throws {
            for _ in 1...90 where !engine.hasEgg { app.time.run(for: 1) }
            try expect(engine.hasEgg && app.shown.count == 2, "\(run): \(app.shown.count) pictures")
            try expect(app.shown.allSatisfy { $0.inScreenshots == wanted }, "\(run): not \(wanted)")
            try expect(
                !app.surfaces.contains(where: \.wasStackedUntold), "\(run): one was shown too early")
        }
        app.engine.start()
        try expectAll(false, app.engine, "at first")
        app.engine.setInScreenshots(true)
        try expectAll(true, app.engine, "switched on")
        app.engine.setInScreenshots(false)
        try expectAll(false, app.engine, "switched off")
        app.engine.setInScreenshots(true)
        // Panels made after a pause, and those of the next run, follow it too.
        app.engine.setPaused(true)
        app.engine.setPaused(false)
        // She lays once a rest, and only the mouse ends this one.
        app.mouse.move(to: CGPoint(x: 300, y: 300))
        try expectAll(true, app.engine, "after a pause")
        app.engine.shutDown()
        let again = app.makeEngine(core: core)
        again.start()
        try expectAll(true, again, "next run")
        again.setInScreenshots(false)
        again.shutDown()
        let last = app.makeEngine(core: core)
        last.start()
        try expectAll(false, last, "last run")
    }

    // MARK: Settings, sound and menu

    private static func settings(_ core: any Sim.Type) throws {
        let app = PretendApp(core: core)
        defer { app.preferences.remove() }
        let first = app.engine.settings
        try expect(
            first.soundsOn && !first.startAtLogin && !first.inScreenshots, "wrong settings on first run")
        app.engine.pick(app.engine.catalog[app.engine.catalog.count - 1].id)
        app.engine.setSize(.large)
        app.engine.setSoundsOn(false)
        app.engine.setInScreenshots(true)
        app.engine.setVolume(0.9)
        app.engine.setVolume(0.25)
        try expect(app.preferences.defaults.object(forKey: "volume") as? Double != 0.25,
            "every volume of a drag is written down")
        app.engine.volumeSettled()
        try expect(app.preferences.defaults.object(forKey: "volume") as? Double == 0.25,
            "the volume was not written down when the slider was let go")
        app.engine.setPaused(true)
        app.engine.rememberStartAtLogin(true)
        // As an earlier version left it.
        app.preferences.defaults.set(true, forKey: "paused")
        let again = app.makeEngine(core: core)
        let next = again.settings
        try expect(next == app.engine.settings, "came back as \(next)")
        try expect(next != first, "nothing was changed")
        try expect(
            app.preferences.defaults.object(forKey: "paused") == nil, "a pause is still written down")
        again.start()
        try expect(again.state != .stopped && !app.shown.isEmpty, "came back paused")
    }

    private static func damagedSettings(_ core: any Sim.Type) throws {
        let app = PretendApp(core: core)
        defer { app.preferences.remove() }
        let defaults = app.preferences.defaults
        defaults.set(9999, forKey: "chicken")
        defaults.set("enormous", forKey: "size")
        defaults.set(40.0, forKey: "volume")
        let settings = app.makeEngine(core: core).settings
        try expect(settings.chicken == app.engine.settings.chicken, "picked an unknown chicken")
        try expect(settings.size == .medium, "size became \(settings.size)")
        try expect(settings.volume == 1, "volume became \(settings.volume)")
    }

    private static func sound() throws {
        let names = Sound.allCases.map(\.clipName)
        try expect(
            names == ["cluck", "peck", "squawk", "flap", "crow", "cheep", "coo", "egg-pop"],
            "clip names are \(names)")

        let folder = FileManager.default.temporaryDirectory
            .appending(path: "floxxy-self-test-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: folder) }
        try Data().write(to: folder.appending(path: "cluck.wav"))
        try Data().write(to: folder.appending(path: "egg-pop.m4a"))

        let player = PretendPlayer()
        let board = SoundBoard(library: ClipLibrary(folders: [folder]), player: player)
        board.volume = 0.5
        for sound in Sound.allCases { board.play(Cue(sound: sound, gain: 0.5)) }
        try expect(
            player.played.map(\.name) == ["cluck.wav", "egg-pop.m4a"],
            "played \(player.played.map(\.name))")
        try expect(player.played.allSatisfy { $0.volume == 0.25 }, "wrong volume")
        board.isOn = false
        board.play(Cue(sound: .cluck, gain: 1))
        board.playSample()
        try expect(player.played.count == 2, "played while muted")
    }

    /// Opens the clips and plays none of them.
    private static func clipsInTheApp() throws {
        let unusable = ClipLibrary(bundle: .main).unusable().map(\.clipName)
        try expect(unusable.isEmpty, "missing or broken: \(unusable)")
    }

    private static func menu() throws {
        let actions = PretendMenuActions()
        let menu = StatusMenu(actions: actions, hotKey: .standard, options: DisplayOptions())
        let titles = menu.menu.items.map { $0.isSeparatorItem ? "-" : $0.title }
        try expect(
            titles == [
                "Sounds", "Volume", "-", "Pick a chicken…", "Size", "Pause", "Show in screenshots",
                "Start at login", "-",
                "About Floxxy", "Quit",
            ], "the menu reads \(titles)")
        try expect(menu.menu.items[3].badge?.stringValue == "Ruby", "the chicken is not named")
        try expect(menu.sounds.isOn && !menu.screenshots.isOn && !menu.login.isOn, "the switches are wrong")
        try expect(menu.size.chosen == .medium, "the size is wrong")
        try expect(menu.volume.slider.floatValue == 0.7, "the volume is wrong")
        let pause = menu.menu.items[5]
        try expect(
            pause.keyEquivalent == "f"
                && pause.keyEquivalentModifierMask == [.control, .option, .command],
            "the shortcut is not shown")
        for index in [3, 5, 9, 10] { press(menu.menu.items[index]) }
        for row in [menu.sounds, menu.screenshots, menu.login] { _ = row.accessibilityPerformPress() }
        menu.size.pick(.large)
        menu.volume.slider.floatValue = 0.25
        _ = menu.volume.slider.sendAction(menu.volume.slider.action, to: menu.volume)
        menu.volume.onRelease()
        try expect(
            actions.calls == [
                "picker", "pause", "about", "quit", "sounds off", "screenshots on", "login", "size large", "volume",
                "volume settled",
            ], "the items did \(actions.calls)")
        try expect(actions.menuState.volume == 0.25, "the slider sets the wrong volume")
        menu.refresh()
        try expect(pause.state == .on, "a paused chicken is not ticked as paused")
        try expect(!menu.sounds.isOn && menu.screenshots.isOn && menu.login.isOn, "the switches did not follow")
    }

    /// What AppKit does when an item is picked, without needing a running app.
    static func press(_ item: NSMenuItem) {
        guard let action = item.action else { return }
        _ = item.target?.perform(action, with: item)
    }

    // MARK: Panel and picker

    /// Makes a real panel and never shows it.
    private static func panel() throws {
        let panel = FloatingPanel()
        try expect(panel.ignoresMouseEvents, "takes clicks")
        try expect(!panel.canBecomeKey && !panel.canBecomeMain, "can take focus")
        try expect(!panel.hasShadow && !panel.isOpaque, "is not see-through")
        try expect(panel.level > .mainMenu, "sits too low")
        try expect(!panel.hidesOnDeactivate && !panel.canHide, "would hide with the app")
        try expect(
            panel.collectionBehavior.isSuperset(of: [.canJoinAllSpaces, .fullScreenAuxiliary]),
            "stays behind on one Space")
        panel.show(inScreenshots: false)
        try expect(panel.sharingType == .none, "would be in a screenshot")
        panel.show(inScreenshots: true)
        try expect(panel.sharingType == .readOnly, "would be missing from a screenshot")
        try expect(!panel.isVisible, "is on screen")
    }

    private static func previews(_ core: any Sim.Type) throws {
        let catalog = core.catalog()
        try expect(!catalog.isEmpty, "there are no chickens")
        for chicken in catalog {
            let pixels = core.preview(id: chicken.id, time: 0.4, boxPx: 48, order: .rgba)
            try expect(pixels.count == 48 * 48 * 4, "\(chicken.name) is the wrong size")
            try expect(
                stride(from: 3, to: pixels.count, by: 4).contains { pixels[$0] > 0 },
                "\(chicken.name) is invisible")
        }
    }
}

final class PretendFlag { var isSet = false }

/// Lists whatever pictures it is told to, and remembers its input.
nonisolated final class ScriptedSim: Sim {
    struct Item {
        var id: UInt32
        var frame: Rect
        var changed: Bool
    }

    /// The one made last, for tests that hand the type to an engine.
    nonisolated(unsafe) static var latest: ScriptedSim?

    var list: [Item] = []
    /// Everything it was stepped with.
    var inputs: [Input] = []
    var nextIn: Float = 0.1
    private let pixels = UnsafeMutableRawBufferPointer.allocate(byteCount: 16, alignment: 16)

    init(config: Config) {
        pixels.initializeMemory(as: UInt8.self, repeating: 255)
        Self.latest = self
    }
    deinit { pixels.deallocate() }

    static func catalog() -> [ChickenInfo] { [] }
    func chicken() -> ChickenId { ChickenId(0) }
    func setChicken(_ id: ChickenId) {}
    func size() -> Size { .medium }
    func setSize(_ size: Size) {}
    func setPaused(_ paused: Bool) {}
    func paused() -> Bool { false }
    func setQuickRest(_ quick: Bool) {}
    func step(_ input: Input) -> Step {
        inputs.append(input)
        return Step(nextIn: nextIn)
    }
    func pictureCount() -> Int { list.count }

    func picture(_ index: Int) -> Picture {
        let item = list[index]
        return Picture(
            id: item.id, x: item.frame.x, y: item.frame.y, w: item.frame.w, h: item.frame.h,
            widthPx: 2, heightPx: 2, pixels: UnsafeRawBufferPointer(pixels),
            changed: item.changed)
    }

    func takeCue() -> Cue? { nil }
    static func preview(id: ChickenId, time: Float, boxPx: Int, order: PixelOrder) -> [UInt8] { [] }
}
