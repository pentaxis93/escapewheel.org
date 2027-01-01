# Make, keep, and release the first film sigil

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
casting. The January 1 extension plans parts 3 and 4 against the merged making
and Babbie's deployment. The project takes the pack after the making has
merged. Merge craft changes outside circle hours and keep the craft stable
from the pack cut until the circle closes.
[Approved design](../specs/2026-12-31-film-sigils-design.md)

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

### Part 3: escapewheel.org, release the checked film once

**Waits on:** Part 1 merged

Start from canonical `main` containing
`283663c1e53fde729c3d21d68e4790c820f63230`. The keeper and the release job
share the gathered contract already on that branch. The release work can be
built and proved against that contract before part 2 lands or a casting
finishes. Use stand-ins. The approved design gives the rules for the
[release](../specs/2026-12-31-film-sigils-design.md#release-the-film-through-the-same-job)
and [rollback](../specs/2026-12-31-film-sigils-design.md#deployment-and-rollback).
Each task commits its checked result for the next task.

**Requirements**

1. Establish exactly one working for the live MP3 before interpreting the
   film declaration. A film with missing, conflicting, or invalid material
   waits. If the working search cannot establish uniqueness, stop new sends.
   The ordinary song still uses its existing package, cover, and framer.
2. Verify a film's package against the live entry and its kept MP4 against
   the gathered record and verified master. Send the verified MP4 once on
   the existing feed identity and channel path, with the same pending write
   and settlement rules. An already uploaded song stays uploaded.
3. Films start held. The operator's separate word, recorded by the liaison,
   releases only the first authorized feed ID and MP4 digest. Later films
   wait until the liaison confirms that exact release on the channel and in
   the ledger. A film wait leaves the next ordinary song able to go.
4. The release guide and tests cover installation with films held, rollback
   to both deployed predecessors, and recovery without forgetting an upload.
   The film cover is the keeper's still already recorded as `song.cover`.
   The job leaves thumbnails to YouTube.

#### Task 3.1: Identify the working and hold its film package

**Covers:** 1

Read `tools/song-release/src/{working,run,package}.rs`,
`tools/take-release.sh`, and the merged
`tools/song-map/src/{entry,film}.rs`. Leave the sparse take unchanged. It
already fetches each `working.toml` and `release/`. In the reader, separate
identity discovery from package and media validation. Retain the raw TOML
`film` value, including empty, partial, or wrongly typed values. A record
with a readable song hash remains a candidate even if its film, master,
cover, or package cannot be read as that kind of record. A readable
working with no song is already a normal case. If the set of possible
matches cannot be read, report a stopped run before new uploads. Keep the
existing pending reconciliation even when fresh intake fails.

After a unique match, choose by declaration and package presence. Film
intent requires a regular `release/film.json` with no
`release/youtube.json`. Check with the shared `FilmRecord::checked` from
`song-map`, adding the local dependency and updating `Cargo.lock`.
An orphan film package, both names, an unreadable package, or an unfinished
film waits for that entry. A bad or dangling file at a conflicting name is
still a conflict. With no film and no film package, keep using
`release/youtube.json` and its existing validation. In this commit every
film still waits before framing or sending.

Verify: Update the existing `tests/reading.rs` test that skips unparseable
metadata. Keep the case for a readable working with no song. In that file
and the run tests under `tools/song-release/tests/`, exercise a missing and
a duplicate MP3 match, a duplicate whose film or master is malformed, a
provably unrelated bad film value, and unreadable working metadata. Try
the empty marker, absent, unreadable, nonregular, orphan, and double
packages, and a complete held film followed by an ordinary song. Count
frames and media sends.
Run `cargo test --locked -p song-release` and
`sh tools/test/test-take-release.sh`.

#### Task 3.2: Verify the kept film and use the existing upload transaction

**Covers:** 2, 3, 4

In `tools/song-release` use the existing `run.rs` upload transaction and
`google.rs` sender. Select the medium before framing. Both media paths
use `package.rs` and the live twin's title, credit, lyrics, and entry-link
checks. The ordinary song verifies the JPEG, invokes the still framer,
and sends the temporary video it makes.

For a complete film, reuse the kept WAV's digest and length verification
from `working.rs` and require that its record's digest equals the
canonical lowercase `master_sha256` as in the merged entry check.
Use Hound's WAV reader for the sample frame count and rate. A small reader
that returns the clock is sufficient and can live beside the shared film
checks. Read the `<sha256>.mp4` from the keepers' store. Use
`FilmRecord::verify_file` and `song_map::film::check_media` with the
packaged ffprobe and that master clock. Make the probe substitutable in
the existing run tests through `ports.rs` and `main.rs`. This is the
merged 1 GiB bound and the finished H.264 and AAC profile, including the
frame count and duration checks. Stream that same verified kept MP4
through the existing sender, relying on the keeper's atomic,
digest-addressed files. The gathered `map_sha256` records which map made
the film. YouTube still chooses its thumbnail.

Read `film-release.toml` beside `config.toml` under the run lock. Missing,
unreadable, malformed, wrongly protected, or non-regular permission holds
films alone. Require a regular file owned by the service account at mode
0600, excluding symlinks. Until the liaison marks fulfillment, permit
only the exact Atom ID and checked lowercase MP4 digest recorded there.
Check permission before probing or performing channel calls for a new
film send. Keep independent pending reconciliation and routine grant
renewal. After fulfillment, allow other films under the same live entry
and package rules. The liaison records the confirmed public video ID for
the approved pair, and the job checks that ID against the uploaded entry
in its ledger. Use the existing version 2 ledger format so the previous
reader can keep writing it.

Keep the pending write before media send, terminal states, notices,
channel lookup, and lock. A lost reply, changed feed, changed permission,
or replacement file leaves the pending attempt to reconcile by its
original feed identity before a new send. Give the liaison journal
evidence that distinguishes an existing channel match from a film send
for the approved feed ID and digest, including when a later run settles
the pending attempt. A pre-existing video settles the feed identity for
duplicate prevention. Fulfillment requires confirmation of the newly
authorized film in the channel and ledger. Unpark remains subject to
the permission file.

Verify: Add cases with the fakes used by `tests/run.rs` and
`tests/doubt.rs`, and probe stand-ins as in `tools/song-map/tests/film.rs`.
Exercise missing, invalid, and wrong-mode permissions, a wrong first ID,
a replacement MP4 under the right ID, and a finished MP4 with mismatched
bytes, master, or streams. Count calls and assert the path and length
sent. An eligible film sends once with no framing. A following ordinary
song still sends its framed video. An already public still is reported
as an existing match and leaves permission unfulfilled. Reject a
fulfilled marker with an unrelated, pending, or mismatching ledger row.
Lose a media reply and restart with the entry changed or removed and
the permission absent. Settle the original public ID with no second
send, and test the case where the channel cannot settle it. Prove that
the liaison's recorded fulfillment after confirmation allows the next
film. Run `cargo test --locked -p song-release -p song-map` with local
stand-ins that work in the package build.

#### Task 3.3: Prove both rollbacks and write the release guide

**Covers:** 1, 2, 3, 4

Update `docs/song-release.md` for the held package, the keeper's nominated
still, and the separate first-film permission and fulfillment. Document
the exact permission file fields, mode and owner, and how the liaison
checks the actual feed ID and current digest against any prior channel
and ledger state before authorizing. After the send, confirm the new
public video against the approved attempt, its journal evidence, and
the ledger before marking fulfillment. Leave other films held if that
confirmation cannot be made. Stop the timer and service while changing the
permission and replace it atomically at mode 0600. A missing file holds
films while the timer can still run ordinary songs. Keep `config.toml`
compatible with the old readers, including the version 1 reader's
`fill = "black"` requirement. Document that a grant, site publication,
and unpark leave the permission separate.

Correct the deployment source in the guide. The service definition lives
in `pentaxis93-nix-config`. Babbie's deployment uses the
`escapewheel-org` input from `weforge-infra` through the input's
`follows`. Record the previous revision and the timer's initial state.
Let an in-flight send finish where possible, then keep the timer and
service stopped and back up the current ledger privately at mode 0600.
Use a persistent user timer mask through a restart, since the timer is
wanted by `timers.target`. Check after boot that it is still held.
Verify the installed revision, unchanged pre-run ledger, absence of an
enabling permission at cutover, and installed `song-release prove` before
restoring the timer. Verify its first completed run and retained upload
state. Include the same timer hold and proof on a rollback.

Document two rollback paths. The deployed version 2 reader
(`d9e7c646`) reuses the current ledger. The version 1 reader
(`90699f3c`) needs the guide's conversion of the current ledger,
preserving confirmed IDs and notices and parking pending records for
inspection. Keep the permission file, the distinct package names, and a
private copy of the pre-rollback ledger. Older readers ignore the
permission. The current uploaded ID and the liaison's fulfilled
permission still agree on return to the new reader. If an upload
cannot be confirmed, keep its existing held or parked state for
inspection. Carry forward the current ledger and the distinct film
package throughout.

Verify: Keep crate tests runnable from the Nix package's Git-less source
with local fixtures and stand-ins. They need no Git, jq, or installed
ffmpeg or ffprobe. Separately run and record a disposable rollback
rehearsal with the new reader, the deployed version 2 reader, and
`90699f3c`. With each older reader, show
the distinct film package waits while the ordinary song still frames and
sends. Prove a version 2 read and rewrite and the documented version 1
conversion using uploaded IDs, notices, parked and pending rows, and a
confirmed film. Exercise a return to the new reader after rollback,
including an intervening ordinary upload. Check the media send counts
and resulting states. Run the full
`flock /var/mnt/scratch/heavy-run.lock bin/check` on Babbie before proposing
the part. The existing still proof is the only synthetic video it needs.

### Part 4: weforge-infra, deploy the film-capable release job held

**Waits on:** Part 3 merged

The pin task begins as soon as the release change is on canonical
escapewheel.org `main`. It can use the completed tests and the release
guide before a casting finishes. The Mayor files the
[delivery task](#part-4-delivery-after-merge) under this part with the
`deploy` label, after the pin task in the chain. Derive puts its numbered
tasks into the build convoy, which merges the pin. The delivery task
starts after that merge and remains open until the host is verified.

**Requirements**

1. Babbie's packaged job comes from the merged part 3 through the
   infrastructure flake and lock. The configuration's standalone pin
   stays independent. The installed package, still proof, and GitHub
   login check work with the same sparse take.
2. Deployment leaves film delivery held and resumes ordinary release
   after the installed checks. Preserve the current ledger across the
   restart. Either supported rollback holds film packages and preserves
   the ordinary release path and confirmed uploads.
3. Before deployment, verify the upload time budget on Babbie against
   the size cap, transfer rate, service deadline, and client write
   timeout. The budget check sends no trial to YouTube.

#### Task 4.1: Pin and prove the release build for Babbie

**Covers:** 1, 3

Read weforge-infra's `AGENTS.md` and `docs/operations.md` sections
on the restart deploy and the guest's pinned services. Read the merged
`docs/song-release.md` in escapewheel.org for the ledger, held upgrade,
and both rollbacks. In weforge-infra's `flake.nix`, set only the
`escapewheel-org` input to the full merged part 3 commit served by the
seed. Regenerate `flake.lock` with
`flock /var/mnt/scratch/heavy-run.lock bin/nix flake lock` on Babbie.
Inspect the revision and the input followed by
`pentaxis93-nix-config`, and leave unrelated input revisions alone.
Commit the pin and lock together. Use the existing
`modules/song-release/package.nix` build and its pinned ffmpeg tools.

Build the package actually selected by the Babbie unit. On Babbie, with
`release_check` set to the task's scratch directory, run:

```sh
flock /var/mnt/scratch/heavy-run.lock bin/nix build --out-link "$release_check/package" \
  .#nixosConfigurations.metal-1.config.microvm.vms.babbie.config.config.pentaxis93.songRelease.package
```

The scratch link roots the candidate through its packaged
`song-release prove`. Remove the link after the proof. Run
`tests/run --check lock-policy github-login-act` and `tests/run --quick`
directly. The runner takes its own lock. The login test exercises the
sparse take with a stand-in executable. The candidate package build and
its proof check the executable and its ffmpeg closure.

At the start of this task, establish with the Mayor an authorized external
transfer endpoint for sustained Babbie egress using disposable bytes.
Proceed with the pin and package checks while that is settled. Measure
rate and stalls on the outbound path and report what the endpoint can
establish about the planned transfer. Confirm the live one-hour service
limit and the client's 120-second per-read and per-write limits. Account
for master and MP4 reads and hashing, the ffprobe frame decode and memory,
intake, earlier due songs, and channel calls and the final reply in the
same run. Bound local costs with available permitted fixtures. A nominal
4 Mbit/s leaves about 24 minutes before overhead at 1 GiB. If the budget
cannot be established or sustained, take that collision to the Mayor before
deployment. A lost reply or service stop after a media send must leave a
pending record to reconcile. The budget check sends no media to YouTube.

Verify: Confirm the source and lock select the merged release, the
candidate wrapper passes `song-release prove`, the login and lock
checks and quick preflight pass, and the measured budget fits one run.
Give the Mayor the checked commit, candidate and rollback revisions,
and measured budget for the delivery task.

### Part 4 delivery after merge

The Mayor owns this deploy task. It delivers the merged weforge-infra
pin, with films held and ordinary release restored after the installed
checks. Run the full `tests/run` directly from merged `main`. Follow
weforge-infra's `docs/operations.md` restart procedure and the checklist
in WeForge Method's `docs/delivery.md` step 2. Schedule this at a later
seam in the work, separate from the January 3 restart.

Just before activation, record the timer's former state. Persistently
mask and stop the user timer with
`systemctl --user mask --now song-release.timer`, verify the hold, and
let any in-flight service finish where possible. With both stopped,
save the current ledger privately at mode 0600. Following the restart,
read the `weforge-restart-confirm` journal and run
`bin/host-reading --standing` to verify the running guest and
escapewheel.org input. With the timer still held, check the deployed
revision, unchanged pre-run ledger, absence of an enabling permission,
and installed `song-release prove`. Remove the temporary mask, restore
the timer's former state, and check the first completed run for an intact
ledger and expected holds. If the candidate fails, follow the applicable
rollback in the release guide and verify that reader before resuming the
timer. Close delivery on the confirmation, host reading, and release job
checks. The liaison brings the first public film to the operator for
separate permission once the checked film is ready.
