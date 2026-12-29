# One shared core in Rust, with a thin native layer per system

The chicken is written once: the rig, its motion, the behaviours and the drawing live in a shared core written in Rust, which turns pointer input into finished pictures. Each system gets a thin native layer around it (Swift on Mac, Rust on Windows) that owns only the see-through window, reading the pointer, the menu bar or tray icon, settings, sounds playback and start at login. Mar chose this on 2026-12-28. The chicken is most of the work and Windows is the system we can test least, so the part that matters most must be the same code on both and testable without a screen.

## Considered options

- Two fully native apps with the chicken written twice, which is what every Cat Cursor remix does: simpler apps, but the two drift apart and each motion bug has to be found twice.
- One web-technology app (Tauri or Electron): fastest to write, but heavy. One remix measured 543.1 MiB of private memory with a web view and 9.4 MiB after going native.

## Consequences

- Two languages in one repo, Rust and Swift, and a narrow boundary between the core and each native layer that has to stay small and stable.
- The core never touches a window, the pointer or the system. It can be tested on any machine by feeding it pointer positions and comparing the pictures it draws.
- The native layers hold no chicken logic. If a behaviour differs between Mac and Windows, that is a bug in a native layer, not a design choice.

## Amendment, same day

The Windows layer was first agreed as C#. It was changed to Rust: C# for Windows cannot be compiled on the Mac where Floxxy is developed, so every mistake would surface only after a push, while Rust code for Windows can be compile-checked on the Mac first. It also makes the Windows app a single `.exe` with no runtime to install. The cost is that the tray menu and the picker window are written by hand against the Windows API.
