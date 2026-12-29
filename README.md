# Floxxy

Floxxy is a free desktop app for Mac and Windows, still in development. A chicken chases your mouse pointer around the screen. It is a passion project by [reymar.app](https://reymar.app).

## Installing on Windows

When a Windows release is available, download `Floxxy-Setup-x64.exe` from [Floxxy releases](https://github.com/mar-developer/floxxy/releases). Run it on Windows 10 or 11. It installs for your account and adds Floxxy to the Start menu.

The installer is unsigned. [Microsoft Defender SmartScreen](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/smartscreen-reputation) may say **Windows protected your PC**. If you trust the download, look for **More info**, then **Run anyway**. We still need to confirm the **More info** label on a real PC. [Smart App Control](https://support.microsoft.com/en-us/windows/smart-app-control-frequently-asked-questions-285ea03d-fa88-4d56-882e-6698afdb7003) can block the installer or Floxxy itself. It has no per-app exception. Leave your protection on.

**Start with Windows** is off on first install. You can change it in setup or from the tray icon by the clock. If you disabled Floxxy in Task Manager, turn it back on in **Settings → Apps → Startup**.

Before updating or uninstalling, choose **Quit** from the tray icon. To uninstall, find Floxxy under **Settings → Apps** and choose **Uninstall**. This removes your saved chicken, size and volume, including preferences shared with a portable copy.

## Building it

You need [rustup](https://rustup.rs). It reads `rust-toolchain.toml` and fetches the right version of Rust the first time you run `cargo`. The Mac app also needs Xcode 16 or newer. On Windows, rustup will ask you to install the Visual Studio C++ build tools if you do not have them.

Build and test the Rust parts, on Mac or Windows:

```sh
cargo test --workspace
```

Build the Mac app:

```sh
cd mac
swift build
```

Build the Windows app, on Windows:

```sh
cargo build -p floxxy-windows
```

If you installed rustup with Homebrew on an Apple silicon Mac and `cargo` is not found, run `source scripts/env.sh` first.

## Finding your way around

The Rust code in `core/` draws and animates the chickens. The Mac app in `mac/` and the Windows app in `windows/` display them and handle input and settings. [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) explains how the parts are meant to fit together, and [GLOSSARY.md](GLOSSARY.md) says what the words mean.

## Licences

There are two.

- The code is under the [MIT licence](LICENSE). Learn from it, change it, build your own desktop pet with it.
- The chickens, the sounds, the app icon and the Floxxy name are not. All rights to those are reserved; see [LICENSE-ART.md](LICENSE-ART.md).
