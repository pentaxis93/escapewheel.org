# face-code: a watch face's code, from the watch to the browser

escapewheel.org keeps each of the Wheel's watch faces as its own Watch Face
Format (WFF) code, and draws the live face from that code in the browser. A
face is designed in Pujie's app and sent to the watch, where it runs as a
Watch Face Push package. This page explains three things:

- how a face's package is copied off the watch at a sitting;
- what the repository keeps of it;
- how the browser draws it.

A face's pictures are drawn from its kept code, not photographed off the
watch: drawing works every time, while the watch's wireless link is flaky.
This page also gives the proof of that drawing against the watch, on face
#0, Salt & Void.

## The route

A sitting copies a face's code off the watch, and copies code only. The
sitting script runs on the operator's side computer, Oreb, and only reads
from the watch: it sends it no input and leaves nothing on it. It copies the
face that is on the watch, so a face is copied while it is there. The
operator runs the script on Oreb; a session on Babbie holds no key to it.
The commands and the undo for each step are in
[sitting-steps.md](sitting-steps.md).

| Step | What happens | Who |
|---|---|---|
| 1 | adb is installed, Wireless debugging is turned on at the watch, and the side computer is paired with the watch once | the operator's hand |
| 2 | the script connects at the remembered address, identifies the watch, lists its Watch Face Push packages and asks which holds the face on the watch | the script, with the operator's answer |
| 3 | the script copies the face on the watch, checks it, and asks for its name as the Wheel names it | the script, with the operator's answer |
| 4 | the script copies each further face named to it, taking the face that is on the watch, until `done` | the script, with the operator's answers |
| 5 | the script disconnects from the watch | the script |
| 6 | the sitting's archive is sent to Babbie, and its SHA-256 checked on both sides | `seal` |
| 7 | debugging and the tools are undone, at the operator's choice | the operator's hand |

On Oreb the operator runs `seal`, their own command, which runs the
script's unattended form. `seal` asks Babbie which face is due and passes
its name to the script, which then asks nothing: it copies the face only
when the watch lists exactly one Watch Face Push package. `seal` sends the
archive to Babbie and checks that it arrived whole, so steps 2 to 6 need no
answer. That act is called the sealing, and the script and its files keep
the older word.

Wireless debugging cannot be turned on from afar, so step 1 needs a hand at
the watch. That is what any fully automatic copy would have to overcome.
The script keeps the watch's address between sittings and asks for it only
when the address and an mDNS lookup both fail. When the watch drops its
connection mid-sitting, as wireless debugging does when its port moves, the
script finds the new port the same way and goes on. The script takes every
face it copies to be a Wheel working, so it asks only for each face's name.
Pujie keeps every face it sends in one package, so the script tells one
face from another by its package's hash.

On Babbie, nothing of a sitting is kept until it is clear of personal
data. A check reads the log, the package's signing certificates, and every
XML file and string of the face.

## The kept face

`faces/<face>/` holds four things:

- `package.apk`: the package exactly as copied.
- `face/`: the tree unpacked from it:
  - `watchface.xml`: the WFF XML the watch uses;
  - `assets/<type>[-<qualifier>]/`: every resource file, one directory per
    configuration;
  - `xml/`: the package's binary XML, decoded;
  - `res/values*/strings.xml`: the string resources;
  - `resources.json`: the map the proof page reads.
- `manifest.toml`: holds four kinds of record:
  - the package;
  - the watch it was copied from;
  - the operator's fields (name, number, kind of copy, configuration, sample
    data and licence);
  - a hash of every file, and every resource with the configuration the
    watch would use.
- `evidence/`: for #0, the named differences of its comparison with the
  watch and the operator's verdict. The rest of what the comparison produced
  stays with the sitting, outside the repository.

`face-unpack check faces/<face>` makes the tree again from `package.apk` and
compares it byte for byte. `face-unpack unpack` refuses a package whose face
is one already kept under another name: two faces are one when their XML is
the same once each image's name is replaced by its content, so a re-send is
known as the face it re-sends. Faces are numbered from zero in the Wheel's
own order:

| # | Face | Copy |
|---|---|---|
| 0 | `faces/salt-and-void/`, with its evidence | re-send |
| 1 | `faces/panthera/` | original |
| 2 | `faces/datum-zero/` | re-send |
| 3 | `faces/tide-basin/` | re-send |
| 4 | `faces/meniscus/` | original |
| 5 | `faces/nadir/` | original |
| 6 | `faces/cupel/` | original |
| 7 | `faces/athanor/` | original |
| 8 | `faces/thermal/` | original |

The manifest's `copy` field names the kind of copy. Pujie builds a face's
package from the face's design each time it sends the face to a watch. An
original is the package the watch already held, and a re-send is one Pujie
built anew for the copy.

Panthera is the one face that reads data from the watch: its battery, heart
rate and steps, drawn as three arcs. Its manifest's sample data gives the
values the browser draws, read once from the watch's own drawing of
Panthera: battery 94%, heart rate 116, and 1,650 steps of a 10,000 goal.
The face draws only the steps' share of the goal, so the goal itself is a
chosen value. The operator holds these readings not to be sensitive.

## The renderer

The browser draws a kept face with [wff_web](https://github.com/PatrickAuld/wff_web)
at `1c3729334c64ef44476de00b2c793a0ba5df8cfb`, kept in `vendor/wff_web/`.
There are no departures from it: no kept patch.

[`proof/index.html`](../proof/index.html) is the page that draws a face. It
has three modes:

- the live mode, the face moving on the browser's clock, with a switch into
  always-on;
- a fixed mode, for one instant;
- a driver mode, through which `tools/frames/render.mjs` draws frames for the
  measures.

To draw Salt & Void, serve the repository's root over HTTP and open
`proof/index.html?tree=../faces/salt-and-void/face&w=426&h=426`.
`node tools/frames/test-proof.mjs` checks the page against three of wff_web's
own fixtures.

## Salt & Void

The watch's captures, the browser's frames, the measures and a side-by-side
clip stay with the sitting, outside the repository;
[`faces/salt-and-void/evidence/`](../faces/salt-and-void/evidence/) holds the
named differences and the verdict. The captures are two interactive stills and a dense run of 47 stills, about a second
apart, taken through a move into always-on and back. There is no recording.
`face-measure` draws the browser's frame at each still's fitted instant and
compares the two, in CIELAB, with a tolerance of ΔE 5.

- **The watch:** a Pixel Watch 5, build CP3A.260905.002 (Android 17), with a
  426 × 426 screen. The copy is a re-send.
- **M1, still difference:** the share of the round screen beyond ΔE 5.
  - Awake: 0.5% to 0.7%, median 0.6%, over eleven stills.
  - Awake under Wear OS's screenshot badge: 2.7% (eleven stills).
  - Always-on: 0.2% to 3.0%, median 2.4%, over 27 stills.
- **M2, geometry:**
  - Awake, every fitted instant lies inside its still's bracket, a median
    75 ms before its midpoint, with a mean ΔE of 0.36 to 0.39 left after the
    fit.
  - Always-on, 25 of the 27 stills fit at their bracket's edge. The
    always-on look has no second hand, so its instant is fixed only to the
    minute.
- **M3, timing:** the face has no Animation, and its motion follows the
  clock alone. With no recording, start latency and drift are not
  measured.
- **M4, colour:** the cyan `#7df9ff` reads flat on four of its elements, at
  ΔE 0.00 to 0.69 between browser and watch. The face's other palette points
  never read flat, since glow and antialiasing blend them.
- **M5, always-on:** M1 and M2 as above. Most of the difference is the
  minute hand: the watch redraws always-on once a minute, while the browser
  draws the exact instant.
- **M6, transition:** the moves into and out of always-on are quicker than
  the stills can time. The move out of always-on is complete within a
  second. No still catches the move into always-on, since the watch dims
  first on its own timeout. The browser keeps wff_web's own transition.
- **Accepted differences:** every difference in
  [differences.md](../faces/salt-and-void/evidence/differences.md),
  including the always-on minute hand. The screenshot badge, the bottom pill
  and the watch's own dimming belong to the capture, not the face.
- **The operator's verdict:** Salt & Void's drawing
  matches the watch, as it is. A face's identity is its code; when the code
  is the same, small differences in how it is drawn do not matter, and a
  drawing must be good on every surface without being identical across them.
  The verdict is in
  [verdict.md](../faces/salt-and-void/evidence/verdict.md).

## Open edges

- **Salt & Void's always-on evidence is the dense run's stills.** The
  evidence holds no photograph of the always-on screen: the operator's eye
  is the reference there.
- **The watch dims by itself.** It dims on its own timeout, which the
  captures' events do not record. So `face-measure` reads each still's look
  from the still and keeps the events' look beside it.
- **One Watch Face Push package holds every face.** Pujie keeps every face
  it sends in a single package. A face is therefore told apart by its
  package's content, not its name.
- **A re-send may differ from its original.** Pujie builds a face's package
  anew each time it sends it, so a re-send may differ in small ways. Each
  build also gives the face's images new names: a re-send of Panthera
  matches the original in every image and every element, and differs only
  in those names.
- **Each face that draws text carries its font.** Datum Zero carries Roboto,
  Meniscus carries Montserrat, Nadir carries DM Mono, Cupel carries
  Cormorant Garamond, Athanor carries Cinzel, and Thermal carries Jost; the
  gap check finds no font that a kept face names without carrying it. Babbie has no system
  fonts installed, so a face that named one would draw no text there.
- **The licences are clear.** Roboto is under the Apache License 2.0, and
  Montserrat, DM Mono, Cormorant Garamond, Cinzel, and Jost are under the
  SIL Open Font License 1.1; each allows its font to be published with the
  face. Pujie's terms leave users all rights to what they make, so a face
  the operator made in Pujie's app is their own and clear to publish.
