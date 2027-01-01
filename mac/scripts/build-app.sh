#!/bin/bash
# Builds mac/build/Floxxy.app for Apple silicon and Intel, with an ad hoc
# signature: good for trying it out on the Mac it was built on. Signing for
# other people's Macs is a separate step.
#
# With --quick-rest it makes build/quick/Floxxy.app instead, for the screen test
# only: the chicken tires within seconds, so an egg hatches in under a minute.
# A name after that puts it in build/<name>, for when the other one is running.
#
# With --store it makes "build/store/Floxxy Store Check.app" instead: the code of
# the App Store copy, in Apple's sandbox, under a name and an ID of its own. Never
# run a sandboxed app with Floxxy's real ID: macOS would move the settings of the
# Floxxy on this Mac into the sandbox. The ID also changes with what is in the
# app, because macOS may ask the user before one build opens the container of
# another. scripts/package-store-mac.sh turns this app into the package for the
# App Store.
set -euo pipefail

cd "$(dirname "$0")/.."
app=build/Floxxy.app
id=com.mardeveloper.floxxy
name=Floxxy
architectures=(arm64 x86_64)
extra=()
kind=free
if [ "${1:-}" = --store ]; then
    kind=store
    name="Floxxy Store Check"
    app="build/store/$name.app"
    id=com.mardeveloper.floxxy.storecheck
    # Built apart, so that the two never mix.
    extra=(--scratch-path build/store/work -Xswiftc -DAPP_STORE)
elif [ "${1:-}" = --quick-rest ]; then
    kind=quick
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
if [ $kind != quick ]; then scripts/build-core.sh; fi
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
    <key>CFBundleName</key><string>$name</string>
    <key>CFBundleDisplayName</key><string>$name</string>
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
entitlements=()
if [ $kind = store ]; then
    cp store/PrivacyInfo.xcprivacy store/container-migration.plist "$app/Contents/Resources/"
    entitlements=(--entitlements store/Floxxy.entitlements)

    # The App Store takes its picture from an asset catalog.
    catalog=build/store/icon
    rm -rf "$catalog"
    mkdir -p "$catalog/Assets.xcassets" "$catalog/made"
    iconutil --convert iconset ../art/icon/mac/Floxxy.icns \
        --output "$catalog/Assets.xcassets/AppIcon.iconset"
    mv "$catalog/Assets.xcassets/AppIcon.iconset" "$catalog/Assets.xcassets/AppIcon.appiconset"
    images=
    for points in 16 32 128 256 512; do
        for scale in 1 2; do
            file=icon_${points}x$points
            if [ $scale = 2 ]; then file=$file@2x; fi
            [ -s "$catalog/Assets.xcassets/AppIcon.appiconset/$file.png" ] \
                || { echo "The icon has no $file" >&2; exit 1; }
            images+="{\"idiom\":\"mac\",\"size\":\"${points}x$points\",\"scale\":\"${scale}x\",\"filename\":\"$file.png\"},"
        done
    done
    info='"info":{"author":"xcode","version":1}'
    echo "{$info}" > "$catalog/Assets.xcassets/Contents.json"
    echo "{\"images\":[${images%,}],$info}" > "$catalog/Assets.xcassets/AppIcon.appiconset/Contents.json"
    xcrun actool "$catalog/Assets.xcassets" --compile "$catalog/made" --app-icon AppIcon \
        --platform macosx --target-device mac --minimum-deployment-target 14.0 \
        --output-partial-info-plist "$catalog/info.plist" \
        --errors --warnings --output-format human-readable-text > "$catalog/log.txt" \
        || { cat "$catalog/log.txt" >&2; exit 1; }
    cp "$catalog/made/Assets.car" "$app/Contents/Resources/"

    # What Xcode writes into the apps it builds, for App Store Connect to read.
    put() { plutil -insert "$@" "$app/Contents/Info.plist"; }
    sdk() { xcrun --sdk macosx "--show-sdk-$1"; }
    xcode=$(xcodebuild -version)
    IFS=. read -r major minor patch <<< "$(sed -n 's/^Xcode //p' <<< "$xcode")"
    put CFBundleIconName -string AppIcon
    put CFBundleSupportedPlatforms -json '["MacOSX"]'
    put ITSAppUsesNonExemptEncryption -bool NO
    put BuildMachineOSBuild -string "$(sw_vers -buildVersion)"
    put DTCompiler -string com.apple.compilers.llvm.clang.1_0
    put DTPlatformName -string macosx
    put DTPlatformVersion -string "$(sdk version)"
    put DTPlatformBuild -string "$(sdk build-version)"
    put DTSDKName -string "macosx$(sdk version)"
    put DTSDKBuild -string "$(sdk build-version)"
    put DTXcode -string "$(printf '%02d%d%d' "$major" "${minor:-0}" "${patch:-0}")"
    put DTXcodeBuild -string "$(sed -n 's/^Build version //p' <<< "$xcode")"
    # App Store Connect refuses files marked as downloaded.
    xattr -cr "$app"
    contents=$(find "$app" store/Floxxy.entitlements -type f -print0 | sort -z | xargs -0 shasum)
    id=$id.b$(shasum <<< "$contents" | cut -c1-8)
    plutil -replace CFBundleIdentifier -string "$id" "$app/Contents/Info.plist"
fi
plutil -lint -s "$app/Contents/Info.plist"

codesign --force --sign - ${entitlements[@]+"${entitlements[@]}"} "$app"
codesign --verify --strict "$app"

# The tool that measures the app on this Mac: see measure-live.sh. It is not
# part of the app.
if [ $kind = free ]; then
    flags=(-c release --arch "$(uname -m)" --product LiveMeasure)
    swift build "${flags[@]}"
    cp "$(swift build "${flags[@]}" --show-bin-path)/LiveMeasure" build/LiveMeasure
fi
echo "Built $app, version $version: $(lipo -archs "$app/Contents/MacOS/Floxxy")"
