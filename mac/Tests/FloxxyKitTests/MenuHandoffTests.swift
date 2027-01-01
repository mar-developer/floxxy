import Darwin
import Testing

@testable import FloxxyKit

/// A click on the menu bar item while one of Floxxy's windows is in front,
/// through the same handling as in the app. Only what macOS says is made up.
struct MenuHandoffTests {
    enum Front { case floxxy, nothing, before, unrelated }

    /// What macOS says, and what came of it.
    private final class Desk {
        let time = PretendTime()
        var isActive = true
        var front = Front.floxxy
        private(set) var asked = 0
        private(set) var openings: [Double] = []
        private(set) var decisions: [String] = []
        private var start = 0.0
        private(set) var handoff: MenuHandoff!

        init() {
            start = time.now
            handoff = MenuHandoff(
                MenuHandoff.Parts(
                    isActive: { [unowned self] in isActive },
                    isOtherInFront: { [unowned self] in front == .before || front == .unrelated },
                    stepBack: { [unowned self] in asked += 1 },
                    open: { [unowned self] in openings.append(time.now - start) },
                    onDecision: { [unowned self] in decisions.append($0) },
                    clock: { [unowned self] in time.now }, timer: time.timer))
        }

        /// What macOS tells from now on. The app hears of it at once.
        func says(isActive: Bool, front: Front) {
            (self.isActive, self.front) = (isActive, front)
            handoff.frontChanged()
        }

        func click(age: Double = 0.01) { handoff.clicked(at: time.now - age) }

        /// Long enough for anything that could still come.
        func waitLong() { time.run(for: 3) }
    }

    struct Row {
        /// When the click is handled.
        let isActive: Bool, front: Front
        /// A moment later.
        let isActiveThen: Bool, frontThen: Front
    }

    @Test(arguments: [
        Row(isActive: true, front: .floxxy, isActiveThen: false, frontThen: .before),
        Row(isActive: true, front: .floxxy, isActiveThen: false, frontThen: .unrelated),
        Row(isActive: false, front: .floxxy, isActiveThen: false, frontThen: .floxxy),
        Row(isActive: false, front: .floxxy, isActiveThen: false, frontThen: .before),
        Row(isActive: false, front: .nothing, isActiveThen: false, frontThen: .before),
        Row(isActive: false, front: .unrelated, isActiveThen: false, frontThen: .unrelated),
    ])
    func `the menu opens once, right after the change of apps`(row: Row) {
        let desk = Desk()
        (desk.isActive, desk.front) = (row.isActive, row.front)
        desk.click()
        // Never in the middle of the click.
        #expect(desk.openings.isEmpty)
        #expect(desk.asked == (row.isActive ? 1 : 0))
        desk.time.run(for: 0.1)
        let wasDone = !row.isActive && row.front == .unrelated
        #expect(desk.openings.count == (wasDone ? 1 : 0))

        desk.says(isActive: row.isActiveThen, front: row.frontThen)
        desk.time.run(for: 0.05)
        if row.frontThen == .floxxy {
            // macOS still names Floxxy, so the change is not over.
            #expect(desk.openings.isEmpty)
            desk.says(isActive: false, front: .before)
            desk.time.run(for: 0.05)
        }
        #expect(desk.openings.count == 1)
        #expect(desk.openings.allSatisfy { $0 < MenuHandoff.patience / 2 })

        // Nothing that follows brings it back.
        for front in [Front.floxxy, .before, .unrelated] {
            desk.says(isActive: front == .floxxy, front: front)
        }
        desk.waitLong()
        #expect(desk.openings.count == 1 && desk.decisions.count == 1)
        #expect(desk.asked == (row.isActive ? 1 : 0))
    }

    @Test(arguments: [(true, Front.unrelated), (true, .floxxy), (false, .floxxy), (false, .nothing)])
    func `if the change is never over, it opens once after a while`(isActive: Bool, front: Front) {
        let desk = Desk()
        desk.click()
        desk.time.run(for: 0.1)
        desk.says(isActive: isActive, front: front)
        desk.time.run(for: MenuHandoff.patience - 0.11)
        #expect(desk.openings.isEmpty)
        desk.waitLong()
        #expect(desk.openings.count == 1)
        #expect(desk.openings.allSatisfy { abs($0 - MenuHandoff.patience) < 0.01 })
        // The app that was slow comes after all.
        desk.says(isActive: false, front: .before)
        desk.waitLong()
        #expect(desk.openings.count == 1 && desk.decisions.count == 1)
    }

    @Test func `it waits for both, whichever comes first`() {
        for isActiveFirst in [true, false] {
            let desk = Desk()
            desk.click()
            desk.says(isActive: isActiveFirst, front: isActiveFirst ? .before : .floxxy)
            desk.time.run(for: 0.1)
            #expect(desk.openings.isEmpty)
            desk.says(isActive: false, front: .before)
            desk.time.run(for: 0.01)
            #expect(desk.openings.count == 1)
        }
    }

    @Test func `a click that is handled late still counts`() {
        let desk = Desk()
        desk.click(age: 2)
        desk.says(isActive: false, front: .before)
        desk.waitLong()
        #expect(desk.openings.count == 1)
    }

    @Test func `another click or a key while it waits calls it off`() {
        let desk = Desk()
        desk.click()
        desk.time.run(for: 0.1)
        desk.handoff.otherInput(at: desk.time.now)
        desk.says(isActive: false, front: .before)
        desk.waitLong()
        #expect(desk.openings.isEmpty && desk.decisions.count == 1)
        // The next click is a new one.
        desk.click()
        desk.waitLong()
        #expect(desk.openings.count == 1)
    }

    /// The app was busy, and both had been made by the time it looked.
    @Test func `a later click calls it off, in whichever order they are heard of`() {
        for comesFirst in [true, false] {
            let desk = Desk()
            let (hen, elsewhere) = (desk.time.now - 0.2, desk.time.now - 0.1)
            if comesFirst { desk.handoff.otherInput(at: elsewhere) }
            desk.handoff.clicked(at: hen)
            if !comesFirst { desk.handoff.otherInput(at: elsewhere) }
            desk.says(isActive: false, front: .before)
            desk.waitLong()
            #expect(desk.openings.isEmpty && desk.decisions.count == 1)
            #expect(desk.asked == (comesFirst ? 0 : 1))
        }
    }

    /// Like the one on the picker, just before the one on the hen.
    @Test func `an earlier click does not, even if it is heard of later`() {
        for comesFirst in [true, false] {
            let desk = Desk()
            let (elsewhere, hen) = (desk.time.now - 0.2, desk.time.now - 0.1)
            if comesFirst { desk.handoff.otherInput(at: elsewhere) }
            desk.handoff.clicked(at: hen)
            if !comesFirst { desk.handoff.otherInput(at: elsewhere) }
            // Its own click may be seen a second time.
            desk.handoff.otherInput(at: hen)
            desk.says(isActive: false, front: .before)
            desk.waitLong()
            #expect(desk.openings.count == 1)
        }
    }

    @Test func `sleep or another user calls it off`() {
        let desk = Desk()
        desk.click()
        desk.handoff.cancel(because: "the screen went to sleep")
        desk.says(isActive: false, front: .before)
        desk.waitLong()
        #expect(desk.openings.isEmpty)
        #expect(desk.decisions == [forDiagnostics("no menu, because the screen went to sleep")])
        // Without a click there is nothing to tell.
        desk.handoff.cancel(because: "another user came")
        #expect(desk.decisions.count == 1)
    }

    /// AppKit opens it by itself once Floxxy is no longer in front.
    @Test func `a menu that is open already is not opened again`() {
        let desk = Desk()
        desk.click()
        desk.says(isActive: false, front: .floxxy)
        desk.handoff.cancel(because: "it is open already")
        desk.says(isActive: false, front: .before)
        desk.waitLong()
        #expect(desk.openings.isEmpty && desk.decisions.count == 1)
    }

    @Test func `two clicks on the hen open it once, and each is accounted for`() {
        let desk = Desk()
        desk.click()
        desk.time.run(for: 0.1)
        desk.click()
        desk.says(isActive: false, front: .before)
        desk.waitLong()
        #expect(desk.openings.count == 1 && desk.decisions.count == 2)
    }
}

/// Which app gets the keyboard back.
struct AppBeforeTests {
    private let floxxy: pid_t = 1
    private let first: pid_t = 2
    private let second: pid_t = 3
    private let lock: pid_t = 4

    private func start() -> AppBefore<pid_t> {
        AppBefore { [floxxy, lock] in $0 == floxxy ? .floxxy : $0 == lock ? .passing : .other }
    }

    /// The user opens the picker in one app, works in another and clicks the
    /// picker. Then Escape, or a click on the hen, leads to the second.
    @Test func `coming back to the picker from another app replaces the first`() {
        // macOS tells who left and who came in either order, or names itself first.
        for order in 0..<3 {
            var before = start()
            before.cameForward(first)
            before.cameForward(floxxy)
            #expect(before.app == first)
            if order == 0 { before.cameForward(second) }
            before.isInFront(order == 2 ? floxxy : second)
            if order > 0 { before.cameForward(second) }
            before.cameForward(floxxy)
            #expect(before.app == second)
        }
    }

    @Test func `nobody is named when it is not certain`() {
        var before = start()
        #expect(before.app == nil)
        before.cameForward(first)
        before.cameForward(floxxy)
        before.isInFront(nil)
        before.cameForward(floxxy)
        #expect(before.app == nil)
    }

    @Test func `the lock screen is not an app to go back to`() {
        var before = start()
        before.cameForward(first)
        before.cameForward(floxxy)
        before.isInFront(lock)
        before.cameForward(lock)
        before.cameForward(floxxy)
        #expect(before.app == first)
    }
}
