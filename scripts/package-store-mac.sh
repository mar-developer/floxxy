#!/bin/bash
# Makes the package for the Mac App Store. It uploads nothing.
#
#   scripts/package-store-mac.sh
#       For checking only: "Floxxy Store Check", with a name and an ID of its
#       own, in mac/build/package/Floxxy-store-CHECK-ONLY-do-not-upload.pkg.
#
#   scripts/package-store-mac.sh --app-identity "Apple Distribution: …" \
#       --installer-identity "3rd Party Mac Developer Installer: …" \
#       --profile <file.provisionprofile> [--build <number>]
#       For the App Store: mac/build/package/Floxxy-App-Store.pkg.
#
# The identities are names or SHA-1s, as listed by
#   security find-identity -v
# --profile is a "Mac App Store Connect" profile for com.mardeveloper.floxxy,
# made with that same app certificate.
# --build is only for a second upload of the same version: App Store Connect
# takes each build number once, and it has to be higher than the last one. It is
# the version itself otherwise.
#
# The code is tested in Apple's sandbox before it is packed, always under the
# check ID. With Floxxy's real ID, macOS would move the settings of the Floxxy on
# this Mac into the sandbox. Each new check build leaves one small folder in
# ~/Library/Containers; the script says which.
#
# macOS may ask whether codesign and productbuild may use the keys. The script
# itself never asks for a password. It needs Xcode, Rust and macOS 26 or later.
set -euo pipefail

team=Y925XFGLKR
id=com.mardeveloper.floxxy
cd "$(dirname "$0")/.."
out=mac/build/package

fail() { echo "package-store-mac: $*" >&2; exit 1; }
step() { echo; echo "== $*"; }

app_identity=
installer_identity=
profile=
build=
while [ $# -gt 0 ]; do
    case "$1" in
        --app-identity | --installer-identity | --profile | --build)
            [ -n "${2:-}" ] || fail "$1 needs a value"
            case "$1" in
                --app-identity) app_identity=$2 ;;
                --installer-identity) installer_identity=$2 ;;
                --profile) profile=$2 ;;
                --build) build=$2 ;;
            esac
            shift 2
            ;;
        *) fail "I don't know $1. The top of this file says how to use it." ;;
    esac
done

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

# The SHA-1 of the one certificate in the keychain that matches, if it is of the
# right kind and team. The rest are the arguments for security, then the kinds.
find_identity() {
    local wanted=$1 policy=$2 found kind
    shift 2
    # shellcheck disable=SC2086
    found=$(security find-identity -v $policy | grep -F -- "$wanted" || true)
    [ -n "$found" ] || fail "there is no such signing identity in the keychain: $wanted"
    [ "$(grep -c . <<< "$found")" = 1 ] || fail "more than one identity matches; pass its SHA-1 instead: $wanted"
    for kind in "$@"; do
        if [[ $found == *"\"$kind: "*"($team)\"" ]]; then awk '{ print $2 }' <<< "$found"; return; fi
    done
    fail "that is not a certificate of team $team of the kind “$1”: $wanted"
}

# One value from the profile, or nothing.
in_profile() { plutil -extract "$1" raw -o - "$work/profile.plist" 2> /dev/null || true; }

check_profile() {
    [ -f "$profile" ] || fail "there is no such file: $profile"
    security cms -D -i "$profile" -o "$work/profile.plist" 2> /dev/null \
        && plutil -lint -s "$work/profile.plist" > /dev/null || fail "that is not a provisioning profile: $profile"
    [ "$(in_profile TeamIdentifier.0)" = "$team" ] || fail "the profile is not of team $team"
    [ "$(in_profile 'Entitlements.com\.apple\.application-identifier')" = "$team.$id" ] \
        || fail "the profile is not for $team.$id"
    [ "$(in_profile 'Entitlements.com\.apple\.developer\.team-identifier')" = "$team" ] \
        || fail "the profile does not allow the team identifier $team"
    plutil -extract Platform json -o - "$work/profile.plist" 2> /dev/null | grep -q '"OSX"' \
        || fail "the profile is not for the Mac"
    # Development profiles name the Macs they are for, Developer ID ones allow all.
    [ -z "$(in_profile ProvisionedDevices)$(in_profile ProvisionsAllDevices)" ] \
        || fail "the profile is not for the App Store: make one of the kind Mac App Store Connect"
    [[ $(in_profile ExpirationDate) > $(date -u +%Y-%m-%dT%H:%M:%SZ) ]] || fail "the profile has expired"
    local count index
    count=$(in_profile DeveloperCertificates)
    for ((index = 0; index < ${count:-0}; index++)); do
        [ "$(in_profile "DeveloperCertificates.$index" | base64 -D | shasum | cut -d' ' -f1 | tr a-f A-F)" \
            != "$app_identity" ] || return 0
    done
    fail "the profile was made with another app certificate"
}

if [ -n "$app_identity$installer_identity$profile" ]; then
    [ -n "$app_identity" ] && [ -n "$installer_identity" ] && [ -n "$profile" ] \
        || fail "the App Store needs all three: --app-identity, --installer-identity and --profile"
    kind=store
    pkg=$out/Floxxy-App-Store.pkg
    [ -z "$build" ] || [[ $build =~ ^[0-9]+(\.[0-9]+){0,2}$ ]] || fail "--build is one to three numbers with dots between them"
    app_identity=$(find_identity "$app_identity" "-p codesigning" "Apple Distribution" "3rd Party Mac Developer Application")
    installer_identity=$(find_identity "$installer_identity" "" "3rd Party Mac Developer Installer")
    check_profile
    [ -z "$(git status --porcelain)" ] || fail "a package for the App Store is made from committed files only, and some have changed"
else
    [ -z "$build" ] || fail "--build is only for the App Store"
    kind=check
    pkg=$out/Floxxy-store-CHECK-ONLY-do-not-upload.pkg
fi

mkdir -p "$out"
# An older file must not pass for this one if something fails.
rm -f "$pkg"

step "Building the store copy"
mac/scripts/build-app.sh --store > "$work/build.log" 2>&1 || { tail -30 "$work/build.log" >&2; fail "the build failed"; }
tail -1 "$work/build.log"
checked="mac/build/store/Floxxy Store Check.app"
check_id=$(plutil -extract CFBundleIdentifier raw "$checked/Contents/Info.plist")

# Everything that is the same in both packages.
check_app() {
    local app=$1 program="$1/Contents/MacOS/Floxxy" key words
    codesign --verify --deep --strict "$app"
    [ "$(lipo -archs "$program" | xargs -n1 | sort | xargs)" = "arm64 x86_64" ] || fail "the app is not for both processors"
    for key in CFBundleIconName CFBundleShortVersionString CFBundleVersion CFBundleSupportedPlatforms \
        LSApplicationCategoryType LSMinimumSystemVersion DTPlatformName DTSDKName DTXcode; do
        plutil -extract "$key" raw "$app/Contents/Info.plist" > /dev/null || fail "Info.plist has no $key"
    done
    for key in PrivacyInfo.xcprivacy container-migration.plist; do
        plutil -lint -s "$app/Contents/Resources/$key" || fail "$key is not right"
    done
    # What App Store Connect looks for in the icon.
    xcrun assetutil --info "$app/Contents/Resources/Assets.car" > "$work/icon.json"
    grep -q '"PixelWidth" : 1024' "$work/icon.json" || fail "the icon has no picture of 1024 pixels"
    [ -z "$(xattr -r "$app" | grep com.apple.quarantine || true)" ] || fail "a file in the app is marked as downloaded"
    words=$(find "$app" -type f -exec strings -a {} +)
    ! grep -qi 'github' <<< "$words" || fail "the app mentions GitHub, where the free copy is"
    ! grep -q "$HOME" <<< "$words" || fail "the app names a folder of this Mac"
    grep -qx 'https://floxxy.reymar.app/privacy' <<< "$words" || fail "the app has no link to the privacy page"
}

# What an app is allowed to do, one line for each.
entitlements() { codesign --display --entitlements - --xml "$1" 2> /dev/null | plutil -convert json -o - - | tr , '\n' | tr -d '{}' | sort; }

step "Checking it"
check_app "$checked"
[ "$(entitlements "$checked")" = '"com.apple.security.app-sandbox":true' ] || fail "it may do more than run in the sandbox"
[[ $check_id == "$id".storecheck.* ]] || fail "it has the wrong ID for a test: $check_id"
echo "Both processors, the sandbox and no other permission, no link to GitHub"

step "Testing it in the sandbox, with nothing on screen"
"$checked/Contents/MacOS/Floxxy" --self-test > "$work/test.log" 2>&1 || { cat "$work/test.log" >&2; fail "the self-test failed"; }
tail -1 "$work/test.log"
# macOS makes this folder for an app in the sandbox, and only for one.
[ -d "$HOME/Library/Containers/$check_id" ] || fail "the test did not run in the sandbox"
# The last word is unknown to every copy, so that none of them can start.
for option in --diagnostics --owner-lock --measure; do
    answer=$("$checked/Contents/MacOS/Floxxy" "$option" x --no-such-option || true)
    grep -q "does not know “${option}”" <<< "$answer" || fail "it still knows $option"
done

if [ $kind = store ]; then
    step "Signing it for the App Store"
    app=$work/Floxxy.app
    ditto "$checked" "$app"
    plist=$app/Contents/Info.plist
    plutil -replace CFBundleIdentifier -string $id "$plist"
    plutil -replace CFBundleName -string Floxxy "$plist"
    plutil -replace CFBundleDisplayName -string Floxxy "$plist"
    [ -z "$build" ] || plutil -replace CFBundleVersion -string "$build" "$plist"
    cp "$profile" "$app/Contents/embedded.provisionprofile"
    xattr -cr "$app"
    cp mac/store/Floxxy.entitlements "$work/entitlements.plist"
    plutil -insert 'com\.apple\.application-identifier' -string "$team.$id" "$work/entitlements.plist"
    plutil -insert 'com\.apple\.developer\.team-identifier' -string "$team" "$work/entitlements.plist"
    codesign --force --sign "$app_identity" --entitlements "$work/entitlements.plist" "$app"
else
    app=$checked
fi

step "Packing it"
if [ $kind = store ]; then
    productbuild --quiet --sign "$installer_identity" --component "$app" /Applications "$work/Floxxy.pkg"
else
    productbuild --quiet --component "$app" /Applications "$work/Floxxy.pkg"
fi

step "Checking the package and the app in it"
pkgutil --expand-full "$work/Floxxy.pkg" "$work/opened"
packed=$(find "$work/opened" -name '*.app' -prune)
[ "$(grep -c . <<< "$packed")" = 1 ] || fail "there is not exactly one app in the package"
[ -z "$(find "$work/opened" -name Scripts)" ] || fail "the package would run something while it installs"
check_app "$packed"
packed_id=$(plutil -extract CFBundleIdentifier raw "$packed/Contents/Info.plist")
if [ $kind = store ]; then
    [ "$packed_id" = $id ] || fail "the app has the wrong ID: $packed_id"
    about=$(codesign --display --verbose=4 "$packed" 2>&1)
    grep -qx "TeamIdentifier=$team" <<< "$about" || fail "the app is not signed by team $team"
    [ "$(entitlements "$packed")" = "$(printf '%s\n' \
        "\"com.apple.application-identifier\":\"$team.$id\"" \
        "\"com.apple.developer.team-identifier\":\"$team\"" \
        '"com.apple.security.app-sandbox":true')" ] || fail "the app has the wrong entitlements"
    cmp -s "$profile" "$packed/Contents/embedded.provisionprofile" || fail "the profile is not in the app"
    signature=$(pkgutil --check-signature "$work/Floxxy.pkg") || fail "the package is not signed"
    grep -q "3rd Party Mac Developer Installer: .*($team)" <<< "$signature" || fail "the package is not signed by team $team"
else
    [ "$packed_id" = "$check_id" ] || fail "the app has the wrong ID: $packed_id"
fi
version=$(plutil -extract CFBundleShortVersionString raw "$packed/Contents/Info.plist")
number=$(plutil -extract CFBundleVersion raw "$packed/Contents/Info.plist")
mv "$work/Floxxy.pkg" "$pkg"

echo
if [ $kind = store ]; then
    echo "FOR THE APP STORE: signed by team $team. Nothing was uploaded."
else
    echo "FOR CHECKING ONLY: signed by nobody, with an ID of its own. Don't upload it."
fi
echo "$pkg, version $version, build $number, $(stat -f %z "$pkg") bytes"
echo "SHA-256 $(shasum -a 256 "$pkg" | cut -d' ' -f1)"
echo "The test left $HOME/Library/Containers/$check_id. You can delete it in the Finder."
