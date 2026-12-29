# How Floxxy is put together

Floxxy is a chicken that chases your pointer on Mac and Windows. The words used here (pointer, chase, chicken, body, breed, rig, and the behaviour names) are defined in `GLOSSARY.md`. The reasons behind the big choices are in `docs/adr/`.

## The parts

| Folder | Language | What it is |
| --- | --- | --- |
| `core/` | Rust | The chicken: rig, motion, behaviours, drawing. Crate `floxxy-core`. |
| `chickens/` | Data | The three bodies, four breeds and twelve names. Not MIT; see `LICENSE-ART.md`. |
| `studio/` | Rust | A command-line tool that draws turnarounds and test pictures from the core, with no window. Crate `floxxy-studio`. |
| `mac/` | Swift | The Mac app around the core. |
| `windows/` | Rust | The Windows app around the core, and its installer. Crate `floxxy-windows`. |
| `web/` | Rust built for the browser, plus one HTML page | The page with a live chicken. |
| `sounds/` | Audio | The sound clips. Not MIT; see `LICENSE-ART.md`. |

## The one rule

**All chicken logic lives in the core.** The Mac and Windows apps hold none. If a chicken behaves differently on the two systems, that is a bug in an app, never a design choice.

## What the core does

The core is a simulation that is stepped from outside. It never opens a window, reads the pointer, plays a sound, reads a clock or touches a file. Everything it needs is handed to it, and everything it produces is handed back.

Each tick, the app gives the core:

- the time since the last tick
- where the pointer is, in desktop points with the origin at the top left of the main screen and y pointing down
- which buttons are down, how far the wheel scrolled, and whether a drag is under way
- the rectangles of the screens

The core gives back:

- **a picture**: a small block of pixels with see-through background, plus where on the desktop it belongs. The app's only job is to put that picture in a window at that spot.
- **cues**: short messages such as "play the cluck" that the app turns into sound.
- **a hint** for how soon it wants the next tick. A sleeping chicken asks for fewer ticks than a running one.

Settings (which chicken, what size, sounds on or off) are set on the core by the app. Saving them to disk is the app's job.

The core must work with more than one chicken, even though the first version only ever makes one. Nothing in it may assume a single chicken.

## Same result everywhere

The same inputs must give the same pictures on a Mac, on Windows and in the browser, because that is how Windows is checked without seeing it.

- No clock, no system random numbers, no threads inside the core. Randomness comes from a seeded generator that is part of the state.
- Maths that can differ between processors or systems (sine, cosine, square root and friends) goes through one portable implementation, not the system's.
- Nothing may depend on the order of a hash map.
- Tests compare pictures against stored ones. The stored pictures are made once and must match on every system.

## Drawing

A chicken is a 3D skeleton with rounded volumes on its joints. It is seen from above at a fixed tilt with no perspective, and filled with flat colour by the core itself, on the processor. There are no stored animation frames and no graphics card code.

The picture is small (the chicken and its shadow, with a margin), so drawing it is cheap, and the apps only move a small window around.

## The apps

Each app does the same short list of jobs and nothing else:

1. Show the core's picture in a borderless, see-through window that stays above other windows and lets every click through to whatever is underneath.
2. Read the pointer, buttons and wheel without asking the user for any permission, and pass them to the core.
3. Turn cues into sound.
4. Offer the controls: pick a chicken, size, sounds and volume, pause, the hotkey, start at login, About, Quit. The picker shows chickens drawn by the core.
5. Save and load the settings.

Floxxy **never hides, replaces or moves the system pointer**, on either system.

The Mac app talks to the core through a small C interface. The Windows app is Rust and uses the core directly. The page uses the core built for the browser.

## Testing without a screen

- The core is tested by feeding it scripted pointer paths and checking its state, its cues and its pictures.
- Each app has a self-test mode that runs everything except the on-screen window.
- Tests that do show a window run only when someone asks for them, never by default.

## Licences

Code is MIT (`LICENSE`). Everything in `chickens/` and `sounds/`, the app icon and the Floxxy name are not; see `LICENSE-ART.md`. Keep art and sound files inside those folders so the split stays clear. No code, art, motion or sound comes from Cat Cursor or any app based on it.
