import AppKit
import Watching

enum Eyes {
    static func windows(of pid: pid_t? = nil) -> [ListedWindow] { ListedWindow.all(of: pid) }

    /// Accessibility still lists the items of a closed menu, so this asks
    /// for its window.
    static func menuIsOpen(of pid: pid_t) -> Bool {
        windows(of: pid).contains { $0.layer == NSWindow.Level.popUpMenu.rawValue }
    }

    /// Everything the menu tells a screen reader, to see why something in it
    /// was not found.
    static func menuNames(of pid: pid_t) -> [String] {
        let app = AXUIElementCreateApplication(pid)
        guard let bar = value(kAXExtrasMenuBarAttribute, of: app) else { return [] }
        return names(in: bar as! AXUIElement, depth: 6)
    }

    private static func names(in element: AXUIElement, depth: Int) -> [String] {
        (value(kAXChildrenAttribute, of: element) as? [AXUIElement] ?? []).flatMap { child in
            let own = [kAXRoleAttribute, kAXTitleAttribute, kAXDescriptionAttribute]
                .compactMap { value($0, of: child) as? String }.joined(separator: "/")
            return ["\(own) \(frame(of: child).map { "\($0)" } ?? "nowhere")"]
                + (depth > 0 ? names(in: child, depth: depth - 1) : [])
        }
    }

    /// Where something in the app's open menu is, looked up by its title or
    /// by what a screen reader would call it.
    static func menuItem(_ name: String, of pid: pid_t) -> CGRect? {
        let app = AXUIElementCreateApplication(pid)
        guard let bar = value(kAXExtrasMenuBarAttribute, of: app) else { return nil }
        return search(bar as! AXUIElement, for: name, depth: 6)
    }

    /// The same for something in one of its windows.
    static func windowItem(_ name: String, of pid: pid_t) -> CGRect? {
        let app = AXUIElementCreateApplication(pid)
        let windows = value(kAXWindowsAttribute, of: app) as? [AXUIElement] ?? []
        return windows.lazy.compactMap { search($0, for: name, depth: 12) }.first
    }

    private static func search(_ element: AXUIElement, for name: String, depth: Int) -> CGRect? {
        for child in value(kAXChildrenAttribute, of: element) as? [AXUIElement] ?? [] {
            let names = [kAXTitleAttribute, kAXDescriptionAttribute, kAXValueAttribute].map {
                value($0, of: child) as? String
            }
            // macOS adds an item's badge to its title.
            let isIt = names.contains { $0 == name || $0?.hasPrefix(name + ",") == true
                || $0?.hasPrefix(name + " ") == true }
            if isIt, let frame = frame(of: child), frame.width > 0 { return frame }
            if depth > 0, let found = search(child, for: name, depth: depth - 1) { return found }
        }
        return nil
    }

    private static func value(_ name: String, of element: AXUIElement) -> CFTypeRef? {
        var result: CFTypeRef?
        AXUIElementCopyAttributeValue(element, name as CFString, &result)
        return result
    }

    private static func frame(of element: AXUIElement) -> CGRect? {
        guard let position = value(kAXPositionAttribute, of: element),
            let size = value(kAXSizeAttribute, of: element)
        else { return nil }
        var frame = CGRect.zero
        AXValueGetValue(position as! AXValue, .cgPoint, &frame.origin)
        AXValueGetValue(size as! AXValue, .cgSize, &frame.size)
        return frame
    }

    /// False when the machine does not allow it.
    static func screenshot(to file: URL, window: Int? = nil) -> Bool {
        let tool = Process()
        tool.executableURL = URL(filePath: "/usr/sbin/screencapture")
        // -x keeps it quiet, -C draws the pointer.
        tool.arguments =
            (window.map { ["-x", "-o", "-l\($0)"] } ?? ["-x", "-C"]) + [file.path]
        try? tool.run()
        tool.waitUntilExit()
        return tool.terminationStatus == 0 && FileManager.default.fileExists(atPath: file.path)
    }
}

/// A screenshot of the main screen, to measure in.
struct Photo {
    private let bitmap: NSBitmapImageRep
    private let scale: CGFloat

    init?(_ file: URL) {
        guard let data = try? Data(contentsOf: file), let screen = NSScreen.screens.first,
            let bitmap = NSBitmapImageRep(data: data)?
                .converting(to: .sRGB, renderingIntent: .relativeColorimetric)
        else { return nil }
        self.bitmap = bitmap
        scale = CGFloat(bitmap.pixelsWide) / screen.frame.width
    }

    /// How clearly the text in this place stands out: its strongest pixel
    /// against the most common colour there. 4.5 is easy to read, 1 is nothing.
    func contrast(in place: CGRect) -> Double {
        var counts: [Int: Int] = [:]
        var lights: [Double] = []
        for y in Int(place.minY * scale)..<Int(place.maxY * scale) {
            for x in Int(place.minX * scale)..<Int(place.maxX * scale) {
                guard let colour = bitmap.colorAt(x: x, y: y) else { continue }
                let light = Self.luminance(colour)
                lights.append(light)
                counts[Int(light * 200), default: 0] += 1
            }
        }
        guard let common = counts.max(by: { $0.value < $1.value })?.key else { return 0 }
        let ground = (Double(common) + 0.5) / 200
        return lights.map { (max($0, ground) + 0.05) / (min($0, ground) + 0.05) }.max() ?? 0
    }

    private static func luminance(_ colour: NSColor) -> Double {
        func light(_ part: CGFloat) -> Double {
            part <= 0.04045 ? part / 12.92 : pow((part + 0.055) / 1.055, 2.4)
        }
        return 0.2126 * light(colour.redComponent) + 0.7152 * light(colour.greenComponent)
            + 0.0722 * light(colour.blueComponent)
    }
}
