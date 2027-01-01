import Carbon.HIToolbox

/// The one keyboard shortcut that works while other apps are in front.
nonisolated public struct HotKeyCombo: Equatable, Sendable {
    /// The letter, as it is printed on the user's keyboard.
    public var letter: Character

    /// Control, Option and Command together with F, for Floxxy. All three at
    /// once is a combination apps leave to the user, and macOS itself has no
    /// shortcut on this one.
    public static let standard = HotKeyCombo(letter: "f")

    /// Where the letter sits on the current keyboard layout. A shortcut is
    /// registered by the key's position, and that differs between layouts.
    @MainActor var keyCode: UInt32 {
        KeyboardLayout.keyCode(for: letter) ?? UInt32(kVK_ANSI_F)
    }

    public var carbonModifiers: UInt32 { UInt32(controlKey | optionKey | cmdKey) }
}

/// Registers the shortcut with macOS.
///
/// This is `RegisterEventHotKey`, which hands over that one key press and
/// nothing else, so it needs no permission. It is still the only call that
/// does this; watching key presses any other way needs one.
public final class HotKey {
    #if !APP_STORE
        public private(set) var pressCount = 0
    #endif
    public var isRegistered: Bool { reference != nil }

    private let combo: HotKeyCombo
    private let action: () -> Void
    private var reference: EventHotKeyRef?
    private var handler: EventHandlerRef?

    public init(_ combo: HotKeyCombo, action: @escaping () -> Void) {
        self.combo = combo
        self.action = action
    }

    /// False when macOS turns the shortcut down.
    @discardableResult
    public func register() -> Bool {
        guard reference == nil else { return true }
        installHandler()
        let id = EventHotKeyID(signature: 0x464C_5859 /* FLXY */, id: 1)
        let status = RegisterEventHotKey(
            combo.keyCode, combo.carbonModifiers, id, GetEventDispatcherTarget(), 0, &reference)
        if status != noErr { reference = nil }
        return status == noErr
    }

    public func unregister() {
        if let reference { UnregisterEventHotKey(reference) }
        reference = nil
    }

    private func pressed() {
        #if !APP_STORE
            pressCount += 1
        #endif
        action()
    }

    private func installHandler() {
        guard handler == nil else { return }
        var kind = EventTypeSpec(
            eventClass: OSType(kEventClassKeyboard), eventKind: UInt32(kEventHotKeyPressed))
        // This object lives as long as the app, so it can be passed unretained.
        InstallEventHandler(
            GetEventDispatcherTarget(),
            { _, _, context in
                guard let context else { return OSStatus(eventNotHandledErr) }
                let address = UInt(bitPattern: context)
                MainActor.assumeIsolated {
                    guard let pointer = UnsafeRawPointer(bitPattern: address) else { return }
                    Unmanaged<HotKey>.fromOpaque(pointer).takeUnretainedValue().pressed()
                }
                return noErr
            }, 1, &kind, Unmanaged.passUnretained(self).toOpaque(), &handler)
    }
}

enum KeyboardLayout {
    /// The key that types `letter` on the current layout, or on the closest
    /// Latin one if the current layout has no Latin letters.
    static func keyCode(for letter: Character) -> UInt32? {
        guard
            let source = TISCopyCurrentASCIICapableKeyboardLayoutInputSource()?.takeRetainedValue(),
            let property = TISGetInputSourceProperty(source, kTISPropertyUnicodeKeyLayoutData)
        else { return nil }
        let data = Unmanaged<CFData>.fromOpaque(property).takeUnretainedValue()
        guard let bytes = CFDataGetBytePtr(data) else { return nil }
        return bytes.withMemoryRebound(to: UCKeyboardLayout.self, capacity: 1) { layout in
            (UInt16(0)..<50).first { typed(by: $0, on: layout) == String(letter) }.map(UInt32.init)
        }
    }

    private static func typed(by key: UInt16, on layout: UnsafePointer<UCKeyboardLayout>) -> String?
    {
        var deadKeys: UInt32 = 0
        var length = 0
        var characters = [UniChar](repeating: 0, count: 4)
        let status = UCKeyTranslate(
            layout, key, UInt16(kUCKeyActionDown), 0, UInt32(LMGetKbdType()),
            OptionBits(kUCKeyTranslateNoDeadKeysBit), &deadKeys, characters.count, &length,
            &characters)
        guard status == noErr, length > 0 else { return nil }
        return String(utf16CodeUnits: characters, count: length)
    }
}
