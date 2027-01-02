import Foundation

/// What Floxxy remembers between runs.
nonisolated public struct Settings: Equatable, Sendable {
    public var chicken: ChickenId
    public var size = Size.medium
    public var soundsOn = true
    /// 0...1.
    public var volume: Float = 0.7
    public var startAtLogin = false
    /// Off, because most screenshots are not about the chicken.
    public var inScreenshots = false

    public init(chicken: ChickenId) {
        self.chicken = chicken
    }
}

/// Keeps the settings in the app's own preferences.
nonisolated public struct SettingsStore {
    private enum Key {
        static let chicken = "chicken"
        static let size = "size"
        static let soundsOn = "soundsOn"
        static let volume = "volume"
        static let startAtLogin = "startAtLogin"
        static let inScreenshots = "inScreenshots"
    }

    private let defaults: UserDefaults

    public init(defaults: UserDefaults) {
        self.defaults = defaults
        // Earlier versions stayed paused after a restart.
        defaults.removeObject(forKey: "paused")
    }

    /// Anything missing or no longer valid falls back to `fallback`.
    public func load(catalog: [ChickenInfo], fallback: Settings) -> Settings {
        var settings = fallback
        if let number = defaults.object(forKey: Key.chicken) as? Int,
            let value = UInt16(exactly: number),
            catalog.contains(where: { $0.id == ChickenId(value) })
        {
            settings.chicken = ChickenId(value)
        }
        if let size = defaults.string(forKey: Key.size).flatMap(Size.init(rawValue:)) {
            settings.size = size
        }
        if let volume = defaults.object(forKey: Key.volume) as? Double, volume.isFinite {
            settings.volume = Float(min(1, max(0, volume)))
        }
        settings.soundsOn = bool(Key.soundsOn) ?? fallback.soundsOn
        settings.startAtLogin = bool(Key.startAtLogin) ?? fallback.startAtLogin
        settings.inScreenshots = bool(Key.inScreenshots) ?? fallback.inScreenshots
        return settings
    }

    /// Writes only what is different from what is there.
    public func save(_ settings: Settings) {
        write(Int(settings.chicken.value), as: Key.chicken)
        write(settings.size.rawValue, as: Key.size)
        write(settings.soundsOn, as: Key.soundsOn)
        write(Double(settings.volume), as: Key.volume)
        write(settings.startAtLogin, as: Key.startAtLogin)
        write(settings.inScreenshots, as: Key.inScreenshots)
    }

    private func write<Value: Equatable>(_ value: Value, as key: String) {
        if defaults.object(forKey: key) as? Value != value { defaults.set(value, forKey: key) }
    }

    private func bool(_ key: String) -> Bool? {
        defaults.object(forKey: key) as? Bool
    }
}
