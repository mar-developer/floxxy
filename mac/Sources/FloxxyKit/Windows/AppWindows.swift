import AppKit
import SwiftUI

/// Opens and closes Floxxy's two ordinary windows: the picker and About.
final class AppWindows: NSObject, NSWindowDelegate {
    private final class Shown {
        let window: NSWindow
        let player: PreviewPlayer
        let arrival: Arrival

        init(window: NSWindow, player: PreviewPlayer, arrival: Arrival) {
            self.window = window
            self.player = player
            self.arrival = arrival
        }
    }

    private let core: any Sim.Type
    private let model: PickerModel
    private let options: DisplayOptions
    private let costs: Costs?
    var hasWindow: Bool { picker != nil || about != nil }
    /// A window opened, moved or closed.
    var onChange: () -> Void = {}
    /// Where the menu bar item is, in screen coordinates.
    var menuBarItem: () -> NSPoint? = { nil }
    /// Tells what became of the picker, for diagnostics.
    var onNews: (String) -> Void = { _ in }
    private var appBefore = AppBefore<NSRunningApplication>()
    private var picker: Shown?
    private var about: Shown?

    init(core: any Sim.Type, model: PickerModel, options: DisplayOptions, costs: Costs? = nil) {
        self.core = core
        self.costs = costs
        self.model = model
        self.options = options
    }

    func showPicker() {
        let shown = picker ?? make(title: "Pick a chicken", points: PickerView.previewPoints) {
            PickerView(model: model, player: $0, options: options)
        }
        picker = shown
        onNews(forDiagnostics("the picker is asked to open, as window \(shown.window.windowNumber)"))
        bringForward(shown)
        onNews(forDiagnostics("the picker is open, \(visiblePicker == nil ? "not to be seen yet" : "and can be seen")"))
    }

    func showAbout(version: String, open: @escaping (URL) -> Void) {
        let shown = about ?? make(title: "About Floxxy", points: AboutView.previewPoints) {
            AboutView(version: version, model: model, player: $0, options: options, open: open)
        }
        about = shown
        bringForward(shown)
    }

    private func make(
        title: String, points: CGFloat, content: (PreviewPlayer) -> some View
    ) -> Shown {
        let player = PreviewPlayer(core: core, points: points, options: options, costs: costs)
        let window = GlassWindow(title: title, content: content(player), options: options)
        player.scale = { [unowned window] in window.backingScaleFactor }
        window.delegate = self
        let arrival = Arrival(window: window, options: options) { [weak self] in
            self?.menuBarItem()
        }
        return Shown(window: window, player: player, arrival: arrival)
    }

    private func bringForward(_ shown: Shown) {
        if !NSApp.isActive { floxxyIsNotInFront() }
        // macOS may have put the other one behind the app the user was in, and
        // would bring only this one back.
        for other in [picker, about].compactMap(\.self)
        where other !== shown && other.window.isVisible && !other.arrival.isLeaving {
            other.window.orderFrontRegardless()
        }
        if !shown.window.isVisible { shown.window.center() }
        shown.player.play()
        shown.arrival.arrive()
        shown.window.makeKeyAndOrderFront(nil)
        NSApp.comeForward()
        // Even if macOS keeps another app active, the window should not open behind it.
        shown.window.orderFrontRegardless()
        onChange()
    }

    /// The window that pictures in these places have to go behind.
    func windowInFront(of places: [CGRect]) -> Int? {
        let ours = [picker, about].compactMap { $0?.window }.filter(\.isVisible)
        // Another app's window may be on top, even of one of two while Floxxy is
        // the app in front. The chicken belongs above that.
        let windows = NSApp.orderedWindows.filter(ours.contains).map { window in
            Cover.Window(number: window.windowNumber, frame: window.frame) {
                self.others(above: window)
            }
        }
        return Cover.window(for: places, among: windows)
    }

    /// What other apps have in front of a window, by its number. Asking macOS
    /// takes most of a millisecond, too long for every step.
    private var known: [Int: (frames: [CGRect], at: Double)] = [:]
    private static let staysKnown = 0.25

    /// Something was put in front of something else.
    func orderChanged() { known = [:] }

    private func others(above window: NSWindow) -> [CGRect] {
        let now = ProcessInfo.processInfo.systemUptime
        if let last = known[window.windowNumber], now - last.at < Self.staysKnown {
            return last.frames
        }
        let frames = Self.askForOthers(above: window)
        known[window.windowNumber] = (frames, now)
        return frames
    }

    /// Where other apps' ordinary windows are, of those in front of this one.
    private static func askForOthers(above window: NSWindow) -> [CGRect] {
        let list = CGWindowListCopyWindowInfo(
            .optionOnScreenAboveWindow, CGWindowID(window.windowNumber))
        let top = NSScreen.screens.first?.frame.maxY ?? 0
        return (list as? [[String: Any]] ?? []).compactMap { entry in
            guard entry[kCGWindowOwnerPID as String] as? pid_t != getpid(),
                entry[kCGWindowLayer as String] as? Int == 0,
                entry[kCGWindowAlpha as String] as? Double ?? 1 > 0,
                let bounds = entry[kCGWindowBounds as String] as? NSDictionary,
                var frame = CGRect(dictionaryRepresentation: bounds)
            else { return nil }
            // This list counts from the top of the first screen.
            frame.origin.y = top - frame.maxY
            return frame
        }
    }

    var isPickerOpen: Bool { picker?.window.isVisible == true }
    #if !APP_STORE
        /// How often the picker came into view or went out of it.
        private(set) var pickerChanges = 0
    #endif
    private var pickerWasSeen = false

    /// macOS says that an app came to the front.
    func cameForward(_ app: NSRunningApplication) { appBefore.cameForward(app) }

    func floxxyIsNotInFront() { appBefore.isInFront(NSWorkspace.shared.frontmostApplication) }

    /// The picker's window, if any of it can be seen.
    var visiblePicker: Int? {
        guard let window = picker?.window, window.isVisible,
            window.occlusionState.contains(.visible)
        else { return nil }
        return window.windowNumber
    }

    func windowDidMove(_ notification: Notification) { onChange() }

    func windowDidChangeBackingProperties(_ notification: Notification) {
        shown(notification.object)?.player.scaleChanged()
    }

    func windowDidChangeOcclusionState(_ notification: Notification) {
        guard let shown = shown(notification.object) else { return }
        if shown.window.occlusionState.contains(.visible) {
            shown.player.play()
        } else {
            shown.player.stop()
        }
        if shown === picker { notePicker() }
    }

    private func notePicker() {
        let isSeen = visiblePicker != nil
        guard isSeen != pickerWasSeen else { return }
        pickerWasSeen = isSeen
        #if !APP_STORE
            pickerChanges += 1
        #endif
        onNews(forDiagnostics(isSeen ? "the picker can be seen" : "the picker can't be seen"))
    }

    /// The window fades out first and is closed after that.
    func windowShouldClose(_ sender: NSWindow) -> Bool {
        guard let shown = shown(sender) else { return true }
        shown.arrival.leave { sender.close() }
        // Hands the keyboard back at once to whatever the user was doing.
        let other = [picker, about].compactMap { $0 }.first { !$0.arrival.isLeaving }
        if let other { other.window.makeKeyAndOrderFront(nil) } else { giveBackFocus() }
        return false
    }

    /// Lets the app the user was in before come to the front, and leaves the
    /// windows open. If it is not certain which one that is, it asks for none
    /// and says so, and macOS decides.
    @discardableResult
    func stepBack() -> Bool {
        guard let app = appBefore.running else { return false }
        NSApp.yieldActivation(to: app)
        app.activate(from: .current)
        return true
    }

    /// Only `deactivate()` would leave no app in front, and the keyboard dead
    /// until the next click.
    private func giveBackFocus() {
        guard NSApp.isActive else { return }
        // Lets macOS choose. The chicken's panels do not hide.
        if !stepBack() { NSApp.hide(nil) }
    }

    func windowWillClose(_ notification: Notification) {
        guard let closing = shown(notification.object) else { return }
        closing.player.stop()
        if closing === picker {
            picker = nil
            notePicker()
            onNews(forDiagnostics("the picker is closed"))
        }
        if closing === about { about = nil }
        onChange()
    }

    private func shown(_ window: Any?) -> Shown? {
        [picker, about].compactMap { $0 }.first { $0.window === window as? NSWindow }
    }
}

extension NSApplication {
    /// Brings Floxxy forward after the user picked something from its menu.
    ///
    /// `activate()` waits for the app in front to give way, which it has no
    /// reason to do for a menu bar app, and the window then opens behind it.
    func comeForward() { activate(ignoringOtherApps: true) }
}
