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

Tell the liaison it is sent; the build confirms it arrived. Each sitting
sends its archive by this route.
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

### 2 to 6. The sitting script

**Run the sitting script.**

```sh
seal
```

It runs `~/.local/share/face-code/tools/sitting.sh` on
`~/.local/state/face-code/sittings`, and asks its questions at the keyboard:
answer each one there.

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
- step 5: after **done**, it disconnects from the watch;
- step 6: it packs the sitting into an archive, prints the archive's
  SHA-256, and sends it to Babbie's `~/face-code/incoming/`, unless the
  watch listed more than one Watch Face Push package.

If the script says **The route failed**, the first face could not be copied
and nothing on the watch has changed; tell the liaison what it said.
*Undo:* nothing is left on the watch. The script only reads from it and
copies packages off it.

### 6. Send

**The script does step 6 itself.** It sends the sitting's archive to
Babbie's `~/face-code/incoming/` and prints the archive's SHA-256. When it
says the archive is sent, tell the liaison so, with that SHA-256.

It sends nothing in three cases, and says so:

- the watch listed more than one Watch Face Push package, at any time the
  script looked: a face chosen from the list may then be kept under
  another's name, so tell the liaison;
- the sitting stopped on a failure, such as **The route failed**;
- Babbie could not be reached. Copy the archive by hand, from the path the
  script printed, then tell the liaison:

```sh
scp ~/.local/state/face-code/sittings/sitting-<stamp>.tar babbie:face-code/incoming/
```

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
2. On Oreb, run `seal`, and answer its questions at the keyboard. It
   connects at the remembered address, and asks for the address only if it
   cannot find the watch.
3. At step 3, choose the listed face and give its name as the Wheel names
   it.
4. At step 4's first question, whether there is another face to copy,
   answer **done**. The script disconnects, packs the sitting, sends the
   archive to Babbie, and prints its SHA-256.
5. Tell the liaison the archive is sent, with its SHA-256 (step 6).

Step 7's undoing is at your choice. Wireless debugging cannot be turned on
from afar, so a sitting needs a hand at the watch.

The day's sitting is `seal` alone, answered at the keyboard. Its answers
are not piped in: Wireless debugging takes a new port each time it starts,
so the script may have to ask for the address, and answers given ahead
would be read as addresses.

## What a session does

Your hand runs the sitting's computer side on Oreb, and a session on Babbie
does the rest:

| Who | What |
|---|---|
| you, at the watch | turn on Wireless debugging (step 1b) |
| you, on Oreb | run `seal` and answer its questions |
| you | tell the liaison the archive is sent, with the SHA-256 `seal` prints (step 6) |
| the session, on Babbie | match the archive's SHA-256 and run the checks on it |
| the session, on Babbie | pack a new kit, which you install as step B does |

Step 7's undoing on the watch stays at your choice. A session could run the
computer side only with a narrow key: one that runs a single program and
gives no shell. None exists; a later change designs it.
