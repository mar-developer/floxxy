#if !APP_STORE
import AppKit

/// Times the real core and the app's own code around it, with nothing on
/// screen. Started with `Floxxy --measure`.
///
/// It runs at the pace of a real 60 Hz screen, because a processor that has
/// time to doze between two steps takes longer over each. What it can't
/// include is what macOS does to show a panel.
enum Measure {
    /// Turns the pixels into an image for a layer, as a panel does.
    private final class Surface: PictureSurface {
        private let layer = CALayer()
        static var copies = 0

        func show(pixels: UnsafeRawBufferPointer, widthPx: Int, heightPx: Int) {
            Self.copies += 1
            layer.contents = CGImage.fromCore(pixels, widthPx: widthPx, heightPx: heightPx)
        }
        func place(frame: CGRect, picture: CGRect) { layer.frame = picture }
        func stack(behind window: Int?) {}
        func show(inScreenshots: Bool) {}
        func remove() {}
    }

    /// One hen with up to three hatchlings, on one kind of screen.
    private final class Case {
        let name: String
        private(set) var app: PretendApp
        private let hatchlings: Int
        private let makeApp: () -> PretendApp
        private let costs: Costs
        private(set) var results: [String: [Result]] = [:]

        struct Result {
            let steps, copies, core, app: Double
            /// Millions of instructions a second, and how much of the work ran
            /// on the Mac's fast cores, in percent.
            let instructions, onFastCores: Double
            let pictures: Int
        }

        init(_ core: any Sim.Type, size: Size, scale: CGFloat, hatchlings: Int) {
            let family = ["Hen alone", "Hen and one", "Hen and two", "Hen and three"][hatchlings]
            name = "\(family) | \(size) | \(Int(scale))x"
            self.hatchlings = hatchlings
            let costs = Costs()
            self.costs = costs
            let screen = ScreenFacts(
                frame: CGRect(x: 0, y: 0, width: 1440, height: 900), scale: scale)
            makeApp = {
                let app = PretendApp(
                    core: core, desktop: DesktopSpace([screen]), costs: costs,
                    makeSurface: { Surface() })
                // Steps are never quite even on a real screen, and the core can
                // only use a picture again if it is exactly the same moment of a
                // move.
                app.time.unevenness = 0.001
                app.engine.setSize(size)
                return app
            }
            app = makeApp()
        }

        /// From the start each time, or she would lay another egg.
        func measure() {
            app.preferences.remove()
            app = makeApp()
            app.engine.start()
            // None of this waiting is measured, so it need not take that long.
            for _ in 1...400 where app.engine.hatchlings < hatchlings { app.time.run(for: 1) }
            // All asleep, and long enough that no breath is new: ten seconds after
            // the last one hatched, or just before a hen on her own lays an egg.
            app.time.run(for: hatchlings == 0 ? 56 : 10)
            // One breath.
            stretch("asleep", 3.6)
            for tick in 1...120 {
                circle(Double(tick) / 60)
                app.time.run(for: 1.0 / 60)
            }
            stretch("moving", 3) { circle($0 + 2) }
            app.time.run(for: 3)
            // The same 20 seconds as in LiveMeasure. She watches the pointer, and
            // looks around once nothing has happened for 12.
            stretch("watching", 20)
            // She forages from 30 to 40 seconds after she came to rest.
            app.time.run(for: 10.5)
            stretch("foraging", 6)
        }

        private func circle(_ time: Double) {
            app.mouse.move(to: CGPoint(x: 720 + 260 * cos(2 * time), y: 450 + 200 * sin(2 * time)))
        }

        private func stretch(
            _ state: String, _ seconds: Double, _ before: (Double) -> Void = { _ in }
        ) {
            let (core, steps) = (costs.seconds.step, app.engine.stepCount)
            let copies = Surface.copies
            let counters = Counters()
            var spent = 0.0
            let began = ProcessInfo.processInfo.systemUptime
            for tick in 1...Int(seconds * 60) {
                before(Double(tick) / 60)
                let start = Costs.now()
                app.time.run(for: 1.0 / 60)
                spent += Costs.now() - start
                let ahead = began + Double(tick) / 60 - ProcessInfo.processInfo.systemUptime
                if ahead > 0 { Thread.sleep(forTimeInterval: ahead) }
            }
            let used = Counters()
            let inCore = costs.seconds.step - core
            results[state, default: []].append(
                Result(
                    steps: Double(app.engine.stepCount - steps) / seconds,
                    copies: Double(Surface.copies - copies) / seconds,
                    core: inCore / seconds * 100, app: (spent - inCore) / seconds * 100,
                    instructions: (used.instructions - counters.instructions) / seconds / 1e6,
                    onFastCores: (used.fastCycles - counters.fastCycles)
                        / max(used.cycles - counters.cycles, 1) * 100,
                    pictures: app.engine.board.ids.count))
        }
    }

    /// What this process has done so far, as the processor counts it.
    private struct Counters {
        let instructions, cycles, fastCycles: Double

        init() {
            var info = rusage_info_v6()
            _ = withUnsafeMutablePointer(to: &info) {
                $0.withMemoryRebound(to: rusage_info_t?.self, capacity: 1) {
                    proc_pid_rusage(getpid(), RUSAGE_INFO_V6, $0)
                }
            }
            instructions = Double(info.ri_instructions)
            cycles = Double(info.ri_cycles)
            fastCycles = Double(info.ri_pcycles)
        }
    }

    static func run(core: any Sim.Type) {
        setvbuf(stdout, nil, _IOLBF, 0)
        pthread_set_qos_class_self_np(QOS_CLASS_USER_INTERACTIVE, 0)
        let rounds = ProcessInfo.processInfo.environment["FLOXXY_ROUNDS"].flatMap(Int.init) ?? 3
        print("Shares of one processor core, main thread only, 60 steps a second at most,\nup to 0.1% uneven.")
        print("The middle of \(rounds) rounds, and the lowest to the highest.")
        let cases = [Size.medium, .large].flatMap { size in
            [CGFloat(1), 2].flatMap { scale in
                (0...3).map { Case(core, size: size, scale: scale, hatchlings: $0) }
            }
        }
        defer { cases.forEach { $0.app.preferences.remove() } }
        // Every case once, then all of them again: whatever else keeps the Mac
        // busy for a while then touches them all.
        var loads = [load()]
        for _ in 1...rounds {
            cases.forEach { $0.measure() }
            loads.append(load())
        }
        print(
            "Load average before and after each round: \(loads.joined(separator: ", ")), on "
                + "\(ProcessInfo.processInfo.processorCount) cores")
        print("| Who | Size | Scale | State | Pictures | Steps/s | New pictures/s | Core | App | Fast cores | Million instructions/s |")
        print("| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |")
        for state in ["asleep", "watching", "moving", "foraging"] {
            for one in cases {
                let results = one.results[state] ?? []
                print(
                    "| \(one.name) | \(state) | \(results.first?.pictures ?? 0) | "
                        + String(
                            format: "%.0f | %.1f", results.map(\.steps).max() ?? 0,
                            results.map(\.copies).max() ?? 0)
                        + " | \(middle(results.map(\.core))) | \(middle(results.map(\.app))) | "
                        + "\(middle(results.map(\.onFastCores), 0)) | "
                        + "\(middle(results.map(\.instructions), 0, unit: "")) |")
            }
        }
    }

    private static func middle(
        _ values: [Double], _ digits: Int = 2, unit: String = "%"
    ) -> String {
        let values = values.sorted()
        guard let low = values.first, let high = values.last else { return "none" }
        return String(
            format: "%.*f%@ (%.*f to %.*f)", digits, values[values.count / 2], unit, digits, low,
            digits, high)
    }

    private static func load() -> String {
        var loads = [0.0, 0, 0]
        getloadavg(&loads, 3)
        return String(format: "%.1f", loads[0])
    }
}
#endif
