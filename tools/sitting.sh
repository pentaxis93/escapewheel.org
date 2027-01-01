#!/bin/sh
# face-code's sitting script, which `seal` runs on the operator's side
# computer: docs/sitting-steps.md. It copies the package of the face on the
# watch, and only reads from the watch: it sends the watch no input and leaves
# nothing on it.
#
# Usage: sh tools/sitting.sh <directory> --face -- <name>
#
# It packs the face, as <name>, with a log of the watch into an archive in the
# directory. Stdout is then two lines, and nothing else ever goes there:
#
#   archive <absolute path of the tar>
#   sha256 <64 hex digits>
#
# What a person reads goes to stderr. The statuses: 0 copied; 1 the watch or
# this computer failed; 2 usage, or a name that makes no file name; 3 not
# exactly one face listed; 4 the watch was not found; 130 interrupted. A
# sitting that ends with any but 0 keeps nothing.
#
# The tests set ADB, the program to run, and SITTING_TTY, the terminal to ask
# at.

set -u

ADB=${ADB:-adb}
TTY=${SITTING_TTY:-/dev/tty}
# A set CDPATH would make cd print the folder it enters, to stdout.
unset CDPATH

say() { printf '%s\n' "$*" >&2; }

# stop STATUS LINE...: ends the sitting with its reason.
stop() {
	status=$1
	shift
	for line in "$@"; do say "$line"; done
	exit "$status"
}

[ $# -eq 4 ] && [ "$2" = --face ] && [ "$3" = -- ] ||
	stop 2 "usage: sh tools/sitting.sh <directory> --face -- <name>"
OUT=$(cd "$1" && pwd) || exit 2
FACE=$4
SLUG=$(printf '%s' "$FACE" | tr 'A-Z' 'a-z' | sed -e 's/&/and/g' -e 's/[^a-z0-9]\{1,\}/-/g' -e 's/^-//' -e 's/-$//')
[ -n "$SLUG" ] || stop 2 "The name makes no file name: nothing is copied."

NAME=sitting-$(date -u +%Y%m%dT%H%M%SZ)
# A folder no one else can read, for the sitting until it is packed.
WORK=$(mktemp -d "$OUT/.$NAME.XXXXXX") || exit 1
ADDR=
CONNECTED=
cleanup() {
	[ -z "$CONNECTED" ] || "$ADB" disconnect "$ADDR" > /dev/null 2>&1
	rm -rf "$WORK"
}
trap cleanup EXIT
trap 'say "Interrupted."; exit 130' INT TERM HUP

# --- Finding the watch -----------------------------------------------------
#
# The watch's wireless-debugging address changes: its port whenever Wireless
# debugging restarts, and its address on the network from day to day. The
# address that last connected, and the watch's serial number, are kept as
# hints for the next sitting.

KEPT=${XDG_STATE_HOME:-$HOME/.local/state}/face-code
SERIAL=$(head -n 1 "$KEPT/watch-serial" 2> /dev/null | tr -cd 'A-Za-z0-9')
# Set where the watch, known by its serial number, refuses this computer.
REFUSED=

# watch COMMAND...: what the watch answers, which fails where it does not.
# adb hands the watch its own input, so it is given none.
watch() {
	answer=$("$ADB" -s "$ADDR" shell "$@" < /dev/null 2> /dev/null) &&
		printf '%s\n' "$answer" | tr -d '\r'
}

# connect: connects to ADDR, and lets go a device whose serial number is not
# the watch's. adb gives a reason where the network failed, and none where a
# device refused the connection.
connect() {
	case $("$ADB" connect "$ADDR" < /dev/null 2> /dev/null) in
	"connected to"* | "already connected to"*) ;;
	"failed to connect to $ADDR") REFUSED=$SERIAL; return 1 ;;
	*) return 1 ;;
	esac
	if serial=$(watch getprop ro.serialno) && { [ -z "$SERIAL" ] || [ "$serial" = "$SERIAL" ]; }; then
		SERIAL=$serial
		CONNECTED=yes
		return 0
	fi
	"$ADB" disconnect "$ADDR" > /dev/null 2>&1
	return 1
}

# listed: the addresses of the Wireless debugging services adb's mDNS lists
# under the watch's serial number, or of them all while it is not known.
listed() {
	"$ADB" mdns services < /dev/null 2> /dev/null |
		awk -F '\t' -v name="adb-${SERIAL:+$SERIAL-}" '$2 ~ /^_adb-tls-connect/ && index($1, name) == 1 && $3 ~ /^[0-9.]+:[0-9]+$/ { print $3 }'
}

# find_watch: looks for the watch for three quarters of a minute, so that the
# operator can still turn its Wireless debugging on, and then asks for its
# address at the terminal, if there is one: seal closes the script's input.
find_watch() {
	# A watch that drops has not lost its pairing since it connected.
	paired=$CONNECTED
	CONNECTED=
	second=0
	while [ "$second" -lt 45 ]; do
		REFUSED=
		for ADDR in $(listed); do
			connect && return 0
		done
		second=$((second + 1))
		if [ $((second % 5)) -eq 0 ]; then
			# A watch that refuses is paired again: its address is not the matter.
			[ -z "$REFUSED" ] || [ -n "$paired" ] || return 1
			[ "$second" -gt 5 ] ||
				say "Still looking for the watch. If its Wireless debugging is off, turn it on now: Settings → Developer options."
			# A server started before the network was up, or that has missed the
			# watch, would not list it for minutes.
			"$ADB" kill-server > /dev/null 2>&1
		fi
		sleep 1
	done
	REFUSED=
	(: < "$TTY") 2> /dev/null || return 1
	say "The watch was not found on this network."
	while
		printf '%s ' "Enter the address and port Wireless debugging shows on its main screen (for example 192.168.1.20:41234), or press Enter to stop:" >&2
		read -r ADDR && [ -n "$ADDR" ]
	do
		# The device at the address given is the watch, whatever its serial.
		SERIAL=
		connect && return 0
		say "That did not connect."
	done < "$TTY"
	REFUSED=
	return 1
}

not_found() {
	[ -z "$REFUSED" ] || stop 4 \
		"The watch is on the network, but it refuses this computer: their pairing has lapsed, as it does after some days unused." \
		"Next: on the watch, Wireless debugging → Pair new device; here, run adb pair <the address and port it shows>; then seal again."
	stop 4 "The watch was not found." \
		"Next: on the watch, turn on Wireless debugging (Settings → Developer options), on this computer's Wi-Fi; if this computer was never paired with it, choose Pair new device there and run adb pair <the address and port it shows> here; then seal again."
}

# --- The sitting -------------------------------------------------------------

sha() {
	if command -v sha256sum > /dev/null 2>&1; then
		sha256sum "$1"
	else
		shasum -a 256 "$1"
	fi | cut -d ' ' -f 1
}

log() { printf '%s %s\n' "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "$*"; }

# take: copies the face and writes the log that face-unpack reads. It fails
# with 1 where the watch does not answer, 3 where it lists any number of faces
# but one, and 5 where the package is no face.
take() {
	model=$(watch getprop ro.product.model) &&
		build=$(watch getprop ro.build.id) &&
		android=$(watch getprop ro.build.version.release) &&
		size=$(watch wm size) &&
		density=$(watch wm density) &&
		zone=$(watch getprop persist.sys.timezone) &&
		hours=$(watch settings get system time_12_24) &&
		locale=$(watch getprop persist.sys.locale) &&
		config=$(watch am get-config) &&
		packages=$(watch pm list packages) || return 1
	[ -n "$locale" ] || locale=$(watch getprop ro.product.locale) || return 1
	package=$(printf '%s\n' "$packages" | sed -n '/\.watchfacepush\./s/^package://p')
	count=$(printf '%s' "$package" | grep -c '')
	[ "$count" -eq 0 ] || remember
	[ "$count" -eq 1 ] || return 3
	apk=$WORK/$NAME/packages/$SLUG.apk
	path=$(watch pm path "$package") &&
		path=$(printf '%s\n' "$path" | sed -n '1s/^package://p') &&
		mkdir -p "$WORK/$NAME/packages" &&
		"$ADB" -s "$ADDR" pull "$path" "$apk" < /dev/null > /dev/null 2>&1 || return 1
	unzip -p "$apk" 'res/raw/*' 2> /dev/null | grep -q '<WatchFace' || return 5
	{
		log "model: $model"
		log "build: $build, Android $android"
		log "screen: $size; $density"
		log "time zone: $zone"
		log "12/24-hour setting: $hours"
		log "locale: $locale"
		# The configuration without its mobile country and network codes.
		log "config: $(printf '%s\n' "$config" | sed -n 's/^config: //p' | sed -e 's/^mcc[0-9]*-//' -e 's/^mnc[0-9]*-//')"
		log "first face: the Wheel working $FACE, package $package, sha256 $(sha "$apk")"
	} > "$WORK/$NAME/log.txt"
}

# remember: keeps the address and serial number of a device that has listed a
# face, so that another paired device is never kept as the watch.
remember() {
	(umask 077 && mkdir -p "$KEPT" && echo "$ADDR" > "$KEPT/watch-address" &&
		echo "$SERIAL" > "$KEPT/watch-serial") ||
		say "The watch's address could not be kept; the next sitting looks for it again."
}

ADDR=$(head -n 1 "$KEPT/watch-address" 2> /dev/null)
[ -n "$ADDR" ] && connect || find_watch || not_found
take
status=$?
if [ "$status" -eq 1 ] && ! "$ADB" -s "$ADDR" get-state > /dev/null 2>&1; then
	say "The watch dropped its connection. Looking for it again."
	find_watch || not_found
	take
	status=$?
fi
case $status in
0) ;;
3) stop 3 "The watch lists $count faces, not one: nothing is copied." ;;
5) stop 1 "The package copied is not a Watch Face Format package. Tell the liaison." ;;
*) stop 1 "The watch did not give up the face's package. Nothing on the watch has changed. Tell the liaison." ;;
esac
tar -C "$WORK" -cf "$WORK/$NAME.tar" "$NAME" && mv "$WORK/$NAME.tar" "$OUT/" ||
	stop 1 "The sitting could not be packed: nothing is kept. Tell the liaison."
say "$FACE is copied. The watch's Wireless debugging can be turned off."
printf 'archive %s\nsha256 %s\n' "$OUT/$NAME.tar" "$(sha "$OUT/$NAME.tar")"
