import AppKit
import SwiftUI

/// The look shared by Floxxy's windows and menu: neutral fills on one sheet
/// of glass, and one accent colour for what is chosen or on.
enum Look {
    /// The red of the comb, the only colour of our own. White text goes on it.
    static let accent = NSColor(srgbRed: 200 / 255, green: 55 / 255, blue: 43 / 255, alpha: 1)

    /// Behind everything on the glass, so that text stays easy to read over any
    /// desktop: a dark window over a light one, and the other way round.
    static let tint = NSColor(name: nil) { appearance in
        appearance.isDark
            ? NSColor(srgbRed: 34 / 255, green: 35 / 255, blue: 38 / 255, alpha: 0.66)
            : NSColor(srgbRed: 247 / 255, green: 246 / 255, blue: 243 / 255, alpha: 0.5)
    }
    /// Black or white, for the neutral fills. Not the text colour: glass mixes
    /// that with what is behind it, and a faint fill of it can't be seen.
    static let ink = NSColor(name: nil) { $0.isDark ? .white : .black }

    /// How strongly the ink shows in each neutral fill.
    static let chosen = 0.1
    static let hovered = 0.055
    static let button = 0.1
    static let pressed = 0.15
    static let line = 0.12
    /// Quieter text. The system's secondary colour gets too faint on glass.
    static let quietText = 0.72

    /// Settles in about 0.3 seconds and never overshoots.
    static let slide = Animation.spring(duration: 0.28, bounce: 0)
    static let fade = Animation.easeOut(duration: 0.15)
}

extension NSAppearance {
    var isDark: Bool {
        let dark: [NSAppearance.Name] = [.darkAqua, .accessibilityHighContrastDarkAqua]
        return bestMatch(from: dark + [.aqua, .accessibilityHighContrastAqua])
            .map(dark.contains) ?? false
    }
}

extension Color {
    static let accent = Color(nsColor: Look.accent)
    static let ink = Color(nsColor: Look.ink)
}

/// What the user asked macOS for in Accessibility › Display.
@Observable
final class DisplayOptions: NSObject {
    private(set) var reducesTransparency: Bool
    private(set) var increasesContrast: Bool
    private(set) var reducesMotion: Bool

    /// Glass would get in the way, so windows get a solid surface.
    var isSolid: Bool { reducesTransparency || increasesContrast }

    /// Fixed answers, for tests and pictures.
    init(reducesTransparency: Bool = false, increasesContrast: Bool = false, reducesMotion: Bool = false)
    {
        self.reducesTransparency = reducesTransparency
        self.increasesContrast = increasesContrast
        self.reducesMotion = reducesMotion
    }

    /// The user's own answers, kept up to date.
    static let system: DisplayOptions = {
        let options = DisplayOptions()
        options.read()
        NSWorkspace.shared.notificationCenter.addObserver(
            options, selector: #selector(read),
            name: NSWorkspace.accessibilityDisplayOptionsDidChangeNotification, object: nil)
        return options
    }()

    @objc private func read() {
        let workspace = NSWorkspace.shared
        reducesTransparency = workspace.accessibilityDisplayShouldReduceTransparency
        increasesContrast = workspace.accessibilityDisplayShouldIncreaseContrast
        reducesMotion = workspace.accessibilityDisplayShouldReduceMotion
    }
}

/// A plain button on the glass. SwiftUI shows it pressed the moment the mouse
/// button goes down, acts on release, and lets go if the pointer leaves first.
struct SheetButtonStyle: ButtonStyle {
    let options: DisplayOptions
    @State private var isHovered = false

    func makeBody(configuration: Configuration) -> some View {
        let shape = RoundedRectangle(cornerRadius: 8, style: .continuous)
        configuration.label
            .fontWeight(.medium)
            .frame(maxWidth: .infinity, minHeight: 32)
            .background(Color.ink.opacity(fill(configuration.isPressed)), in: shape)
            .overlay {
                if options.increasesContrast { shape.strokeBorder(.primary, lineWidth: 1) }
            }
            .contentShape(shape)
            .scaleEffect(configuration.isPressed && !options.reducesMotion ? 0.97 : 1)
            .animation(.easeOut(duration: 0.1), value: configuration.isPressed)
            .onHover { isHovered = $0 }
    }

    private func fill(_ isPressed: Bool) -> Double {
        if isPressed { return Look.pressed }
        return isHovered ? Look.button + 0.03 : Look.button
    }
}
