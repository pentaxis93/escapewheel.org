# How a song gives a film its timing

Date: 2026-12-31
Slug: film-sigils
Home: escapewheel.org
Status: Draft derived in-city from the film-sigils brief of December 31 on gpt-6.3-astra. Revised on December 31 after two reviews by gemini-4-neon-high and the liaison’s four corrections. Approved by the liaison on 2026-12-31 at a541cb9fb07c46d329797e9c232bcf9ebf6d19da

Read escapewheel.org at `df5754ad`, the neighboring palate-and-atlases
design at `c4e87e75` with the liaison’s December 31 corrections,
WeForge Method at `4f7d2b70`, and the release readers at `d9e7c646`
and `90699f3c`. Read the circle and deployment records privately.
Claims about repositories and tools that the sources did not establish
are marked **[unverified]**.

## Intent

The first people to use this are the makers of Banishing. A single wish
gives them a mark. Each makes something from it in a separate context.
The film maker has one more need. To put a change of light on a beat or
hold a view across a silence, the maker needs to know when these things
happen. Giving the maker the song would bring along someone else’s
images and words.

Give each finished song one map. The maker can then build the place in
Bloodshot without hearing the recording. The same map will serve another
medium. The act that started the makers checks their work and puts the
recording under the finished picture through the keeper.

For listeners, this makes one full-length film the song’s video on
YouTube. The existing job can put up a still within minutes of the entry
going live. That mistake can outlive its correction. So the smallest
useful first delivery includes the hold on that job. Publishing can
follow separately. The map reader and the keeper’s new operations
remain in use for each casting. They let the craft change how a song
is measured or a picture rendered without changing the handoff.

This assumes a casting can stay open across a wait for a maker. The
master is the clock, the MP3 identifies the song on the site, and the
entry can go live while the film awaits release. Making the film and
permission to publish it are separate acts.

## Decided and proposed

### Decided by the operator before this session

Dates are in 2026. The December 30 and 31 decisions come through the
project’s account and the liaison’s corrections.

- December 2 and 5, [ADR 0011](../../adr/0011-a-song-s-audio-is-kept-outside-the-repository-and-named-by-its-bytes.md).
  Keep the master outside Git. One WAV download supplies the master and
  the MP3, so a song spends one download credit.
- December 5 and 6, [ADR 0023](../../adr/0023-a-song-goes-up-on-youtube-by-a-job-that-reads-the-live-site.md).
  YouTube brings listeners to a live entry. The entry stays free of
  YouTube’s scripts, cookies, and ads. Keep the release package with
  the work and disclose AI use. The December 30 amendment protects
  against a second public upload after an uncertain result.
- December 6, the center’s rule for one sigil. Each maker works from
  the same root in a context of its own to keep one rendering from
  supplying another. December 23, [ADR 0047](../../adr/0047-a-song-may-answer-a-closed-face-as-a-working-of-its-own.md).
  An answering song stands on its own so a finished working stays closed.
- December 28. Write kept programs in Rust. This carries the existing
  [machinery rule](../../adr/0002-machinery-built-for-escapewheel-org-is-written-in-rust.md)
  into the map writer. The film itself is written in Blood.
- December 30, 09:20 UTC. Give the same wish another form and publish
  songs on YouTube as full-length films. At 09:38 the operator kept
  cost and timing estimates out of the skill. No reason was recorded.
  At 10:37 they specified the map because the film has time to fill
  as a face has a circle. At 16:38 they chose to try Bloodshot for
  this work. A change of tool remains theirs.
- December 31, 09:44 UTC. Banishing’s first new casting includes
  the film. The approval named no separate reason.
- December 31, 10:50 UTC. Keep the choices and reasons for each new
  casting in a common form so a later maker can use them. At 12:15
  and 12:17 the operator put the description of the map on the map
  itself and extended the rule to the other parts. Each can then
  change without leaving a false description in another.
- December 31, 12:13–13:18 UTC. The operator approved the film skill
  and key in stages, including the final removal of a paragraph
  about a smaller film. No separate reason for the cut was recorded.
  Keep both texts word for word. A change needs a new yes through
  the liaison, except that an existing pointer follows its destination
  and the project is told. At 13:15 the operator located the circle’s
  boundary at the making so the whole act takes place within it.
- December 31, 13:26 UTC. For a song with a film, a picture from it
  replaces Suno’s cover. This supersedes decision 3 of ADR 0023 for those
  songs alone. The reason put with the choice was the quality of the
  supplied pictures. Other songs keep their covers.
- At the same time the operator allowed timing Bloodshot’s own sample
  to learn where the maker can work. They alone run the measurement on
  Mani after liaison review. No other test film, rental, or use of Mani
  has that permission. The first public film needs their word through
  the liaison because the account and public action are theirs.

### Decided by the operator in this session

None.

### Proposed by this design

Let the song’s finisher keep the map alongside the song’s notes. Give
the film maker a fresh context on Babbie. Have the maker return
silent pictures and their source, the keeper add sound, and the
existing job upload the result. Distinguish the film package at
gathering, before any job sees it.

## Design

### The song’s finisher writes one map

For each new kept recording, including an answer or a later cast,
the song’s finisher uses a Rust tool in `tools/song-map` to write
`song-map.md` in the working’s folder. Keep the approved
`key.md` with that tool and include its bytes in the writer. It begins
each map with those exact bytes, then a blank line and one fenced JSON
object. A person reads the key and named lines. A program reads the
object. A skill points to the map. Only the tool owns the format.

In the recording audit of `suno-sigils`, have the song maker give
the parts with their times and letters, then the mood of each in the
atlas’s own names after hearing the selected take. Keep that return
with the take in `song-notes.md`. Ask for the hearing there, once,
before the maker leaves the chat or local build. The project takes
the whole song skill from the merged craft for its chat. The liaison
confirmed on December 31 that the city supplies no separate pack.

The maker writes one fenced JSON object under `## Hearing`. Use
`clip_id`, `heard_ms`, `precision_ms`, and `parts`. Each part gives
`id`, `letter`, `start_ms`, `end_ms`, `precision_ms`, and `mood`.
Times count from zero. Precision gives the uncertainty on either side.
Use null for an unknown letter. Add timed observations under their
map line names where available, with the same millisecond convention.
The Rust reader takes that block directly, checks the mood names
against the current atlas, and expresses the hearing’s milliseconds
as decimal seconds in the map. Missing parts of the return,
including a missing mood for a known part, go back to the
song maker even after the chat ends. An explicit unknown observation
is different from a missing return.

A chat cannot run the keeper. Transfer the selected take at once,
while its address works. Whoever keeps it pairs the clip ID with
the returned WAV and MP3 digests and sizes in the same transfer.
Keep that receipt on the song side. The maker need never receive
a digest in chat. The project transfers the named text files later.
On Babbie the act continues the casting when both returns arrive.
On a local build it has both directly. Match `clip_id` to one receipt,
verify the kept bytes, and require the WAV length to agree with
`heard_ms` within its stated precision. A missing or ambiguous match
waits for reconciliation. A different take needs its own hearing.
The keeper then runs the same writer in either case. The WAV gives
the exact length. No second download or copying arrays through chat.

Write the JSON with indented, named fields in the order below.
A reader opening the file sees the song’s length, parts, voice,
instruments, and moods before the long rows of numbers. Use decimal
seconds for every time, duration, and precision in the map. Mark
these fields with the suffix `_s`. A part
starting one minute and twenty seconds in reads `"start_s": 80.000`
at any sample rate. Each time counts from the start of the recording,
so rounding one observation never shifts the next. Intervals include
their start and exclude their end. People, models, and programs read
the same numbers.

| Field | What the writer puts there |
| --- | --- |
| `version`, `recording` | Version 1, `length_s` from the WAV, the master’s SHA-256, byte count, sample rate, and decoded frame count. The last two preserve the exact length for encoding. |
| `parts` | Ordered spans with stable local IDs and letters for recurring music. Record gaps as unknown. |
| `voice`, `instruments` | Heard spans, with voice count and contour where heard, and instrument names. Overlap is possible. |
| `mood` | The song maker’s choices by part ID, using names from the mood atlas after hearing the kept take. |
| `silences`, `struck_notes` | Quiet spans with the measurement criterion and the times of salient attacks. |
| `beat` | Actual onset times with a separate true, false, or unknown measure-start indication. |
| `swell` | Linear RMS relative to full scale across channels in successive 0.050 s windows, with start times and numeric values. Include the short last window. |

Length is measured. For each other line give the basis (measured,
heard, chosen, or unknown), the method or listener role, and the values.
Where evidence varies, qualify the individual value too. Give rough
boundaries a precision in seconds. Use null for an unknown value and
an empty list only for an observed absence. For a partly known line
identify the unknown stretch or attribute. Missing evidence can never
mean a zero, an exact boundary, a regular pulse, or silence.

Read samples for length and swell. Use local energy rises for attack
candidates and sustained low energy for candidate silences. Record
window, threshold, and minimum span where used. Check candidates
against the hearing. The song maker can use a listener’s timed analysis
for parts, voice, instruments, strokes, and beats. Accept a beat at an
observed time, never fill a grid from tempo. Where a downbeat cannot be
told, keep the beat. When no beats can be established, say so. Where
parts are known, require the maker’s mood for each. A map with honestly
unknown lines can serve the first casting.

Validate ordered times, interval bounds, coverage, references, units,
and finite values. Write a whole replacement only after validation.
Readers accept extra optional measures within a version, and reject
changed units or an unsupported version. Keep the named core lines
required (library record, 1 and 2). The writer projects only allowed
fields, including controlled labels for musical observations. Leave
out filenames, free-form commentary, lyrics, title, and service IDs.

During making, compare the map’s identity with the actual kept WAV
and its record before dispatch, on resume, before joining sound,
and at gathering. A mismatch makes the map stale. Withhold it and
return to the song maker. While replacing the recording, withdraw
the old map until the new one stands. Keep the digest of the map
used with the film source. Until gathering, a changed map sends the
picture back for a fresh check even for the same recording.

### What the sample establishes

On December 31, Babbie ran the standalone Linux x64 Bloodshot 0.1.1
[Celadon sample](https://github.com/anomalyco/bloodshot/blob/v0.1.1/src/examples/flagship/celadon.blood)
in isolation. The silent cup scene has 48 samples per pixel and five
bounces. The run used CPU tracing, software Vulkan, and idle priority
with ten CPUs available on a busy host. The clock started after the
heavy-run lock was acquired and included process startup.

| 1920 × 1080 at 24 fps | Elapsed |
| --- | ---: |
| Frame 22 as a video-matched still | 45.11 s |
| Frames 22 and 23 as a silent MP4, no duplicates | 92.45 s |

At 46.23 seconds per frame, 24 × 180 frames take about **55.5 hours**.
Four minutes would take about 74 hours. This projects two adjacent
frames, including startup every two frames. Load, scene complexity,
and settings will change the cost. It sets no deadline for Banishing.

### Where the maker works

Put the maker on Babbie with the act. The keeper already has the
master there. The maker can inspect single frames as the scene grows.
The demo establishes only the sample path. Compiling original Blood
and inspecting a built scene in isolation remain **[unverified]**.
The circle’s keeper integration in part 2 owns the build on Babbie.
Pin the Rust tool from part 1, the Blood compiler and matching
Bloodshot source, Bubblewrap, the software Vulkan driver, runtime
libraries including GLU and libexif, fonts, and FFmpeg and ffprobe
from `tools/song-release/ffmpeg-pin`. Resolve these before opening
the circle. Prove a clean build and inspection on the authorized
upstream sample. The demo executable alone proves neither.

### Where the whole film is rendered

The last step of part 2 waits for the operator to choose where to
render the full film. The liaison will bring them the comparison
when Mani’s timing arrives. It measures two successive frames in
one process to distinguish startup from the cost of another frame.
The measurement gives no permission to render a working on Mani.

Build only the path the operator chooses. Everything earlier in
part 2, including building the scene and inspecting single pictures
on Babbie, goes ahead independently. The circle stays open through
the final render.

- If they choose Babbie, one uninterrupted run at the measured rate
  could hold the shared lock for days. Render at idle priority in
  bounded ranges, releasing the lock between ranges. Keep numbered
  lossless frames in private temporary storage after checking space.
  Resume only complete frames from the same source, map, tool
  versions, settings, and clock. Encode the ordered sequence once.
  Discard frames after verifying the silent result.
- On that path alone, check that camera motion and simulation agree
  after a restart. Compare decoded pixels before lossy encoding for
  Celadon frames 22 and 23 together and in two separate ranges
  with identical settings. Continuity remains **[unverified]**.
  If ranges fail or the scene requires unrecoverable history,
  bring the cost of a continuous render back through the liaison.
- If they choose Mani, the operator starts the render there. That
  requires private transfer of the checked scene, numeric inputs,
  and silent result with their digests. Mani’s runtime and that
  transfer are **[unverified]**.

### What crosses to the film maker

In `archetypal-invocation` keep the roster, each maker’s moment, and
its own skill together under the one-sigil rule. Use the sentence
about the map specified in item 10 of the film-sigils epic. Take it from the
liaison’s source at implementation. Refer back to
that roster from the build, opening, and workflow index. Follow the
existing order for settling the mark and checking the lyric before the
cast. As soon as the finished song has a current map, the act can
start the film maker even if the face is still being worked on.

Give `film-renderer` a fresh context. Pass only the locked wish and
root material needed to work its mark, the mark, and the checked map
as working inputs. Keep file names neutral. No inherited conversation,
folder listing, other draft, working record, recording, or song notes.
The maker reworks the mark and returns any difference to the act
before choosing. A correction reaches every affected maker.

The project’s chat opening calls for two separate runs for face
and song, or a stop before making anything.
The liaison checked the instructions on December 31. Their operation
in an ordinary chat remains **[unverified]**.

Register the role for both circle harnesses. The act supplies exact
paths under the craft root and for this casting. Use the existing
separation between makers. Antigravity uses the role’s file tools
and named connections with command execution off. In Codex the role
reads named files with `cat` or `sed -n` and edits with `apply_patch`.
It leaves the other connections it inherits unused. These are rules
for the maker. Neither harness promises a filesystem jail per role.

The act asks the keeper to make the map and later to join sound.
Give the maker only the build, inspection, and measurement operations
for its own work. Run the compiler and Bloodshot inside Bubblewrap
with a disposable home, no network, the pinned tools and runtime,
the film source, generated numbers, and a fresh output directory.
Keep the checkout, store, keys, and sign-ins outside. Reject links
out of the inputs or results. Pass silent output by local reference.
Never run a command from a film in the keeper’s own environment.

Install `craft/skills/film-sigils/SKILL.md` byte for byte. Move
`craft/film-sigils/references/film_atlas.md` to
`references/film_atlas.md` relative to the skill. Give the maker
the center and film skill, then the map before any choice. On
December 31 the liaison chose to put three pointers in the public
`archetypal-invocation` so the skill stays intact and a private
registration is unnecessary to find a page.

In the one-sigil section, where each maker takes up `palate` after
working the mark, point the film maker to `skills/palate/SKILL.md`,
its own links, and the two shared pages
`skills/palate/references/matter-light-color.md` and
`skills/palate/references/space-and-what-moves-it.md`.

When the maker begins to build, the act gives it the absolute
local path to Bloodshot’s own guide. Part 2 makes the guide and
its linked references readable offline on Babbie from the exact
revision pinned for the tool. In [Bloodshot 0.1.1](https://github.com/anomalyco/bloodshot/blob/v0.1.1/skills/bloodshot/SKILL.md)
the guide starts at `skills/bloodshot/SKILL.md`. Use it for how
to build and inspect the chosen place. The choice of place stays
with the maker, palate, and the atlases.

In **A build**, give the film maker a separate notes step before
**Gather**. Only there, when the picture is finished and the maker
writes `film-notes.md`, point to
`skills/palate/references/what-it-is-made-of.md`. Keep this form
out of the opening roster so choosing stays free of it.

The working keeps `film/` with the Blood source, local inputs needed
to rebuild it, the tool and dependency revisions, settings, map digest,
and build invocation. Keep the notes beside that directory. On each build
have the map reader generate a `.blood` source unit with numeric
constants for the rate, length, beat times, and swell times and
values. Carry the map’s seconds through unchanged. Represent
unknowns separately from numbers. Compile the unit with the scene.
This needs no file access from a running scene and leaves
no second set of timings to edit. The compiler’s support for this
unit is **[unverified]**.

The maker returns its rule and rows with each thing’s measure, unit,
precision, and visible moment. The act first computes the expected
values independently under **Checking a rule**. Check them against
the assembled scene at the given times and the actual frames. For
example, read the positions of two objects from the built scene and
confirm both are visible in that frame. Use a scene query or have the
film report the realized transforms, counts, or intervals it used to
draw. Printing the rule’s input numbers proves nothing. An obscured
object cannot carry that row there. Settle differences by **A row that
differs**, repair the picture, and check the affected result again.

### Sound, cover, and gathering

Use the master as the clock from the first sample through the last.
At 1920 × 1080 and 24 constant frames per second, draw exactly
`ceil(24 × sample_frames / sample_rate)` pictures. The last covers
the final sample. No new picture begins at or after the end. The
encoded image can remain for less than one frame beyond it. Keep
the master whole. Add no silence to round the song up.

Encode the silent sequence once as H.264, `yuv420p`, starting at
CRF 18. Copy that video stream into the final fast-start MP4 and
encode the WAV as stereo AAC-LC at 48 kHz, targeting 384 kb/s.
Put the map, film record, and film stream checks in the Rust
library of `tools/song-map` in part 1. The keeper calls its CLI in
part 2. In part 3, `song-release` links the library directly for
film record and stream checks alone. Its package builds only the
release executable.

For a film, require exactly these two streams, both starting at zero,
the stated cadence and frame count, and audio and container lengths
each within 50 ms of the master. Keep the existing still proof in
`tools/song-release/src/frame.rs` with its one-second container
tolerance.

Allow at most 1 GiB per finished MP4 for this first delivery.
At 4 Mbit/s that takes about 36 minutes
of an hour’s service limit before overhead. Check the actual budget
before deployment. An oversized result waits for a new encode.

After the picture and rows check out, the act hands the keeper the
picture, its input identities, and the master reference. The keeper
alone rechecks the recording, joins the audio using FFmpeg, checks
the result, and extracts a JPEG from the maker’s nominated visible
frame. This keeps the sound away from the maker and allows a second
mux without another render. Keep the finished MP4 and the still in
the existing keepers’ store, outside Git, by SHA-256 and length.
Place whole verified files atomically. Keep a recoverable silent
picture there while the join waits. Retire that temporary picture
once the checked result stands. The keeper binds the master to the
result when it muxes. The release job can verify that chain by
digest. Comparing a decoded lossy track with the WAV would add a
second, inexact test of identity. Retain the source for future renders.

The act alone records and commits the gathering. At opening,
declare whether the build includes a film. Banishing does. Preserve
that choice on every return before the song can be gathered.
Keep the existing song, master, cover, and YouTube fields. Skip the
Suno cover fetch for this path, including on repair. Keep the chosen
still as `[song.cover]` at gathering. ADR 0023’s rule against setting
a custom YouTube thumbnail stands. Send the song to the phone at its
existing readiness point. A long render must not delay that send.

For a film casting, keep the face’s validation and the song’s audit
when each arrives. Finish the build and close the circle only once
face, song, and film are made, the rules and rows checked under the
existing rules for each medium, and the film gathered. A stopped
session leaves the outstanding work and the last checked inputs for
resumption. Resume a wait at the failed step without recasting or
spending another credit. Keep placement, numbering, sealing, and the
authority to publish where they belong. Coordinate the completion
condition with wear-out-of-scope. An answer still needs just its song
and now its map. Leave finished castings alone.

### A hold the installed job observes

Record intent in a top-level `[film]` table in `working.toml` at the
start of a film casting. Leave it empty until gathering. Put all
top-level fields, including later additions such as `face`, `tags`,
`thread`, `publish` where applicable, and `entry`, above every table.
Use only plain quoted strings and decimal integers inside `[film]`
so the phone sender can read it. At gathering add the final file’s
`sha256` and `bytes`, its `master_sha256`, and `map_sha256`.
The act checks the source against the map and record at render and
gathering. Keep `map_sha256` as the identity of the map used for
that build. A later correction to the map leaves the gathered film
and its record intact. A replacement master invalidates the film
and leaves the table in place. Leave the site’s song fields unchanged.

For a film casting gather the same YouTube resource under
`release/film.json` only. From the first gathering onward,
`release/youtube.json` belongs exclusively to a song without film.
Check that invariant on every return and before a film song goes live.
An incomplete film package waits. Neither repairing the cover nor
repeating a gathering can create the old filename. An existing
release under another name needs investigation before changing paths.

Keep `tools/take-entry.sh` a standalone shell script with its present
sparse checkout. The host’s login check runs it from a checkout
without compiled tools. In `docs/new-entry.md`, build `song-map`
and run its separate entry check in step 2 after intake and again
in step 9 on the fresh intake immediately before merge. Stop on
failure or changed metadata.

The check reads `working.toml` and inspects only names and modes
for the release paths in the Git tree of that same revision. For
a film require a regular `release/film.json` and no
`release/youtube.json`. Reject inconsistent declarations and an
unreadable tree. The entry hand takes no release blobs, map, source,
or notes. The check needs no account settings.

The installed and older readers both require the old filename.
Without it they stop before framing. A marker alone would be ignored.
A missing-package notice from an older job is an expected wait for
a film. Never remedy it by copying the file. Before relying on this,
prove the installed build against a local stand-in with a valid still,
WAV, and only the film package. Check for earlier pending attempts
before admitting a casting to this path.

### Release the film through the same job

Keep `tools/take-release.sh` unchanged. It takes only `working.toml`
and `release/`. In `working.rs` retain the raw film value until the
MP3 has matched exactly one record. A malformed table must report a film
error for that song. Dropping the document during deserialization
could make another match look unique. Report unreadable metadata
instead of treating an incomplete search as unique.

Require exactly the package for the recorded path. A film package
without a film record, both package names, a missing package, or
an incomplete result waits. Check the package against the live
twin, then the kept master against the song and `master_sha256`.
Check the gathered film’s digest and size against its record and
its streams and duration against the delivery settings and master.
Send the verified file directly. Only an ordinary song needs the
JPEG check and still framer.

Keep the feed identity, channel lookup, ledger lock, pending write
before sending, reconciliation, and notices. A wait for one identified song
leaves the next free to go. If the set of possible matches cannot
be established at all, stop before any new upload. A replacement
after upload never creates a second upload.

Ship film delivery disabled. The liaison records the operator’s
word for the first film against its feed ID and MP4 digest. Only
then put that pair in a separate mode 0600 `film-release.toml`
beside the job’s `config.toml`. A missing, unreadable, invalid, or
wrongly protected file holds films alone. Until the authorized
upload is confirmed, hold every other film. After confirmation
on the channel and in the ledger, the liaison can mark that same
permission fulfilled in the file. Only then apply the standing
live entry rule to later films. A grant, publication, or unpark
cannot enable a film. No step here uploads a trial.

### Deployment and rollback

Babbie’s deployment takes `escapewheel-org` from `weforge-infra`,
which overrides the configuration’s standalone pin. On December 31
the deployment pin was `d9e7c646`. Its release code matches
`df5754ad` and the live ledger is version 2. Keep `config.toml`
unchanged. That reader rejects unknown settings and the older
`90699f3c` requires `fill = "black"`.

For a change of build, stop the timer and service and back up the
current ledger privately. Follow the [release guide](../../song-release.md#upgrade-and-rollback-on-babbie).
After the restart deployment, run `song-release prove` on Babbie
with the timer stopped. This is the existing synthetic still proof.
The package’s Rust tests do not run it. Keep this proof within
the operator’s permission for test media. Check the installed
revision and ledger before restoring the timer.

Rollback to the version 2 reader reuses the current ledger directly.
Only a return to the version 1 reader at `90699f3c` needs the guide’s
conversion of a version 2 ledger. Translate the current record,
preserving confirmed IDs and notices and parking pending uploads
for inspection. Never restore an earlier snapshot over later uploads.
Keep both the permission file and the distinct package names through
rollback. Older readers ignore the permission and leave films held.

## Tests

- Compare the imported skill and the key at the top of an emitted map
  byte for byte with the authorized sources at intake. Check the
  atlas move, both local registrations, and every public pointer.
  Walk the choosing and notes steps in order without using a private
  role to find the pages. If the maker misses a page, tell the liaison
  before changing any approved word. Keep the approved copy as the
  only maintained text.
  At the start of building, have the maker open the pinned guide
  and follow its references offline. Check that the guide belongs
  to the tool revision and enters only after choosing.
  Test behavior and file boundaries without freezing the rest of the
  craft’s prose.
- Feed the writer synthetic PCM with known impulses, overlapping
  channels, a rest, and a final partial window. Check length and RMS
  independently. Exercise irregular beats, unknown downbeats, approximate
  voice, absent instruments, repeated parts, heard moods, and bad
  references. Open a long map and find the first part, its mood,
  voice, and instruments before the beat and swell arrays. Check that
  a passage at 80 seconds reads as 80 seconds at both 44.1 and 48 kHz.
  Read the same numeric times with an independent consumer.
  Exercise a previous map, an added optional field, malformed data,
  unsupported units, and a replacement WAV of the same size. Try both
  arrival orders, a wrong clip, conflicting receipts, a duration outside
  its precision, and a part without a mood. Compare generated Blood
  values with the map.
- Walk the build with stand-ins, including a resumed chat handoff,
  the face arriving last, an answering song, a failed keep, and a
  corrected mark. Inspect the actual maker inputs. A title, a lyric,
  another draft, an inherited conversation, or a read of the master
  fails the check. Test compiler and renderer isolation separately.
  Show that a map change during making calls for a fresh check,
  a hidden measure fails, and a wait costs no second download.
- Check frame counts on both sides of a sample boundary at 24 fps.
  Exercise stream, duration, and size limits with stand-ins. Only
  if Babbie is chosen for the full render, compare the two measured
  Celadon frames split and together before casting.
  Make no other test film. Check visible measures, the complete
  picture, cover, and sound on the authorized casting.
- Run `tools/test/test-take-entry.sh` without prebuilt tools. After
  building `song-map` in `bin/check`, test the separate entry check
  with missing and conflicting packages and a late change. Confirm
  that the clone fetches no map or release content.
  Read a growing record with the phone sender and the entry sweep.
- With fake site, channel, and store, run the old reader on the new
  layout and the new reader on both. No film may reach the still
  framer. Exercise missing and double packages, rollback to both readers,
  malformed tables, invalid permissions, bad hashes,
  expired input bindings, the wrong first film, and a following
  ordinary song. Count media sends. Lose the first reply, change the
  feed, then restart. Reconcile the original identity once and send
  nothing again. Check that the ordinary song still uses its cover.
  Use no live grant or upload for a test.

## The records

Amend ADR 0023 and its README entry with the dated cover decision,
its limited supersession, the hold, and delivery from kept bytes.
Keep the older decisions and their reasons. Record the map, maker
boundary, and gathering with their rationale in a new indexed ADR
at implementation. Bring the craft index, workflow map, package
reference, and opening and closing instructions along with their
owners. In `circle-opening` restrict reads of `film-notes.md`,
`film/`, and `song-map.md` to the current working.
Use the current closing line from the release guide in
`youtube-package.md`. Keep recognition of both lines. Explain the
wait, first release, and rollback in `docs/song-release.md`. Correct
its build section to distinguish the service definition from the
`weforge-infra` pin that the deployed service follows.
In `docs/new-entry.md` preserve the field
allowlist and check the package path before publication. Keep the
station page and site schema untouched.

## The parts, in order

Each row lands in one repository. The first two together are sufficient
for the casting. The latter two can follow it.

| Part | Repository | Result and dependency |
| --- | --- | --- |
| 1 | escapewheel.org | Merge after palate-and-atlases reaches `main` so every shared reference resolves. Move the waiting atlas. Supply the Rust library and CLI, film skill, build, gathering, and entry guard. Register the tool in `Cargo.toml`, `tools/build-tool.sh`, `bin/check`, and the README. A bare invocation gives usage and exits 2. Integrate with the atlas paths and prove the installed reader waits. |
| 2 | sigil-workings | After part 1, register both harness roles and the project’s skill link, pin and provision the tools on Babbie, connect the keeper operations, and update `AGENTS.md` and `README.md` outside the operator’s own text. Verify the handoff, waits, and single pictures against the merged craft. Last, after the operator chooses the render host, build and verify the full render only there. |
| 3 | escapewheel.org | Using part 1’s record, extend the release reader, recovery tests, and guide for held and enabled film packages. Keep the ordinary path working. |
| 4 | weforge-infra | After part 3, update the deployment pin and lock together. Leave the standalone configuration pin independent. Check the package and login test, then follow the restart deployment procedure with films held. Run `song-release prove` and verify the installed reader and ledger before restoring the timer. |

## Completion

Banishing needs the operator’s choice of where the full film will
render. The first two parts and the required atlas work must have
landed, including the final render path for that choice. Babbie must
support building and inspecting the scene, the selected circle must
pass the actual files between separated makers, and the installed
job must be shown to hold. The sample timing alone cannot establish
these prerequisites.

Delivery is ready when the deployed reader can send the checked film
once on the existing channel path and leaves it waiting without the
operator’s word. The first live release is a separate authorized act.
Confirm its result by the ledger and channel. Neither the design nor
a test grants that authority.

## The outside review

On December 31, `gemini-4-neon-high` judged `205b4adf` approvable
after revision. It read `df5754ad`, `90699f3c`, `c4e87e75`, a retired
checkout at `10f2608e`, WeForge Method at `4f7d2b70`, and the circle
and deployment sources. I checked the deployment against
`weforge-infra` at `2eecd9a2` and the reader at `d9e7c646`.

1. Split intake by reader. The act checks source and the entry
   hand checks tree names. The liaison’s December 31 correction
   supersedes the first revision’s check of the map at upload.
   A later map edit leaves the gathered film unchanged.
2. Took another route on the links. The liaison kept all three
   pointers in the public center at their moments. Adding the two
   new paths to the approved skill exceeds the pointer exception.
3. Isolated permission and specified both rollbacks. Corrected the
   target of the deployment change because the outer flake overrides
   the standalone pin. The installed reader already uses version 2.
4. Used the existing maker roles and confined the executable tools.
   Assigned provisioning to part 2. On December 31 the liaison
   limited the range proof to a choice of Babbie for the full
   render because only that path needs to yield the shared lock.
5. Removed fractional frame machinery. Specified constant cadence,
   encoding, and bounds for both keeper and uploader.
6. Kept the chosen still at gathering. Removed the unused JPEG
   check from film upload and retained automatic thumbnails.
7. Specified the hearing block, receipt match, missing mood return,
   and generated Blood input.
8. Restored dated decisions and reasons in technical terms, listed
   the additional design choices, and distinguished the later
   timing report from approval of the design.
9. Removed the city pack and its checks. Accounted for table order,
   strict and permissive readers, tool registration, and skill links.
10. Corrected the source for the sentence and brought the current
    package closing into scope.
11. Left waveform comparison and per-role filesystem confinement
    out. The keeper binds the audio and the existing roles separate
    makers. The executable boundary has its own check.

### Second review

On December 31, `gemini-4-neon-high` judged `cb02e54c` approvable
after revision and confirmed all four cuts. It read `df5754ad`,
`d9e7c646`, `90699f3c`, the atlas build at `c4f2b6b7`, WeForge
Method at `4f7d2b70`, the deployment at `539d9d66`, infrastructure
at `2eecd9a2`, and the circle and service records. All six findings
were taken.

1. Kept the sparse intake independent of compiled tools for the
   login check. The entry routine runs the Rust check twice.
2. Required the atlas merge first and separated the choosing and
   notes pointers in the center.
3. Put shared checks in a library with a CLI for the keeper and
   direct linkage for the job. Preserved the still proof’s tolerance.
4. Assigned the deployment correction to the release guide and the
   installed proof to the upgrade while the timer is stopped.
5. Corrected the time of the Banishing decision and recorded the
   alternatives for measurement, reuse, provisioning, and sound.
6. Added the opening’s private file list and both circle guides to
   the work.

## Answered from silence

These are the designer’s choices except where the liaison is named.

- Keep `song-map.md` beside the notes. One JSON object after the
  key keeps them together. A separate data file could lose the key.
  Generate a Blood source unit so the scene needs no parser or
  second editable clock.
- On December 31 the liaison chose decimal seconds and placed parts,
  voice, instruments, and moods ahead of the long numeric rows.
  Sample offsets gave exact positions but required every reader to
  convert them. The master’s frame count and rate still give the
  exact length.
- Join one fenced hearing in the notes to the local receipt by clip
  ID. Milliseconds and a stated precision let the maker report what
  was heard without knowing the sample rate. Return an incomplete
  hearing to its maker to avoid guessing another person’s choices.
- Use linear RMS in 50 ms windows. Decibels would compress the
  range but need a convention for silence. Matching windows to
  video frames would simplify playback at one cadence and tie the
  map to that cadence. Energy changes give candidates for the hearing
  to check. Automatic transcription alone could give unjustified
  precision. Hashing only timings would save rerenders but miss
  changes to mood. Hash the whole map when making the film.
- Continue the casting on Babbie when both returns arrive. Keep
  `film/` for rebuildable source and settings. Reuse the two harness
  roles’ conventions and isolate Bloodshot itself, where code runs.
  Let the keeper pin its own tools. System packages would make
  them available to every session but tie casting to a host upgrade.
- The liaison chose the public center for the shared pointers to
  preserve the approved skill. Keep the notes pointer out of choosing.
- The liaison required the pinned guide offline at the start of
  building. A current online guide could describe a different tool.
- Keep the maker and single pictures on Babbie. The liaison put
  the full render last in part 2 so only the chosen path is built.
  If Babbie is chosen, numbered lossless frames cost space but
  let the render yield the lock without joining compressed segments.
  Compare two frames per process on Mani to distinguish startup
  from the cost of another frame.
- Let the keeper join sound, extract the nominated still, and keep
  the film by digest. Joining sound in Bloodshot could save a pass
  but would bring the recording into the render. Skip the unused
  Suno fetch. Leave thumbnail selection to YouTube under ADR 0023.
  Reuse the 1080p, 24 fps profile for motion.
  A final frame can outlast the master by less than 42 ms.
  This avoids custom track timing. CRF 18 favors detail,
  and a 1 GiB limit bounds storage and transfer. Check the actual
  upload rate before relying on that budget.
- Use `[film]` from the start and `release/film.json` for its package.
  A distinct name holds even on rollback. Check tree names during
  entry intake to keep the clone narrow.
  A separate Rust command preserves standalone intake. Keeping the
  check inside the shell script would spare the entry hand a step
  but make every caller depend on a build.
- On December 31 the liaison ended map checks at gathering. The
  recorded digest identifies the map for a rebuild. A check at
  upload would block an approved film after an edit that changed
  neither its bytes nor the master.
- Share validation in the map library. A second executable in the
  release package would let both callers use the CLI but would
  change the service packaging. Keep separate duration limits so
  a tighter film check leaves the existing still proof intact.
- Keep first permission and confirmation separate from settings in
  `film-release.toml` so old readers still work. Split making from
  delivery and reuse the existing job. Another uploader would need
  its own account path and shared duplicate prevention.

## Non-goals

No station-page film, embed, link to YouTube, new hosting service,
new account, automatic recast, backfill, or revision of a finished
working. No change of film tool. No redesign of the shared atlases.

## Constraints

Keep working material private and public checks self-contained under
[ADR 0025](../../adr/0025-the-craft-is-kept-in-this-repository-and-a-commit-is-checked-by-the-rules-it-holds.md).
Keep permanent machinery in Rust under ADR 0002. Merge craft changes
outside circle hours. Keep the original song release and the song
send available to their existing users.

## Library

How can readers keep using a map as the measured lines evolve without
mistaking a missing value for a measurement? Passages 1 and 2 informed
how a reader treats an unknown or added measure. The record is
`pentaxis93-library: citations/escapewheel.org/2026-12-31-film-sigils-design.md`.
The record lists no corrections.

## For the operator

No decision holds this design. Before the last step of part 2 and
before Banishing, the operator chooses where the full film renders.
The liaison will bring the comparison when Mani’s timing returns.
At the sample’s cost, three minutes on Babbie could keep the circle
open for more than two days. The measurement alone authorizes no
render on Mani.

## Unverified repository claims (for the plan)

- Whether Mani has the necessary graphics driver and runtime libraries,
  and which private transfer can carry a silent picture of this size.
- Whether Babbie can compile and run original Blood source with the
  required inspection operations in isolation, including generation
  and use of the numeric Blood source unit. Only if chosen for the
  full render, whether it can resume with correct scene history.
- Whether the selected chat opening preserves the separate maker
  contexts in practice.

## Mid-session asks

- Asked the liaison how a chat casting transfers the recording and
  written files. The December 31 answer establishes the two arrivals
  described above. The project owns the opening and pack.
- Asked about comparing Mani after measuring Babbie. On December 31
  the liaison confirmed that the comparison already has permission
  and that keeping the maker on Babbie needs no further decision.
  The liaison checked and revised the script, then sent the comparison
  to the operator. Its result is pending.
- Asked the liaison which pointers could go into the approved skill.
  The December 31 answer keeps all three in the public center.

## Left to the plan

Recheck the deployment pin and ledger, craft and circle registrations,
keeper, and package readers. Resolve exact tool and guide revisions
and the upload budget on the live host. Leave the final render step
until the operator’s answer. Size frame storage and ranges only if
they choose Babbie.
Check the service’s one-hour limit and the client’s per-write timeout
against the transfer rate. Keep the first live upload out of the checks.
