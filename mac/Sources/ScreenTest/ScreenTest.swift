import AppKit
import Watching

final class ScreenTest {
    private let realAppURL: URL
    /// The same app, but the chicken tires within seconds. See scripts/build-app.sh.
    private let quickAppURL: URL
    private var appURL: URL
    private let results: URL
    private let diagnosticsFile: URL
    private var backdrop = Backdrop()

    private var floxxy: NSRunningApplication?
    /// The same one, checked. Nothing else is ever sent a signal.
    private var copy: RunningCopy?
    private var lines: [String] = []
    private var failures = 0
    private var pictureCount = 0

    init(appURL: URL, quickAppURL: URL, results: URL) {
        realAppURL = appURL
        self.appURL = appURL
        self.quickAppURL = quickAppURL
        self.results = results
        diagnosticsFile = results.appending(path: "diagnostics.json")
    }

    private var pid: pid_t { floxxy?.processIdentifier ?? 0 }

    // MARK: Keeping score

    private func log(_ line: String) {
        print(line)
        fflush(stdout)
        lines.append(line)
        try? lines.joined(separator: "\n").write(
            to: results.appending(path: "results.txt"), atomically: true, encoding: .utf8)
    }

    private func check(_ name: String, _ passed: Bool, _ detail: String = "") {
        if !passed { failures += 1 }
        log("\(passed ? "ok     " : "FAILED ") \(name)\(detail.isEmpty ? "" : ": \(detail)")")
    }

    private func note(_ text: String) { log("note    \(text)") }

    @discardableResult
    private func screenshot(_ name: String, window: Int? = nil) -> URL {
        pictureCount += 1
        let file = results.appending(path: String(format: "%02d-%@.png", pictureCount, name))
        if !Eyes.screenshot(to: file, window: window) { check("screenshot \(name)", false) }
        return file
    }

    /// Text on the glass has to be easy to read whatever is behind it.
    private func checkContrast(_ where_: String, _ texts: [(String, CGRect)], in photo: Photo?) {
        guard let photo, !texts.isEmpty else { return check("\(where_): contrast", false) }
        let missing = texts.filter { $0.1.isEmpty }.map(\.0)
        guard missing.isEmpty else { return check("\(where_): the text is there", false, "\(missing)") }
        let found = texts.map { ($0.0, photo.contrast(in: $0.1)) }
        let faint = found.filter { $0.1 < 4.5 }
        let list = found.map { String(format: "%@ %.1f", $0.0, $0.1) }.joined(separator: ", ")
        check("\(where_): all text is at least 4.5 to 1", faint.isEmpty, list)
    }

    // MARK: The app

    private func launch() async -> Bool {
        try? FileManager.default.removeItem(at: diagnosticsFile)
        let configuration = NSWorkspace.OpenConfiguration()
        configuration.activates = false
        configuration.arguments = ["--diagnostics", diagnosticsFile.path]
        // Started by macOS like any other app, so it has none of the
        // permissions this test was given.
        do {
            floxxy = try await NSWorkspace.shared.openApplication(
                at: appURL, configuration: configuration)
        } catch {
            check("the app starts", false, "\(error)")
            return false
        }
        copy = floxxy.flatMap { RunningCopy($0.processIdentifier, of: appURL) }
        guard copy != nil else {
            check("the app that runs is the one under test", false)
            return false
        }
        // It writes this by itself once it is ready.
        let isReady = await eventually(within: 20) {
            self.readDiagnostics(self.diagnosticsFile)?["pid"] as? Int == Int(self.pid)
        }
        check("the app says it is ready", isReady)
        let appeared = await eventually { !self.panels().isEmpty }
        check("a picture appears", appeared)
        return true
    }

    private func readDiagnostics(_ file: URL) -> [String: Any]? {
        guard let data = try? Data(contentsOf: file) else { return nil }
        return try? JSONSerialization.jsonObject(with: data) as? [String: Any]
    }

    private func diagnose(_ file: URL? = nil) async -> [String: Any] {
        let diagnosticsFile = file ?? diagnosticsFile
        try? FileManager.default.removeItem(at: diagnosticsFile)
        guard copy?.signal(SIGUSR1) == true else {
            check("the app is there to be asked", false)
            return [:]
        }
        var report: [String: Any] = [:]
        _ = await eventually {
            report = self.readDiagnostics(diagnosticsFile) ?? [:]
            return !report.isEmpty
        }
        return report
    }

    private var menuBarItem: CGRect?

    /// The app's panels. Usually at the menu bar's level, where the menu bar
    /// item is too, and among the ordinary windows while behind the picker.
    private func panels() -> [ListedWindow] {
        Eyes.windows(of: pid).filter { window in
            let level = NSWindow.Level.statusBar.rawValue
            return (window.layer == level && window.frame != menuBarItem)
                || (window.layer == 0 && !isOrdinary(window))
        }
    }

    /// The picker or About.
    private func isOrdinary(_ window: ListedWindow) -> Bool {
        window.layer == 0 && !window.title.isEmpty
    }

    /// The panel the chicken is in: the biggest one.
    private func chicken() -> CGRect? {
        panels().map(\.frame).max { $0.width < $1.width }
    }

    private func distance(_ frame: CGRect?, to point: CGPoint) -> Double {
        guard let frame else { return .infinity }
        return hypot(frame.midX - point.x, frame.midY - point.y)
    }

    private func gap(to point: CGPoint) -> String {
        chicken().map { "\(Int(distance($0, to: point))) points away" } ?? "there is no picture"
    }

    private func openMenu(slowly: Bool = false) async {
        guard let menuBarItem else { return check("menu bar item found", false) }
        sinceClick = ["before: \(scene)"]
        let began = Date.now
        let middle = CGPoint(x: menuBarItem.midX, y: menuBarItem.midY)
        if slowly { await Hands.slowClick(at: middle) } else { Hands.click(at: middle) }
        while Date.now.timeIntervalSince(began) < 0.6 {
            await pause(0.05)
            noteScene(at: Date.now.timeIntervalSince(began))
        }
    }

    /// What the screen went through since the last click on the menu bar item,
    /// told only if the menu did not open.
    private var sinceClick: [String] = []

    /// The app in front and Floxxy's windows with their levels, front to back.
    private var scene: String {
        let front = NSWorkspace.shared.frontmostApplication?.localizedName ?? "nothing"
        let windows = Eyes.windows(of: pid).map {
            "\($0.title.isEmpty ? "untitled" : $0.title) \($0.layer) \($0.frame)"
        }
        return "\(front) in front; \(windows.joined(separator: ", "))"
    }

    private func noteScene(at seconds: Double) {
        let now = scene
        guard sinceClick.last?.hasSuffix(now) != true else { return }
        sinceClick.append(String(format: "%.2f s: ", seconds) + now)
    }

    /// Closes the menu if it is still open, and moves out of its way.
    private func leaveMenu() async {
        if Eyes.menuIsOpen(of: pid) { await Hands.press(Hands.escape) }
        await Hands.glide(to: CGPoint(x: backdropFrame.minX + 200, y: 400), seconds: 0.3)
        await pause(0.3)
    }

    private func menuFrame(_ name: String) async -> CGRect? {
        var frame: CGRect?
        _ = await eventually(within: 3) {
            frame = Eyes.menuItem(name, of: self.pid)
            return frame != nil
        }
        if frame == nil {
            screenshot("no-item")
            check("the menu has “\(name)”", false)
            note("it has: \(Eyes.menuNames(of: pid))")
            noteScene(at: 3.6)
            for line in sinceClick { note("the click on the hen, \(line)") }
        }
        return frame
    }

    /// Opens the menu and clicks the item with this title.
    private func pickFromMenu(_ title: String) async {
        await openMenu()
        if let frame = await menuFrame(title) {
            let middle = CGPoint(x: frame.midX, y: frame.midY)
            await Hands.glide(to: middle, seconds: 0.2)
            Hands.click(at: middle)
            // On a slow machine it is still fading, and an Escape meant for
            // it would close the window it just opened.
            _ = await eventually(within: 2) { !Eyes.menuIsOpen(of: self.pid) }
            await pause(0.5)
        }
        await leaveMenu()
    }

    /// Right after the app starts, macOS has not put the item in its place yet.
    private func readMenuBarItem(_ report: [String: Any]) {
        guard let frame = report["menuBarItem"] as? [Double], frame.count == 4 else { return }
        menuBarItem = CGRect(x: frame[0], y: frame[1], width: frame[2], height: frame[3])
    }

    private func setting<Value>(_ name: String, _ type: Value.Type = Value.self) async -> Value? {
        await diagnose()[name] as? Value
    }

    // MARK: The test

    func run() async -> Bool {
        try? FileManager.default.createDirectory(at: results, withIntermediateDirectories: true)
        let version = ProcessInfo.processInfo.operatingSystemVersionString
        note("macOS \(version)")
        Self.setReducedEffects(false)
        note(
            "screens: "
                + NSScreen.screens.map { "\($0.frame), scale \($0.backingScaleFactor)" }
                .joined(separator: "; "))
        note(
            "this test may post events: \(CGPreflightPostEventAccess()), "
                + "record the screen: \(CGPreflightScreenCaptureAccess()), "
                + "read other apps' menus: \(AXIsProcessTrusted())")

        NSApp.activate(ignoringOtherApps: true)
        backdrop.window_.makeKeyAndOrderFront(nil)
        await pause(1)
        let middle = CGPoint(x: backdropFrame.midX, y: backdropFrame.midY)
        Hands.move(to: middle)
        await pause(0.3)
        let canPost = hypot(Hands.pointer.x - middle.x, Hands.pointer.y - middle.y) < 2
        check("posted events move the pointer", canPost, "\(Hands.pointer)")
        let othersBefore = Set(Eyes.windows().map(\.owner))

        await tryFullScreen()

        guard await launch() else { return finish() }
        await pause(1)
        await checkPermissions(othersBefore)
        await checkChase()
        await checkClicksGoThrough()
        await checkShortcut()
        await measure()
        await checkMenu()
        await checkMenuKeys()
        await checkWindows()
        await checkFullScreen()
        await checkStartAtLogin()
        await checkQuit()
        await checkForceQuit()
        await checkHatchlings()
        await rehearseLiveMeasuring()
        await checkMeasuringCutShort()
        await showLooks()
        await checkReducedEffects()
        return finish()
    }

    private var backdropFrame: CGRect {
        let frame = backdrop.window_.frame
        let height = NSScreen.screens.first?.frame.maxY ?? 0
        return CGRect(x: frame.minX, y: height - frame.maxY, width: frame.width, height: frame.height)
    }

    private func finish() -> Bool {
        if let floxxy, !floxxy.isTerminated { floxxy.forceTerminate() }
        log(failures == 0 ? "Everything passed" : "\(failures) checks failed")
        return failures == 0
    }

    private func checkPermissions(_ othersBefore: Set<String>) async {
        let report = await diagnose()
        check("the app answers", !report.isEmpty)
        readMenuBarItem(report)
        note("menu bar item at \(menuBarItem.map { "\($0)" } ?? "nowhere")")
        for window in Eyes.windows(of: pid) {
            note("Floxxy's window: layer \(window.layer), \(window.frame)")
        }
        let permissions = [
            "accessibilityAllowed", "inputMonitoringAllowed", "postingEventsAllowed",
            "screenRecordingAllowed",
        ]
        let granted = permissions.filter { report[$0] as? Bool != false }
        check("the app has no permission of any kind", granted.isEmpty, granted.joined(separator: ", "))
        check("its shortcut is registered", report["hotKeyRegistered"] as? Bool == true)
        let newOwners = Set(Eyes.windows().map(\.owner)).subtracting(othersBefore)
        check("no permission prompt appears", newOwners.isSubset(of: ["Floxxy"]), "\(newOwners)")
        check("the app does not take focus", isInFront)
        check("no Dock icon", floxxy?.activationPolicy == .accessory)
        screenshot("started")
    }

    private var isInFront: Bool {
        NSWorkspace.shared.frontmostApplication?.processIdentifier == getpid()
    }

    private func floxxyIsInFront(_ window: ListedWindow) -> Bool {
        floxxy?.isActive == true && Eyes.windows().first { $0.layer == 0 }?.id == window.id
    }

    private func checkChase() async {
        let area = backdropFrame.insetBy(dx: 150, dy: 150)
        let corners = [
            CGPoint(x: area.minX, y: area.minY), CGPoint(x: area.maxX, y: area.minY),
            CGPoint(x: area.maxX, y: area.maxY), CGPoint(x: area.minX, y: area.maxY),
        ]
        for (index, corner) in corners.enumerated() {
            await Hands.glide(to: corner, seconds: 0.6)
            if index == 1 { screenshot("chasing") }
            let arrived = await eventually { self.distance(self.chicken(), to: corner) < 150 }
            check(
                "the picture follows to corner \(index + 1)", arrived,
                gap(to: corner))
        }
        screenshot("arrived")
        check("still one picture", panels().count == 1, "\(panels().count)")
    }

    private func checkClicksGoThrough() async {
        await pause(1)
        guard let frame = chicken() else { return check("a picture to click on", false) }
        let before = await diagnose()
        let spot = CGPoint(x: frame.midX, y: frame.midY)
        Hands.move(to: spot)
        await pause(0.1)
        let isUnder = chicken()?.contains(spot) == true
        let (clicks, scrolls) = (backdrop.clicks.count, backdrop.scrolls)
        Hands.click(at: spot)
        Hands.scroll(lines: 2)
        await pause(0.2)
        screenshot("clicked")
        await pause(1)
        check("the click was made on the picture", isUnder)
        check("the click reaches the window underneath", backdrop.clicks.count == clicks + 1)
        check("the wheel reaches the window underneath", backdrop.scrolls > scrolls)
        check("the click does not bring the app forward", isInFront)
        let after = await diagnose()
        let rises = ["downs", "scrolls", "moves"].map { key in
            count(key, in: after).flatMap { now in count(key, in: before).map { now - $0 } }
        }
        check("the app saw the click too, down and up at once", rises[0] == 1)
        check("the app saw the wheel", rises[1] ?? 0 > 0)
        check("the app saw the pointer move", rises[2] ?? 0 > 0)
        note("the mouse as the app saw it: \(after["mouse"] ?? "nothing")")
        note("cues so far: \(after["cues"] ?? "none")")
        check("short-lived pictures are gone again", panels().count == 1, "\(panels().count)")
    }

    private func count(_ key: String, in report: [String: Any]) -> Int? {
        (report["mouse"] as? [String: Any])?[key] as? Int
    }

    private func checkShortcut() async {
        let combo: CGEventFlags = [.maskControl, .maskAlternate, .maskCommand]
        await Hands.press(Hands.fKey, combo)
        let hidden = await eventually { self.panels().isEmpty }
        check("the shortcut hides the chicken while another app is in front", hidden)
        screenshot("hidden")
        await Hands.press(Hands.fKey, combo)
        let back = await eventually { !self.panels().isEmpty }
        check("the shortcut brings it back", back)
        check("the shortcut does not bring the app forward", isInFront)
    }

    private func measure() async {
        let centre = CGPoint(x: backdropFrame.midX, y: backdropFrame.midY)
        await measureMoving("while moving")
        // It stops by the pointer and watches it for a while.
        await pause(3)
        await measure("while watching", for: 7)
        // It falls asleep 50 seconds after it came to rest, and a hen lays an
        // egg 10 seconds after that.
        await pause(43)
        screenshot("asleep")
        await measureAsleep("a sleeping chicken", for: 5)
        Hands.move(to: CGPoint(x: centre.x - 300, y: centre.y))
        let woke = await eventually {
            self.distance(self.chicken(), to: Hands.pointer) < 150
        }
        check("it wakes when the pointer moves", woke)
    }

    private func measureMoving(_ name: String) async {
        let centre = CGPoint(x: backdropFrame.midX, y: backdropFrame.midY)
        await measure(name) {
            let began = Date.now
            while Date.now.timeIntervalSince(began) < 12 {
                let angle = Date.now.timeIntervalSince(began) * 2
                Hands.move(
                    to: CGPoint(x: centre.x + 260 * cos(angle), y: centre.y + 200 * sin(angle)))
                await pause(1.0 / 60)
            }
        }
    }

    private func measureAsleep(_ who: String, for seconds: Double = 15) async {
        check("\(who) is stepped at half speed at most", await setting("wait") ?? 0 > 0.03)
        await measure("with \(who)") { await pause(seconds) }
    }

    /// Only noted. These machines have no graphics card, so limits come from
    /// a real Mac: see scripts/measure-live.sh.
    private func measure(
        _ name: String, _ meanwhile: () async -> Void
    ) async {
        let before = await diagnose()
        let from = Usage(of: pid)
        await meanwhile()
        let to = Usage(of: pid)
        let after = await diagnose()
        guard let from, let to, !before.isEmpty, !after.isEmpty else {
            return check("usage can be read \(name)", false)
        }
        let split = Split(before, after, from, to)
        note("measured \(name): \(to.since(from)), \(steps(before, after)) steps; \(split.text)")
    }

    private func measure(_ name: String, for seconds: Double) async {
        await measure(name) { await pause(seconds) }
    }

    private func steps(_ before: [String: Any], _ after: [String: Any]) -> Int {
        (after["steps"] as? Int ?? 0) - (before["steps"] as? Int ?? 0)
    }

    /// The tool that measures on a real Mac, as the build script made it.
    private var measuringTool: URL {
        realAppURL.deletingLastPathComponent().appending(path: "LiveMeasure")
    }

    private func startMeasuring(in folder: URL) -> Process? {
        // What an earlier run said must not be taken for this one's.
        try? FileManager.default.removeItem(at: folder)
        guard !FileManager.default.fileExists(atPath: folder.path) else {
            check("the measuring starts afresh", false, folder.path)
            return nil
        }
        let measuring = Process()
        measuring.executableURL = measuringTool
        measuring.arguments = [realAppURL.path, folder.path]
        do {
            try measuring.run()
            return measuring
        } catch {
            check("the measuring starts", false, "\(error)")
            return nil
        }
    }

    private func said(_ text: String, in folder: URL, within seconds: Double) async -> Bool {
        await eventually(within: seconds) {
            let file = folder.appending(path: "results.txt")
            return (try? String(contentsOf: file, encoding: .utf8))?.contains(text) == true
        }
    }

    /// The Floxxy that the measuring started, by the number it wrote down itself.
    private func adoptMeasured(in folder: URL) -> Bool {
        (floxxy, copy) = (nil, nil)
        let report = readDiagnostics(folder.appending(path: "diagnostics.json"))
        guard let number = report?["pid"] as? Int, let pid = pid_t(exactly: number),
            let found = RunningCopy(pid, of: realAppURL),
            let app = NSRunningApplication(processIdentifier: pid)
        else {
            check("the measured app is found", false, "\(report?["pid"] ?? "it wrote no number")")
            return false
        }
        (floxxy, copy) = (app, found)
        return true
    }

    /// Follows the steps the owner of a real Mac is asked to follow.
    private func rehearseLiveMeasuring() async {
        let folder = results.appending(path: "live")
        guard let measuring = startMeasuring(in: folder) else { return }
        defer { if measuring.isRunning { measuring.terminate() } }
        func asks(_ step: Int, within seconds: Double) async -> Bool {
            let asked = await said("STEP \(step)", in: folder, within: seconds)
            check("the measuring comes to step \(step)", asked)
            return asked
        }
        let centre = CGPoint(x: backdropFrame.midX, y: backdropFrame.midY)
        guard await asks(1, within: 20) else { return }
        let began = Date.now
        while Date.now.timeIntervalSince(began) < 23 {
            let angle = Date.now.timeIntervalSince(began) * 2
            Hands.move(to: CGPoint(x: centre.x + 260 * cos(angle), y: centre.y + 200 * sin(angle)))
            await pause(1.0 / 60)
        }
        guard await asks(2, within: 5) else { return }
        // Neither moves the pointer, and both wake the chicken.
        for (name, disturb) in [
            ("click", { Hands.click(at: Hands.pointer) }), ("scroll", { Hands.scroll(lines: 2) }),
        ] {
            await pause(6)
            let before = restarts(in: folder)
            disturb()
            let isNoticed = await eventually(within: 3) { self.restarts(in: folder) == before + 1 }
            check("a \(name) in place makes the part start again", isNoticed)
        }
        guard await asks(3, within: 40), await asks(4, within: 140) else { return }
        guard adoptMeasured(in: folder) else { return }
        readMenuBarItem(readDiagnostics(folder.appending(path: "diagnostics.json")) ?? [:])
        await pickFromMenu("About Floxxy")
        await pause(2)
        let isFooled = await said("measured picker", in: folder, within: 6)
        check("About is not taken for the picker", !isFooled && !ordinaryWindows().isEmpty)
        await Hands.press(Hands.wKey, .maskCommand)
        await pickFromMenu("Pick a chicken…")
        await pause(2)
        await Hands.press(Hands.escape)
        check(
            "closing the picker too soon makes the part start again",
            await said("the picker was closed", in: folder, within: 5))
        await pickFromMenu("Pick a chicken…")
        guard await asks(5, within: 30) else { return }
        await pickFromMenu("Quit")
        check("the measuring ends by itself", await eventually(within: 15) { !measuring.isRunning })
        guard !measuring.isRunning else { return }
        check("and found nothing left", measuring.terminationStatus == 0)
    }

    private func restarts(in folder: URL) -> Int {
        let text = try? String(contentsOf: folder.appending(path: "results.txt"), encoding: .utf8)
        return (text ?? "").components(separatedBy: "starts again").count - 1
    }

    /// However the measuring ends, neither it nor Floxxy may stay behind.
    private func checkMeasuringCutShort() async {
        for (name, ending, isApp) in [
            ("after Control-C", SIGINT, false), ("after the measuring is killed", SIGKILL, false),
            ("after the measured app is killed", SIGKILL, true),
        ] {
            let folder = results.appending(path: "live-" + name.replacing(" ", with: "-"))
            guard let measuring = startMeasuring(in: folder) else { return }
            guard await said("STEP 1", in: folder, within: 30) else {
                check("\(name): it had started", false)
                measuring.terminate()
                continue
            }
            guard adoptMeasured(in: folder), let app = copy,
                let tool = RunningCopy(measuring.processIdentifier, of: measuringTool)
            else {
                measuring.terminate()
                continue
            }
            check("\(name): she was on screen", !panels().isEmpty)
            await Hands.glide(
                to: CGPoint(x: backdropFrame.midX, y: backdropFrame.midY), seconds: 0.5)
            let pointer = Hands.pointer
            guard (isApp ? app : tool).signal(ending) else {
                check("\(name): it was still there to be ended", false)
                measuring.terminate()
                continue
            }
            let areGone = await eventually(within: 10) { !measuring.isRunning && !app.isRunning }
            check("\(name): both are gone", areGone)
            check("\(name): no window is left", Eyes.windows(of: app.pid).isEmpty)
            check("\(name): the pointer is where it was", Hands.pointer == pointer)
            await checkStillClicks(name)
        }
        await checkNoOwner()
    }

    /// If whoever wanted the app is gone before it starts, it shows nothing.
    private func checkNoOwner() async {
        let free = results.appending(path: "nobody.lock")
        FileManager.default.createFile(atPath: free.path, contents: nil)
        for (name, file) in [("free", free.path), ("missing", free.path + ".not")] {
            let app = Process()
            app.executableURL = realAppURL.appending(path: "Contents/MacOS/Floxxy")
            app.arguments = ["--owner-lock", file]
            do { try app.run() } catch { return check("the app can be started", false, "\(error)") }
            var windows = 0
            let hasEnded = await eventually(within: 5) {
                windows += Eyes.windows(of: app.processIdentifier).count
                return !app.isRunning
            }
            if !hasEnded { app.terminate() }
            check("with its owner's lock \(name), the app ends at once", hasEnded && windows == 0)
        }
    }

    /// The test's own window is under the pointer and gets the next click.
    private func checkStillClicks(_ name: String) async {
        let clicks = backdrop.clicks.count
        NSApp.activate(ignoringOtherApps: true)
        backdrop.window_.makeKeyAndOrderFront(nil)
        let isUnder = await eventually {
            Eyes.windows().first { $0.layer == 0 && $0.frame.contains(Hands.pointer) }?.id
                == self.backdrop.window_.windowNumber
        }
        check("\(name): the test's own window is under the pointer", isUnder)
        Hands.click(at: Hands.pointer)
        await pause(0.5)
        check("\(name): and still clicks", backdrop.clicks.count == clicks + 1)
    }

    /// In a copy of the app that rests quickly: an egg after half a minute that
    /// hatches eight seconds later, and two more while the hen sleeps on.
    private func checkHatchlings() async {
        (floxxy, copy, appURL) = (nil, nil, quickAppURL)
        defer { appURL = realAppURL }
        let nest = CGPoint(x: backdropFrame.midX, y: backdropFrame.midY)
        Hands.move(to: nest)
        guard await launch() else { return }
        check("a new user gets a hen", await setting("chicken") == 0)
        let hasEgg = await eventually(within: 60) { self.panels().count == 2 }
        check("there is an egg", hasEgg, "\(panels().count) pictures")
        let egg = panels().map(\.id)
        await pause(1)
        screenshot("egg")
        let hasHatched = await eventually(within: 20) {
            self.panels().contains { !egg.contains($0.id) }
        }
        check("it hatches into a picture of its own", hasHatched)
        screenshot("hatching")
        // Four birds, and no egg among them.
        var hatchlings = 0
        for _ in 1...60 where hatchlings < 3 {
            await pause(1)
            hatchlings = count("hatchlings", in: await diagnose()) ?? 0
        }
        let isFamily = await eventually(within: 10) { self.panels().count == 4 }
        check(
            "a hen and her three hatchlings are left", hatchlings == 3 && isFamily,
            "\(panels().count) pictures")
        await pause(10)
        screenshot("hatchlings-asleep")
        await measureAsleep("a sleeping hen with her three hatchlings")

        await measureMoving("while a hen and her three hatchlings are moving")
        screenshot("hatchlings-follow")
        await measure("while a hen and her three hatchlings are watching", for: 5)
        readMenuBarItem(await diagnose())

        await pickFromMenu("Pick a chicken…")
        if let picker = ordinaryWindows().first {
            await Hands.glide(
                to: CGPoint(x: picker.frame.midX, y: picker.frame.midY), seconds: 0.5)
            let areAll = await eventually {
                self.panels().filter { $0.frame.intersects(picker.frame) }.count >= 4
            }
            await pause(0.5)
            check("the hen and her hatchlings all reach the picker", areAll)
            check("all are behind it", isBehind(picker))
            screenshot("hatchlings-behind-picker")
            await Hands.press(Hands.escape)
            let areOut = await eventually {
                self.panels().count >= 4 && self.panels().allSatisfy { $0.layer != 0 }
            }
            check("all come out again", areOut)
            await checkBothWindows()
        } else {
            check("the picker opens beside the hatchlings", false)
        }

        let combo: CGEventFlags = [.maskControl, .maskAlternate, .maskCommand]
        await Hands.press(Hands.fKey, combo)
        check("hiding them leaves nothing", await eventually { self.panels().isEmpty })
        await Hands.press(Hands.fKey, combo)
        check("the hen comes back", await eventually { !self.panels().isEmpty })
        let pid = pid
        floxxy?.terminate()
        check("the quick copy ends", await eventually { self.floxxy?.isTerminated == true })
        check("nothing of it is left", Eyes.windows(of: pid).isEmpty)
    }

    /// The picker and About side by side, a little over each other, with the hen
    /// and her hatchlings where they meet.
    private func checkBothWindows() async {
        guard let first = await openWindow("the picker", from: "Pick a chicken…"),
            let second = await openWindow("About beside it", from: "About Floxxy"),
            first.id != second.id
        else { return }
        let grip = CGPoint(x: second.frame.midX, y: second.frame.minY + 10)
        let shift = first.frame.maxX - 40 - second.frame.minX
        await Hands.drag(from: grip, to: CGPoint(x: grip.x + shift, y: grip.y)) {}
        await pause(0.3)
        func latest(_ id: Int) -> ListedWindow? { ordinaryWindows().first { $0.id == id } }
        guard let picker = latest(first.id), let about = latest(second.id),
            abs(about.frame.minX - picker.frame.maxX) < 80
        else { return check("About can be moved beside the picker", false, scene) }

        let meeting = CGPoint(x: picker.frame.maxX - 20, y: about.frame.midY)
        func checkPair(_ name: String, _ windows: [ListedWindow]) async {
            // From the side, so that they arrive after the windows changed.
            await Hands.glide(to: CGPoint(x: meeting.x, y: meeting.y - 120), seconds: 0.3)
            await Hands.glide(to: meeting, seconds: 0.4)
            let areThere = await eventually {
                self.panels().filter { panel in
                    windows.contains { $0.frame.intersects(panel.frame) }
                }.count >= 2
            }
            await pause(0.6)
            check("\(name): the hen and a hatchling are there", areThere, scene)
            check("\(name): none covers a window", windows.allSatisfy(isBehind), scene)
            screenshot("two-windows")
        }
        await checkPair("About in front", [picker, about])
        clickTop(of: picker, x: picker.frame.minX + 90)
        check("the picker comes to the front", await eventually { self.floxxyIsInFront(picker) })
        await checkPair("the picker in front", [picker, about])
        await Hands.press(Hands.wKey, .maskCommand)
        check("the picker closes", await eventually { self.ordinaryWindows().map(\.id) == [about.id] })
        await checkPair("About alone", [about])
        await pickFromMenu("Pick a chicken…")
        guard await eventually({ self.ordinaryWindows().count == 2 }),
            let again = ordinaryWindows().first(where: { $0.id != about.id })
        else { return check("the picker opens again", false) }
        await pause(0.7)
        await checkPair("the picker again", [again, about])
        clickTop(of: about, x: about.frame.maxX - 40)
        check("About comes to the front", await eventually { self.floxxyIsInFront(about) })
        await checkHiddenPicker(again, beside: about)
        await Hands.press(Hands.wKey, .maskCommand)
        check("About closes", await eventually { self.ordinaryWindows().map(\.id) == [again.id] })
        await checkPair("the picker alone", [again])
        await Hands.press(Hands.escape)
        let areOut = await eventually {
            self.ordinaryWindows().isEmpty && self.panels().allSatisfy { $0.layer != 0 }
        }
        check("with both closed, the birds are in front again", areOut, scene)
    }

    /// Clicks an empty part of a window's title bar.
    private func clickTop(of window: ListedWindow, x: CGFloat) {
        let spot = CGPoint(x: x, y: window.frame.minY + 10)
        let top = Eyes.windows().first { $0.layer == 0 && $0.frame.contains(spot) }
        check("nothing covers \(window.title) where it is clicked", top?.id == window.id, "\(top?.title ?? "")")
        Hands.click(at: spot)
    }

    /// Another app's window is over the picker, while About is in front of
    /// everything. Nobody can see the picker, so the birds have no reason to go
    /// behind it, where nobody could see them either.
    private func checkHiddenPicker(_ picker: ListedWindow, beside about: ListedWindow) async {
        let whole = backdrop.window_.frame
        var most = whole
        most.size.width = picker.frame.maxX + 5 - whole.minX
        NSApp.activate(ignoringOtherApps: true)
        backdrop.window_.setFrame(most, display: true)
        backdrop.window_.makeKeyAndOrderFront(nil)
        _ = await eventually { self.isInFront }
        clickTop(of: about, x: about.frame.maxX - 40)
        check("About is in front, the picker hidden", await eventually { self.floxxyIsInFront(about) })
        await Hands.glide(
            to: CGPoint(x: picker.frame.minX + 150, y: picker.frame.midY), seconds: 0.5)
        let areVisible = await eventually {
            let birds = self.panels().filter { $0.frame.intersects(picker.frame) }
            return birds.count >= 2 && birds.allSatisfy { $0.layer != 0 }
        }
        check("the birds stay in sight over a hidden picker", areVisible, scene)
        screenshot("picker-hidden")
        backdrop.window_.setFrame(whole, display: true)
    }

    /// The menu's switches, slider and size control, with the mouse.
    private func checkMenu() async {
        await openMenu()
        screenshot("menu")
        if let row = await menuFrame("Sounds") {
            let middle = CGPoint(x: row.midX, y: row.midY)
            await Hands.glide(to: middle, seconds: 0.2)
            Hands.click(at: middle)
            await pause(0.4)
            check("sounds can be switched off", await setting("soundsOn") == false)
            check("the menu stays open for it", Eyes.menuIsOpen(of: pid))
            Hands.click(at: middle)
            await pause(0.4)
            check("and on again", await setting("soundsOn") == true)
        }
        if let row = await menuFrame("Volume") {
            // The row reaches a little further than the slider at both ends.
            let left = row.minX + 30, right = row.maxX - 14
            let from = CGPoint(x: left + (right - left) * 0.7, y: row.midY)
            let to = CGPoint(x: left + (right - left) * 0.25, y: row.midY)
            // Not the clucks the chicken makes of its own accord.
            let clucks = { (report: [String: Any]) in report["samples"] as? Int ?? -1 }
            let before = await diagnose()
            var during: [String: Any] = [:]
            await Hands.drag(from: from, to: to) { during = await self.diagnose() }
            await pause(0.4)
            let after = await diagnose()
            let volume = after["volume"] as? Double ?? -1
            check("the volume follows the drag", abs(volume - 0.25) < 0.08, "\(volume)")
            let halfway = during["volume"] as? Double ?? -1
            check("already before the button is up", abs(halfway - volume) < 0.05, "\(halfway)")
            check("no cluck during the drag", clucks(during) == clucks(before))
            check("one cluck after it", clucks(after) == clucks(before) + 1)
            // A machine without a sound output may refuse, so this is no check.
            note("clips macOS agreed to play so far: \(after["clipsPlayed"] ?? "none")")
        }
        if let row = await menuFrame("Size") {
            // Three parts of 30 points each, at the right.
            Hands.click(at: CGPoint(x: row.maxX - 14 - 15, y: row.midY))
            await pause(0.4)
            let size = await setting("size", String.self) ?? ""
            check("size can be picked from the menu", size == "large", size)
        }
        screenshot("menu-changed")
        await leaveMenu()
    }

    private func checkMenuKeys() async {
        let before = await diagnose()
        await openMenu()
        let first = await setting("highlighted", String.self)
        check("the menu opens with nothing highlighted", first == nil, first ?? "nothing")
        await arrowDown(to: "Volume")
        screenshot("menu-keys")
        await Hands.press(Hands.right)
        await pause(0.3)
        let volume = await setting("volume", Double.self) ?? -1
        check(
            "the right arrow turns the volume up", volume > (before["volume"] as? Double ?? 1),
            "\(volume)")
        await leaveMenu()
        await openMenu()
        await arrowDown(to: "Size")
        await Hands.press(Hands.left)
        await pause(0.3)
        let size = await setting("size", String.self) ?? ""
        check("the left arrow picks a smaller size", size == "medium", size)
        await Hands.press(Hands.right)
        await leaveMenu()
        await openMenu()
        await arrowDown(to: "Sounds")
        await Hands.press(Hands.returnKey)
        await pause(0.5)
        check("Return switches sounds", await setting("soundsOn") == false)
        check("the menu stays open for that too", Eyes.menuIsOpen(of: pid))
        screenshot("menu-return")
        await leaveMenu()
        if await setting("soundsOn") == false { await pickFromMenu("Sounds") }
    }

    private func arrowDown(to item: String) async {
        var seen: [String] = []
        for _ in 1...8 {
            await Hands.press(Hands.down)
            await pause(0.15)
            seen.append(await setting("highlighted") ?? "nothing")
            if seen.last == item { break }
        }
        check("the down arrow reaches “\(item)”", seen.last == item, "\(seen)")
    }

    private func ordinaryWindows() -> [ListedWindow] {
        Eyes.windows(of: pid).filter(isOrdinary)
    }

    private func openWindow(_ name: String, from item: String) async -> ListedWindow? {
        await pickFromMenu(item)
        guard await eventually({ !self.ordinaryWindows().isEmpty }),
            let window = ordinaryWindows().first
        else {
            screenshot("no-window")
            check("\(name) opens", false)
            return nil
        }
        check("\(name) opens", true, "\(window.frame)")
        check(
            "\(name) is in front", await eventually { self.floxxyIsInFront(window) },
            NSWorkspace.shared.frontmostApplication?.localizedName ?? "nothing")
        await pause(0.7)
        return window
    }

    private func checkWindows() async {
        let (pearl, duke) = (3, 4)
        if let picker = await openWindow("the picker", from: "Pick a chicken…") {
            let screen = NSScreen.main?.frame ?? .zero
            check("the picker is centred", abs(picker.frame.midX - screen.midX) < 2)
            screenshot("picker")
            await pause(2)
            await measure("with the picker open, after its first turn", for: 8)
            if let tile = Eyes.windowItem("Pearl, White Leghorn hen", of: pid) {
                Hands.click(at: CGPoint(x: tile.midX, y: tile.midY))
                await pause(0.12)
                screenshot("picker-sliding", window: picker.id)
                await pause(0.6)
            } else {
                check("the picker names its chickens for screen readers", false)
            }
            let picked = await setting("chicken", Int.self)
            check("picking applies at once", picked == pearl, "\(picked ?? -1)")
            screenshot("picked", window: picker.id)
            await Hands.press(Hands.right)
            await pause(0.3)
            screenshot("picker-keys", window: picker.id)
            await Hands.press(Hands.returnKey)
            await pause(0.5)
            let typed = await setting("chicken", Int.self)
            check("so does picking with the keyboard", typed == duke, "\(typed ?? -1)")
            await checkMenuBeside(picker)
            await checkCovering(picker)
            await Hands.press(Hands.escape)
            check("Escape closes the picker", await eventually { self.ordinaryWindows().isEmpty })
            check("closing it gives focus back", await eventually { self.isInFront })
            let isClear = await eventually(within: 1) {
                !self.panels().isEmpty && self.panels().allSatisfy { $0.layer != 0 }
            }
            check("the rooster is in front again once it is closed", isClear)
            screenshot("picker-closed")
        }
        if let about = await openWindow("About", from: "About Floxxy") {
            screenshot("about", window: about.id)
            await Hands.press(Hands.wKey, .maskCommand)
            check("Command-W closes About", await eventually { self.ordinaryWindows().isEmpty })
            let stuck = CGEventSource.flagsState(.combinedSessionState).intersection(.maskCommand)
            check("the test let go of Command", stuck.isEmpty)
        }
        await checkWorkingElsewhere()
        await pickFromMenu("Pause")
        check("Pause clears the screen", await eventually { self.panels().isEmpty })
        await openMenu()
        screenshot("menu-paused")
        await leaveMenu()
        await pickFromMenu("Pause")
        check("Pause again brings the chicken back", await eventually { !self.panels().isEmpty })
    }

    /// The user opens the picker in one app, works in another, and comes back
    /// by clicking the picker. The hen and Escape then lead to the second app,
    /// where the next key belongs.
    private func checkWorkingElsewhere() async {
        let first = NSRunningApplication.runningApplications(
            withBundleIdentifier: "com.apple.finder").first
        guard let first else { return check("there is another app", false) }
        first.activate()
        guard await eventually({ NSWorkspace.shared.frontmostApplication == first }) else {
            return check("another app comes to the front", false, scene)
        }
        guard let picker = await openWindow("the picker, from another app", from: "Pick a chicken…")
        else { return }

        // Beside the picker, so that it can still be clicked.
        let whole = backdrop.window_.frame
        backdrop.window_.setFrame(
            CGRect(x: whole.minX, y: whole.minY, width: picker.frame.minX - whole.minX - 20,
                height: whole.height), display: true)
        NSApp.activate(ignoringOtherApps: true)
        backdrop.window_.makeKeyAndOrderFront(nil)
        check("this app is in front", await eventually { self.isInFront }, scene)
        Hands.click(at: CGPoint(x: picker.frame.midX, y: picker.frame.minY + 12))
        check("a click brings the picker back", await eventually { self.floxxyIsInFront(picker) })

        await openMenu(slowly: true)
        check("the hen opens the menu", Eyes.menuIsOpen(of: pid), scene)
        await Hands.press(Hands.escape)
        check("Escape closes it", await eventually { !Eyes.menuIsOpen(of: self.pid) })
        let keys = backdrop.keys
        await Hands.press(Hands.zKey)
        let arrived = await eventually(within: 1) { self.backdrop.keys == keys + 1 }
        check("the next key goes to the app used last", arrived && isInFront, scene)
        for line in await setting("menuTrace", [String].self) ?? [] { note("back again: \(line)") }

        backdrop.window_.setFrame(whole, display: true)
        await bringBack(picker, "after the other app")
        await Hands.press(Hands.escape)
        check("Escape closes the picker again", await eventually { self.ordinaryWindows().isEmpty })
        backdrop.window_.makeKeyAndOrderFront(nil)
    }

    /// One click opens the menu while Floxxy's own window is in front, and
    /// that window is still there afterwards. macOS 27 gives focus back to the
    /// app before on that click, so each time starts by asking for the picker.
    private func checkMenuBeside(_ picker: ListedWindow) async {
        for time in 1...3 {
            // Once at once, and then as a person clicks.
            await openMenu(slowly: time > 1)
            let isOpen = await menuFrame("Quit") != nil
            check("one click opens the menu beside the picker, time \(time)", isOpen)
            for line in sinceClick where time == 1 { note("the click on the hen, \(line)") }
            check("and it stays open, time \(time)", Eyes.menuIsOpen(of: pid))
            await leaveMenu()
            await bringBack(picker, "time \(time)")
        }
        await checkLeavingMenu(beside: picker)
    }

    private func bringBack(_ picker: ListedWindow, _ when: String) async {
        _ = await eventually(within: 2) { !Eyes.menuIsOpen(of: self.pid) }
        let isThere = ordinaryWindows().contains { $0.id == picker.id }
        check("the picker stays open, \(when)", isThere, scene)
        if !floxxyIsInFront(picker) { await pickFromMenu("Pick a chicken…") }
        let isBack = await eventually { self.floxxyIsInFront(picker) }
        check("the picker is in front, \(when)", isBack, scene)
    }

    /// Someone who leaves the menu at once is done with it. It must not open
    /// again, and what they do next belongs to the app in front.
    private func checkLeavingMenu(beside picker: ListedWindow) async {
        let corner = CGPoint(x: backdropFrame.minX + 50, y: backdropFrame.maxY - 50)
        for (name, leave) in [
            ("a quick Escape", { await Hands.press(Hands.escape) }),
            ("a quick click elsewhere", { Hands.click(at: corner) }),
            ("a quick switch to another app", { await Hands.press(Hands.tab, .maskCommand) }),
        ] {
            guard let menuBarItem else { return check("menu bar item found", false) }
            await Hands.slowClick(at: CGPoint(x: menuBarItem.midX, y: menuBarItem.midY))
            let opened = await eventually(within: 2) { Eyes.menuIsOpen(of: self.pid) }
            check("\(name): the menu was open", opened, scene)
            await leave()
            var hasClosed = await eventually(within: 1) { !Eyes.menuIsOpen(of: self.pid) }
            if !hasClosed {
                note("\(name) leaves the menu open, \(scene)")
                await Hands.press(Hands.escape)
                hasClosed = await eventually(within: 1) { !Eyes.menuIsOpen(of: self.pid) }
            }
            check("\(name): the menu closes", hasClosed)
            // Another loss of focus, a moment after the first.
            NSApp.activate(ignoringOtherApps: true)
            check("\(name): and stays closed", await menuStaysClosed(), scene)
            await checkNextInput(name, at: corner)
            await bringBack(picker, "after \(name)")
        }

        // The click elsewhere comes before the menu does, or just after it.
        for gap in [0, 0.03, 0.08] {
            guard let menuBarItem else { break }
            let name = "a click elsewhere after \(gap) s"
            Hands.click(at: CGPoint(x: menuBarItem.midX, y: menuBarItem.midY))
            if gap > 0 { await pause(gap) }
            Hands.click(at: corner)
            // It may show for a moment where macOS opens it by itself.
            await pause(0.5)
            check("\(name): no menu is open", await menuStaysClosed(), scene)
            for line in await setting("menuTrace", [String].self) ?? [] { note("\(name): \(line)") }
            await checkNextInput(name, at: corner)
            await bringBack(picker, "after " + name)
        }
        let owners = Set(Eyes.windows().map(\.owner))
        check("no permission prompt has appeared", !owners.contains("UserNotificationCenter"), "\(owners)")
    }

    private func menuStaysClosed() async -> Bool {
        let end = Date.now.addingTimeInterval(1.2)
        while Date.now < end {
            if Eyes.menuIsOpen(of: pid) { return false }
            await pause(0.02)
        }
        return true
    }

    private func checkNextInput(_ name: String, at corner: CGPoint) async {
        backdrop.window_.makeKeyAndOrderFront(nil)
        _ = await eventually { self.isInFront && self.backdrop.window_.isKeyWindow }
        let (clicks, keys) = (backdrop.clicks.count, backdrop.keys)
        Hands.click(at: corner)
        await Hands.press(Hands.zKey)
        await pause(0.3)
        check("\(name): the next click goes to the app in front", backdrop.clicks.count == clicks + 1)
        check("\(name): and so does the next key", backdrop.keys == keys + 1)
        check("\(name): neither opens the menu", !Eyes.menuIsOpen(of: pid))
    }

    /// The large rooster the user has by now stays behind the picker, wherever
    /// on it the pointer rests.
    private func checkCovering(_ picker: ListedWindow) async {
        check("the rooster is large", await setting("size", String.self) == "large")
        let hens = ["Ruby, Rhode Island Red", "Pearl, White Leghorn", "Olive, Black Australorp",
            "Mochi, Silkie"]
        var overlaps = 0
        for (index, hen) in hens.enumerated() {
            guard let tile = Eyes.windowItem(hen + " hen", of: pid) else {
                check("the picker has \(hen)", false)
                continue
            }
            let label = CGRect(x: picker.frame.minX + 14, y: tile.midY - 8, width: 80, height: 16)
            let spot = CGPoint(x: label.midX, y: label.midY)
            await Hands.glide(to: spot, seconds: 0.4)
            let came = await eventually { self.distance(self.chicken(), to: spot) < 200 }
            await pause(0.7)
            if chicken()?.intersects(picker.frame) == true { overlaps += 1 }
            let photo = Photo(screenshot("picker-row-\(index + 1)"))
            check("row \(index + 1): the rooster comes to the pointer", came, gap(to: spot))
            check("row \(index + 1): he is behind the picker or clear of it", isBehind(picker))
            checkContrast("row \(index + 1)", [("breed", label)], in: photo)
        }
        check("he really was in the way", overlaps > 0, "over \(overlaps) of 4 rows")
        check("the picker still has the keyboard", floxxyIsInFront(picker))
        // Another app's window on top of the picker: he belongs above that.
        NSApp.activate(ignoringOtherApps: true)
        backdrop.window_.makeKeyAndOrderFront(nil)
        let isOut = await eventually { self.panels().allSatisfy { $0.layer != 0 } }
        check("he comes out when another app covers the picker", isOut)
        check("and does not take that app's focus", isInFront)
        screenshot("picker-covered")
        await checkPartlyCovered(picker)
        await pickFromMenu("Pick a chicken…")
        check("the picker comes back in front", await eventually { self.floxxyIsInFront(picker) })
        let spot = CGPoint(x: picker.frame.midX, y: picker.frame.midY)
        await Hands.glide(to: spot, seconds: 0.4)
        let isBack = await eventually {
            self.chicken()?.intersects(picker.frame) == true && self.isBehind(picker)
        }
        check("and he goes behind it again", isBack)
    }

    /// Another app's window covers all of the picker but a strip at its right.
    private func checkPartlyCovered(_ picker: ListedWindow) async {
        let whole = backdrop.window_.frame
        defer { backdrop.window_.setFrame(whole, display: true) }
        let strip = CGRect(
            x: picker.frame.maxX - 60, y: picker.frame.minY, width: 60, height: picker.frame.height)
        var most = whole
        most.size.width = strip.minX - whole.minX
        backdrop.window_.setFrame(most, display: true)
        await pause(0.3)
        await Hands.glide(to: CGPoint(x: strip.midX, y: strip.midY), seconds: 0.4)
        let isBehind = await eventually {
            self.chicken()?.intersects(strip) == true && self.isBehind(picker)
        }
        check("he stays behind the picker where only its edge shows", isBehind, scene)
        screenshot("picker-edge")
    }

    /// Every picture over the window comes after it in the list, which is front to back.
    private func isBehind(_ window: ListedWindow) -> Bool {
        let list = Eyes.windows(of: pid)
        guard let place = list.firstIndex(where: { $0.id == window.id }) else { return false }
        return panels().filter { $0.frame.intersects(window.frame) }.allSatisfy { panel in
            (list.firstIndex { $0.id == panel.id } ?? 0) > place
        }
    }

    private func pickerTexts(_ picker: ListedWindow) -> [(String, CGRect)] {
        let tiles = ["Ruby, Rhode Island Red hen", "Rusty, Rhode Island Red rooster",
            "Penny, Rhode Island Red chick", "Pearl, White Leghorn hen", "Duke, White Leghorn rooster",
            "Dot, White Leghorn chick", "Olive, Black Australorp hen",
            "Onyx, Black Australorp rooster", "Pepper, Black Australorp chick", "Mochi, Silkie hen",
            "Biscuit, Silkie rooster", "Puff, Silkie chick"]
        var texts = [
            ("title", CGRect(x: picker.frame.midX - 40, y: picker.frame.minY + 8, width: 80, height: 14))
        ]
        for (index, tile) in tiles.enumerated() {
            let name = String(tile.prefix { $0 != "," })
            guard let frame = Eyes.windowItem(tile, of: pid) else {
                texts.append((name, .zero))
                continue
            }
            texts.append((name, CGRect(x: frame.midX - 14, y: frame.maxY - 24, width: 28, height: 12)))
            if index < 3 {
                texts.append(
                    ("heading", CGRect(x: frame.midX - 14, y: frame.minY - 18, width: 28, height: 11)))
            }
            if tile.hasSuffix("hen") {
                texts.append(
                    ("breed", CGRect(x: picker.frame.minX + 14, y: frame.midY - 7, width: 70, height: 14)))
            }
        }
        return texts
    }

    private func aboutTexts() -> [(String, CGRect)] {
        ["Version", "Made by reymar.app", "floxxy.reymar.app", "Check for updates"].map { name in
            let frame = Eyes.windowItem(name, of: pid)
            return (
                name,
                frame.map { CGRect(x: $0.midX - 35, y: $0.midY - 7, width: 70, height: 14) } ?? .zero
            )
        }
    }

    /// macOS draws a menu's glass and offers no way to make it more solid, so
    /// how clear the text is depends on what is behind it, in every app's menu.
    /// What Floxxy answers for is that its own rows are as clear as the rows
    /// macOS draws beside them. Anything under the 4.5 it aims for is reported.
    private func checkMenuContrast(_ where_: String, in photo: Photo?) {
        func contrasts(_ names: [String]) -> [(String, Double)] {
            names.compactMap { name in
                guard let photo, let frame = Eyes.menuItem(name, of: pid) else { return nil }
                let text = CGRect(x: frame.minX + 12, y: frame.midY - 7, width: 30, height: 14)
                return (name, photo.contrast(in: text))
            }
        }
        let ours = contrasts(["Size", "Start at login"])
        let theirs = contrasts(["Pick a chicken…", "Pause"])
        guard ours.count == 2, theirs.count == 2, let least = theirs.map(\.1).min() else {
            return check("\(where_): contrast", false)
        }
        let all = ours + theirs + contrasts(["Sounds", "About Floxxy", "Quit"])
        let list = all.map { String(format: "%@ %.1f", $0.0, $0.1) }.joined(separator: ", ")
        check(
            "\(where_): our rows are as clear as macOS's", ours.allSatisfy { $0.1 >= least * 0.95 },
            list)
        if all.contains(where: { $0.1 < 4.5 }) {
            note("BELOW 4.5 TO 1 in \(where_), as macOS draws it")
        }
    }

    /// Pictures of every screen in both themes, over something busy.
    private func showLooks() async {
        for theme in ["light", "dark"] {
            Self.setTheme(isDark: theme == "dark")
            NSApp.activate(ignoringOtherApps: true)
            guard await launch() else { continue }
            await pause(1)
            check("the app is \(theme)", await setting("isDark") == (theme == "dark"))
            check("its windows are glass", await setting("isSolid") == false)
            for desktop in ["light", "dark"] {
                backdrop.style = desktop == "dark" ? .dark : .light
                backdrop.window_.makeKeyAndOrderFront(nil)
                await openMenu()
                await pause(0.4)
                let menu = Photo(screenshot("look-\(theme)-on-\(desktop)-menu"))
                checkMenuContrast("menu, \(theme) on \(desktop)", in: menu)
                if let menu, let row = Eyes.menuItem("Pause", of: pid) {
                    let keys = CGRect(x: row.maxX - 60, y: row.midY - 7, width: 46, height: 14)
                    note(
                        "macOS draws the shortcut at \(String(format: "%.1f", menu.contrast(in: keys))) to 1")
                }
                await leaveMenu()
                for (name, item) in [("picker", "Pick a chicken…"), ("about", "About Floxxy")] {
                    guard
                        let window = await openWindow(
                            "\(name), \(theme) on \(desktop),", from: item)
                    else { continue }
                    let photo = Photo(screenshot("look-\(theme)-on-\(desktop)-\(name)"))
                    checkContrast(
                        "\(name), \(theme) on \(desktop)",
                        name == "picker" ? pickerTexts(window) : aboutTexts(), in: photo)
                    await Hands.press(Hands.escape)
                    _ = await eventually { self.ordinaryWindows().isEmpty }
                }
            }
            floxxy?.terminate()
            _ = await eventually { self.floxxy?.isTerminated == true }
        }
        Self.setTheme(isDark: false)
    }

    /// For someone who asked macOS for less transparency and motion.
    private func checkReducedEffects() async {
        Self.setReducedEffects(true)
        guard await launch() else { return }
        await pause(1)
        check("less transparency makes the windows solid", await setting("isSolid") == true)
        check("less motion is noticed", await setting("reducesMotion") == true)
        backdrop.style = .light
        if let picker = await openWindow("the picker, with less of both,", from: "Pick a chicken…") {
            screenshot("look-reduced-picker", window: picker.id)
            await Hands.press(Hands.escape)
            check("it closes", await eventually { self.ordinaryWindows().isEmpty })
        }
        floxxy?.terminate()
        _ = await eventually { self.floxxy?.isTerminated == true }
    }

    /// GitHub turns these down on its machines. For apps started afterwards.
    private static func setReducedEffects(_ reduced: Bool) {
        for name in ["reduceTransparency", "reduceMotion"] {
            let tool = Process()
            tool.executableURL = URL(filePath: "/usr/bin/defaults")
            tool.arguments = ["write", "com.apple.universalaccess", name, "-bool", "\(reduced)"]
            try? tool.run()
            tool.waitUntilExit()
        }
    }

    /// The same as choosing it in System Settings. This is GitHub's machine,
    /// not a person's.
    private static func setTheme(isDark: Bool) {
        let tool = Process()
        tool.executableURL = URL(filePath: "/usr/bin/osascript")
        tool.arguments = [
            "-e",
            """
            with timeout of 10 seconds
                tell application "System Events" to tell appearance preferences to set dark mode to \(isDark)
            end timeout
            """,
        ]
        try? tool.run()
        tool.waitUntilExit()
    }

    /// False if this Mac could not do it before Floxxy was even started.
    private var fullScreenWorks = false

    /// Goes into full screen and out again without Floxxy, so that a Mac that
    /// can't do it is not mistaken for a fault in the app.
    private func tryFullScreen() async {
        let screen = NSScreen.main?.frame ?? .zero
        func bounds() -> String { "window \(backdrop.window_.frame), screen \(screen)" }
        backdrop.window_.toggleFullScreen(nil)
        let entered = await eventually(within: 20) {
            self.backdrop.entries == 1 && self.backdrop.window_.frame == screen
        }
        note("without Floxxy, full screen: \(entered ? "entered" : "not entered"), \(bounds())")
        if !entered { screenshot("control-not-full") }
        await pause(1)
        backdrop.window_.toggleFullScreen(nil)
        let left = await eventually(within: 20) { self.backdrop.exits == 1 }
        note("without Floxxy, full screen: \(left ? "left again" : "not left"), \(bounds())")
        if !left { screenshot("control-still-full") }
        fullScreenWorks = entered && left
        renewBackdrop()
        await pause(2)
    }

    private func renewBackdrop() {
        backdrop.window_.close()
        backdrop = Backdrop()
        NSApp.activate(ignoringOtherApps: true)
        backdrop.window_.makeKeyAndOrderFront(nil)
    }

    private func checkFullScreen() async {
        guard fullScreenWorks else {
            return note("NOT TESTED over full screen: this Mac could not do it without Floxxy either")
        }
        NSApp.activate(ignoringOtherApps: true)
        backdrop.window_.makeKeyAndOrderFront(nil)
        backdrop.window_.toggleFullScreen(nil)
        let whole = NSScreen.main?.frame ?? .zero
        let isFull = await eventually(within: 20) {
            self.backdrop.entries == 1 && self.backdrop.window_.frame == whole
        }
        check("another app goes full screen", isFull, "\(backdrop.window_.frame)")
        await pause(1)
        let frame = NSScreen.main?.frame ?? .zero
        await Hands.glide(to: CGPoint(x: frame.midX, y: frame.midY), seconds: 0.5)
        let there = await eventually { self.distance(self.chicken(), to: Hands.pointer) < 150 }
        check("the picture shows over a full-screen app", there)
        screenshot("full-screen")
        await leaveFullScreen()
        check("and is still there afterwards", !panels().isEmpty)
    }

    /// macOS ignores the request while it is still going in, hence the count.
    private func leaveFullScreen() async {
        backdrop.window_.toggleFullScreen(nil)
        let isOut = await eventually(within: 40) { self.backdrop.exits == 1 }
        check("the other app leaves full screen", isOut, "\(backdrop.window_.frame)")
        if !isOut {
            screenshot("still-full")
            renewBackdrop()
        }
        await pause(2)
    }

    private func checkStartAtLogin() async {
        check("start at login is off at first", await diagnose()["startAtLogin"] as? String == "off")
        await pickFromMenu("Start at login")
        let on = await diagnose()["startAtLogin"] as? String ?? ""
        check("start at login can be turned on", on == "on", on)
        screenshot("login-item")
        await pickFromMenu("Start at login")
        let off = await diagnose()["startAtLogin"] as? String ?? ""
        check("and off again", off == "off", off)
    }

    private func checkQuit() async {
        let pid = pid
        await pickFromMenu("Quit")
        check("Quit ends the app", await eventually { self.floxxy?.isTerminated == true })
        check("no window is left after Quit", Eyes.windows(of: pid).isEmpty)
        screenshot("after-quit")
    }

    private func checkForceQuit() async {
        guard await launch() else { return }
        let report = await diagnose()
        check(
            "settings survive a restart",
            report["size"] as? String == "large" && report["chicken"] as? Int == 4,
            "size \(report["size"] ?? ""), chicken \(report["chicken"] ?? "")")
        await Hands.glide(
            to: CGPoint(x: backdropFrame.midX, y: backdropFrame.midY), seconds: 0.5)
        let pointer = Hands.pointer
        let pid = pid
        screenshot("before-kill")
        guard copy?.signal(SIGKILL) == true else {
            return check("the app is there to be killed", false)
        }
        check("the app dies when killed", await eventually { self.floxxy?.isTerminated == true })
        check(
            "no window is left after a kill",
            await eventually(within: 2) { Eyes.windows(of: pid).isEmpty })
        check("the pointer is where it was", Hands.pointer == pointer)
        await Hands.glide(to: CGPoint(x: pointer.x + 100, y: pointer.y), seconds: 0.2)
        check("the pointer still moves", abs(Hands.pointer.x - pointer.x - 100) < 2)
        await checkStillClicks("after a kill")
        screenshot("after-kill")
    }
}
