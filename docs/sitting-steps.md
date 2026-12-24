# The sealing: copying a face's code off the watch

A sealing copies a face's code off the watch and sends it to Babbie
(the maintainer's main computer): the
Watch Face Push package Pujie sent the watch, which holds the face's WFF
XML and resources. It copies code only. A face's pictures are drawn in the
browser from the code it keeps, so nothing is photographed off the watch.
It copies the face that is on the watch, so a face is sealed while it is
there. The sitting script, these steps, and the kit keep the act's older
name, the sitting: `tools/sitting.sh`, `sitting-steps.md`,
`face-code-sitting-kit.tar`, and the folder `sitting-<stamp>` in each
archive.

Everything here runs on your own computer beside the watch (the side
computer, called Oreb in the maintainer's setup) and at the watch, by your hand, as the steps below
describe. A sealing takes a few minutes, and Wireless debugging cannot be
turned on from afar, so it needs a hand at the watch. `seal` calls Babbie
with a key that runs one program there and nothing else. A session on
Babbie holds no key to Oreb and does not log into it (see
[What a session does](#what-a-session-does)).

The kit lives on Oreb in the XDG layout:

- `~/.local/share/face-code/` holds the kit, unpacked: `tools/` and `docs/`;
- `~/.local/state/face-code/sittings/` holds each sealing's folder and
  archive, with `~/.local/state/face-code` at mode 700;
- `~/.local/state/face-code/watch-address` and `watch-serial` keep the
  watch's wireless-debugging address when it last connected, and its serial
  number. `seal` writes them, and uses them only as hints;
- `~/.local/bin/seal`, installed by your dotfiles, runs one sealing.

Each step says what it does and how it is undone. Step B is done once,
before the first sealing.

## Before the first sealing

**B. Install the sitting kit on the side computer.**
The kit, `face-code-sitting-kit.tar`, holds the sitting script, its tests,
and these steps. The build leaves it on Babbie, and it is fetched into a
temporary file. On the side computer:

```sh
kit=$(mktemp)
scp babbie:face-code/outgoing/face-code-sitting-kit.tar "$kit"
sha256sum "$kit"
# on macOS: shasum -a 256 "$kit"
```

The SHA-256 should match the one the build gives. If it does not,
`rm "$kit"` and tell the liaison, the agent session that speaks for the
operator. If it does:

```sh
mkdir -p ~/.local/share/face-code
tar -xf "$kit" -C ~/.local/share/face-code && rm "$kit"
mkdir -p ~/.local/state/face-code/sittings
chmod 700 ~/.local/state/face-code
sh ~/.local/share/face-code/tools/test/test-sitting.sh
```

The last line should read `All the sitting script's tests pass.` The tests
run against a stand-in for the watch; nothing touches the watch. `seal`
comes from your dotfiles, not from the kit, and `~/.local/bin` should be
on your `PATH`, so that it runs by name.

**A new kit** is installed the same way, over the old one: fetch it to a
temporary file, check its SHA-256, unpack it into `~/.local/share/face-code`,
and delete the file, then run the tests. The sittings folder and `seal` stay
as they are.

*Undo:* step 7 removes the installation.

## At the sealing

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
on, on the same network as the side computer, for the whole sealing (Settings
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
**Allow**, not "Always allow on this network". Nothing is written down:
the watch's address changes from day to day, its port whenever Wireless
debugging restarts, and `seal` finds it where it is.
*Undo:* step 7.

### 2 to 6. The sealing

With Wireless debugging on at the watch (step 1b) and the face on the
watch, run on Oreb:

```sh
seal
```

Oreb keeps `adb` and its key between sealings, so steps 1a and 1c are not
repeated. The script's own steps 2 to 5 and the
sending, step 6, are all `seal`'s.

`seal` asks nothing more when a face is due and the watch is found, and
does this in order:

- it asks Babbie which face is due. When none is, it asks you for the
  face's name, as the Wheel names it;
- it holds the name to the Wheel's rule for a face's name and prints it:
  `Sealing the face on the watch as: <name>`. If that is not the face on
  the watch, press Ctrl-C; nothing is sent;
- it runs the kit's unattended form, which finds the watch: at the address
  it last connected at, or, where the watch has moved, as `adb` finds a
  paired device on the network, by the Wireless debugging services its mDNS
  lists, taking only the device whose serial number is the watch's. Where
  neither finds it, it says so and goes on looking for about three quarters
  of a minute, so that Wireless debugging turned on then is found. It
  restarts `adb`'s server before each look, which drops any other connection
  `adb` holds on this computer. Only after that does it ask, in the
  terminal, for the address and port Wireless debugging shows on its main
  screen, and takes the address you give as the watch's; pressing Enter
  stops it. It keeps the address and
  serial number once the watch has listed its faces. Then it reads the
  watch's model, build, screen, time zone, 12/24-hour setting, locale, and
  configuration; copies the face's package only if the watch lists exactly
  one Watch Face Push package, and checks that it is a face; then
  disconnects;
- it sends the archive to Babbie;
- it compares the archive's SHA-256 on Oreb with the one Babbie took, and
  says whether the sealing arrived whole:
  `The sealing of <name> arrived whole on Babbie.`

Several faces are sealed by one run of `seal` for each, with each face on
the watch in turn. Babbie names one due face at a time.

*Undo:* nothing is left on the watch, which `seal` only reads from. Each
sealing's folder and archive stay in `~/.local/state/face-code/sittings`;
once the sealing has arrived whole they may go:
`rm -r ~/.local/state/face-code/sittings/sitting-<stamp> ~/.local/state/face-code/sittings/sitting-<stamp>.tar`.

**When `seal` stops**, it says why, and nothing is sent. Where the watch
was not found, or refuses this computer, the kit prints the next step in
one line, last, above `seal`'s own line, so that nothing beyond the terminal
is needed. In those stops the kit packs nothing and prints no sum, so the
stop is all it says:

- *the kit refused its arguments*: the kit installed has no unattended
  form. Install the new kit (step B), then seal again.
- *the watch was not found*: neither the search nor the address typed
  found it, or Enter was pressed at the question. The kit says to turn
  Wireless debugging on, which is step 1b, and, where no sealing on this
  computer has found the watch, how to pair with it, which is step 1c. Do
  what it says, and seal again.
- *the watch is on the network, but it refuses this computer*: the watch's
  own Wireless debugging service is listed, and it refuses the connection,
  as it does once its pairing with this computer has lapsed after some
  days unused. The kit asks for no address, and prints how to pair again,
  which is step 1c. Pair again, and seal again. `seal`'s own last line
  still says the watch was not found.
- *the watch does not list exactly one face*: more or fewer than one Watch
  Face Push package is on the watch, and nothing was copied. Tell the
  liaison.
- *Babbie did not answer*: Oreb did not reach Babbie, and nothing was
  copied. Seal again later, and tell the liaison if it goes on.
- *the due name on Babbie is out of form*, or *the name is not a face's
  name*: the name Babbie gave, or the one you typed, breaks the rule.
  Tell the liaison, or type the name again as the Wheel names it.
- *Babbie did not take the archive*, or *the sums differ*: the sealing did
  not arrive whole. The archive is kept on Oreb; tell the liaison.
- *the sitting kit stopped*, after **The route failed**: the face could not
  be copied, and nothing on the watch has changed. Tell the liaison what
  it said.
- *the sitting kit's answer is not its two lines*, *the archive could not
  be opened*, or *ssh could not be run*: something on Oreb is amiss, and
  nothing was sent. Tell the liaison what it said.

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
  next sealing pairs again (step 1c).
- The remembered address and serial number:
  `rm ~/.local/state/face-code/watch-address ~/.local/state/face-code/watch-serial`.
  The next sealing finds the watch without them, or asks for its address.
- The installation: `rm -rf ~/.local/share/face-code`. `seal` is your
  dotfiles', and goes with them. The sealings go with
  `rm -rf ~/.local/state/face-code`, once every archive in it has arrived
  whole.

## What a session does

Your hand runs the sealing on Oreb and at the watch, and a session on
Babbie does the rest:

| Who | What |
|---|---|
| the session, on Babbie | name the face that is due, before you seal |
| you, at the watch | turn on Wireless debugging (step 1b) and put the face on the watch |
| you, on Oreb | run `seal` |
| the session, on Babbie | take the archive, check that the face is the working named, and keep it |
| the session, on Babbie | pack a new kit, which you install as step B does |

Step 7's undoing stays at your choice.
