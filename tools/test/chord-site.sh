#!/bin/sh
# Makes, in an empty directory, the source tree of the made-up Wheel with
# chords that tools/test/chord/ describes, for the browser tests: the
# repository's site, design system and renderer, its Hub replaced by the
# made-up one, its eight entries with their faces and prayers, a door, the
# opening of the first Philosophy essay, a made-up library, made-up
# studies in place of the repository's, and none of its insights.
# The Rust tests build the same Wheel with tests/common's chords().
# Usage: sh tools/test/chord-site.sh <empty directory>
set -eu
usage="usage: sh tools/test/chord-site.sh <empty directory>"
[ $# -eq 1 ] || { echo "$usage" >&2; exit 2; }
into=$1
if [ -e "$into" ] && [ -n "$(ls -A "$into" 2>/dev/null)" ]; then
  echo "chord-site: $into is not empty" >&2; exit 2
fi
repo=$(cd "$(dirname "$0")/../.." && pwd)
chord="$repo/tools/test/chord"
mkdir -p "$into/vendor/wff_web" "$into/wheel" "$into/entries" "$into/faces"
into=$(cd "$into" && pwd)
cp -R "$repo/site" "$repo/design" "$into/"
cp "$repo/vendor/wff_web/COMMIT" "$into/vendor/wff_web/"
cp -R "$repo/vendor/wff_web/dist" "$into/vendor/wff_web/"
# The made-up Wheel has its own tags and destinations, and no old address.
rm -f "$into/site/tags.toml" "$into/site/concept-gaps.toml" \
  "$into/site/redirects.toml" "$into/site/copy/first-sequence.md"
rm -rf "$into/site/insights"
awk '{
  print
  if ($0 == "name = \"Prāṇa\"") {
    print "caption = \"A caption for Prāṇa.\""
    print "text = \"An account of the station.\""
  }
}' "$chord/0-hub.toml" > "$into/site/wheel/0-hub.toml"
# The made-up Wheel's own file of the faces with no station, in place of
# the Wheel's: Athanor, cast for Calcination, is at no station.
cp "$chord/apart.toml" "$into/site/wheel/apart.toml"
rm -f "$into/site/wheel/0-hub.md"
cp -R "$chord/library" "$into/library"
cp "$chord/library.md" "$into/site/copy/library.md"
rm -rf "$into/site/studies"
cp -R "$chord/studies" "$into/site/studies"
printf '* -text\n' > "$into/wheel/.gitattributes"
: > "$into/wheel/manifest"
cat > "$into/site/copy/door.md" <<'DOOR'
The Wheel is a sequence of watch faces.

[The Wheel](/wheel/)

---

## More workings

---

{{cards: mix working:salt-and-void domain:hub philosophy:an-essay}}

{{cards: working salt-and-void panthera}}

{{cards: station prana}}
DOOR
# The Method page links essays this fixture omits: they lead to a domain
# reserved for examples instead. The site's own would be checked.
sed 's|](/philosophy/|](https://example.org/philosophy/|g' \
  "$repo/site/copy/method.md" > "$into/site/copy/method.md"
# The starter kit invitation links to Calx, a face this fixture omits.
awk 'BEGIN { RS = ""; ORS = "" }
     !/^\*\*As a listener\.\*\*/ { if (printed++) print "\n"; print $0 "\n" }' \
  "$repo/site/copy/approaches.md" > "$into/site/copy/approaches.md"
# An offer page with an open checkout, for the browser tests: made-up words,
# and a checkout on a domain reserved for examples.
awk '/^[[:space:]]*\[/ { offer = /^[[:space:]]*\[first_turn\]/ } !offer' \
  "$repo/site/site.toml" > "$into/site/site.toml"
cat >> "$into/site/site.toml" <<'SETTINGS'

[first_turn]
title = "The Invented Turn"
description = "An invented kit for a made-up Wheel."
checkout = "https://checkout.example.org/first-turn"
SETTINGS
printf 'The invented kit is made up.\n\n[Buy the invented kit](/first-turn/checkout)\n' > "$into/site/copy/first-turn.md"
printf '\n[The Invented Turn](/first-turn/) is a made-up kit.\n' >> "$into/site/copy/approaches.md"
# Keep the opening figure, before the essay links the first two songs.
awk '/^# / { n++; next } n == 1 && /^## / { exit } n == 1 && !/^> / { print }' "$repo/site/copy/philosophy.md" > "$into/site/copy/philosophy.md"
cat >> "$into/site/copy/philosophy.md" <<'ESSAY'

# An essay {#an-essay}

A made-up essay.
ESSAY
cat > "$into/site/copy/philosophy.toml" <<'FACTS'
[an-essay]
line = "A thought about turning."
FACTS
tab=$(printf '\t')
# The first entry has all six sections, each a line made up for the tests, and
# a song: the silent fixture, named by its bytes, with two stanzas of lyrics,
# and in its source the Morphology a song's entry holds, which no surface
# shows.
audio="$repo/tools/test/song/silence.mp3"
song_sha=$(sha256sum "$audio" | cut -d' ' -f1)
song_bytes=$(wc -c < "$audio" | tr -d ' ')
first=yes
while IFS="$tab" read -r k face name day; do
  mkdir -p "$into/faces/$face"
  for f in manifest.toml face; do
    cp -R "$repo/faces/$face/$f" "$into/faces/$face/"
  done
  e="$into/entries/$face"
  mkdir -p "$e"
  if [ "$first" = yes ]; then day=2026-12-01; fi
  printf 'thread = %s\nname = "%s"\nface = "%s"\nline = "A quiet moment."\npublished = %s\n' "$k" "$name" "$face" "$day" > "$e/entry.toml"
  printf 'Made up for the tests.\n\n> A statement\n' > "$e/formulation.md"
  if [ "$first" = yes ]; then
    first=no
    # An opening quotation exercises the statement's section and divider.
    printf '> A STATEMENT MADE UP FOR THE TESTS\n\nIts derivation.\n' > "$e/formulation.md"
    # Its tags stand before the table, which ends the file's own keys; one
    # value is of two words, and the credit is long enough to turn.
    printf 'tags = ["condition:made-up", "state:diffused-awareness", "element:void"]\n' >> "$e/entry.toml"
    printf '\n[song]\ntitle = "Silence"\ncredit = "Made up for the tests, and long enough to turn onto a second line."\nsha256 = "%s"\nbytes = %s\n' "$song_sha" "$song_bytes" >> "$e/entry.toml"
    printf '\n[[claim]]\nstance = "figures"\nform = true\ntext = "Minute graduations around the outer rim and a narrow aperture beside the hour hand"\n' >> "$e/entry.toml"
    printf 'A line of silence\nand another\n\nA second stanza\n' > "$e/song.md"
    for section in function synthesis reflections field-notes; do
      printf 'A line made up for the tests: %s.\n' "$section" > "$e/$section.md"
    done
    printf -- '- Symbolic Reduction\n  - Clauses: made up.\n- Horological Transmutation\n  - Palette: made up.\n- Sonic Transmutation\n  - Made up: for the tests.\n' > "$e/crafting.md"
  fi
  h=$(sha256sum "$repo/faces/$face/face/watchface.xml" | cut -d' ' -f1)
  cp "$repo/faces/$face/face/watchface.xml" "$into/wheel/$h.xml"
  printf '%s  %s\n' "$h" "$name" >> "$into/wheel/manifest"
done < "$chord/entries.tsv"
