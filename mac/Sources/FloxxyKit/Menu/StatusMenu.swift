import AppKit

/// What the menu shows. It is read afresh each time the menu opens.
public struct MenuState: Equatable {
    public var soundsOn: Bool
    public var volume: Float
    public var chicken: String
    public var size: Size
    public var isPaused: Bool
    public var hotKeyWorks: Bool
    public var inScreenshots: Bool
    public var login: LoginItemState
}

public protocol MenuActions: AnyObject {
    var menuState: MenuState { get }
    func setSoundsOn(_ on: Bool)
    func setVolume(_ volume: Float)
    /// The user let go of the volume slider.
    func volumeSettled()
    func openPicker()
    func setSize(_ size: Size)
    func togglePause()
    func setInScreenshots(_ on: Bool)
    func toggleStartAtLogin()
    func openAbout()
    func quit()
    /// Before what the menu item with this title does.
    func willPick(_ title: String)
    /// While the menu is open it handles the shortcut itself.
    func menuOpened()
    func menuClosed()
}

/// The menu behind the menu bar item.
public final class StatusMenu: NSObject, NSMenuDelegate {
    public let menu = NSMenu()

    private unowned let actions: any MenuActions
    private let hotKey: HotKeyCombo

    let sounds: SwitchRow
    let volume = VolumeRow()
    let size: SizeRow
    let screenshots: SwitchRow
    let login: SwitchRow
    private let picker = NSMenuItem()
    private let pause = NSMenuItem()

    init(actions: any MenuActions, hotKey: HotKeyCombo, options: DisplayOptions) {
        self.actions = actions
        self.hotKey = hotKey
        // Each row reads the menu's own state again after it has acted.
        var refresh: () -> Void = {}
        sounds = SwitchRow("Sounds", options: options) {
            actions.setSoundsOn(!actions.menuState.soundsOn)
            refresh()
        }
        size = SizeRow { actions.setSize($0) }
        screenshots = SwitchRow("Show in screenshots", options: options) {
            actions.setInScreenshots(!actions.menuState.inScreenshots)
            refresh()
        }
        login = SwitchRow("Start at login", options: options) {
            actions.toggleStartAtLogin()
            refresh()
        }
        super.init()
        refresh = { [weak self] in self?.refresh() }
        volume.onChange = { actions.setVolume($0) }
        volume.onRelease = { actions.volumeSettled() }
        menu.delegate = self
        menu.autoenablesItems = false
        build()
        self.refresh()
    }

    private func build() {
        set(up: picker, "Pick a chicken…") { [unowned self] in actions.openPicker() }
        set(up: pause, "Pause") { [unowned self] in actions.togglePause() }
        let about = NSMenuItem()
        set(up: about, "About Floxxy") { [unowned self] in actions.openAbout() }
        let quit = NSMenuItem()
        set(up: quit, "Quit") { [unowned self] in actions.quit() }

        menu.items = [
            item("Sounds", sounds), item("Volume", volume), .separator(),
            picker, item("Size", size), pause,
            item("Show in screenshots", screenshots), item("Start at login", login), .separator(), about, quit,
        ]
    }

    /// An item with a control in it. AppKit still uses its title for finding
    /// it by typing.
    private func item(_ title: String, _ row: MenuRow) -> NSMenuItem {
        let item = NSMenuItem()
        item.title = title
        item.view = row
        return item
    }

    private func set(up item: NSMenuItem, _ title: String, _ action: @escaping () -> Void) {
        item.title = title
        item.representedObject = Pick(action)
        item.target = self
        item.action = #selector(picked)
    }

    @objc private func picked(_ item: NSMenuItem) {
        actions.willPick(item.title)
        (item.representedObject as? Pick)?.action()
    }

    public func refresh() {
        let state = actions.menuState
        sounds.show(state.soundsOn)
        volume.show(state.volume, isEnabled: state.soundsOn)
        picker.badge = NSMenuItemBadge(string: state.chicken)
        size.show(state.size)
        pause.state = state.isPaused ? .on : .off
        for row in rows { row.isBesideTick = state.isPaused }
        pause.keyEquivalent = state.hotKeyWorks ? String(hotKey.letter) : ""
        pause.keyEquivalentModifierMask = [.control, .option, .command]
        screenshots.show(state.inScreenshots)
        // While macOS waits for the user to allow it, it is not on yet.
        login.show(state.login == .on)
    }

    public func menuNeedsUpdate(_ menu: NSMenu) { refresh() }
    public func menuWillOpen(_ menu: NSMenu) { actions.menuOpened() }

    public func menuDidClose(_ menu: NSMenu) {
        highlight(nil)
        actions.menuClosed()
    }

    public func menu(_ menu: NSMenu, willHighlight item: NSMenuItem?) { highlight(item) }

    private var rows: [MenuRow] { [sounds, volume, size, screenshots, login] }

    private func highlight(_ item: NSMenuItem?) {
        for row in rows {
            row.isHighlighted = row === item?.view
            // So the left and right arrows reach it.
            if row.isHighlighted { row.window?.makeFirstResponder(row) }
        }
    }
}

/// What a menu item does when it is picked.
private final class Pick {
    let action: () -> Void
    init(_ action: @escaping () -> Void) { self.action = action }
}
