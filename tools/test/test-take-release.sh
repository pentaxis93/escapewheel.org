#!/bin/sh
set -eu
here=$(cd "$(dirname "$0")/.." && pwd)
t=$(mktemp -d)
trap 'cd /; rm -rf "$t"' EXIT
git init -q "$t/src" && cd "$t/src"
# A folder is taken whatever its name: the number and name of the first
# workings, or a station's slug and a casting's place at it.
for working in 5-trial other trial-2; do
  mkdir -p "workings/$working/release" "workings/$working/notes" "workings/$working/entry"
  printf 'name = "%s"\n' "$working" > "workings/$working/working.toml"
  printf '{"title":"Made-up %s"}\n' "$working" > "workings/$working/release/youtube.json"
  printf 'MADE-UP-PRIVATE-%s\n' "$working" > "workings/$working/private.md"
  printf 'MADE-UP-NOTE-%s\n' "$working" > "workings/$working/notes/a.md"
  printf 'MADE-UP-ENTRY-%s\n' "$working" > "workings/$working/entry/function.md"
done
mkdir -p workings/7-without-release
printf 'number = 7\n' > workings/7-without-release/working.toml
printf 'MADE-UP-DEEP-WORKING\n' > workings/5-trial/notes/working.toml
printf 'MADE-UP-ROOT\n' > root.md
git add -A && git -c user.name=t -c user.email=t@example.invalid commit -q -m made-up
git config uploadpack.allowFilter true
mkdir "$t/out"
sh "$here/take-release.sh" "$t/out" "file://$t/src"
for working in 5-trial other trial-2; do
  cmp "workings/$working/working.toml" "$t/out/workings/$working/working.toml"
  cmp "workings/$working/release/youtube.json" "$t/out/workings/$working/release/youtube.json"
  test ! -e "$t/out/workings/$working/private.md"
  test ! -e "$t/out/workings/$working/notes"
  test ! -e "$t/out/workings/$working/entry"
done
cmp workings/7-without-release/working.toml "$t/out/workings/7-without-release/working.toml"
test ! -e "$t/out/workings/7-without-release/release"
test ! -e "$t/out/workings/5-trial/notes/working.toml"
test ! -e "$t/out/root.md"
# Check every excluded blob without asking Git to fetch missing objects.
git -C "$t/out" rev-list --objects --all --missing=print > "$t/objects"
for path in root.md workings/5-trial/notes/working.toml \
  workings/*/private.md workings/*/notes/a.md workings/*/entry/function.md; do
  blob=$(git hash-object "$path")
  if ! grep -qx "?$blob" "$t/objects"; then
    echo "an excluded file's content reached the clone: $path" >&2; exit 1
  fi
done
# Both ordinary and hidden contents make a destination nonempty. An invalid
# source ensures that status 2 comes from refusal before cloning.
for name in kept.txt .kept; do
  mkdir "$t/nonempty"
  printf 'MADE-UP-KEPT\n' > "$t/nonempty/$name"
  cp -R "$t/nonempty" "$t/before"
  status=0
  sh "$here/take-release.sh" "$t/nonempty" "file://$t/no-repository" \
    > "$t/refusal" 2>&1 || status=$?
  if [ "$status" -ne 2 ]; then
    echo "a nonempty directory was not refused with status 2" >&2; exit 1
  fi
  diff -r "$t/before" "$t/nonempty"
  rm -rf "$t/nonempty" "$t/before"
done
echo "All of take-release's tests pass."
