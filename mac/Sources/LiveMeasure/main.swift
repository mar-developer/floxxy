import AppKit
import Watching

// Measures the real Floxxy.app on the Mac of whoever uses it, while they move
// the mouse themselves. It asks for one thing at a time and begins each part
// when it sees it happen.
//
// It only looks: where the pointer is, which windows there are and what the app
// has used. It has no code that could move the pointer, click or type, and it
// has no window of its own.
//
// Usage: LiveMeasure <Floxxy.app> <folder for the results> [--hatchlings <1 to 3>]

var paths = Array(CommandLine.arguments.dropFirst())
var hatchlings: Int? = 0
if let option = paths.firstIndex(of: "--hatchlings") {
    hatchlings = paths.dropFirst(option + 1).first.flatMap(Int.init)
    paths.removeSubrange(option..<min(option + 2, paths.count))
}
guard paths.count == 2, let hatchlings, 0...3 ~= hatchlings else {
    print("Usage: LiveMeasure <Floxxy.app> <folder for the results> [--hatchlings <1 to 3>]")
    exit(2)
}
let measuring = LiveMeasure(
    appURL: URL(filePath: paths[0]).absoluteURL, results: URL(filePath: paths[1]).absoluteURL,
    hatchlings: hatchlings)

// Control-C, or being told to stop, takes Floxxy off the screen too.
var signals: [any DispatchSourceSignal] = []
for number in [SIGINT, SIGTERM, SIGHUP] {
    signal(number, SIG_IGN)
    let source = DispatchSource.makeSignalSource(signal: number, queue: .main)
    source.setEventHandler {
        MainActor.assumeIsolated { measuring.stopEarly() }
    }
    source.resume()
    signals.append(source)
}
Task { exit(await measuring.run() ? 0 : 1) }
RunLoop.main.run()
