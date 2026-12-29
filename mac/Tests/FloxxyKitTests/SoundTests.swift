import Foundation
import Testing

@testable import FloxxyKit

/// Nothing is played: the clips only remember what was asked of them.
@MainActor
struct SoundTests {
    final class FakeClip: Clip {
        var isPlaying = false
        var volume: Float = 0
        var currentTime = 5.0
        var refusals = 0
        var starts = 0

        func play() -> Bool {
            if refusals > 0 {
                refusals -= 1
                return false
            }
            isPlaying = true
            starts += 1
            return true
        }

        func stop() { isPlaying = false }
    }

    /// A player, and every clip it has opened.
    final class Rig {
        var clips: [FakeClip] = []
        /// How often opening a clip or playing it fails first.
        var failedOpens = 0
        var refusals = 0
        private(set) var player: ClipPlayer!
        let crow = URL(filePath: "/crow.wav")
        let cluck = URL(filePath: "/cluck.wav")

        init() {
            player = ClipPlayer { [unowned self] _ in
                if failedOpens > 0 {
                    failedOpens -= 1
                    throw CocoaError(.fileReadUnknown)
                }
                let clip = FakeClip()
                clip.refusals = refusals
                refusals = 0
                clips.append(clip)
                return clip
            }
        }
    }

    @Test func `a new volume reaches what is already playing`() {
        let rig = Rig()
        rig.player.play(rig.crow, gain: 0.8)
        rig.player.playSample(rig.cluck)
        rig.player.volume = 0.5
        #expect(rig.clips.map(\.volume) == [0.4, 0.5])
        rig.player.volume = 0
        #expect(rig.clips.allSatisfy { !$0.isPlaying })
    }

    @Test func `a quick second release starts the one cluck again`() {
        let rig = Rig()
        for _ in 0..<5 { rig.player.playSample(rig.cluck) }
        #expect(rig.clips.count == 1 && rig.clips[0].starts == 5 && rig.clips[0].currentTime == 0)
    }

    @Test func `the cluck is heard even when the chicken is clucking`() {
        let rig = Rig()
        for _ in 0..<5 { rig.player.play(rig.cluck, gain: 1) }
        #expect(rig.clips.count == 3)
        rig.player.playSample(rig.cluck)
        #expect(rig.clips.count == 4 && rig.clips[3].isPlaying)
    }

    @Test func `a clip that would not play is opened again for the next cue`() {
        let rig = Rig()
        rig.refusals = 1
        rig.player.play(rig.crow, gain: 1)
        #expect(rig.player.playCount == 0)
        rig.player.play(rig.crow, gain: 1)
        #expect(rig.player.playCount == 1 && rig.clips.count == 2 && rig.clips[1].isPlaying)
        rig.refusals = 1
        rig.player.playSample(rig.cluck)
        rig.player.playSample(rig.cluck)
        #expect(rig.player.playCount == 2)
    }

    @Test func `a clip that would not open is tried again`() {
        let rig = Rig()
        rig.failedOpens = 1
        rig.player.play(rig.crow, gain: 1)
        rig.player.play(rig.crow, gain: 1)
        #expect(rig.player.playCount == 1)
    }

    @Test func `another output starts with new clips`() {
        let rig = Rig()
        rig.player.play(rig.crow, gain: 1)
        rig.player.outputChanged()
        #expect(!rig.clips[0].isPlaying)
        rig.player.play(rig.crow, gain: 1)
        #expect(rig.clips.count == 2)
    }
}
