import CoreGraphics

/// Something that can show one picture: a panel in the app, a stand-in in tests.
public protocol PictureSurface: AnyObject {
    /// Copies the pixels. They are gone after the call.
    func show(pixels: UnsafeRawBufferPointer, widthPx: Int, heightPx: Int)
    /// `frame` is where the panel goes, in AppKit's coordinates. `picture` is
    /// the picture's place inside it, measured from the top left corner.
    func place(frame: CGRect, picture: CGRect)
    /// Puts it right behind the window with this number, or in front of
    /// everything if there is none. Shows it if it was not on screen yet.
    func stack(behind window: Int?)
    /// Whether screenshots and recordings show it too. Asked before it is
    /// first stacked, so it is never in one by accident.
    func show(inScreenshots: Bool)
    func remove()
}

/// Keeps one surface per picture id: makes it, updates it, moves it, and takes
/// it away once the id is no longer listed.
public final class PictureBoard {
    private struct Entry {
        let surface: any PictureSurface
        /// Nil while it has to be placed anew.
        var berth: Berth?
        /// The window it is behind.
        var behind: Int?
    }

    /// The number of the window that should cover pictures in these places, if
    /// any: the chicken must not hide the chickens in the picker. Asked once
    /// for all the pictures that touch each other. Nil while there is no window.
    public var windowInFront: ((_ places: [CGRect]) -> Int?)?

    /// Whether screenshots and recordings show the pictures.
    public var inScreenshots = false {
        didSet {
            guard inScreenshots != oldValue else { return }
            entries.values.forEach { $0.surface.show(inScreenshots: inScreenshots) }
        }
    }

    /// Where the largest picture is, in the core's coordinates.
    public private(set) var largest: Rect?

    private var entries: [UInt32: Entry] = [:]
    /// The ids as the core last listed them, from back to front.
    private var order: [UInt32] = []
    private let makeSurface: () -> any PictureSurface
    private let costs: Costs?
    private let together: (_ changes: () -> Void) -> Void
    private let commit: () -> Void
    /// Something on screen is different since the last commit.
    private var hasChanges = false

    public init(
        costs: Costs? = nil, together: @escaping (_ changes: () -> Void) -> Void = { $0() },
        commit: @escaping () -> Void = {},
        makeSurface: @escaping () -> any PictureSurface
    ) {
        self.costs = costs
        self.together = together
        self.commit = commit
        self.makeSurface = makeSurface
    }

    public var ids: [UInt32] { entries.keys.sorted() }

    func surface(of id: UInt32) -> (any PictureSurface)? { entries[id]?.surface }

    /// Makes the surfaces match the pictures the core lists now.
    public func update(from sim: any Sim, in space: DesktopSpace) {
        let pictures = (0..<sim.pictureCount()).map(sim.picture).filter(isUsable)
        largest = pictures.map(\.frame).max { $0.w * $0.h < $1.w * $1.h }
        together {
            for picture in pictures { show(picture, in: space) }
            let listed = pictures.map(\.id)
            for (id, entry) in entries where !listed.contains(id) {
                hasChanges = true
                entry.surface.remove()
                entries[id] = nil
            }
            costs.measure(\.place) { stack(listed) }
        }
        // A sleeping chicken is often the same picture in the same place.
        guard hasChanges else { return }
        hasChanges = false
        // Panels move at once, and what is in them would wait for the end of
        // this turn of the run loop: up to a pixel apart for a frame.
        costs.measure(\.commit, commit)
    }

    /// The core lists what is farther away first, such as an egg behind the
    /// hen. That and the windows seldom change, so the pictures are only
    /// stacked when they do.
    private func stack(_ listed: [UInt32]) {
        var isSame = listed == order
        let windows = windowsInFront(of: listed)
        for id in listed where entries[id]?.behind != windows[id] {
            entries[id]?.behind = windows[id]
            isSame = false
        }
        guard !isSame else { return }
        hasChanges = true
        order = listed
        for id in listed {
            guard let entry = entries[id] else { continue }
            entry.surface.stack(behind: entry.behind)
        }
    }

    /// Pictures that touch go behind the same window, or two birds could change
    /// places where they overlap. So the groups come first, then the windows.
    private func windowsInFront(of listed: [UInt32]) -> [UInt32: Int] {
        guard let windowInFront else { return [:] }
        var groups: [[(id: UInt32, place: CGRect)]] = []
        for id in listed {
            guard let place = entries[id]?.berth?.picture else { continue }
            let split = groups.partition { group in
                group.contains { $0.place.intersects(place) }
            }
            // One picture can join groups that did not touch before.
            let joined = groups[split...].flatMap(\.self) + [(id, place)]
            groups.removeSubrange(split...)
            groups.append(joined)
        }
        var found: [UInt32: Int] = [:]
        for group in groups {
            guard let window = windowInFront(group.map(\.place)) else { continue }
            for member in group { found[member.id] = window }
        }
        return found
    }

    /// The screens have changed, and macOS may have moved the panels.
    public func forgetPlaces() {
        for id in entries.keys { entries[id]?.berth = nil }
        order = []
    }

    public func removeAll() {
        order = []
        entries.values.forEach { $0.surface.remove() }
        entries = [:]
    }

    private func show(_ picture: Picture, in space: DesktopSpace) {
        let known = entries[picture.id]
        var entry = known ?? Entry(surface: makeSurface())
        if known == nil { entry.surface.show(inScreenshots: inScreenshots) }
        // A new surface is empty, so it needs the pixels even when the core
        // says they are the same as before. That happens after a pause.
        if picture.changed || known == nil {
            hasChanges = true
            costs.measure(\.copy) {
                entry.surface.show(
                    pixels: picture.pixels, widthPx: picture.widthPx, heightPx: picture.heightPx)
            }
        }
        let place = space.place(of: picture.frame)
        let isSmall = largest.map { picture.w < $0.w / 2 } ?? false
        let berth =
            entry.berth?.next(place, isRedrawn: picture.changed, isSmall: isSmall)
            ?? Berth(place, isSmall: isSmall)
        if entry.berth?.panel != berth.panel || entry.berth?.picture != place {
            hasChanges = true
            costs.measure(\.place) {
                entry.surface.place(frame: berth.panel, picture: berth.inside)
            }
        }
        entry.berth = berth
        entries[picture.id] = entry
    }

    private func isUsable(_ picture: Picture) -> Bool {
        picture.widthPx > 0 && picture.heightPx > 0
            && picture.pixels.count == picture.widthPx * picture.heightPx * 4
            && picture.w > 0 && picture.h > 0
            && [picture.x, picture.y, picture.w, picture.h].allSatisfy(\.isFinite)
    }
}
