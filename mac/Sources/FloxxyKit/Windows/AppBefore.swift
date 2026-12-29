import AppKit

/// The app that was in front just before Floxxy, each time anew. It is the one
/// to give the keyboard back to.
///
/// The user can leave an open picker for another app and come back by clicking
/// the picker, so what was in front when it opened says nothing later on.
struct AppBefore<App: Equatable> {
    enum Kind {
        case floxxy, other
        /// In front for a moment without anybody choosing it, like the lock screen.
        case passing
    }

    /// Nothing if it is not certain. Then macOS has to choose.
    private(set) var app: App?
    let kind: (App) -> Kind

    init(kind: @escaping (App) -> Kind) { self.kind = kind }

    /// macOS says that an app came to the front.
    mutating func cameForward(_ app: App) {
        if kind(app) == .other { self.app = app }
    }

    /// Floxxy is not in front, and this app is as far as macOS can tell.
    mutating func isInFront(_ front: App?) {
        switch front.map(kind) {
        case .other: app = front
        // Which one it is comes a moment later. The one from before is out of date.
        case .floxxy, nil: app = nil
        case .passing: break
        }
    }
}

extension AppBefore<NSRunningApplication> {
    init() {
        self.init { app in
            if app == .current { return .floxxy }
            return app.bundleIdentifier == "com.apple.loginwindow" ? .passing : .other
        }
    }

    /// The app, unless it has quit since.
    var running: NSRunningApplication? { app.flatMap { $0.isTerminated ? nil : $0 } }
}
