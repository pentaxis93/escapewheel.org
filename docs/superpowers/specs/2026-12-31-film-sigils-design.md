# A film for a wish, laid out on the song’s map

Date: 2026-12-31
Slug: film-sigils
Home: escapewheel.org
Status: Draft derived in-city from the film-sigils brief of December 31 on gpt-6.3-astra. Awaiting independent review and approval.

Read escapewheel.org at `df5754ad`, the neighboring palate-and-atlases
design at `c4e87e75` with the later hold on its chat opening,
WeForge Method at `4f7d2b70`, and the release
reader at `90699f3c`. Read the circle and deployment records privately.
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
- December 30. Make a full-length film for YouTube in Bloodshot. The
  tool is the operator’s choice to change. No further reason for that
  tool was given in the brief. The song gives the film its map because
  the film has time to fill as a face has a circle.
- December 31. Banishing includes the film. The circle ends with its
  making complete. The approved film skill and key stand word for word.
  A change needs a new yes through the liaison, except that a pointer
  follows its destination and the project is told. The map explains
  itself so a description elsewhere cannot drift.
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
the film maker a separate workspace on Babbie. Have the maker return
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
with the take in `song-notes.md`, including the heard length, other
observations, and uncertainty. Require it before the maker leaves the
chat or local build. Ask for the hearing there, once. The existing
song skill in the chat pack carries that instruction.

On a computer the keeper can finish the file as soon as the master
and the hearing are both present. A chat has no local tools. Follow
the existing transfer of the selected recording to the keeper at
once, while its address works. Preserve the association between take
and returned master digest on the song side. The project transfers the
maker’s named text files separately. The act on the computer continues
the same casting when the working arrives. It reconciles the take and
digest with the keeper’s receipt and passes the hearing to the same
Rust writer. Do not copy arrays through chat. The first arrival alone
leaves the map outstanding. A different take needs its own hearing.
Use the WAV for exact length and check a material difference from the
reported length before proceeding. No new download.

Use this first format. Keep times as integer sample-frame offsets from
zero, one tick for all channels together. Give the rate in ticks per
second. Intervals include their start and exclude their end. This keeps
the final partial second and avoids cumulative rounding.

| Field | What the writer puts there |
| --- | --- |
| `version`, `recording` | Version 1 and the master’s SHA-256, byte count, sample rate, and decoded frame count. The last two give length exactly. |
| `parts` | Ordered spans with stable local IDs and letters for recurring music. Record gaps as unknown. |
| `voice`, `instruments` | Heard spans, with voice count and contour where heard, and instrument names. Overlap is possible. |
| `swell` | Linear RMS relative to full scale across channels in successive 50 ms windows, with start ticks and numeric values. Include the short last window. |
| `beat` | Actual onset ticks with a separate true, false, or unknown measure-start indication. |
| `struck_notes`, `silences` | Salient attacks as ticks and quiet spans with the measurement criterion. |
| `mood` | The song maker’s choices by part ID, using names from the mood atlas after hearing the kept take. |

Length is measured. For each other line give the basis (measured,
heard, chosen, or unknown), the method or listener role, and the values.
Where evidence varies, qualify the individual value too. Give rough
boundaries a precision in ticks. Use null for an unknown value and
an empty list only for an observed absence. For a partly known line
identify the unknown stretch or attribute. Missing evidence can never
mean a zero, an exact boundary, a regular pulse, or silence.

Read samples for length and swell. Use local energy rises for attack
candidates and sustained low energy for candidate silences. Record
window, threshold, and minimum span where used. Check candidates
against the hearing. The song maker can use a listener’s timed analysis
for parts, voice, instruments, strokes, and beats. Accept a beat at an
observed tick, never fill a grid from tempo. Where a downbeat cannot be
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

At gathering, on resume, before dispatch, and before joining sound,
compare the map’s identity with the actual kept WAV and its record.
On a mismatch report the map as stale to the act, withhold it, and
return to the song maker. If a replacement is underway, withdraw the
old map from the working path until the new one stands. Keep the
digest of the map used with the film source. A changed map also sends
the picture back for a fresh check, even for the same recording.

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
Pin a matching checkout, toolchain, and runtime. Check that the
upstream example builds and record versions for the working. Keep
rendering tests within the measurement permission.

Separate rendering the whole film from making the scene. On Babbie
a continuous run at the sample rate would tie up the shared lock for
days. Run at idle priority in bounded ranges under the heavy lock,
releasing it between ranges. Resume against the same source, inputs,
settings, and frame clock. Check that a range resumes with the same
motion and camera history as a continuous run **[unverified]**.
Do not join ranges that reset the scene. If that check fails, leave
the render outstanding until a continuous run can be scheduled.
The circle stays open while the render waits.

The approved comparison on Mani measures two successive frames in
one process to distinguish startup from the cost of another frame.
It confers no permission to render a working there. A faster result
could justify a separate proposal for the operator to start only the
final render there. That would need a private transfer of the checked
scene, its numeric inputs, and the silent result with their digests.
Mani’s runtime and that transfer are **[unverified]**. No part of
this design requires access to Mani.

### What crosses to the film maker

In `archetypal-invocation` keep the roster, each maker’s moment, and
its own skill together under the one-sigil rule. Use the sentence
about the map specified in item 10 of the brief. Take it from the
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
before choosing. A correction reaches every affected maker. Whether
the chat opening preserves separate contexts for the first two
makers is **[unverified]**. Its approval belongs to palate-and-atlases.

Register the maker for both computer harnesses in the circle’s own
project. Give the act a narrow way to ask the keeper for map creation
and the film maker a way to build, inspect, and measure its own work.
Keep the existing shell boundary. Use the same named operations in
both harnesses. The act supplies paths for this casting only. Stage
the allowed inputs and the maker’s own files in a clean workspace.
Limit the maker’s own read and write tools to that workspace and
read-only access to the named craft pages. Give it no general shell.
Run the compiler and renderer offline with a disposable home and no
access to the keeper’s store, sign-ins, or checkout. Allow only the
required toolchain, runtime libraries, and that workspace. Return
only the maker’s source, notes, measurements, and silent output to
the act. Validate paths and reject links out of the workspace.
The keeper takes the silent result by a local reference, never by
an arbitrary command supplied by the film.

Use `craft/skills/film-sigils/SKILL.md` exactly as supplied. Move the
film atlas from its waiting place under `craft/film-sigils/` if present.
Its final home relative to the skill is `references/film_atlas.md`.
Follow palate-and-atlases for the craft root and relative links. Give
the maker the center and the film skill, the map before any choice,
and palate after the mark. Alongside palate’s links supply
`skills/palate/references/matter-light-color.md` and
`skills/palate/references/space-and-what-moves-it.md`. Put those
pointers in the renderer’s charge so the approved words stay intact.
At the notes step alone open
`skills/palate/references/what-it-is-made-of.md`. The film maker
records the choices in `film-notes.md`. The film skill’s pointers
still reach the approved homes.

The working keeps `film/` with the Blood source, local inputs needed
to rebuild it, the tool and dependency revisions, settings, map digest,
and build invocation. Keep the notes beside that directory. A short
numeric projection of the map for Blood may be generated at build time
by the map reader. Generate it again from the checked file on each
build. This leaves no second set of timings to edit.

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

Render a silent wide picture for the whole master. Use 1920 × 1080
and 24 frames per second as the first delivery setting, following
the existing frame size and cadence. Preserve the master’s exact
duration as a rational number. Draw every frame whose start precedes
the end and shorten the presentation of the last frame to the
remaining interval. Use a track clock that can express the final
sample boundary. Verify the presented end of both tracks, including
encoder delay and padding. Never trim the master to fit a video grid.

After the picture and rows check out, the act hands the keeper the
picture, its input identities, and the master reference. The keeper
alone rechecks the recording, joins the audio using FFmpeg, checks
the result, and extracts a JPEG from the maker’s nominated visible
frame. This keeps the sound away from the maker and allows a second
mux without another render. Keep the finished MP4 and the still in
the existing keepers’ store, outside Git, by SHA-256 and length.
Place whole verified files atomically. Keep a recoverable silent
picture there while the join waits. Retire that temporary picture
once the checked result stands. Retain the source for future renders.

The act alone records and commits the gathering. At opening,
declare whether the build includes a film. Banishing does. Preserve
that choice on every return before the song can be gathered.
Keep the existing song, master, cover,
and YouTube fields. The film still supplies the cover for this path.
Skip the Suno cover fetch here. Send the song to the phone at its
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
start of a film casting. Initially the table is empty. At gathering
add the final file’s `sha256` and `bytes`, its `master_sha256`, and
`map_sha256`. The act checks the actual map against the film source
and this record at gathering and before entry publication. Invalidate
the result on a changed input, keeping the table. The usual release
take includes the record and release directory. It never needs the
map, notes, source, or media. Leave the site’s song fields alone.

For a film casting gather the same YouTube resource under
`release/film.json` only. From the first gathering onward,
`release/youtube.json` belongs exclusively to a song without film.
Check that invariant on every return and before a film song goes live.
An incomplete film package waits. Neither repairing the cover nor
repeating a gathering can create the old filename. An existing
release under another name needs investigation before changing paths.

This choice protects the first casting even before the new reader
lands. Both the pinned reader and the branch’s
`tools/song-release/src/working.rs` require the old filename. Both
stop before framing if it is absent. A marker alone would be ignored
by an old reader. A missing-package notice from an older job is an
expected wait for a film. Never remedy it by copying the file.
Before relying on this, prove the installed build against a local
stand-in with a valid still, WAV, and only the film package. Check
for earlier pending attempts before admitting a casting to this path.

### Release the film through the same job

Teach the job to require exactly the package for the recorded path.
Both names, a missing or malformed film record beside a film package,
unreadable inputs, an incomplete result, or a master digest that
differs from the song’s all wait. The job checks the presence and
form of the map digest. Only the act has the map to check its bytes.
Check the unique MP3 match, package, live twin, master, and cover as
before. Verify the kept film’s size, digest, streams, and presented
length against the master before sending. Use the verified film in
place of the framer’s temporary file. Only a song without film reaches
the framer. Keep the same feed identity, channel lookup, ledger lock,
pending write before sending, reconciliation, and notices. A wait for
one song leaves the next free to go. A replacement after upload never
creates a second upload.

Ship film delivery disabled. The liaison records the operator’s word
for the first film against its entry and digest. Only then enable that
pair in the job’s local settings. A different first candidate stays
held. Once that first upload is confirmed, resume the standing live
entry rule for later films. Keep the enablement outside the public
tree and distinct from a grant, a site publication, or an unpark.
Revert to held on missing or invalid permission. A rollback preserves
the ledger and the separate package name. Follow the release guide’s
procedure for any pending entry. No step here uploads a trial.

## Tests

- Compare the imported skill and the key at the top of an emitted map
  byte for byte with the authorized sources at intake. Check the
  atlas move, real links, pack contents, and both local renderer
  registrations. Keep the approved copy as the only maintained text.
  Test behavior and file boundaries without freezing the rest of the
  craft’s prose.
- Feed the writer synthetic PCM with known impulses, overlapping
  channels, a rest, and a final partial window. Check length and RMS
  independently. Exercise irregular beats, unknown downbeats, approximate
  voice, absent instruments, repeated parts, heard moods, and bad
  references. Read the resulting ticks from a separate consumer.
  Exercise a previous map, an added optional field, malformed data,
  unsupported units, and a replacement WAV of the same size.
- Walk the build with stand-ins, including a resumed chat handoff,
  the face arriving last, an answering song, a failed keep, and a
  corrected mark. Inspect the actual maker inputs. A title, a lyric,
  another draft, an inherited conversation, or access to the master
  fails the check. Show that changing the map invalidates the picture,
  a hidden measure fails, and a wait costs no second download.
- Prove timing with rational durations around frame boundaries. Test
  keeper and uploader paths with stand-ins and file fixtures. Keep
  rendering trials within the operator’s permission. Check range continuity
  against the authorized casting at intermediate frames. Use the
  approved upstream sample for the host measurement only. Prove the actual
  picture, end times, cover, and sound on the authorized casting before
  accepting its result.
- With fake site, channel, and store, run the old reader on the new
  layout and the new reader on both. No film may reach the still
  framer. Exercise missing and double packages, rollback, bad hashes,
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
owners. Explain the wait, first release, and rollback in
`docs/song-release.md`. In `docs/new-entry.md` preserve the field
allowlist and check the package path before publication. Keep the
station page and site schema untouched.

## The parts, in order

Each row lands in one repository. The first two together are sufficient
for the casting. The latter two can follow it.

| Part | Repository | Result and dependency |
| --- | --- | --- |
| 1 | escapewheel.org | Supply the Rust map writer and reader, the film skill and build, the maker’s access to the atlas, gathering, and the release hold. Integrate with the atlas paths and prove the installed reader waits before enabling a film casting. |
| 2 | sigil-workings | With part 1, register the role in the computer harnesses, connect keeper operations, update the circle instructions outside the operator’s own text, and verify the handoff, waits, and return. Confirm the craft and circle checkouts agree before opening. |
| 3 | escapewheel.org | Extend song-release and its recovery tests and guide for held and enabled film packages. Use the record agreed in part 1. Keep the ordinary path working. |
| 4 | pentaxis93-nix-config | Pin the merged release reader after part 3, prove the packaged service locally, and deploy with films held. Follow the host’s deployment path. Verify the running version and ledger before restoring the timer. |

## Completion

Banishing can start once the first two parts and the required atlas
work have landed, the computer can build Blood films, the selected
circle can pass the actual files between separated makers, and the
old job has been shown to hold. The sample timing alone cannot establish
these prerequisites.

Delivery is ready when the deployed reader can send the checked film
once on the existing channel path and leaves it waiting without the
operator’s word. The first live release is a separate authorized act.
Confirm its result by the ledger and channel. Neither the design nor
a test grants that authority.

## Answered from silence

These are the designer’s choices for review.

- Put one JSON object after the key in Markdown. A separate data file
  would simplify parsing but could travel without its key. Use sample
  frames for exact timing, with a generated numeric view for Blood,
  instead of maintaining a second file by hand.
- Measure the kept WAV, qualify the heard lines, and use 50 ms RMS
  windows. Finer windows cost more space. A full automatic transcription
  would impose another dependency without establishing the truth of
  every line. Use a digest of the complete map for conservative reuse.
- Have the act continue the chat’s casting on the keeper’s computer as
  soon as both returns arrive. A staged workspace and narrow tools
  cost a small adapter in each harness, but keep the maker’s program
  away from the recording and the rest of the checkout.
- Keep the maker and full render on Babbie. Single frames are practical
  there. Yield the lock between ranges to keep other work moving.
  Reopening a scene costs time. Compare two frames per process on Mani
  to see whether a separate proposal for faster rendering is worthwhile.
- Keep shared pointers in the renderer’s charge. Load the form only
  while writing notes. Keep the source in a directory so a film can
  be rebuilt with its inputs and settings.
- Let the keeper join sound, extract the nominated still, and keep the
  file by digest. This costs storage but avoids a rerender for a retry
  and keeps audio out of the picture maker’s context. Start at the
  existing landscape frame size and cadence.
- Carry intent from the start in the working record and change the
  package name for films. This works across rollback without deploying
  a new service before casting. Use the job’s settings for the first
  permission so installing software alone cannot authorize an upload.
- Split making from delivery and reuse the existing job. A second
  uploader would need a second account path and shared duplicate
  prevention.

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

None.

## Unverified repository claims (for the plan)

- Whether Mani has the necessary graphics driver and runtime libraries,
  and which private transfer can carry a silent picture of this size.
- Whether Babbie can compile and run original Blood source with the
  required inspection operations in isolation and resume a frame range
  with the correct scene history.
- Whether the selected chat opening preserves the separate maker
  contexts. The liaison is checking this under palate-and-atlases.

## Mid-session asks

- Asked the liaison how a chat casting transfers the recording and
  written files. The December 31 answer establishes the two arrivals
  described above. The opening of the chat pack remains with the
  neighboring design.
- Asked about comparing Mani after measuring Babbie. On December 31
  the liaison confirmed that the comparison already has permission
  and that keeping the maker on Babbie needs no further decision.
  The liaison checked and revised the script, then sent the comparison
  to the operator. Its result is pending.

## Left to the plan

Verify the installed job’s actual pin and rollback version. Recheck
the current craft, circle registrations, keeper, and package readers.
Resolve the precise build dependencies, safe range boundaries,
and the encoder’s track time bases. Prove the keeper
can present a final fractional frame without altering the master.
Measure storage needs against the available space before a casting.
Keep the first live upload out of the checks.
