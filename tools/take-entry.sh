#!/bin/sh
# Take one working's entry, metadata, and Field Notes close, using a clone
# with no blobs and a sparse checkout of those paths.
# Usage: take-entry.sh <number>-<name> <empty directory> [<repository>]
set -eu
working=$1
into=$2
from=${3:-https://github.com/pentaxis93/sigil-workings.git}
if ! printf '%s\n' "$working" | grep -Eqx '[0-9]+-[a-z0-9]+(-[a-z0-9]+)*'; then
  echo "take-entry: not a working's folder name: $working" >&2; exit 2
fi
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
