# face-code: a watch face's code, from the watch to the browser

escapewheel.org keeps each of the Wheel's watch faces as its own Watch Face
Format (WFF) code, and draws the live face from that code in the browser. A
face is designed in Pujie's app and sent to the watch, where it runs as a
Watch Face Push package. This page explains three things:

- how a face's package is copied off the watch at a sealing;
- what the repository keeps of it;
- how the browser draws it.

A face's pictures are drawn from its kept code, not photographed off the
watch: drawing works every time, while the watch's wireless link is flaky.
This page also gives the proof of that drawing against the watch, on face
#1, Salt & Void.

## The route

A sealing copies a face's code off the watch, and copies code only. The
operator runs `seal`, their own command, on Oreb, the maintainer's side
computer that reaches the watch. The command runs the sitting script's
unattended form. The script and its files keep the act's older word,
sitting. The script only reads from the watch. It sends it no input and
leaves nothing on it. It copies the face that is on the watch, so a face
is sealed while it is there. `seal` calls Babbie, the maintainer's main
computer, and a session on Babbie holds no key to Oreb. The commands
and the undo for each step are in
[sitting-steps.md](sitting-steps.md).

| Step | What happens | Who |
|---|---|---|
| 1 | adb is installed, Wireless debugging is turned on at the watch, and the side computer is paired with the watch once | the operator's hand |
| 2 | `seal` asks Babbie which face is due; the script finds the watch, identifies it, and lists its Watch Face Push packages | `seal` and the script |
| 3 | the script copies the face on the watch, only when exactly one package is listed, checks it, and names it with the due name | the script |
| 5 | the script disconnects from the watch | the script |
| 6 | `seal` sends the archive to Babbie and checks that it arrived whole | `seal` |
| 7 | debugging and the tools are undone, at the operator's choice | the operator's hand |

Step 4, which copies further faces at one sitting, belongs to the script's
interactive form, which asks for each answer; a sealing copies one face,
and several faces are sealed by one run of `seal` each.

Wireless debugging cannot be turned on from afar, so step 1 needs a hand at
the watch. That is what any fully automatic copy would have to overcome. The
watch's address moves often: its port whenever Wireless debugging restarts,
and its address on the network from day to day. The script keeps the address
that last connected, and the watch's serial number, as hints. When the
address fails, the script finds the watch as adb finds a paired device, by
the Wireless debugging services adb's mDNS lists, wherever the watch has
moved, and takes only the device whose serial is the watch's. Where the
watch's own service is listed and refuses the connection, its pairing with
the side computer has lapsed, and the script says to pair again. While the
search finds nothing, the script tells the operator to turn Wireless
debugging on if it is off, and looks again for about three quarters of a
minute, restarting adb's server before each look: a server started before
the side computer's network was up never lists a service, and one that has
missed the watch asks the network again only after minutes. Only after that
does it ask for the address. It keeps the address and serial once the watch
has listed its faces, and finds the watch the same way when it drops its
connection mid-sealing. The script takes every face it copies to be a Wheel
working, under the name it is given.

On Babbie, nothing of a sitting is kept until it is clear of personal
data. A check reads the log, the package's signing certificates, and every
XML file and string of the face. Of the data a face reads, it flags a
complication's data, unread counts, and notifications, beside every
complication slot. The body's signals, the weather, the wrist's motion,
and the watch's sensors it holds not personal, by the operator's decision
of 2026-12-20, so it raises no flag for a face that reads them
([ADR 0046](adr/0046-a-face-evokes-and-never-asks-the-wearer-to-act.md)).
The face's other gates stand as they are: a source in no family of the
Installation page, as `SENSOR_*` is today, waits for its word, and a text
in a font the face carries that shows such a reading, or the moon's phase,
is refused by the served-font check.

## The kept face

`faces/<face>/` holds three things:

- `face/`: the tree unpacked from the package copied off the watch:
  - `watchface.xml`: the WFF XML the watch uses;
  - `assets/<type>[-<qualifier>]/`: every resource file, one directory per
    configuration;
  - `xml/`: the package's binary XML, decoded;
  - `res/values*/strings.xml`: the string resources;
  - `resources.json`: the map the proof page reads.
- `manifest.toml`: holds four kinds of record:
  - the package: its name and version, its SHA-256, and what the
    Installation page states of it, the API level it requires, its Watch
    Face Format version, and its signer;
  - the watch it was copied from;
  - the operator's fields (name, Thread number, kind of copy, configuration,
    sample data and license);
  - a hash of every file, and every resource with the configuration the
    watch would use.
- `evidence/`: for `faces/salt-and-void/`, the named differences of its
  comparison with the watch and the operator's verdict. The rest of what the
  comparison produced stays with the sitting, outside the repository.

The package itself is not kept. Pujie's app built it and Pujie signed it,
so it is not the Wheel's to publish, and on 2026-12-20 the operator decided
that the repository and the site keep none
([ADR 0043](adr/0043-the-faces-packages-are-not-published.md)). The packages
kept before then are in the history, at the commits before that change. Its
SHA-256 in the manifest stands for it: the package that hash names is the
one the tree was unpacked from. `face-unpack unpack` keeps no face whose
package holds anything but a face, declares code or a permission, or bears
another signer than Pujie, since the Installation page says so of every
package.

`face-unpack check faces/<face>` compares the tree with the hash its
manifest records of each file, and names anything else in the folder, a
package above all, as extra. Given the package as well,
`face-unpack check faces/<face> <package.apk>` makes the tree and manifest
again from it and compares them byte for byte, which proves the manifest's
SHA-256 and the tree together; the entry routine runs it with the package
from the sitting, and a face kept before 2026-12-20 can be proven with its
package from the history. `face-unpack unpack` refuses a package whose face
is one already kept under another name: two faces are one when their XML is
the same once each image's name is replaced by its content, so a re-send is
known as the face it re-sends.

Each face is one casting, and the table gives its number on the Thread
([ADR 0034](adr/0034-the-map-and-the-thread-are-separate.md)). A face kept
since the Map and the Thread were parted records that number in its manifest,
as `thread` under `[person]`. The manifests of the faces kept before then stay
as they were written. Each records there, as `number`, the number its station
had on the Map of that time. Unison, which has no station, has the number of
the station it was cast at. No station is to be looked up by it now:

| Thread | Face | `number` | Copy |
|---|---|---|---|
| #1 | `faces/salt-and-void/`, with its evidence | 0 | re-send |
| #2 | `faces/panthera/` | 1 | original |
| #3 | `faces/datum-zero/` | 2 | re-send |
| #4 | `faces/tide-basin/` | 3 | re-send |
| #5 | `faces/meniscus/` | 4 | original |
| #6 | `faces/nadir/` | 5 | original |
| #7 | `faces/cupel/` | 6 | original |
| #8 | `faces/athanor/` | 7 | original |
| #9 | `faces/thermal/` | 8 | original |
| #10 | `faces/unison/` | 9 | original |
| #11 | `faces/diaphane/` | 10 | original |
| #12 | `faces/perfusion/` | 9 | original |
| #13 | `faces/isobar/` | 0 | original |
| #14 | `faces/marrow/` | 1 | original |
| #15 | `faces/calx/` | 2 | original |
| #16 | `faces/diastole/` | 3 | original |
| #17 | `faces/lamina/` | 4 | original |
| #18 | `faces/efflux/` | 5 | original |
| #19 | `faces/interval/` | 6 | original |
| #20 | `faces/tincture/` | 7 | original |
| #21 | `faces/tryst/` | 7 | original |
| #22 | `faces/camber/` | 8 | original |
| #23 | `faces/sinew/` | 9 | original |
| #24 | `faces/azimuth/` | 0 | original |
| #25 | `faces/quick/` | 1 | original |
| #26 | `faces/gossamer/` | 3 | original |
| #28 | `faces/cradle/` | 5 | original |
| #29 | `faces/tact/` | 8 | original |

The manifest's `copy` field names the kind of copy. Pujie builds a face's
package from the face's design each time it sends the face to a watch. An
original is the package the watch already held, and a re-send is one Pujie
built anew for the copy.

Ten faces read data from the watch. Panthera reads its battery, heart
rate, and steps, drawn as three arcs. Marrow, Quick, Diastole, Tryst, and Gossamer read
heart rate alone. On Gossamer, it sets the opacity of the blush where
the two dials meet. Lamina and Camber read steps alone. Camber varies the
opacity of a halo around the balance jewel with the step count. Sinew's two
subdials read heart rate and steps. Tincture reads its battery alone,
which sets the size and opacity of a disc at its core. Panthera's manifest
gives the browser its sample values, read once from the watch's drawing of
Panthera: battery 94%, heart rate 116, and 1,650 steps of a 10,000 goal.
The face draws only the steps' share of the goal, so the goal itself is a
chosen value. The operator holds these readings not to be sensitive.

## The renderer

The browser draws a kept face with [wff_web](https://github.com/PatrickAuld/wff_web)
at `1c3729334c64ef44476de00b2c793a0ba5df8cfb`, kept in `vendor/wff_web/`.
A [kept patch](../vendor/wff_web/patches/0001-keep-active-scale-for-ambient-variants.md)
restores the default active scale when an ambient variant sets it and
the group leaves the active value implicit. It brings in the attribute
defaults that upstream added after the pin. A
[second kept patch](../vendor/wff_web/patches/0002-compute-the-moon-phase-from-the-date.md)
computes the moon's phase from the date, by the days since the true new
moon, for the format's three moon sources, which the pinned renderer drew
at 0.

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
own fixtures and one of this repository's, `proof/test/moon-phase/`, for
the moon.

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
- **M4, color:** the cyan `#7df9ff` reads flat on four of its elements, at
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
  Cormorant Garamond, Athanor carries Cinzel, Thermal and Azimuth carry Jost,
  Unison carries DM Serif Display and Albert Sans, Diaphane carries
  Manrope, Isobar carries IBM Plex Sans, Diastole carries Fraunces
  and Spectral, Lamina carries Outfit, Tryst carries Bodoni Moda for
  its upper date readout, and Camber carries Barlow Semi Condensed Bold
  for its hour numeral. Quick carries Sora Bold for the current hour. Gossamer carries
  Cormorant Infant SemiBold for the day and date. Cradle carries Fraunces
  for its time and date.
  Efflux, Interval, and Tincture carry their numerals as images in both
  modes. Sinew carries its gauge labels as images. The gap check finds
  no font that a kept face names without carrying it. Babbie has no
  system fonts installed, so a face that named one would draw no text there.
- **The licenses are clear.** Roboto is under the Apache License 2.0, and
  Montserrat, DM Mono, Cormorant Garamond, Cinzel, Jost, DM Serif Display,
  Albert Sans, Manrope, IBM Plex Sans, Fraunces, Spectral, Outfit,
  Bodoni Moda, Barlow Semi Condensed Bold, Sora Bold, and
  Cormorant Infant SemiBold are under the
  SIL Open Font License 1.1, which allows them to be published with the
  face. Pujie's terms leave users all rights to what they make, so a face
  the operator made in Pujie's app is their own and clear to publish.
