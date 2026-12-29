import FloxxyCoreC
import FloxxyKit

/// The real core, through its C functions in core/include/floxxy_core.h.
nonisolated public final class RustSim: Sim {
    private let sim: OpaquePointer

    public init(config: Config) {
        let config = FloxxyConfig(seed: config.seed, pixel_order: config.pixelOrder.code)
        guard let sim = floxxy_sim_new(config) else {
            fatalError("The core could not be started")
        }
        self.sim = sim
        // Only in the copy scripts/build-app.sh --quick-rest makes for the screen test.
        #if QUICK_REST
            setQuickRest(true)
        #endif
    }

    deinit { floxxy_sim_free(sim) }

    public static func catalog() -> [ChickenInfo] {
        var count = 0
        let first = floxxy_sim_catalog(&count)
        return UnsafeBufferPointer(start: first, count: first == nil ? 0 : count).compactMap {
            guard let body = Body(code: $0.body), let name = $0.name, let breed = $0.breed else {
                return nil
            }
            return ChickenInfo(
                id: ChickenId($0.id), name: String(cString: name), breed: String(cString: breed),
                body: body)
        }
    }

    public func chicken() -> ChickenId { ChickenId(floxxy_sim_chicken(sim)) }
    public func setChicken(_ id: ChickenId) { floxxy_sim_set_chicken(sim, id.value) }
    public func size() -> Size { Size(code: floxxy_sim_size(sim)) ?? .medium }
    public func setSize(_ size: Size) { floxxy_sim_set_size(sim, size.code) }
    public func setPaused(_ paused: Bool) { floxxy_sim_set_paused(sim, paused) }
    public func paused() -> Bool { floxxy_sim_paused(sim) }
    public func setQuickRest(_ quick: Bool) { floxxy_sim_set_quick_rest(sim, quick) }

    public func step(_ input: Input) -> Step {
        let screens = input.screens.map {
            FloxxyScreen(
                frame: FloxxyRect(x: $0.frame.x, y: $0.frame.y, w: $0.frame.w, h: $0.frame.h),
                units_per_point: $0.unitsPerPoint, pixels_per_unit: $0.pixelsPerUnit)
        }
        return screens.withUnsafeBufferPointer { screens in
            var input = FloxxyInput(
                dt: input.dt, pointer: FloxxyPoint(x: input.pointer.x, y: input.pointer.y),
                held: input.held.rawValue, pressed: input.pressed.rawValue, scroll: input.scroll,
                screens: screens.baseAddress, screen_count: screens.count)
            return Step(nextIn: floxxy_sim_step(sim, &input).next_in)
        }
    }

    public func pictureCount() -> Int { floxxy_sim_picture_count(sim) }

    public func picture(_ index: Int) -> Picture {
        var picture = FloxxyPicture()
        guard floxxy_sim_picture(sim, index, &picture) else {
            preconditionFailure("There is no picture \(index)")
        }
        let (width, height) = (Int(picture.width_px), Int(picture.height_px))
        return Picture(
            id: picture.id, x: picture.x, y: picture.y, w: picture.w, h: picture.h,
            widthPx: width, heightPx: height,
            pixels: UnsafeRawBufferPointer(
                start: picture.pixels, count: picture.pixels == nil ? 0 : width * height * 4),
            changed: picture.changed)
    }

    public func takeCue() -> Cue? {
        var cue = FloxxyCue()
        while floxxy_sim_take_cue(sim, &cue) {
            if let sound = Sound(code: cue.sound) { return Cue(sound: sound, gain: cue.gain) }
        }
        return nil
    }

    public static func preview(id: ChickenId, time: Float, boxPx: Int, order: PixelOrder) -> [UInt8] {
        guard let side = UInt32(exactly: boxPx), side > 0 else { return [] }
        let size = boxPx * boxPx * 4
        return [UInt8](unsafeUninitializedCapacity: size) { bytes, count in
            let isDrawn = floxxy_preview(
                id.value, time, side, order.code, bytes.baseAddress, bytes.count)
            count = isDrawn ? size : 0
        }
    }
}

// The header's numbers for our cases, spelled out so that neither side can be
// reordered without the other.

nonisolated extension PixelOrder {
    var code: FloxxyPixelOrder {
        switch self {
        case .rgba: FloxxyPixelOrder(FLOXXY_RGBA)
        case .bgra: FloxxyPixelOrder(FLOXXY_BGRA)
        }
    }
}

nonisolated extension Size {
    var code: FloxxySize {
        switch self {
        case .small: FloxxySize(FLOXXY_SMALL)
        case .medium: FloxxySize(FLOXXY_MEDIUM)
        case .large: FloxxySize(FLOXXY_LARGE)
        }
    }

    init?(code: FloxxySize) {
        guard let size = Size.allCases.first(where: { $0.code == code }) else { return nil }
        self = size
    }
}

nonisolated extension Body {
    init?(code: FloxxyBody) {
        switch Int(code) {
        case Int(FLOXXY_CHICK): self = .chick
        case Int(FLOXXY_HEN): self = .hen
        case Int(FLOXXY_ROOSTER): self = .rooster
        default: return nil
        }
    }
}

nonisolated extension Sound {
    init?(code: FloxxySound) {
        switch Int(code) {
        case Int(FLOXXY_CLUCK): self = .cluck
        case Int(FLOXXY_PECK): self = .peck
        case Int(FLOXXY_SQUAWK): self = .squawk
        case Int(FLOXXY_FLAP): self = .flap
        case Int(FLOXXY_CROW): self = .crow
        case Int(FLOXXY_CHEEP): self = .cheep
        case Int(FLOXXY_COO): self = .coo
        case Int(FLOXXY_EGG_POP): self = .eggPop
        default: return nil
        }
    }
}
