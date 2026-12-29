// The types in docs/CORE-INTERFACE.md, field for field. Change them only when
// that document changes.

/// A spot on the desktop in desktop units: points on a Mac, with the origin at
/// the top left of the main screen and y pointing down.
nonisolated public struct Point: Equatable, Sendable {
    public var x: Float
    public var y: Float

    public init(x: Float, y: Float) {
        self.x = x
        self.y = y
    }
}

nonisolated public struct Rect: Equatable, Sendable {
    public var x: Float
    public var y: Float
    public var w: Float
    public var h: Float

    public init(x: Float, y: Float, w: Float, h: Float) {
        self.x = x
        self.y = y
        self.w = w
        self.h = h
    }

    public func contains(_ point: Point) -> Bool {
        point.x >= x && point.x < x + w && point.y >= y && point.y < y + h
    }
}

nonisolated public struct Screen: Equatable, Sendable {
    public var frame: Rect
    public var unitsPerPoint: Float
    public var pixelsPerUnit: Float

    public init(frame: Rect, unitsPerPoint: Float, pixelsPerUnit: Float) {
        self.frame = frame
        self.unitsPerPoint = unitsPerPoint
        self.pixelsPerUnit = pixelsPerUnit
    }
}

nonisolated public struct Buttons: OptionSet, Sendable {
    public let rawValue: UInt8

    public init(rawValue: UInt8) {
        self.rawValue = rawValue
    }

    public static let left = Buttons(rawValue: 1)
    public static let right = Buttons(rawValue: 2)
    public static let middle = Buttons(rawValue: 4)
}

nonisolated public struct Input: Equatable, Sendable {
    /// Seconds since the previous step. The core clamps it to 0...0.1.
    public var dt: Float
    public var pointer: Point
    /// Buttons held down right now.
    public var held: Buttons
    /// Buttons that went down since the previous step, even if already released.
    public var pressed: Buttons
    /// Wheel movement since the previous step, in notches. Positive is away from the user.
    public var scroll: Float
    public var screens: [Screen]

    public init(
        dt: Float, pointer: Point, held: Buttons = [], pressed: Buttons = [], scroll: Float = 0,
        screens: [Screen] = []
    ) {
        self.dt = dt
        self.pointer = pointer
        self.held = held
        self.pressed = pressed
        self.scroll = scroll
        self.screens = screens
    }
}

nonisolated public enum PixelOrder: Sendable {
    case rgba
    case bgra
}

nonisolated public struct Config: Sendable {
    public var seed: UInt64
    public var pixelOrder: PixelOrder

    public init(seed: UInt64, pixelOrder: PixelOrder) {
        self.seed = seed
        self.pixelOrder = pixelOrder
    }
}

nonisolated public enum Size: String, CaseIterable, Sendable {
    case small
    case medium
    case large
}

nonisolated public enum Body: Sendable {
    case chick
    case hen
    case rooster
}

nonisolated public struct ChickenId: Hashable, Sendable {
    public let value: UInt16

    public init(_ value: UInt16) {
        self.value = value
    }
}

nonisolated public struct ChickenInfo: Equatable, Identifiable, Sendable {
    public let id: ChickenId
    public let name: String
    public let breed: String
    public let body: Body

    public init(id: ChickenId, name: String, breed: String, body: Body) {
        self.id = id
        self.name = name
        self.breed = breed
        self.body = body
    }
}

/// One small image and where it belongs on the desktop.
nonisolated public struct Picture {
    public var id: UInt32
    /// Top left corner and size, in desktop units.
    public var x: Float
    public var y: Float
    public var w: Float
    public var h: Float
    public var widthPx: Int
    public var heightPx: Int
    /// `widthPx * heightPx * 4` bytes, premultiplied, rows top to bottom.
    /// They stay valid only until the next call that changes the simulation,
    /// so copy them straight away.
    public var pixels: UnsafeRawBufferPointer
    /// False when the pixels are the same as the last time this id was listed.
    public var changed: Bool

    public init(
        id: UInt32, x: Float, y: Float, w: Float, h: Float, widthPx: Int, heightPx: Int,
        pixels: UnsafeRawBufferPointer, changed: Bool
    ) {
        self.id = id
        self.x = x
        self.y = y
        self.w = w
        self.h = h
        self.widthPx = widthPx
        self.heightPx = heightPx
        self.pixels = pixels
        self.changed = changed
    }

    public var frame: Rect { Rect(x: x, y: y, w: w, h: h) }
}

nonisolated public enum Sound: CaseIterable, Sendable {
    case cluck
    case peck
    case squawk
    case flap
    case crow
    case cheep
    case coo
    case eggPop
}

nonisolated public struct Cue: Equatable, Sendable {
    public var sound: Sound
    /// 0...1, before the user's volume setting.
    public var gain: Float

    public init(sound: Sound, gain: Float) {
        self.sound = sound
        self.gain = gain
    }
}

nonisolated public struct Step: Equatable, Sendable {
    /// How long the core would like to wait before the next step, in seconds.
    public var nextIn: Float

    public init(nextIn: Float) {
        self.nextIn = nextIn
    }
}
