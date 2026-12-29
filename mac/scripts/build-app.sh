#!/bin/bash
# Builds mac/build/Floxxy.app for Apple silicon and Intel, with an ad hoc
# signature: good for trying it out on the Mac it was built on. Signing for
# other people's Macs is a separate step.
#
# With --quick-rest it makes build/quick/Floxxy.app instead, for the screen test
# only: the chicken tires within seconds, so an egg hatches in under a minute.
# A name after that puts it in build/<name>, for when the other one is running.
set -euo pipefail

cd "$(dirname "$0")/.."
app=build/Floxxy.app
id=com.mardeveloper.floxxy
architectures=(arm64 x86_64)
extra=()
if [ "${1:-}" = --quick-rest ]; then
    folder=build/${2:-quick}
    app=$folder/Floxxy.app
    id=com.mardeveloper.floxxy.quick
    architectures=("$(uname -m)")
    # Built apart, so that nothing of it can end up in the real app.
    extra=(--scratch-path "$folder/work" -Xswiftc -DQUICK_REST)
fi

version=$(sed -n 's/^version = "\(.*\)"$/\1/p' ../Cargo.toml | head -1)
[ -n "$version" ] || { echo "No version found in the root Cargo.toml" >&2; exit 1; }

# The quick copy uses the core that is already there.
if [ ${#extra[@]} -eq 0 ]; then scripts/build-core.sh; fi
# One at a time: Xcode 26 can't link the core when asked for both at once.
# Xcode 27 builds both in the same place, so each is set aside straight away.
halves=$(dirname "$app")/halves
rm -rf "$halves"
mkdir -p "$halves"
for arch in "${architectures[@]}"; do
    flags=(-c release --arch "$arch" --product Floxxy ${extra[@]+"${extra[@]}"})
    swift build "${flags[@]}"
    cp "$(swift build "${flags[@]}" --show-bin-path)/Floxxy" "$halves/$arch"
done

rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources/Sounds"
lipo -create "$halves"/* -output "$app/Contents/MacOS/Floxxy"
rm -rf "$halves"
strip -x "$app/Contents/MacOS/Floxxy"

# The clips live only in the root's sounds folder.
find ../sounds -maxdepth 1 -type f \
    \( -name '*.m4a' -o -name '*.caf' -o -name '*.wav' -o -name '*.aiff' -o -name '*.aif' \
    -o -name '*.aac' -o -name '*.mp3' -o -name '*.flac' \) \
    -exec cp {} "$app/Contents/Resources/Sounds/" \;

# So does the icon, in art/icon.
cp ../art/icon/mac/Floxxy.icns ../art/icon/mac/FloxxyTemplate*.png "$app/Contents/Resources/"

cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleIdentifier</key><string>$id</string>
    <key>CFBundleName</key><string>Floxxy</string>
    <key>CFBundleDisplayName</key><string>Floxxy</string>
    <key>CFBundleExecutable</key><string>Floxxy</string>
    <key>CFBundleIconFile</key><string>Floxxy.icns</string>
    <key>CFBundlePackageType</key><string>APPL</string>
    <key>CFBundleInfoDictionaryVersion</key><string>6.0</string>
    <key>CFBundleDevelopmentRegion</key><string>en</string>
    <key>CFBundleShortVersionString</key><string>$version</string>
    <key>CFBundleVersion</key><string>$version</string>
    <key>LSMinimumSystemVersion</key><string>14.0</string>
    <key>LSApplicationCategoryType</key><string>public.app-category.entertainment</string>
    <key>LSUIElement</key><true/>
    <key>NSHighResolutionCapable</key><true/>
    <key>NSSupportsAutomaticTermination</key><false/>
    <key>NSSupportsSuddenTermination</key><false/>
    <key>NSHumanReadableCopyright</key><string>Made by reymar.app</string>
</dict>
</plist>
PLIST
plutil -lint -s "$app/Contents/Info.plist"

codesign --force --sign - "$app"
codesign --verify --strict "$app"

# The tool that measures the app on this Mac: see measure-live.sh. It is not
# part of the app.
if [ ${#extra[@]} -eq 0 ]; then
    flags=(-c release --arch "$(uname -m)" --product LiveMeasure)
    swift build "${flags[@]}"
    cp "$(swift build "${flags[@]}" --show-bin-path)/LiveMeasure" build/LiveMeasure
fi
echo "Built $app, version $version: $(lipo -archs "$app/Contents/MacOS/Floxxy")"
