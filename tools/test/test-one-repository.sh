#!/bin/sh
# The repository checks itself from its own files, from any directory: the
# built `site check` passes on a copy of the tracked files alone, with an
# empty environment and an empty home, and no living file names the setting
# that once pointed the check at another checkout. The dated designs,
# plans, evidence, and decision records may name it, as what was true on
# their day.
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
cd "$root"
failed=0
fail() { echo "FAIL $*"; failed=1; }
ok() { echo "ok   $*"; }

[ -x target/bin/site ] || { echo "test-one-repository: build target/bin/site first" >&2; exit 2; }

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
mkdir "$tmp/tree" "$tmp/home"
git ls-files -z | xargs -0 cp -P --parents -t "$tmp/tree" --
if (cd "$tmp/tree" && env -i PATH=/usr/bin:/bin HOME="$tmp/home" "$root/target/bin/site" check) > "$tmp/out" 2>&1; then
	ok "site check passes on the tracked files alone, with an empty environment"
else
	fail "site check on the tracked files alone, with an empty environment:"
	sed 's/^/     /' "$tmp/out"
fi

named=$(git grep -n 'SIGIL_CRAFT' -- . ':!docs/superpowers' ':!docs/evidence' ':!docs/adr' \
	':!craft/docs' ':!tools/test/test-one-repository.sh' || true)
if [ -z "$named" ]; then
	ok "no living file names SIGIL_CRAFT"
else
	fail "a living file names SIGIL_CRAFT:"
	printf '%s\n' "$named" | sed 's/^/     /'
fi

[ "$failed" = 0 ] || exit 1
echo "test-one-repository: all ok"
