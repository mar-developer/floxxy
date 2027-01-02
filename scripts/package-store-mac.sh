#!/bin/bash
# Makes the package for the Mac App Store. It uploads nothing unless told to.
#
#   scripts/package-store-mac.sh
#       For checking only: "Floxxy Store Check", with a name and an ID of its
#       own, in mac/build/package/Floxxy-store-CHECK-ONLY-do-not-upload.pkg.
#
#   scripts/package-store-mac.sh --sign-with-apple-account [--build <number>] [--upload]
#       For the App Store: mac/build/package/Floxxy-App-Store.pkg.
#       With --upload, Xcode also sends the app to App Store Connect, after the
#       package has passed every check. It is not submitted for review.
#
# THE SECOND ONE CHANGES THINGS IN THE APPLE DEVELOPER ACCOUNT, so ask its owner
# first. Xcode signs with the account in its settings and makes what is missing
# there: the App ID com.mardeveloper.floxxy, a "Mac Team Store Provisioning
# Profile" for it, and the two distribution certificates that Apple keeps for the
# team. None of their keys come to this Mac. It needs an unlocked Mac and an
# "Apple Development" certificate of the team in the keychain.
#
# --build is only for a second upload of the same version: App Store Connect
# takes each build number once, and it has to be higher than the last one. It is
# the version itself otherwise.
#
# A package at one of the two places above was made by the last run, and that run
# reached its end. Older ones are in mac/build/package/older.
#
# The code is tested in Apple's sandbox before it is packed, always under the
# check ID. With Floxxy's real ID, macOS would move the settings of the Floxxy on
# this Mac into the sandbox. Each new check build leaves one small folder in
# ~/Library/Containers; the script says which.
#
# It needs Xcode, Rust and macOS 26 or later.
set -euo pipefail

team=Y925XFGLKR
id=com.mardeveloper.floxxy
cd "$(dirname "$0")/.."
out=mac/build/package
checking=$out/Floxxy-store-CHECK-ONLY-do-not-upload.pkg
selling=$out/Floxxy-App-Store.pkg

fail() { echo "package-store-mac: $*" >&2; exit 1; }
step() { echo; echo "== $*"; }

# Before anything can fail, so that an older package never passes for a new one.
mkdir -p "$out/older"
for old in "$checking" "$selling"; do
    if [ -e "$old" ]; then mv -f "$old" "$out/older/"; fi
done

kind=check
upload=
pkg=$checking
build=
while [ $# -gt 0 ]; do
    case "$1" in
        --sign-with-apple-account)
            kind=store
            pkg=$selling
            shift
            ;;
        --upload)
            upload=yes
            shift
            ;;
        --build)
            [ -n "${2:-}" ] || fail "--build needs a value"
            build=$2
            shift 2
            ;;
        *) fail "I don't know $1. The top of this file says how to use it." ;;
    esac
done

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

# The SHA-1 of a certificate of the team that can sign the archive. Xcode replaces
# that signature, but takes the sandbox and the App ID from it.
find_identity() {
    local hash name
    while read -r hash name; do
        if security find-certificate -a -c "$name" -Z -p \
            | awk -v hash="$hash" '/^SHA-1 hash:/ { on = $3 == hash } on && !/hash:/' \
            | openssl x509 -noout -subject 2> /dev/null | grep -qE "OU ?= ?$team"; then
            echo "$hash"
            return
        fi
    done < <(security find-identity -v -p codesigning \
        | sed -nE 's/^ *[0-9]+\) ([0-9A-F]{40}) "(Apple Development: .*)"$/\1 \2/p')
    fail "the keychain has no Apple Development certificate of team $team"
}

if [ $kind = store ]; then
    [ -z "$build" ] || [[ $build =~ ^[0-9]+(\.[0-9]+){0,2}$ ]] || fail "--build is one to three numbers with dots between them"
    changes=$(git status --porcelain) || fail "Git can't say whether all files are committed"
    [ -z "$changes" ] || fail "a package for the App Store is made from committed files only, and some have changed"
    # Behind the lock screen Xcode finds no account.
    [ "$(ioreg -n Root -d1 -a | plutil -extract IOConsoleLocked raw - 2> /dev/null || true)" != true ] \
        || fail "this Mac is locked, and then Xcode can't sign for the App Store"
    identity=$(find_identity)
else
    [ -z "$build$upload" ] || fail "--build and --upload are only for the App Store"
fi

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
    # By this mark macOS decides how an app looks and behaves. SwiftPM writes the
    # oldest macOS the app runs on, in the free copy too, and both copies should
    # be alike. Info.plist names the SDK it was really compiled with.
    [ "$(xcrun vtool -show-build "$program" | awk '$1 == "sdk" { print $2 }' | xargs)" = "14.0 14.0" ] \
        || fail "macOS would show this copy in another style than before. Compare the look tests, then change this check"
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
    ! grep -qx 'https://floxxy.reymar.app/*' <<< "$words" || fail "the app links to the website, where the free copy is"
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

# The SHA-256 of an app's program without its signature. Every call works on a copy
# of its own, and it fails if any step does. The program also notes how much room
# its signature takes, and Apple's is larger than the one it was tested with, so
# both get the same small one before it is taken off.
bare() {
    local copy
    copy=$(mktemp "$work/bare.XXXXXX") \
        && cp "$1/Contents/MacOS/Floxxy" "$copy" \
        && codesign --remove-signature "$copy" \
        && codesign --force --sign - --identifier compare "$copy" 2> /dev/null \
        && codesign --remove-signature "$copy" \
        && shasum -a 256 < "$copy"
}

# What was tested, noted now. The package is compared with this at the end.
tested=$(bare "$checked") || fail "the tested program could not be read"
version=$(plutil -extract CFBundleShortVersionString raw "$checked/Contents/Info.plist")
number=${build:-$(plutil -extract CFBundleVersion raw "$checked/Contents/Info.plist")}

if [ $kind = store ]; then
    step "Signing it for the App Store, with the Apple account in Xcode"
    archive=$work/Floxxy.xcarchive
    app=$archive/Products/Applications/Floxxy.app
    plist=$app/Contents/Info.plist
    mkdir -p "$archive/Products/Applications" "$archive/dSYMs"
    ditto "$checked" "$app"
    plutil -replace CFBundleIdentifier -string $id "$plist"
    plutil -replace CFBundleName -string Floxxy "$plist"
    plutil -replace CFBundleDisplayName -string Floxxy "$plist"
    [ -z "$build" ] || plutil -replace CFBundleVersion -string "$build" "$plist"
    xattr -cr "$app"
    cp mac/store/Floxxy.entitlements "$work/entitlements.plist"
    plutil -insert 'com\.apple\.application-identifier' -string "$team.$id" "$work/entitlements.plist"
    plutil -insert 'com\.apple\.developer\.team-identifier' -string "$team" "$work/entitlements.plist"
    codesign --force --timestamp=none --sign "$identity" --entitlements "$work/entitlements.plist" "$app"

    cat > "$archive/Info.plist" << PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>ArchiveVersion</key><integer>2</integer>
    <key>Name</key><string>Floxxy</string>
    <key>SchemeName</key><string>Floxxy</string>
    <key>CreationDate</key><date>$(date -u +%Y-%m-%dT%H:%M:%SZ)</date>
    <key>ApplicationProperties</key>
    <dict>
        <key>ApplicationPath</key><string>Applications/Floxxy.app</string>
        <key>Architectures</key><array><string>arm64</string><string>x86_64</string></array>
        <key>CFBundleIdentifier</key><string>$id</string>
        <key>CFBundleShortVersionString</key><string>$(plutil -extract CFBundleShortVersionString raw "$plist")</string>
        <key>CFBundleVersion</key><string>$(plutil -extract CFBundleVersion raw "$plist")</string>
        <key>SigningIdentity</key><string>$identity</string>
        <key>Team</key><string>$team</string>
    </dict>
</dict>
</plist>
PLIST
    # "export" keeps the package on this Mac. "upload" would send it to Apple.
    cat > "$work/options.plist" << PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>method</key><string>app-store-connect</string>
    <key>destination</key><string>export</string>
    <key>teamID</key><string>$team</string>
    <key>signingStyle</key><string>automatic</string>
    <key>manageAppVersionAndBuildNumber</key><false/>
</dict>
</plist>
PLIST
    plutil -lint -s "$archive/Info.plist" "$work/options.plist"
    xcodebuild -exportArchive -archivePath "$archive" -exportOptionsPlist "$work/options.plist" \
        -exportPath "$work/export" -allowProvisioningUpdates > "$work/export.log" 2>&1 \
        || { tail -30 "$work/export.log" >&2; fail "Xcode could not sign it"; }
    made=$work/export/Floxxy.pkg
    [ -f "$made" ] || { ls "$work/export" >&2; fail "Xcode made no Floxxy.pkg"; }
else
    step "Packing it"
    made=$work/Floxxy.pkg
    productbuild --quiet --component "$checked" /Applications "$made"
fi

# One value from the profile in the app, or nothing.
in_profile() { plutil -extract "$1" raw -o - "$work/profile.plist" 2> /dev/null || true; }

step "Checking the package and the app in it"
pkgutil --expand-full "$made" "$work/opened"
packed=$(find "$work/opened" -name '*.app' -prune)
[ "$(grep -c . <<< "$packed")" = 1 ] || fail "there is not exactly one app in the package"
[ -z "$(find "$work/opened" -name Scripts)" ] || fail "the package would run something while it installs"
check_app "$packed"
packed_program=$(bare "$packed") || fail "the program in the package could not be read"
[ "$packed_program" = "$tested" ] || fail "the program in the package is not the one that was tested"
packed_id=$(plutil -extract CFBundleIdentifier raw "$packed/Contents/Info.plist")
if [ $kind = store ]; then
    [ "$packed_id" = $id ] || fail "the app has the wrong ID: $packed_id"
    about=$(codesign --display --verbose=4 "$packed" 2>&1)
    grep -qx "TeamIdentifier=$team" <<< "$about" || fail "the app is not signed by team $team"
    grep -qE "^Authority=(Apple Distribution|3rd Party Mac Developer Application): .*\($team\)$" <<< "$about" \
        || fail "the app is not signed for the App Store"
    [ "$(entitlements "$packed")" = "$(printf '%s\n' \
        "\"com.apple.application-identifier\":\"$team.$id\"" \
        "\"com.apple.developer.team-identifier\":\"$team\"" \
        '"com.apple.security.app-sandbox":true')" ] || fail "the app has the wrong entitlements"
    security cms -D -i "$packed/Contents/embedded.provisionprofile" -o "$work/profile.plist" 2> /dev/null \
        || fail "there is no profile in the app"
    [ "$(in_profile 'Entitlements.com\.apple\.application-identifier')" = "$team.$id" ] \
        || fail "the profile is not for $team.$id"
    # Development profiles name the Macs they are for, Developer ID ones allow all.
    [ -z "$(in_profile ProvisionedDevices)$(in_profile ProvisionsAllDevices)" ] \
        || fail "the profile is not for the App Store"
    signature=$(pkgutil --check-signature "$made") || fail "the package is not signed"
    grep -q "3rd Party Mac Developer Installer: .*($team)" <<< "$signature" || fail "the package is not signed by team $team"
else
    [ "$packed_id" = "$check_id" ] || fail "the app has the wrong ID: $packed_id"
fi
packed_version=$(plutil -extract CFBundleShortVersionString raw "$packed/Contents/Info.plist")
packed_number=$(plutil -extract CFBundleVersion raw "$packed/Contents/Info.plist")
[ "$packed_version" = "$version" ] || fail "the app has the wrong version: $packed_version instead of $version"
[ "$packed_number" = "$number" ] || fail "the app has the wrong build number: $packed_number instead of $number"
mv "$made" "$pkg"

sent="Nothing was uploaded."
if [ -n "$upload" ]; then
    step "Sending it to App Store Connect"
    # Xcode signs the same archive again on its way out.
    [ "$(bare "$archive/Products/Applications/Floxxy.app")" = "$tested" ] || fail "the archive is not what was tested"
    plutil -replace destination -string upload "$work/options.plist"
    xcodebuild -exportArchive -archivePath "$archive" -exportOptionsPlist "$work/options.plist" \
        -exportPath "$work/upload" -allowProvisioningUpdates > "$work/upload.log" 2>&1 \
        || { tail -30 "$work/upload.log" >&2; fail "Xcode could not upload it"; }
    grep -E 'Upload|Progress|SUCCEEDED' "$work/upload.log" | tail -4 || true
    sent="It was uploaded, not submitted."
fi

echo
if [ $kind = store ]; then
    echo "FOR THE APP STORE: signed by team $team. $sent"
    echo "Profile: $(in_profile Name), until $(in_profile ExpirationDate)"
else
    echo "FOR CHECKING ONLY: signed by nobody, with an ID of its own. Don't upload it."
fi
echo "$pkg, version $version, build $number, $(stat -f %z "$pkg") bytes"
echo "SHA-256 $(shasum -a 256 "$pkg" | cut -d' ' -f1)"
echo "The test left $HOME/Library/Containers/$check_id. You can delete it in the Finder."
