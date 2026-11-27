# Helpers for the sitting script's tests. Sourced by tools/test/test-sitting.sh.

ROOT=$(cd "$(dirname "$0")/../.." && pwd)
FIXTURES=$ROOT/tools/test/fixtures
FIRST_PKG=com.example.watchfacepush.panthera
PERSONAL_PKG=com.example.watchfacepush.secretgarden
SV_PKG=com.example.watchfacepush.saltandvoid
PUJIE_PKG=com.example.watchfacepush.allfaces
ADDRESS=10.0.0.5:37001
FAILED=0
REAL_SLEEP=$(command -v sleep)
# The shell the script runs under: SITTING_SHELL=dash tries it under dash.
SHELL_UNDER_TEST=${SITTING_SHELL:-sh}

# setup FIRST-PACKAGE-NAME FIRST-FIXTURE: a fresh stand-in watch whose active
# face is the first package, which becomes Salt & Void after the first pull.
setup() {
	T=$(mktemp -d "${TMPDIR:-/tmp}/sitting-test.XXXXXX")
	STANDIN=$T/standin
	OUTD=$T/out
	mkdir -p "$STANDIN/apk" "$OUTD" "$T/bin"
	printf '#!/bin/sh\nexit 0\n' > "$T/bin/sleep"
	chmod +x "$T/bin/sleep"
	echo "$1" > "$STANDIN/packages"
	echo "$SV_PKG" > "$STANDIN/after-pull"
	cp "$FIXTURES/$2" "$STANDIN/apk/$1"
	cp "$FIXTURES/salt-and-void.apk" "$STANDIN/apk/$SV_PKG"
	export STANDIN
	export ADB="$ROOT/tools/test/stand-in/adb"
	export SITTING_HOLD="$T/hold"
	export XDG_STATE_HOME="$T/xdg-state"
}

# remember_address ADDRESS: the address a previous sitting kept.
remember_address() {
	mkdir -p "$XDG_STATE_HOME/face-code"
	echo "$1" > "$XDG_STATE_HOME/face-code/watch-address"
}

# run_sitting ANSWER...: runs the sitting with the operator's answers, one a
# line, on stdin (`_` stands for pressing Enter); sets STATUS.
run_sitting() {
	printf '%s\n' "$@" > "$T/answers"
	PATH="$T/bin:$PATH" "$SHELL_UNDER_TEST" "$ROOT/tools/sitting.sh" "$OUTD" < "$T/answers" > "$T/output.txt" 2>&1
	STATUS=$?
}

archive() { ls "$OUTD"/*.tar 2> /dev/null | head -n 1; }

# unpack_archive: extracts the archive into $T/unpacked.
unpack_archive() {
	mkdir -p "$T/unpacked"
	tar -xf "$(archive)" -C "$T/unpacked"
}

fail() {
	echo "  FAIL ($TEST): $*"
	FAILED=1
}

assert_status() { [ "$STATUS" -eq "$1" ] || fail "exit status $STATUS, expected $1"; }
assert_output() { grep -q -F -- "$1" "$T/output.txt" || fail "output lacks: $1"; }
assert_log() { cat "$OUTD"/sitting-*/log.txt | grep -q -F -- "$1" || fail "log lacks: $1"; }
assert_calls() { grep -q -E -- "$1" "$STANDIN/calls.log" || fail "no call matches: $1"; }
assert_no_calls() { ! grep -q -E -- "$1" "$STANDIN/calls.log" || fail "a call matches: $1"; }
assert_file() { [ -e "$1" ] || fail "missing: $1"; }
assert_no_file() { [ ! -e "$1" ] || fail "present: $1"; }

# assert_allowed_calls: every call is one of the reads the script may make, or
# a package's pull. Nothing else reaches the watch.
assert_allowed_calls() {
	bad=$(grep -v -E \
		-e '^adb (connect|disconnect) [0-9.]+:[0-9]+$' \
		-e '^adb mdns services$' \
		-e '^adb -s [0-9.]+:[0-9]+ get-state$' \
		-e '^adb -s [0-9.]+:[0-9]+ shell (getprop [a-z0-9._]+|wm size|wm density|settings get system time_12_24|am get-config|pm list packages|pm path [A-Za-z0-9._]+|dumpsys wallpaper)$' \
		-e '^adb -s [0-9.]+:[0-9]+ pull /data/app/[A-Za-z0-9._]+/base.apk [^ ]+$' \
		"$STANDIN/calls.log")
	[ -z "$bad" ] || fail "calls outside the allowed set: $bad"
}

# assert_nothing_after_disconnect: no call reaches the watch after adb's
# disconnect.
assert_nothing_after_disconnect() {
	after=$(sed -n '/^adb disconnect/,$p' "$STANDIN/calls.log" | sed '1d')
	[ -z "$after" ] || fail "calls after the disconnect: $after"
}

# assert_nowhere TEXT DIR...: no file under DIR holds TEXT, in any byte.
assert_nowhere() {
	text=$1
	shift
	for where in "$@"; do
		[ -d "$where" ] || continue
		hits=$(find "$where" -type f -exec grep -l -a -F -- "$text" {} +)
		[ -z "$hits" ] || fail "$text found in: $hits"
	done
	if [ -n "$(archive)" ]; then
		! grep -q -a -F -- "$text" "$(archive)" || fail "$text found in the archive"
	fi
}

# teardown: removes the test's directory; with KEEP set, keeps it to read.
teardown() {
	if [ -n "${KEEP:-}" ]; then
		echo "  kept $T"
	else
		rm -rf "$T"
	fi
}
