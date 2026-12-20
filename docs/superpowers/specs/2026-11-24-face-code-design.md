# face-code: a watch face's native code, copied off the watch and drawn live in a browser

Slug: face-code
Home: escapewheel.org (`rad:z3qzBQqJpzAQnQ1NRfUXxUT7eXNb6`), a Radicle
repository.

Amended on 2026-12-20 by the operator's decision of 17:05Z, [ADR 0043](../../adr/0043-the-faces-packages-are-not-published.md): the kept
face no longer holds `package.apk`. Its manifest records the package's
SHA-256 and the facts the Installation page states of it, and
`face-unpack check` proves the tree against the manifest, or against a
package given to it. Where this design keeps the package, it says what held
until then.

## Purpose

escapewheel.org keeps each of the Wheel's watch faces as its own Watch Face
Format (WFF) code and draws the live face from that code in the browser. No
picture stands in for a face. Keeping a face as code needs two things:
getting a face's code out, and drawing it in a browser as the watch draws
it.

face-code is both. It is a route that copies a face's package off the
watch, a form in which the repository keeps the face, and a proof that the
browser's drawing of that form matches the watch, made on face #0, Salt &
Void. The route is the same for every face. The guide to it,
[docs/face-code.md](../../face-code.md), separates what a script runs from
what needs a hand at the watch.

## What these documents hold

The repository's documents record the Wheel's topology: its arcs, their
passes, the workings and their order, and what each face holds, which is
its form, its code and its prayer. They record nothing of the practice's
ceremony, which is the operator's own. So the tools here are described in
their own terms. A sitting copies a face's code off the watch, and the
sitting script copies the face that is on the watch; that is the script's
precondition, and nothing more is said of it.

## Terms

- **The operator** owns the watch, the faces and the Wheel.
- **The liaison** is the session that speaks for the operator in WeForge's
  city.
- **The Mayor** coordinates the city's work.
- **Babbie** is the city's build host, a remote machine on the operator's
  tailnet. It is never on the Wi-Fi network the watch joins.
- **The side computer** is the operator's own computer, Oreb, beside the
  watch at a sitting.
- **A sitting** is one run of the sitting script against the watch, in
  which faces' code is copied off it.
- **Pujie** is the app in which the operator designs a face, and which
  sends it to the watch.
- **A kept face** is a face in the form [The kept face](#the-kept-face)
  sets.
- **Commons ADR 0014** is weforge-commons'
  `docs/adr/0014-weforge-writes-its-programs-in-rust.md`. It directs that the
  programs WeForge writes are written in Rust, and that a plan which chooses
  otherwise names the record of why beside its Tech Stack.

## The principles the design rests on

- **Each face is kept as its own WFF code and drawn live.** The code is the
  native face, and keeping it as code is far better than a picture. Getting
  the code out is the prerequisite.
- **A face's identity is its code.** A drawing must be good on every
  surface and need not be identical across them: where the code is the
  same, small differences in how it is drawn do not matter.
- **A face's pictures are drawn from its kept code, and a sitting copies
  code only.** Drawing a face from its WFF XML is cheaper than photographing
  it off the watch and works every time, while wireless debugging is flaky.
  Salt & Void's comparison with the watch's captures is the proof of the
  drawing; the other faces are drawn without one.
- **The operator's eye decides whether a drawing matches the watch.** A
  fixed set of measures, taken the same way for any face compared, is the
  evidence beside it. No figures are set as pass marks.
- **Faces are numbered from zero in the Wheel's own order.** Salt & Void is
  #0, the zero point of the Wheel's architecture, and Panthera is #1.
- **escapewheel.org holds the Wheel's workings only.** A personal face
  outside the Wheel never enters the repository or anything sent to Babbie.
- **The sitting script asks only for a face's name.** It takes every face
  it copies to be a Wheel working: the operator names only Wheel workings
  to it. It keeps the watch's wireless-debugging address between sittings,
  and asks for it only when the remembered address and an mDNS lookup both
  fail. Babbie's personal-data check runs on every sitting's folder.
- **The route goes around the app.** Pujie offers no export of a face as a
  file, so the face's package is copied off the watch.
- **Nothing is left changed on the watch or the phone without the
  operator's agreement.**
- **The operator's hand runs a sitting's computer side, at the side
  computer.** No session holds a key to the side computer. The change
  `device-keys` turned the direction around: Oreb runs the sealing and
  calls Babbie, and no session reaches Oreb. The principle's record, in
  order:
  - 24 November 2026, as this design was first written, before the
    repository's fresh root: no route rests on Babbie logging into the
    operator's computers, since that access was to come off them, by the
    operator's decision of 18 November, about 16:29 UTC, given for
    security.
  - 26 November 2026: a session on Babbie runs the sitting over `ssh`, as
    the route with the least friction, by the operator's decision of that
    day that sessions on Babbie log into the operator's own computers. When
    that decision was put to the operator, their decision of 18 November
    was not named to them. Superseded the next day; it no longer holds.
  - 27 November 2026: after the Gazette's report of that day, the operator
    restored their decision of 18 November. Babbie's general key came off
    Oreb that day and off Mani on 30 November.
- **The renderer is wff_web, pinned to one commit and kept in the
  repository.** A small kept patch is allowed where a shortfall changes the
  face, each listed as a departure and prepared as an upstream report. A
  gap no small patch can close goes to the operator before anything is
  built on it.
- **Heart rate, step count and step goal are not sensitive.** The operator
  holds these readings not to be personal data, so a face's sample data may
  carry them.

## What the design builds on

- **Pujie installs faces as WFF packages through Watch Face Push.** Since
  Wear OS 6, Pujie builds each face as a WFF package on the phone and checks
  it with Google's validator. It installs the package on the watch through
  Watch Face Push, Google's API for watch face marketplaces. Pujie's
  JavaScript automation is converted to WFF expressions, so a face's XML
  needs nothing from Pujie to draw.
- **A pushed face is an ordinary package.** Its name has the form
  `<marketplace>.watchfacepush.<name>`. It may contain only
  `AndroidManifest.xml`, `resources.arsc`, `res/**` and `META-INF/**`, and
  its WFF XML is kept as plain text under `res/raw/`. With developer options
  on, it is listed with `pm` and copied with `adb pull`.
- **Pujie keeps every face in one package.** The package's name never
  changes, so the name does not tell one face from another; the package's
  hash does.
- **Pujie builds a face's package anew each time it sends the face.** A
  package built again from the face's design may differ in small ways from
  an earlier one. Each kept face records which kind of copy it is.
- **The watch is a Pixel Watch 5 on Wear OS 7.0, build CP3A.260905.002,**
  with a round screen of 426 × 426 px.
- **Wear OS drops Wi-Fi while Bluetooth carries the phone,** and the
  wireless-debugging port changes each time wireless debugging restarts.
  Wireless debugging cannot be turned on from afar.
- **wff_web** (<https://github.com/PatrickAuld/wff_web>, ISC licence), at
  `1c3729334c64ef44476de00b2c793a0ba5df8cfb`, is a TypeScript library that
  draws WFF v4 and v5 XML on a canvas. It takes the XML as text and a map
  from resource path to file bytes. Its `RenderOptions` give the hooks the
  proof page relies on: `time` (the instant to draw), `elapsedMs` (a
  deterministic animation timeline) and `ambientTransitionDurationMs` (the
  transition window into and out of always-on, 1000 by default). Its own
  README says native parity is not established, which is why the drawing is
  proven here against the watch. No built bundle is committed upstream; it
  is built with `pnpm build`. Its coverage is published only as Markdown
  documents.

## Where each part runs

- **The side computer** runs `adb` (Android platform-tools) and one POSIX
  shell script, the sitting script, because `adb`'s wireless debugging needs
  the computer and the watch on one network. The script uses only `sh`,
  `tar`, `date`, `unzip`, common POSIX utilities and whichever of
  `sha256sum` or `shasum -a 256` is present, so it runs on Linux or macOS.
  The side computer is on the operator's tailnet. The operator runs the
  script there; no session on Babbie holds a key to it.
- **Babbie** does everything else, in this order (see
  [The checks on Babbie](#the-checks-on-babbie)):
  - the personal-data check;
  - the fast gate: the plain XML from an unzip, the gap check, and a first
    drawing on the proof page;
  - once the gate clears, the unpacker;
  - for #0, the measures against the watch's captures.
- **The sitting folder** is what the sitting script writes: the copied
  packages and a log. The script packs it into one archive, which the
  operator's `seal` sends to Babbie over the tailnet, into the sealing's
  exchange, and whose SHA-256 it compares on both sides. Taildrop is not
  used, because receiving files on Babbie needs root there.

### What the sitting script touches on the watch

The script only reads. Its calls are `getprop`, `wm`, `settings get`,
`am get-config`, `pm list packages`, `pm path`, `dumpsys wallpaper` and
`adb pull` of a face's package. It sends the watch no input and leaves
nothing on it, and it makes no call to the watch after it disconnects.

**Nothing that names a face reaches the sitting folder before the operator
has named it.** Raw output that can name a face (the package listing and
`dumpsys` output) is written only to a holding folder outside the sitting
folder (a private temporary directory, `mktemp -d`, mode 700). The log
records only what the script finds in it:

- the count of Watch Face Push packages on the watch;
- the observed Pujie prefix;
- the package name and hash of each face the operator has named.

The holding folder is deleted at the end of step 3, and again after each
face of step 4. An interrupt handler (`trap`) deletes the holding folder
and disconnects `adb` if the script dies part-way.

## The sitting

The numbered steps are in [sitting-steps.md](../../sitting-steps.md), each
with what it does and how it is undone. They follow this order:

1. **Prepare.**
   - `adb` is installed on the side computer.
   - At the watch, developer options, **ADB debugging** and **Wireless
     debugging** are turned on.
   - The watch's Wi-Fi is kept on for the whole sitting.
   - The side computer pairs with the watch by the code the watch shows.
     Both are on the same Wi-Fi. When the watch asks, the answer is
     **Allow**, not "Always allow on this network".
2. **Identify.** The script connects at the remembered address and records:
   - the watch's model, build, screen size and density;
   - its time zone, 12/24-hour setting, locale and configuration, without
     its mobile country and network codes.

   It lists every `*.watchfacepush.*` package and reads `dumpsys wallpaper`,
   both into the holding folder. The operator confirms which package holds
   the face on the watch; their confirmation is the authority.
3. **Copy the face on the watch.** Its package is found (`pm path`), copied
   (`adb pull`) into the holding folder, checked to hold WFF XML and hashed
   (SHA-256). The operator then names the face, as the Wheel names it. Its
   package moves into the sitting folder under that name in kebab case, and
   the log records its name. The script then deletes the holding folder and
   confirms that it is gone.
4. **Further faces, one at a time.** The script copies the face that is on
   the watch, so each further face is named to it while that face is there.
   It copies the package as step 3 does. Pujie keeps every face in one
   package, so the script knows a new face by the package's hash: a copy
   whose hash matches a face already copied at this sitting is not kept,
   and the script asks again. A name already copied at this sitting is not
   copied twice. `done` ends the loop, and a sitting that copies one face
   gives it at once.

   If `adb` drops, the script reconnects and makes the call again. The
   wireless-debugging port may have changed, so the script looks for it
   with `adb mdns services`, and if that finds nothing, asks for the address
   the watch shows. adb's "already connected" counts as a connection, since
   adb's own mDNS may have connected the watch first.
5. **Disconnect.** The script disconnects `adb` and deletes the holding
   folder. Nothing reaches the watch after this.
6. **Send.** The sitting folder is packed, and `seal` sends the archive to
   Babbie and checks that it arrived whole.
7. **Undo, each at the operator's choice:**
   - wireless debugging off;
   - ADB debugging off;
   - developer options off;
   - the pairing forgotten at the watch;
   - Wi-Fi, if a step changed it, back to the operator's own setting;
   - `adb` removed from the side computer, with its key
     (`~/.android/adbkey` and `adbkey.pub`). Removing the key ends the
     pairing with every device that computer had paired with.

A side computer that keeps `adb` and its key pairs once, and then
reconnects by the address the script remembers. That address changes when
the watch changes network or wireless debugging restarts.

### When the sitting fails

- **The watch and side computer cannot connect.** The sitting stops before
  any call reaches the watch, and nothing on the watch has changed.
- **The first face's package cannot be read** (`pm path` or the pull is
  refused, or the package holds no WFF XML). The route through the watch
  fails. The script stops, says that nothing on the watch has changed, and
  the answer goes to the operator.
- **A further face cannot be copied.** The faces already copied are kept,
  and the script asks again or takes `done`.
- **The watch's Wi-Fi drops.** The script reconnects as step 4 says, finding
  the new port, and asks for the address when it cannot.
- **The script's input ends.** A prompt that loops takes the answer that
  leaves its loop, so the sitting ends and packs what it has.

## The checks on Babbie

When the sitting folder arrives, the personal-data check runs first. The
fast gate follows it. Only once the gate clears is a face unpacked and
kept, so nothing is built on a face wff_web cannot draw.

**The personal-data check.** `face-check` covers everything from the folder
that could be committed:

- the log: the watch's network address, port and mDNS service name are
  masked. As a second line behind the sitting script, the check flags any
  `watchfacepush` name in the log other than a kept face's, and nothing goes
  further until the operator hears of it;
- the package and tree: the names in the signing certificates, and any
  text typed into the face (its XML and strings);
- the data sources the face reads whose values are a person's own
  (weather, notifications and the like), apart from heart rate, step count
  and step goal;
- captures, where a face has them, as #0 does: any personal data a
  complication or a data source shows is masked, or the capture is left
  out.

A flag goes to the operator through the liaison by its file and line, never
by its text.

**The fast gate.** It has three parts, in this order:

1. The face's WFF XML is taken from the package by a plain unzip, since it
   is kept as text under `res/raw/`.
2. The gap check runs on that XML.
3. The proof page draws the face for a first look, with its images and
   fonts keyed by a rough map of the unzip.

The gate clears when the gap check finds no gap past a small patch and the
first look draws the face. Otherwise the result goes to the operator.

**The gap check.** It lists every WFF element, attribute and data source
the face's XML uses, and every font it names that the package does not
carry. It sets them against wff_web's coverage at the pinned commit:
`vendor/wff_web/coverage.json`, a machine-readable list made from wff_web's
coverage documents and its source. The source sorts what the documents do
not list, and never clears it. The proof page's probe confirms that
`elapsedMs` drives each Animation the face uses, since the fit (see
[M2](#the-measures)) depends on it.

## The kept face

This is the form the site's design starts from.

Each face lives in `faces/<face>/`, named by the face's own name in kebab
case (`faces/salt-and-void/`). It holds four things.

**`package.apk`** is the package exactly as copied, byte for byte.

**`face/`** is the tree:

- `watchface.xml`, exactly as the package holds it under `res/raw/`. If the
  package holds more than one WFF XML file, chosen by screen shape or size,
  all are kept, and the manifest names the one the watch uses.
- `assets/`, holding each image and font, as a plain file under a path
  that carries its type and configuration qualifier.
- `xml/`, holding the binary XML files under `res/xml/` (such as
  `watch_face_info.xml` and `watch_face_shapes.xml`), decoded to plain XML,
  where the package has them.
- `res/values*/strings.xml`, generated from the resource table, for any
  string resources, in the form wff_web reads.
- `resources.json`, the map the proof page reads: the XML, each chosen
  image and font keyed by its bare name, and the string files.

**`manifest.toml`** records:

- `[face]`: the package name and version code, the WFF version, the XML
  the watch uses and the package's SHA-256;
- `[watch]`: the watch's model, build, screen, 12/24-hour setting, locale
  and configuration. The watch's time zone and the times in the sitting's
  log stay in the log, which is not kept: the manifest records neither, and
  `face-measure` reads the zone from the sitting's own log;
- `[person]`, the fields only a person supplies:
  - the face's name, and its number in the Wheel's order;
  - `copy`, the kind of copy: `original`, or `re-send` for a package Pujie
    built anew for the copy;
  - the face's user configuration, where the face has any;
  - `sample_data`, a value for each device data source the face reads;
  - `ambient_transition_ms`, the measured transition into always-on, or -1;
  - the licence record: each font's licence, what Pujie's terms say about
    publishing a package Pujie built and signed, and whether the licence
    is clear;
- the SHA-256 of every file in the tree;
- every resource, by its type and name, with each configuration's file and
  the one the watch would select.

**`evidence/`** holds, for #0, the named differences of
[the comparison](#the-comparison) and the operator's verdict. The rest of what
the comparison produces stays with the sitting, outside the repository,
since its stills and stamps would date it.

A face is committed after the personal-data check when it is a Wheel
working and its licence record is clear. A Wheel working whose licence is
unclear is kept on Babbie outside the repository, because a repository's
history publishes with it, and the unclear licence goes to the operator
through the liaison.

## The unpacker

`face-unpack` is a small Rust program, as commons ADR 0014 directs. It reads
the package's binary `AndroidManifest.xml`, for the package name, version
and WFF version, and its resource table (`resources.arsc`). It writes the
tree and the manifest's file, map and hash records by these rules:

- **Resources are identified by type, configuration and name.** Each file in
  `assets/` sits under a directory named by its type and qualifier, as
  Android names them (`assets/drawable-nodpi/seal.png`,
  `assets/drawable-round-xhdpi/seal.png`; `assets/drawable/seal.png` for the
  default configuration). Type and name alone would collide, since one
  resource can have a file for each density, shape, night mode and the rest.
- **Every configuration's file is kept.** The map names the one the watch
  would select for its own configuration, as the sitting's log records it.
  Where two configurations rank the same, the manifest marks the choice
  `tied = true` for a person to read.
- **wff_web is fed a map keyed as its README asks**, built from
  `resources.json`. That keying is the proof page's work, not the tree's
  file naming.
- **Binary XML under `res/xml/`** is decoded to plain XML in `xml/`, where
  present.
- **String resources**, which live in the resource table, are written out as
  `strings.xml` files.

It is deterministic: the same package gives the same tree, byte for byte.
`face-unpack check faces/<face>` makes the tree again from the package and
compares, so anyone can prove that a tree is faithful to its package. The
`[person]` table is kept across re-runs, never overwritten.

## The renderer

`vendor/wff_web/` holds the following:

- wff_web's bundle, built with `pnpm build` at one pinned commit;
- its licence;
- a file naming the commit;
- the machine-readable coverage list.

A shortfall is first measured and named. One the operator judges does not
change the face is an accepted difference. One that does is fixed by a
small kept patch under `vendor/wff_web/patches/`, and the same fix is
prepared as an upstream report for the Mayor, so the patch can be dropped
when upstream takes it. Each patch is a departure, listed in the guide.
There is none: wff_web is used as it stands at the pinned commit. Moving to
a new commit is one deliberate change that runs the comparison again.

## The proof page

`proof/` is one static page. It draws a kept face from its tree with the
pinned bundle, on a canvas of exactly the watch's pixel size, inside a round
mask. It loads nothing from outside, so it works under any static server.
It is not used from `file://`, where browsers block its scripts and
fetches.

It has three modes:

- **live**: the browser's clock and time zone, moving continuously, with a
  switch between interactive and always-on and the transition between them
  as the face defines it;
- **fixed instant**: set in the page's address. It takes the time, the time
  zone, the 12/24-hour setting and locale, always-on or not, the face's user
  configuration, its sample data, and the phase of each motion not driven
  by the clock;
- **driver**: `window.faceProof`, through which `tools/frames/render.mjs`
  draws frames for the measures and probes each Animation.

A face's moving elements are of two kinds:

- **Clock-driven motion** (a transform whose value is an expression over
  time sources) is drawn from the instant alone.
- **Event- or loop-driven motion** (an Animation started by an event or
  repeating on its own) has a phase the instant cannot give. The page takes
  that phase as wff_web's `elapsedMs` timeline, and the fit finds it from
  the watch's captures.

It is a proof, not the site's entry page. It shows the face and nothing
else, and the site builds its entries from the same tree and bundle.

**Complications and live data.** A browser has no watch data. Each
complication slot is drawn empty, and each data source the XML reads
(battery, steps and the like), which the gap check lists, is drawn with the
sample data the manifest names. This is a known kind of difference and is
not counted against the drawing.

## The comparison

The comparison proves the drawing on #0, Salt & Void, against the watch's
own captures of it. The other faces are drawn from their kept code without
one.

### The watch's captures

A face's captures are stills of the watch's screen, each with a bracket:
the watch's clock read just before and just after the still, in one call.
The bracket is the window the fit searches (see [M2](#the-measures)). A
clock reading in whole seconds stands for the whole of its second. Beside
the stills are the captures' events, each stamped by the watch's clock: the
keys that move the watch into always-on and back.

`face-measure` reads two kinds of capture:

- **stills**, interactive and always-on, among them a dense run about a
  second apart through a move into always-on and back;
- **a recording**, cut into frames, with its start stamped.

Salt & Void's captures are two interactive stills and a dense run of 47
stills. It has no recording.

### How browser frames are made

Browser frames are drawn by one pinned headless Chromium at a device pixel
ratio of 1, on a canvas of the watch's pixel size, and read back from the
canvas, not taken as screenshots. The browser's version is recorded in the
measures file.

### The measures

There is a fixed set of measures, each taken the same way for any face
compared. The browser draws at the watch's pixel size.

The measures are face-agnostic. They need no detector built for one face,
since faces differ widely in craft, and nothing from outside the repository.
Everything they need of a face comes from its XML:

- **the moving elements:** each element with a Transform or an Animation, and
  each Animation's period where the XML gives one;
- **the palette points:** each colour the XML declares, read within the
  drawn area of the element that declares it.

They fit; they do not detect. A still's two clock readings bracket its
instant, but not the phase of an event- or loop-driven Animation. So for
each still, the measures search for the browser instant within the bracket,
with the phase of the animation timeline, that gives the smallest mean
difference. The fitted drawing is the browser's half of that still.

- **M1, still difference.** Each still gets a difference image against its
  fitted drawing, and a figure for the share of the round screen whose
  colour differs by more than a fixed perceptual tolerance, CIELAB delta-E
  (CIE 1976) 5. The tolerance is a method setting, kept for every face; it
  is not a pass mark.
- **M2, geometry, read from the fit.** For each still: the fitted instant's
  offset from the bracket's midpoint, the fitted phase and the residual
  difference, overall and within each moving element's drawn area. A fit
  that lands at the bracket's edge, or a large residual, is named as a
  difference.
- **M3, timing.** From a recording's frames: one clock offset for the
  recording, from its stamped start, and a phase and period for each
  loop-driven Animation, with the drift of the offset across the recording.
  Without a recording, the timeline's rate and each Animation's period and
  phase are read from the stills' fits.
- **M4, colour.** The colour at each palette point, read as a median from
  the still and its fitted drawing and given in hex. A colour that never
  reads flat is reported as such.
- **M5, always-on.** M1, M2 and M4 on the always-on stills. Where those are
  black or missing, M5 is the operator's eye alone, and the measures say
  so.
- **M6, transition.** The move between interactive and always-on: its
  duration measured from the recording or the dense stills, and its look
  judged by eye against the proof page's live switch.

For the operator's eye beside the figures, the measures also make a
side-by-side clip: the watch on one side and, on the other, the browser's
frames drawn at the fitted instants.

Each difference found is named, with these details:

- its kind: colour, position, timing, glow, font or data;
- its measured size;
- its cause where known: wff_web, the browser or the capture.

The comparison produces the following. The repository keeps the last two;
the rest stays with the sitting:

- the watch's stills, with their stamps and events;
- the browser's fitted frames and the side-by-side clip;
- the difference images;
- a measures file;
- the named differences;
- the operator's verdict.

### The verdict

The evidence goes to the operator through the liaison, and the operator's
eye decides. Where the operator is not satisfied, the drawing is fixed
toward the watch, by a kept patch or by the proof page's settings, and
measured again against the same captures. The verdict, with each difference
the operator accepts, is kept in #0's evidence.

## Testing

- **The sitting script** runs against a stand-in for `adb` that records the
  commands it is given and returns fixed answers. This proves that:
  - every call to the watch is one of the reads above or a package's pull;
  - it finds a changed wireless-debugging port on reconnect, or asks, also
    when the drop comes inside a pull or a command substitution, and takes
    adb's "already connected" as a connection;
  - it stops, saying that nothing on the watch has changed, when the first
    face cannot be copied;
  - a face named twice, or a copy that matches a face already copied, is not
    kept twice;
  - it makes no watch call after step 5;
  - the package listing and `dumpsys` output never enter the sitting folder;
  - a face's package is not kept before the operator names it. The holding
    folder is deleted at the end of step 3, before step 4, and on interrupt,
    with the deletion confirmed. A face interrupted before its name appears
    nowhere in the sitting folder, in any file or byte;
  - the address is remembered between sittings, and asked for only when the
    remembered address and the mDNS lookup both fail.
- **The unpacker** is tested on made-up packages built for the tests. The
  tests cover type-and-name mapping, several configurations of one resource
  kept apart by qualifier, string resources, the binary manifest, binary XML
  under `res/xml/`, determinism and check mode.
- **The proof page** draws three of wff_web's own fixtures at fixed
  instants. The results are compared against canvas read-backs the page
  produced once and a person checked.
- **The measures** are checked on synthetic image pairs and frame runs with
  known differences, offsets and phases, so each measure is shown to find
  what it should and the fit to recover what was set.

Every package in a test, a fixture or an example is made up.

## The guide

`docs/face-code.md` is public text. It covers the following:

- the route step by step, separating what a script runs from what needs a
  hand at the watch;
- the form of a kept face;
- the renderer, its pinned commit and each departure;
- Salt & Void's result, with its measures and accepted differences;
- the edges still open.

## Repository layout

```text
faces/<face>/package.apk
faces/<face>/face/                  the tree (watchface.xml, assets/, xml/, res/, resources.json)
faces/<face>/manifest.toml
faces/<face>/evidence/              differences.md and verdict.md, for #0
tools/sitting.sh                    the side computer's script
tools/test/                         the adb stand-in and the script's tests
tools/check/                        face-check: the personal-data check and the gap check (Rust)
tools/unpack/                       face-unpack (Rust)
tools/measure/                      face-measure (Rust)
tools/frames/                       the frames driver and the proof page's test (Node)
vendor/wff_web/                     bundle, licence, commit, coverage list
proof/                              the proof page
docs/face-code.md                   the guide
docs/sitting-steps.md               the sitting's numbered steps
docs/superpowers/specs/, plans/     this spec and its plan
```

## Not face-code's

- escapewheel.org's site: its look, layout, entries, domain and publishing,
  which are sigil-library's;
- the Escape Wheel's format and any loader for it, which belong to Prayer
  Wheel;
- any automatic copy, which the guide's split between script and hand
  informs;
- the phone as a source of a face's package;
- a general copying tool in a repository of its own.

## Limits

Nothing touches the watch or the phone except by the operator's own hand in
the numbered steps, or by the sitting script within the limits above.
Nothing is filed upstream by face-code: upstream reports are prepared for
the Mayor.

## Risks

- **wff_web is unproven against a watch beyond this comparison.** The gap
  check and kept patches bound this risk for each face, and a gap no small
  patch can close goes to the operator.
- **A re-send may differ from its original.** Pujie builds a package anew
  each time, so the manifest records which kind of copy each face is.
- **A licence may be unclear.** Fonts and Pujie's terms may leave a face
  unpublishable. It stays out of the repository until the operator decides.
- **The simplified choice of configuration may err.** The unpacker's choice
  among a resource's configurations is a simplification of Android's, and
  ties are marked for a person to read.
