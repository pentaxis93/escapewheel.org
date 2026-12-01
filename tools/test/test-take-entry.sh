#!/bin/sh
set -eu
here=$(cd "$(dirname "$0")/.." && pwd)
t=$(mktemp -d)
git init -q "$t/src" && cd "$t/src"
mkdir -p workings/5-trial/entry workings/5-trial/notes workings/6-other
# A later casting at the same station has a folder of its own.
mkdir -p workings/5-trial-2/entry
printf 'number = 5\n' > workings/5-trial-2/working.toml
printf 'It clears again.\n' > workings/5-trial-2/entry/function.md
printf 'SECRET-OPAL\n' > workings/5-trial-2/private-field-notes.md
printf 'number = 5\n' > workings/5-trial/working.toml
printf 'It clears.\n' > workings/5-trial/entry/function.md
printf 'SECRET-OPAL\n' > workings/5-trial/private-field-notes.md
printf 'SECRET-OPAL\n' > workings/5-trial/notes/a.md
printf 'SECRET-OPAL\n' > workings/6-other/intent.md
git add -A && git -c user.name=t -c user.email=t@example.invalid commit -q -m made-up
git config uploadpack.allowFilter true
secret=$(printf 'SECRET-OPAL\n' | git hash-object --stdin)
mkdir "$t/out"
sh "$here/take-entry.sh" 5-trial "$t/out" "file://$t/src"
test -f "$t/out/workings/5-trial/working.toml"
test -f "$t/out/workings/5-trial/entry/function.md"
test ! -e "$t/out/workings/5-trial/private-field-notes.md"
test ! -e "$t/out/workings/5-trial/notes"
test ! -e "$t/out/workings/6-other"
test ! -e "$t/out/workings/5-trial-2"
# A later casting's folder is taken as any other, and the first casting's
# is not taken with it.
sh "$here/take-entry.sh" 5-trial-2 "$t/later" "file://$t/src"
test -f "$t/later/workings/5-trial-2/working.toml"
test -f "$t/later/workings/5-trial-2/entry/function.md"
test ! -e "$t/later/workings/5-trial-2/private-field-notes.md"
test ! -e "$t/later/workings/5-trial"
# The private files' one blob is missing from the clone: listed as missing,
# and so never fetched. rev-list with --missing=print fetches nothing.
if ! git -C "$t/out" rev-list --objects --all --missing=print | grep -qx "?$secret"; then
  echo "a private file's content reached the clone" >&2; exit 1
fi
for name in ../5-trial '*' '5-*' 5-trial/entry ''; do
  if sh "$here/take-entry.sh" "$name" "$t/bad" "file://$t/src" 2>/dev/null; then
    echo "a name that is not a working's folder was accepted: $name" >&2; exit 1
  fi
  if [ -e "$t/bad" ]; then
    echo "a name that is not a working's folder was cloned for: $name" >&2; exit 1
  fi
done
echo "All of take-entry's tests pass."
