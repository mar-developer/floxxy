import AppKit

// Runs the real Floxxy.app on a real screen, moves the pointer, clicks, types
// and takes screenshots. It takes over the mouse and the keyboard, so it runs
// only on GitHub's own machines and never on anybody's desk.
//
// Usage: ScreenTest <Floxxy.app> <the copy that rests quickly> <folder for the results>

let environment = ProcessInfo.processInfo.environment
guard environment["GITHUB_ACTIONS"] == "true",
    environment["RUNNER_ENVIRONMENT"] == "github-hosted"
else {
    print("The screen test takes over the mouse, so it only runs on GitHub's machines.")
    exit(2)
}
guard CommandLine.arguments.count == 4 else {
    print("Usage: ScreenTest <Floxxy.app> <the copy that rests quickly> <folder for the results>")
    exit(2)
}

let app = NSApplication.shared
app.setActivationPolicy(.regular)
let test = ScreenTest(
    appURL: URL(filePath: CommandLine.arguments[1]).absoluteURL,
    quickAppURL: URL(filePath: CommandLine.arguments[2]).absoluteURL,
    results: URL(filePath: CommandLine.arguments[3]).absoluteURL)
Task {
    let passed = await test.run()
    exit(passed ? 0 : 1)
}
app.run()
