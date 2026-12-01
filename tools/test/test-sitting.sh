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
	assert_no_file "$T/hold"
	assert_sent
	teardown
}

test_interrupted_before_the_name() {
	TEST=interrupted_before_the_name
	setup "$PERSONAL_PKG" personal.apk
	mkfifo "$T/answers"
	# The pull schedules a TERM a moment later, while the script waits for the
	# operator to name the face; nothing names it in the sitting folder.
	cat > "$STANDIN/hook" << EOF
#!/bin/sh
case "\$*" in *" pull "*) ( "$REAL_SLEEP" 1; kill -TERM \$(cat "$T/pid") ) > /dev/null 2>&1 & ;; esac
exit 0
EOF
	chmod +x "$STANDIN/hook"
	(printf '%s\n' "$ADDRESS" 1; "$REAL_SLEEP" 4) > "$T/answers" &
	PATH="$T/bin:$PATH" "$SHELL_UNDER_TEST" "$ROOT/tools/sitting.sh" "$OUTD" < "$T/answers" > "$T/output.txt" 2>&1 &
	echo $! > "$T/pid"
	wait $!
	STATUS=$?
	assert_status 130
	assert_nowhere "$PERSONAL_PKG" "$OUTD"
	assert_no_file "$T/hold"
	assert_calls '^adb disconnect'
	assert_log "interrupted"
	assert_not_sent
	wait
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
	run_sitting s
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
	echo 2 > "$STANDIN/drop-at"
	echo 10.0.0.5:40123 > "$STANDIN/new-address"
	printf 'adb-ABC123\t_adb-tls-connect._tcp\t10.0.0.5:40123\n' > "$STANDIN/mdns"
	run_sitting $WHEEL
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
	assert_output "Enter the address the watch shows under Wireless debugging (for example 192.168.1.20:41234), or s to stop"
	assert_calls '^adb connect 10.0.0.5:40200$'
	teardown
}

test_drop_in_a_command_substitution() {
	TEST=drop_in_a_command_substitution
	setup "$FIRST_PKG" first.apk
	# The second pm path, read inside a command substitution, drops the
	# connection; every later call uses the new port.
	echo 2 > "$STANDIN/drop-at-path"
	echo 10.0.0.5:40321 > "$STANDIN/new-address"
	printf 'adb-ABC123\t_adb-tls-connect._tcp\t10.0.0.5:40321\n' > "$STANDIN/mdns"
	run_sitting $WHEEL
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
# the end of its input, stopping it with TERM if it is still running after
# 20 seconds; sets STATUS.
run_until_input_ends() {
	printf '%s\n' "$@" > "$T/answers"
	PATH="$T/bin:$PATH" "$SHELL_UNDER_TEST" "$ROOT/tools/sitting.sh" "$OUTD" < "$T/answers" > "$T/output.txt" 2>&1 &
	pid=$!
	( "$REAL_SLEEP" 20; kill -TERM "$pid" ) > /dev/null 2>&1 &
	watchdog=$!
	wait "$pid"
	STATUS=$?
	kill "$watchdog" 2> /dev/null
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
	printf 'adb-ABC123\t_adb-tls-connect._tcp\t10.0.0.5:40555\n' > "$STANDIN/mdns"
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
	assert_output "Enter the address the watch shows under Wireless debugging (for example 192.168.1.20:41234), or s to stop"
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

# assert_writes_the_address: the one line that writes a changed address, to
# the remembered address's own file.
assert_writes_the_address() {
	assert_output "printf '%s\\n' '<the address and port Wireless debugging shows on its main screen>' > '$XDG_STATE_HOME/face-code/watch-address'"
}

assert_says_where_wireless_debugging_is() {
	assert_output "Settings → Developer options → Wireless debugging"
	assert_output "Settings → System → About → Versions"
	assert_output "same network as this computer"
	assert_writes_the_address
	assert_no_step_pointed_at
}

assert_says_how_to_pair_and_write() {
	assert_output "Wireless debugging → Pair new device"
	assert_output "adb pair <the address and port the pairing screen shows>"
	assert_output "mkdir -p '$XDG_STATE_HOME/face-code' && chmod 700 '$XDG_STATE_HOME/face-code'"
	assert_writes_the_address
	assert_no_step_pointed_at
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
# opening line, so that the stop is the first outcome on the screen.
assert_stop_first() {
	said=$(grep -v '^$' "$T/output.txt" | sed -n 2p)
	[ "$said" = "$1" ] || fail "the first outcome printed is: $said"
}

test_unattended_no_address() {
	TEST=unattended_no_address
	setup "$FIRST_PKG" first.apk
	run_unattended "Tide Basin"
	assert_status 4
	assert_no_stdout
	assert_nothing_kept
	assert_stop_first "No address of the watch is remembered."
	assert_says_how_to_pair_and_write
	assert_no_file "$STANDIN/calls.log"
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
	assert_says_where_wireless_debugging_is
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
	printf 'adb-ABC123\t_adb-tls-connect._tcp\t10.0.0.5:40555\n' > "$STANDIN/mdns"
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
	printf 'adb-ABC123\t_adb-tls-connect._tcp\t10.0.0.5:40321\n' > "$STANDIN/mdns"
	run_unattended "Tide Basin"
	assert_status 0
	assert_two_lines
	assert_calls '^adb connect 10.0.0.5:40321$'
	after=$(sed -n '/^adb connect 10.0.0.5:40321$/,$p' "$STANDIN/calls.log" | grep -c '37001')
	[ "$after" -eq 0 ] || fail "$after calls used the old port after the reconnection"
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
	assert_says_where_wireless_debugging_is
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
	unattended_name_makes_no_slug unattended_usage"}
for t in $TESTS; do
	echo "test_$t"
	"test_$t"
done

if [ "$FAILED" -ne 0 ]; then
	echo "FAILED"
	exit 1
fi
echo "All the sitting script's tests pass."
