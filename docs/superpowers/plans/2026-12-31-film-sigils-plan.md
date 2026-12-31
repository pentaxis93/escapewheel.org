# Make and keep the first film sigil

Date: 2026-12-31

Slug: `film-sigils`

**Spec:** `docs/superpowers/specs/2026-12-31-film-sigils-design.md`

Banishing's first new casting needs a film, made apart from the face and song.
The recording's map supplies the film's clock. The kept film supplies the
song's cover. The entry can go live with the current release job holding the
song until it can send the film. Parts 1 and 2 deliver that casting path. The
first public film release remains the operator's act through the liaison.

The operator put this casting first on December 31 and asked for complete work
even if it takes longer. The Mayor put making and
the release hold in this plan on December 31 because they suffice for the
casting. Parts 3 and 4 will be planned against the merged making and the
deployed system. The project takes the pack after the making has merged. Merge
craft changes outside circle hours and keep the craft stable from the pack cut
until the circle closes. [Approved design](../specs/2026-12-31-film-sigils-design.md)

Run the full `bin/check` before each escapewheel.org landing. The Mayor
confirmed on December 31 that its existing synthetic still-to-video check
is routine repository verification. Keep new Bloodshot tests within the
operator's sample permission.

## Library

What must a restart checkpoint bind together so completed picture ranges can
be reused without dropping frames or mixing inputs? The library was read. The
passage is in `pentaxis93-library: citations/escapewheel.org/2026-12-31-film-sigils-plan.md`.
The record lists no corrections. The
[design's reading](../specs/2026-12-31-film-sigils-design.md#library)
covers the evolution of the map and the treatment of unknown measures.

### Part 1: escapewheel.org, make the map and keep the film held

**Waits on:** nothing

The palate-and-atlases implementation is on canonical `main` at `57bdaa80`.
Use a base that contains it. The shared references already have homes under
`craft/skills/palate/references/`. The atlas awaiting the film skill is
under `craft/film-sigils/`. Build the five tasks in order, committing each
one in its own checked tree. Assign the implementation to a model other than
the plan's author. The Mayor recorded that Claude's weekly allowance returns
January 1 at 14:00 UTC. The implementation uses public inputs supplied in
this tree. The later private work and delivery have their own landings.

**Requirements**

1. Every newly kept song or answering song can produce a self-describing,
   versioned map bound to exactly one kept take, with decimal seconds and
   the approved key. What the song maker heard, measured values, and unknowns
   have distinct forms. A replaced recording leaves the old map stale.
2. The maker can read a checked map in a fresh context and build from a
   generated Blood unit with that map's clock. The act can check the actual
   scene and visible rows. The executable tools run with a narrow filesystem
   and no network. The keeper alone joins the master.
3. The included-film choice survives intake, waiting, resumption, and repair.
   Only `release/film.json` can carry its package. The separate entry guard
   checks tree names and modes on the exact intake revision. The installed
   job holds a film before framing or sending and ordinary songs keep their
   release path.
4. The craft adds the approved skill and moves its atlas without edits.
   The center owns the roster and points to the shared pages at choosing and
   notes time. The song maker gives its hearing before leaving. The act gathers
   only checked renderings and can still send the song to the phone while a
   film waits. Finished workings stay closed.
5. The shared Rust library and CLI validate film inputs, the checked silent
   picture, and delivery media. The keeper can keep a nominated still as
   cover and preserve the finished film's identities for part 3.
6. This part lands by itself with the indexed decisions, checked public
   craft, independent entry intake, and proof that the installed reader
   holds. Existing site fields, song release, and still proof keep working.

#### Task 1.1: Write a song map from the kept take and the hearing

**Covers:** 1, 6

Read [The song's finisher writes one map](../specs/2026-12-31-film-sigils-design.md#the-songs-finisher-writes-one-map).
The song finisher needs one map whether the WAV or the notes reach the act
first. Create `tools/song-map/{Cargo.toml,src/lib.rs,src/main.rs}` and the
map and measurement modules it needs. Register `song-map` in the workspace
`Cargo.toml` and `Cargo.lock`, the usage in `tools/build-tool.sh`, the tool
build in `bin/check`, and the tool and command in `README.md`. A bare
invocation prints usage and exits 2. Use the existing workspace dependencies
where they fit. Read the WAV as PCM samples with the actual channel and
sample format, and reject unreadable or unsupported input before publishing
a map.

Move `docs/superpowers/plans/2026-12-31-film-sigils-inputs/song-map-key.md`
to `tools/song-map/key.md`. The approved SHA-256 is
`a639da48ce5cf12faa5c7c6d8addf7948570dc691f8208f9b2611c4fabb0ccde`.
Embed the bytes as the first part of the output, followed by a blank line
and one fenced JSON object. The writer projects only the allowed fields.
The current mood names come from
`craft/skills/palate/references/mood.md`.

Read one fenced JSON hearing under `## Hearing` in the song notes and match
its `clip_id` to exactly one local receipt carrying the kept WAV and MP3
digests and sizes. Verify both kept files. Compare the WAV duration with
`heard_ms` within `precision_ms`. A missing or ambiguous match, a different
take, or a known part without a mood returns to the song maker. The tool
does not fetch music. Compute length and successive 50 ms RMS windows from
sample frames across channels, including a partial final window. Use local
energy rises and sustained low energy as candidates, then qualify observations
by the hearing. Retain observed beat times, with each downbeat true, false,
or unknown. Represent a missing measurement explicitly and reserve an empty
list for observed absence.

Put recording identity and length first, then parts, voice, instruments,
mood, silences, struck notes, beats, and swell. Use decimal seconds from
time zero, with `_s` fields and half-open intervals. Keep frame count and
rate for the exact clock. Validate times, order, bounds, part coverage,
references, units, and finite values. Write a whole validated replacement
atomically.

Verify: `cargo test -p song-map`, `sh tools/build-tool.sh song-map`, and
usage exit 2. Use synthetic PCM with two channels, known impulses, a rest,
and a short final window. Compare RMS with an independent calculation. At
44.1 and 48 kHz find the same part start at 80 seconds. Exercise both
arrival orders, a wrong clip, conflicting receipts, a duration outside
precision, missing mood, repeated parts, approximate voice, no instruments,
irregular beats, and unknown downbeats. Check the
key bytes and reading order in a long output. Commit the writer and its
contract.

#### Task 1.2: Verify the map and generate the Blood clock

**Covers:** 1, 2

Read [The song's finisher writes one map](../specs/2026-12-31-film-sigils-design.md#the-songs-finisher-writes-one-map)
and [What crosses to the film maker](../specs/2026-12-31-film-sigils-design.md#what-crosses-to-the-film-maker).
Extend the reader in `tools/song-map/src/` and its CLI. Retain the checked
version 1 core fields and accept additional optional measures in that same
version. Reject a missing core line, different units, an unknown version, a
malformed value, and non-finite numeric data. Use the same validation for
writing, checking, and reading numbers so the maker sees the values the
finisher checked.

The keeper must be able to check the kept WAV and its record against the map
and obtain the whole map's SHA-256. A changed WAV stops the maker. A changed
map during making changes its identity even when the WAV stays the same.
Generate a `.blood` unit with constants for recording rate, length, beat
times, and swell times and values, with unknown states distinct from numbers.
Use the reader's seconds and no second hand-edited timeline. Give the
generated module and qualified constants a stable name that the private
keeper and maker can call from the pinned compiler. Expose CLI arguments
and failure status in usage. The approved key describes the map's lines.

The December 31 proof compiled this source-unit shape with Blood 0.0.23.
Its namespace is the example's. The writer substitutes the checked values
and lengths. It preserves `Some(0.0)` as a measured value and `None` as
unknown. Carry a separate known flag or equivalent for the beat line so an
unknown beat line and a known empty beat series remain distinct.

```text
namespace bloodshot.celadon_proof_clock

pub const RATE_HZ: u64 = 48000
pub const LENGTH_S: f64 = 2.000
pub const BEAT_S: [f64; 3] = [0.000, 0.950, 1.700]
pub const SWELL_S: [f64; 2] = [0.000, 0.050]
pub const SWELL_RMS: [Option<f64>; 2] = [.Some(0.0), .None]
```

Verify: `cargo test -p song-map`. Read a previously emitted valid map with
an added optional field, then refuse bad versions, bad units, missing fields,
bad references, and a same-size replacement WAV. Compare the independent
consumer's numeric seconds and the generated unit to the writer's map,
including known zero, unknown, and a known empty beat series. Check that
changing a mood changes the
whole-map identity. A failed check cannot replace a valid generated unit.
Commit the reader and numeric handoff.

#### Task 1.3: Check the film bytes and guard entry intake

**Covers:** 3, 5

Read [Sound, cover, and gathering](../specs/2026-12-31-film-sigils-design.md#sound-cover-and-gathering)
and [A hold the installed job observes](../specs/2026-12-31-film-sigils-design.md#a-hold-the-installed-job-observes).
In `tools/song-map/src/`, share the film record and media checks between
the CLI and the library part 3 will link. The route chooses film at opening
with an empty top-level `[film]` table. Gathering supplies `sha256`,
`bytes`, `master_sha256`, and `map_sha256`. Treat partial or invalid film
metadata as a wait. Keep a single definition of the checked record, size
bound, and media profile.

Calculate the frame count with checked integer arithmetic from the sample
frames and rate. Check the silent video for one H.264 `yuv420p` stream,
1920 × 1080 at 24 constant frames per second, first PTS zero, and the exact
frame count. Check the finished MP4 for matching video and one AAC-LC stereo
stream at 48 kHz, both starting at zero. Verify cadence from frame timing,
both audio and container length within 50 ms of the master, and at most
1 GiB for the finished file. The keeper targets CRF 18 and 384 kb/s, copies
the silent video into a fast-start MP4, and extracts the chosen cover from
the nominated frame.

Add a separate `song-map` entry check that reads the sparse
`working.toml` and inspects release tree names and modes at the same exact
Git revision. Require one regular `release/film.json` and no
`release/youtube.json` for a film. Refuse an orphan film package, both
names, an inconsistent declaration, an unreadable tree, and mismatched or
changed intake. Preserve the existing path for an ordinary song and earlier
entries. The command needs no release blobs or map, no network, and no
account settings. Keep `tools/take-entry.sh` standalone and its sparse
paths unchanged. Update [step 2](../../new-entry.md#2-read-the-workings-folder)
and [step 9](../../new-entry.md#9-merge-and-publish) of `docs/new-entry.md`
to build and run the guard on the initial and fresh intake, keeping the
field allowlist.

Verify: `cargo test -p song-map` and `sh tools/test/test-take-entry.sh`
with no prebuilt tools required by the shell script. Check media with
probe stand-ins for extra streams, wrong codec and rate, nonzero start,
variable pacing, too-large files, duration edges, and frame counts on
both sides of a sample boundary. Use a made-up sparse Git tree with a
valid film package name, missing and double packages, wrong modes, and a
late change. Prove the intake obtains only the authorized paths.
Use the same sparse fixture to exercise `target/bin/song-map` in `bin/check`
after `tools/build-tool.sh` fetches it. Keep the standalone shell test
independent of that build.
Commit the library and entry guard with their callers.

#### Task 1.4: Give the film maker its place in the circle

**Covers:** 2, 3, 4

Read `craft/AGENTS.md` and the design's sections on the hearing, the film
handoff through gathering and the hold, and the affected craft records.
[The song's finisher writes one map](../specs/2026-12-31-film-sigils-design.md#the-songs-finisher-writes-one-map),
[What crosses to the film maker](../specs/2026-12-31-film-sigils-design.md#what-crosses-to-the-film-maker),
[A hold the installed job observes](../specs/2026-12-31-film-sigils-design.md#a-hold-the-installed-job-observes),
[The records](../specs/2026-12-31-film-sigils-design.md#the-records)
Move `docs/superpowers/plans/2026-12-31-film-sigils-inputs/film-sigils.md`
to `craft/skills/film-sigils/SKILL.md` and
`craft/film-sigils/references/film_atlas.md` to
`craft/skills/film-sigils/references/film_atlas.md`. The approved skill
has SHA-256 `827b56fe52424f9d615840d32e2255eef68ce333d08e1cfe1d67f4ff8b64ce51`.
Install the exact sentence in
`docs/superpowers/plans/2026-12-31-film-sigils-inputs/center-sentence.md`
in the center's one-sigil section, then remove that source attachment.
Its SHA-256 is `9773fe9e72928fa25d6b28a6a02f78e180eba2845cfbd7a539037d376d8d82b4`.
The liaison supplied the line for this use on December 31. Take any difficulty
with the approved wording or the approved skill back to the liaison.

Update `craft/skills/archetypal-invocation/SKILL.md`. Keep the roster
and its one-sigil rule there. At choosing send the film maker to `palate`
and its links and to `matter-light-color.md` and
`space-and-what-moves-it.md`. Use paths under `skills/palate/references/`
relative to the craft root in the skill's text.
Give the separate notes step the pointer to `what-it-is-made-of.md`
only when the film's maker writes `film-notes.md`. At build time give
the maker the local guide for the exact pinned Bloodshot revision.
Update the atlas pointer and skill index in `craft/README.md` and the
workflow in `craft/docs/workflows.md`. Both plugin manifests already load
`./skills`. Verify discovery through `craft/.claude-plugin/plugin.json`
and `craft/.codex-plugin/plugin.json`.

In `craft/skills/suno-sigils/SKILL.md`, ask for the hearing once in the
recording audit, after the selected take has been heard and before the
maker leaves. In `song-notes.md` keep an exact `## Hearing` containing
one fenced JSON object. Give `clip_id`, `heard_ms`, `precision_ms`,
and ordered parts with `id`, `letter`, `start_ms`, `end_ms`,
`precision_ms`, and `mood`. A known part has a mood from the atlas.
Times begin at zero and an unknown letter is `null`. Include other timed
observations as available, with their uncertainty.
The chat returns the recording reference for keeping right away and
its text files separately. The maker needs no digests in chat. The act waits
for both and uses the same map writer as a local build. A missing hearing
returns to its maker even after chat. A retry uses the kept take.

In the build and gathering steps, give the maker a fresh context with the
root, checked mark, and current map. Keep names neutral and other renditions,
notes, and recording outside the handoff. Recheck the map and the actual
take at dispatch, resume, sound join, and gathering. Let the film begin with
a current map while the face is outstanding. Check the numeric rows against
the assembled scene and the visible frame, then hand the picture to the
keeper for sound and the maker's nominated still. A changed mark or map
requires the affected work to be checked again. Keep the existing song send
at its readiness point.

Declare `[film]` before the song can be gathered, keep top-level scalar
fields above every table, and preserve the marker at each return. Keep
the chosen still as `[song.cover]`. Preserve the separate package name
on retries and repairs, and skip the Suno cover fetch for this path.
Update `craft/skills/archetypal-invocation/references/youtube-package.md`
with the current closing line from `docs/song-release.md`. Preserve
recognition of both lines. Update `craft/skills/circle-opening/SKILL.md`
to confine `film-notes.md`, `film/`, and `song-map.md` to the current working and
`craft/skills/circle-closing/SKILL.md` to close a film build after all
three checked results are gathered. Answering songs need a map and keep
their existing rendering count. Refer back to the center for the shared
rule and leave placement, numbering, sealing, and publication at their
existing steps.

Verify: `python3 craft/bin/check`. Compare the skill and the center sentence
with the approved bytes. Walk the choosing and notes paths using the public
center without a private role. Commit the craft and its registrations.

#### Task 1.5: Prove the release hold and record why it is there

**Covers:** 3, 6

Read `README.md`, `docs/adr/`, and `tools/song-release/src/{main,working,run,settings}.rs`.
Take the hold and architecture rationale from the approved design.
[A hold the installed job observes](../specs/2026-12-31-film-sigils-design.md#a-hold-the-installed-job-observes),
[Decided and proposed](../specs/2026-12-31-film-sigils-design.md#decided-and-proposed),
[The records](../specs/2026-12-31-film-sigils-design.md#the-records)

The installed release
at planning is pinned to `d9e7c646` by `weforge-infra` and its ledger is
version 2. The installed reader checks for `release/youtube.json` before
reading the cover or framing. Run the proof away from the live service and
settings.

Use the installed executable copied or referenced by its release identity,
with a disposable home, loopback stand-ins for feed and endpoints, a fake
mail sender, and an isolated store and ledger. Give it one due film song,
a valid still and WAV, and only `release/film.json`. Provide a fresh fake
renewal timestamp or a stand-in token endpoint for the routine renewal.
Fail if the framer is invoked or the job tries a media send. Require a
missing-package wait and exercise an ordinary song with the ordinary
package and stand-in framer. Give the evidence in the patch report. Before
a real film is admitted, the act and release owner also check for an older
pending attempt for its feed identity. The stand-in run takes no live
credentials or uploads.

Record the operator's December 31 cover choice, its reason and limited
supersession, the early-upload hold, and delivery from kept bytes in
[ADR 0023](../../adr/0023-a-song-goes-up-on-youtube-by-a-job-that-reads-the-live-site.md)
and the README index. Add one indexed ADR for the checked map, maker boundary,
and gathering and their rationale.

Verify: run the installed-reader stand-in proof and
`sh tools/test/test-take-release.sh`. Also run
`flock /var/mnt/scratch/heavy-run.lock bin/check` on Babbie. Confirm the
final diff is limited to the part and commit the records.

### Part 2: sigil-workings, connect the keeper and the film maker

**Waits on:** Part 1 merged

One hand works in the private checkout after the public part lands. Read the
merged tool's usage and the private repository's own instructions there. This
plan gives the public contract and the checks that make the casting ready.
The first three tasks proceed while the liaison obtains the operator's
render-host choice. The last task builds only the path covered by that choice.

**Requirements**

1. On Babbie the pinned toolchain and exact offline guide support building,
   inspecting, and checking a current scene in isolation.
2. Both harnesses can start the film maker in its own context. The keeper
   and act join the two song returns, give the maker a checked map, gather
   the checked picture with sound and cover, and resume the same casting
   when a step waits.
3. The last step waits for the operator's render-host decision. Only the
   chosen full-render path is built and checked. The part is done when the
   part 1 hold and the three-rendering casting path are ready for Banishing.

#### Task 2.1: Pin and prove the offline build and stills on Babbie

**Covers:** 1

Use the merged `song-map` and the exact release and package revisions for
the native Bloodshot build. The December 31 proof used Bloodshot 0.1.1 at
`ff7732d4d40683674059ffa9d87e336167136947`, Blood 0.0.23 and the package
snapshot `f3fc22cb0beab5bef698feaf274a7d472deb61af`, wgpu-native 29.0.1.1,
and Clang 21.1.8. Keep the release, compiler, package, and guide pins together
in one place. Pin the compiler, store of standard packages, native
headers and libraries including GLU and libexif, software Vulkan driver,
Bubblewrap, and fonts. Native linking used FFmpeg 8 libraries. The keeper
uses the FFmpeg and ffprobe delivered by `tools/song-release/ffmpeg-pin`,
which resolves to 8.1.2 at planning.

On December 31 the liaison kept 0.1.1 after Mani's processor beat its graphics
in separate runs. At 16:44 UTC the Mayor replaced that decision with a rule
for the sustained trial of both together. Start part 2 with 0.1.2 if that
trial shows a useful speed gain. Use 0.1.1 if it does not. The Mayor checks
with the liaison before starting this part if the trial result is pending.
Choosing the version here lets all casting paths use the same release and
avoids rebuilding the tool after Banishing.

If the pin advances, repeat the Babbie source build, numeric-unit,
scene-inspection, and single-picture proofs on the authorized sample before
relying on them. Check the generated unit against the selected compiler.
Use the same checked release to build, inspect, and draw the film on every
chosen path. A later change of pin needs a fresh check of the work that used it.

In the proof, Clang needed explicit WebGPU include and link paths through
the native compiler wrapper. Clang 23 reports the upstream elementwise
builtins as deprecated under the repository's `-Werror`. Clang 21 compiled
the same sources and generated numeric unit with the upstream warning
policy. Pin the build environment and retain its runtime while it is in use.

Bind read-only source inputs and only the tools and runtime needed for each
operation. Run the compiler and the renderer in separate offline sandboxes
with empty homes, clean environment, and separate output folders. Keep
the host home, keys, sign-ins, working checkout, and keepers' store outside.
Reject links that escape the input or output boundaries. Pass the guide at
`skills/bloodshot/SKILL.md` and its linked material from the same
Bloodshot source revision, readable offline at build time.

Verify: On the upstream silent Celadon sample, build from source with a
separate numeric Blood unit and open the resulting scene in the renderer
sandbox. Scan the projected rim and export the static scene at one frame.
In the planning proof a 100 ms move shifted the fastest frame from 46 to 52
and the tightest from 92 to 98 at 60 fps. The frame-22 export contained
three instances and the metal foot at y=0.055. See that the executable can
return these results and a single picture with the keeper's pinned setup.
Check separately that forbidden files and host paths are inaccessible to
the compiler and renderer. Follow the local guide's links offline. Record
the checked pins for reproducible casting.

#### Task 2.2: Connect the keeper's map, scene, and gathering operations

**Covers:** 1, 2

Connect the public CLI and package checks to the keeper operations.
Keep the single download and receipt together with the WAV and MP3
digests and sizes. Accept the hearing and the receipt in either order.
Verify the map against the kept recording and current record at dispatch
and resume, then generate the Blood numbers for each build. Provide the
isolated build, inspection, and single-picture operations to the maker
for its current scene.

At sound join, recheck verified picture inputs and the master. Bind the
master to the checked silent picture, add sound, and extract the nominated
still with the pinned tools. Keep finished bytes atomically by digest and
length and make the result available to the act for gathering. Keep a
recoverable silent picture while the join waits. Retire that temporary
picture when the checked result stands. Use the checked package route,
leaving an empty film marker until the finished record is ready.

Verify: With stand-ins, exercise both arrival orders, stale map, a wrong
receipt, failed keep, partial join, and a repeated gather. Check that the
retry uses the existing take. Run the public library checks against the
keeper's arguments and results. Prove that the song can be sent while the
film waits. Give both the phone sender and the entry sweep a growing
`working.toml` with an empty and then a populated `[film]` and the top-level
scalars above every table. Leave a successful handoff and a paused handoff
readable at the point where they resume.

#### Task 2.3: Register the maker and walk the circle

**Covers:** 2, 3

Register the film maker for both harnesses and the project skill link
against the merged craft. Follow the existing roles for starting a
separate context. Give the maker the checked wish, root, mark, and map,
with neutral paths. The act supplies the pinned guide only at build time.
Update `AGENTS.md` and `README.md` outside the operator's own text.
Use the public center's routing for the choosing and notes references.
Keep the role's command permissions to its own allowed operations.

Verify: Walk both harness registrations and the Babbie side of the chat
handoff. Inspect what actually reaches the maker. Exercise a late face, resumed
text transfer, an answering song, a corrected mark, and a held picture.
Check the rows against assembled scene values and what is in view. Use
stand-ins for the complete circle and the upstream sample for isolated stills.
Check the actual files and waiting state the act will reopen. Check for an
older pending attempt before admitting the first real casting. The project
verifies its chat opening before it starts the casting.

#### Task 2.4: Build and verify the chosen full render

**Covers:** 3

This is the only task held for the operator's choice of where the full film
will draw, through the liaison. Build only the chosen path. The options are
Babbie, Mani's processor, or Mani's processor and graphics together if the
sustained trial establishes the benefit. The maker and its single-picture
checks stay on Babbie. The liaison clarified on December 31 that the operator
will choose the sample count on Banishing's own pictures during the casting.
Take that setting when drawing starts and bind it to the checked render
inputs. Planning and the January 3 choice need no sample count.

The Mayor's December 31 schedule asks for the choice by January 3 at
12:00 UTC and sets the city's readiness target late on January 4 after
building and checking the selected path. Drawing follows the start of the
casting. Keep the circle open through gathering. Babbie stays up through the close and the
craft stays fixed from the pack cut through the close. If Mani is chosen, the liaison
tells the Mayor when its render starts so city builds can stay off Mani
until the picture is back.

If Babbie is chosen, measure disk space and choose bounded ranges that yield
the shared heavy-run lock. Keep numbered lossless frames privately. Before
allowing restart, compare decoded pixels of Celadon frames 22 and 23 when
drawn together and in separate ranges at the same settings. Verify each
saved frame against the checkpoint and its exact source, numbers, renderer,
settings, and clock before reuse (library record, 1). If the split proof
fails or a scene's history cannot be reproduced, send the cost of the
continuous run through the liaison before casting. Encode the verified
ordered frames once and retire temporary frames once the silent result stands.

If Mani is chosen, supply an operator-started isolated run and the agreed
private transfer of the checked silent scene, input digests, and result.
Provision the matched native libraries under the approved choice. Use the
machine's managed configuration for any approved permanent change. Verify
that the isolated CPU render can open a Vulkan adapter. A software Vulkan
driver served on Mani without exposing its graphics device. Verify
the checked silent result on return to Babbie before joining the master.
The city starts no render on Mani.

If both the processor and graphics on Mani are chosen, use the proved 0.1.2
pin and the sustained trial as evidence for the route. Before combining
frames, check scene history, visible measures, and picture agreement across
the two processes against a continuous sample reference. Keep one ordered
set of complete numbered frames. A stopped graphics run must leave its
unfinished frames identifiable so the processor can finish them with the
same pinned release. Check that recovery without mixing incomplete frames.
If the paths cannot agree with the continuous reference, take the cost of a
single-process route back to the liaison before casting.

On the chosen path the keeper checks count, format, identity, and cover
selection before the act gathers.

Verify: Complete the selected route's allowed preflight and the regular
checks that apply to this part. During the authorized casting verify the
full picture, sound, nominated cover, and visible measures. The readiness
check creates no separate test film. The act can close after all three
renderings are checked and the gathered film is kept. The release job
still holds the song at that point.

## Later landings

**Part 3, escapewheel.org.** Plan against the merged film record, media
checks, and entry guard from part 1. Extend the existing reader and recovery
tests to release a checked film once under the same channel and ledger rules.
Keep films disabled until the separate first-film permission, and preserve
the ordinary song path. Exercise both rollback readers. Update
`docs/song-release.md` for the expected hold, first-film permission, and
rollback, distinguishing the `weforge-infra` deployment pin from the
configuration's standalone pin.

**Part 4, weforge-infra.** Plan after part 3 lands. Update the deployed pin
and lock together and verify the package and login test. Follow the release
guide for the stopped timer, ledger backup, installation check, existing
`song-release prove`, and restart with films held. The first public film
needs the operator's separate word. The service allows one hour and the
client sets a 120-second per-write timeout. A sustained 4 Mbit/s sends
1 GiB in about 36 minutes before overhead. Verify the actual rate and
available time before relying on that bound.
