import AppKit
import Watching

final class LiveMeasure {
    private struct Ended: Error { let reason: String }
    /// The part that was being measured is worth nothing, and starts again.
    private struct Again: Error { let reason: String }

    private static let bundleID = "com.mardeveloper.floxxy"
    /// How long a part is measured for.
    private static let stretch = 20.0
    /// Nobody should have to wait for ever if a step is missed.
    private static let patience = 300.0

    private let appURL: URL
    private let results: URL
    /// How many hatchlings to wait for.
    private let hatchlings: Int
    private var floxxy: NSRunningApplication?
    /// The process that was started, and no other.
    private var copy: RunningCopy?
    private var pid: pid_t { copy?.pid ?? 0 }
    private var lines: [String] = []
    private var isStopped = false
    private var couldNotWrite = false

    init(appURL: URL, results: URL, hatchlings: Int) {
        self.appURL = appURL
        self.results = results
        self.hatchlings = hatchlings
    }

    func stopEarly() { isStopped = true }

    func run() async -> Bool {
        var isWhole = false
        do {
            try FileManager.default.createDirectory(at: results, withIntermediateDirectories: true)
            try await start()
            try await measureEverything()
            isWhole = true
        } catch let ended as Ended {
            log("ENDED EARLY: \(ended.reason)")
        } catch {
            log("ENDED EARLY: \(error.localizedDescription)")
        }
        let isClean = await finish()
        let isGood = isWhole && isClean && !couldNotWrite
        log(isGood ? "Done." : "Not everything went as planned.")
        // The last line may be the one that could not be written.
        return isGood && !couldNotWrite
    }

    // MARK: The steps

    private func start() async throws {
        guard Bundle(url: appURL)?.bundleIdentifier == Self.bundleID else {
            throw Ended(reason: "\(appURL.path) is not the real Floxxy.app")
        }
        guard NSRunningApplication.runningApplications(withBundleIdentifier: Self.bundleID).isEmpty
        else { throw Ended(reason: "Floxxy is already running. Quit it from its menu first") }

        log("macOS \(ProcessInfo.processInfo.operatingSystemVersionString)")
        for screen in NSScreen.screens {
            log(
                "screen: \(Int(screen.frame.width)) x \(Int(screen.frame.height)) at "
                    + "\(screen.backingScaleFactor)x, up to \(screen.maximumFramesPerSecond) Hz")
        }
        log("load average \(loadAverage()), on \(ProcessInfo.processInfo.processorCount) cores")

        try? FileManager.default.removeItem(at: diagnosticsFile)
        let configuration = NSWorkspace.OpenConfiguration()
        configuration.activates = false
        configuration.createsNewApplicationInstance = true
        configuration.arguments = [
            "--diagnostics", diagnosticsFile.path, "--owner-lock", try lockForFloxxy(),
        ]
        let app = try await NSWorkspace.shared.openApplication(at: appURL, configuration: configuration)
        floxxy = app
        copy = RunningCopy(app.processIdentifier, of: appURL)
        guard copy != nil else { throw Ended(reason: "Floxxy did not stay open") }
        // The first thing it writes, once it is on screen and listening.
        let report = try await wait("Floxxy to be ready", within: 20) { self.readDiagnostics() }
        guard hatchlings == 0 || report["isHen"] as? Bool == true else {
            throw Ended(reason: "only a hen lays an egg. Open Floxxy, pick a hen, quit it and start again")
        }
        log(
            "chicken \(report["chicken"] ?? "?"), size \(report["size"] ?? "?"), sounds "
                + (report["soundsOn"] as? Bool == true ? "on" : "off"))
    }

    /// Floxxy runs only while this file is locked. macOS lets go of the lock when
    /// this tool ends, even if it crashes or is killed, so she never stays behind.
    private func lockForFloxxy() throws -> String {
        let path = results.appending(path: "owner.lock").path
        let file = open(path, O_RDWR | O_CREAT | O_CLOEXEC, 0o600)
        guard file >= 0 else {
            throw Ended(reason: "\(path) can't be opened: \(String(cString: strerror(errno)))")
        }
        guard flock(file, LOCK_EX | LOCK_NB) == 0 else {
            throw Ended(reason: "this is already running somewhere else")
        }
        return path
    }

    private func measureEverything() async throws {
        ask(1, "Move the pointer around, anywhere, for 20 seconds.")
        try await repeated("moving") {
            let first = NSEvent.mouseLocation
            _ = try await wait("the pointer to move") { NSEvent.mouseLocation != first ? true : nil }
            let sample = try await measure("moving", for: Self.stretch)
            guard sample.moving > 0.5 else {
                throw Again(reason: "the pointer rested for more than half of the time")
            }
            log(sample.text)
        }

        ask(2, "Leave the mouse alone. She walks up and watches the pointer: 20 seconds.")
        try await measureStill("watching", after: 3)

        ask(3, "Keep leaving it alone until she sleeps, and a little longer: about a minute.")
        try await measureAsleep()

        for hatchling in 1...3 where hatchling <= hatchlings {
            log(
                "STILL 3: Keep leaving it alone. \(hatchling == 1 ? "An egg" : "Another egg") comes "
                    + "and hatches: about two minutes.")
            try await measureAsleep(beside: hatchling)
        }

        ask(4, "Click the hen in the menu bar, choose “Pick a chicken…” and leave it open for 10 seconds.")
        try await repeated("picker open") {
            let picker = try await wait("the picker to open", every: 0.3) { try await self.picker() }
            for part in ["first turn", "after that"] {
                let sample = try await measure("picker open, \(part)", for: 5, picker: picker) { _ in
                    guard self.windows().contains(where: { $0.id == picker }) else {
                        throw Again(reason: "the picker was closed")
                    }
                }
                log(sample.text)
            }
        }

        ask(5, "Click the hen in the menu bar again and choose Quit.")
        _ = try await wait("Floxxy to quit", mayQuit: true) {
            self.floxxy?.isTerminated == true ? true : nil
        }
    }

    /// The picker's window, if it can be seen. Floxxy itself has to say which
    /// one it is, because reading titles needs a permission. Floxxy is asked
    /// only while something of its own is among the ordinary windows.
    private func picker() async throws -> Int? {
        guard windows().contains(where: { $0.layer == 0 }) else { return nil }
        return try await diagnose()["pickerWindow"] as? Int
    }

    /// An egg keeps its own time, so it hatches even if the mouse is used. But
    /// she only lays another while she is left to sleep. Says how many there are.
    private func waitForHatchlings(_ count: Int) async throws -> Int {
        var isWaiting = false
        let there = try await wait("the egg to hatch", within: 2 * 60 + Self.patience, every: 3) {
            () -> Int? in
            let report = try await self.diagnose()
            try self.refuse(report)
            let there = Company(report).hatchlings
            if there >= count { return there }
            isWaiting = true
            return nil
        }
        if isWaiting {
            log("the egg has hatched")
            // The hatchling settles.
            for _ in 1...20 { try await pause(0.5) }
        }
        return there
    }

    /// Whatever happened, nothing of Floxxy may stay behind.
    private func finish() async -> Bool {
        guard let floxxy else { return true }
        if !floxxy.isTerminated {
            floxxy.terminate()
            _ = await holds(within: 5) { floxxy.isTerminated }
            if !floxxy.isTerminated { floxxy.forceTerminate() }
        }
        let isGone = await holds(within: 5) { floxxy.isTerminated && self.copy?.isRunning != true }
        let isClean = await holds(within: 2) { self.windows().isEmpty }
        log(isClean ? "no Floxxy window is left" : "STILL ON SCREEN: \(windows().map(\.frame))")
        if !isGone { log("STILL RUNNING: Floxxy, process \(pid)") }
        log("load average \(loadAverage())")
        return isClean && isGone
    }

    // MARK: Measuring

    private struct Sample {
        let text: String
        /// The share of the time the pointer was moving, from 0 to 1.
        let moving: Double
    }

    /// `check` is asked ten times a second and says whether the mouse was used.
    private func measure(
        _ name: String, for seconds: Double, isAsleep: Bool = false,
        picker: Int? = nil,
        _ check: (_ wasUsed: Bool) throws -> Void = { _ in }
    ) async throws -> Sample {
        let before = try await diagnose()
        try refuse(before, isAsleep: isAsleep)
        guard let from = Usage(of: pid) else { throw Ended(reason: "Floxxy is gone") }
        let (mac, began) = (MacLoad(), now)
        var (looks, moves, others) = (0, 0, 0)
        while now - began < seconds {
            try await pause()
            let use = look()
            looks += 1
            if use == .moved { moves += 1 }
            if use == .otherwise { others += 1 }
            try check(use != nil)
        }
        guard let to = Usage(of: pid) else { throw Ended(reason: "Floxxy is gone") }
        let busy = MacLoad().since(mac)
        let after = try await diagnose()
        try refuse(after, isAsleep: isAsleep)
        // Even if she looks the same, her egg or her hatchlings are gone then.
        guard let arrivals = before["arrivals"] as? Int, arrivals == after["arrivals"] as? Int else {
            throw Again(reason: "she was sent away, or another was picked")
        }
        guard let first = before["steps"] as? Int, let last = after["steps"] as? Int else {
            throw Ended(reason: "Floxxy's answer has no steps in it")
        }
        let company = (Company(before), Company(after))
        if isAsleep {
            guard SleepWatch.isAsleep(steps: last - first, in: to.at - from.at) else {
                throw Again(reason: "she was not asleep all the time")
            }
            guard company.0 == company.1 else {
                throw Again(reason: "now it is \(company.1) on the screen")
            }
        }
        if let picker {
            // It may have been covered for a while, and then its hen stands still.
            guard before["pickerWindow"] as? Int == picker, after["pickerWindow"] as? Int == picker,
                before["pickerChanges"] as? Int == after["pickerChanges"] as? Int
            else { throw Again(reason: "the picker was out of sight for a while") }
        }
        let moving = Double(moves) / Double(max(looks, 1))
        return Sample(
            text: """
                measured \(name): \(to.since(from)), \(last - first) steps\(
                    isAsleep ? ", asleep at both ends" : "")
                  \(Split(before, after, from, to).text)
                  on the screen: \(company.0)\(
                    company.0 == company.1 ? "" : ", then \(company.1)")
                """
                + String(
                    format: "\n  the pointer moved %.0f%% of the time%@; "
                        + "all cores of the Mac were %.1f%% busy", moving * 100,
                    others > 0 ? ", and there were clicks or scrolling" : "", busy),
            moving: moving)
    }

    /// Nothing is worth measuring while she is not on screen.
    private func refuse(_ report: [String: Any], isAsleep: Bool = false) throws {
        if report["paused"] as? Bool != false { throw Ended(reason: "Floxxy was paused") }
        let state = report["state"] as? String
        if state == "stopped" { throw Ended(reason: "the screen went to sleep, or another user came") }
        if isAsleep, !SleepWatch.isAsleep(report) { throw Again(reason: "she is not asleep") }
    }

    /// Waits until the mouse has been left alone this long, then measures. If
    /// it is moved, clicked or scrolled, the part starts again.
    private func measureStill(_ name: String, after seconds: Double) async throws {
        try await repeated(name, within: seconds + Self.patience) {
            _ = try await wait("the mouse to be left alone", within: seconds + Self.patience) {
                self.look()
                return self.now - self.stillSince >= seconds ? true : nil
            }
            log(try await measure(name, for: Self.stretch, unlessUsed).text)
        }
    }

    /// Measures from the moment she falls asleep. A hen who has not laid yet is
    /// measured only until just before she does. With hatchlings, all of them
    /// have to be there and asleep from the first moment to the last.
    private func measureAsleep(beside hatchlings: Int = 0) async throws {
        let within = SleepWatch.earliest + Self.patience
        try await repeated(
            hatchlings == 0 ? "asleep" : "asleep with \(Company.name(hatchlings))",
            within: within + (hatchlings == 0 ? 0 : 2 * 60)
        ) {
            // Each time, because they may be gone again.
            if hatchlings > 0, try await waitForHatchlings(hatchlings) > hatchlings {
                return log("  there is one more already, so this part is left out")
            }
            let report = try await wait("her to fall asleep", within: within, every: SleepWatch.interval) {
                () -> [String: Any]? in
                self.look()
                guard self.now - self.stillSince >= SleepWatch.earliest else { return nil }
                let report = try await self.diagnose()
                try self.refuse(report)
                return SleepWatch.isAsleep(report) ? report : nil
            }
            let company = Company(report)
            let willLay = company.hatchlings == 0 && !company.hasEgg && report["isHen"] as? Bool == true
            let sample = try await measure(
                "asleep", for: willLay ? SleepWatch.beforeTheEgg : Self.stretch, isAsleep: true,
                unlessUsed)
            if willLay {
                log("  only \(Int(SleepWatch.beforeTheEgg)) seconds, because she lays an egg after ten")
            } else if hatchlings == 0, company.hasEgg {
                log("  she had laid before she could be measured alone")
            }
            log(sample.text)
        }
    }

    private func unlessUsed(_ wasUsed: Bool) throws {
        if wasUsed { throw Again(reason: "the mouse was used") }
    }

    private func repeated(
        _ name: String, within seconds: Double = patience, _ part: () async throws -> Void
    ) async throws {
        let giveUp = now + seconds
        while true {
            do {
                return try await part()
            } catch let again as Again {
                log("  \(again.reason), so “\(name)” starts again")
                if now > giveUp { throw Ended(reason: "“\(name)” never went through undisturbed") }
                try await pause()
            }
        }
    }

    // MARK: Looking

    private var hands = HandsNow()
    /// Since when the mouse has been left alone, from one part to the next.
    private var stillSince = ProcessInfo.processInfo.systemUptime

    /// `otherwise` is a click or a scroll in place.
    private enum Use { case moved, otherwise }

    /// What the mouse was used for since the last look.
    @discardableResult
    private func look() -> Use? {
        let latest = HandsNow()
        guard latest != hands else { return nil }
        let use = latest.hasMoved(since: hands) ? Use.moved : .otherwise
        (hands, stillSince) = (latest, now)
        return use
    }

    private var now: Double { ProcessInfo.processInfo.systemUptime }
    private var diagnosticsFile: URL { results.appending(path: "diagnostics.json") }

    private func windows() -> [ListedWindow] { ListedWindow.all(of: pid) }

    /// What Floxxy last wrote, if it was this Floxxy.
    private func readDiagnostics() -> [String: Any]? {
        guard let data = try? Data(contentsOf: diagnosticsFile),
            let report = try? JSONSerialization.jsonObject(with: data) as? [String: Any],
            report["pid"] as? Int == Int(pid)
        else { return nil }
        return report
    }

    private func diagnose() async throws -> [String: Any] {
        guard floxxy?.isTerminated == false else { throw Ended(reason: "Floxxy has quit") }
        do {
            try FileManager.default.removeItem(at: diagnosticsFile)
        } catch CocoaError.fileNoSuchFile {
            // Then an old answer can't be mistaken for the new one either.
        }
        guard copy?.signal(SIGUSR1) == true else { throw Ended(reason: "Floxxy has quit") }
        return try await wait("Floxxy to answer", within: 5, every: 0.02) { self.readDiagnostics() }
    }

    /// Asks until there is an answer.
    private func wait<Answer>(
        _ what: String, within seconds: Double = patience, every interval: Double = 0.1,
        mayQuit: Bool = false, _ answer: () async throws -> Answer?
    ) async throws -> Answer {
        let end = now + seconds
        while true {
            if let answer = try await answer() { return answer }
            if now > end { throw Ended(reason: "waited \(Int(seconds)) seconds for \(what)") }
            try await pause(interval, mayQuit: mayQuit)
        }
    }

    private func pause(_ seconds: Double = 0.1, mayQuit: Bool = false) async throws {
        try? await Task.sleep(for: .seconds(seconds))
        if isStopped { throw Ended(reason: "it was stopped") }
        if !mayQuit, let floxxy, floxxy.isTerminated { throw Ended(reason: "Floxxy has quit") }
    }

    private func holds(within seconds: Double, _ condition: () -> Bool) async -> Bool {
        let end = now + seconds
        while now < end {
            if condition() { return true }
            try? await Task.sleep(for: .milliseconds(50))
        }
        return condition()
    }

    private func loadAverage() -> String {
        var loads = [0.0, 0, 0]
        getloadavg(&loads, 3)
        return String(format: "%.1f", loads[0])
    }

    private func ask(_ step: Int, _ text: String) { log("STEP \(step): \(text)") }

    private func log(_ line: String) {
        print(line)
        fflush(stdout)
        lines.append(line)
        do {
            try (lines.joined(separator: "\n") + "\n").write(
                to: results.appending(path: "results.txt"), atomically: true, encoding: .utf8)
        } catch {
            if !couldNotWrite { print("The results can't be written: \(error.localizedDescription)") }
            couldNotWrite = true
        }
    }
}
