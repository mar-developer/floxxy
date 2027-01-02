# Floxxy

A chicken that lives on your desktop and chases your mouse pointer. Free, for Mac and Windows.

![Ruby the hen runs after the mouse pointer across a desktop and flies when it moves fast](docs/media/chase.gif)

**[Play with her in your browser](https://floxxy.reymar.app/)** · **[Download for Mac or Windows](https://github.com/mar-developer/floxxy/releases/latest)** · **[Watch the film with sound](https://floxxy.reymar.app/demo.mp4)** (46 seconds)

Floxxy is a passion project by [reymar.app](https://reymar.app). This is the first public build, version 0.1.0. The clips here come from the film on the web page, which plays on a made-up desktop.

## What she does

![A hen walks across the desktop with three chicks following her](docs/media/family.gif)

- Move, and she runs after your pointer. Move fast, and she flies.
- There are twelve chickens to pick from: hens, roosters and chicks, in four breeds.
- Stop for a while and she settles down. A rooster dozes off, then wakes with a crow.
- Leave a hen alone for a minute and she lays an egg. A minute later it hatches, or a few seconds after she runs off. She can raise up to three chicks, and they follow her everywhere.
- She never gets in your way: your clicks go straight through her.

## The web page

The [web page](https://floxxy.reymar.app/) is a small farm where the same chicken runs in your browser. Nothing to install.

| | | |
|---|---|---|
| ![The first screen of the page: a barn, the Floxxy name and Ruby with her chicks on the lane](docs/media/farm.jpg) | ![The flock stop, with a Rhode Island Red hen, rooster and chick to pick from](docs/media/flock.jpg) | ![Night at the coop, with Ruby asleep under a moon](docs/media/night.jpg) |

How the page is built is in [web/README.md](web/README.md).

## Getting Floxxy

Both files are on the [latest release](https://github.com/mar-developer/floxxy/releases/latest):

- **Mac:** `Floxxy-ad-hoc.dmg`, for macOS 14 or newer.
- **Windows:** `Floxxy-Setup-x64.exe`, for Windows 10 or 11.

Neither is signed with a paid developer certificate yet, so the first open takes an extra step. The release notes and the web page walk you through it.

## Installing on Windows

Download `Floxxy-Setup-x64.exe` from the [latest release](https://github.com/mar-developer/floxxy/releases/latest). Run it on Windows 10 or 11. It installs for your account and adds Floxxy to the Start menu.

The installer is unsigned. [Microsoft Defender SmartScreen](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/smartscreen-reputation) may say **Windows protected your PC**. If you trust the download, look for **More info**, then **Run anyway**. We still need to confirm the **More info** label on a real PC. [Smart App Control](https://support.microsoft.com/en-us/windows/smart-app-control-frequently-asked-questions-285ea03d-fa88-4d56-882e-6698afdb7003) can block the installer or Floxxy itself. It has no per-app exception. Leave your protection on.

**Start with Windows** is off on first install. You can change it in setup or from the tray icon by the clock. If you disabled Floxxy in Task Manager, turn it back on in **Settings → Apps → Startup**.

Before updating or uninstalling, choose **Quit** from the tray icon. To uninstall, find Floxxy under **Settings → Apps** and choose **Uninstall**. This removes your saved chicken, size and volume, including preferences shared with a portable copy.

## Try it locally

Install [rustup](https://rustup.rs) and the [web build tools](web/README.md). From the root of the repository, run

```sh
scripts/build-web.sh
```

Open `target/web-bold.html` directly or serve `target/web/` over HTTP. Sound starts off in both.

## Working on the code

Build the Windows app, on Windows:

```sh
cargo build -p floxxy-windows
```

If you installed rustup with Homebrew on an Apple silicon Mac and `cargo` is not found, run `source scripts/env.sh` first.

## Finding your way around

The Rust code in `core/` draws and animates the chickens. The Mac app in `mac/` and the Windows app in `windows/` display them and handle input and settings. The page in `web/` runs the same code in WebAssembly, and `video/` holds the film shown on it. [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) explains how the parts are meant to fit together, and [GLOSSARY.md](GLOSSARY.md) says what the words mean.

## Licences

The code uses the [MIT licence](LICENSE). All rights to the chickens, sounds, app icon and Floxxy name are reserved. See [LICENSE-ART.md](LICENSE-ART.md). The website includes [Lenis](web/vendor/lenis/LICENSE) under its own MIT licence.
