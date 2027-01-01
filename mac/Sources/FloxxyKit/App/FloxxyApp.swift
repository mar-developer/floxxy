import AppKit

enum Version {
    /// The build script writes it into the bundle from the root Cargo.toml.
    static let current =
        Bundle.main.object(forInfoDictionaryKey: "CFBundleShortVersionString") as? String
        ?? "unknown (not run from Floxxy.app)"
}

public enum FloxxyApp {
    /// Runs the app on the given core.
    ///
    /// - `--version` prints the version.
    /// - `--self-test` checks everything that needs no screen, and shows nothing.
    /// - `--measure` times the core and the app around it, and shows nothing.
    /// - `--diagnostics <file>` see `AppController.startDiagnostics`.
    /// - `--owner-lock <file>` runs only while someone keeps that file locked.
    ///
    /// The App Store copy knows only the first two.
    ///
    /// Anything else ends it before a window can appear.
    public static func run(core: any Sim.Type, arguments: [String]) -> Never {
        if let unknown = firstUnknown(in: arguments) {
            print("Floxxy does not know “\(unknown)”, so it does not start.")
            exit(2)
        }
        if arguments.contains("--version") {
            print("Floxxy \(Version.current)")
            exit(0)
        }
        if arguments.contains("--self-test") {
            exit(SelfTest.run(core: core) ? 0 : 1)
        }
        #if APP_STORE
            let diagnostics: URL? = nil
        #else
            if arguments.contains("--measure") {
                Measure.run(core: core)
                exit(0)
            }
            func value(of option: String) -> String? {
                arguments.firstIndex(of: option).flatMap { arguments.dropFirst($0 + 1).first }
            }
            if arguments.contains("--owner-lock") {
                // Before anything is shown.
                guard Owner.follow(lock: value(of: "--owner-lock") ?? "", whenGone: end) else {
                    print("Whoever wanted this Floxxy is gone, so it does not start.")
                    exit(0)
                }
            }
            let diagnostics = value(of: "--diagnostics").map { URL(filePath: $0) }
        #endif

        let app = NSApplication.shared
        app.setActivationPolicy(.accessory)
        let controller = AppController(core: core, diagnostics: diagnostics)
        app.delegate = controller
        withExtendedLifetime(controller) { app.run() }
        exit(0)
    }

    static func firstUnknown(in arguments: [String]) -> String? {
        var rest = arguments[...]
        while let argument = rest.popFirst() {
            switch argument {
            case "--version", "--self-test": continue
            #if !APP_STORE
                case "--measure": continue
                case "--diagnostics", "--owner-lock": _ = rest.popFirst()
            #endif
            default: return argument
            }
        }
        return nil
    }

    #if !APP_STORE
        /// Quits as from the menu. If the app is too busy for that, it still ends.
        nonisolated private static func end() {
            DispatchQueue.main.async { NSApp.terminate(nil) }
            sleep(1)
            _exit(0)
        }
    #endif
}
