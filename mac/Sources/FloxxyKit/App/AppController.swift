import AppKit
import ApplicationServices

/// The running app: the engine plus the menu bar item, the windows, the
/// shortcut and the system's comings and goings.
final class AppController: NSObject, NSApplicationDelegate, MenuActions {
    let engine: Engine
    let mouse = Mouse()
    let hotKeyCombo = HotKeyCombo.standard

    private let ticker = ScreenTicker()
    private let clipPlayer = ClipPlayer()
    private let soundOutput = SoundOutput()
    private let costs: Costs?
    private let options = DisplayOptions.system
    private let model: PickerModel
    private let windows: AppWindows
    private let login: any LoginItem = SystemLoginItem()
    private let diagnostics: URL?

    private var statusItem: NSStatusItem?
    private var statusMenu: StatusMenu?
    private var handoff: MenuHandoff!
    private var isMenuOpen = false
    private var lastHenClick = 0.0
    private var inputWatch: [Any] = []
    #if !APP_STORE
        /// What lately happened around the menu and the picker, for diagnostics.
        private var menuTrace: [String] = []
    #endif
    private var hotKey: HotKey?
    private var diagnosticsSignal: (any DispatchSourceSignal)?
    /// Tells macOS not to slow the app down for being in the background.
    private var activity: (any NSObjectProtocol)?

    init(core: any Sim.Type, diagnostics: URL?) {
        self.diagnostics = diagnostics
        costs = diagnostics.map { _ in Costs() }
        let engine = Engine(
            core: core, seed: .random(in: .min ... .max),
            store: SettingsStore(defaults: .standard),
            parts: Engine.Parts(
                mouse: mouse, frames: ticker, timer: SystemWakeTimer(),
                clock: { ProcessInfo.processInfo.systemUptime }, desktop: DesktopSpace.current,
                makeSurface: { FloatingPanel() }, clips: ClipLibrary(bundle: .main),
                clipPlayer: clipPlayer, costs: costs,
                // What Apple's headers name for windows and their contents that
                // have to change as one.
                together: { changes in
                    NSAnimationContext.runAnimationGroup { context in
                        context.duration = 0
                        changes()
                    }
                }, commit: { CATransaction.flush() }))
        self.engine = engine
        model = PickerModel(catalog: engine.catalog, current: engine.settings.chicken) {
            engine.pick($0)
        }
        windows = AppWindows(core: core, model: model, options: options, costs: costs)
        super.init()
        windows.menuBarItem = { [weak self] in
            (self?.menuBarItemFrame).map { NSPoint(x: $0.midX, y: $0.midY) }
        }
        windows.onChange = { [weak engine, weak windows] in
            guard let engine, let windows else { return }
            windows.orderChanged()
            engine.board.windowInFront =
                windows.hasWindow ? { [weak windows] in windows?.windowInFront(of: $0) } : nil
            engine.windowsChanged()
        }
        handoff = MenuHandoff(
            MenuHandoff.Parts(
                isActive: { NSApp.isActive },
                isOtherInFront: {
                    NSWorkspace.shared.frontmostApplication.map { $0 != .current } ?? false
                },
                stepBack: { [windows] in windows.stepBack() },
                open: { [weak self] in self?.openMenu() },
                onDecision: { [weak self] in
                    self?.updateInputWatch()
                    self?.report($0)
                },
                clock: { ProcessInfo.processInfo.systemUptime }, timer: SystemWakeTimer()))
        windows.onNews = { [weak self] in self?.report($0) }
        engine.onScreenChange = { [ticker] index in
            let screens = NSScreen.screens
            ticker.follow(screens.indices.contains(index) ? screens[index] : nil)
        }
    }

    // MARK: Coming and going

    func applicationDidFinishLaunching(_ notification: Notification) {
        NSApp.mainMenu = Self.shortcutsMenu()
        let hotKey = HotKey(hotKeyCombo) { [weak self] in
            self?.togglePause()
            self?.report("the shortcut was pressed")
        }
        hotKey.register()
        self.hotKey = hotKey
        // The user may have changed this in System Settings since last time.
        engine.rememberStartAtLogin(login.state != .off)
        addStatusItem()
        watchTheSystem()
        soundOutput.watch { [clipPlayer] in clipPlayer.outputChanged() }
        startDiagnostics()
        engine.start()
        pauseChanged()
        // Whoever asked for diagnostics can see from the first that the app is ready.
        writeDiagnostics()
    }

    func applicationWillTerminate(_ notification: Notification) {
        engine.shutDown()
        hotKey?.unregister()
    }

    /// Opening Floxxy again while it runs. Whoever does that wants to see the
    /// chicken, so a pause ends. There is no main window to bring back, so show
    /// the one people are most likely after.
    func applicationShouldHandleReopen(_ sender: NSApplication, hasVisibleWindows: Bool) -> Bool {
        setPaused(false)
        if !hasVisibleWindows { openPicker() }
        return false
    }

    private func addStatusItem() {
        let menu = StatusMenu(actions: self, hotKey: hotKeyCombo, options: options)
        let item = NSStatusBar.system.statusItem(withLength: NSStatusItem.squareLength)
        item.button?.image = MenuBarIcon.image
        item.button?.toolTip = "Floxxy"
        // Only used while the item has no menu: see `updateMenuBarItem`.
        item.button?.target = self
        item.button?.action = #selector(menuBarItemClicked)
        item.button?.sendAction(on: [.leftMouseDown, .rightMouseDown])
        statusItem = item
        statusMenu = menu
        updateMenuBarItem()
    }

    /// Nothing until macOS has given it a place in the menu bar, which takes a
    /// moment after the start. Until then its window has no height and lies in a
    /// corner of the main screen.
    private var menuBarItemFrame: NSRect? {
        (statusItem?.button?.window?.frame).flatMap { $0.isEmpty ? nil : $0 }
    }

    private func watchTheSystem() {
        NotificationCenter.default.addObserver(
            self, selector: #selector(screensChanged),
            name: NSApplication.didChangeScreenParametersNotification, object: nil)
        let workspace = NSWorkspace.shared.notificationCenter
        for (name, action) in [
            (NSWorkspace.screensDidSleepNotification, #selector(screensSlept)),
            (NSWorkspace.screensDidWakeNotification, #selector(screensWoke)),
            (NSWorkspace.sessionDidResignActiveNotification, #selector(otherUserCame)),
            (NSWorkspace.sessionDidBecomeActiveNotification, #selector(userCameBack)),
            (NSWorkspace.didActivateApplicationNotification, #selector(someAppCameForward)),
        ] {
            workspace.addObserver(self, selector: action, name: name, object: nil)
        }
        windows.floxxyIsNotInFront()
    }

    // Another app's window may now be on top of Floxxy's, or no longer.
    func applicationDidBecomeActive(_ notification: Notification) {
        windows.orderChanged()
        updateMenuBarItem()
        engine.windowsChanged()
    }

    func applicationDidResignActive(_ notification: Notification) {
        trace("Floxxy is no longer in front")
        windows.floxxyIsNotInFront()
        windows.orderChanged()
        updateMenuBarItem()
        engine.windowsChanged()
        handoff.frontChanged()
    }

    @objc private func someAppCameForward(_ notification: Notification) {
        guard let app = notification.userInfo?[NSWorkspace.applicationUserInfoKey]
            as? NSRunningApplication
        else { return }
        windows.cameForward(app)
        handoff.frontChanged()
    }

    @objc private func screensChanged() {
        ticker.screensChanged()
        engine.screensChanged()
    }

    @objc private func screensSlept() {
        handoff.cancel(because: "the screen went to sleep")
        engine.setAbsent(.screensAsleep, true)
    }

    @objc private func screensWoke() { engine.setAbsent(.screensAsleep, false) }

    @objc private func otherUserCame() {
        handoff.cancel(because: "another user came")
        engine.setAbsent(.otherUser, true)
    }

    @objc private func userCameBack() { engine.setAbsent(.otherUser, false) }

    /// Floxxy shows no menu of its own at the top of the screen, but the
    /// shortcuts in this one still work in its windows.
    private static func shortcutsMenu() -> NSMenu {
        let items = NSMenu()
        items.addItem(
            withTitle: "Close", action: #selector(NSWindow.performClose), keyEquivalent: "w")
        items.addItem(
            withTitle: "Quit Floxxy", action: #selector(NSApplication.terminate), keyEquivalent: "q")
        let holder = NSMenuItem()
        holder.submenu = items
        let menu = NSMenu()
        menu.addItem(holder)
        return menu
    }

    // MARK: The menu

    var menuState: MenuState {
        MenuState(
            soundsOn: engine.settings.soundsOn, volume: engine.settings.volume,
            chicken: model.currentName, size: engine.settings.size, isPaused: engine.isPaused,
            // The menu puts the shortcut aside while it is open, so ask
            // whether it was working before that.
            hotKeyWorks: hotKeyWorked ?? hotKey?.isRegistered ?? false,
            inScreenshots: engine.settings.inScreenshots, login: login.state)
    }

    private var hotKeyWorked: Bool?

    /// AppKit opens the menu by itself, except on macOS 27 while Floxxy is the
    /// app in front. There the item has no menu, and a click calls
    /// `menuBarItemClicked`. See `MenuHandoff`.
    private func updateMenuBarItem() {
        statusItem?.menu = opensMenuItself ? nil : statusMenu?.menu
        updateInputWatch()
    }

    private var opensMenuItself: Bool {
        guard #available(macOS 27, *) else { return false }
        return NSApp.isActive && !isMenuOpen
    }

    /// Notices a click or key that follows a click on the menu bar item. Keys
    /// only if they are meant for Floxxy.
    private func updateInputWatch() {
        guard opensMenuItself || handoff.isWaiting else {
            inputWatch.forEach(NSEvent.removeMonitor)
            inputWatch = []
            return
        }
        guard inputWatch.isEmpty else { return }
        let clicks: NSEvent.EventTypeMask = [.leftMouseDown, .rightMouseDown, .otherMouseDown]
        let elsewhere = NSEvent.addGlobalMonitorForEvents(matching: clicks) { [weak self] event in
            guard let self,
                statusItem?.button?.window?.frame.contains(event.locationInWindow) != true
            else { return }
            handoff.otherInput(at: event.timestamp)
        }
        let here = NSEvent.addLocalMonitorForEvents(matching: clicks.union(.keyDown)) {
            [weak self] event in
            self?.handoff.otherInput(at: event.timestamp)
            return event
        }
        inputWatch = [elsewhere, here].compactMap(\.self)
    }

    #if APP_STORE
    private func trace(_ what: @autoclosure () -> String) {}
    private func report(_ what: @autoclosure () -> String) {}
    #else
    private func trace(_ what: String) {
        guard diagnostics != nil else { return }
        menuTrace = menuTrace.suffix(59) + [Self.clock.string(from: .now) + " " + what]
    }

    private static let clock: DateFormatter = {
        let clock = DateFormatter()
        clock.locale = Locale(identifier: "en_US_POSIX")
        clock.dateFormat = "HH:mm:ss.SSS"
        return clock
    }()

    /// Also writes it down at once, so that nobody has to ask in time.
    private func report(_ what: String) {
        guard diagnostics != nil else { return }
        trace(what)
        writeDiagnostics()
    }
    #endif

    @objc private func menuBarItemClicked() {
        let now = ProcessInfo.processInfo.systemUptime
        var made = now
        // A screen reader presses the item without a click, and then the current
        // event is an older one.
        if let event = NSApp.currentEvent, [.leftMouseDown, .rightMouseDown].contains(event.type),
            event.window == statusItem?.button?.window, event.timestamp > lastHenClick
        {
            made = event.timestamp
            lastHenClick = made
            report(String(format: "the hen was clicked %.0f ms ago", (now - made) * 1000))
        } else {
            report("the hen was pressed without a click")
        }
        handoff.clicked(at: made)
        updateInputWatch()
    }

    private func openMenu() {
        statusItem?.menu = statusMenu?.menu
        statusItem?.button?.performClick(nil)
    }

    func menuOpened() {
        isMenuOpen = true
        // Another click on the hen can open it before the first one does.
        handoff.cancel(because: "it is open already")
        report("the menu is open")
        // With the shortcut registered, macOS would keep the key press from
        // the open menu and deliver it only after the menu had closed.
        hotKeyWorked = hotKey?.isRegistered
        hotKey?.unregister()
    }

    func menuClosed() {
        engine.saveVolume()
        hotKey?.register()
        hotKeyWorked = nil
        isMenuOpen = false
        report("the menu is closed")
        updateMenuBarItem()
    }

    func willPick(_ title: String) { report("“\(title)” was chosen") }

    func setSoundsOn(_ on: Bool) { engine.setSoundsOn(on) }
    func setVolume(_ volume: Float) { engine.setVolume(volume) }
    func volumeSettled() { engine.volumeSettled() }
    func setSize(_ size: Size) { engine.setSize(size) }
    func setInScreenshots(_ on: Bool) { engine.setInScreenshots(on) }

    func openPicker() { windows.showPicker() }

    func openAbout() {
        windows.showAbout(version: Version.current) { NSWorkspace.shared.open($0) }
    }

    func quit() { NSApp.terminate(nil) }

    func togglePause() {
        setPaused(!engine.isPaused)
    }

    private func setPaused(_ paused: Bool) {
        engine.setPaused(paused)
        pauseChanged()
    }

    private func pauseChanged() {
        let isPaused = engine.isPaused
        statusItem?.button?.appearsDisabled = isPaused
        if isPaused {
            activity.map(ProcessInfo.processInfo.endActivity)
            activity = nil
        } else if activity == nil {
            activity = ProcessInfo.processInfo.beginActivity(
                options: .userInitiatedAllowingIdleSystemSleep, reason: "The chicken is out")
        }
    }

    func toggleStartAtLogin() {
        do {
            if login.state == .on { try login.turnOff() } else { try login.turnOn() }
        } catch {
            // Turning it on can end in "the user has to allow this first",
            // which is handled below. Anything else is worth an explanation.
            if login.state != .needsApproval { afterMenu { $0.explain(error) } }
        }
        if login.state == .needsApproval { afterMenu { $0.login.openSystemSettings() } }
        engine.rememberStartAtLogin(login.state != .off)
    }

    /// Closes the menu, which stays open for its switches, and goes on once
    /// it is gone.
    private func afterMenu(_ action: @escaping @MainActor @Sendable (AppController) -> Void) {
        statusMenu?.menu.cancelTracking()
        RunLoop.main.perform(inModes: [.default]) { [weak self] in
            MainActor.assumeIsolated { self.map(action) }
        }
    }

    private func explain(_ error: any Error) {
        let alert = NSAlert()
        alert.messageText = "Floxxy couldn’t change “Start at login”"
        alert.informativeText = error.localizedDescription
        NSApp.comeForward()
        alert.runModal()
    }

    // MARK: Diagnostics

    #if APP_STORE
    private func startDiagnostics() {}
    private func writeDiagnostics() {}
    #else
    /// With `--diagnostics <file>`, `kill -USR1` makes the app write down what
    /// it is doing. Without the option nothing is ever written.
    private func startDiagnostics() {
        guard diagnostics != nil else { return }
        signal(SIGUSR1, SIG_IGN)
        let source = DispatchSource.makeSignalSource(signal: SIGUSR1, queue: .main)
        source.setEventHandler { [weak self] in
            MainActor.assumeIsolated { self?.writeDiagnostics() }
        }
        source.resume()
        diagnosticsSignal = source
    }

    private func writeDiagnostics() {
        guard let diagnostics else { return }
        let menuFrame = menuBarItemFrame.map(DesktopSpace.current().rect)
        let settings = engine.settings
        let body = engine.catalog.first { $0.id == settings.chicken }?.body
        let report = Diagnostics(
            pid: getpid(), isHen: body == .hen, isPickerOpen: windows.isPickerOpen,
            pickerWindow: windows.visiblePicker, pickerChanges: windows.pickerChanges,
            accessibilityAllowed: AXIsProcessTrusted(),
            inputMonitoringAllowed: CGPreflightListenEventAccess(),
            postingEventsAllowed: CGPreflightPostEventAccess(),
            screenRecordingAllowed: CGPreflightScreenCaptureAccess(),
            isListening: mouse.isListening, mouse: mouse.counts, steps: engine.stepCount,
            state: "\(engine.state)", wait: engine.wait.isFinite ? engine.wait : nil,
            pictures: engine.board.ids, cues: engine.sounds.cueCounts,
            hasEgg: engine.hasEgg, hatchlings: engine.hatchlings, arrivals: engine.arrivals,
            samples: engine.sounds.sampleCount, clipsPlayed: clipPlayer.playCount,
            seconds: costs?.seconds ?? Costs.Seconds(),
            chicken: settings.chicken.value, size: settings.size.rawValue,
            soundsOn: settings.soundsOn, volume: settings.volume, paused: engine.isPaused, startAtLogin: login.state.rawValue,
            hotKeyRegistered: hotKey?.isRegistered ?? false, hotKeyPresses: hotKey?.pressCount ?? 0,
            highlighted: statusMenu?.menu.highlightedItem?.title,
            menuTrace: menuTrace,
            isDark: NSApp.effectiveAppearance.bestMatch(from: [.aqua, .darkAqua]) == .darkAqua,
            isSolid: options.isSolid, reducesMotion: options.reducesMotion,
            menuBarItem: menuFrame.map { [$0.x, $0.y, $0.w, $0.h] })
        do {
            try JSONEncoder().encode(report).write(to: diagnostics, options: .atomic)
        } catch {
            NSLog("The diagnostics could not be written: %@", "\(error)")
        }
    }
    #endif
}

#if !APP_STORE
struct Diagnostics: Codable {
    var pid: pid_t
    var isHen: Bool
    var isPickerOpen: Bool
    /// The number of the picker's window, while any of it can be seen.
    var pickerWindow: Int?
    /// How often it came into view or went out of it.
    var pickerChanges: Int
    var accessibilityAllowed: Bool
    var inputMonitoringAllowed: Bool
    var postingEventsAllowed: Bool
    var screenRecordingAllowed: Bool
    var isListening: Bool
    var mouse: Mouse.Counts
    var steps: Int
    var state: String
    /// How long the core last asked to wait, unless that was for ever.
    var wait: Float?
    var pictures: [UInt32]
    var cues: [String: Int]
    /// Her egg or its shell, and the hatchlings that have come out of theirs.
    var hasEgg: Bool
    var hatchlings: Int
    /// How often a chicken came. Picking another or pausing sends her egg and
    /// her hatchlings away.
    var arrivals: Int
    /// The clucks the volume slider asked for.
    var samples: Int
    /// What macOS agreed to play, of both.
    var clipsPlayed: Int
    var seconds: Costs.Seconds
    var chicken: UInt16
    var size: String
    var soundsOn: Bool
    var volume: Float
    var paused: Bool
    var startAtLogin: String
    var hotKeyRegistered: Bool
    var hotKeyPresses: Int
    /// The menu item under the pointer or the arrow keys.
    var highlighted: String?
    /// What happened around the menu and the picker lately, and at what time.
    var menuTrace: [String]
    var isDark: Bool
    var isSolid: Bool
    var reducesMotion: Bool
    /// Missing while macOS has not placed it yet, as in the first report.
    var menuBarItem: [Float]?
}
#endif
