#!/bin/bash
# Starts the real build/Floxxy.app on this Mac's screen and measures it while
# you use the mouse yourself. It tells you what to do, one step at a time, and
# writes build/live/results.txt. scripts/build-app.sh makes both the app and
# this tool, so nothing is built here.
#
# With --hatchlings 3 it also waits for her eggs to hatch and measures her asleep
# with one, two and three hatchlings, about two minutes more for each.
# Control-C stops it and takes Floxxy off the screen. So does anything else
# that ends it: Floxxy runs only as long as this does.
set -euo pipefail

cd "$(dirname "$0")/.."
[ -d build/Floxxy.app ] && [ -x build/LiveMeasure ] || {
    echo "Build the app first: scripts/build-app.sh" >&2
    exit 1
}
rm -f build/live/results.txt
exec build/LiveMeasure build/Floxxy.app build/live "$@"
