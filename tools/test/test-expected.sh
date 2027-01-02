#!/bin/sh
# Compares what a reader, a feed reader, and a search engine get of the
# made-up site with what tools/test/expected/ keeps of it. A page is kept as
# its text and those lines of its head and foot that 404.html, kept whole, does
# not hold. After a change that means to move them, --update writes them
# again, and the patch shows a reviewer what moved.
# Usage: sh tools/test/test-expected.sh <rendering> [--update]
set -eu
kept="$(cd "$(dirname "$0")" && pwd)/expected"
cd "$1"
now=$(mktemp -d)
trap 'rm -rf "$now"' EXIT
find . -name '*.html' -o -name '*.md' -o -name '*.xml' -o -name '*.txt' -o -name 'search-*.json' |
  grep -v -e '^./faces/[^/]*/[^/]*[/.][^h]' -e '^./design/' | sort | while read -r file; do
    to=$now/$(echo "$file" | sed 's/-[0-9a-f]\{12\}\././')
    mkdir -p "$(dirname "$to")"
    case $file in
      ./404.html) cat "$file" ;;
      *.html) awk 'NR == FNR { frame[$0]; next }
                   /^<main/ { text = 1 }
                   text || !($0 in frame)
                   /^<\/main>/ { text = 0 }' 404.html "$file" ;;
      *) cat "$file" ;;
    esac | sed 's/-[0-9a-f]\{12\}\./-<hash>./g' > "$to"
done
if [ "${2:-}" = --update ]; then
  rm -rf "$kept" && cp -R "$now" "$kept"
else
  diff -ru "$kept" "$now"
fi
