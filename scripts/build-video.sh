#!/bin/sh
# Build the narrated explainer off screen. For the website, in web/video: the film
# with no words in it, its poster, and its captions as demo.vtt and
# demo.words.json. In video/out/explainer: two full-size masters, one bare and
# one with the captions in a band below the desktop. The real core draws the
# birds, Remotion puts the picture together and FFmpeg mixes the sound.
# Needs Node, FFmpeg with libx264, and cwebp. See video/VIDEO.md for dependencies.
# Opens no window and plays no sound. CHROME names the headless Chrome to use.
set -eu
cd "$(dirname "$0")/.."
. scripts/env.sh
: "${CHROME:?names no headless Chrome}"
birds=video/public/birds out=video/out/explainer
rm -rf "$birds"
mkdir -p "$out" video/work
node video/scripts/timing.mjs video/public/voice/narration.words.json "$birds" web/video
cargo run --offline --locked --release --manifest-path web/video/Cargo.toml \
    --target-dir "${CARGO_TARGET_DIR:-target}/video" -- "$birds/plan.txt" "$birds"
node video/scripts/mix.mjs video/work/sound.wav
node video/scripts/render.mjs film Explainer video/work/film.mp4
node video/scripts/render.mjs film Captioned video/work/captioned.mp4

# finish <picture> <width> <crf> <audio rate> <file>
finish() {
    ffmpeg -loglevel error -y -i "$1" -i video/work/sound.wav \
        -map 0:v -map 1:a -vf "scale=$2:-2:flags=lanczos" \
        -c:v libx264 -preset slow -crf "$3" -profile:v high -pix_fmt yuv420p \
        -color_primaries bt709 -color_trc bt709 -colorspace bt709 -color_range tv \
        -g 240 -flags:v +bitexact -c:a aac -b:a "$4" -flags:a +bitexact \
        -map_metadata -1 -map_chapters -1 -fflags +bitexact \
        -movflags +faststart "$5"
}
finish video/work/film.mp4 1920 18 192k "$out/floxxy-explainer.mp4"
finish video/work/captioned.mp4 1920 18 192k "$out/floxxy-explainer-captions.mp4"
finish "$out/floxxy-explainer.mp4" 1280 28 96k web/video/demo.mp4

# The poster is a moment of line 6, with the hen and her three chicks.
at=$(node -p "const s = require('./$birds/plan.json').shots[5]; (s.from + Math.round(s.frames * 0.1)) / 60")
ffmpeg -loglevel error -y -ss "$at" -i video/work/film.mp4 -frames:v 1 -update 1 "$out/poster.png"
cwebp -quiet -q 84 -resize 1280 720 -metadata none "$out/poster.png" -o web/video/demo.webp
long=$(node -p "require('./$birds/plan.json').frames / 60")
ffmpeg -loglevel error -y -i video/work/film.mp4 \
    -vf "fps=24/$long,scale=640:-1,tile=4x6:padding=8" -frames:v 1 -update 1 "$out/contact-sheet.png"
rm -rf video/work
ls -l "$out" web/video
