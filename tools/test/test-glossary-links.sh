#!/bin/sh
# Tests tools/glossary-links.sh on a made-up repository and a stand-in for the
# site tool. Needs the built tool for its `links`: sh tools/build-tool.sh site
set -eu
here=$(cd "$(dirname "$0")/.." && pwd)
real=$(cd "$here/.." && pwd)/target/bin/site
[ -x "$real" ] || { echo "no tool at $real; build it with sh tools/build-tool.sh site" >&2; exit 1; }
t=$(mktemp -d)
trap 'rm -rf "$t"' EXIT

cat > "$t/stand-in" <<'EOF'
#!/bin/sh
# A stand-in for target/bin/site: its render copies the tree's page.html
# to <out>/x/index.html, refusing where the tree holds a file named
# refuse; its links are the real tool's.
case "$1" in
render) [ ! -e refuse ] || exit 1; mkdir -p "$4/x"; cp page.html "$4/x/index.html" ;;
links) shift; exec "$REAL_SITE" links "$@" ;;
*) exit 2 ;;
esac
EOF
chmod +x "$t/stand-in"
export REAL_SITE=$real
export GLOSSARY_LINKS_SITE=$t/stand-in

tab=$(printf '\t')
page() { printf '<h2 id="s">S</h2><p><a class="term" href="/glossary/#%s">%s</a></p>\n' "$1" "$2"; }

git init -q "$t/src"
mkdir "$t/src/tools"
cp "$here/glossary-links.sh" "$t/src/tools/glossary-links.sh"
page a alpha > "$t/src/page.html"
cd "$t/src"
git add -A
git -c user.name=t -c user.email=t@example.invalid commit -q -m made-up
script=$t/src/tools/glossary-links.sh

failed=0
# run <args>: runs the script; sets out (its stdout) and code (its exit).
run() {
	set +e
	out=$(sh "$script" "$@" 2> "$t/err")
	code=$?
	set -e
}
# expect <what> <code> <output> [<reason>]: the last run exited with code,
# printing output, and, where a reason is given, saying it on stderr.
expect() {
	ok=1
	[ "$code" = "$2" ] && [ "$out" = "$3" ] || ok=0
	[ $# -lt 4 ] || grep -F -q -- "$4" "$t/err" || ok=0
	if [ "$ok" = 0 ]; then
		echo "FAIL: $1: exit $code (wanted $2), printed: $out" >&2
		sed 's/^/  stderr: /' "$t/err" >&2
		failed=1
	fi
}

alpha="/x/${tab}s${tab}alpha${tab}/glossary/#a"
beta="/x/${tab}s${tab}beta${tab}/glossary/#b"

run list;               expect "list" 0 "$alpha"
run list /x/;           expect "list /x/" 0 "$alpha"
run list /nowhere/;     expect "list /nowhere/" 2 ""
run diff;               expect "diff, the tree as committed" 0 ""

page b beta > page.html
run diff
expect "diff, the page changed" 1 "-$alpha
+$beta"
run diff --against HEAD~0
expect "diff --against HEAD~0" 1 "-$alpha
+$beta"
run diff --against nosuch; expect "diff --against nosuch" 2 "" "no commit nosuch"

# A made rendering, compared with: one with the committed link, and one without.
mkdir -p "$t/same/x" "$t/other/x"
page a alpha > "$t/same/x/index.html"
page c gamma > "$t/other/x/index.html"
run diff --rendering "$t/same"
expect "diff --rendering, a rendering as the tree was" 1 "-$alpha
+$beta"
run diff --rendering "$t/other"
expect "diff --rendering, another rendering" 1 "+$beta
-/x/${tab}s${tab}gamma${tab}/glossary/#c"
git checkout -q page.html
run diff --rendering "$t/same"; expect "diff --rendering, the same" 0 ""
run diff --rendering "$t/nowhere"; expect "diff --rendering, none there" 2 "" "no rendering at"
# A relative rendering is read from where the script was run.
set +e
out=$(cd "$t" && sh "$script" diff --rendering same 2> "$t/err")
code=$?
set -e
expect "diff --rendering, relative" 0 ""

# A tree the render refuses.
: > refuse
run list; expect "list, the render refused" 2 "" "was refused"
run diff; expect "diff, the render refused" 2 "" "was refused"
rm refuse

run diff --published; expect "diff --published, no rad remote" 2 "" "cannot be had from the seed"

# The script cannot run, for a reason outside its own checks: exit 2, never 1,
# which diff keeps for links that differ. Each is a place the script writes
# made unwritable by a file or a directory standing where it wants the other.
rm -rf target
mkdir target
: > target/glossary-links
run list; expect "list, the work place is a file" 2 "" "cannot make"
run diff; expect "diff, the work place is a file" 2 "" "cannot make"
rm target/glossary-links
mkdir -p target/glossary-links/archive.tar
run diff --against HEAD; expect "diff, the archive cannot be written" 2 "" "cannot be unpacked"
rm -r target/glossary-links/archive.tar
mkdir target/glossary-links/links.out
run diff --rendering "$t/same"; expect "diff, the links cannot be listed" 2 "" "cannot be read"
rm -r target/glossary-links/links.out
rm -f target/glossary-links/render.err
mkdir target/glossary-links/render.err
run list; expect "list, the render's errors cannot be written" 2 "" "was refused"
run diff --rendering "$t/same"; expect "diff, the render's errors cannot be written" 2 "" "was refused"
rm -rf target

GLOSSARY_LINKS_SITE=$t/none
run list; expect "list, no tool" 2 "" "no tool at"

[ "$failed" = 0 ] || exit 1
echo "All of glossary-links's tests pass."
