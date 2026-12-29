import CoreGraphics

/// Where a picture is on the desktop, and the panel it is shown in, both in
/// AppKit's coordinates.
///
/// Moving a panel and changing what is in it are two messages to macOS, and may
/// reach the screen a frame apart. While a bird walks nobody can tell. But when
/// a bird falls asleep, its picture may shift on the desktop to make room for
/// the letters, and is redrawn to make up for it, so the bird stays put. A frame
/// with only one of the two and it hops. So a panel is a little larger than its
/// picture, and in such a step it stays where it is and only what is in it
/// changes, which is a single message.
struct Berth: Equatable {
    let panel: CGRect
    let picture: CGRect
    /// How far the bird went in the last step in which it kept its size.
    /// Nothing in a new panel.
    private let step: CGVector

    /// The picture's place in the panel, measured from its top left corner.
    var inside: CGRect {
        CGRect(
            x: picture.minX - panel.minX, y: panel.maxY - picture.maxY, width: picture.width,
            height: picture.height)
    }

    /// A small picture, an egg or a new hatchling, can grow to well over twice
    /// its size, and a hatchling may take a few steps meanwhile and then lie
    /// down. A large one only shifts, by a sixth up or down and an eighth to a
    /// side.
    init(_ picture: CGRect, isSmall: Bool) {
        let side = max(picture.width, picture.height)
        // Never nothing: a picture is moved inside for part of a point.
        let beside = (isSmall ? side * 1.3 : side * 0.15).rounded(.up)
        let above = (isSmall ? side * 1.7 : side * 0.2).rounded(.up)
        let height = picture.height.rounded(.up) + 2 * above
        // AppKit only places windows on whole points.
        self.init(
            panel: CGRect(
                x: picture.minX.rounded(.down) - beside,
                y: picture.maxY.rounded(.up) + above - height,
                width: picture.width.rounded(.up) + 2 * beside, height: height),
            picture: picture, step: .zero)
    }

    private init(panel: CGRect, picture: CGRect, step: CGVector) {
        self.panel = panel
        self.picture = picture
        self.step = step
    }

    /// Where it goes from here.
    func next(_ new: CGRect, isRedrawn: Bool, isSmall: Bool) -> Berth {
        let step = CGVector(dx: new.minX - picture.minX, dy: new.maxY - picture.maxY)
        // A shift is one jump, straight up, down or aside, and further than a
        // bird walks at first. The step before tells it from a run, which
        // gathers speed and goes on the same way. So it is known in a new panel
        // too, and when it is taken back on the very next step. If it was a run
        // after all, that costs some of the room and nothing else.
        let far = new.width / 10
        func isJump(_ now: CGFloat, after before: CGFloat) -> Bool {
            let goesOn = now * before > 0 && abs(before) > far / 2
            return abs(now) > far && abs(now - before) > far && !goesOn
        }
        let (aside, up) = (isJump(step.dx, after: self.step.dx), isJump(step.dy, after: self.step.dy))
        let isShifted = (aside || up) && (aside || abs(step.dx) < 1) && (up || abs(step.dy) < 1)
        // Growing, even by part of a point.
        let isResized = new.size != picture.size
        // Another screen may round the size to part of a point more or less.
        let isAsLarge =
            abs(new.width - picture.width) < 1 && abs(new.height - picture.height) < 1
        if new == picture || isRedrawn && (isResized || isShifted) && panel.contains(new) {
            // With another size the picture has its corner elsewhere, and that is
            // no way the bird went. A sleeper is still at rest, a runner running.
            return Berth(panel: panel, picture: new, step: isAsLarge ? step : self.step)
        }
        var carried = panel.offsetBy(
            dx: new.minX.rounded(.down) - picture.minX.rounded(.down),
            dy: new.maxY.rounded(.up) - picture.maxY.rounded(.up))
        // Back to the middle as it walks, by a point at a time, which nobody can
        // see. So there is room again wherever it lies down.
        let (left, down) = (carried.midX - new.midX, carried.midY - new.midY)
        if abs(left) > 1 { carried.origin.x += left > 0 ? -1 : 1 }
        if abs(down) > 1 { carried.origin.y += down > 0 ? -1 : 1 }
        if isAsLarge, carried.contains(new) {
            return Berth(panel: carried, picture: new, step: step)
        }
        return Berth(new, isSmall: isSmall)
    }
}
