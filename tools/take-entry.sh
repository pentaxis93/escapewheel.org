#!/bin/sh
# Take one working's entry, metadata, and Field Notes close, using a clone
# with no blobs and a sparse checkout of those paths.
# Usage: take-entry.sh <working's folder> <empty directory> [<repository>]
# The folder is named by its station's slug, as separation, and a later
# casting's by its place among the station's castings as well, as separation-2.
# Which station and which Thread number a working has are in its working.toml
# alone: a slug may itself end in a hyphen and a word. A working that answers
# a face takes its station from that face, so it need give none. It has no
# sealing, so it gives the day of the operator's word to publish it instead.
set -eu
LC_ALL=C
export LC_ALL
working=$1
into=$2
from=${3:-https://github.com/pentaxis93/sigil-workings.git}
case $working in
  '' | [!a-z]* | *[!a-z0-9-]* | *--* | *-)
    echo "take-entry: not a working's folder name: $working" >&2; exit 2 ;;
esac
if [ -n "$(ls -A "$into" 2>/dev/null)" ]; then
  echo "take-entry: $into is not empty" >&2; exit 2
fi
# A GitHub repository is read with its deploy key, and with the account's
# stored login until the key is added there, at an hour no one knows. A
# session's GIT_SSH_COMMAND would take the key's place, and no run has anyone
# to answer a prompt.
unset GIT_SSH_COMMAND
export GIT_TERMINAL_PROMPT=0
key=$HOME/.ssh/id_ed25519_workings
ssh="ssh -F /dev/null -o IdentityFile='$key' -o IdentitiesOnly=yes -o BatchMode=yes -o StrictHostKeyChecking=yes -o UserKnownHostsFile=/etc/github-mirrors/known_hosts"
repository=${from#https://github.com/}
by_key=missing
if [ -r "$key" ] && [ "$repository" != "$from" ] &&
  by_key=$(git clone -c "core.sshCommand=$ssh" --quiet --filter=blob:none \
    --no-checkout --depth 1 "git@github.com:$repository" "$into" 2>&1); then
  :
elif ! by_login=$(git clone -c credential.helper= -c 'credential.helper=!gh auth git-credential' \
  --quiet --filter=blob:none --no-checkout --depth 1 "$from" "$into" 2>&1); then
  gh auth token --hostname github.com > /dev/null 2>&1 || by_login=missing
  printf '%s\n' "take-entry: cannot read $from" "key $key: $by_key" "login: $by_login" >&2
  exit 1
fi
cd "$into"
git sparse-checkout init --no-cone
git sparse-checkout set "/workings/$working/working.toml" \
  "/workings/$working/field-notes.closed" "/workings/$working/entry/"
git checkout --quiet
test -f "workings/$working/working.toml" || {
  echo "take-entry: no working.toml for $working" >&2; exit 1; }
# A key below a table's header is that table's, so the fields are read above it.
top=$(sed '/^[[:space:]]*\[/,$d' "workings/$working/working.toml")
word='station[[:space:]]*=[[:space:]]*"[a-z0-9-]+"'
if printf '%s\n' "$top" | grep -Eq '^[[:space:]]*answers[[:space:]]*='; then
  word='publish[[:space:]]*=[[:space:]]*[0-9]{4}-[0-9]{2}-[0-9]{2}'
fi
for field in "$word" 'thread[[:space:]]*=[[:space:]]*[1-9][0-9]*'; do
  printf '%s\n' "$top" | grep -Eq "^[[:space:]]*$field[[:space:]]*(#.*)?\$" || {
    echo "take-entry: $working's working.toml gives no ${field%%[*} above its tables" >&2; exit 1; }
done
