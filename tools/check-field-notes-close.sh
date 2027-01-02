#!/bin/sh
# Say whether the Field notes of a fresh sparse intake go up. They do where
# field-notes.closed, the operator's yes, names the text's exact bytes.
# Anything less is no yes, and the entry goes up without the section.
# Usage: check-field-notes-close.sh <working's folder in the intake> [<entry>]
# Prints "with" or "without". Given the entry's directory, fails unless the
# entry holds that same text, or no section.
set -eu
working=${1:?pass the working folder in the sparse intake}
close=$working/field-notes.closed
notes=$working/entry/field-notes.md
for each in "$close" "$notes" ${2:+"$2/field-notes.md"}; do
  if test -L "$each" || { test -e "$each" && test ! -f "$each"; }; then
    echo "check-field-notes-close: not a plain file: $each" >&2; exit 1
  fi
done
section=without
if test -f "$close" && test -f "$notes"; then
  blob=$(git -C "$working" hash-object -- entry/field-notes.md)
  if printf '%s\n' "$blob" | cmp -s - "$close"; then section=with; fi
fi
if [ "$#" -eq 2 ]; then
  if [ "$section" = with ]; then
    cmp -- "$notes" "$2/field-notes.md" || exit 1
  elif test -e "$2/field-notes.md"; then
    echo "check-field-notes-close: $2 holds Field notes without the operator's yes" >&2; exit 1
  fi
fi
echo "$section"
