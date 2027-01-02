import CoreGraphics
import Foundation

// Stand-ins for the screen, the mouse, the clock and the loudspeaker. The
// self-test and the unit tests run the app's own code against these.

/// A clock that moves only when told to, with the frames and the timer that
/// go with it.
final class PretendTime {
    private(set) var now = 1000.0
    let frames: Frames
    let timer = Alarm()
    let refresh: Double
    /// How much the time between two frames varies, as a share of it. Never
    /// quite nothing on a real screen.
    var unevenness = 0.0
    private var lastFrame = 1000.0
    private var frameCount = 0

    init(refresh: Double = 1.0 / 60) {
        self.refresh = refresh
        frames = Frames(refresh: refresh)
        timer.time = { [unowned self] in now }
    }

    /// Lets time pass while something is busy, so nothing is called back.
    func pass(_ seconds: Double) { now += seconds }

    private var nextFrame: Double {
        lastFrame + refresh * (1 + unevenness * sin(1.314 * Double(frameCount)))
    }

    private func passFrame() {
        lastFrame = nextFrame
        frameCount += 1
    }

    /// Lets time pass, and calls back whatever falls due.
    func run(for seconds: Double) {
        let end = now + seconds
        while now < end {
            // Like a real screen, frames keep their beat whoever is listening.
            let frame = frames.isRunning ? max(now, nextFrame) : .infinity
            let next = min(end, frame, max(now, timer.due ?? .infinity))
            now = next
            while nextFrame < now { passFrame() }
            if let due = timer.due, due <= now {
                timer.fire()
            } else if next == frame {
                passFrame()
                frames.onFrame?()
            }
        }
    }

    final class Frames: FrameTicker {
        var onFrame: (() -> Void)?
        let refresh: Double
        private(set) var isRunning = false
        private(set) var interval = 0.0

        init(refresh: Double) { self.refresh = refresh }

        func start(interval: Double) {
            isRunning = true
            self.interval = interval
        }

        func stop() { isRunning = false }
    }

    final class Alarm: WakeTimer {
        fileprivate var time: () -> Double = { 0 }
        private(set) var due: Double?
        private var action: (() -> Void)?

        func schedule(after seconds: Double, _ action: @escaping () -> Void) {
            due = time() + seconds
            self.action = action
        }

        func cancel() {
            due = nil
            action = nil
        }

        fileprivate func fire() {
            let action = action
            cancel()
            action?()
        }
    }
}

final class PretendMouse: MouseReading {
    private(set) var location = CGPoint(x: 700, y: 400)
    private(set) var held: Buttons = []
    private var collector = InputCollector()
    private var onInput: (() -> Void)?

    var isListening: Bool { onInput != nil }

    func pointer() -> CGPoint { location }
    func heldButtons() -> Buttons { held }
    func takeCollected() -> (pressed: Buttons, scroll: Float) { collector.take() }
    func startListening(onInput: @escaping () -> Void) { self.onInput = onInput }

    func stopListening() {
        onInput = nil
        _ = collector.take()
    }

    func move(to point: CGPoint) {
        location = point
        onInput?()
    }

    /// Down and up again before the next step can happen.
    func click() {
        collector.buttonDown(number: 0)
        onInput?()
    }

    func scroll(_ notches: Float) {
        collector.scrolled(notches: notches)
        onInput?()
    }
}

/// Remembers what it was asked to show.
final class PretendSurface: PictureSurface {
    private(set) var frame: CGRect?
    private(set) var picture: CGRect?
    /// Where the picture is on the desktop.
    var place: CGRect? {
        guard let frame, let picture else { return nil }
        return CGRect(
            x: frame.minX + picture.minX, y: frame.maxY - picture.maxY, width: picture.width,
            height: picture.height)
    }
    private(set) var copies = 0
    private(set) var moves = 0
    private(set) var stacks = 0
    private(set) var isRemoved = false
    /// The window it is behind.
    private(set) var behind: Int?
    /// Counts up over all surfaces: the highest is in front.
    private(set) var height = 0
    private static var highest = 0
    private(set) var pixels: [UInt8] = []

    /// Looked up only when asked for: a long rest is thousands of pictures.
    var hasVisiblePixels: Bool {
        stride(from: 3, to: pixels.count, by: 4).contains { pixels[$0] > 0 }
    }

    func show(pixels: UnsafeRawBufferPointer, widthPx: Int, heightPx: Int) {
        copies += 1
        self.pixels = [UInt8](pixels)
    }

    func place(frame: CGRect, picture: CGRect) {
        moves += 1
        self.frame = frame
        self.picture = picture
    }

    func stack(behind window: Int?) {
        behind = window
        stacks += 1
        if inScreenshots == nil { wasStackedUntold = true }
        Self.highest += 1
        height = Self.highest
    }

    /// What it was told before it was first put on screen, and since.
    private(set) var inScreenshots: Bool?
    private(set) var wasStackedUntold = false

    func show(inScreenshots: Bool) { self.inScreenshots = inScreenshots }
    func remove() { isRemoved = true }
}

final class PretendPlayer: ClipPlaying {
    var volume: Float = 1
    private(set) var played: [(name: String, volume: Float)] = []
    private(set) var stops = 0

    func play(_ url: URL, gain: Float) { played.append((url.lastPathComponent, gain * volume)) }
    func playSample(_ url: URL) { play(url, gain: 1) }
    func stopAll() { stops += 1 }
}

final class PretendMenuActions: MenuActions {
    var menuState = MenuState(
        soundsOn: true, volume: 0.7, chicken: "Ruby", size: .medium, isPaused: false,
        hotKeyWorks: true, inScreenshots: false, login: .off)
    private(set) var calls: [String] = []

    func setSoundsOn(_ on: Bool) {
        menuState.soundsOn = on
        calls.append("sounds \(on ? "on" : "off")")
    }
    func setVolume(_ volume: Float) {
        menuState.volume = volume
        calls.append("volume")
    }
    func volumeSettled() { calls.append("volume settled") }
    func openPicker() { calls.append("picker") }
    func setSize(_ size: Size) {
        menuState.size = size
        calls.append("size \(size.rawValue)")
    }
    func togglePause() {
        menuState.isPaused.toggle()
        calls.append("pause")
    }
    func setInScreenshots(_ on: Bool) {
        menuState.inScreenshots = on
        calls.append("screenshots \(on ? "on" : "off")")
    }
    func toggleStartAtLogin() {
        menuState.login = menuState.login == .on ? .off : .on
        calls.append("login")
    }
    func openAbout() { calls.append("about") }
    func quit() { calls.append("quit") }
    private(set) var picked: [String] = []
    func willPick(_ title: String) { picked.append(title) }
    func menuOpened() {}
    func menuClosed() {}
}

/// Preferences that start empty and leave nothing behind.
final class PretendDefaults {
    let defaults: UserDefaults
    private let name = "com.mardeveloper.floxxy.test.\(UUID().uuidString)"

    init() {
        defaults = UserDefaults(suiteName: name)!
    }

    func remove() {
        defaults.removePersistentDomain(forName: name)
    }
}

/// An engine with nothing real around it.
final class PretendApp {
    let time: PretendTime
    let mouse = PretendMouse()
    let player = PretendPlayer()
    let preferences = PretendDefaults()
    private(set) var surfaces: [PretendSurface] = []
    private let costs: Costs?
    private let makeSurface: (() -> any PictureSurface)?
    var desktop: DesktopSpace
    private(set) var engine: Engine!

    init(
        core: any Sim.Type, desktop: DesktopSpace = .pretend, clips: ClipLibrary? = nil,
        refresh: Double = 1.0 / 60, costs: Costs? = nil,
        makeSurface: (() -> any PictureSurface)? = nil
    ) {
        time = PretendTime(refresh: refresh)
        self.costs = costs
        self.makeSurface = makeSurface
        self.desktop = desktop
        engine = makeEngine(core: core, clips: clips ?? ClipLibrary(folders: []))
    }

    /// Another run of the app, with the same preferences.
    func makeEngine(core: any Sim.Type, clips: ClipLibrary = ClipLibrary(folders: [])) -> Engine {
        Engine(
            core: core, seed: 7, store: SettingsStore(defaults: preferences.defaults),
            parts: Engine.Parts(
                mouse: mouse, frames: time.frames, timer: time.timer,
                clock: { [time] in time.now }, desktop: { [unowned self] in desktop },
                makeSurface: { [unowned self] in
                    if let makeSurface { return makeSurface() }
                    let surface = PretendSurface()
                    surfaces.append(surface)
                    return surface
                }, clips: clips, clipPlayer: player, costs: costs))
    }

    var shown: [PretendSurface] { surfaces.filter { !$0.isRemoved } }
}

extension DesktopSpace {
    static let pretend = DesktopSpace([
        ScreenFacts(frame: CGRect(x: 0, y: 0, width: 1440, height: 900), scale: 2)
    ])
}
