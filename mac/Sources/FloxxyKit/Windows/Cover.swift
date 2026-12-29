import CoreGraphics

/// Which of Floxxy's windows the pictures have to go behind.
enum Cover {
    struct Window {
        let number: Int
        let frame: CGRect
        /// What other apps have in front of it. Asked only if it matters.
        let others: () -> [CGRect]
    }

    /// The window that pictures in these places would hide part of, if the user
    /// can see that part. The one farther back if there are two, so that both
    /// stay readable. The windows come front to back.
    static func window(for places: [CGRect], among windows: [Window]) -> Int? {
        windows.last { window in
            let hidden = places.map { $0.intersection(window.frame) }
            return hidden.contains(where: isWorthwhile)
                && leavesVisible(hidden, under: window.others())
        }?.number
    }

    /// Whether anything of these places is left to see under the covers. A
    /// strip narrower than a point does not count.
    static func leavesVisible(_ places: [CGRect], under covers: [CGRect]) -> Bool {
        var left = places.filter(isWorthwhile)
        for cover in covers where !left.isEmpty {
            left = left.flatMap { pieces(of: $0, outside: cover) }
        }
        return !left.isEmpty
    }

    /// The parts of a place to the left, right, bottom and top of a cover.
    private static func pieces(of place: CGRect, outside cover: CGRect) -> [CGRect] {
        let hidden = place.intersection(cover)
        guard !hidden.isEmpty else { return [place] }
        return [
            CGRect(
                x: place.minX, y: place.minY, width: hidden.minX - place.minX, height: place.height),
            CGRect(
                x: hidden.maxX, y: place.minY, width: place.maxX - hidden.maxX, height: place.height),
            CGRect(
                x: hidden.minX, y: place.minY, width: hidden.width, height: hidden.minY - place.minY),
            CGRect(
                x: hidden.minX, y: hidden.maxY, width: hidden.width, height: place.maxY - hidden.maxY),
        ].filter(isWorthwhile)
    }

    private static func isWorthwhile(_ place: CGRect) -> Bool {
        !place.isNull && place.width >= 1 && place.height >= 1
    }
}
