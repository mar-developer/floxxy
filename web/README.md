# Floxxy on the web

Run `scripts/build-web.sh` from the repo root with the pinned Rust toolchain,
the `wasm32-unknown-unknown` target, Node 22 or newer, FFmpeg with libmp3lame
and `cwebp`. No npm install or network access is needed once the tools and
Cargo dependencies are present.

- Serve `target/web/` over HTTP. For example, run
  `python3 -m http.server --bind 127.0.0.1 --directory target/web`.
  All assets use relative URLs, so a subdirectory works too.
- Open `target/web-bold.html` directly for the whole farm in one file. This
  copy includes Lenis, the font and their licences, the WebAssembly module
  and all eight sounds, plus the poster, film and subtitles. It permits inline scripts
  and styles. The served site uses local files and a hash for the inline font rule.
- The separate motion demo still builds with `scripts/build-try.sh`.

## Browser support

Both versions build the core at optimisation level 3 with Wasm SIMD. The live page targets Safari 16.4+, Chrome 108+
and Firefox 113+. These floors follow support for
[SIMD](https://caniuse.com/wasm-simd),
[gzip decompression](https://github.com/mdn/browser-compat-data/blob/main/api/DecompressionStream.json),
[small viewport units](https://caniuse.com/viewport-unit-variants) and
[Wasm under the content policy](https://github.com/mdn/browser-compat-data/blob/main/http/headers/Content-Security-Policy.json).
If a required feature is missing or a frame fails, the stills remain.

## How it works

`src/lib.rs` exposes independent simulations from `floxxy-core` to the browser.
`yard.js` passes passive pointer and scroll samples into Quick rest, positions
one transparent canvas per picture, and schedules the next draw from
`next_in`. Sound starts off. The first opt-in fetches compressed copies of
the original clips and each cue supplies its own gain.

**Try me** below the gate’s tagline turns on the same Sound switch as the monitor.
The chosen bird leads with its own call, a peck and a flap. Birds of the
same breed join for the other calls. `calls.js` uses a separate Quick
simulation so a guest never replaces the selection. Each press cuts the
previous sound short. Pause and Sound off both end the sample. A paused
farm or reduced motion gives a still pose with the requested sound.

`bold.js` gives the six hand-drawn SVG letters a round collision hull each.
A click or Enter tosses a letter. In the sideways walk, a finger can
pull a letter vertically to throw it or swipe across it to keep walking.
`model.js` projects the garden, barn and fruit trees
from two ground axes and height. `coop.mjs` uses the same projection to
draw two houses at build time. Each sign is a link when its file is available and
a focusable button with `aria-disabled="true"` and no action while pending.
The live bird moves through their depth
order as her feet cross their bases. The corn interaction slows the click
peck briefly and scatters kernels on the core's own contact cue.
Each garden action works from a button as well as a gesture. The barn door and the
butterfly guide the visitor's own bird. `scenes.js` runs independent
simulations for the feeding pair, the roaming chicks and Night. They stop stepping when hidden or out of view. Night advances
through 29.8 seconds of Quick rest at low resolution before the first draw.
A cheep reveals a chick constellation. The scene stops after a single hatch.
When the pointer moves, hens start with two real core hatchlings. The third
can hatch during quiet play. Independent pairs of catalogue chicks take
short walks in the daytime stops, peck and react to a nearby pointer.
The family and roaming chicks sort separately against the model.

`walk.js` lays the flock out as one long yard. One number from 0 to 1, the
visitor's place in it, sets the position of the ground, hills, clouds, sun
and nightfall. Only the birds' own small acts are timed. Where the page scrolls
itself, the yard holds still and scrolling down walks along it. The same scroll position moves the whole farm between stops.
One full-width SVG carries the horizon, path and sky under the route.
`art.mjs` supplies both the live shapes and the script-free barn. The flock
uses a row to swipe in very short windows and full-height embeds. Reduced motion, or no script, gives a
plain grid. Scroll timelines move the layers where the browser has them,
and the scroll listener does it elsewhere. The twelve birds share one extra
simulation, and each does one small thing when first seen. They are posed as
they come near, and an act that leaves the view is over.

The held yard moves by transform, so its box also has room to scroll. When
the browser scrolls that box to show something, such as a match for Find,
the page walks there instead. The row keeps its sideways place in the
history entry, which the browser doesn't do by itself.

[Lenis](https://github.com/darkroomengineering/lenis) 1.3.32 smooths the
wheel, and is the only smoothing on the page. It is the one library here,
kept unchanged with its licence in `vendor/lenis/`. The page drives it from
its own frame loop, which rests when nothing moves. It leaves touch scrolling to the browser and never starts in frames or
with reduced motion, and the yard works without it.

`build.mjs` runs that same module to get names, breed groups, the share
picture and the stills used before loading or without JavaScript or Wasm.
The picker uses native radio buttons. Its stills and turns use one scale for
the whole flock. Reduced motion starts with a still beside the headline.
Night waits for a request in that setting. On touch screens the live hen
fades over reading areas. Taps register on release so visitors can scroll
from open ground.

## Narrated desktop demo

The second stop shows a still of Ruby and her chicks. The 46-second film
keeps the whole desktop in view with narration and bird calls. The
served page loads the 2.77 MB MP4 and subtitles at 60% visibility
for autoplay or on a direct press while the film is in view.
The single-file edition embeds them for offline use.

Serve `demo.vtt` as `text/vtt`. A hidden metadata track supplies the text
below the monitor’s stand. The cream background disappears with the
text, leaving room for two lines throughout. The page highlights
the current word using `demo.words.json` and the film clock. Without
word timings the same subtitles appear in plain text. Screen readers
get the full description once, without word-by-word announcements.

Sound starts off. **Play with sound** starts the narration from the
beginning and enables the farm’s Sound switch. After that, either switch
changes both the narration and farm sounds without rewinding. The monitor
has its own Pause. The page’s Pause, leaving the stop or hiding the tab
also pauses the film. With reduced motion the poster stays until the
visitor presses Play or Play with sound. Playing the film alone leaves
the rest of the farm still.

`scripts/build-video.sh` builds `video/demo.mp4` and its poster
`video/demo.webp` off screen. The program in `video/src` steps the real core
and films the birds, and the Remotion project in the repository's own `video/`
folder adds the desktop and voice. The script also exports the lines and
word timings from the narration. [VIDEO.md](../video/VIDEO.md) explains
each step. `video/demo.txt` describes the film for people who cannot see or
hear it. The page build only needs the finished files.

## Site address and downloads

Set `FLOXXY_SITE_URL` to the public HTTPS address of the page, including
its folder. The canonical link and social previews use this address in
both editions. It defaults to `https://floxxy.reymar.app/`. For GitHub
Pages, run `FLOXXY_SITE_URL=https://mar-developer.github.io/floxxy/ scripts/build-web.sh`.

The build copies `web/share.png` into the site. To redraw it, set
`FLOXXY_SHARE_CHROME` to a local Chrome executable for one build. For
example, on macOS run this from the repo root.

```sh
FLOXXY_SHARE_CHROME="/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" scripts/build-web.sh
```

`web/share.mjs` arranges the title cutouts, farm scenery, local typeface
and six fixed poses from the core. Chrome renders the scene headlessly
at twice the output size. FFmpeg reduces it to 1200 × 630. Check the
picture at 400 px wide and in a centred square before committing the PNG.

For a build with local installers, set `FLOXXY_INSTALLERS` to a folder
containing `Floxxy-ad-hoc.dmg` and `Floxxy-Setup-x64.exe`, then run
`scripts/build-web.sh`. The builder copies just those two files to
`target/web/download/`, measures their byte counts and writes
`SHA256SUMS` there. Both files must be present and nonempty. The version
on the signs defaults to 0.1.0 for these installers. Check the version,
requirements and first-open instructions whenever replacing them.

Without that variable, the Mac and Windows entries in `build.mjs` control
the signs separately. Set a GitHub release `tag`, asset `file`, size in
`bytes`, and `released: true` to publish a link. Supply `version` for a
different app version. Missing release fields fail the build. Each release
must also carry a `SHA256SUMS` file, because the page links to it. The
single-file edition always follows the release switches. Unset
`FLOXXY_INSTALLERS` and rebuild to clear locally staged installers.

The coffee sign between the two houses uses the public link in
`build.mjs`. Override it with `FLOXXY_COFFEE_URL` (HTTPS only). Set the
variable to the empty string to omit the link in both editions. The cup
is inline artwork. No request goes to the coffee site before a press.

The [Schibsted Grotesk](https://github.com/schibsted/schibsted-grotesk)
Latin variable WOFF2 subset comes from Google Fonts. The page uses 400 and
800. See [the SIL Open Font License](font/OFL.txt). The chicken drawings,
icon, sounds and name are covered by [LICENSE-ART.md](../LICENSE-ART.md).
