#!/bin/bash
# Makes the .dmg people download: Floxxy and a shortcut to Applications.
#
#   scripts/package-mac.sh
#       For checking only: mac/build/package/Floxxy-ad-hoc.dmg. Nobody has
#       signed it, so macOS blocks it on any Mac that downloads it.
#
#   scripts/package-mac.sh --identity "Developer ID Application: …" --profile <name>
#       For release: mac/build/package/Floxxy.dmg, signed, notarized by Apple
#       and stapled, so it opens without a warning, offline too.
#
# --identity is the certificate's name or its SHA-1, as listed by
#   security find-identity -v -p codesigning
# --profile is the name of a notarization login in the keychain. This makes one,
# and asks for the password itself:
#   xcrun notarytool store-credentials <name> --team-id Y925XFGLKR
#
# Without those two nothing leaves this Mac. The script never asks for a
# password, shows nothing on screen and publishes nothing. It needs Xcode, Rust
# and macOS 26 or later; the app itself runs on macOS 14.
set -euo pipefail

team=Y925XFGLKR
cd "$(dirname "$0")/.."
out=mac/build/package

fail() { echo "package-mac: $*" >&2; exit 1; }
step() { echo; echo "== $*"; }

identity=
profile=
while [ $# -gt 0 ]; do
    case "$1" in
        --identity | --profile)
            [ -n "${2:-}" ] || fail "$1 needs a value"
            if [ "$1" = --identity ]; then identity=$2; else profile=$2; fi
            shift 2
            ;;
        *) fail "I don't know $1. The top of this file says how to use it." ;;
    esac
done
if [ -n "$identity" ] && [ -z "$profile" ]; then fail "--identity needs --profile too: a signed download that isn't notarized is still blocked"; fi
if [ -z "$identity" ] && [ -n "$profile" ]; then fail "--profile needs --identity too: Apple only notarizes a signed app"; fi

if [ -n "$identity" ]; then
    kind=release
    dmg=$out/Floxxy.dmg
    # One certificate, for apps outside the App Store, of the right team.
    found=$(security find-identity -v -p codesigning | grep -F -- "$identity" || true)
    [ -n "$found" ] || fail "there is no such signing identity in the keychain: $identity"
    [ "$(grep -c . <<< "$found")" = 1 ] || fail "more than one identity matches; pass its SHA-1 instead"
    [[ $found == *'"Developer ID Application: '*"($team)\"" ]] \
        || fail "that is not a Developer ID Application certificate of team $team"
    identity=$(awk '{ print $2 }' <<< "$found")
    [ -z "$(git status --porcelain)" ] || fail "a release is made from committed files only, and some have changed"
    # Before the long build, see that Apple accepts the login.
    xcrun notarytool history --keychain-profile "$profile" > /dev/null \
        || fail "the notarization login $profile doesn't work"
else
    kind=ad-hoc
    dmg=$out/Floxxy-ad-hoc.dmg
fi

work=$(mktemp -d)
mounted=
clean_up() {
    if [ -n "$mounted" ]; then hdiutil detach -quiet -force "$mounted" || true; fi
    rm -rf "$work"
}
trap clean_up EXIT
mkdir -p "$out"
# An older file must not pass for this one if something fails.
rm -f "$dmg"

step "Building the app"
mac/scripts/build-app.sh > "$work/build.log" 2>&1 || { tail -30 "$work/build.log" >&2; fail "the build failed"; }
tail -1 "$work/build.log"
mkdir "$work/image"
app=$work/image/Floxxy.app
ditto mac/build/Floxxy.app "$app"
version=$(plutil -extract CFBundleShortVersionString raw "$app/Contents/Info.plist")
[ "$(lipo -archs "$app/Contents/MacOS/Floxxy" | xargs -n1 | sort | xargs)" = "arm64 x86_64" ] \
    || fail "the app is not for both processors"

sign() {
    if [ $kind = release ]; then
        codesign --force --timestamp --sign "$identity" "$@"
    else
        codesign --force --timestamp=none --sign - "$@"
    fi
}

# Fails unless it was signed by the team, with Apple's time on it.
check_signature() {
    codesign --verify --deep --strict "$1"
    [ $kind = release ] || return 0
    local about
    about=$(codesign --display --verbose=4 "$1" 2>&1)
    grep -qx "TeamIdentifier=$team" <<< "$about" || fail "$1 is not signed by team $team"
    grep -q '^Authority=Developer ID Application: ' <<< "$about" || fail "$1 has no Developer ID signature"
    grep -q '^Timestamp=' <<< "$about" || fail "$1 has no timestamp from Apple"
}

# Sends a file to Apple and waits. If Apple says no, shows why.
notarize() {
    local answer=$work/answer.json status id
    # It may also end with an error when Apple answers no, so the answer decides.
    xcrun notarytool submit "$1" --keychain-profile "$profile" --wait --output-format json > "$answer" || true
    status=$(plutil -extract status raw "$answer" 2> /dev/null) && id=$(plutil -extract id raw "$answer" 2> /dev/null) \
        || { cat "$answer" >&2; fail "Apple gave no answer about $(basename "$1")"; }
    echo "$(basename "$1"): $status ($id)"
    [ "$status" = Accepted ] && return
    xcrun notarytool log "$id" --keychain-profile "$profile" >&2 || true
    fail "Apple did not notarize $(basename "$1")"
}

staple() {
    xcrun stapler staple -q "$1"
    xcrun stapler validate -q "$1" || fail "$(basename "$1") has no ticket stapled to it"
}

step "Signing the app ($kind), with the hardened runtime"
sign --options runtime "$app"
check_signature "$app"
about=$(codesign --display --verbose=2 "$app" 2>&1)
grep -q 'flags=.*runtime' <<< "$about" || fail "the hardened runtime is off"

step "Testing the signed app, with nothing on screen"
"$app/Contents/MacOS/Floxxy" --self-test > "$work/test.log" 2>&1 || { cat "$work/test.log" >&2; fail "the self-test failed"; }
tail -1 "$work/test.log"

if [ $kind = release ]; then
    step "Notarizing the app"
    # On its own too, so the copy in Applications has a ticket of its own and
    # opens the first time without the internet.
    ditto -c -k --keepParent "$app" "$work/Floxxy.zip"
    notarize "$work/Floxxy.zip"
    staple "$app"
fi

step "Making the image"
ln -s /Applications "$work/image/Applications"
# Not with hdiutil makehybrid: it marks every file with Finder information,
# and then the app's signature no longer holds.
diskutil image create from --format UDZO --volumeName Floxxy \
    "$work/image" "$work/Floxxy.dmg" > "$work/image.log" 2>&1 \
    || { cat "$work/image.log" >&2; fail "the image could not be made"; }
sign "$work/Floxxy.dmg"
check_signature "$work/Floxxy.dmg"

if [ $kind = release ]; then
    step "Notarizing the image"
    notarize "$work/Floxxy.dmg"
    staple "$work/Floxxy.dmg"
fi

step "Checking the image and the app in it"
hdiutil verify -quiet "$work/Floxxy.dmg"
# Where the Finder does not show it.
mounted=$work/mounted
diskutil image attach --readOnly --mountOptions nobrowse --mountPoint "$mounted" \
    "$work/Floxxy.dmg" > "$work/image.log" 2>&1 \
    || { mounted=; cat "$work/image.log" >&2; fail "the image does not open"; }
[ "$(ls -A "$mounted" | xargs)" = "Applications Floxxy.app" ] || fail "there is something else in the image"
[ "$(readlink "$mounted/Applications")" = /Applications ] || fail "the shortcut leads elsewhere"
check_signature "$mounted/Floxxy.app"
if [ $kind = release ]; then
    xcrun stapler validate -q "$mounted/Floxxy.app" || fail "the app in the image has no ticket"
    # What macOS itself will say on someone else's Mac.
    for what in "exec|$mounted/Floxxy.app" "open|$work/Floxxy.dmg"; do
        verdict=$(spctl --assess --verbose=2 --type "${what%%|*}" \
            --context context:primary-signature "${what#*|}" 2>&1) || fail "macOS would block it: $verdict"
        grep -q '^source=Notarized Developer ID$' <<< "$verdict" || fail "not notarized: $verdict"
        echo "$(basename "${what#*|}"): accepted, Notarized Developer ID"
    done
fi
hdiutil detach -quiet "$mounted"
mounted=
mv "$work/Floxxy.dmg" "$dmg"

echo
if [ $kind = release ]; then
    echo "RELEASE: signed by team $team, notarized and stapled."
else
    echo "FOR CHECKING ONLY: ad hoc, not signed by anyone, not notarized. Don't publish it."
fi
echo "$dmg, version $version, $(stat -f %z "$dmg") bytes"
echo "SHA-256 $(shasum -a 256 "$dmg" | cut -d' ' -f1)"
