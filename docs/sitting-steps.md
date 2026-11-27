# The sitting: copying a face's code off the watch

A sitting copies a face's code off the watch: the Watch Face Push package
Pujie sent it, which holds the face's WFF XML and resources. It copies code
only. A face's pictures are drawn in the browser from the code it keeps, so
nothing is photographed off the watch. The script copies the face that is on
the watch, so a face is copied while it is there.

Everything here runs on your own computer beside the watch (the side
computer, Oreb) and at the watch, by your hand, as the steps below
describe. A session on Babbie holds no key to the side computer and does
not log into it; it builds the kit and receives the archive (see
[What a session does](#what-a-session-does)).

The kit lives on Oreb in the XDG layout:

- `~/.local/share/face-code/` holds the kit, unpacked: `tools/` and `docs/`;
- `~/.local/state/face-code/sittings/` holds each sitting's folder and
  archive, with `~/.local/state/face-code` at mode 700;
- `~/.local/state/face-code/watch-address` keeps the watch's
  wireless-debugging address from the last sitting, so that a sitting does
  not ask for it again;
- `~/.local/bin/seal` runs the sitting script on that folder.

Each step says what it does and how it is undone. The steps are numbered as
the sitting script and face-code's design number them. A sitting takes a few
minutes. Steps A and B are done once, before the first sitting.

## Before the first sitting

**A. Try the copy route to Babbie with a test file.**
On the side computer:

```sh
printf 'face-code transfer test\n' > face-code-test.txt
ssh babbie 'mkdir -p ~/face-code/incoming'
scp face-code-test.txt babbie:face-code/incoming/
```

Tell the liaison it is sent; the build confirms it arrived.
*Undo:* `rm face-code-test.txt`, and the build deletes its copy on Babbie.
If `scp` cannot reach Babbie, put the test file wherever you can reach from
both and tell the liaison where.

**B. Install the sitting kit on the side computer.**
The kit, `face-code-sitting-kit.tar`, holds the sitting script, its tests
and these steps. The build leaves it on Babbie, and it is fetched into a
temporary file. On the side computer:

```sh
kit=$(mktemp)
scp babbie:face-code/outgoing/face-code-sitting-kit.tar "$kit"
sha256sum "$kit"
# on macOS: shasum -a 256 "$kit"
```

The SHA-256 should match the one the build gives. If it does not,
`rm "$kit"` and tell the liaison. If it does:

```sh
mkdir -p ~/.local/share/face-code
tar -xf "$kit" -C ~/.local/share/face-code && rm "$kit"
mkdir -p ~/.local/state/face-code/sittings
chmod 700 ~/.local/state/face-code
mkdir -p ~/.local/bin
printf '%s\n' '#!/bin/sh' 'exec sh "$HOME/.local/share/face-code/tools/sitting.sh" "$HOME/.local/state/face-code/sittings"' > ~/.local/bin/seal
chmod +x ~/.local/bin/seal
sh ~/.local/share/face-code/tools/test/test-sitting.sh
```

The last line should read `All the sitting script's tests pass.` The tests
run against a stand-in for the watch; nothing touches the watch.
`~/.local/bin` should be on your `PATH`, so that `seal` runs by name.

**A new kit** is installed the same way, over the old one: fetch it to a
temporary file, check its SHA-256, unpack it into `~/.local/share/face-code`
and delete the file, then run the tests. The sittings folder and `seal` stay
as they are.

*Undo:* step 7 removes the installation.

## At the sitting

### 1. Prepare

**1a. Install `adb` on the side computer.**

- macOS (Homebrew): `brew install --cask android-platform-tools`.
- Linux: your distribution's package (`android-tools` or
  `android-sdk-platform-tools`), or Google's platform-tools zip from its own
  site.

Check: `adb version` answers, and `unzip -v` is present.
*Undo:* step 7.

**1b. Turn on the watch's developer options and debugging.**
On the watch: Settings → System → About → Versions, tap **Build number** seven
times until it says you are a developer. Then Settings → Developer options:
turn on **ADB debugging** and **Wireless debugging**. Keep the watch's Wi-Fi
on, on the same network as the side computer, for the whole sitting (Settings
→ Connectivity → Wi-Fi). Wear OS turns Wi-Fi off while Bluetooth carries the
phone, so if it is set to switch on and off by itself, set it to on.
*Undo:* step 7.

**1c. Pair the side computer with the watch, once per computer.**
On the watch: Developer options → Wireless debugging → **Pair new device**. It
shows a pairing code and an address with a port. On the side computer:

```sh
adb pair <the address and port the pairing screen shows>
```

Enter the code. When the watch asks whether to allow debugging, answer
**Allow**, not "Always allow on this network".
*Undo:* step 7.

### 2 to 5. The sitting script

**Run the sitting script.**

```sh
seal
```

It runs `~/.local/share/face-code/tools/sitting.sh` on
`~/.local/state/face-code/sittings`.

It connects at the address remembered from the last sitting. If that fails,
as it does when Wireless debugging has restarted and its port has changed,
it looks the new port up on the watch's own address. Only when both fail
does it ask for the address Wireless debugging shows (its main screen, not
the pairing screen). The first sitting asks for it, and each sitting keeps
the address that connected. When the watch drops its connection during the
sitting, the script reconnects the same way and goes on. Then:

- step 2: it reads the watch's model, build, screen, time zone, 12/24-hour
  setting, locale and configuration;
- step 2: it lists the Watch Face Push packages on the watch and asks which
  one holds the face on the watch;
- step 3: it copies that face's package, checks it, and asks for its name as
  the Wheel names it, then says that the face is copied. The script takes
  every face it copies to be a Wheel working, so it does not ask whether
  this one is;
- step 4: it asks whether there is another face to copy, and copies further
  faces, one at a time. The face of step 3 is already copied, so step 4
  never asks for its name again. It copies the face that is on the watch,
  so enter a face's name, as the Wheel names it, while that face is on the
  watch. Pujie keeps every face in one package, so the script
  knows a new face by its package's content: if the copy matches a face
  already copied, it says that the face on the watch is still that one, and
  asks again. Enter **done** when no face is left;
- step 5: after **done**, it disconnects from the watch.

If the script says **The route failed**, the first face could not be copied
and nothing on the watch has changed; tell the liaison what it said.
*Undo:* nothing is left on the watch. The script only reads from it and
copies packages off it.

### 6. Send

**Copy the sitting's archive to Babbie.** The script printed its path and
SHA-256. On the side computer:

```sh
scp ~/.local/state/face-code/sittings/sitting-<stamp>.tar babbie:face-code/incoming/
```

Tell the liaison it is sent, with the SHA-256 the script printed.
*Undo:* once the build confirms it arrived whole, the side computer's copy
may go:
`rm -r ~/.local/state/face-code/sittings/sitting-<stamp> ~/.local/state/face-code/sittings/sitting-<stamp>.tar`.

### 7. Undo, each at your choice

- Wireless debugging off, ADB debugging off, developer options off (watch:
  Settings → Developer options).
- The pairing forgotten at the watch (Wireless debugging → paired devices →
  forget).
- Wi-Fi back to your own setting, if step 1b changed it.
- `adb` removed from the side computer (`brew uninstall --cask
  android-platform-tools`, or your distribution's removal), and adb's key
  deleted: `rm ~/.android/adbkey ~/.android/adbkey.pub`. Deleting the key
  ends the pairing with every device that computer had paired with, so the
  next sitting pairs again (step 1c).
- The remembered address: `rm ~/.local/state/face-code/watch-address`. The
  next sitting asks for it again.
- The installation: `rm -rf ~/.local/share/face-code ~/.local/bin/seal`.
  The sittings go with `rm -rf ~/.local/state/face-code`, once the build has
  confirmed that every archive in it arrived whole.

## Copying one face

A sitting that copies one face is the steps above with step 4 ended at
once:

1. On the watch, turn on Wireless debugging (step 1b). Oreb keeps `adb` and
   its key between sittings, so steps 1a and 1c are skipped.
2. On Oreb, run `seal`. It connects at the remembered address, and asks for
   the address only if it cannot find the watch.
3. At step 3, choose the listed face and give its name as the Wheel names
   it.
4. At step 4's first question, whether there is another face to copy,
   answer **done**. The script disconnects and
   packs the sitting.
5. Send the archive to Babbie, and tell the liaison its SHA-256 (step 6).

Step 7's undoing is at your choice. Wireless debugging cannot be turned on
from afar, so a sitting needs a hand at the watch.

**In one line.** The script reads its answers from its input, so steps 2
to 6 of a one-face sitting can be one line, pasted on Oreb once Wireless
debugging is on. It answers `1`, the face's name, and `done`; then, only
if the watch listed exactly one Watch Face Push package, it sends the
newest archive and prints its SHA-256, for the liaison:

```sh
printf '1\n%s\ndone\n' 'Cupel' | seal && a=$(ls -t ~/.local/state/face-code/sittings/sitting-*.tar | head -n 1) && { grep -q ' slots: 1 Watch Face Push' "${a%.tar}/log.txt" || { echo 'The watch listed more than one package: nothing is sent. Tell the liaison.'; false; }; } && scp "$a" babbie:face-code/incoming/ && { sha256sum "$a" 2>/dev/null || shasum -a 256 "$a"; }
```

with the day's face in place of `Cupel`. Pujie keeps its faces in one
package, so the answer `1` is the face on the watch. Where the watch lists
more than one, `1` may name another face, which would be kept under the
day's name; so the line then sends nothing and says so, and the sitting is
run again by hand. Where the script cannot find the watch, it asks for the
address and takes `1` as one: it fails to connect, changes nothing on the
watch, and the line stops before anything is sent.

## What a session does

Your hand runs the sitting's computer side on Oreb, and a session on Babbie
does the rest:

| Who | What |
|---|---|
| you, at the watch | turn on Wireless debugging (step 1b) |
| you, on Oreb | run `seal` and answer its questions |
| you | send the archive to Babbie and tell the liaison its SHA-256 (step 6) |
| the session, on Babbie | match the archive's SHA-256 and run the checks on it |
| the session, on Babbie | pack a new kit, which you install as step B does |

Step 7's undoing on the watch stays at your choice. A session could run the
computer side only with a narrow key: one that runs a single program and
gives no shell. None exists; a later change designs it.
