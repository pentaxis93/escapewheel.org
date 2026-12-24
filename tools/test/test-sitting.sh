#!/bin/sh
# The sitting script's tests, against the adb stand-in.
# Run from anywhere: sh tools/test/test-sitting.sh [test name...]
# SITTING_SHELL=dash runs the script under dash; KEEP=1 keeps each test's
# directory to read.

. "$(dirname "$0")/lib.sh"

# The answers to a whole sitting: the address, the first face listed, its
# name, Panthera, then Salt & Void's name (in kebab case, since the answers
# are split at spaces); then no more faces.
WHEEL="$ADDRESS 1 Panthera salt-and-void done"
# The same, for a sitting that finds the watch by itself and asks no address.
FOUND="1 Panthera salt-and-void done"

test_whole_sitting() {
	TEST=whole_sitting
	setup "$FIRST_PKG" first.apk
	run_sitting $WHEEL
	assert_status 0
	unpack_archive
	d=$(ls -d "$T"/unpacked/sitting-*)
	[ "$(ls "$d" | tr '\n' ' ')" = "log.txt packages " ] || fail "the sitting folder holds: $(ls "$d")"
	[ "$(ls "$d/packages" | tr '\n' ' ')" = "panthera.apk salt-and-void.apk " ] || fail "packages: $(ls "$d/packages")"
	cmp -s "$d/packages/salt-and-void.apk" "$FIXTURES/salt-and-void.apk" || fail "Salt & Void's package is not the one sent"
	assert_log "slots: 1 Watch Face Push face(s) on the watch"
	assert_log "observed prefix: com.example"
	assert_log "config: en-rUS-ldltr-sw227dp"
	assert_nowhere mcc310 "$T/unpacked"
	assert_log "first face: the Wheel working Panthera, package $FIRST_PKG"
	assert_log "face copied: the Wheel working salt-and-void, package $SV_PKG"
	assert_log "faces copied after the first: 1"
	assert_output "Panthera is copied."
	assert_output "Step 4: is there another face to copy? If there is, put it on the watch and enter its name as the Wheel names it; if not, enter done:"
	assert_output "Step 5 is done"
	[ "$(cat "$XDG_STATE_HOME/face-code/watch-address")" = "$ADDRESS" ] || fail "the address was not remembered"
	assert_allowed_calls
	assert_nothing_after_disconnect
	assert_nowhere "$ADDRESS" "$T/unpacked"
	assert_nowhere "10.0.0.5" "$T/unpacked"
	assert_nowhere ABC123 "$T/unpacked"
	[ "$(cat "$XDG_STATE_HOME/face-code/watch-serial")" = ABC123 ] || fail "the watch's serial was not remembered"
	assert_no_file "$T/hold"
	assert_sent
	teardown
}

test_interrupted_before_the_name() {
	TEST=interrupted_before_the_name
	setup "$PERSONAL_PKG" personal.apk
	# The script is stopped with TERM once it has asked the operator to name
	# the face; nothing names it in the sitting folder. Its input stays open
	# until it has ended, so that nothing but the TERM ends its wait for the
	# name, however late a busy machine brings it there. A script that the
	# TERM does not stop is sent it once more at the limit, meets the end of
	# its input there, and fails.
	mkfifo "$T/answers"
	: > "$T/running"
	PATH="$T/bin:$PATH" "$SHELL_UNDER_TEST" "$ROOT/tools/sitting.sh" "$OUTD" < "$T/answers" > "$T/output.txt" 2>&1 &
	pid=$!
	(printf '%s\n' "$ADDRESS" 1; stop_at_limit "$pid") > "$T/answers" 2> /dev/null &
	holder=$!
	if wait_for_output "$pid" "The face on the watch: its name, as the Wheel names it:"; then
		kill -TERM "$pid" || fail "the script had ended before the TERM"
	else
		fail "the script did not ask for the face's name"
	fi
	wait "$pid"
	STATUS=$?
	rm -f "$T/running"
	wait "$holder"
	[ $? -ne 1 ] || fail "the script was still running at the limit"
	assert_status 130
	assert_nowhere "$PERSONAL_PKG" "$OUTD"
	assert_no_file "$T/hold"
	assert_calls '^adb disconnect'
	assert_log "interrupted"
	assert_not_sent
	teardown
}

test_pull_refused() {
	TEST=pull_refused
	setup "$FIRST_PKG" first.apk
	touch "$STANDIN/pm-path-fails"
	run_sitting "$ADDRESS" 1
	assert_status 1
	assert_output "Nothing on the watch has changed"
	assert_log "route failed: the watch refused"
	assert_output "nothing is sent to Babbie"
	assert_calls '^adb disconnect'
	assert_file "$(archive)"
	assert_no_file "$T/hold"
	assert_not_sent
	teardown
}

test_not_a_face() {
	TEST=not_a_face
	setup "$FIRST_PKG" not-a-face.apk
	run_sitting "$ADDRESS" 1
	assert_status 1
	assert_output "Nothing on the watch has changed"
	assert_log "route failed: the package copied is not a Watch Face Format package"
	assert_not_sent
	teardown
}

test_connect_fails() {
	TEST=connect_fails
	setup "$FIRST_PKG" first.apk
	touch "$STANDIN/connect-fails"
	run_sitting "$ADDRESS"
	assert_status 1
	assert_output "The watch did not connect. Nothing has been sent to it."
	assert_nothing_kept
	assert_no_calls '^adb -s'
	assert_not_sent
	teardown
}

test_remembered_address_not_found() {
	TEST=remembered_address_not_found
	setup "$FIRST_PKG" first.apk
	# The remembered address fails, mDNS finds nothing, and the operator
	# stops at the question for the address.
	remember_address "$ADDRESS"
	touch "$STANDIN/dropped"
	run_sitting ""
	assert_status 1
	assert_output "The watch did not connect. Nothing has been sent to it."
	assert_nothing_kept
	assert_not_sent
	teardown
}

test_drop_and_new_port() {
	TEST=drop_and_new_port
	setup "$FIRST_PKG" first.apk
	# The connection drops in the second pull, part-way through Salt & Void's
	# package; mDNS finds the watch's new port and the pull is made again.
	remember_address "$ADDRESS"
	echo 2 > "$STANDIN/drop-at"
	echo 10.0.0.5:40123 > "$STANDIN/new-address"
	printf 'adb-ABC123-x1y2z3\t_adb-tls-connect._tcp\t10.0.0.5:40123\n' > "$STANDIN/mdns"
	run_sitting $FOUND
	assert_status 0
	assert_calls '^adb mdns services$'
	assert_calls '^adb connect 10.0.0.5:40123$'
	unpack_archive
	d=$(ls -d "$T"/unpacked/sitting-*)
	cmp -s "$d/packages/salt-and-void.apk" "$FIXTURES/salt-and-void.apk" || fail "the package pulled after the drop is not whole"
	assert_nowhere 40123 "$T/unpacked"
	teardown
}

test_drop_asks_for_port() {
	TEST=drop_asks_for_port
	setup "$FIRST_PKG" first.apk
	echo 2 > "$STANDIN/drop-at"
	echo 10.0.0.5:40200 > "$STANDIN/new-address"
	run_sitting "$ADDRESS" 1 Panthera salt-and-void 10.0.0.5:40200 done
	assert_status 0
	assert_output "Enter the address and port Wireless debugging shows on its main screen (for example 192.168.1.20:41234), or press Enter to stop:"
	assert_calls '^adb connect 10.0.0.5:40200$'
	teardown
}

test_drop_in_a_command_substitution() {
	TEST=drop_in_a_command_substitution
	setup "$FIRST_PKG" first.apk
	# The second pm path, read inside a command substitution, drops the
	# connection; every later call uses the new port.
	remember_address "$ADDRESS"
	echo 2 > "$STANDIN/drop-at-path"
	echo 10.0.0.5:40321 > "$STANDIN/new-address"
	printf 'adb-ABC123-x1y2z3\t_adb-tls-connect._tcp\t10.0.0.5:40321\n' > "$STANDIN/mdns"
	run_sitting $FOUND
	assert_status 0
	assert_calls '^adb connect 10.0.0.5:40321$'
	after=$(sed -n '/^adb connect 10.0.0.5:40321$/,$p' "$STANDIN/calls.log" | grep -c '37001')
	[ "$after" -eq 0 ] || fail "$after calls used the old port after the reconnection"
	assert_log "face copied: the Wheel working salt-and-void"
	teardown
}

test_hold_not_deleted() {
	TEST=hold_not_deleted
	# Root deletes a folder whatever its mode, so the test needs another user.
	if [ "$(id -u)" -eq 0 ]; then
		echo "  skipped: needs a user other than root"
		return
	fi
	setup "$FIRST_PKG" first.apk
	# Salt & Void's pull leaves something in the holding folder that cannot
	# be deleted.
	cat > "$STANDIN/hook" << EOF
#!/bin/sh
case "\$*" in *" pull "*saltandvoid*)
	mkdir -p "$T/hold/stuck" && touch "$T/hold/stuck/file" && chmod 500 "$T/hold/stuck" ;;
esac
exit 0
EOF
	chmod +x "$STANDIN/hook"
	run_sitting $WHEEL
	chmod -R u+w "$T/hold" 2> /dev/null
	assert_status 1
	assert_output "could not be deleted"
	assert_not_sent
	assert_output "nothing is sent"
	teardown
}

test_one_package_for_every_face() {
	TEST=one_package_for_every_face
	# Pujie keeps every face in one package, whose name never changes. The
	# second pull still gives Meniscus (the face on the watch has not
	# changed), the third gives Salt & Void and the fourth Panthera; a face
	# named twice is not copied again.
	setup "$PUJIE_PKG" first.apk
	rm -f "$STANDIN/after-pull"
	cat > "$STANDIN/hook" << EOF
#!/bin/sh
case "\$*" in *" pull "*) ;; *) exit 0 ;; esac
n=\$(cat "$STANDIN/count.pull" 2> /dev/null || echo 0)
n=\$((n + 1))
echo "\$n" > "$STANDIN/count.pull"
case \$n in
3) cp "$FIXTURES/salt-and-void.apk" "$STANDIN/apk/$PUJIE_PKG" ;;
4) cp "$FIXTURES/personal.apk" "$STANDIN/apk/$PUJIE_PKG" ;;
esac
exit 0
EOF
	chmod +x "$STANDIN/hook"
	run_sitting "$ADDRESS" 1 Meniscus salt-and-void salt-and-void Panthera Meniscus done
	assert_status 0
	assert_output "The face on the watch is still the one copied as meniscus, not salt-and-void. Enter the name again when salt-and-void is on the watch."
	assert_output "Meniscus is already copied"
	assert_log "a copy at step 4 matched a face already copied; not kept"
	assert_log "face copied: the Wheel working salt-and-void, package $PUJIE_PKG"
	assert_log "face copied: the Wheel working Panthera, package $PUJIE_PKG"
	assert_log "faces copied after the first: 2"
	unpack_archive
	d=$(ls -d "$T"/unpacked/sitting-*)
	[ "$(ls "$d/packages" | tr '\n' ' ')" = "meniscus.apk panthera.apk salt-and-void.apk " ] || fail "packages: $(ls "$d/packages")"
	cmp -s "$d/packages/salt-and-void.apk" "$FIXTURES/salt-and-void.apk" || fail "Salt & Void's package is not the one sent"
	cmp -s "$d/packages/meniscus.apk" "$FIXTURES/first.apk" || fail "Meniscus's package is not the first"
	assert_allowed_calls
	assert_nothing_after_disconnect
	assert_no_file "$T/hold"
	teardown
}

test_one_face() {
	TEST=one_face
	# A sitting that copies only the face on the watch: it is copied at
	# step 3, and done at step 4's first question goes straight to
	# disconnecting.
	setup "$PUJIE_PKG" first.apk
	rm -f "$STANDIN/after-pull"
	run_sitting "$ADDRESS" 1 Datum-Zero done
	assert_status 0
	assert_log "first face: the Wheel working Datum-Zero, package $PUJIE_PKG"
	assert_log "faces copied after the first: 0"
	assert_output "Step 5 is done"
	unpack_archive
	[ "$(ls "$T"/unpacked/sitting-*/packages)" = datum-zero.apk ] || fail "packages: $(ls "$T"/unpacked/sitting-*/packages)"
	assert_allowed_calls
	assert_nothing_after_disconnect
	assert_no_file "$T/hold"
	teardown
}

# run_until_input_ends ANSWER...: runs the sitting with the answers and then
# the end of its input, stopping it with TERM if it is still running when
# LIMIT has been counted out; sets STATUS.
run_until_input_ends() {
	printf '%s\n' "$@" > "$T/answers"
	: > "$T/running"
	PATH="$T/bin:$PATH" "$SHELL_UNDER_TEST" "$ROOT/tools/sitting.sh" "$OUTD" < "$T/answers" > "$T/output.txt" 2>&1 &
	pid=$!
	stop_at_limit "$pid" > /dev/null 2>&1 &
	wait "$pid"
	STATUS=$?
	rm -f "$T/running"
	wait
}

test_input_ends_at_step_4() {
	TEST=input_ends_at_step_4
	setup "$FIRST_PKG" first.apk
	run_until_input_ends "$ADDRESS" 1 Panthera
	assert_status 0
	assert_log "faces copied after the first: 0"
	assert_calls '^adb disconnect'
	assert_no_file "$T/hold"
	teardown
}

test_remembered_address() {
	TEST=remembered_address
	setup "$FIRST_PKG" first.apk
	remember_address "$ADDRESS"
	run_sitting 1 Panthera done
	assert_status 0
	assert_output "Connecting to the watch at the address remembered from the last sitting."
	assert_log "connected at the remembered address"
	assert_log "first face: the Wheel working Panthera"
	! grep -q "Enter the address" "$T/output.txt" || fail "the sitting asked for the address"
	assert_no_calls '^adb mdns'
	teardown
}

test_already_connected() {
	TEST=already_connected
	# adb's mDNS has connected the watch before the sitting: adb connect
	# answers "already connected to", which is a connection.
	setup "$FIRST_PKG" first.apk
	remember_address "$ADDRESS"
	touch "$STANDIN/already-connected"
	run_sitting 1 Panthera done
	assert_status 0
	assert_log "connected at the remembered address"
	! grep -q "Enter the address" "$T/output.txt" || fail "the sitting asked for the address"
	teardown
}

test_remembered_port_changed() {
	TEST=remembered_port_changed
	setup "$FIRST_PKG" first.apk
	# Wireless debugging restarted since the last sitting: the remembered
	# port fails, and mDNS finds the new one.
	remember_address "$ADDRESS"
	touch "$STANDIN/dropped"
	echo 10.0.0.5:40555 > "$STANDIN/new-address"
	printf 'adb-ABC123-x1y2z3\t_adb-tls-connect._tcp\t10.0.0.5:40555\n' > "$STANDIN/mdns"
	run_sitting 1 Panthera done
	assert_status 0
	assert_log "connected after the remembered address failed"
	assert_calls '^adb connect 10.0.0.5:40555$'
	! grep -q "Enter the address" "$T/output.txt" || fail "the sitting asked for the address"
	[ "$(cat "$XDG_STATE_HOME/face-code/watch-address")" = 10.0.0.5:40555 ] || fail "the new address was not remembered"
	assert_nowhere 40555 "$T/unpacked"
	teardown
}

test_remembered_and_lookup_fail() {
	TEST=remembered_and_lookup_fail
	setup "$FIRST_PKG" first.apk
	# The remembered port fails and mDNS finds nothing: the operator is asked.
	remember_address "$ADDRESS"
	touch "$STANDIN/dropped"
	echo 10.0.0.5:40666 > "$STANDIN/new-address"
	run_sitting 10.0.0.5:40666 1 Panthera done
	assert_status 0
	assert_output "Enter the address and port Wireless debugging shows on its main screen (for example 192.168.1.20:41234), or press Enter to stop:"
	assert_calls '^adb connect 10.0.0.5:40666$'
	[ "$(cat "$XDG_STATE_HOME/face-code/watch-address")" = 10.0.0.5:40666 ] || fail "the new address was not remembered"
	teardown
}

test_input_ends_at_the_name() {
	TEST=input_ends_at_the_name
	setup "$FIRST_PKG" first.apk
	run_until_input_ends "$ADDRESS" 1
	assert_status 1
	assert_log "the first face was not named; its package is not kept"
	[ -z "$(ls "$OUTD"/sitting-*/packages)" ] || fail "a package was kept"
	assert_no_file "$T/hold"
	assert_calls '^adb disconnect'
	assert_not_sent
	teardown
}

test_named_at_step_3_and_again() {
	TEST=named_at_step_3_and_again
	# The face on the watch at the start is copied at step 3; named again at
	# step 4, it is not copied twice.
	setup "$SV_PKG" salt-and-void.apk
	rm -f "$STANDIN/after-pull"
	run_sitting "$ADDRESS" 1 "Salt-and-Void" salt-and-void done
	assert_status 0
	assert_log "first face: the Wheel working Salt-and-Void, package $SV_PKG"
	assert_output "salt-and-void is already copied at this sitting"
	assert_log "faces copied after the first: 0"
	assert_allowed_calls
	assert_nothing_after_disconnect
	assert_no_file "$T/hold"
	teardown
}

test_two_packages_listed() {
	TEST=two_packages_listed
	# With two packages listed, a face may be kept under another's name: the
	# sitting packs its archive but sends nothing, and says so.
	setup "$PUJIE_PKG" first.apk
	rm -f "$STANDIN/after-pull"
	printf '%s\n%s\n' "$PUJIE_PKG" "$SV_PKG" > "$STANDIN/packages"
	run_sitting "$ADDRESS" 1 Cupel done
	assert_status 1
	assert_file "$(archive)"
	assert_not_sent
	assert_output "nothing is sent"
	assert_output "Tell the liaison"
	teardown
}

test_two_packages_at_step_4() {
	TEST=two_packages_at_step_4
	# One package at step 2, two at step 4: nothing is sent.
	setup "$FIRST_PKG" first.apk
	printf '%s\n%s\n' "$FIRST_PKG" "$SV_PKG" > "$STANDIN/after-pull"
	run_sitting "$ADDRESS" 1 Panthera salt-and-void 2 done
	assert_status 1
	assert_log "face copied: the Wheel working salt-and-void, package $SV_PKG"
	assert_not_sent
	assert_output "nothing is sent"
	teardown
}

test_send_fails() {
	TEST=send_fails
	# Babbie cannot be reached: the archive stays packed, and the operator is
	# told to copy it by hand.
	setup "$FIRST_PKG" first.apk
	touch "$T/scp-fails"
	run_sitting $WHEEL
	assert_status 1
	assert_file "$(archive)"
	assert_output "could not be sent to Babbie"
	[ -z "$(ls "$T/babbie")" ] || fail "sent: $(ls "$T/babbie")"
	teardown
}

# The unattended form: sh tools/sitting.sh <directory> --face -- <name>.

# assert_asked_nothing: the unattended form neither asked nor read its input.
assert_asked_nothing() {
	! grep -q "Enter the address" "$T/output.txt" || fail "the sitting asked for the address"
	! cat "$OUTD"/sitting-*/log.txt 2> /dev/null | grep -q -e "the input ended" -e "reached a question" || fail "the sitting read its input"
}

test_unattended_one_face() {
	TEST=unattended_one_face
	setup "$FIRST_PKG" first.apk
	remember_address "$ADDRESS"
	run_unattended "Tide Basin"
	assert_status 0
	assert_two_lines
	unpack_archive
	[ "$(ls "$T"/unpacked/sitting-*/packages)" = tide-basin.apk ] || fail "packages: $(ls "$T"/unpacked/sitting-*/packages)"
	assert_log "first face: the Wheel working Tide Basin, package $FIRST_PKG"
	assert_log "faces copied after the first: 0"
	assert_no_calls '^adb -s [^ ]+ shell dumpsys'
	assert_asked_nothing
	assert_allowed_calls
	assert_nothing_after_disconnect
	assert_no_file "$T/hold"
	# seal sends the archive; the unattended form sends nothing itself.
	assert_not_sent
	teardown
}

test_unattended_name_with_ampersand() {
	TEST=unattended_name_with_ampersand
	setup "$FIRST_PKG" first.apk
	remember_address "$ADDRESS"
	run_unattended "Salt & Void"
	assert_status 0
	assert_two_lines
	unpack_archive
	[ "$(ls "$T"/unpacked/sitting-*/packages)" = salt-and-void.apk ] || fail "packages: $(ls "$T"/unpacked/sitting-*/packages)"
	assert_log "first face: the Wheel working Salt & Void"
	teardown
}

test_unattended_no_face() {
	TEST=unattended_no_face
	setup "$FIRST_PKG" first.apk
	: > "$STANDIN/packages"
	remember_address "$ADDRESS"
	run_unattended "Tide Basin"
	assert_status 3
	assert_no_stdout
	assert_output "nothing is copied"
	unpack_archive
	[ -z "$(ls "$T"/unpacked/sitting-*/packages)" ] || fail "a package was kept"
	assert_no_calls ' pull '
	assert_asked_nothing
	assert_no_file "$T/hold"
	teardown
}

test_unattended_two_faces() {
	TEST=unattended_two_faces
	setup "$FIRST_PKG" first.apk
	printf '%s\n%s\n' "$FIRST_PKG" "$SV_PKG" > "$STANDIN/packages"
	remember_address "$ADDRESS"
	run_unattended "Tide Basin"
	assert_status 3
	assert_no_stdout
	assert_output "nothing is copied"
	unpack_archive
	[ -z "$(ls "$T"/unpacked/sitting-*/packages)" ] || fail "a package was kept"
	assert_no_calls ' pm path '
	assert_no_calls ' pull '
	assert_nowhere "$FIRST_PKG" "$T/unpacked"
	assert_nowhere "$SV_PKG" "$T/unpacked"
	assert_asked_nothing
	assert_calls '^adb disconnect'
	assert_no_file "$T/hold"
	teardown
}

# A stop prints the step the operator needs, since the sitting steps are not
# on the screen where seal runs: it points at no step by number.
assert_no_step_pointed_at() {
	assert_no_output "step 1"
	assert_no_output "steps 1"
}

# assert_next_step TEXT: the stop says what the person does next in one line,
# the last on the screen, and asks no command written by hand for the watch's
# address.
assert_next_step() {
	tail -n 1 "$T/output.txt" | grep -q -F -- "$1" || fail "the last line lacks: $1"
	assert_no_output "printf"
	assert_no_output "watch-address"
	assert_no_step_pointed_at
}

assert_says_to_turn_wireless_debugging_on() {
	assert_next_step "Next: on the watch, turn on Wireless debugging"
}

assert_says_how_to_pair() {
	assert_next_step "run adb pair <the address and port it shows>"
	assert_output "Pair new device"
}

# assert_nothing_kept: a sitting that never found the watch keeps nothing:
# no sitting folder and no archive, and no word of a packing, a sum or step 7.
assert_nothing_kept() {
	[ -z "$(ls "$OUTD")" ] || fail "the directory holds: $(ls "$OUTD")"
	assert_no_output "packed"
	assert_no_output "SHA-256"
	assert_no_output "Step 7"
}

# assert_stop_first LINE: LINE is the first thing printed after the sitting's
# opening line and the word that it is still looking, so that the stop is the
# first outcome on the screen.
assert_stop_first() {
	said=$(grep -v -e '^$' -e '^Still looking' "$T/output.txt" | sed -n 2p)
	[ "$said" = "$1" ] || fail "the first outcome printed is: $said"
}

test_unattended_no_address() {
	TEST=unattended_no_address
	setup "$FIRST_PKG" first.apk
	run_unattended "Tide Basin"
	assert_status 4
	assert_no_stdout
	assert_nothing_kept
	assert_stop_first "The watch was not found, and no sealing on this computer has found it before."
	assert_says_how_to_pair
	assert_calls '^adb mdns services$'
	assert_no_calls '^adb (connect|-s)'
	assert_asked_nothing
	teardown
}

test_unattended_watch_not_found() {
	TEST=unattended_watch_not_found
	setup "$FIRST_PKG" first.apk
	remember_address "$ADDRESS"
	touch "$STANDIN/connect-fails"
	run_unattended "Tide Basin"
	assert_status 4
	assert_no_stdout
	assert_nothing_kept
	assert_stop_first "The watch was not found."
	assert_says_to_turn_wireless_debugging_on
	assert_calls '^adb mdns services$'
	assert_no_calls '^adb -s'
	assert_asked_nothing
	teardown
}

test_unattended_port_changed() {
	TEST=unattended_port_changed
	setup "$FIRST_PKG" first.apk
	# Wireless debugging restarted since the last sealing: the remembered port
	# fails, and mDNS finds the new one.
	remember_address "$ADDRESS"
	touch "$STANDIN/dropped"
	echo 10.0.0.5:40555 > "$STANDIN/new-address"
	printf 'adb-ABC123-x1y2z3\t_adb-tls-connect._tcp\t10.0.0.5:40555\n' > "$STANDIN/mdns"
	run_unattended "Tide Basin"
	assert_status 0
	assert_two_lines
	assert_log "connected after the remembered address failed"
	assert_calls '^adb connect 10.0.0.5:40555$'
	[ "$(cat "$XDG_STATE_HOME/face-code/watch-address")" = 10.0.0.5:40555 ] || fail "the new address was not remembered"
	assert_asked_nothing
	teardown
}

test_unattended_drop_finds_the_new_port() {
	TEST=unattended_drop_finds_the_new_port
	setup "$FIRST_PKG" first.apk
	remember_address "$ADDRESS"
	# The face's pm path, read inside a command substitution, drops the
	# connection; mDNS finds the new port, and every later call uses it.
	echo 1 > "$STANDIN/drop-at-path"
	echo 10.0.0.5:40321 > "$STANDIN/new-address"
	printf 'adb-ABC123-x1y2z3\t_adb-tls-connect._tcp\t10.0.0.5:40321\n' > "$STANDIN/mdns"
	run_unattended "Tide Basin"
	assert_status 0
	assert_two_lines
	assert_calls '^adb connect 10.0.0.5:40321$'
	after=$(sed -n '/^adb connect 10.0.0.5:40321$/,$p' "$STANDIN/calls.log" | grep -c '37001')
	[ "$after" -eq 0 ] || fail "$after calls used the old port after the reconnection"
	[ "$(remembered watch-address)" = 10.0.0.5:40321 ] || fail "the address found after the drop was not remembered"
	assert_log "first face: the Wheel working Tide Basin"
	assert_asked_nothing
	teardown
}

test_unattended_drop_with_no_answer() {
	TEST=unattended_drop_with_no_answer
	setup "$FIRST_PKG" first.apk
	remember_address "$ADDRESS"
	# The same drop, and mDNS finds nothing: the form asks for no address
	# and the sealing ends.
	echo 1 > "$STANDIN/drop-at-path"
	echo 10.0.0.5:40321 > "$STANDIN/new-address"
	run_unattended "Tide Basin"
	[ "$STATUS" -ne 0 ] || fail "the sealing succeeded"
	assert_no_stdout
	assert_asked_nothing
	unpack_archive
	[ -z "$(ls "$T"/unpacked/sitting-*/packages)" ] || fail "a package was kept"
	assert_no_file "$T/hold"
	teardown
}

test_unattended_drop_before_the_listing() {
	TEST=unattended_drop_before_the_listing
	setup "$FIRST_PKG" first.apk
	remember_address "$ADDRESS"
	# The watch drops at the first read of step 2 and mDNS finds nothing:
	# the listing finds no watch, which is not a watch with no face.
	cat > "$STANDIN/hook" << EOF
#!/bin/sh
case "\$*" in *" getprop ro.product.model") touch "$STANDIN/dropped" ;; esac
exit 0
EOF
	chmod +x "$STANDIN/hook"
	run_unattended "Tide Basin"
	assert_status 4
	assert_no_stdout
	assert_nothing_kept
	assert_output "The watch was not found."
	assert_says_to_turn_wireless_debugging_on
	assert_no_calls ' pm path '
	assert_asked_nothing
	assert_no_file "$T/hold"
	teardown
}

test_unattended_name_makes_no_slug() {
	TEST=unattended_name_makes_no_slug
	setup "$FIRST_PKG" first.apk
	remember_address "$ADDRESS"
	run_unattended '!!!'
	assert_status 2
	assert_no_stdout
	assert_output "The name makes no file name"
	[ -z "$(ls "$OUTD")" ] || fail "the directory holds: $(ls "$OUTD")"
	assert_no_file "$STANDIN/calls.log"
	teardown
}

test_unattended_usage() {
	TEST=unattended_usage
	setup "$FIRST_PKG" first.apk
	remember_address "$ADDRESS"
	PATH="$T/bin:$PATH" "$SHELL_UNDER_TEST" "$ROOT/tools/sitting.sh" "$OUTD" --face Tide < /dev/null > "$T/stdout.txt" 2> "$T/output.txt"
	STATUS=$?
	assert_status 2
	assert_no_stdout
	assert_output "usage: sh tools/sitting.sh <directory> [--face -- <name>]"
	[ -z "$(ls "$OUTD")" ] || fail "the directory holds: $(ls "$OUTD")"
	assert_no_file "$STANDIN/calls.log"
	teardown
}

# A watch whose address has moved, as it does from day to day, is found by
# adb's mDNS listing of Wireless debugging services, and its new address is
# kept.
MOVED=10.0.0.9:41000
WATCH_MDNS="adb-ABC123-x1y2z3\t_adb-tls-connect._tcp\t$MOVED"

test_unattended_address_moved() {
	TEST=unattended_address_moved
	setup "$FIRST_PKG" first.apk
	remember_address "$ADDRESS"
	touch "$STANDIN/dropped"
	echo "$MOVED" > "$STANDIN/new-address"
	# adb's listing as it prints it: a heading, and the pairing service
	# beside the one that connects.
	printf "List of discovered mdns services\nadb-ABC123-x1y2z3\t_adb-tls-pairing._tcp\t10.0.0.9:39001\n$WATCH_MDNS\n" > "$STANDIN/mdns"
	run_unattended "Tide Basin"
	assert_status 0
	assert_two_lines
	assert_no_calls '39001'
	assert_log "connected after the remembered address failed"
	assert_log "the watch was found by mDNS"
	assert_calls "^adb connect $MOVED\$"
	[ "$(remembered watch-address)" = "$MOVED" ] || fail "the new address was not remembered"
	[ "$(remembered watch-serial)" = ABC123 ] || fail "the watch's serial was not remembered"
	unpack_archive
	assert_nowhere ABC123 "$T/unpacked"
	assert_nowhere 10.0.0.9 "$T/unpacked"
	assert_asked_nothing
	assert_allowed_calls
	teardown
}

test_unattended_found_with_nothing_remembered() {
	TEST=unattended_found_with_nothing_remembered
	setup "$FIRST_PKG" first.apk
	# No sealing on this computer has found the watch: once it is paired,
	# mDNS finds it, and no address is written by hand.
	printf "$WATCH_MDNS\n" > "$STANDIN/mdns"
	run_unattended "Tide Basin"
	assert_status 0
	assert_two_lines
	assert_log "connected with no address remembered"
	[ "$(remembered watch-address)" = "$MOVED" ] || fail "the address was not remembered"
	[ "$(remembered watch-serial)" = ABC123 ] || fail "the watch's serial was not remembered"
	assert_asked_nothing
	teardown
}

test_unattended_found_after_a_quiet_listing() {
	TEST=unattended_found_after_a_quiet_listing
	setup "$FIRST_PKG" first.apk
	unset SITTING_TRIES
	# adb's listing is empty while its server has only just started; the
	# watch appears at the second reading.
	remember_address "$ADDRESS"
	touch "$STANDIN/dropped"
	echo "$MOVED" > "$STANDIN/new-address"
	cat > "$STANDIN/hook" << EOF
#!/bin/sh
[ "\$*" = "mdns services" ] && [ -e "$STANDIN/listed-once" ] && printf "$WATCH_MDNS\n" > "$STANDIN/mdns"
[ "\$*" = "mdns services" ] && touch "$STANDIN/listed-once"
exit 0
EOF
	chmod +x "$STANDIN/hook"
	run_unattended "Tide Basin"
	assert_status 0
	assert_two_lines
	[ "$(grep -c '^adb mdns services$' "$STANDIN/calls.log")" -eq 2 ] || fail "the listing was not read again"
	teardown
}

test_unattended_made_findable_while_it_looks() {
	TEST=unattended_made_findable_while_it_looks
	setup "$FIRST_PKG" first.apk
	unset SITTING_LOOKS
	# Wireless debugging is off until the operator turns it on, some looks
	# into the search: the watch is found, and nothing is typed.
	remember_address "$ADDRESS"
	touch "$STANDIN/dropped"
	echo "$MOVED" > "$STANDIN/new-address"
	cat > "$STANDIN/hook" << EOF
#!/bin/sh
[ "\$(grep -c '^adb kill-server\$' "$STANDIN/calls.log")" -ge 5 ] && printf "$WATCH_MDNS\n" > "$STANDIN/mdns"
exit 0
EOF
	chmod +x "$STANDIN/hook"
	run_unattended "Tide Basin"
	assert_status 0
	assert_two_lines
	assert_output "If its Wireless debugging is off, turn it on now"
	assert_log "the watch was found by mDNS after 5 restarts of adb's server"
	assert_asked_nothing
	assert_allowed_calls
	teardown
}

test_unattended_another_device_is_let_go() {
	TEST=unattended_another_device_is_let_go
	setup "$FIRST_PKG" first.apk
	# Another paired device is listed first, under a name that is not the
	# watch's, as is the watch: it connects, answers with another serial, and
	# is let go; the watch is taken.
	remember_address "$ADDRESS"
	echo ABC123 > "$XDG_STATE_HOME/face-code/watch-serial"
	touch "$STANDIN/dropped"
	echo "$MOVED" > "$STANDIN/new-address"
	echo 10.0.0.7:5555 > "$STANDIN/other-device"
	printf 'adb-OTHER1-a1b2c3\t_adb-tls-connect._tcp\t10.0.0.7:5555\nadb-renamed-q9\t_adb-tls-connect._tcp\t%s\n' "$MOVED" > "$STANDIN/mdns"
	run_unattended "Tide Basin"
	assert_status 0
	assert_two_lines
	assert_calls '^adb disconnect 10.0.0.7:5555$'
	assert_no_calls '^adb -s 10.0.0.7:5555 shell (pm|getprop ro.product)'
	[ "$(remembered watch-address)" = "$MOVED" ] || fail "the watch's address was not remembered"
	[ "$(remembered watch-serial)" = ABC123 ] || fail "the serial remembered changed"
	assert_log "a paired device other than the watch answered; it is not used"
	teardown
}

test_unattended_the_watch_is_tried_first() {
	TEST=unattended_the_watch_is_tried_first
	setup "$FIRST_PKG" first.apk
	# The service adb names for the watch's serial is tried before any other.
	remember_address "$ADDRESS"
	echo ABC123 > "$XDG_STATE_HOME/face-code/watch-serial"
	touch "$STANDIN/dropped"
	echo "$MOVED" > "$STANDIN/new-address"
	echo 10.0.0.7:5555 > "$STANDIN/other-device"
	printf "adb-OTHER1-a1b2c3\t_adb-tls-connect._tcp\t10.0.0.7:5555\n$WATCH_MDNS\n" > "$STANDIN/mdns"
	run_unattended "Tide Basin"
	assert_status 0
	assert_no_calls '10.0.0.7'
	teardown
}

test_unattended_asks_at_the_terminal() {
	TEST=unattended_asks_at_the_terminal
	setup "$FIRST_PKG" first.apk
	# Neither the remembered address nor mDNS finds the watch: the form asks
	# at its terminal, its input still closed, and keeps the address given.
	# A wrong address is asked for again.
	remember_address "$ADDRESS"
	touch "$STANDIN/dropped"
	echo "$MOVED" > "$STANDIN/new-address"
	terminal 10.0.0.1:1111 "$MOVED"
	run_unattended "Tide Basin"
	assert_status 0
	assert_two_lines
	assert_output "The watch was not found on this network."
	assert_output "Enter the address and port Wireless debugging shows on its main screen (for example 192.168.1.20:41234), or press Enter to stop:"
	assert_output "That did not connect."
	assert_log "the watch connected at the address the operator gave"
	[ "$(remembered watch-address)" = "$MOVED" ] || fail "the address given was not remembered"
	[ "$(remembered watch-serial)" = ABC123 ] || fail "the watch's serial was not remembered"
	unpack_archive
	assert_nowhere 10.0.0.9 "$T/unpacked"
	assert_nowhere ABC123 "$T/unpacked"
	teardown
}

test_unattended_stopped_at_the_terminal() {
	TEST=unattended_stopped_at_the_terminal
	setup "$FIRST_PKG" first.apk
	# The operator presses Enter at the question: the sealing stops as a
	# watch not found, and keeps nothing.
	remember_address "$ADDRESS"
	touch "$STANDIN/dropped"
	terminal ""
	run_unattended "Tide Basin"
	assert_status 4
	assert_no_stdout
	assert_nothing_kept
	assert_output "The watch was not found."
	assert_says_to_turn_wireless_debugging_on
	[ "$(remembered watch-address)" = "$ADDRESS" ] || fail "the remembered address changed"
	teardown
}

test_found_with_nothing_remembered() {
	TEST=found_with_nothing_remembered
	setup "$FIRST_PKG" first.apk
	# The interactive form, too, finds the watch before it asks.
	printf "$WATCH_MDNS\n" > "$STANDIN/mdns"
	run_sitting $FOUND
	assert_status 0
	assert_no_output "Enter the address"
	[ "$(remembered watch-address)" = "$MOVED" ] || fail "the address was not remembered"
	assert_sent
	teardown
}

test_unattended_found_on_the_old_host() {
	TEST=unattended_found_on_the_old_host
	setup "$FIRST_PKG" first.apk
	# No serial is known yet, as after a kit that kept none: a service on the
	# remembered address's host is tried before one on another host.
	remember_address "$ADDRESS"
	touch "$STANDIN/dropped"
	echo 10.0.0.5:40555 > "$STANDIN/new-address"
	echo 10.0.0.7:5555 > "$STANDIN/other-device"
	printf 'adb-OTHER1-a1b2c3\t_adb-tls-connect._tcp\t10.0.0.7:5555\nadb-renamed-q9\t_adb-tls-connect._tcp\t10.0.0.5:40555\n' > "$STANDIN/mdns"
	run_unattended "Tide Basin"
	assert_status 0
	assert_no_calls '10.0.0.7'
	teardown
}

test_unattended_a_device_with_no_serial_is_not_the_watch() {
	TEST=unattended_a_device_with_no_serial_is_not_the_watch
	setup "$FIRST_PKG" first.apk
	# Two readings in each look, so that one could try the device twice.
	export SITTING_TRIES=2
	# The watch's serial is known, and a device answers with none: it is not
	# taken for the watch, and is let go.
	remember_address "$ADDRESS"
	echo ABC123 > "$XDG_STATE_HOME/face-code/watch-serial"
	touch "$STANDIN/dropped"
	echo 10.0.0.7:5555 > "$STANDIN/other-device"
	: > "$STANDIN/other-serial"
	printf 'adb-OTHER1-a1b2c3\t_adb-tls-connect._tcp\t10.0.0.7:5555\n' > "$STANDIN/mdns"
	run_unattended "Tide Basin"
	assert_status 4
	assert_calls '^adb disconnect 10.0.0.7:5555$'
	assert_no_calls '10.0.0.7:5555 shell pm'
	# It was tried once in each look, though each look read the listing again.
	looks=$(($(grep -c '^adb kill-server$' "$STANDIN/calls.log") + 1))
	[ "$(grep -c '^adb connect 10.0.0.7:5555$' "$STANDIN/calls.log")" -eq "$looks" ] || fail "the device was tried more than once in a look"
	[ "$(remembered watch-address)" = "$ADDRESS" ] || fail "the remembered address changed"
	teardown
}

test_unattended_a_device_adb_connected_is_left_connected() {
	TEST=unattended_a_device_adb_connected_is_left_connected
	setup "$FIRST_PKG" first.apk
	# A device adb's own mDNS had connected is not the watch: it is not used,
	# and its connection, which this sealing did not make, is left.
	remember_address "$ADDRESS"
	echo ABC123 > "$XDG_STATE_HOME/face-code/watch-serial"
	touch "$STANDIN/dropped"
	echo "$MOVED" > "$STANDIN/new-address"
	echo 10.0.0.7:5555 > "$STANDIN/other-device"
	touch "$STANDIN/other-already-connected"
	printf "adb-OTHER1-a1b2c3\t_adb-tls-connect._tcp\t10.0.0.7:5555\nadb-renamed-q9\t_adb-tls-connect._tcp\t$MOVED\n" > "$STANDIN/mdns"
	run_unattended "Tide Basin"
	assert_status 0
	assert_no_calls '^adb disconnect 10.0.0.7:5555$'
	teardown
}

test_unattended_another_device_is_never_kept() {
	TEST=unattended_another_device_is_never_kept
	setup "$FIRST_PKG" first.apk
	# With nothing known of the watch, another paired device is all mDNS
	# finds. It lists no Watch Face Push package, so the sealing stops, and
	# neither its address nor its serial is kept as the watch's.
	echo 10.0.0.7:5555 > "$STANDIN/other-device"
	printf 'adb-OTHER1-a1b2c3\t_adb-tls-connect._tcp\t10.0.0.7:5555\n' > "$STANDIN/mdns"
	run_unattended "Tide Basin"
	assert_status 3
	assert_no_file "$XDG_STATE_HOME/face-code/watch-address"
	assert_no_file "$XDG_STATE_HOME/face-code/watch-serial"
	teardown
}

test_unattended_a_given_address_is_taken_at_its_word() {
	TEST=unattended_a_given_address_is_taken_at_its_word
	setup "$FIRST_PKG" first.apk
	# The serial remembered is no longer the watch's, as after a reset, so
	# the search passes the watch by; the address the operator gives is
	# taken, and the watch's new serial is kept.
	remember_address "$ADDRESS"
	echo OLD999 > "$XDG_STATE_HOME/face-code/watch-serial"
	touch "$STANDIN/dropped"
	echo "$MOVED" > "$STANDIN/new-address"
	printf "$WATCH_MDNS\n" > "$STANDIN/mdns"
	terminal "$MOVED"
	run_unattended "Tide Basin"
	assert_status 0
	assert_two_lines
	assert_output "Enter the address and port"
	[ "$(remembered watch-serial)" = ABC123 ] || fail "the watch's new serial was not kept"
	teardown
}

test_unattended_never_found_stopped_at_the_terminal() {
	TEST=unattended_never_found_stopped_at_the_terminal
	setup "$FIRST_PKG" first.apk
	unset SITTING_TRIES SITTING_LOOKS
	terminal ""
	run_unattended "Tide Basin"
	assert_status 4
	assert_nothing_kept
	assert_output "The watch was not found, and no sealing on this computer has found it before."
	assert_says_how_to_pair
	# The first look and eight more, each reading the listing five times.
	[ "$(grep -c '^adb mdns services$' "$STANDIN/calls.log")" -eq 45 ] || fail "the listing was read $(grep -c '^adb mdns services$' "$STANDIN/calls.log") times"
	teardown
}

test_unattended_a_drop_asks_once() {
	TEST=unattended_a_drop_asks_once
	setup "$FIRST_PKG" first.apk
	# The watch drops at the first read of step 2, mDNS finds nothing, and
	# the operator presses Enter: one search and one question, and every
	# later read fails at once.
	remember_address "$ADDRESS"
	cat > "$STANDIN/hook" << EOF
#!/bin/sh
case "\$*" in *" getprop ro.product.model") touch "$STANDIN/dropped" ;; esac
exit 0
EOF
	chmod +x "$STANDIN/hook"
	terminal ""
	run_unattended "Tide Basin"
	assert_status 4
	assert_no_stdout
	assert_nothing_kept
	[ "$(grep -c 'Enter the address' "$T/output.txt")" -eq 1 ] || fail "the question was asked $(grep -c 'Enter the address' "$T/output.txt") times"
	[ "$(grep -c '^adb kill-server$' "$STANDIN/calls.log")" -eq 1 ] || fail "the server was restarted $(grep -c '^adb kill-server$' "$STANDIN/calls.log") times"
	# Nothing reaches for the lost watch again.
	assert_no_calls 'getprop ro.build.id'
	assert_no_calls 'pm list packages'
	teardown
}

# assert_says_pair_again: the stop for a watch that is on the network and
# refuses this computer, which asks nothing of its address.
assert_says_pair_again() {
	assert_output "The watch is on the network, but it refuses this computer"
	assert_next_step "run adb pair <the address and port it shows>"
	assert_no_output "Enter the address"
	assert_no_output "turn it on"
	assert_no_step_pointed_at
}

test_unattended_a_lapsed_pairing() {
	TEST=unattended_a_lapsed_pairing
	setup "$FIRST_PKG" first.apk
	# mDNS lists the watch at the very address remembered, and it refuses
	# the connection, as it does once its pairing with this computer has
	# lapsed: the stop says to pair again, and nothing is asked.
	remember_address "$ADDRESS"
	touch "$STANDIN/connect-fails"
	printf "adb-ABC123-x1y2z3\t_adb-tls-connect._tcp\t$ADDRESS\n" > "$STANDIN/mdns"
	terminal "$ADDRESS"
	run_unattended "Tide Basin"
	assert_status 4
	assert_no_stdout
	assert_nothing_kept
	assert_stop_first "The watch is on the network, but it refuses this computer: their pairing has lapsed, as it does after some days unused."
	assert_says_pair_again
	teardown
}

test_unattended_a_lapsed_pairing_elsewhere() {
	TEST=unattended_a_lapsed_pairing_elsewhere
	setup "$FIRST_PKG" first.apk
	# The watch has moved and is listed under its own name, and refuses.
	remember_address "$ADDRESS"
	echo ABC123 > "$XDG_STATE_HOME/face-code/watch-serial"
	touch "$STANDIN/connect-fails"
	printf "$WATCH_MDNS\n" > "$STANDIN/mdns"
	terminal ""
	run_unattended "Tide Basin"
	assert_status 4
	assert_says_pair_again
	teardown
}

test_unattended_a_stranger_refusing_is_no_lapsed_pairing() {
	TEST=unattended_a_stranger_refusing_is_no_lapsed_pairing
	setup "$FIRST_PKG" first.apk
	# A device on another host, under another name, refuses: that is no
	# word of the watch, so the form asks for the address.
	remember_address "$ADDRESS"
	echo ABC123 > "$XDG_STATE_HOME/face-code/watch-serial"
	touch "$STANDIN/connect-fails"
	printf 'adb-OTHER1-a1b2c3\t_adb-tls-connect._tcp\t10.0.0.7:5555\n' > "$STANDIN/mdns"
	terminal ""
	run_unattended "Tide Basin"
	assert_status 4
	assert_output "Enter the address"
	assert_stop_first "The watch was not found on this network."
	assert_output "The watch was not found."
	assert_no_output "refuses this computer"
	teardown
}

test_a_lapsed_pairing() {
	TEST=a_lapsed_pairing
	setup "$FIRST_PKG" first.apk
	# The interactive form, too, says to pair again.
	remember_address "$ADDRESS"
	touch "$STANDIN/connect-fails"
	printf "adb-ABC123-x1y2z3\t_adb-tls-connect._tcp\t$ADDRESS\n" > "$STANDIN/mdns"
	run_sitting ""
	assert_status 1
	assert_says_pair_again
	assert_output "The watch did not connect. Nothing has been sent to it."
	teardown
}

test_drop_at_step_4_then_found_again() {
	TEST=drop_at_step_4_then_found_again
	setup "$FIRST_PKG" first.apk
	# The watch drops at the second pull and the operator stops at the
	# question; at the next face, the watch is looked for again, and the
	# address given is taken.
	echo 2 > "$STANDIN/drop-at"
	echo 10.0.0.5:40200 > "$STANDIN/new-address"
	run_sitting "$ADDRESS" 1 Panthera salt-and-void "" salt-and-void 10.0.0.5:40200 done
	assert_status 0
	assert_output "The watch did not give up the face's package."
	assert_log "face copied: the Wheel working salt-and-void"
	[ "$(remembered watch-address)" = 10.0.0.5:40200 ] || fail "the address given was not remembered"
	teardown
}

test_unattended_an_unauthorized_device_is_let_go() {
	TEST=unattended_an_unauthorized_device_is_let_go
	setup "$FIRST_PKG" first.apk
	remember_address "$ADDRESS"
	touch "$STANDIN/dropped"
	echo "$MOVED" > "$STANDIN/new-address"
	echo 10.0.0.7:5555 > "$STANDIN/other-device"
	touch "$STANDIN/other-unauthorized"
	printf "adb-OTHER1-a1b2c3\t_adb-tls-connect._tcp\t10.0.0.7:5555\n$WATCH_MDNS\n" > "$STANDIN/mdns"
	run_unattended "Tide Basin"
	assert_status 0
	assert_calls '^adb disconnect 10.0.0.7:5555$'
	assert_no_calls '10.0.0.7:5555 shell'
	teardown
}

test_unattended_the_terminal_ends() {
	TEST=unattended_the_terminal_ends
	setup "$FIRST_PKG" first.apk
	# The terminal gives no line at all: the question ends as a stop.
	remember_address "$ADDRESS"
	touch "$STANDIN/dropped"
	: > "$T/terminal"
	export SITTING_TTY="$T/terminal"
	run_unattended "Tide Basin"
	assert_status 4
	assert_output "Enter the address"
	assert_output "The watch was not found."
	teardown
}

test_unattended_a_drop_answered_at_the_terminal() {
	TEST=unattended_a_drop_answered_at_the_terminal
	setup "$FIRST_PKG" first.apk
	# The watch drops at the first read of step 2, mDNS finds nothing, and
	# the operator gives the new address: the sealing goes on there.
	remember_address "$ADDRESS"
	echo "$MOVED" > "$STANDIN/new-address"
	cat > "$STANDIN/hook" << EOF
#!/bin/sh
case "\$*" in *" getprop ro.product.model") [ -e "$STANDIN/dropped-once" ] || { touch "$STANDIN/dropped" "$STANDIN/dropped-once"; } ;; esac
exit 0
EOF
	chmod +x "$STANDIN/hook"
	terminal "$MOVED"
	run_unattended "Tide Basin"
	assert_status 0
	assert_two_lines
	assert_log "model: Pixel Watch 5"
	[ "$(remembered watch-address)" = "$MOVED" ] || fail "the address given was not remembered"
	teardown
}

test_unattended_an_unreachable_listing_is_no_lapsed_pairing() {
	TEST=unattended_an_unreachable_listing_is_no_lapsed_pairing
	setup "$FIRST_PKG" first.apk
	# The watch's service is still listed, but its address answers nothing,
	# as when the watch has gone: that is no lapsed pairing, so the form asks.
	remember_address "$ADDRESS"
	touch "$STANDIN/unreachable"
	printf "adb-ABC123-x1y2z3\t_adb-tls-connect._tcp\t$ADDRESS\n" > "$STANDIN/mdns"
	terminal ""
	run_unattended "Tide Basin"
	assert_status 4
	assert_output "Enter the address"
	assert_no_output "refuses this computer"
	teardown
}

test_unattended_a_stranger_at_the_old_address() {
	TEST=unattended_a_stranger_at_the_old_address
	setup "$FIRST_PKG" first.apk
	# The watch's serial is known, and another device now has the watch's old
	# host and refuses: that is no word of the watch.
	remember_address "$ADDRESS"
	echo ABC123 > "$XDG_STATE_HOME/face-code/watch-serial"
	touch "$STANDIN/connect-fails"
	printf 'adb-OTHER1-a1b2c3\t_adb-tls-connect._tcp\t10.0.0.5:5555\n' > "$STANDIN/mdns"
	terminal ""
	run_unattended "Tide Basin"
	assert_status 4
	assert_output "Enter the address"
	assert_no_output "refuses this computer"
	teardown
}

test_unattended_a_drop_is_no_lapsed_pairing() {
	TEST=unattended_a_drop_is_no_lapsed_pairing
	setup "$FIRST_PKG" first.apk
	# The watch connected, then drops at step 2, and adb still lists it where
	# it was, refusing: it was paired a moment ago, so the form asks.
	remember_address "$ADDRESS"
	printf "adb-ABC123-x1y2z3\t_adb-tls-connect._tcp\t$ADDRESS\n" > "$STANDIN/mdns"
	cat > "$STANDIN/hook" << EOF
#!/bin/sh
case "\$*" in *" getprop ro.product.model") touch "$STANDIN/dropped" "$STANDIN/connect-fails" ;; esac
exit 0
EOF
	chmod +x "$STANDIN/hook"
	terminal ""
	run_unattended "Tide Basin"
	assert_status 4
	assert_output "Enter the address"
	assert_no_output "refuses this computer"
	assert_output "The watch was not found."
	teardown
}

TESTS=${*:-"whole_sitting interrupted_before_the_name \
	pull_refused not_a_face connect_fails remembered_address_not_found drop_and_new_port drop_asks_for_port \
	drop_in_a_command_substitution hold_not_deleted one_package_for_every_face one_face \
	input_ends_at_step_4 remembered_address already_connected remembered_port_changed \
	remembered_and_lookup_fail input_ends_at_the_name named_at_step_3_and_again \
	two_packages_listed two_packages_at_step_4 send_fails \
	unattended_one_face unattended_name_with_ampersand unattended_no_face \
	unattended_two_faces unattended_no_address unattended_watch_not_found \
	unattended_port_changed unattended_drop_finds_the_new_port \
	unattended_drop_with_no_answer unattended_drop_before_the_listing \
	unattended_name_makes_no_slug unattended_usage \
	unattended_address_moved unattended_found_with_nothing_remembered \
	unattended_found_after_a_quiet_listing unattended_another_device_is_let_go \
	unattended_made_findable_while_it_looks \
	unattended_the_watch_is_tried_first unattended_asks_at_the_terminal \
	unattended_stopped_at_the_terminal found_with_nothing_remembered \
	unattended_found_on_the_old_host unattended_a_device_with_no_serial_is_not_the_watch \
	unattended_a_device_adb_connected_is_left_connected unattended_another_device_is_never_kept \
	unattended_a_given_address_is_taken_at_its_word unattended_never_found_stopped_at_the_terminal \
	unattended_a_drop_asks_once unattended_a_lapsed_pairing unattended_a_lapsed_pairing_elsewhere \
	unattended_a_stranger_refusing_is_no_lapsed_pairing a_lapsed_pairing \
	drop_at_step_4_then_found_again unattended_an_unauthorized_device_is_let_go \
	unattended_the_terminal_ends unattended_a_drop_answered_at_the_terminal \
	unattended_an_unreachable_listing_is_no_lapsed_pairing unattended_a_stranger_at_the_old_address \
	unattended_a_drop_is_no_lapsed_pairing"}
for t in $TESTS; do
	echo "test_$t"
	"test_$t"
done

if [ "$FAILED" -ne 0 ]; then
	echo "FAILED"
	exit 1
fi
echo "All the sitting script's tests pass."
