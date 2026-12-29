import AppKit

/// Ruby's silhouette, from art/icon at the top of the repository. The build
/// script puts it in the app.
enum MenuBarIcon {
    static let image = load(from: .main)

    static func load(from bundle: Bundle) -> NSImage? {
        let image = bundle.image(forResource: "FloxxyTemplate")
        image?.size = NSSize(width: 18, height: 18)
        // macOS draws it dark or light to suit the menu bar.
        image?.isTemplate = true
        image?.accessibilityDescription = "Floxxy"
        return image
    }
}
