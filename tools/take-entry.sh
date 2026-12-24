#!/bin/sh
# Take one working's entry, metadata, and Field Notes close, using a clone
# with no blobs and a sparse checkout of those paths.
# Usage: take-entry.sh <working's folder> <empty directory> [<repository>]
# The folder is named by its station's slug, as separation, and a later
# casting's by its place among the station's castings as well, as separation-2.
# Which station and which Thread number a working has are in its working.toml
# alone: a slug may itself end in a hyphen and a word. A working that answers
# a face takes its station from that face, so it need give none.
set -eu
LC_ALL=C
export LC_ALL
working=$1
into=$2
from=${3:-https://github.com/pentaxis93/sigil-workings.git}
case $working in
  '' | [!a-z]* | *[!a-z0-9-]* | *--* | *-)
    echo "take-entry: not a working's folder name: $working" >&2; exit 2 ;;
esac
if [ -n "$(ls -A "$into" 2>/dev/null)" ]; then
  echo "take-entry: $into is not empty" >&2; exit 2
fi
git -c credential.helper= -c 'credential.helper=!gh auth git-credential' \
  clone --quiet --filter=blob:none --no-checkout --depth 1 "$from" "$into"
cd "$into"
git config credential.helper '!gh auth git-credential'
git sparse-checkout init --no-cone
git sparse-checkout set "/workings/$working/working.toml" \
  "/workings/$working/field-notes.closed" "/workings/$working/entry/"
git checkout --quiet
test -f "workings/$working/working.toml" || {
  echo "take-entry: no working.toml for $working" >&2; exit 1; }
station='station[[:space:]]*=[[:space:]]*"[a-z0-9-]+"'
if grep -Eq '^[[:space:]]*answers[[:space:]]*=' "workings/$working/working.toml"; then station=; fi
for field in ${station:+"$station"} 'thread[[:space:]]*=[[:space:]]*[1-9][0-9]*'; do
  grep -Eq "^[[:space:]]*$field[[:space:]]*(#.*)?\$" "workings/$working/working.toml" || {
    echo "take-entry: $working's working.toml gives no ${field%%[*}" >&2; exit 1; }
done
