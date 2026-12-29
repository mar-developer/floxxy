import AVFoundation
import os

extension Sound {
    /// The clip's file name, without its extension.
    nonisolated public var clipName: String {
        switch self {
        case .cluck: "cluck"
        case .peck: "peck"
        case .squawk: "squawk"
        case .flap: "flap"
        case .crow: "crow"
        case .cheep: "cheep"
        case .coo: "coo"
        case .eggPop: "egg-pop"
        }
    }
}

/// Finds clips by name in the app bundle.
nonisolated public struct ClipLibrary: Sendable {
    public static let extensions = ["m4a", "caf", "wav", "aiff", "aif", "aac", "mp3", "flac"]

    private let folders: [URL]

    public init(folders: [URL]) {
        self.folders = folders
    }

    public init(bundle: Bundle) {
        let resources = bundle.resourceURL
        folders = [resources?.appending(path: "Sounds"), resources].compactMap { $0 }
    }

    /// The sounds whose clip is missing or cannot be opened. Plays nothing.
    public func unusable() -> [Sound] {
        Sound.allCases.filter { sound in
            guard let url = url(for: sound), let clip = try? AVAudioPlayer(contentsOf: url)
            else { return true }
            return clip.duration <= 0
        }
    }

    public func url(for sound: Sound) -> URL? {
        for folder in folders {
            for ending in Self.extensions {
                let url = folder.appending(path: "\(sound.clipName).\(ending)")
                if FileManager.default.fileExists(atPath: url.path) { return url }
            }
        }
        return nil
    }
}

/// Plays clips, each at its own loudness times the user's volume.
public protocol ClipPlaying: AnyObject {
    /// 0...1. Applies at once, also to what is already playing.
    var volume: Float { get set }
    func play(_ url: URL, gain: Float)
    /// The same clip from the start again if it is still playing.
    func playSample(_ url: URL)
    func stopAll()
}

/// Turns the core's cues into sound, at the user's volume.
public final class SoundBoard {
    public var isOn = true {
        didSet { if !isOn { silence() } }
    }
    /// 0...1.
    public var volume: Float {
        get { player.volume }
        set { player.volume = newValue.isFinite ? min(1, max(0, newValue)) : 0 }
    }

    /// For the diagnostics file.
    public private(set) var cueCounts: [String: Int] = [:]
    public private(set) var sampleCount = 0

    private let library: ClipLibrary
    private let player: any ClipPlaying
    private var urls: [Sound: URL?] = [:]

    public init(library: ClipLibrary, player: any ClipPlaying) {
        self.library = library
        self.player = player
    }

    public func play(_ cue: Cue) {
        cueCounts[cue.sound.clipName, default: 0] += 1
        let gain = cue.gain.isFinite ? min(1, max(0, cue.gain)) : 0
        guard isOn, volume > 0, gain > 0, let url = url(for: cue.sound) else { return }
        player.play(url, gain: gain)
    }

    /// One cluck, so the user hears how loud it is now.
    public func playSample() {
        sampleCount += 1
        guard isOn, volume > 0, let url = url(for: .cluck) else { return }
        player.playSample(url)
    }

    /// Cuts off whatever is playing.
    public func silence() { player.stopAll() }

    private func url(for sound: Sound) -> URL? {
        if let known = urls[sound] { return known }
        let found = library.url(for: sound)
        urls[sound] = .some(found)
        return found
    }
}

/// One clip, opened and ready. `AVAudioPlayer` in the app, a stand-in in tests.
public protocol Clip: AnyObject {
    var isPlaying: Bool { get }
    var volume: Float { get set }
    var currentTime: TimeInterval { get set }
    func play() -> Bool
    func stop()
}

extension AVAudioPlayer: Clip {}

/// Plays clips through the system's sound output.
public final class ClipPlayer: ClipPlaying {
    private struct Voice {
        let clip: any Clip
        var gain: Float
    }

    /// Enough for a burst of pecks to overlap instead of cutting each other off.
    private static let voicesPerClip = 3

    public var volume: Float = 1 {
        didSet {
            if volume <= 0 { return stopAll() }
            for voice in voices.values.joined() { voice.clip.volume = voice.gain * volume }
            sample?.clip.volume = volume
        }
    }

    /// For the diagnostics file: how often macOS agreed to play something.
    public private(set) var playCount = 0

    private let open: (URL) throws -> any Clip
    private var voices: [URL: [Voice]] = [:]
    /// The slider's cluck has a voice of its own, so the chicken can't keep it busy.
    private var sample: (url: URL, clip: any Clip)?
    private var complainedAbout: Set<URL> = []
    private let log = Logger(subsystem: "com.mardeveloper.floxxy", category: "sound")

    public init(open: @escaping (URL) throws -> any Clip = { try AVAudioPlayer(contentsOf: $0) }) {
        self.open = open
    }

    public func play(_ url: URL, gain: Float) {
        var known = voices[url] ?? []
        let index: Int
        if let idle = known.firstIndex(where: { !$0.clip.isPlaying }) {
            index = idle
            known[idle].gain = gain
        } else {
            guard known.count < Self.voicesPerClip, let clip = opened(url) else { return }
            index = known.count
            known.append(Voice(clip: clip, gain: gain))
        }
        // One that would not play is dropped. The next cue opens a new one.
        if !start(known[index].clip, at: gain) { known.remove(at: index) }
        voices[url] = known
    }

    public func playSample(_ url: URL) {
        if sample?.url != url { sample = opened(url).map { (url, $0) } }
        guard let clip = sample?.clip else { return }
        if !start(clip, at: 1) { sample = nil }
    }

    public func stopAll() {
        voices.values.joined().forEach { $0.clip.stop() }
        sample?.clip.stop()
    }

    /// The sound goes somewhere else from now on, and clips opened for the old
    /// output may not follow.
    public func outputChanged() {
        stopAll()
        voices = [:]
        sample = nil
    }

    private func start(_ clip: any Clip, at gain: Float) -> Bool {
        clip.volume = gain * volume
        clip.currentTime = 0
        // For a clip that is still playing this only confirms it.
        guard clip.play() else { return false }
        playCount += 1
        return true
    }

    /// Not remembered as hopeless if it fails: the output may be back next time.
    private func opened(_ url: URL) -> (any Clip)? {
        do { return try open(url) } catch {
            if complainedAbout.insert(url).inserted {
                log.error("Can't open \(url.lastPathComponent, privacy: .public): \(error)")
            }
            return nil
        }
    }
}
