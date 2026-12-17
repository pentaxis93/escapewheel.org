#!/bin/sh
set -eu
here=$(cd "$(dirname "$0")/.." && pwd)
t=$(mktemp -d)
trap 'rm -rf "$t"' EXIT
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
w=workings/5-trial
printf "none\n" > "$w/field-notes.closed"
printf 'One\n\nTwo\n\nThree\n' > "$w/entry/instructions.md"
cp "$w/entry/instructions.md" "$t/saved"
git add -A && git -c user.name=t -c user.email=t@example.invalid commit -q -m made-up
git config uploadpack.allowFilter true
# Let the disposable source receive each retirement from its sparse clone.
git config receive.denyCurrentBranch updateInstead
secret=$(printf 'SECRET-OPAL\n' | git hash-object --stdin)
mkdir "$t/out"
sh "$here/take-entry.sh" 5-trial "$t/out" "file://$t/src"
test -f "$t/out/workings/5-trial/working.toml"
test -f "$t/out/$w/field-notes.closed"
check_close() {
  sh "$here/check-field-notes-close.sh" "$t/out/$w" "$@"
}
close="$t/out/$w/field-notes.closed"
notes="$t/out/$w/entry/field-notes.md"
check_close
printf 'A public observation.\n' > "$notes"
if check_close; then exit 1; fi
git hash-object --no-filters -- "$notes" > "$close"
check_close
mkdir "$t/candidate"
cp "$notes" "$t/candidate/field-notes.md"
check_close "$t/candidate"
printf 'An edit to the candidate.\n' >> "$t/candidate/field-notes.md"
if check_close "$t/candidate"; then exit 1; fi
printf 'A later addition.\n' >> "$notes"
if check_close; then exit 1; fi
rm "$close" "$notes"
if check_close; then exit 1; fi
printf 'none\n' > "$close"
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
# Retire just the reviewed files. Keep a withheld set in the sparse view
# even if the bytes are malformed or published work arrives in between.
commit_fixture() {
  git -c user.name=t -c user.email=t@example.invalid commit -qm "$1"
}
take_again() {
  sh "$here/take-entry.sh" 5-trial "$t/$1" "file://$t/src"
  git -C "$t/$1" rev-parse --verify HEAD > "$t/$1.commit"
  git -C "$t/$1" rev-list --objects --all --missing=print | grep -qx "?$secret"
}
unchanged() (
  cd "$t/$1" || exit 1
  taken=$(cat "../$1.commit") || exit 1
  git rev-parse --verify "${taken}^{commit}" >/dev/null || exit 1
  git pull -q --ff-only || exit 1
  git diff --quiet "$taken" HEAD -- "$w/working.toml" "$w/entry" || exit 1
  git diff --quiet HEAD -- "$w/working.toml" "$w/entry" || exit 1
  git diff --cached --quiet HEAD -- "$w/working.toml" "$w/entry"
)

file=$w/entry/instructions.md
cmp "$t/saved" "$t/out/$file"
git rm -q -- "$w/entry/function.md"
commit_fixture 'Retire only the published file'
take_again withheld
cmp "$t/saved" "$t/withheld/$file"
test ! -e "$t/withheld/$w/entry/function.md"
unchanged withheld
take_again dirty
printf 'changed\n' >> "$t/dirty/$file"
if unchanged dirty; then
  echo 'a local edit passed the retirement check' >&2
  exit 1
fi
git -C "$t/dirty" add "$file"
cp "$t/saved" "$t/dirty/$file"
if unchanged dirty; then
  echo 'a staged edit passed the retirement check' >&2
  exit 1
fi

printf 'One\n\nTwo\n\n\377\n' > "$file"
printf 'It clears.\n' > "$w/entry/function.md"
printf 'number = 5\nstage = "interviewed"\ninstructions = "saved"\ninstructions_written = 2026-12-11\n' > "$w/working.toml"
git add "$w/entry" "$w/working.toml"
commit_fixture 'Change the draft after intake'
if unchanged withheld; then
  echo 'a changed draft passed the retirement check' >&2
  exit 1
fi
take_again damaged
cmp "$file" "$t/damaged/$file"
unchanged damaged
(
  cd "$t/damaged"
  git rm -q -- "$w/entry/function.md"
  sed -i 's/^stage = .*/stage = "published"/' "$w/working.toml"
  { printf 'entry = "https://escapewheel.org/entries/5-trial/"\n'; cat "$w/working.toml"; } > "$w/working.toml.new"
  mv "$w/working.toml.new" "$w/working.toml"
  git add "$w/working.toml"
  commit_fixture 'Retire only the reviewed file beside damaged bytes'
  git push -q origin HEAD
  git rev-list --objects --all --missing=print | grep -qx "?$secret"
)
take_again held
cmp "$t/damaged/$file" "$t/held/$file"
grep -qx 'stage = "published"' "$t/held/$w/working.toml" || {
  echo "the first retirement did not publish the stage" >&2
  exit 1
}
grep -qx 'entry = "https://escapewheel.org/entries/5-trial/"' "$t/held/$w/working.toml"
cp "$t/saved" "$file"
git add "$file"
commit_fixture 'Recover the original'
take_again recovered
unchanged recovered
# Stand in for the verified, published copy.
(
  cd "$t/recovered"
  cmp "$t/saved" "$file"
  git rm -q -- "$file"
  test "$(git diff --cached --name-only)" = "$file"
  commit_fixture 'Retire the verified set'
  git push -q origin HEAD
  git rev-list --objects --all --missing=print | grep -qx "?$secret"
)
take_again retired
test ! -e "$t/retired/$file"
cmp "$t/held/$w/working.toml" "$t/retired/$w/working.toml"

# A complete publication and a confirmed unfinished, undelivered fragment.
for state in published fragment pending; do
  mkdir -p "$w/entry"
  printf 'It clears.\n' > "$w/entry/function.md"
  printf 'number = 5\nstage = "interviewed"\n' > "$w/working.toml"
  if [ "$state" = published ]; then
    printf 'instructions = "saved"\ninstructions_written = 2026-12-11\n' >> "$w/working.toml"
    cp "$t/saved" "$file"
  else
    printf 'instructions = "pending"\n' >> "$w/working.toml"
    if [ "$state" = fragment ]; then printf 'One\n\nTw' > "$file"; fi
  fi
  git add "$w/entry" "$w/working.toml"
  commit_fixture 'Prepare a draft'
  take_again "$state"
  unchanged "$state"
  cmp "$w/working.toml" "$t/$state/$w/working.toml"
  if [ "$state" = pending ]; then
    test ! -e "$t/$state/$file"
    git rm -q -- "$w/entry/function.md"
  else
    cmp "$file" "$t/$state/$file"
    git rm -q -- "$w/entry/function.md" "$file"
  fi
  sed -i 's/^stage = .*/stage = "published"/' "$w/working.toml"
  git add "$w/working.toml"
  commit_fixture 'Retire the reviewed files together'
  take_again "$state-after"
  test ! -e "$t/$state-after/$w/entry"
  grep -qx 'stage = "published"' "$t/$state-after/$w/working.toml"
done

echo "All of take-entry's tests pass."
