#!/bin/sh
# Build the static page and a single-file, edition for offline play.
set -eu
cd "$(dirname "$0")/.."
. scripts/env.sh
target=wasm32-unknown-unknown
out=${CARGO_TARGET_DIR:-target}
export RUSTFLAGS="${RUSTFLAGS:-} --remap-path-prefix=$HOME=. --remap-path-prefix=$PWD=."
export CARGO_PROFILE_RELEASE_STRIP=true
CARGO_PROFILE_RELEASE_OPT_LEVEL=3 RUSTFLAGS="$RUSTFLAGS -C target-feature=+simd128" \
    cargo build --locked --release -p floxxy-web --target "$target" --target-dir "$out/web-fast"
node web/build.mjs "$out/web-fast/$target/release/floxxy_web.wasm"
