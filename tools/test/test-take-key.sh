#!/bin/sh
# Both take tools read their repository with its deploy key, and with the
# stored login until the key is added at GitHub. ssh, gh, and GitHub are
# stand-ins, and nothing here reaches the network.
set -eu
here=$(cd "$(dirname "$0")/.." && pwd)
t=$(mktemp -d)
trap 'cd /; rm -rf "$t"' EXIT
git init -q "$t/src" && cd "$t/src"
mkdir -p workings/trial/entry
printf 'station = "trial"\nthread = 1\n' > workings/trial/working.toml
git add -A && git -c user.name=t -c user.email=t@example.invalid commit -q -m made-up
git config uploadpack.allowFilter true
mkdir -p "$t/bin" "$t/home/.ssh"
# ssh is GitHub as a deploy key meets it: a key it has been given reads the
# one repository.
cat > "$t/bin/ssh" <<'EOF'
#!/bin/sh
case " $* " in
  *' -F /dev/null '*' -o IdentitiesOnly=yes '*) ;;
  *) echo "the stand-in ssh was offered more than the key: $*" >&2; exit 255 ;;
esac
while [ $# -gt 2 ]; do
  case $1 in IdentityFile=*) key=${1#IdentityFile=} ;; esac
  shift
done
[ "$1 $2" = "git@github.com git-upload-pack 'pentaxis93/sigil-workings.git'" ] &&
  grep -qx added "$key" ||
  { echo 'git@github.com: Permission denied (publickey).' >&2; exit 255; }
exec git upload-pack "$HOME/../src"
EOF
printf '#!/bin/sh\ntest -e "$HOME/login"\n' > "$t/bin/gh"
chmod +x "$t/bin/ssh" "$t/bin/gh"
unset XDG_CONFIG_HOME GIT_CONFIG_GLOBAL
# A session's own ssh command must not take the key's place.
export HOME="$t/home" PATH="$t/bin:$PATH" GIT_CONFIG_NOSYSTEM=1 GIT_SSH_COMMAND=false
key=$HOME/.ssh/id_ed25519_workings
# The stored login reaches the repository over HTTPS, and without it nothing does.
login() {
  to=nothing
  rm -f "$HOME/login"
  if [ "$1" = stored ]; then to=src; touch "$HOME/login"; fi
  printf '[url "file://%s"]\n\tinsteadOf = https://github.com/pentaxis93/sigil-workings.git\n' \
    "$t/$to" > "$HOME/.gitconfig"
}
take() {
  rm -rf "$t/out"
  mkdir "$t/out"
  case $tool in
    take-entry) sh "$here/take-entry.sh" trial "$t/out" 2> "$t/why" ;;
    take-release) sh "$here/take-release.sh" "$t/out" 2> "$t/why" ;;
  esac && test -f "$t/out/workings/trial/working.toml"
}
says() {
  if take; then echo "$tool read the repository without a way in" >&2; exit 1; fi
  for line in "$@"; do
    grep -qF -- "$line" "$t/why" || { echo "$tool did not say: $line" >&2; cat "$t/why" >&2; exit 1; }
  done
}
for tool in take-entry take-release; do
  rm -f "$key"
  login stored
  take
  echo pending > "$key"
  take
  login removed
  says "key $key: git@github.com: Permission denied" 'login: missing'
  rm "$key"
  says "key $key: missing" 'login: missing'
  echo added > "$key"
  take
  # The clone keeps the key for what is read and pushed from it later.
  env -u GIT_SSH_COMMAND git -C "$t/out" pull -q --ff-only
done
echo "All of the take tools' key tests pass."
