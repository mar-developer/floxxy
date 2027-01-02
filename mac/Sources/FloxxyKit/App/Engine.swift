import CoreGraphics

/// The app without its menus and windows: steps the core, shows its pictures,
/// plays its cues and applies the settings.
///
/// Everything it touches is handed in, so the self-test runs the same code
/// with nothing on screen.
public final class Engine {
    public struct Parts {
        public var mouse: any MouseReading
        public var frames: any FrameTicker
        public var timer: any WakeTimer
        public var clock: () -> Double
        public var desktop: () -> DesktopSpace
        public var makeSurface: () -> any PictureSurface
        public var clips: ClipLibrary
        public var clipPlayer: any ClipPlaying
        /// Times the parts, if there is one.
        public var costs: Costs?
        /// Makes changes to several panels as one.
        public var together: (_ changes: () -> Void) -> Void
        /// Puts what changed on screen.
        public var commit: () -> Void

        public init(
            mouse: any MouseReading, frames: any FrameTicker, timer: any WakeTimer,
            clock: @escaping () -> Double, desktop: @escaping () -> DesktopSpace,
            makeSurface: @escaping () -> any PictureSurface, clips: ClipLibrary,
            clipPlayer: any ClipPlaying, costs: Costs? = nil,
            together: @escaping (_ changes: () -> Void) -> Void = { $0() },
            commit: @escaping () -> Void = {}
        ) {
            self.mouse = mouse
            self.frames = frames
            self.timer = timer
            self.clock = clock
            self.desktop = desktop
            self.makeSurface = makeSurface
            self.clips = clips
            self.clipPlayer = clipPlayer
            self.costs = costs
            self.together = together
            self.commit = commit
        }
    }

    /// Why nobody can see the chicken. Each comes and goes on its own.
    public struct Absence: OptionSet, Sendable {
        public let rawValue: Int
        public init(rawValue: Int) { self.rawValue = rawValue }
        public static let screensAsleep = Absence(rawValue: 1)
        public static let otherUser = Absence(rawValue: 2)
    }

    public let catalog: [ChickenInfo]
    public private(set) var settings: Settings
    /// Not one of the settings: whoever opens Floxxy wants to see the chicken.
    public private(set) var isPaused = false
    public let sounds: SoundBoard
    public let board: PictureBoard
    /// For the diagnostics file: how often a chicken came. The core drops her
    /// egg and her hatchlings when another is picked or when she is sent away.
    public private(set) var arrivals = 0
    /// The pictures of the eggs she has laid since. The shell keeps the egg's
    /// until it has faded.
    private var eggs: Set<UInt32> = []
    /// Called when the chicken is on a different screen from before.
    public var onScreenChange: ((_ index: Int) -> Void)?

    private let sim: any Sim
    private let store: SettingsStore
    private let parts: Parts
    private var space: DesktopSpace
    private var screens: [Screen]
    private var currentScreen: Int?
    private var hasStarted = false
    private var absence: Absence = []
    private var volumeIsUnsaved = false

    // Set once in `init`, after `self` exists for it to call back to.
    private var loop: StepLoop!

    public init(core: any Sim.Type, seed: UInt64, store: SettingsStore, parts: Parts) {
        self.store = store
        self.parts = parts
        catalog = core.catalog()
        sim = core.init(config: Config(seed: seed, pixelOrder: .bgra))
        settings = store.load(catalog: catalog, fallback: Settings(chicken: sim.chicken()))
        space = parts.desktop()
        screens = space.screens
        board = PictureBoard(
            costs: parts.costs, together: parts.together, commit: parts.commit,
            makeSurface: parts.makeSurface)
        sounds = SoundBoard(library: parts.clips, player: parts.clipPlayer)
        loop = StepLoop(clock: parts.clock, frames: parts.frames, timer: parts.timer) {
            [weak self] dt in self?.step(dt: dt) ?? Step(nextIn: .infinity)
        }
        sim.setChicken(settings.chicken)
        sim.setSize(settings.size)
        board.inScreenshots = settings.inScreenshots
        sounds.isOn = settings.soundsOn
        sounds.volume = settings.volume
    }

    public var state: StepLoop.State { loop.state }
    public var stepCount: Int { loop.stepCount }
    public var wait: Float { loop.wait }

    /// Whether an egg or its shell is there, and how many have hatched and faded.
    public var hasEgg: Bool { !eggs.isDisjoint(with: board.ids) }
    public var hatchlings: Int { board.ids.isEmpty ? 0 : eggs.subtracting(board.ids).count }

    // MARK: Running

    public func start() {
        hasStarted = true
        updateRunning()
    }

    /// Stops for good and takes every picture off the screen.
    public func shutDown() {
        hasStarted = false
        updateRunning()
        saveVolume()
    }

    public func setAbsent(_ reason: Absence, _ isAbsent: Bool) {
        if isAbsent { absence.insert(reason) } else { absence.remove(reason) }
        updateRunning()
    }

    public func screensChanged() {
        readScreens()
        board.forgetPlaces()
        updateRunning()
        loop.stepSoon()
    }

    /// One of Floxxy's own windows opened, moved or closed, and the chicken
    /// may have to go behind it or come back out.
    public func windowsChanged() { loop.stepSoon() }

    private func readScreens() {
        space = parts.desktop()
        screens = space.screens
        currentScreen = nil
    }

    /// Runs only while there is somewhere to be and someone to see it.
    /// Otherwise nothing stays on screen and nothing is heard.
    private func updateRunning() {
        let mayRun = hasStarted && !isPaused && absence.isEmpty
        // The screens may have changed while nobody was looking.
        if mayRun, loop.state == .stopped { readScreens() }
        if mayRun, !screens.isEmpty {
            parts.mouse.startListening { [weak self] in self?.loop.stepSoon() }
            loop.start()
        } else {
            loop.stop()
            parts.mouse.stopListening()
            board.removeAll()
            sounds.silence()
        }
    }

    private func step(dt: Float) -> Step {
        let collected = parts.mouse.takeCollected()
        let input = Input(
            dt: dt, pointer: space.point(fromAppKit: parts.mouse.pointer()),
            held: parts.mouse.heldButtons(), pressed: collected.pressed,
            scroll: collected.scroll, screens: screens)
        let result = parts.costs.measure(\.step) { sim.step(input) }
        let before = board.ids
        board.update(from: sim, in: space)
        while let cue = sim.takeCue() {
            if cue.sound == .eggPop { eggs.formUnion(Set(board.ids).subtracting(before)) }
            sounds.play(cue)
        }
        noteScreen()
        return result
    }

    private func noteScreen() {
        // The chicken is the largest. An egg or a hatchling may be on another screen.
        guard let onScreenChange, let frame = board.largest else { return }
        let centre = Point(x: frame.x + frame.w / 2, y: frame.y + frame.h / 2)
        guard let screen = space.screenIndex(at: centre), screen != currentScreen else { return }
        currentScreen = screen
        onScreenChange(screen)
    }

    // MARK: Settings

    public func pick(_ chicken: ChickenId) {
        guard catalog.contains(where: { $0.id == chicken }) else { return }
        if chicken != settings.chicken { startFamily() }
        change { $0.chicken = chicken }
        sim.setChicken(chicken)
        loop.stepSoon()
    }

    public func setSize(_ size: Size) {
        change { $0.size = size }
        sim.setSize(size)
        loop.stepSoon()
    }

    public func setSoundsOn(_ on: Bool) {
        change { $0.soundsOn = on }
        sounds.isOn = on
    }

    public func setInScreenshots(_ on: Bool) {
        change { $0.inScreenshots = on }
        board.inScreenshots = on
    }

    /// Follows the slider. Kept for next time once it comes to rest, because
    /// a drag passes through a great many volumes.
    public func setVolume(_ volume: Float) {
        settings.volume = min(1, max(0, volume))
        sounds.volume = settings.volume
        volumeIsUnsaved = true
    }

    /// The user let go of the slider: one cluck, so they hear how loud it is now.
    public func volumeSettled() {
        saveVolume()
        sounds.playSample()
    }

    /// Also for a slider that was moved some other way, by a screen reader for one.
    public func saveVolume() {
        guard volumeIsUnsaved else { return }
        volumeIsUnsaved = false
        store.save(settings)
    }

    public func setPaused(_ paused: Bool) {
        guard paused != isPaused else { return }
        startFamily()
        isPaused = paused
        sim.setPaused(paused)
        updateRunning()
    }

    private func startFamily() {
        eggs = []
        arrivals += 1
    }

    /// Only remembers the answer. Turning it on or off is macOS's part.
    public func rememberStartAtLogin(_ on: Bool) {
        guard on != settings.startAtLogin else { return }
        change { $0.startAtLogin = on }
    }

    private func change(_ edit: (inout Settings) -> Void) {
        edit(&settings)
        store.save(settings)
        volumeIsUnsaved = false
    }
}
