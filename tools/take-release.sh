#!/bin/sh
# Take every working's working.toml and release/ from sigil-workings, and
# nothing else: a clone with no blobs, and a checkout of those two paths.
# Usage: take-release.sh <empty directory> [<repository>]
set -eu
into=$1
from=${2:-https://github.com/pentaxis93/sigil-workings.git}
if [ -n "$(ls -A "$into" 2>/dev/null)" ]; then
  echo "take-release: $into is not empty" >&2; exit 2
fi
# A GitHub repository is read with its deploy key, and with the account's
# stored login until the key is added there, at an hour no one knows. A
# session's GIT_SSH_COMMAND would take the key's place, and no run has anyone
# to answer a prompt.
unset GIT_SSH_COMMAND
export GIT_TERMINAL_PROMPT=0
key=$HOME/.ssh/id_ed25519_workings
ssh="ssh -F /dev/null -i '$key' -o IdentitiesOnly=yes -o BatchMode=yes -o StrictHostKeyChecking=yes -o UserKnownHostsFile=/etc/github-mirrors/known_hosts"
repository=${from#https://github.com/}
by_key=missing
if [ -r "$key" ] && [ "$repository" != "$from" ] &&
  by_key=$(git clone -c "core.sshCommand=$ssh" --quiet --filter=blob:none \
    --no-checkout --depth 1 "git@github.com:$repository" "$into" 2>&1); then
  :
elif ! by_login=$(git -c credential.helper= -c 'credential.helper=!gh auth git-credential' \
  clone --quiet --filter=blob:none --no-checkout --depth 1 "$from" "$into" 2>&1); then
  gh auth token --hostname github.com > /dev/null 2>&1 || by_login=missing
  printf '%s\n' "take-release: cannot read $from" "key $key: $by_key" "login: $by_login" >&2
  exit 1
fi
cd "$into"
git config credential.helper '!gh auth git-credential'
git sparse-checkout init --no-cone
git sparse-checkout set '/workings/*/working.toml' '/workings/*/release/'
git checkout --quiet
