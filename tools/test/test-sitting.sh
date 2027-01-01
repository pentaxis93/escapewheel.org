#!/bin/sh
# Tests tools/sitting.sh against a stand-in for adb and the watch.
#
# Usage: sh tools/test/test-sitting.sh [test ...]
# SITTING_SHELL=dash runs the script under dash.

set -u

ROOT=$(cd "$(dirname "$0")/../.." && pwd)
PACKAGE=com.example.watchfacepush.allfaces
OLD=10.0.0.5:37001
MOVED=10.0.0.9:41000
OTHER=10.0.0.7:5555
FAILED=0

# setup: a watch with one face, paired, at the address it last connected at.
setup() {
	T=$(mktemp -d "${TMPDIR:-/tmp}/sitting-test.XXXXXX") || exit 1
	export STANDIN="$T/standin" ADB="$ROOT/tools/test/stand-in/adb"
	export XDG_STATE_HOME="$T/state" SITTING_TTY="$T/terminal"
	KEPT=$T/state/face-code
	mkdir -p "$STANDIN" "$T/out" "$T/bin" "$KEPT"
	printf '#!/bin/sh\n' > "$T/bin/sleep"
	chmod +x "$T/bin/sleep"
	network "$OLD ABC123 paired"
	echo "$PACKAGE" > "$STANDIN/packages"
	cp "$ROOT/tools/test/fixtures/first.apk" "$STANDIN/face.apk"
	echo "$OLD" > "$KEPT/watch-address"
	echo ABC123 > "$KEPT/watch-serial"
}

network() { printf '%s\n' "$@" > "$STANDIN/network"; }

forget() { rm "$KEPT/watch-address" "$KEPT/watch-serial"; }

# lists SERIAL ADDRESS ...: what adb's mDNS lists, with each device's pairing
# service before the one that connects.
lists() {
	echo "List of discovered mdns services"
	while [ $# -gt 0 ]; do
		printf 'adb-%s-x1\t_adb-tls-pairing._tcp\t10.0.0.1:1\nadb-%s-x1\t_adb-tls-connect._tcp\t%s\n' "$1" "$1" "$2"
		shift 2
	done
}

# at CALL COMMAND: runs COMMAND as the script makes the call to the watch's old
# address.
at() {
	cat > "$STANDIN/hook" << EOF
case "\$*" in "-s $OLD "*"$1"*) $2 ;; esac
EOF
}

# seal [NAME]: runs the script as seal does, with its input closed.
seal() {
	: > "$STANDIN/calls"
	PATH="$T/bin:$PATH" "${SITTING_SHELL:-sh}" "$ROOT/tools/sitting.sh" "$T/out" --face -- "${1:-Tide Basin}" \
		< /dev/null > "$T/stdout" 2> "$T/stderr"
	STATUS=$?
}

sha() {
	if command -v sha256sum > /dev/null 2>&1; then sha256sum "$1"; else shasum -a 256 "$1"; fi | cut -d ' ' -f 1
}

fail() {
	echo "  FAIL ($TEST): $*"
	sed 's/^/    /' "$T/stderr"
	FAILED=1
}

says() { grep -q -F -- "$1" "$T/stderr" || fail "it does not say: $1"; }
does_not_say() { ! grep -q -F -- "$1" "$T/stderr" || fail "it says: $1"; }
called() { grep -q -F -- "$1" "$STANDIN/calls" || fail "no call: $1"; }
not_called() { ! grep -q -F -- "$1" "$STANDIN/calls" || fail "a call: $1"; }
keeps() {
	kept=$(cat "$KEPT/watch-address" "$KEPT/watch-serial" 2> /dev/null | tr '\n' ' ')
	[ "$kept" = "$1" ] || fail "the address and serial kept: $kept"
}

# copied: the sitting went well. Stdout is its two lines, the directory holds
# the archive alone, and the watch is let go last.
copied() {
	[ "$STATUS" -eq 0 ] || { fail "status $STATUS"; return; }
	archive=$T/out/$(ls -A "$T/out")
	printf 'archive %s\nsha256 %s\n' "$archive" "$(sha "$archive")" |
		cmp -s - "$T/stdout" || fail "stdout: $(cat "$T/stdout"); kept: $archive"
	tail -n 1 "$STANDIN/calls" | grep -q "^disconnect" || fail "the watch is not let go last"
}

# stopped STATUS LINE: the sitting stopped and kept nothing, and the last line
# on the screen is the one the operator needs.
stopped() {
	[ "$STATUS" -eq "$1" ] || fail "status $STATUS, not $1"
	[ ! -s "$T/stdout" ] || fail "stdout: $(cat "$T/stdout")"
	[ -z "$(ls -A "$T/out")" ] || fail "kept: $(ls -A "$T/out")"
	tail -n 1 "$T/stderr" | grep -q -F -- "$2" || fail "the last line lacks: $2"
}

TURN_ON="Next: on the watch, turn on Wireless debugging"
PAIR_AGAIN="Pair new device; here, run adb pair <the address and port it shows>; then seal again."
ASKS="Enter the address and port"

test_one_face() {
	seal
	copied
	does_not_say "$ASKS"
	mkdir "$T/unpacked"
	tar -xf "$archive" -C "$T/unpacked"
	sitting=$(echo "$T"/unpacked/sitting-*)
	held=$(cd "$sitting" && find . -type f | sort | tr '\n' ' ')
	[ "$held" = "./log.txt ./packages/tide-basin.apk " ] || fail "packed: $held"
	cmp -s "$sitting/packages/tide-basin.apk" "$STANDIN/face.apk" || fail "the package is not the watch's"
	cat > "$T/log" << EOF
model: Pixel Watch 5
build: CP3A.260905.002, Android 17
screen: Physical size: 456x456; Physical density: 320
time zone: Etc/UTC
12/24-hour setting: 24
locale: en-US
config: en-rUS-round-watch-v37
first face: the Wheel working Tide Basin, package $PACKAGE, sha256 $(sha "$STANDIN/face.apk")
EOF
	sed 's/^[0-9-]*T[0-9:]*Z //' "$sitting/log.txt" | diff - "$T/log" || fail "the log is not the watch's"
	# Nothing but the reads and the pull reaches the watch.
	bad=$(grep '^-s' "$STANDIN/calls" | grep -v -E "^-s $OLD (pull /data/app/base.apk [^ ]+|shell (getprop [a-z.]+|wm size|wm density|settings get system time_12_24|am get-config|pm list packages|pm path $PACKAGE))\$")
	[ -z "$bad" ] || fail "calls: $bad"
}

test_names() {
	seal "Salt & Void"
	copied
	tar -tf "$archive" | grep -q '/packages/salt-and-void.apk$' || fail "packed: $(tar -tf "$archive")"
	rm "$archive"
	seal '!!!'
	stopped 2 "The name makes no file name"
	[ ! -s "$STANDIN/calls" ] || fail "the watch was reached"
	"${SITTING_SHELL:-sh}" "$ROOT/tools/sitting.sh" "$T/out" > "$T/stdout" 2> "$T/stderr"
	STATUS=$?
	stopped 2 "usage: "
}

test_not_one_face() {
	: > "$STANDIN/packages"
	seal
	stopped 3 "The watch lists 0 faces, not one: nothing is copied."
	printf '%s\n' "$PACKAGE" "$PACKAGE.more" > "$STANDIN/packages"
	seal
	stopped 3 "The watch lists 2 faces, not one: nothing is copied."
	not_called pull
	does_not_say "$PACKAGE"
}

test_no_package() {
	cp "$ROOT/tools/test/fixtures/not-a-face.apk" "$STANDIN/face.apk"
	seal
	stopped 1 "is not a Watch Face Format package"
	rm "$STANDIN/face.apk"
	seal
	stopped 1 "The watch did not give up the face's package."
}

test_interrupted() {
	# The stand-in's parent is the script, or a subshell of it.
	at pull "kill -TERM \$(cat '$T/pid')"
	: > "$STANDIN/calls"
	PATH="$T/bin:$PATH" "${SITTING_SHELL:-sh}" -c 'echo $$ > "$1"; exec "$2" "$3" "$4" --face -- Tide' \
		sh "$T/pid" "${SITTING_SHELL:-sh}" "$ROOT/tools/sitting.sh" "$T/out" < /dev/null > "$T/stdout" 2> "$T/stderr"
	STATUS=$?
	stopped 130 "Interrupted."
	called "disconnect $OLD"
}

test_the_watch_has_moved() {
	network "$OTHER OTHER1 paired" "$MOVED ABC123 paired"
	lists OTHER1 "$OTHER" ABC123 "$MOVED" > "$STANDIN/mdns"
	seal
	copied
	keeps "$MOVED ABC123 "
	not_called "$OTHER"
	not_called 10.0.0.1
	! grep -q -a -e ABC123 -e 10.0.0.9 "$archive" || fail "the archive tells the watch's address or serial"
}

test_another_device_at_the_old_address() {
	network "$OLD OTHER1 paired" "$MOVED ABC123 paired"
	lists ABC123 "$MOVED" > "$STANDIN/mdns"
	seal
	copied
	called "disconnect $OLD"
	keeps "$MOVED ABC123 "
}

test_nothing_remembered() {
	forget
	lists ABC123 "$OLD" > "$STANDIN/mdns"
	seal
	copied
	keeps "$OLD ABC123 "
}

test_another_device_is_never_kept() {
	forget
	: > "$STANDIN/packages"
	network "$MOVED OTHER2 unauthorized" "$OTHER OTHER1 paired"
	lists OTHER2 "$MOVED" OTHER1 "$OTHER" > "$STANDIN/mdns"
	seal
	stopped 3 "The watch lists 0 faces"
	called "disconnect $MOVED"
	keeps ""
}

test_turned_on_while_it_looks() {
	network "$MOVED ABC123 paired"
	lists ABC123 "$MOVED" > "$T/later"
	cat > "$STANDIN/hook" << EOF
[ "\$(grep -c kill-server "$STANDIN/calls")" -lt 5 ] || cp "$T/later" "$STANDIN/mdns"
EOF
	seal
	copied
	says "If its Wireless debugging is off, turn it on now"
	does_not_say "$ASKS"
}

test_not_found() {
	network
	seal
	stopped 4 "$TURN_ON"
	does_not_say "$ASKS"
	keeps "$OLD ABC123 "
	# Enter at the question, and a terminal that ends.
	for answer in '\n' ''; do
		printf "$answer" > "$T/terminal"
		seal
		stopped 4 "$TURN_ON"
		says "$ASKS"
	done
}

test_an_address_given() {
	# The watch was reset, so its serial number is not the one kept.
	network "$MOVED NEW456 paired"
	lists NEW456 "$MOVED" > "$STANDIN/mdns"
	printf '10.0.0.1:1111\n%s\n' "$MOVED" > "$T/terminal"
	seal
	copied
	says "That did not connect."
	keeps "$MOVED NEW456 "
}

test_a_lapsed_pairing() {
	network "$OLD ABC123 refuses"
	lists ABC123 "$OLD" > "$STANDIN/mdns"
	echo "$OLD" > "$T/terminal"
	seal
	stopped 4 "$PAIR_AGAIN"
	does_not_say "$ASKS"
}

test_no_lapsed_pairing() {
	echo > "$T/terminal"
	# Another device refuses, at the watch's old address too.
	network "$OLD OTHER1 refuses"
	lists OTHER1 "$OLD" > "$STANDIN/mdns"
	seal
	stopped 4 "$TURN_ON"
	says "$ASKS"
	# With no watch known yet, the device that refuses may be any.
	forget
	seal
	stopped 4 "$TURN_ON"
	says "$ASKS"
	echo "$OLD" > "$KEPT/watch-address"
	echo ABC123 > "$KEPT/watch-serial"
	# The watch is still listed where it no longer is.
	network
	lists ABC123 "$OLD" > "$STANDIN/mdns"
	seal
	stopped 4 "$TURN_ON"
	says "$ASKS"
	# It refuses a moment after it connected.
	network "$OLD ABC123 paired"
	at "pm path" "echo '$OLD ABC123 refuses' > '$STANDIN/network'"
	seal
	stopped 4 "$TURN_ON"
	says "$ASKS"
}

test_a_drop() {
	lists ABC123 "$MOVED" > "$STANDIN/mdns"
	for call in ro.product.model pull; do
		network "$OLD ABC123 paired"
		echo "$OLD" > "$KEPT/watch-address"
		at "$call" "echo '$MOVED ABC123 paired' > '$STANDIN/network'"
		seal
		copied
		says "The watch dropped its connection."
		keeps "$MOVED ABC123 "
		rm -f "$archive"
	done
}

for TEST in ${*:-$(sed -n 's/^test_\([a-z_]*\)().*/\1/p' "$0")}; do
	echo "test_$TEST"
	setup
	"test_$TEST"
	rm -rf "${T:?}"
done
[ "$FAILED" -eq 0 ] || { echo "FAILED"; exit 1; }
echo "All the sitting script's tests pass."
