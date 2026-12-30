#!/bin/sh
# The repository checks itself from its own files, from any directory: the
# built `site check` passes on a copy of the tracked files alone, with an
# empty environment and an empty home.
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
cd "$root"
[ -x target/bin/site ] || { echo "test-one-repository: build target/bin/site first" >&2; exit 2; }

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
mkdir "$tmp/tree" "$tmp/home"
git ls-files -z | xargs -0 cp -P --parents -t "$tmp/tree" --
(cd "$tmp/tree" && env -i PATH=/usr/bin:/bin HOME="$tmp/home" "$root/target/bin/site" check)
echo "test-one-repository: site check passes on the tracked files alone, with an empty environment"
