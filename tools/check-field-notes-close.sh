#!/bin/sh
# Check the close against the bytes in a fresh sparse intake.
set -eu
working=${1:?pass the working folder in the sparse intake}
close=$working/field-notes.closed
notes=$working/entry/field-notes.md
test -f "$close" && test ! -L "$close" || exit 1
if test -L "$notes"; then
  exit 1
elif test -f "$notes"; then
  expected=$(git -C "$working" hash-object -- entry/field-notes.md) || exit 1
elif test -e "$notes"; then
  exit 1
else
  expected=none
fi
printf '%s\n' "$expected" | cmp -s - "$close" || exit 1
if [ "$#" -eq 2 ]; then
  candidate=$2/field-notes.md
  test ! -L "$candidate" || exit 1
  if [ "$expected" = none ]; then
    test ! -e "$candidate"
  else
    test -f "$candidate" && cmp -s -- "$notes" "$candidate"
  fi
fi
