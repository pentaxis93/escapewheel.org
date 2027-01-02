#!/bin/sh
set -eu
here=$(cd "$(dirname "$0")/.." && pwd)
t=$(mktemp -d)
trap 'rm -rf "$t"' EXIT
git init -q "$t/src" && cd "$t/src"
mkdir -p workings/trial/entry workings/trial/notes workings/other
# A later casting at the same station has a folder of its own.
mkdir -p workings/trial-2/entry
printf 'station = "trial"\nthread = 9\n' > workings/trial-2/working.toml
printf 'It clears again.\n' > workings/trial-2/entry/function.md
printf 'SECRET-OPAL\n' > workings/trial-2/private-field-notes.md
# A station's slug can be of several words, and a folder can lack its
# metadata, or hold a working that is not cast and so has no Thread number.
# TOML leaves the spaces about a key and its value to the writer.
mkdir -p workings/the-long-trial/entry workings/bare/entry workings/forming/entry
printf 'station="the-long-trial"\n  thread  =7 # cast\n' > workings/the-long-trial/working.toml
for each in the-long-trial bare forming; do
  printf 'It charges.\n' > "workings/$each/entry/function.md"
done
printf 'station = "forming"\nstage = "forming"\n' > workings/forming/working.toml
printf 'station = "trial"\nthread = 5\nstage = "built"\n' > workings/trial/working.toml
# A song that answers a face whose station is not known gives no station.
mkdir -p workings/trial-3/entry workings/lost/entry
printf 'answers = "Trial"\nthread = 11\npublish = 2026-12-31 # said\n[song]\n' > workings/trial-3/working.toml
# Its word to publish is missing, under a table, or no date.
for each in unsaid misplaced quoted; do mkdir -p "workings/$each/entry"; done
printf 'answers = "Trial"\nthread = 13\n[song]\n' > workings/unsaid/working.toml
printf 'answers = "Trial"\nthread = 14\n[song]\npublish = 2026-12-31\n' > workings/misplaced/working.toml
printf 'answers = "Trial"\nthread = 15\npublish = "2026-12-31"\n' > workings/quoted/working.toml
printf 'thread = 12\n' > workings/lost/working.toml
printf 'It is sung.\n' | tee workings/lost/entry/song.md > workings/trial-3/entry/song.md
printf 'It clears.\n' > workings/trial/entry/function.md
printf 'SECRET-OPAL\n' > workings/trial/private-field-notes.md
printf 'SECRET-OPAL\n' > workings/trial/notes/a.md
printf 'SECRET-OPAL\n' > workings/other/intent.md
w=workings/trial
printf 'none\n' > "$w/field-notes.closed"
function=$w/entry/function.md
formulation=$w/entry/formulation.md
printf 'A statement and its derivation.\n' > "$formulation"
cp "$formulation" "$t/formulation"
git add -A && git -c user.name=t -c user.email=t@example.invalid commit -q -m made-up
git config uploadpack.allowFilter true
# Let the disposable source receive each retirement from its sparse clone.
git config receive.denyCurrentBranch updateInstead
secret=$(printf 'SECRET-OPAL\n' | git hash-object --stdin)
mkdir "$t/out"
sh "$here/take-entry.sh" trial "$t/out" "file://$t/src"
test -f "$t/out/workings/trial/working.toml"
test -f "$t/out/$w/field-notes.closed"
# The section goes up with the operator's yes to its exact bytes, and the
# entry goes up without it otherwise.
section() {
  expected=$1
  shift
  got=$(sh "$here/check-field-notes-close.sh" "$t/out/$w" "$@") || return 1
  [ "$got" = "$expected" ] || { echo "the section: $got, not $expected" >&2; return 1; }
}
close="$t/out/$w/field-notes.closed"
notes="$t/out/$w/entry/field-notes.md"
mkdir "$t/candidate"
section without "$t/candidate"
printf 'A public observation.\n' > "$notes"
section without "$t/candidate"
cp "$notes" "$t/candidate/field-notes.md"
if section without "$t/candidate" 2> "$t/why"; then exit 1; fi
grep -q "without the operator's yes" "$t/why"
git hash-object --no-filters -- "$notes" > "$close"
section with "$t/candidate"
printf 'An edit to the candidate.\n' >> "$t/candidate/field-notes.md"
if section with "$t/candidate" > "$t/why" 2>&1; then exit 1; fi
rm "$t/candidate/field-notes.md"
if section with "$t/candidate" > "$t/why" 2>&1; then exit 1; fi
printf 'A later addition.\n' >> "$notes"
section without "$t/candidate"
rm "$close"
section without "$t/candidate"
ln -s "$notes" "$close"
if section without 2> "$t/why"; then exit 1; fi
rm "$close" "$notes"
section without "$t/candidate"
printf 'none\n' > "$close"
test -f "$t/out/workings/trial/entry/function.md"
test ! -e "$t/out/workings/trial/private-field-notes.md"
test ! -e "$t/out/workings/trial/notes"
test ! -e "$t/out/workings/other"
test ! -e "$t/out/workings/trial-2"
# A later casting's folder is taken as any other, and the first casting's
# is not taken with it.
sh "$here/take-entry.sh" trial-2 "$t/later" "file://$t/src"
test -f "$t/later/workings/trial-2/working.toml"
test -f "$t/later/workings/trial-2/entry/function.md"
test ! -e "$t/later/workings/trial-2/private-field-notes.md"
test ! -e "$t/later/workings/trial"
sh "$here/take-entry.sh" trial-3 "$t/answer" "file://$t/src"
test -f "$t/answer/workings/trial-3/entry/song.md"
if sh "$here/take-entry.sh" lost "$t/lost" "file://$t/src" 2> "$t/lost.err"; then exit 1; fi
grep -q 'gives no station' "$t/lost.err"
# The private files' one blob is missing from the clone: listed as missing,
# and so never fetched. rev-list with --missing=print fetches nothing.
if ! git -C "$t/out" rev-list --objects --all --missing=print | grep -qx "?$secret"; then
  echo "a private file's content reached the clone" >&2; exit 1
fi
two_lines=$(printf 'trial\n../other')
for name in ../trial /trial '*' 'trial*' trial/entry trial/../other . .. '' \
  5-trial 5-trial-2 5 Trial trial_2 -trial trial- trial--2 'trial 2' "$two_lines"; do
  if sh "$here/take-entry.sh" "$name" "$t/bad" "file://$t/src" 2>/dev/null; then
    echo "a name that is not a working's folder was accepted: $name" >&2; exit 1
  fi
  if [ -e "$t/bad" ]; then
    echo "a name that is not a working's folder was cloned for: $name" >&2; exit 1
  fi
done
sh "$here/take-entry.sh" the-long-trial "$t/long" "file://$t/src"
test -f "$t/long/workings/the-long-trial/working.toml"
test -f "$t/long/workings/the-long-trial/entry/function.md"
refused() {
  if sh "$here/take-entry.sh" "$1" "$t/refused-$1" "file://$t/src" 2> "$t/why"; then
    echo "a working with $2 was taken: $1" >&2; exit 1
  fi
  grep -q "$2" "$t/why"
}
refused absent 'no working.toml'
refused bare 'no working.toml'
refused forming 'no thread'
refused unsaid 'no publish above'
refused misplaced 'no publish above'
refused quoted 'no publish above'
# Retire the reviewed Function and keep Formulation in the sparse view.
commit_fixture() {
  git -c user.name=t -c user.email=t@example.invalid commit -qm "$1"
}
take_again() {
  sh "$here/take-entry.sh" trial "$t/$1" "file://$t/src"
  git -C "$t/$1" rev-parse --verify HEAD > "$t/$1.commit"
  git -C "$t/$1" rev-list --objects --all --missing=print | grep -qx "?$secret"
}
unchanged() (
  cd "$t/$1" || exit 1
  taken=$(cat "../$1.commit") || exit 1
  git rev-parse --verify "${taken}^{commit}" >/dev/null || exit 1
  git pull -q --ff-only || exit 1
  git diff --quiet "$taken" HEAD -- "$w/working.toml" "$w/field-notes.closed" "$w/entry" || exit 1
  git diff --quiet HEAD -- "$w/working.toml" "$w/field-notes.closed" "$w/entry" || exit 1
  git diff --cached --quiet HEAD -- "$w/working.toml" "$w/field-notes.closed" "$w/entry"
)

cmp "$t/formulation" "$t/out/$formulation"
(
  cd "$t/out"
  git rm -q -- "$function"
  sed -i 's/^stage = .*/stage = "published"/' "$w/working.toml"
  printf 'entry = "https://escapewheel.org/entries/made-up/"\n' >> "$w/working.toml"
  git add "$w/working.toml"
  commit_fixture 'Retire only the reviewed Function'
  git push -q origin HEAD
  git rev-list --objects --all --missing=print | grep -qx "?$secret"
)
take_again retained
cmp "$t/formulation" "$t/retained/$formulation"
test ! -e "$t/retained/$function"
cmp "$w/field-notes.closed" "$t/retained/$w/field-notes.closed"
grep -qx 'stage = "published"' "$t/retained/$w/working.toml"
grep -qx 'entry = "https://escapewheel.org/entries/made-up/"' "$t/retained/$w/working.toml"
unchanged retained

take_again dirty
printf 'A local edit.\n' >> "$t/dirty/$formulation"
if unchanged dirty; then
  echo 'a local edit passed the retirement check' >&2
  exit 1
fi
git -C "$t/dirty" add "$formulation"
cp "$t/formulation" "$t/dirty/$formulation"
if unchanged dirty; then
  echo 'a staged edit passed the retirement check' >&2
  exit 1
fi

printf 'An edit after intake.\n' >> "$formulation"
git add "$formulation"
commit_fixture 'Change Formulation after intake'
if unchanged retained; then
  echo 'a changed draft passed the retirement check' >&2
  exit 1
fi
take_again moved
cmp "$formulation" "$t/moved/$formulation"
unchanged moved

printf 'A new public observation.\n' > "$w/entry/field-notes.md"
git hash-object --no-filters -- "$w/entry/field-notes.md" > "$t/moved/$w/field-notes.closed"
if unchanged moved; then
  echo 'a changed Field Notes close passed the retirement check' >&2
  exit 1
fi

# The optional built tool checks the same sparse intake. The ordinary shell
# test remains usable before any tools have been built.
if [ -n "${SONG_MAP:-}" ]; then
  mkdir -p workings/film/entry workings/film/release
  digest=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
  printf 'station = "film"\nthread = 3\n[song.master]\nsha256 = "%s"\n[film]\nsha256 = "%s"\nbytes = 10\nmaster_sha256 = "%s"\nmap_sha256 = "%s"\n' "$digest" "$digest" "$digest" "$digest" > workings/film/working.toml
  printf 'A song.\n' > workings/film/entry/song.md
  printf 'PRIVATE-MAP\n' > workings/film/song-map.md
  printf 'PRIVATE-RELEASE\n' > workings/film/release/film.json
  git add workings/film
  commit_fixture 'Add a film casting'
  sh "$here/take-entry.sh" film "$t/film" "file://$t/src"
  rev=$(git -C "$t/film" rev-parse HEAD)
  guard() { "$SONG_MAP" entry-check "$t/film" film "$rev"; }
  guard
  # Unpack the sparse clone locally, then remove its release tree. An invalid
  # external remote leaves a marker if Git tries to fetch the missing object.
  cp -a "$t/film" "$t/broken"
  release_tree=$(git -C "$t/broken" rev-parse HEAD:workings/film/release)
  mkdir "$t/packs"
  mv "$t/broken/.git/objects/pack/"* "$t/packs/"
  for pack in "$t/packs/"*.pack; do
    GIT_NO_LAZY_FETCH=1 git -C "$t/broken" unpack-objects -r < "$pack"
  done
  tree_dir=$(printf '%s' "$release_tree" | cut -c1-2)
  tree_rest=$(printf '%s' "$release_tree" | cut -c3-)
  test -f "$t/broken/.git/objects/$tree_dir/$tree_rest"
  rm -f "$t/broken/.git/objects/$tree_dir/$tree_rest"
  git -C "$t/broken" config remote.origin.url "ext::touch $t/network-attempt"
  git -C "$t/broken" config protocol.ext.allow always
  if "$SONG_MAP" entry-check "$t/broken" film "$rev" 2> "$t/tree.err"; then echo 'missing release tree accepted' >&2; exit 1; fi
  test ! -e "$t/network-attempt"
  grep -q 'git ls-tree failed:' "$t/tree.err"
  (cd "$t" && "$SONG_MAP" entry-check film film "$rev")
  test ! -e "$t/film/workings/film/release"
  test ! -e "$t/film/workings/film/song-map.md"
  map_blob=$(printf 'PRIVATE-MAP\n' | git hash-object --stdin)
  git -C "$t/film" rev-list --objects --all --missing=print | grep -qx "?$map_blob"
  release_blob=$(printf 'PRIVATE-RELEASE\n' | git hash-object --stdin)
  git -C "$t/film" rev-list --objects --all --missing=print | grep -qx "?$release_blob"
  printf '# changed\n' >> "$t/film/workings/film/working.toml"
  if guard; then echo 'changed metadata accepted' >&2; exit 1; fi
  git -C "$t/film" checkout -q -- workings/film/working.toml
  # Every case is a new committed tree, then a fresh sparse intake.
  check_variant() {
    commit_fixture "$1"
    rm -rf "$t/film"
    sh "$here/take-entry.sh" film "$t/film" "file://$t/src"
    rev=$(git -C "$t/film" rev-parse HEAD)
    if guard; then echo "invalid film accepted: $1" >&2; exit 1; fi
  }
  cp workings/film/working.toml "$t/valid-film.toml"
  sed 's/\[song.master\]/[song]/; /\[song\]/{n;d;}' "$t/valid-film.toml" > workings/film/working.toml
  git add workings/film/working.toml
  check_variant 'Missing song master'
  sed "s/^sha256 = \"$digest\"$/sha256 = \"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb\"/" "$t/valid-film.toml" > workings/film/working.toml
  git add workings/film/working.toml
  check_variant 'Replaced song master'
  cp "$t/valid-film.toml" workings/film/working.toml
  rm workings/film/release/film.json
  git add -A workings/film
  check_variant 'Missing film package'
  printf 'PRIVATE-RELEASE\n' > workings/film/release/film.json
  printf 'other\n' > workings/film/release/youtube.json
  git add -A workings/film
  check_variant 'Both package names'
  rm workings/film/release/youtube.json workings/film/release/film.json
  ln -s target workings/film/release/film.json
  git add -A workings/film
  check_variant 'Film package is a symlink'
  rm workings/film/release/film.json
  rmdir workings/film/release
  printf 'not a tree\n' > workings/film/release
  git add -A workings/film
  check_variant 'Release is a file'
  rm workings/film/release
  mkdir workings/film/release
  printf 'PRIVATE-RELEASE\n' > workings/film/release/film.json
  printf 'station = "film"\nthread = 3\n[song]\n' > workings/film/working.toml
  git add -A workings/film
  check_variant 'Orphan film package'
  printf 'station = "film"\nthread = 3\n[song]\n[film]\n' > workings/film/working.toml
  git add -A workings/film
  check_variant 'Incomplete film record'
  rm workings/film/release/film.json
  printf 'station = "film"\nthread = 3\n[song]\n' > workings/film/working.toml
  git add -A workings/film
  commit_fixture 'Ordinary song'
  rm -rf "$t/film"
  sh "$here/take-entry.sh" film "$t/film" "file://$t/src"
  rev=$(git -C "$t/film" rev-parse HEAD)
  guard
  previous=$rev
  printf 'late release\n' > workings/film/release/youtube.json
  git add workings/film/release/youtube.json
  commit_fixture 'Change release after intake'
  git -C "$t/film" fetch -q --depth=2 origin
  git -C "$t/film" reset -q --hard FETCH_HEAD
  if "$SONG_MAP" entry-check "$t/film" film "$previous" 2> "$t/revision.err"; then echo 'wrong revision accepted' >&2; exit 1; fi
  grep -q 'intake revision changed' "$t/revision.err"
  sh "$here/take-entry.sh" film "$t/fresh" "file://$t/src"
  git -C "$t/film" ls-tree "$previous" -- workings/film/release > "$t/release-before"
  git -C "$t/fresh" ls-tree HEAD -- workings/film/release > "$t/release-after"
  if cmp -s "$t/release-before" "$t/release-after"; then echo 'late release change missed' >&2; exit 1; fi
fi

echo "All of take-entry's tests pass."
