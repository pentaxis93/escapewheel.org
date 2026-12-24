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
# How long a test waits on the script before it gives up, counted in sleeps
# of one second. A busy machine can make a sitting take many times its usual
# second, so the limit is far above any sitting seen; a script that never does
# what its test waits for fails the test once the limit is counted out, and so
# would a run slower than that.
LIMIT=120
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
	# One reading in each look and one further look: more of either, in a
	# test, where sleep does nothing, only cost time. A test of the readings
	# or the looks unsets these.
	export SITTING_TRIES=1 SITTING_LOOKS=1
	export XDG_STATE_HOME="$T/xdg-state"
	# No terminal for the unattended form to ask at, unless a test gives one:
	# the tests may run in a terminal, where /dev/tty would wait on a person.
	export SITTING_TTY="$T/no-terminal"
	# Babbie, for the sending at the sitting's end: scp records each call and
	# copies the file it is given into $T/babbie, unless scp-fails is present.
	mkdir -p "$T/babbie"
	cat > "$T/bin/scp" << EOF
#!/bin/sh
printf 'scp %s\n' "\$*" >> "$T/scp.log"
[ -e "$T/scp-fails" ] && { echo "ssh: connect to host babbie: Connection refused" >&2; exit 1; }
while [ \$# -gt 0 ]; do
	case \$1 in -o) shift 2 ;; -*) shift ;; *) exec cp "\$1" "$T/babbie/" ;; esac
done
exit 1
EOF
	chmod +x "$T/bin/scp"
}

# wait_for_output PID TEXT: returns once the script has printed TEXT, and
# fails if the script has ended without it or LIMIT has been counted out.
wait_for_output() {
	waited=0
	until grep -q -F -- "$2" "$T/output.txt" 2> /dev/null; do
		kill -0 "$1" 2> /dev/null && [ "$waited" -lt "$LIMIT" ] || return 1
		"$REAL_SLEEP" 1
		waited=$((waited + 1))
	done
}

# stop_at_limit PID: for a test's background helper. The test makes the file
# $T/running before it starts the script and removes it once the script has
# ended; this returns when the file is gone. If the file is still there when
# LIMIT has been counted out, it stops the script with TERM and fails.
stop_at_limit() {
	waited=0
	while [ -e "$T/running" ]; do
		if [ "$waited" -ge "$LIMIT" ]; then
			kill -TERM "$1" 2> /dev/null
			return 1
		fi
		"$REAL_SLEEP" 1
		waited=$((waited + 1))
	done
}

# remember_address ADDRESS: the address a previous sitting kept.
remember_address() {
	mkdir -p "$XDG_STATE_HOME/face-code"
	echo "$1" > "$XDG_STATE_HOME/face-code/watch-address"
}

# terminal ANSWER...: the terminal the unattended form asks at, holding the
# operator's answers, one a line.
terminal() {
	printf '%s\n' "$@" > "$T/terminal"
	export SITTING_TTY="$T/terminal"
}

# remembered FILE: what a sitting kept in FILE under face-code's state.
remembered() { cat "$XDG_STATE_HOME/face-code/$1" 2> /dev/null; }

# run_sitting ANSWER...: runs the sitting with the operator's answers, one a
# line, on stdin (`_` stands for pressing Enter); sets STATUS.
run_sitting() {
	printf '%s\n' "$@" > "$T/answers"
	PATH="$T/bin:$PATH" "$SHELL_UNDER_TEST" "$ROOT/tools/sitting.sh" "$OUTD" < "$T/answers" > "$T/output.txt" 2>&1
	STATUS=$?
}

# run_unattended NAME: the unattended form, with its input closed. What a
# person reads goes to output.txt, and the two lines to stdout.txt.
run_unattended() {
	PATH="$T/bin:$PATH" "$SHELL_UNDER_TEST" "$ROOT/tools/sitting.sh" "$OUTD" --face -- "$1" < /dev/null > "$T/stdout.txt" 2> "$T/output.txt"
	STATUS=$?
}

archive() { ls "$OUTD"/*.tar 2> /dev/null | head -n 1; }

# assert_sent: the sitting's archive, and only it, reached Babbie's
# ~/face-code/incoming/, whole, and its SHA-256 was printed.
assert_sent() {
	a=$(archive)
	[ -n "$a" ] || { fail "no archive was packed"; return; }
	[ "$(ls "$T/babbie")" = "$(basename "$a")" ] || { fail "sent: $(ls "$T/babbie")"; return; }
	cmp -s "$T/babbie/$(basename "$a")" "$a" || fail "the archive sent is not the one packed"
	[ "$(sed "s|^scp -q -o ConnectTimeout=30 [^ ]*/\([^ /]*\) babbie:face-code/incoming/$|\1|" "$T/scp.log")" = "$(basename "$a")" ] ||
		fail "scp calls: $(cat "$T/scp.log")"
	assert_output "Its SHA-256 is $(sha256sum "$a" | cut -d ' ' -f 1)."
	assert_output "It is sent to Babbie"
}

# assert_not_sent: nothing reached Babbie.
assert_not_sent() {
	[ ! -e "$T/scp.log" ] || fail "scp was called: $(cat "$T/scp.log")"
	[ -z "$(ls "$T/babbie")" ] || fail "sent: $(ls "$T/babbie")"
}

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
assert_no_output() { ! grep -q -F -- "$1" "$T/output.txt" || fail "output holds: $1"; }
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
		-e '^adb (mdns services|kill-server)$' \
		-e '^adb -s [0-9.]+:[0-9]+ get-state$' \
		-e '^adb -s [0-9.]+:[0-9]+ shell (getprop [a-z0-9._]+|wm size|wm density|settings get system time_12_24|am get-config|pm list packages|pm path [A-Za-z0-9._]+|dumpsys wallpaper)$' \
		-e '^adb -s [0-9.]+:[0-9]+ pull /data/app/[A-Za-z0-9._]+/base.apk [^ ]+$' \
		"$STANDIN/calls.log")
	[ -z "$bad" ] || fail "calls outside the allowed set: $bad"
}

# assert_no_stdout: the unattended form wrote nothing to stdout.
assert_no_stdout() { [ ! -s "$T/stdout.txt" ] || fail "stdout holds: $(cat "$T/stdout.txt")"; }

# assert_two_lines: stdout is exactly the unattended form's two lines, the
# archive's absolute path and its SHA-256, and the file is that archive.
assert_two_lines() {
	[ "$(wc -l < "$T/stdout.txt" | tr -d ' ')" -eq 2 ] || { fail "stdout is not two lines: $(cat "$T/stdout.txt")"; return; }
	a=$(sed -n '1s/^archive //p' "$T/stdout.txt")
	s=$(sed -n '2s/^sha256 //p' "$T/stdout.txt")
	case $a in
	/*.tar) ;;
	*) fail "the first line is not archive and an absolute path: $(sed -n 1p "$T/stdout.txt")"; return ;;
	esac
	[ -f "$a" ] || { fail "no archive at $a"; return; }
	printf '%s\n' "$s" | grep -q -E '^[0-9a-f]{64}$' || { fail "the second line is not sha256 and 64 hex digits: $(sed -n 2p "$T/stdout.txt")"; return; }
	[ "$(sha256sum "$a" | cut -d ' ' -f 1)" = "$s" ] || fail "the SHA-256 printed is not the archive's"
	[ "${a##*/}" = "$(basename "$(archive)")" ] || fail "the archive named is not the one packed"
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
