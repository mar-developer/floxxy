import AppKit

/// Moves the mouse and presses keys by posting events, as a person would.
/// Positions have their origin at the top left.
enum Hands {
    static var pointer: CGPoint { CGEvent(source: nil)?.location ?? .zero }

    static func move(to point: CGPoint) {
        post(.mouseMoved, at: point)
    }

    /// Moves in a straight line at 60 positions a second.
    static func glide(to end: CGPoint, seconds: Double) async {
        let start = pointer
        let count = max(1, Int(seconds * 60))
        for step in 1...count {
            let part = Double(step) / Double(count)
            move(
                to: CGPoint(
                    x: start.x + (end.x - start.x) * part, y: start.y + (end.y - start.y) * part))
            await pause(1.0 / 60)
        }
    }

    /// Down and straight up again, with nothing in between.
    static func click(at point: CGPoint) {
        post(.leftMouseDown, at: point)
        post(.leftMouseUp, at: point)
    }

    /// As long as a person holds the button.
    static func slowClick(at point: CGPoint) async {
        post(.leftMouseDown, at: point)
        await pause(0.12)
        post(.leftMouseUp, at: point)
    }

    /// Holds the button down on the way from one point to another.
    static func drag(from start: CGPoint, to end: CGPoint, midway: () async -> Void) async {
        post(.leftMouseDown, at: start)
        for step in 1...30 {
            let part = Double(step) / 30
            post(
                .leftMouseDragged,
                at: CGPoint(
                    x: start.x + (end.x - start.x) * part, y: start.y + (end.y - start.y) * part))
            await pause(1.0 / 60)
        }
        await midway()
        post(.leftMouseUp, at: end)
    }

    static func scroll(lines: Int32) {
        CGEvent(
            scrollWheelEvent2Source: nil, units: .line, wheelCount: 1, wheel1: lines, wheel2: 0,
            wheel3: 0)?.post(tap: .cghidEventTap)
    }

    /// Presses the modifier keys as keys of their own and lets go of them
    /// again. Only claiming they are down leaves macOS thinking so, and the
    /// next click is then a Command-click.
    static func press(_ key: CGKeyCode, _ modifiers: CGEventFlags = []) async {
        let held = modifierKeys.filter { modifiers.contains($0.flag) }
        var down: CGEventFlags = []
        for modifier in held {
            down.insert(modifier.flag)
            await post(modifier.key, isDown: true, down)
        }
        await post(key, isDown: true, down)
        await post(key, isDown: false, down)
        for modifier in held.reversed() {
            down.remove(modifier.flag)
            await post(modifier.key, isDown: false, down)
        }
    }

    private static let modifierKeys: [(flag: CGEventFlags, key: CGKeyCode)] = [
        (.maskControl, 59), (.maskAlternate, 58), (.maskCommand, 55),
    ]

    private static func post(_ key: CGKeyCode, isDown: Bool, _ flags: CGEventFlags) async {
        let event = CGEvent(keyboardEventSource: nil, virtualKey: key, keyDown: isDown)
        event?.flags = flags
        event?.post(tap: .cghidEventTap)
        await pause(0.03)
    }

    // Where these keys are on a US keyboard.
    static let fKey: CGKeyCode = 3
    static let zKey: CGKeyCode = 6
    static let wKey: CGKeyCode = 13
    static let returnKey: CGKeyCode = 36
    static let tab: CGKeyCode = 48
    static let escape: CGKeyCode = 53
    static let left: CGKeyCode = 123
    static let right: CGKeyCode = 124
    static let down: CGKeyCode = 125

    private static func post(_ type: CGEventType, at point: CGPoint) {
        CGEvent(
            mouseEventSource: nil, mouseType: type, mouseCursorPosition: point, mouseButton: .left)?
            .post(tap: .cghidEventTap)
    }
}

func pause(_ seconds: Double) async {
    try? await Task.sleep(for: .seconds(seconds))
}

/// Waits until something is true, for a few seconds at most.
func eventually(within seconds: Double = 5, _ condition: () -> Bool) async -> Bool {
    let end = Date.now.addingTimeInterval(seconds)
    while Date.now < end {
        if condition() { return true }
        await pause(0.05)
    }
    return condition()
}
