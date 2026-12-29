/// The simulation in docs/CORE-INTERFACE.md, method for method.
///
/// This is the only thing the app knows about the core. Whatever conforms to
/// it is named once, in `Sources/Floxxy/main.swift`.
nonisolated public protocol Sim: AnyObject, SendableMetatype {
    init(config: Config)

    /// The chickens that can be picked, in a fixed order.
    static func catalog() -> [ChickenInfo]

    func chicken() -> ChickenId
    func setChicken(_ id: ChickenId)
    func size() -> Size
    func setSize(_ size: Size)

    /// While paused there are no pictures and no cues, and steps do nothing.
    func setPaused(_ paused: Bool)
    func paused() -> Bool

    /// Runs the rest on short timings, for demos. The app never turns it on.
    func setQuickRest(_ quick: Bool)

    func step(_ input: Input) -> Step

    /// The pictures to show after the latest step.
    func pictureCount() -> Int
    func picture(_ index: Int) -> Picture

    /// Sounds to play, oldest first. Nil when there are no more.
    func takeCue() -> Cue?

    /// A chicken turning on the spot, for the picker. The image is `boxPx`
    /// wide and high. Needs no simulation, and may be called from any thread.
    static func preview(id: ChickenId, time: Float, boxPx: Int, order: PixelOrder) -> [UInt8]
}
