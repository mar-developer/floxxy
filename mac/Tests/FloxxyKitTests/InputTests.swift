import AppKit
import CoreGraphics
import Testing

@testable import FloxxyKit

struct InputCollectorTests {
    @Test func `presses add up until they are taken`() {
        var collector = InputCollector()
        collector.buttonDown(number: 0)
        collector.buttonDown(number: 0)
        collector.buttonDown(number: 2)
        collector.scrolled(notches: 1)
        collector.scrolled(notches: -0.25)
        let first = collector.take()
        #expect(first.pressed == [.left, .middle])
        #expect(first.scroll == 0.75)
        let second = collector.take()
        #expect(second.pressed.isEmpty && second.scroll == 0)
    }

    @Test(arguments: zip([0, 1, 2, 3, 4], [Buttons.left, .right, .middle, [], []]))
    func `buttons keep their meaning`(number: Int, button: Buttons) {
        #expect(InputCollector.button(number: number) == button)
    }

    @Test func `side buttons are not held buttons`() {
        #expect(InputCollector.held(fromMask: 0b11101) == [.left, .middle])
    }

    @Test(arguments: [
        // A clicking wheel: one notch an event, however fast macOS says it turned.
        (0.1, false, false, Float(1)), (-12.0, false, false, -1),
        // Natural scrolling flips the number, but not the user's hand.
        (0.1, false, true, -1), (-3.0, false, true, 1),
        // A trackpad: ten points to a notch.
        (25.0, true, false, 2.5), (25.0, true, true, -2.5),
        (0.0, true, false, 0), (Double.nan, true, false, 0),
    ])
    func `scrolling becomes notches`(delta: Double, precise: Bool, inverted: Bool, notches: Float) {
        #expect(
            InputCollector.notches(delta: delta, precise: precise, inverted: inverted) == notches)
    }
}

struct PlacementTests {
    let space = DesktopSpace([
        ScreenFacts(frame: CGRect(x: 0, y: 0, width: 1000, height: 800), scale: 2),
        ScreenFacts(frame: CGRect(x: 1000, y: 0, width: 1000, height: 800), scale: 1),
    ])

    /// Where the picture ends up on the desktop, from the top left.
    private func result(_ picture: Rect) -> CGRect {
        let place = space.place(of: picture)
        return CGRect(origin: CGPoint(x: place.minX, y: 800 - place.maxY), size: place.size)
    }

    @Test func `a picture goes on the nearest whole pixels of its screen`() {
        #expect(
            result(Rect(x: 10.4, y: 20.7, w: 50.5, h: 40.5))
                == CGRect(x: 10.5, y: 20.5, width: 50.5, height: 40.5))
        #expect(
            result(Rect(x: 1210.4, y: 20.7, w: 50, h: 40))
                == CGRect(x: 1210, y: 21, width: 50, height: 40))
    }

    @Test func `a panel is on whole points, holds its picture and keeps its size`() {
        var berth: Berth?
        for step in 0..<60 {
            let at = Float(step) * 0.1 - 3
            let place = space.place(of: Rect(x: at, y: at, w: 50.5, h: 40.5))
            let next = berth?.next(place, isRedrawn: true, isSmall: false) ?? Berth(place, isSmall: false)
            #expect(next.panel == next.panel.integral && next.panel.contains(place))
            #expect(next.panel.size == berth?.panel.size ?? next.panel.size)
            // Only the part of a point that the panel can't follow.
            #expect(abs(next.inside.minX - (berth ?? next).inside.minX) < 1)
            #expect(abs(next.inside.minY - (berth ?? next).inside.minY) < 1)
            berth = next
        }
    }

    @Test func `a panel stays while its picture shifts, and goes along when it walks`() {
        let start = CGRect(x: 100, y: 100, width: 112, height: 112)
        let still = Berth(start, isSmall: false).next(start, isRedrawn: true, isSmall: false)
        for (aside, shift) in [(0.0, 19.0), (0, -19), (13.5, 0), (-13.5, 19)] {
            let down = still.next(start.offsetBy(dx: aside, dy: shift), isRedrawn: true, isSmall: false)
            #expect(down.panel == still.panel && down.inside != still.inside)
            let walks = down.next(
                down.picture.offsetBy(dx: 6, dy: 3), isRedrawn: true, isSmall: false)
            #expect(walks.panel.contains(walks.picture) && walks.panel.size == still.panel.size)
            #expect(abs(walks.inside.minX - down.inside.minX) <= 1)
            #expect(abs(walks.inside.minY - down.inside.minY) <= 1)
            // Back in the middle after a short walk.
            var end = walks
            for _ in 1...20 {
                end = end.next(
                    end.picture.offsetBy(dx: 6, dy: 3), isRedrawn: true, isSmall: false)
            }
            #expect(abs(end.inside.midX - end.panel.width / 2) <= 1)
            #expect(abs(end.inside.midY - end.panel.height / 2) <= 1)
        }
        // Too far for its room, or not redrawn: then the panel moves.
        for (shift, isRedrawn) in [(60.0, true), (19, false)] {
            let place = start.offsetBy(dx: 0, dy: shift)
            let far = still.next(place, isRedrawn: isRedrawn, isSmall: false)
            #expect(far.panel != still.panel && far.panel.contains(place) && far.picture == place)
        }
    }

    @Test func `a shift counts in a new panel, and when it is taken back at once`() {
        let start = CGRect(x: 100, y: 100, width: 112, height: 112)
        for (aside, up) in [(0.0, 19.0), (0, -19), (13.5, 0), (-13.5, 0), (-13.5, 19), (13.5, -19)] {
            let new = Berth(start, isSmall: false)
            let shifted = new.next(start.offsetBy(dx: aside, dy: up), isRedrawn: true, isSmall: false)
            let back = shifted.next(start, isRedrawn: true, isSmall: false)
            #expect(shifted.panel == new.panel && shifted.inside != new.inside)
            #expect(back.panel == new.panel && back.inside == new.inside)
        }
        // Right after a last small step, too.
        let walked = Berth(start, isSmall: false)
            .next(start.offsetBy(dx: 3, dy: 1), isRedrawn: true, isSmall: false)
        let down = walked.next(walked.picture.offsetBy(dx: 0, dy: 19), isRedrawn: true, isSmall: false)
        #expect(down.panel == walked.panel)
    }

    /// The corner of a picture moves when its size changes, but the bird stays.
    @Test func `a change of size is not travel`() {
        let start = CGRect(x: 100, y: 100, width: 112, height: 112)
        let small = CGRect(x: 119, y: 104, width: 74, height: 74)
        for (from, to) in [(start, small), (small, start)] {
            // Asleep, and awake on the step after the change.
            let still = Berth(from, isSmall: true)
            let resized = still.next(to, isRedrawn: true, isSmall: true)
            for (aside, up) in [(0, 0.17), (0, -0.17), (0.12, 0), (-0.12, -0.17)] {
                let shift = CGSize(width: to.width * aside, height: to.height * up)
                let place = to.offsetBy(dx: shift.width, dy: shift.height)
                let woken = resized.next(place, isRedrawn: true, isSmall: true)
                #expect(resized.panel == still.panel && woken.panel == still.panel)
            }
            // In the middle of a run, it goes on running.
            var run = Berth(from, isSmall: true)
            for speed in [8.0, 14, 20] {
                run = run.next(run.picture.offsetBy(dx: speed, dy: 0), isRedrawn: true, isSmall: true)
            }
            let place = CGRect(origin: CGPoint(x: run.picture.minX + 20, y: 100), size: to.size)
            let changed = run.next(place, isRedrawn: true, isSmall: true)
            let onward = changed.next(place.offsetBy(dx: 20, dy: 0), isRedrawn: true, isSmall: true)
            #expect(changed.panel == run.panel)
            // And back to the middle by a point.
            #expect(abs(onward.panel.minX - changed.panel.minX - 20) <= 1)
        }
    }

    /// Straight aside, where a run looks most like a shift.
    @Test func `the panel goes along with a run`() {
        let start = CGRect(x: 100, y: 100, width: 112, height: 112)
        // Speeding up, at full speed with uneven steps, and slowing down.
        let speeds = [2, 5, 9, 14, 19, 22, 25, 21, 24, 20, 25, 18, 12, 7, 3, 1].map(CGFloat.init)
        for way in [CGFloat(1), -1] {
            var berth = Berth(start, isSmall: false)
            for speed in speeds {
                let next = berth.next(
                    berth.picture.offsetBy(dx: speed * way, dy: 0), isRedrawn: true, isSmall: false)
                #expect(next.panel.minX - berth.panel.minX == speed * way)
                #expect(next.inside == berth.inside)
                berth = next
            }
        }
    }

    /// A real panel, never put on screen.
    @Test func `macOS is told of no move when a picture only shifts`() throws {
        let panel = FloatingPanel()
        defer { panel.remove() }
        let layer = try #require(panel.contentView?.layer?.sublayers?.first)
        func show(_ berth: Berth) {
            panel.place(frame: berth.panel, picture: berth.inside)
            let shown = layer.frame.offsetBy(dx: panel.frame.minX, dy: panel.frame.minY)
            #expect(shown == berth.picture && panel.frame == berth.panel)
        }
        var berth = Berth(CGRect(x: 100.5, y: 100, width: 111.5, height: 111.5), isSmall: true)
        show(berth)
        var moves = 0
        let watch = NotificationCenter.default.addObserver(
            forName: NSWindow.didMoveNotification, object: panel, queue: nil
        ) { _ in MainActor.assumeIsolated { moves += 1 } }
        defer { NotificationCenter.default.removeObserver(watch) }
        for (aside, up) in [(13.5, 18.5), (-13.5, -18.5), (0, 18.5), (0, -18.5)] {
            for place in [berth.picture, berth.picture.offsetBy(dx: aside, dy: up)] {
                berth = berth.next(place, isRedrawn: true, isSmall: false)
                show(berth)
            }
        }
        #expect(moves == 0)
        berth = berth.next(berth.picture.offsetBy(dx: 4, dy: 2), isRedrawn: true, isSmall: false)
        show(berth)
        #expect(moves == 1)
    }

    @Test func `an egg and a new hatchling grow inside their panels`() {
        for (from, to, feet) in [(30.0, 75.0, 0.5), (52, 112, 0.28)] {
            let egg = CGRect(x: 100, y: 100, width: from, height: from)
            let whole = CGRect(
                x: 100 - (to - from) / 2, y: 100 - (to - from) * feet, width: to, height: to)
            let berth = Berth(egg, isSmall: true)
            let grown = berth.next(whole, isRedrawn: true, isSmall: true)
            #expect(grown.panel == berth.panel)
            let still = grown.next(whole, isRedrawn: true, isSmall: false)
            let lying = to == 112 ? whole.offsetBy(dx: 13.5, dy: 19) : whole
            #expect(still.next(lying, isRedrawn: true, isSmall: false).panel == berth.panel)
        }
    }
}
