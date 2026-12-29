import CoreAudio
import Foundation

/// Tells when the user, or a cable, sends the Mac's sound somewhere else.
/// Asking for that needs no permission.
final class SoundOutput {
    private var address = AudioObjectPropertyAddress(
        mSelector: kAudioHardwarePropertyDefaultOutputDevice,
        mScope: kAudioObjectPropertyScopeGlobal, mElement: kAudioObjectPropertyElementMain)
    private var listener: AudioObjectPropertyListenerBlock?

    func watch(_ changed: @escaping @MainActor () -> Void) {
        guard listener == nil else { return }
        let listener: AudioObjectPropertyListenerBlock = { _, _ in
            MainActor.assumeIsolated { changed() }
        }
        AudioObjectAddPropertyListenerBlock(
            AudioObjectID(kAudioObjectSystemObject), &address, .main, listener)
        self.listener = listener
    }
}
