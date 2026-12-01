#!/bin/sh
# face-code's sitting script. It runs on the operator's own computer beside
# the watch and follows the steps in docs/sitting-steps.md. It copies faces'
# packages off the watch, and only reads from it: it sends the watch no input
# and leaves nothing on it. It copies the face that is on the watch. At the
# end of a sitting that copied its faces, it prints the SHA-256 of the
# sitting's archive. The interactive form then sends the archive to Babbie's
# ~/face-code/incoming/, unless the watch listed more than one Watch Face Push
# package; the unattended form sends nothing, since seal sends what it packs.
#
# The script takes every face it copies to be a Wheel working, and asks only
# for each face's name. Nothing that names a face is written into the sitting
# folder before the operator has named it. Raw output that can name a face is kept in a private holding
# folder outside it, which is deleted at the end of step 3, at the end of the
# sitting, and on an interrupt.
#
# The watch's wireless-debugging address is remembered between sittings in
# $XDG_STATE_HOME/face-code/watch-address (by default
# ~/.local/state/face-code/watch-address). The operator is asked for it only
# when the remembered address and an mDNS lookup both fail.
#
# Usage: sh tools/sitting.sh <directory to hold the sitting folder>
#        sh tools/sitting.sh <directory> --face -- <name>
#
# With one argument the script is interactive: it asks for the address when
# it must, which listed face is on the watch, each face's name, and whether
# there is another.
#
# With --face -- <name> it is the unattended form, which the operator's seal
# command runs. It reads no input and asks nothing. It connects at the
# remembered address, or at the port mDNS finds on the same host, and copies
# the face only when exactly one Watch Face Push package is listed, naming it
# <name>. On success it writes exactly two lines to stdout, and nothing else
# goes there:
#
#   archive <absolute path of the tar>
#   sha256 <64 hex digits>
#
# What a person reads goes to stderr in both forms. The statuses: 0 copied;
# 1 the route failed or the ending did; 2 usage, or a name that makes no file
# name; 3 not exactly one face listed (unattended); 4 the watch was not found,
# or no address is remembered (unattended); 130 interrupted.
#
# A sitting that does not find the watch keeps nothing: it deletes its
# folder, log and all, unpacked, and prints nothing of a packing, a sum or
# step 7.
#
# ADB names the program to run (the tests point it at a stand-in), and scp
# is the one on the PATH (the tests put a stand-in there).
# SITTING_HOLD names the holding folder, for the tests only.

set -u

ADB=${ADB:-adb}
# A set CDPATH would make cd print the folder it enters, and the unattended
# form's stdout holds its two lines and nothing else.
unset CDPATH

USAGE="usage: sh tools/sitting.sh <directory> [--face -- <name>]"
UNATTENDED=no
FACE_NAME=
SEALED=no
case $# in
1) ;;
4)
	[ "$2" = --face ] && [ "$3" = -- ] || { echo "$USAGE" >&2; exit 2; }
	UNATTENDED=yes
	FACE_NAME=$4
	;;
*) echo "$USAGE" >&2; exit 2 ;;
esac
OUT=$1
[ -d "$OUT" ] || { echo "No such directory: $OUT" >&2; exit 2; }

NAME=sitting-$(date -u +%Y%m%dT%H%M%SZ)
F=$OUT/$NAME
mkdir "$F" "$F/packages" || exit 1
LOG=$F/log.txt
: > "$LOG"

ADDR=
CONNECTED=no
HOLD=
# A private folder outside the sitting folder for the script's own state:
# the watch's current address, kept in a file so that a reconnection made
# inside a command substitution holds for the rest of the sitting.
STATE=$(mktemp -d "${TMPDIR:-/tmp}/face-code-state.XXXXXX") || exit 1
chmod 700 "$STATE"
ADDR_FILE=$STATE/address
REMEMBER_DIR=${XDG_STATE_HOME:-$HOME/.local/state}/face-code
REMEMBER=$REMEMBER_DIR/watch-address
INPUT_ENDED=no
RESULT=0
# The words a stop prints last, by finish: a function's name, or empty.
STOP_SAYS=
# Babbie's folder for sittings, and whether any listing of the watch's
# Watch Face Push packages showed more than one.
SEND_TO=babbie:face-code/incoming/
LISTED_MORE=no

# --- Small helpers -------------------------------------------------------

# The operator's messages and questions go to descriptor 3, a copy of the
# terminal's stderr, so that a command whose own stderr is silenced, such as
# a pull that has to reconnect, still shows the operator what it asks.
exec 3>&2

# The operator's answers come from descriptor 4, the script's own input, and
# every command it runs reads from /dev/null: adb shell hands its remote
# command whatever input it is given, so answers piped to the script all at
# once would otherwise be lost to the first adb shell call.
exec 4<&0 0< /dev/null

say() { printf '%s\n' "$*" >&3; }

log() { printf '%s %s\n' "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "$*" >> "$LOG"; }

# ask PROMPT [ANSWER]: prints PROMPT and reads one line into REPLY. When the
# input has ended, REPLY is ANSWER (empty by default): a prompt that loops
# gives the answer that leaves its loop, so the sitting ends instead of
# asking forever. The prompt is not logged, since it can name a face.
ask() {
	if [ "$UNATTENDED" = yes ]; then
		log "the unattended form reached a question; it stops"
		say "The unattended form asks nothing, and stops here."
		finish 4
	fi
	printf '%s ' "$1" >&3
	REPLY=
	if ! read -r REPLY <&4; then
		REPLY=${2:-}
		INPUT_ENDED=yes
		log "the input ended"
	fi
}

sha() {
	if command -v sha256sum > /dev/null 2>&1; then
		sha256sum "$1" | cut -d ' ' -f 1
	else
		shasum -a 256 "$1" | cut -d ' ' -f 1
	fi
}

# kebab NAME: the Wheel's name of a face in kebab case.
kebab() {
	printf '%s' "$1" | tr 'A-Z' 'a-z' | sed -e 's/&/and/g' -e 's/[^a-z0-9]\{1,\}/-/g' -e 's/^-//' -e 's/-$//'
}

# make_hold: a new holding folder, at mode 700. A hold still standing is
# deleted first.
make_hold() {
	delete_hold || RESULT=1
	if [ -n "${SITTING_HOLD:-}" ]; then
		HOLD=$SITTING_HOLD
		mkdir -p "$HOLD"
	else
		HOLD=$(mktemp -d "${TMPDIR:-/tmp}/face-code-hold.XXXXXX") || exit 1
	fi
	chmod 700 "$HOLD"
}

# delete_hold: deletes the holding folder and everything in it. When anything
# is left, it tells the operator and fails, and the sitting ends with status 1.
delete_hold() {
	[ -n "$HOLD" ] || return 0
	rm -rf "$HOLD"
	if [ -e "$HOLD" ]; then
		say "The holding folder $HOLD could not be deleted. Delete it by hand now."
		HOLD=
		return 1
	fi
	HOLD=
	return 0
}

# --- The watch -------------------------------------------------------------

# w ARGS...: one adb call to the watch, reconnecting once if adb has dropped.
w() {
	[ -s "$ADDR_FILE" ] && ADDR=$(cat "$ADDR_FILE")
	"$ADB" -s "$ADDR" "$@" && return 0
	w_status=$?
	if "$ADB" -s "$ADDR" get-state > /dev/null 2>&1; then
		return "$w_status"
	fi
	reconnect || return "$w_status"
	ADDR=$(cat "$ADDR_FILE")
	"$ADB" -s "$ADDR" "$@"
}

connect() {
	"$ADB" connect "$ADDR" 2> /dev/null | grep -q -E '^(already )?connected to' || return 1
	[ "$("$ADB" -s "$ADDR" get-state 2> /dev/null)" = device ] || return 1
	printf '%s\n' "$ADDR" > "$ADDR_FILE"
	CONNECTED=yes
	remember
}

# remember: keeps the address that connected for the next sitting. A failure
# to keep it costs only the next sitting's question.
remember() {
	if mkdir -p "$REMEMBER_DIR" 2> /dev/null; then
		(umask 077 && printf '%s\n' "$ADDR" > "$REMEMBER") 2> /dev/null && return 0
	fi
	say "The watch's address could not be kept in $REMEMBER; the next sitting asks for it."
	return 0
}

# reconnect: finds the watch again after adb drops. Wireless debugging's port
# changes when it restarts, so it looks the port up by mDNS on the watch's own
# address, and asks the operator when that finds nothing.
reconnect() {
	say "The watch dropped its connection. Reconnecting."
	find_watch
}

# lookup_watch: looks the watch's port up by mDNS on the host of ADDR.
lookup_watch() {
	host=${ADDR%:*}
	found=$("$ADB" mdns services 2> /dev/null | tr '\t' ' ' |
		grep '_adb-tls-connect' | grep -o "$host:[0-9]*" | head -n 1)
	[ -n "$found" ] || return 1
	ADDR=$found
	connect
}

# find_watch: looks the watch's port up by mDNS, and asks the operator for the
# address when that finds nothing. The unattended form asks nothing and
# fails instead: find_watch runs inside command substitutions, where a
# finish would end only the subshell, so the caller's own failure ends the
# sitting.
find_watch() {
	lookup_watch && return 0
	[ "$UNATTENDED" = yes ] && return 1
	while :; do
		ask "Enter the address the watch shows under Wireless debugging (for example 192.168.1.20:41234), or s to stop:" s
		[ "$REPLY" = s ] && return 1
		ADDR=$REPLY
		connect && return 0
		say "That did not connect."
	done
}

prop() { w shell getprop "$1" | tr -d '\r'; }

# list_faces FILE: writes every Watch Face Push package on the watch into FILE,
# which is always in the holding folder. A listing of more than one keeps the
# archive from being sent.
list_faces() {
	w shell pm list packages | tr -d '\r' | sed -n 's/^package://p' |
		grep '\.watchfacepush\.' | sort > "$1"
	[ "$(wc -l < "$1" | tr -d ' ')" -le 1 ] || LISTED_MORE=yes
}

# choose_active: asks the operator which listed face is on the watch and sets
# ACTIVE. The listing is shown on the screen only.
choose_active() {
	list_faces "$HOLD/packages"
	n=$(wc -l < "$HOLD/packages" | tr -d ' ')
	if [ "$n" -eq 0 ]; then
		ACTIVE=
		return 1
	fi
	w shell dumpsys wallpaper 2> /dev/null | tr -d '\r' > "$HOLD/dumpsys" || :
	say "Watch Face Push faces on the watch:"
	i=0
	while read -r p; do
		i=$((i + 1))
		mark=
		grep -q -F "$p" "$HOLD/dumpsys" && mark=' (named by dumpsys)'
		say "  $i. $p$mark"
	done < "$HOLD/packages"
	ask "Which of these is the face on the watch? Enter its number, or 0 if none:"
	case $REPLY in '' | *[!0-9]*) ACTIVE= ; return 1 ;; esac
	if [ "$REPLY" -lt 1 ] || [ "$REPLY" -gt "$n" ]; then
		ACTIVE=
		return 1
	fi
	ACTIVE=$(sed -n "${REPLY}p" "$HOLD/packages")
	SLOTS=$n
	PREFIX=${ACTIVE%%.watchfacepush.*}
	return 0
}

# copy PACKAGE DEST: finds, copies and checks the package; prints its hash.
copy() {
	path=$(w shell pm path "$1" | tr -d '\r' | sed -n 's/^package://p' | head -n 1)
	[ -n "$path" ] || return 1
	w pull "$path" "$2" > /dev/null 2>&1 || return 1
	[ -s "$2" ] || return 1
	unzip -l "$2" > /dev/null 2>&1 || return 2
	unzip -p "$2" 'res/raw/*' 2> /dev/null | grep -q '<WatchFace' || return 2
	sha "$2"
}

# --- Ending --------------------------------------------------------------

disconnect() {
	[ "$CONNECTED" = yes ] || return 0
	[ -s "$ADDR_FILE" ] && ADDR=$(cat "$ADDR_FILE")
	"$ADB" disconnect "$ADDR" > /dev/null 2>&1
	CONNECTED=no
	log "disconnected; no further call to the watch"
}

pack() {
	(cd "$OUT" && tar -cf "$NAME.tar" "$NAME") || return 1
	say ""
	say "The sitting folder is packed: $OUT/$NAME.tar"
	say "Its SHA-256 is $(sha "$OUT/$NAME.tar")."
}

# send: step 6, the archive copied to Babbie. It is not sent where the watch
# listed more than one Watch Face Push package, since a face chosen from the
# list may then be kept under another's name.
send() {
	if [ "$LISTED_MORE" = yes ]; then
		say "The watch listed more than one Watch Face Push package, so nothing is sent. Tell the liaison."
		return 1
	fi
	if ! scp -q -o ConnectTimeout=30 "$OUT/$NAME.tar" "$SEND_TO"; then
		say "The archive could not be sent to Babbie. Copy it there by hand, and tell the liaison."
		return 1
	fi
	say "It is sent to Babbie. Tell the liaison it is sent, with its SHA-256."
}

# --- What a stop prints --------------------------------------------------
#
# The sitting steps are not on the screen where seal runs, so a stop prints
# the step the operator needs and points at none by number. A stop names its
# words in STOP_SAYS, and finish prints them last, so that they are the last
# thing on the screen above seal's own line; not_found prints them alone.

# say_write_address: the one line that writes the address Wireless
# debugging shows, to the file the next sealing reads it from.
say_write_address() {
	say ""
	say "  printf '%s\\n' '<the address and port Wireless debugging shows on its main screen>' > '$REMEMBER'"
}

# say_wireless_debugging: where Wireless debugging is on the watch, for a
# watch that was not found.
say_wireless_debugging() {
	say "On the watch, open Settings → Developer options → Wireless debugging and"
	say "turn it on. Keep the watch's Wi-Fi on, on the same network as this computer"
	say "(Settings → Connectivity → Wi-Fi). If Developer options is not in Settings,"
	say "open Settings → System → About → Versions and tap Build number seven times;"
	say "then, in Developer options, turn on ADB debugging and Wireless debugging."
	say "Then seal again. A changed port is found by itself. If the address before"
	say "the colon on Wireless debugging's main screen has changed, write the address"
	say "and port it shows there first, on this computer:"
	say_write_address
}

say_watch_not_found() {
	say "The watch was not found."
	say_wireless_debugging
}

# say_pair_and_write: how to pair this computer with the watch and write
# the watch's address, for a sealing that has no address remembered.
say_pair_and_write() {
	say "On the watch, turn Wireless debugging on: Settings → Developer options →"
	say "Wireless debugging. If this computer has never been paired with the watch,"
	say "open Wireless debugging → Pair new device on the watch, which shows a code"
	say "and an address with a port, and run on this computer:"
	say ""
	say "  adb pair <the address and port the pairing screen shows>"
	say ""
	say "Enter the code, and answer Allow when the watch asks. Then write the"
	say "address and port Wireless debugging shows on its main screen, which is not"
	say "the pairing screen's, and seal again:"
	say ""
	say "  mkdir -p '$REMEMBER_DIR' && chmod 700 '$REMEMBER_DIR'"
	say_write_address
}

say_no_address() {
	say "No address of the watch is remembered."
	say_pair_and_write
}

undo_reminder() {
	say ""
	say "Step 7, each at your choice: wireless debugging off, ADB debugging off,"
	say "developer options off, the pairing forgotten at the watch, adb removed"
	say "with ~/.android/adbkey and adbkey.pub."
	return 0
}

# finish STATUS: ends the sitting, packing what it has. The interactive form
# sends the archive when the sitting has gone well; the unattended form sends
# nothing, and writes its two lines to stdout only when it ends with 0, a face
# copied and the archive packed. It exits with STATUS, or with 1 if anything in
# the ending failed.
finish() {
	disconnect
	delete_hold || RESULT=1
	rm -rf "$STATE"
	PACKED=yes
	if ! pack; then
		PACKED=no
		RESULT=1
		[ "$UNATTENDED" = yes ] ||
			say "The sitting folder could not be packed, so nothing is sent. Tell the liaison."
	elif [ "$UNATTENDED" = no ]; then
		if [ "$1" -eq 0 ] && [ "$RESULT" -eq 0 ]; then
			send || RESULT=1
		else
			say "The sitting did not end well, so nothing is sent to Babbie."
		fi
	fi
	undo_reminder
	if [ -n "$STOP_SAYS" ]; then
		say ""
		"$STOP_SAYS"
	fi
	[ "$1" -ne 0 ] && exit "$1"
	if [ "$UNATTENDED" = yes ]; then
		[ "$PACKED" = yes ] && [ "$SEALED" = yes ] || exit 1
		[ "$RESULT" -eq 0 ] &&
			printf 'archive %s\nsha256 %s\n' "$(cd "$OUT" && pwd)/$NAME.tar" "$(sha "$OUT/$NAME.tar")"
	fi
	exit "$RESULT"
}

# not_found STATUS: ends a sitting that did not find the watch. Nothing was
# copied, so nothing is kept: the sitting folder is deleted unpacked, with
# the log the stop wrote in it, no sum is taken, and step 7 is not printed,
# since the operator seals again. The
# stop's words in STOP_SAYS are then the only outcome on the screen. It exits
# with STATUS, as finish does a stop, so that seal names the stop; what could
# not be deleted is said above the stop's words.
not_found() {
	disconnect
	delete_hold || :
	rm -rf "$STATE" "$F"
	[ ! -e "$F" ] || say "The sitting folder $F could not be deleted. Delete it by hand now."
	if [ -n "$STOP_SAYS" ]; then
		say ""
		"$STOP_SAYS"
	fi
	exit "$1"
}

on_interrupt() {
	trap - INT TERM HUP
	say ""
	say "Interrupted."
	log "interrupted"
	disconnect
	delete_hold
	rm -rf "$STATE"
	exit 130
}
trap on_interrupt INT TERM HUP

# route_failed REASON: the first face could not be copied. Nothing on the
# watch has changed, and the sitting ends.
route_failed() {
	log "route failed: $1"
	say ""
	say "The route failed: $1."
	say "Nothing on the watch has changed. Tell the liaison what it said."
	finish 1
}

# --- The sitting -----------------------------------------------------------

# The name is used only quoted, and never in an eval or a command's text. A
# name that makes no file name stops the unattended form before the watch is
# reached, and leaves no sitting folder.
if [ "$UNATTENDED" = yes ]; then
	FACE_SLUG=$(kebab "$FACE_NAME")
	if [ -z "$FACE_SLUG" ]; then
		echo "The name makes no file name: nothing is copied." >&2
		rm -rf "$STATE" "$F"
		exit 2
	fi
fi

say "face-code's sitting. Step 1 is done when the watch is paired."
ADDR=$(head -n 1 "$REMEMBER" 2> /dev/null | tr -d '\r')
if [ "$UNATTENDED" = yes ]; then
	if [ -z "$ADDR" ]; then
		log "no address is remembered"
		STOP_SAYS=say_no_address
		not_found 4
	fi
	if connect; then
		log "connected at the remembered address"
	elif lookup_watch; then
		log "connected after the remembered address failed"
	else
		log "could not connect to the watch"
		STOP_SAYS=say_watch_not_found
		not_found 4
	fi
elif [ -n "$ADDR" ]; then
	say "Connecting to the watch at the address remembered from the last sitting."
	if connect; then
		log "connected at the remembered address"
	elif find_watch; then
		log "connected after the remembered address failed"
	else
		log "could not connect to the watch"
		say "The watch did not connect. Nothing has been sent to it."
		not_found 1
	fi
else
	ask "Enter the address the watch shows under Wireless debugging (for example 192.168.1.20:41234):"
	ADDR=$REPLY
	if ! connect; then
		log "could not connect to the watch"
		say "The watch did not connect. Nothing has been sent to it."
		not_found 1
	fi
fi
make_hold

# Step 2: identify.
log "step 2: identify"
log "model: $(prop ro.product.model)"
log "build: $(prop ro.build.id), Android $(prop ro.build.version.release)"
log "screen: $(w shell wm size | tr -d '\r'); $(w shell wm density | tr -d '\r')"
log "time zone: $(prop persist.sys.timezone)"
log "12/24-hour setting: $(w shell settings get system time_12_24 | tr -d '\r')"
loc=$(prop persist.sys.locale)
[ -n "$loc" ] || loc=$(prop ro.product.locale)
log "locale: $loc"
# The watch's configuration chooses among a face's resources; its mobile
# country and network codes are left out.
cfg=$(w shell am get-config | tr -d '\r' | sed -n 's/^config: //p' | sed -e 's/^mcc[0-9]*-//' -e 's/^mnc[0-9]*-//')
log "config: $cfg"
if [ "$UNATTENDED" = yes ]; then
	list_faces "$HOLD/packages"
	SLOTS=$(wc -l < "$HOLD/packages" | tr -d ' ')
	# An empty listing from a watch that no longer answers is a watch not
	# found, not a watch with no face.
	if [ "$SLOTS" -eq 0 ] && ! w get-state > /dev/null 2>&1; then
		log "unattended: the watch did not answer at the listing"
		STOP_SAYS=say_watch_not_found
		not_found 4
	fi
	if [ "$SLOTS" -ne 1 ]; then
		log "unattended: $SLOTS Watch Face Push face(s) listed; nothing is copied"
		say "The watch lists $SLOTS faces, not one: nothing is copied."
		finish 3
	fi
	ACTIVE=$(cat "$HOLD/packages")
	PREFIX=${ACTIVE%%.watchfacepush.*}
else
	choose_active || route_failed "no Pujie face is on the watch, or none was confirmed"
fi
log "slots: $SLOTS Watch Face Push face(s) on the watch"
log "observed prefix: $PREFIX"
FIRST=$ACTIVE

# Step 3: copy the face on the watch.
log "step 3: copy the face on the watch"
hash=$(copy "$FIRST" "$HOLD/first.apk")
case $? in
0) ;;
2) route_failed "the package copied is not a Watch Face Format package" ;;
*) route_failed "the watch refused to give up the face's package (pm path or adb pull)" ;;
esac
log "route: the package was found, copied and opened; it holds WFF XML"
if [ "$UNATTENDED" = yes ]; then
	FIRST_NAME=$FACE_NAME
	slug=$FACE_SLUG
else
	slug=
	while [ -z "$slug" ]; do
		ask "The face on the watch: its name, as the Wheel names it:"
		FIRST_NAME=$REPLY
		slug=$(kebab "$FIRST_NAME")
		if [ -z "$slug" ] && [ "$INPUT_ENDED" = yes ]; then
			log "the first face was not named; its package is not kept"
			delete_hold || :
			finish 1
		fi
	done
fi
mv "$HOLD/first.apk" "$F/packages/$slug.apk"
log "first face: the Wheel working $FIRST_NAME, package $FIRST, sha256 $hash"
SEALED=yes
COPIED="$hash $slug"
delete_hold || finish 1
log "holding folder deleted at the end of step 3"
say "$FIRST_NAME is copied."

# Step 4: further faces, one at a time, each copied while it is the face on
# the watch. Pujie may put every face it sends in one Watch Face Push
# package, so a face is known by its package's hash, not by its package's
# name: a copy whose hash matches one already taken at this sitting is not a
# new face. Each face is named before it is copied.
MORE=0
if [ "$UNATTENDED" = no ]; then
	while :; do
		make_hold
		ask "Step 4: is there another face to copy? If there is, put it on the watch and enter its name as the Wheel names it; if not, enter done:" done
		if [ "$REPLY" = done ]; then
			delete_hold || finish 1
			break
		fi
		NEXT_NAME=$REPLY
		slug=$(kebab "$NEXT_NAME")
		if [ -z "$slug" ]; then
			delete_hold || finish 1
			continue
		fi
		if [ -e "$F/packages/$slug.apk" ]; then
			say "$NEXT_NAME is already copied at this sitting."
			delete_hold || finish 1
			continue
		fi
		list_faces "$HOLD/packages"
		if [ "$(wc -l < "$HOLD/packages" | tr -d ' ')" -eq 1 ]; then
			ACTIVE=$(cat "$HOLD/packages")
		elif ! choose_active; then
			say "No Watch Face Push face was confirmed on the watch."
			delete_hold || finish 1
			continue
		fi
		hash=$(copy "$ACTIVE" "$HOLD/next.apk")
		case $? in
		0) ;;
		2)
			say "The package copied is not a Watch Face Format package."
			log "a copy at step 4 was not a Watch Face Format package"
			delete_hold || finish 1
			continue
			;;
		*)
			say "The watch did not give up the face's package."
			log "a copy at step 4 was refused (pm path or adb pull)"
			delete_hold || finish 1
			continue
			;;
		esac
		same=$(printf '%s\n' "$COPIED" | grep "^$hash " | head -n 1 | cut -d ' ' -f 2-)
		if [ -n "$same" ]; then
			say "The face on the watch is still the one copied as $same, not $NEXT_NAME. Enter the name again when $NEXT_NAME is on the watch."
			log "a copy at step 4 matched a face already copied; not kept"
			delete_hold || finish 1
			continue
		fi
		mv "$HOLD/next.apk" "$F/packages/$slug.apk"
		COPIED="$COPIED
$hash $slug"
		MORE=$((MORE + 1))
		delete_hold || finish 1
		log "face copied: the Wheel working $NEXT_NAME, package $ACTIVE, sha256 $hash"
		say "$NEXT_NAME is copied."
	done
fi
FIRST=
log "faces copied after the first: $MORE"

# Step 5: disconnect.
disconnect
delete_hold || RESULT=1
say "Step 5 is done: the watch is disconnected."
finish "$RESULT"
