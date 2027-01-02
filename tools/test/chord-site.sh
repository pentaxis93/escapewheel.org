#!/bin/sh
# Makes, in an empty directory, the made-up site that tools/test/chord/ holds,
# for the browser tests and for those of tools/site: its own sources, with the
# repository's design, scripts, and renderer, and for each of its faces the
# kept one and its prayer.
# Usage: sh tools/test/chord-site.sh <empty directory>
set -eu
[ $# -eq 1 ] || { echo "usage: sh tools/test/chord-site.sh <empty directory>" >&2; exit 2; }
into=$1
if [ -e "$into" ] && [ -n "$(ls -A "$into" 2>/dev/null)" ]; then
  echo "chord-site: $into is not empty" >&2; exit 2
fi
repo=$(cd "$(dirname "$0")/../.." && pwd)
mkdir -p "$into/vendor/wff_web" "$into/wheel"
cp -R "$repo/tools/test/chord/." "$into/"
cp -R "$repo/design" "$into/"
cp -R "$repo/site/templates" "$repo"/site/*.js "$into/site/"
cp "$repo/vendor/wff_web/COMMIT" "$into/vendor/wff_web/"
cp -R "$repo/vendor/wff_web/dist" "$into/vendor/wff_web/"
# In the Wheel's order, as the Escape Wheel's manifest lists them.
for face in salt-and-void panthera datum-zero tide-basin meniscus nadir cupel athanor; do
  mkdir -p "$into/faces/$face"
  cp -R "$repo/faces/$face/manifest.toml" "$repo/faces/$face/face" "$into/faces/$face/"
  xml="$into/faces/$face/face/watchface.xml"
  hash=$(sha256sum "$xml" | cut -d' ' -f1)
  cp "$xml" "$into/wheel/$hash.xml"
  name=$(sed -n 's/^name = "\(.*\)"$/\1/p' "$into/entries/$face/entry.toml")
  printf '%s  %s\n' "$hash" "$name" >> "$into/wheel/manifest"
done
