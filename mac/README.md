# The Mac app

A thin layer around the core: it shows the core's pictures, reads the mouse, plays the sounds and offers the controls. What it may and may not do is in [docs/ARCHITECTURE.md](../docs/ARCHITECTURE.md), and how it talks to the core is in [docs/CORE-INTERFACE.md](../docs/CORE-INTERFACE.md).

`FloxxyCore` puts the Rust core behind the `Sim` protocol, and `Sources/Floxxy/main.swift` is the only place that says which core is used.

## Build and check

```sh
scripts/build-core.sh      # the Rust core; again after every change to it
swift test                 # the unit tests; nothing appears on screen
scripts/build-app.sh       # makes build/Floxxy.app, and the tool that measures it
build/Floxxy.app/Contents/MacOS/Floxxy --self-test   # everything but the screen
open build/Floxxy.app      # the real thing, in the menu bar
```

`ScreenTest` starts the real app, moves the pointer, clicks, types and takes screenshots. It takes over the mouse, so it refuses to run anywhere but on GitHub's machines. The checks there now cover Windows only, so for now nothing runs it.

A hen lays an egg after a minute of rest, and it hatches a minute later. While she sleeps on, a second and a third follow, each a minute after the last one hatched. For the screen test, `scripts/build-app.sh --quick-rest` makes a separate copy, `build/quick/Floxxy.app`, where the three hatch after about 40, 60 and 80 seconds. A name after it, as in `--quick-rest quick-next`, puts the copy in `build/quick-next` instead. The self-test fails if the real app was built that way.

## Measure

What the app costs is measured on a real Mac.

```sh
build/Floxxy.app/Contents/MacOS/Floxxy --measure   # the core and the app around it, nothing on screen
scripts/measure-live.sh                            # the whole app on your screen, while you use the mouse
```

The second one tells you what to do, one step at a time, and writes `build/live/results.txt`. It only looks: it never moves the pointer, clicks or types. Floxxy runs only as long as the tool does, even if the tool crashes.

## Package

`../scripts/package-mac.sh` builds the app and puts it in a `.dmg` with a shortcut to Applications. The result is in `build/package`.

| How it is run | What it makes |
| --- | --- |
| On its own | `Floxxy-ad-hoc.dmg`, for checking only. macOS blocks it on any Mac that downloads it. |
| With `--identity` and `--profile` | `Floxxy.dmg`, signed with a Developer ID, notarized by Apple and stapled. This is the one to publish. |

The top of the script says where the two come from. It never asks for a password, and it does not publish anything.

## Package for the Mac App Store

`../scripts/package-store-mac.sh` builds the same app with the `APP_STORE` switch and puts it in a `.pkg`. It uploads nothing unless you add `--upload`. The result is in `build/package`.

| How it is run | What it makes |
| --- | --- |
| On its own | `Floxxy-store-CHECK-ONLY-do-not-upload.pkg`, signed by nobody. The app in it is called "Floxxy Store Check" and has an ID of its own. |
| With `--sign-with-apple-account` | `Floxxy-App-Store.pkg`, signed for the App Store by Xcode. **It uses the Apple account in Xcode's settings and may add an App ID, a profile and certificates there**, so ask the owner first. |

The store copy differs from the free one in five ways: it runs in Apple's sandbox, it has no "Check for updates", it knows only `--version` and `--self-test`, it doesn't count mouse events or shortcut presses or keep a trace of the menu, and it carries what App Store Connect reads (`store/`, an asset catalog with the icon, and the keys Xcode writes into `Info.plist`).

**Never run a sandboxed build with Floxxy's real ID.** The first time such an app starts, macOS moves the free copy's settings file into the sandbox. That is meant for someone who buys it, and wrong on the Mac you work on. The script tests under the check ID for that reason.

That move takes the settings file as it is at that moment. macOS writes a change into the file some seconds after it was made, even if Floxxy quits at once. Whoever changes something in the free copy and opens the store copy seconds later can find the old setting there. It has to be set again.

**The SDK mark.** Both copies carry `sdk 14.0` in the program (`vtool -show-build`), although they are compiled with the newest SDK. SwiftPM doesn't tell the linker which SDK it is, and the linker then writes the oldest macOS the app runs on. macOS shows an app with that mark in its earlier style: another slider and size control, other window colours. `swift test` runs in a program of Apple's with a newer mark, so its pictures show the newer style, not the app's. The store script stops if the mark changes.

To run the tests as the store copy is built:

```sh
swift test --scratch-path build/store/tests -Xswiftc -DAPP_STORE
```

## Sounds and icons

The clips stay in the root's `sounds/` folder and the icons in `art/icon/`. The build script copies them into the app. A clip that is missing is skipped.

## Where things are

| Folder | What it does |
| --- | --- |
| `FloxxyKit/Core` | The interface to the core, in Swift |
| `FloxxyCore` | The Rust core, called through its C header |
| `FloxxyKit/App` | `Engine` is the app without menus and windows; `AppController` adds them |
| `FloxxyKit/Desktop` | Reading the mouse, and converting between macOS's coordinates and the core's |
| `FloxxyKit/Stepping` | When the core is stepped |
| `FloxxyKit/Pictures` | One see-through panel for each picture |
| `FloxxyKit/Windows` | The picker and About: the glass (`Glass`), how windows come and go (`Arrival`), colours and accessibility settings (`Look`) |
| `FloxxyKit/Menu` | The menu, its rows with a switch, slider or size control, and the shortcut |
| `FloxxyKit/Sound`, `Settings` | What they say |
| `FloxxyKit/SelfTest` | The self-test and the pretend screen, mouse and clock it uses |

## Permissions

Floxxy asks for none. It reads mouse events only, never keys; the one shortcut goes through `RegisterEventHotKey`, which hands the app that key press and nothing else. It never moves, hides or changes the pointer, and never goes online.
