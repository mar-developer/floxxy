import SwiftUI

enum Links {
    static let privacy = URL(string: "https://floxxy.reymar.app/privacy")!
    // The App Store updates its own copy. The website offers the free one and a
    // coffee, which Apple doesn't want a paid app to lead to.
    #if !APP_STORE
        static let page = URL(string: "https://floxxy.reymar.app")!
        static let releases = URL(string: "https://github.com/mar-developer/floxxy/releases")!
    #endif
}

struct AboutView: View {
    static let previewPoints: CGFloat = 118
    /// Less than the box: the core leaves a margin around the bird.
    private static let previewRoom: CGFloat = 100

    let version: String
    let model: PickerModel
    let player: PreviewPlayer
    let options: DisplayOptions
    /// Opens a page in the user's browser. Floxxy itself never goes online.
    let open: (URL) -> Void

    var body: some View {
        VStack(spacing: 0) {
            PreviewView(id: model.current, player: player)
                .frame(width: Self.previewPoints, height: Self.previewPoints)
                .frame(height: Self.previewRoom)
                .onHover { player.point(at: model.current, $0) }
                .padding(.bottom, 6)
            Text("Floxxy").font(.title.weight(.semibold))
            Text("Version \(version)")
                .foregroundStyle(.primary.opacity(options.increasesContrast ? 1 : Look.quietText))
                .padding(.top, 3)
            Text("Made by reymar.app").padding(.top, 12).padding(.bottom, 16)
            VStack(spacing: 8) {
                #if !APP_STORE
                    Button("floxxy.reymar.app") { open(Links.page) }
                    Button("Check for updates") { open(Links.releases) }
                #endif
                Button("Privacy") { open(Links.privacy) }
            }
            .buttonStyle(SheetButtonStyle(options: options))
        }
        .padding(.top, GlassWindow.titleBarHeight)
        .padding(.horizontal, 22)
        .padding(.bottom, 20)
        .frame(width: 286)
        .fixedSize()
    }
}
