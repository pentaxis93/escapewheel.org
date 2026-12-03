#!/bin/sh
# Checks docs/adr/ against the README's index, from any directory: each record's
# row says "Accepted, amended" exactly where the record's Status does, and a
# record that is amended gives each amendment's date in its Status and an
# "Amended <date>" paragraph.
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
cd "$root"
failed=0
fail() { echo "FAIL $*"; failed=1; }
ok() { echo "ok   $*"; }

# status_of <record>: the first line under "## Status".
status_of() { awk '/^## Status/ { s = 1; next } s && NF { print; exit }' "$1"; }

for record in docs/adr/[0-9]*.md; do
	name=$(basename "$record")
	row=$(grep -F "](docs/adr/$name) |" README.md | head -n 1 || true)
	[ -n "$row" ] || { fail "$name has no row in the README's index"; continue; }
	indexed=$(printf '%s\n' "$row" | awk -F'|' '{ gsub(/^ +| +$/, "", $5); print $5 }')
	status=$(status_of "$record")
	case $status in
	"Accepted, amended "*) kept="Accepted, amended" ;;
	"Accepted.") kept="Accepted" ;;
	*) kept=$status ;;
	esac
	if [ "$indexed" = "$kept" ]; then
		ok "$name: the index says \"$indexed\", as its Status does"
	else
		fail "$name: the index says \"$indexed\" and its Status says \"$status\""
	fi
	case $status in
	"Accepted, amended "*)
		dates=$(printf '%s\n' "$status" | grep -oE '[0-9]{4}-[0-9]{2}-[0-9]{2}' || true)
		[ -n "$dates" ] || fail "$name: its Status is amended and gives no date"
		for d in $dates; do
			grep -q "^Amended $d" "$record" || fail "$name: no paragraph begins \"Amended $d\""
		done
		;;
	esac
done

[ "$failed" = 0 ] || exit 1
echo "test-adr-index: all ok"
