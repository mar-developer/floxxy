#!/bin/bash
# Builds the Rust core for Apple silicon and Intel and wraps it, with its
# header, as build/FloxxyCoreC.xcframework for Package.swift. Run it before the
# first `swift build` and after every change to the core.
set -euo pipefail

cd "$(dirname "$0")/../.."
. scripts/env.sh

# Keeps the paths of the computer it was built on out of the app.
export RUSTFLAGS="${RUSTFLAGS:-} --remap-path-prefix=$HOME=."
cargo build --quiet --locked --release -p floxxy-core \
    --target aarch64-apple-darwin --target x86_64-apple-darwin

work=mac/build/core
framework=mac/build/FloxxyCoreC.xcframework
rm -rf "$work"
mkdir -p "$work/include"
libraries=()
for target in aarch64-apple-darwin x86_64-apple-darwin; do
    libraries+=("${CARGO_TARGET_DIR:-target}/$target/release/libfloxxy_core.a")
done
lipo -create "${libraries[@]}" -output "$work/libfloxxy_core.a"
cp core/include/floxxy_core.h "$work/include/"
cat > "$work/include/module.modulemap" <<MAP
module FloxxyCoreC {
    header "floxxy_core.h"
    export *
}
MAP

rm -rf "$framework"
xcodebuild -create-xcframework -library "$work/libfloxxy_core.a" -headers "$work/include" \
    -output "$framework" > /dev/null
rm -rf "$work"
echo "Built $framework"
