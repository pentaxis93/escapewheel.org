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

The operator's [sealing steps](sitting-steps.md) take the Watch Face Push
package from the watch and deliver it to Babbie. The
[entry hand](new-entry.md#3-the-faces-code-the-sealing) prepares the seal
and verifies the archive on receipt. The sitting script reads the watch
and takes its current package. It uses mDNS and the watch's serial number
to find the same watch when its wireless debugging address moves or the
connection drops.

On Babbie, nothing of a sitting is kept until it is clear of personal
data. `face-unpack` keeps six lines of the log, which tell the watch's
model, build, screen, 12/24-hour setting, locale, and configuration, and
refuses a log that names another face and a certificate that names anyone
but Pujie. `face-check face` reads every XML file and string of the face. Of
the data a face reads, it flags a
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
  - `assets/<type>/`: every resource file, one directory for each type;
  - `xml/`: the package's binary XML, decoded;
  - `res/values/strings.xml`: the string resources;
  - `resources.json`: the map the proof page reads.
- `manifest.toml`: holds four kinds of record:
  - the package: its name and version, its SHA-256, and what the
    Installation page states of it, the API level it requires, its Watch
    Face Format version, and its signer;
  - the watch it was copied from;
  - the operator's fields (name, Thread number, kind of copy, configuration,
    sample data and license);
  - a hash of every file, and every resource with its file or its value.
- `evidence/`: for `faces/salt-and-void/`, the named differences of its
  comparison with the watch and the operator's verdict. The rest of what the
  comparison produced stays with the sitting, outside the repository.

The package itself is not kept. Pujie's app built it and Pujie signed it,
so it is not the Wheel's to publish, and on 2026-12-20 the operator decided
that the repository and the site keep none
([ADR 0043](adr/0043-the-faces-packages-are-not-published.md)). The packages
kept before then are in the history, at the commits before that change. Its
SHA-256 in the manifest stands for it: the package that hash names is the
one the tree was unpacked from. Pujie writes each resource once, for every
watch alike, and the unpacker refuses a package that gives one for some
watches alone. `face-unpack unpack` keeps no face whose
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

An entry's `thread` gives its face's casting number. The manifest's
`[person]` records `thread` for a new face. Earlier manifests retain
`number`, the station number when the face was kept. Use the current
Map for station numbers.
[ADR 0034](adr/0034-the-map-and-the-thread-are-separate.md)

The manifest's `copy` field names the kind of copy. Pujie builds a face's
package from the face's design each time it sends the face to a watch. An
original is the package the watch already held, and a re-send is one Pujie
built anew for the copy.

The [Installation page](site.md#the-installation-page) takes each face's
data sources from its kept XML. Panthera's manifest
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
- a driver mode, through which `tools/frames/render.mjs` draws frames.

To draw Salt & Void, serve the repository's root over HTTP and open
`proof/index.html?tree=../faces/salt-and-void/face&w=426&h=426`.
`node tools/frames/test-proof.mjs` checks the page against three of wff_web's
own fixtures and one of this repository's, `proof/test/moon-phase/`, for
the moon.

## Salt & Void

Salt & Void is the comparison with the watch.
[Differences](../faces/salt-and-void/evidence/differences.md) gives the
comparisons and their limits, and the
[verdict](../faces/salt-and-void/evidence/verdict.md) gives the operator's
judgment of the drawing. The captures and browser frames stay with the
sitting. The program that measured the one against the other, `face-measure`,
served this comparison alone and is in the history, at the commits before
January 2027.

## Open edges

- **Salt & Void's always-on evidence is the dense run's stills.** The
  evidence holds no photograph of the always-on screen: the operator's eye
  is the reference there.
- **The watch dims by itself.** It dims on its own timeout, which the
  captures' events do not record. So each still's look was read from the
  still, and the events' look kept beside it.
- **One Watch Face Push package holds every face.** Pujie keeps every face
  it sends in a single package. A face is therefore told apart by its
  package's content, not its name.
- **A re-send may differ from its original.** Pujie builds a face's package
  anew each time it sends it, so a re-send may differ in small ways. Each
  build also gives the face's images new names: a re-send of Panthera
  matches the original in every image and every element, and differs only
  in those names.
- **Each face that draws text carries its font.** `face-check gap` refuses
  a face that lacks a font it names, unless the system supplies it. Test any text that names a system font in
  the browser, since Babbie relies on the face's carried fonts.
  The manifest's `licence_fonts` and `licence_pujie` record the intake
  checks. The [repository's licenses](../README.md#license) give the font
  license texts and the terms on which the Wheel publishes its faces.
