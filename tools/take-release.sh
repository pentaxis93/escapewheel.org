#!/bin/sh
# Take every working's working.toml and release/ from sigil-workings, and
# nothing else: a clone with no blobs, and a checkout of those two paths.
# Usage: take-release.sh <empty directory> [<repository>]
set -eu
into=$1
from=${2:-https://github.com/pentaxis93/sigil-workings.git}
if [ -n "$(ls -A "$into" 2>/dev/null)" ]; then
  echo "take-release: $into is not empty" >&2; exit 2
fi
git -c credential.helper= -c 'credential.helper=!gh auth git-credential' \
  clone --quiet --filter=blob:none --no-checkout --depth 1 "$from" "$into"
cd "$into"
git config credential.helper '!gh auth git-credential'
git sparse-checkout init --no-cone
git sparse-checkout set '/workings/*/working.toml' '/workings/*/release/'
git checkout --quiet
