#!/bin/sh
# Lists the term links on the rendered site (every <a> of class term:
# a glossary term's, a working's and an entry's), and those a change
# makes or unmakes. A line is the page, the section (the last id before
# the link), the words linked and the address, separated by tabs; in a
# diff it opens with + for a link made and - for one unmade.
#
# Usage, from anywhere in the repository:
#   sh tools/glossary-links.sh list [<page>]
#   sh tools/glossary-links.sh diff [--against <commit> | --published | --rendering <dir>]
#
# diff compares the working tree with HEAD unless told otherwise; a
# commit is rendered by the working tree's tool, from git archive.
# Exit 0 when listed, or compared and no link changed; 1 when links
# differ; 2 when it cannot run.
set -eu
start=$(pwd)
cd "$(dirname "$0")/.."
root=$(pwd)
site=${GLOSSARY_LINKS_SITE:-$root/target/bin/site}
work=$root/target/glossary-links
usage="usage: sh tools/glossary-links.sh list [<page>] | diff [--against <commit> | --published | --rendering <dir>]"
fail() { echo "glossary-links: $*" >&2; exit 2; }
[ -x "$site" ] || fail "no tool at $site; build it with sh tools/build-tool.sh site"
mkdir -p "$work"
# render <tree> <out>: the tree as the preview renders it, with no cards.
render() {
	rm -rf "$2"
	(cd "$1" && "$site" render --preview --out "$2") > /dev/null 2> "$work/render.err" || {
		cat "$work/render.err" >&2
		fail "the render of $1 was refused; a commit the present check refuses can be compared by --published or --rendering instead"
	}
}
# links <rendering> [<page>]: its term links, sorted.
links() {
	"$site" links "$@" > "$work/links.out" 2> "$work/links.err" ||
		{ cat "$work/links.err" >&2; fail "the links of $1 cannot be read"; }
	LC_ALL=C sort "$work/links.out"
}
[ $# -ge 1 ] || fail "$usage"
mode=$1; shift
case $mode in
list)
	[ $# -le 1 ] || fail "$usage"
	render "$root" "$work/now"
	"$site" links "$work/now" "$@" || exit 2
	;;
diff)
	[ $# -ge 1 ] || set -- --against HEAD
	case $1 in
	--against)
		[ $# -eq 2 ] || fail "$usage"
		git rev-parse --verify --quiet "$2^{commit}" > /dev/null || fail "no commit $2"
		rm -rf "$work/tree"; mkdir -p "$work/tree"
		git archive "$2" | tar -x -C "$work/tree"
		render "$work/tree" "$work/base"
		base=$work/base ;;
	--published)
		[ $# -eq 1 ] || fail "$usage"
		git fetch --quiet rad pages 2> /dev/null || fail "the pages branch cannot be had from the seed"
		rm -rf "$work/base"; mkdir -p "$work/base"
		git archive FETCH_HEAD | tar -x -C "$work/base"
		base=$work/base ;;
	--rendering)
		[ $# -eq 2 ] || fail "$usage"
		case $2 in /*) base=$2 ;; *) base=$start/$2 ;; esac
		[ -d "$base" ] || fail "no rendering at $2" ;;
	*) fail "$usage" ;;
	esac
	render "$root" "$work/now"
	links "$base" > "$work/base.txt"
	links "$work/now" > "$work/now.txt"
	LC_ALL=C comm -13 "$work/base.txt" "$work/now.txt" | sed 's/^/+/' > "$work/diff.txt"
	LC_ALL=C comm -23 "$work/base.txt" "$work/now.txt" | sed 's/^/-/' >> "$work/diff.txt"
	LC_ALL=C sort -s -k1.2 "$work/diff.txt"
	[ ! -s "$work/diff.txt" ] || exit 1
	;;
*) fail "$usage" ;;
esac
