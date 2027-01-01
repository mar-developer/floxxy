import AppKit
import Carbon.HIToolbox
import SwiftUI
import Testing
import Watching

import FloxxyCore
@testable import FloxxyKit

/// The same numbers every time.
struct Dice: RandomNumberGenerator {
    var state: UInt64
    mutating func next() -> UInt64 {
        state = state &* 6_364_136_223_846_793_005 &+ 1_442_695_040_888_963_407
        return state ^ (state >> 29)
    }
}

@MainActor
struct AppTests {
    @Test func `the self-test passes`() {
        #expect(SelfTest.run(core: RustSim.self))
    }

    @Test func `settings apply to the chicken on screen`() throws {
        let app = PretendApp(core: RustSim.self)
        defer { app.preferences.remove() }
        app.engine.start()
        let before = try #require(app.shown.first)
        let width = before.picture?.width ?? 0
        app.engine.setSize(.large)
        app.time.run(for: 0.02)
        #expect((before.picture?.width ?? 0) > width)
        let ruby = before.pixels
        app.engine.pick(ChickenId(5))
        app.time.run(for: 0.02)
        let after = try #require(app.shown.first)
        #expect(app.shown.count == 1 && after.hasVisiblePixels && after.pixels != ruby)
        app.engine.pick(ChickenId(500))
        #expect(app.engine.settings.chicken == ChickenId(5))
    }

    @Test func `the picture is drawn for the screen it is on`() throws {
        let app = PretendApp(core: RustSim.self, desktop: DesktopSpace(SelfTest.screenAbove.facts))
        defer { app.preferences.remove() }
        var screens: [Int] = []
        app.engine.onScreenChange = { screens.append($0) }
        app.engine.start()
        app.mouse.move(to: CGPoint(x: 700, y: 1600))
        app.time.run(for: 10)
        #expect(screens == [0, 1])
        let frame = try #require(app.shown.first?.place)
        #expect(SelfTest.screenAbove.facts[1].frame.contains(frame))
    }

    @Test func `a change of screens is taken in while the chicken sleeps`() throws {
        let app = PretendApp(core: RustSim.self)
        defer { app.preferences.remove() }
        app.engine.start()
        // After she falls asleep and before she lays.
        app.time.run(for: 55)
        #expect(SleepWatch.isAsleep(["wait": Double(app.engine.wait)]))
        let before = try #require(app.shown.first?.place)
        app.desktop = DesktopSpace([
            ScreenFacts(frame: CGRect(x: 0, y: 0, width: 1440, height: 1000), scale: 1)
        ])
        app.engine.screensChanged()
        app.time.run(for: 0.02)
        #expect(app.shown.first?.place != before)
    }

    /// Runs, naps in corners, feathers and new screens, with a full family.
    @Test(arguments: 0..<3) func `no bird hops when it falls asleep or wakes`(life: Int) throws {
        WatchedSim.core = RustSim.self
        let app = PretendApp(
            core: WatchedSim.self,
            desktop: DesktopSpace([SelfTest.screenToTheLeft, SelfTest.screenAbove][life % 2].facts))
        defer { app.preferences.remove() }
        WatchedSim.latest?.setQuickRest(true)
        app.engine.setSize([.small, .medium, .large][life])
        app.engine.start()
        var watch = FamilyWatch()
        try watch.follow(app, for: 100) { app.engine.hatchlings == 3 }
        var dice = Dice(state: UInt64(life + 1))
        for _ in 1...6 {
            let screen = app.desktop.facts.randomElement(using: &dice)!.frame
            // Often a corner, where letters need room beside the bird.
            let spot: [CGFloat] = [0.01, 0.01, 0.5, 0.99, 0.99]
            let place = CGPoint(
                x: screen.minX + screen.width * spot.randomElement(using: &dice)!,
                y: screen.minY + screen.height * spot.randomElement(using: &dice)!)
            app.mouse.move(to: place)
            if Bool.random(using: &dice) { app.mouse.click() }
            try watch.follow(app, for: [2, 5, 28, 30].randomElement(using: &dice)!)
        }
        #expect(app.shown.count >= 4 && watch.shifts >= 4, "\(watch.shifts) shifts")
    }

    /// Her picture shifts, and shifts back on the step right after: no step
    /// without a shift comes between, or her panel is new. In every corner,
    /// where letters need room beside her, in every size and on both kinds of screen.
    @Test(arguments: 0..<12) func `the panel stays when she wakes on the next step`(life: Int) throws {
        WatchedSim.core = RustSim.self
        let screen = CGRect(x: 0, y: 0, width: 1440, height: 900)
        let (corner, size) = (life % 4, Size.allCases[life / 4])
        let scale: CGFloat = (life + life / 4).isMultiple(of: 2) ? 1 : 2
        let app = PretendApp(
            core: WatchedSim.self, desktop: DesktopSpace([ScreenFacts(frame: screen, scale: scale)]))
        defer { app.preferences.remove() }
        WatchedSim.latest?.setQuickRest(true)
        app.engine.setSize(size)
        let edges = screen.insetBy(dx: 8, dy: 8)
        let nook = CGPoint(
            x: corner % 2 == 0 ? edges.minX : edges.maxX, y: corner < 2 ? edges.minY : edges.maxY)
        app.mouse.move(to: nook)
        app.engine.start()

        /// Runs to the next step, and not one further.
        func step() {
            let count = app.engine.stepCount
            while app.engine.stepCount == count { app.time.run(for: 1.0 / 240) }
        }
        func run(until isReady: () -> Bool) throws {
            for _ in 1...20_000 where !isReady() { step() }
            try #require(isReady())
        }
        func wake(_ when: String) throws {
            let hen = try #require(WatchedSim.latest?.listed.max { $0.frame.w < $1.frame.w }?.id)
            let surface = try #require(app.engine.board.surface(of: hen) as? PretendSurface)
            let (panel, place, copies) = (surface.frame, try #require(surface.place), surface.copies)
            app.mouse.move(to: CGPoint(x: 720, y: 450))
            step()
            let now = try #require(surface.place)
            let shift = hypot(now.minX - place.minX, now.minY - place.minY)
            #expect(surface.copies > copies && shift > place.width / 10, "she did not shift \(when)")
            #expect(surface.frame == panel, "her panel moved \(when)")
            app.mouse.move(to: nook)
        }

        try run { app.engine.hatchlings == 1 && app.engine.hasEgg }
        try wake("after the second egg")

        // New panels, or the same ones placed anew. Only the first nap is sure
        // to need a shift: it depends on where the hatchlings lie down.
        try run { app.engine.hatchlings == 3 && app.engine.wait > 0.03 }
        let count = app.engine.stepCount
        if (life / 2).isMultiple(of: 2) {
            app.engine.setAbsent(.screensAsleep, true)
            app.engine.setAbsent(.screensAsleep, false)
        } else {
            app.engine.screensChanged()
        }
        if app.engine.stepCount == count { step() }
        try wake("after a rest in a new place")
    }

    /// A smaller picture has its corner elsewhere, though the bird has not gone
    /// anywhere. Each life has another size, hatchling or screen.
    @Test(arguments: 0..<3) func `the panel stays when a hatchling wakes right after a downsize`(life: Int) throws {
        let sizes: [(Size, Size)] = [(.medium, .small), (.large, .medium), (.large, .small)]
        let (before, after) = sizes[life % 3]
        let hatchling = (life + life / 3) % 3
        let scale: CGFloat = (life + life / 9).isMultiple(of: 2) ? 1 : 2

        /// All four asleep, and then the pointer goes.
        func wakingFamily() throws -> (PretendApp, PretendSurface) {
            WatchedSim.core = RustSim.self
            let app = PretendApp(
                core: WatchedSim.self,
                desktop: DesktopSpace([
                    ScreenFacts(frame: CGRect(x: 0, y: 0, width: 1440, height: 900), scale: scale)
                ]))
            WatchedSim.latest?.setQuickRest(true)
            app.engine.setSize(before)
            app.engine.start()
            for _ in 1...100 where !(app.engine.hatchlings == 3 && app.engine.wait > 0.03) {
                app.time.run(for: 1)
            }
            app.time.run(for: 5)
            // The hen has the first id, and they hatch in the order of theirs.
            let ids = app.engine.board.ids
            try #require(ids.count == 4)
            app.mouse.move(to: CGPoint(x: 1150, y: 450))
            return (app, try #require(app.engine.board.surface(of: ids[hatchling + 1]) as? PretendSurface))
        }
        func step(_ app: PretendApp) {
            let count = app.engine.stepCount
            while app.engine.stepCount == count { app.time.run(for: 1.0 / 240) }
        }

        // The same life twice. The first one tells on which step it wakes.
        let (first, sleeper) = try wakingFamily()
        defer { first.preferences.remove() }
        let bed = try #require(sleeper.place)
        var waking = 0
        for count in 1...30 where waking == 0 {
            step(first)
            if sleeper.place != bed { waking = count }
        }
        try #require(waking > 1)

        let (app, surface) = try wakingFamily()
        defer { app.preferences.remove() }
        for _ in 0..<waking - 2 { step(app) }
        app.engine.setSize(after)
        step(app)
        let (panel, asleep, copies) = (surface.frame, try #require(surface.place), surface.copies)
        #expect(asleep.width < bed.width - 10, "it is not smaller yet")
        step(app)
        let awake = try #require(surface.place)
        #expect(awake.size == asleep.size && surface.copies > copies)
        #expect(abs(awake.minY - asleep.minY) > asleep.height / 10, "it did not wake")
        #expect(surface.frame == panel, "its panel moved: \(panel ?? .zero) to \(surface.frame ?? .zero)")
    }

    /// On one screen, so every change of size is growth.
    @Test(arguments: [60.0, 120], [Size.small, .medium, .large])
    func `a panel stays while a hatchling grows in it`(rate: Double, size: Size) throws {
        WatchedSim.core = RustSim.self
        let app = PretendApp(core: WatchedSim.self, refresh: 1 / rate)
        defer { app.preferences.remove() }
        WatchedSim.latest?.setQuickRest(true)
        app.engine.setSize(size)
        app.engine.start()
        var last: [UInt32: (panel: CGRect, size: CGSize)] = [:]
        var (small, large) = (0, 0)
        for _ in 0..<Int(60 * rate) {
            app.time.run(for: 1 / rate)
            for (id, _) in WatchedSim.latest?.listed ?? [] {
                guard let surface = app.engine.board.surface(of: id) as? PretendSurface,
                    let panel = surface.frame, let now = surface.place?.size
                else { continue }
                if let old = last[id], old.size != now {
                    if abs(old.size.width - now.width) < 1 { small += 1 } else { large += 1 }
                    #expect(panel == old.panel, "from \(old.size) to \(now)")
                }
                last[id] = (panel, now)
            }
        }
        #expect(app.engine.hatchlings > 0 && large > 5, "\(small) small and \(large) large changes")
    }

    /// Letters rise thirty times a second, on whatever screen she is.
    @Test(arguments: [30.0, 60, 75, 120, 144])
    func `a sleeper is stepped as often as the core asks`(rate: Double) throws {
        let app = PretendApp(core: RustSim.self, refresh: 1 / rate)
        defer { app.preferences.remove() }
        let rooster = try #require(app.engine.catalog.first { $0.body == .rooster })
        app.engine.pick(rooster.id)
        app.engine.start()
        app.time.run(for: 70)
        let steps = app.engine.stepCount
        for _ in 1...36 {
            app.time.run(for: 1)
            #expect(app.engine.wait == Float(1) / 30 && app.time.frames.isRunning)
        }
        // Every so many refreshes. At 75 a second none is a thirtieth away.
        let refreshes = rate / 30
        let (most, least) = (rate / refreshes.rounded(.down), rate / refreshes.rounded(.up))
        let taken = Double(app.engine.stepCount - steps)
        #expect((least * 36 - 1...most * 36 + 1).contains(taken))
    }

    /// A screen without room for letters.
    @Test func `without letters a sleeper needs only the timer`() throws {
        let tiny = ScreenFacts(frame: CGRect(x: 0, y: 0, width: 20, height: 20), scale: 1)
        let app = PretendApp(core: RustSim.self, desktop: DesktopSpace([tiny]))
        defer { app.preferences.remove() }
        let rooster = try #require(app.engine.catalog.first { $0.body == .rooster })
        app.engine.pick(rooster.id)
        app.mouse.move(to: CGPoint(x: 10, y: 10))
        app.engine.start()
        app.time.run(for: 70)
        #expect(app.engine.wait == 0.1)
        #expect(app.engine.state == .resting && !app.time.frames.isRunning)
        let steps = app.engine.stepCount
        app.time.run(for: 60)
        #expect((595...605).contains(app.engine.stepCount - steps))
    }

    @Test func `an argument nobody knows keeps the app from starting`() {
        for known in [[], ["--version"], ["--self-test"]] {
            #expect(FloxxyApp.firstUnknown(in: known) == nil)
        }
        let forTests = [
            ["--measure"], ["--diagnostics", "--help"], ["--diagnostics", "a", "--owner-lock", "b"],
        ]
        for known in forTests {
            #if APP_STORE
                #expect(FloxxyApp.firstUnknown(in: known) == known[0])
            #else
                #expect(FloxxyApp.firstUnknown(in: known) == nil)
            #endif
        }
        #expect(FloxxyApp.firstUnknown(in: ["--help"]) == "--help")
        #if !APP_STORE
            #expect(FloxxyApp.firstUnknown(in: ["--diagnostics", "a", "b"]) == "b")
        #endif
        #expect(FloxxyApp.firstUnknown(in: ["--self-test", "-h"]) == "-h")
    }

    @Test func `sleeping screens stop everything and waking brings it back`() {
        let app = PretendApp(core: RustSim.self)
        defer { app.preferences.remove() }
        app.engine.start()
        app.engine.setAbsent(.screensAsleep, true)
        #expect(app.engine.state == .stopped && !app.mouse.isListening && app.shown.isEmpty)
        app.engine.setPaused(true)
        app.engine.setAbsent(.screensAsleep, false)
        #expect(app.engine.state == .stopped && app.shown.isEmpty)
        app.engine.setPaused(false)
        #expect(app.engine.state != .stopped && app.mouse.isListening && !app.shown.isEmpty)
    }

    @Test func `screens that change while nobody looks are read again`() {
        let app = PretendApp(core: ScriptedSim.self)
        defer { app.preferences.remove() }
        app.engine.start()
        app.engine.setAbsent(.otherUser, true)
        app.desktop = DesktopSpace(SelfTest.screenAbove.facts)
        app.engine.setAbsent(.otherUser, false)
        #expect(ScriptedSim.latest?.inputs.last?.screens == SelfTest.screenAbove.expected)
    }

    @Test func `quitting leaves no picture`() {
        let app = PretendApp(core: RustSim.self)
        defer { app.preferences.remove() }
        app.engine.start()
        app.time.run(for: 0.1)
        #expect(!app.shown.isEmpty)
        app.engine.shutDown()
        #expect(app.shown.isEmpty)
    }

    @Test func `a paused chicken is back after a restart`() {
        let app = PretendApp(core: RustSim.self)
        defer { app.preferences.remove() }
        app.engine.start()
        app.engine.setPaused(true)
        #expect(app.engine.state == .stopped && app.shown.isEmpty)
        let next = app.makeEngine(core: RustSim.self)
        next.start()
        #expect(next.state != .stopped && !app.shown.isEmpty)
    }

    /// Earlier versions wrote it down.
    @Test func `an old saved pause is ignored and cleared`() {
        let app = PretendApp(core: RustSim.self)
        defer { app.preferences.remove() }
        let defaults = app.preferences.defaults
        defaults.set(true, forKey: "paused")
        let next = app.makeEngine(core: RustSim.self)
        #expect(defaults.object(forKey: "paused") == nil)
        next.start()
        #expect(next.state != .stopped && !app.shown.isEmpty)
        next.setPaused(true)
        next.setSize(.large)
        #expect(defaults.object(forKey: "paused") == nil)
    }

    /// Told that a window is open, so that the picker stays closed. The engine
    /// has not started, so there is no chicken either.
    @Test func `opening Floxxy again ends a pause`() {
        let app = AppController(core: RustSim.self, diagnostics: nil)
        func openAgain() {
            _ = app.applicationShouldHandleReopen(.shared, hasVisibleWindows: true)
        }
        openAgain()
        #expect(!app.menuState.isPaused)
        app.togglePause()
        #expect(app.menuState.isPaused)
        openAgain()
        #expect(!app.menuState.isPaused)
        app.togglePause()
        #expect(app.menuState.isPaused)
    }

    /// The files the build script puts in the app. Nothing is played.
    @Test func `every cue has a clip that opens`() {
        let root = URL(filePath: #filePath).appending(path: "../../../..").standardizedFileURL
        let clips = ClipLibrary(folders: [root.appending(path: "sounds")])
        #expect(clips.unusable().isEmpty)
        for sound in Sound.allCases {
            #expect(clips.url(for: sound)?.lastPathComponent == "\(sound.clipName).wav")
        }
    }

    @Test func `a missing or broken clip is noticed`() throws {
        let folder = FileManager.default.temporaryDirectory.appending(path: UUID().uuidString)
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: folder) }
        try Data("not a sound".utf8).write(to: folder.appending(path: "peck.wav"))
        #expect(ClipLibrary(folders: [folder]).unusable() == Sound.allCases)
    }

    @Test func `the shortcut is not one of the system's`() throws {
        var list: Unmanaged<CFArray>?
        #expect(CopySymbolicHotKeys(&list) == noErr)
        let keys = try #require(list?.takeRetainedValue() as? [[String: Any]])
        let combo = HotKeyCombo.standard
        let clash = keys.contains {
            ($0[kHISymbolicHotKeyEnabled as String] as? Bool ?? false)
                && ($0[kHISymbolicHotKeyCode as String] as? UInt32) == combo.keyCode
                && ($0[kHISymbolicHotKeyModifiers as String] as? UInt32) == combo.carbonModifiers
        }
        #expect(!clash)
    }
}
