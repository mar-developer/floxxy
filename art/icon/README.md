# Floxxy portrait icon

- **Mac app, macOS 14–27** — Copy `mac/Floxxy.icns` to `Floxxy.app/Contents/Resources/`. In `Contents/Info.plist`, set [CFBundleIconFile](https://developer.apple.com/documentation/bundleresources/information-property-list/cfbundleiconfile) to `Floxxy.icns`.
- **Mac menu bar** — Copy `mac/FloxxyTemplate.png`, `mac/FloxxyTemplate@2x.png` and `mac/FloxxyTemplate@3x.png` into the same Resources folder. Load `FloxxyTemplate` as an 18 × 18 pt `NSImage` and set [isTemplate](https://developer.apple.com/documentation/appkit/nsimage/istemplate) to `true` so the system tints it.
- **Windows app** — Embed `windows/Floxxy.ico` as the application icon.
- **Windows tray** — Embed `windows/TrayLight.ico` for a light taskbar (black mark) and `windows/TrayDark.ico` for a dark taskbar (white mark). Select the size for the current DPI. Each tray file includes 16, 20, 24, 32, 40, 48 and 64 px. The app icon also includes 256 px.

## Rebuild

On a Mac with the Xcode command line tools, run `swift art/icon/source/build.swift` from the repository root. It uses Core Graphics, Image I/O and `iconutil` to rebuild all outputs in place.

`source/Ruby.png` is the transparent portrait layer rendered from the Rhode Island Red hen in the core. The Swift source adds the sky background to make the square 1024 px `Portrait.png` master. It draws the smaller icons through 32 px and the menu and tray silhouettes separately for legibility.

The icon artwork, including its source drawings and exports, is covered by [LICENSE-ART.md](../../LICENSE-ART.md).
