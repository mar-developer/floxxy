# The explainer video

A 46-second narrated film for the website's second page. The real core draws
every bird, egg, feather and z. Nothing about the birds is animated by hand.

## Build

Install the pinned dependencies once from the repository root.

    cd video && npm ci && cd ..
    cargo fetch --locked --manifest-path web/video/Cargo.toml

Then build with an existing Chrome executable. The renderer uses local
files and a loopback server. It requires a browser path and the Rust
step uses the local Cargo cache.

    CHROME="/path/to/chrome" scripts/build-video.sh

It opens no window and plays no sound. It needs Node, Rust, FFmpeg with
libx264, cwebp, and about 1 GB of free disk space. It writes:

- `video/out/explainer/`: two 1920x1080 masters at 60 frames a second, a poster
  and a sheet of 24 frames. `floxxy-explainer.mp4` is the bare film.
  `floxxy-explainer-captions.mp4` is for use away from the website: the whole
  film at 82% of its size, with the captions in a band below it. Git ignores
  this folder.
- `web/video/demo.mp4` (1280x720) and `demo.webp`: the website's copy, with no
  words over the desktop.
- `web/video/demo.vtt` and `demo.words.json`: the captions, for the page to show
  outside the picture.

`web/video/demo.txt` describes the film for people who cannot see or hear it.
Edit it by hand when a shot changes.

The steps, in order:

| Step | File |
| --- | --- |
| Time the shots from the voice | `video/scripts/timing.mjs` |
| Film the birds as see-through pictures, with cues | `web/video/src/` |
| Mix and master the sound | `video/scripts/mix.mjs` |
| Put the picture together (Remotion, compositions `Explainer` and `Captioned`) | `video/src/`, `video/scripts/render.mjs` |

For single frames: `node video/scripts/render.mjs stills Explainer <folder> <frame> ...`
after the first two steps. For checks: `npm run check` in `video/`.

## Captions

`timing.mjs` writes both files from the voice's own times, in seconds of the
finished film, so they change with the voice and the cut.

- `demo.vtt` has 12 captions, one for each sentence, with their line breaks.
  Each stays until the next one starts. The last ends where the end card starts.
- `demo.words.json` has the film's `duration` and a list of `words`. Each word
  has its `text`, `start`, `end` and `cue`. The `cue` counts the captions in
  `demo.vtt` from 0. To light the word being spoken, light the last word whose
  `start` has passed.

## Voice

ElevenLabs, voice "Wade", model `eleven_v4`, generated 2026-12-29. It lives in
`public/voice/`: `narration.mp3` and `narration.words.json`, which has the
start and end of every line and word. To use another take, replace both files
and build again. The shots, captions and sounds follow the new times. The voice
is cut only between lines, and never stretched.

## Sound

The app's own clips from `sounds/`, played where the core cues them and lower
while the voice speaks. The crow, the egg and the hatching come after their
words. No music. The master is at -14 LUFS with a true peak under -1 dBTP.

## Desktop

`public/desktop/` is the made-up desktop from the AltNav website, without its
wheel, name, logo or site copy. The desktop and mock apps are the same
author’s original work, reused here with permission. The source folder
has no separate licence file. The two fonts retain their own OFL notices.
To copy the desktop again:

    node video/scripts/sync-desktop.mjs <the AltNav site's public folder>

`public/desktop/sources.json` has each source file and its SHA-256. The script
makes these changes:

- an egg stands in for the site's own mark in the menu bar and on the taskbar
- the made-up page's address is `fieldnotes.example`
- Geist stands in for each system's own font
- comments are removed

It stops if it finds a home folder, an e-mail or a real web address.

## Look

- Lettering: the farm page's cut-out letters (`web/letters.mjs`), Schibsted
  Grotesk for captions, names and the end card, and Geist on the desktop. Both
  fonts are under the Open Font License, with the licence beside each file.
- Colours: ink `#35291f`, orange `#ffb332`, rust `#a44820`, cream `#fffbed`,
  sky `#bde8fb`, plank `#bd8548`.
- The desktop is a small laptop's, 1280 by 720 points, and fills the frame at 1.5
  pixels a point. The birds are the app's Large size, drawn at the same scale.
- The frame never moves: no zoom, pan, sway or crop. Only the birds, the pointer
  and the windows do. Bring the action to an open part of the desktop instead.

## Shots and joins (take A)

| Shot | Starts | What happens |
| --- | --- | --- |
| 1 | 0.00 | Ruby walks in from the display next door and crosses the screen |
| 2 | 5.83 | she runs, then flies |
| 3 | 10.35 | six chickens with their names, from all four breeds |
| 4 | 15.87 | Ruby settles; Onyx sleeps, then crows |
| 5 | 23.65 | an egg, then a chick |
| 6 | 30.00 | three chicks follow her round the page and along the screen |
| 7 | 34.68 | clicks go through her to the Dock and the page |
| 8 | 38.75 | the Windows desktop |
| 9 | 41.93 | end card |

The bird layer is joined at these times. Each is a blend of three frames, or a
plain cut where it says so.

| Time | Join |
| --- | --- |
| 10.35, 11.27, 12.18, 13.12, 14.03, 14.95 | one chicken becomes the next |
| 16.37 | Ruby's wait before she settles |
| 18.22 | Ruby becomes Onyx, asleep |
| 23.65 | Onyx becomes Ruby |
| 24.47 | the wait before the egg |
| 26.40 | the wait before the hatching |
| 30.00 | six minutes of rest later (plain cut) |
| 41.93 | the end card (plain cut, behind the card) |

At 38.75 only the desktop is cut. The birds and the pointer run on through it.

Waits are stepped in full and left out. The renderer stops if an egg, a
hatching, settling or sleep comes at another time than the narration says.

## Notes from reviews

- Mar, on the second cut: no zooming in on the chicken, and the captions go
  outside the picture so the whole screen shows.
- A calm pace, and about one idea a line.
- No labels about shortened waits. The voice already says "a minute".
- No bird may stay see-through. Blend a join over three or four frames at most.
- Keep pale birds over the picture, the wallpaper or the Dock, not over white.
- In line 6 she and the chicks keep moving for the whole line.
- Do not dissolve between the two desktops. Every window doubles.

## Remotion's licence

Version 4.0.550. Its free licence covers an individual, and a company of up to
three people, for commercial and other videos. It does not allow selling or
relicensing a changed Remotion. Check it again before a larger company builds
this video, and when moving to version 5.
