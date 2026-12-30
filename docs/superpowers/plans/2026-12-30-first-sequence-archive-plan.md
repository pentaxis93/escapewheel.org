# First sequence archive implementation plan

Date: 2026-12-30

Slug: `first-sequence-archive`

**Spec:** `docs/superpowers/specs/2026-12-30-first-sequence-archive-design.md`

A visitor on a phone can find all thirty finished workings in casting order,
see their faces, hear their songs, and find the stations open for new work.
The [approved design](../specs/2026-12-30-first-sequence-archive-design.md)
holds the exact public wording, the station foot lines, and the five old
insight bookmarks. The city epic labeled `first-sequence-archive` holds the
operator's subsequent wording decisions. Work in order, with one commit per
task. Build each task from the live checkout and its stated acceptance cases.

## Library

How can a generator acquire a new page and change several existing pages in
one release while other entries continue to publish from the same branch?
The library was read. The two passages are in `pentaxis93-library: citations/escapewheel.org/2026-12-30-first-sequence-archive-plan.md`.
The record lists no corrections. The
[design's reading](../specs/2026-12-30-first-sequence-archive-design.md#library)
also holds the basis for keeping one record of station membership.

### Part 1: escapewheel.org, archive machinery and publication procedure

**Waits on:** nothing

The implementation merges with `site/copy/first-sequence.md` absent. The
normal build, including publication from canonical `main`, keeps serving the
ordinary Wheel. Ormer, Libation, Research, and other changes can publish as
they land. The build owns the machinery, tests, and lasting records. The
archive's publisher owns the introduction and the editorial edits, together
in one later patch. Using the introduction as the sole switch keeps release
state in the same commit as the page it releases (library record, 1 and 2).

At the planning base `4f8cdbb3`, #27 and #30 are missing, the section for
faces apart is still “Station not yet known,” and the optional offer tests
are present. The Research plan on `main` already calls for changes to menus,
feeds, and discovery. Check the landed sources when integrating each patch.
Keep the Research group and the footer's Feed link, and preserve both feeds.
Libation's release owns Everyday carry, the changes to Unison, and the
welcome exclusion. Preserve those changes and the old Wheel fragment when
they land. The work here can be built and merged before any of those releases.

**Requirements**

1. The optional checked introduction activates exactly #1 through #30, with
   positive unique Thread numbers across all entries. The same inputs without
   an introduction keep the ordinary Wheel's pages, addresses, and behavior.
   A malformed introduction or a missing first number cannot produce a
   partial archive.
2. The archive and its twin give one ordered list of entries, faces, and songs,
   with two links to Everyday carry. The menu, Wheel indexes, and discovery
   point to it when present. The layout, including the welcome player and
   wrapped header, works at 390 CSS pixels in both themes.
3. Keep the historical station lists. The dial, key, directory, ledgers,
   cards, and station pages show current occupancy and agree in both editions.
   The eleven cleared stations name old workings only at the foot of the
   station page. The archive carries the five insights with their IDs and
   evidence. The two `#workings` bookmarks survive and the five displaced
   insight bookmarks still open their original pages.
4. Keep every working's historical placement, content, media, share card,
   Atom identity and dates, and working address. Separate the face and song
   walks and chords by sequence. Mark the archived entries and the archived
   selections on the welcome, keep Libation excluded from both home slots,
   and preserve The First Turn.
5. Keep the build independent of the two publications and the seven wording
   decisions. Publish the archive only when both entries are live and every
   changed public line has its approval. Verify the real thirty locally and
   on the live site, and keep the before and after evidence with the feature.

#### Task 1.1: Read the archive introduction and derive current occupancy

**Covers:** 1, 3

The site must be able to publish today's Wheel while the archive is prepared.
In `tools/site/src/{source,check,render,destination}.rs`, keep the full checked
collection and Map memberships. The first sequence is the positive Thread
range 1–30 when `site/copy/first-sequence.md` is present. Start the new one at
#31. Define the boundary once and give renderers and destination projection
the same membership test. An absent introduction keeps the existing behavior.
Production sources in this task leave the file absent.

- At the existing optional page-copy reader and `check::texts`/`check::check`
  boundaries, read the introduction once for a checked build. Treat a missing
  file as absence and an unreadable or empty file as an error. Reuse the
  site's checked Markdown form and voice treatment for page copy. Reject a
  level-one heading or a repeated page title. Check completeness in
  `check::thread` alongside its positive/unique checks. Require every number
  through 30 even if the collection's maximum is lower or already higher.
  Keep the existing gap notice for later numbers. Carry the checked copy with
  `Checked`, using the one presence decision throughout.
- `destination::resolve` and `project_domain` already join entries and Map
  membership. Retain the full membership for `DestinationKind::Working` and
  the current faces for `StationFacts` and the domain's published-face count.
  Give the HTML and twin station cells, ledgers, directory, and dial the
  same current selection, in the existing station order. Follow all callers
  of `entries_of`, `stationed`, `stands`, and `latest` in `render.rs`. Include
  the dial in The five domains and the directory on the 404 page. Use full
  history for entry and feed chords until the sequence split, and for an old
  entry's place, card sign, and the Thread. Keep the prayer manifest,
  `source::wheel_order`, and starter-kit album selection on the full records.
  Use the existing empty cell and preserve its name, number, line, and
  destination as well as passes, seeds, wishes, and anchors.
- Select current faces before making ticks, counts, or the latest stationary
  result. New faces set the hand and the directory by Thread. An answer to a
  current face can contribute to the last stationed working as before, and
  an answer to an old face cannot bring that face back. Suppress the hand,
  the dial key's latest line, the Wheel twin's latest line, and the directory's
  Hub fallback until a new stationed face exists. The key shows only marks
  present. Once the hand exists, the key and twin may name a later working
  apart, using the `apart.toml` heading in parentheses. A later answer to an
  old face gives only number and name there. Keep the original lowercase
  apart fallback for the ordinary Wheel with its original heading. The Hub
  page gains no latest line. During development retain the existing key
  wording for the empty tick. The publisher applies the approved wording.

Verify: `cargo test -p site --lib --test check --test render --test answering`
passes. Cover missing #1, a missing interior number with a later entry,
duplicate and zero numbers, a later gap notice, and invalid, empty, unreadable,
heading-bearing, and title-repeating introduction copy. Use a smaller range
in tests of the selection internals and keep 30 fixed at the actual source
boundary. Exercise interleaved Map order, an old face and a later answer to
it, a new unstationed entry before any new stationed face, the first two new
faces at an old station, an answer to a new face, and publication order
different from Thread order. Check current station and domain destinations,
dial ticks, latest lines and counts, and each working's original place.
`tools/site/tests/common/mod.rs` must omit the introduction from the small
Wheel it copies. Give `tools/test/chord-site.sh` the same omission. Keep both
fixtures capable of proving ordinary behavior after the introduction lands.
Commit the checked boundary and the current station projection.

#### Task 1.2: Give the archive its page and routes

**Covers:** 1, 2

A phone visitor should reach the whole first sequence from The Wheel or the
menu and play its songs in place. In `tools/site/src/{render,check}.rs`, use
the optional checked `site/copy/first-sequence.md` and the set of Thread #1–30
from the full collection. Keep the actual introduction absent from main
until release and use made-up copy in tests. Use the title “The first sequence”.
Derive the plain text for the page description, share description, and
`llms.txt` from the checked file, so an introduction edit updates them together.

- At `/wheel/first-sequence/`, render one ordered list in Thread order. Link
  the number and name to the entry, and the live small face to the same entry.
  Give each song its title and native player, reusing `home_song`, the existing
  pause-on-other-play script, `preload="none"`, and visible-dial scheduling.
  Omit compact entry lines and station names. #10 Unison and #27 Libation
  show “Everyday carry,” linked to the Wheel section by `apart.heading` and
  `source::anchor`. Use the source's actual membership for the section link.
  Keep the list inside navigation for `text_of` and leave the introduction
  and insights as searchable body text. The twin shares the selection and
  order, links to the entry twins, gives each kept face its Full screen link
  under `/faces/`, and links song titles directly to their audio. Link back
  to The Wheel and on to The Thread with those existing labels.
- Reserve `first-sequence` among the domain slugs. Register the page and twin
  with `Frame::twins` and the existing paired-page emitter, sitemap, search,
  Statistics, glossary uses, and `llms.txt`. Share the existing site card.
  Use that title and checked copy for discovery. Insert the link beside
  The Wheel in the header, beside The Thread in the footer's Wheel
  group, and among the indexes on the Wheel and its twin. Use presence in
  `Frame::twins` to admit the links. A visitor on the archive sees only its
  own link marked current in each menu. Keep the four fixed `NAV` links
  without the archive. Keep Research and Feed where present.
- In `design/components/10-frame.css`, scope header wrapping to the menu that
  contains the archive link. Let whole links wrap left-aligned without the
  negative block margins and retain space between padded touch targets. Let
  a narrow archive row stack the player. Keep the ordinary CSS bundle and
  the existing asset pipeline and player scripts.

Verify: `cargo test -p site --lib --test check --test render --test links`
passes. Compare HTML and Markdown order, destinations, title, player and
audio counts, and the two section links. Check current nav marks, sitemap,
search, Statistics, and `llms.txt`. Change test copy and check that descriptions
and discovery follow it. Check the inactive menu as well. Use the local
serving and browser helpers in `tools/frames/test-site.mjs` for 390 × 844
and 360 × 640 trials in both themes. Check
touch and keyboard focus, horizontal overflow, link wrapping, the bottom of
`.latest audio` within the first screen, pause-on-other-play with the existing
silent fixture, and a dial drawing as the last row enters view. The complete
real archive runs these checks at publication. Commit the page and its routes.

#### Task 1.3: Keep old station names and insights at their new homes

**Covers:** 3, 4

A visitor at a station should see its present workings, then one historical
line. A visitor who follows that line can read the original insights at
`/wheel/first-sequence/`. Work in `tools/site/src/{render,insight_page,insight}.rs`.
Use the checked optional introduction and the same #1–30 membership as the
archive. Keep the full station lists, entry data, and each `site/insights/`
file. Leave the two authored Workings sections in `site/wheel/0-hub.toml`
for the publication patch, when their removal and the generated lines can
take effect together.

- In `station_page`, share the data for the current Workings listing and the
  historical foot line across HTML and the twin. Former faces go in Thread
  order after the body, current workings and current insights, before path
  navigation. Use “From the first sequence:” and the names of the former
  workings, reproducing the eleven lines under “Approved wording” in the
  [approved spec](../specs/2026-12-30-first-sequence-archive-design.md#approved-wording).
  Link the archive phrase and each name to its page. Respect the station
  primer's existing rule for a working it already links. With the archive
  active, the authored heading owns the `workings` ID if present. Otherwise
  give it to the generated current heading, or to the foot line if there is
  no current heading. Without the archive, preserve existing Workings markup
  and IDs. Verify the Markdown rendering as well as the raw twin.
- Use the insight's raising casting to place it. Continue to validate standing,
  evidence and original homes on the full records. Reuse `insight_page::section`
  and its full-record rendering for the archive, in existing date and ID order.
  Include the original IDs, tests, links, standing, and glossary uses. Filter
  both full insights and station pointers in the ordinary sections. A current
  insight renders at its Map home. A station with none has no empty Insights
  heading. Update internal links to the new fragments in both editions, from
  their current call sites. Render the old pages at their original paths.
  The five displaced bookmarks lose their landing place under ADR 0048.
  Add no replacement anchors, pointers, or redirects for those fragments.

Verify: `cargo test -p site --lib --test render --test insights --test links`
passes. Use small test records to prove current and former faces, and a
current insight, an archived insight, and a removed station pointer. Check
both `#workings` destinations with zero and one current face, and a primer
which owns the heading itself. In the full cutover comparison check all
eleven foot lines, Sources in both locked primers, each new insight fragment,
and the five original page destinations. Commit the station and insight
presentation changes.

#### Task 1.4: Keep entries, walks, feed items, and the welcome in context

**Covers:** 2, 4

An old entry still tells where it was cast and follows the old path. A new
entry starts a separate path. A visitor can still play a song from the
welcome before #31 appears. Work in `tools/site/src/render.rs` and reuse
`door.rs` and the existing welcome selection where it fits. Activate this
behavior with the same checked introduction, and use Thread membership in
both editions. Keep public entry and welcome source copy unchanged before
the publication patch.

- In `entry_page` and `twin::entry`, add the approved “From the first sequence.”
  near the title for #1–30, with “the first sequence” linked. Preserve the
  historical place and the existing sources, tags, face page, poetry, lyrics,
  and Field notes. Partition the full Map-ordered walk from `walked` by
  sequence before looking up neighbors or the next eligible song. Keep
  unstationed faces and answers off both walks. An answer has no previous or
  next face, and gets Next song only when its pictured face has a place in
  the answer's own walk. Neither walk wraps or bridges the boundary.
- Select the same-sequence chord for an entry and the corresponding Atom
  chord projection in `chord_line`, keeping the feed's existing publication-day
  rule inside that set. Preserve the Atom item title, ID, enclosure, ordering,
  original publication and update instants, and content independent of the
  chord. Keep the card inputs, including historical sign and the home opening
  heading, and the face, prayer, tags, Installation, and Approaches consumers
  on the full records. Keep Everyday carry independent of station occupancy.
- Choose the feature and More workings from the same welcome candidates, in
  published day and then Thread order. Use the Libation exclusion at the
  candidate boundary when it lands. With the archive present and no later
  working, use the newest eligible old face with a song and the next three
  eligible songs. As soon as a new working is published,
  feature the latest eligible new working even if silent. Draw earlier songs
  from all eligible entries, excluding the feature. Mark an archived feature
  after the audio control inside `section.latest`. Mark an archived earlier
  card after the summary inside `.home-card-copy`. Give those marks their own
  archive link and keep the same order and links in the twin. Keep the offer
  links, checkout, and behavior as they stand.

Verify: `cargo test -p site --lib --test render --test answering` passes.
Exercise both ends of each walk, silent entries between songs, an answer on
each side of the sequence boundary, current chords at an old station, and
a publication day that differs from Thread order. With #31 at Banishing,
Azimuth still leads to Panthera and its Next song still leads to Marrow.
Use small equivalent records before those real assertions can run. Check the
two home selections with no new working and with a later silent working.
In `tools/site/tests/render.rs`, update the real-repository test
`the_welcome_offers_the_latest_working_then_three_earlier_songs` to compute the
four expected welcome entries from eligible publications and the archive
state, separately from the complete feed. Include a latest publication that
the active archive's welcome skips. Check the archived link near the entry
title and the distinct welcome links in both editions. Compare Atom ID,
dates, and enclosures across the change. Commit the entry and welcome
presentation and the two walks.

#### Task 1.5: Prove the dormant merge and record the cutover

**Covers:** 1, 2, 3, 4, 5

This task makes the code ready to merge while unrelated publications continue.
The archive publisher will need a reproducible procedure and evidence of the
exact content that went up. Update `docs/site.md` around The Thread, stations,
order, and publishing, and `docs/new-entry.md` around station registration,
numbering, and publication. Record the new architecture as the next free ADR
with its README index entry. Add dated amendments and links beside the
affected rules in ADRs 0008 and 0013 (chords and station membership), 0019 and
0027 (the welcome and navigation), 0034 (dial, Thread, and walks), 0048
(insight placement), and 0049 (the two primers). Attribute the operator's
December 30 decisions with their recorded reasons, and distinguish the
implementation choices. Keep ADRs 0014, 0021, 0036, and 0047 in force for
the existing truth, asset, correction, and answer identity rules. State how
`main` serves the ordinary Wheel until the later content patch and how to
compare the live cutover. Record that #31's editor brings back the last
sentence of the archive introduction for approval before it becomes stale.
The README's readership copy describing the released thirty belongs to the
publication patch.

- Reconcile against the current canonical `main`. Review Research's live or
  pending integration at the menu, feed, search, `llms.txt`, and emitter
  call sites, and preserve its routes and Feed link. Read the actual settled
  welcome exclusion and apart section when Libation lands. Treat conflicts
  as integration work where the outcomes can coexist. This merge needs
  neither entry nor the seven wordings. Keep all source edits that change
  current public wording out of the implementation patch, including the
  introduction, primer deletions, welcome and essay edits, and glossary and
  description replacements. Check the committed tree for that condition.
- In `tools/frames/test-site.mjs`, distinguish genuinely archive-dependent
  expectations from the established ordinary Wheel checks. Keep chord,
  three-face phone layout, both themes, the 360-pixel cases, and the optional
  offer example. Check header rows, domain links, and the station list versus
  ledger. At phone width compare the production Hub's displayed faces to
  current occupancy, including an empty Hub. Keep the occupied-station
  containment and three-face checks in the chord fixture. Match the welcome's
  player counts to its selected entries, including a future silent feature,
  and exercise playback on a fixture with audio. Keep each working's link
  back to its historical station or place apart. Let the archive-aware tests
  run when the archive is present. Exercise the active render sections with
  the existing small fixtures and test-local range cases.

Verify: run `/var/mnt/scratch/site-lock/site-run.sh first-sequence-archive bin/check`
from the candidate checkout. Compare its `target/check-a` to one render made
with the integration base's own renderer under the same lock and toolchain,
with the introduction absent from both. Account for the expected stylesheet hash
change in the asset map and links. Treat any remaining archive-caused delta
in public output as a regression and prove the inactive browser layout is
unchanged. Record the base, candidate,
commands, and results. Commit the lasting records and integration checks.
The inactive implementation goes to review and merge. The publication
procedure in `docs/superpowers/plans/2026-12-30-first-sequence-archive-plan.md`
holds the real-data checks the publisher performs. The Mayor keeps the
feature open until the cutover is verified live.

## Publication of the first sequence

This is the publisher's procedure after the implementation has merged. The
city's publication hand takes it up once Ormer and Libation are live and the
liaison has recorded every wording approval on the epic. The ordinary Wheel
can continue publishing while this waits. December 31 is no deadline, and
the operator approved publication without a preview gate.

1. Start from the latest canonical `main` and the `pages` revision immediately
   before cutover. Record the corresponding served baseline. Confirm the
   entries for #1–30, including Ormer #30 and Libation #27, and the publication
   months and eighteen songs from actual entry metadata and the live feed.
   Check the live Everyday carry heading, both entries, the old section
   anchor, and the welcome exclusion in both slots. If Libation's release
   has left a gap in its part of the design, bring the live evidence to the
   Mayor before activation. Read the prose across the affected site, including
   the essays, Method, glossary, copy pages, descriptions, and `llms.txt`.
   Send any further wording needs together to the liaison for approval. Give
   the liaison the facts if a count or date differs from approved copy, or if
   a new casting is already live and the closing sentence needs revisiting.
2. Prepare one activation patch. Add `site/copy/first-sequence.md` with the
   approved introduction verbatim. Remove only the two authored Workings
   sections in `site/wheel/0-hub.toml`, keeping Sources and all other words.
   Apply the approved welcome lines in `site/copy/door.md`, the two “The open
   window” sentences in `site/copy/philosophy.md`, and the approved paragraphs
   in `README.md`. Preserve the existing links and emphasis. Make the seven
   approved changes at their recorded places: the dial key and Wheel's
   description, both `llms.txt` descriptions in `tools/site/src/render.rs`,
   Station and Somatic voltage in `site/glossary.toml`, and the Hub example
   under “The five domains” in `site/copy/philosophy.md`. Take their text from
   the latest applicable decisions on the epic. Keep the glossary's Working
   and the approved sentence about #31. Keep Unison's changes from Libation.
   Compare the working tree and the rendered words, including the twins,
   previews, and `llms.txt`, to those decisions. Where `tools/site/tests/render.rs`
   expects the replaced dial-key or discovery prose, keep checks of which
   marks and links appear and compare the public words in the reviewed render.
   All conditions must hold before this patch reaches `main`, which can be
   published by another session.
3. Run the full repository checks with the same site lock. Render the real
   thirty and compare to the baseline. Compare the list, dates, and eighteen
   players to the entries and twins. Check 390 × 844 and 360 pixels in both
   themes, with keyboard and touch, and exercise the test cases from Tasks
   1.1–1.4 with the real pages wherever they have a counterpart. Check the
   archive's discovery and both menus, the dial and all eleven stations and
   their historical lines, both essays, Everyday carry, insight text and
   standing, and The First Turn. Compare the old entry bodies and both
   primers to the immediate pre-archive sources. Check every old route and
   fragment, including earlier numeric addresses, both editions, the two
   `#workings` bookmarks, and the five allowed lost insight landing places.
   Compare entry and feed identities, dates, file paths and card links, face
   resources, and prayer manifest. Resolve any changed existing card address
   before release, and retain any old image at its old URL if a new image
   must be added. If `main` or the published baseline moves before the
   activation merge, recheck the affected comparisons on the new base.
4. Carry the reviewed activation patch through Radicle. If another publish
   has already carried that commit to the site, verify it there. Otherwise
   publish from the seed's clean canonical `main` with `target/bin/site publish`
   under [the site's publication rules](../../site.md#publishing). Verify the
   new revision from the served site. Repeat the path and fragment comparisons
   against what the server serves. At 390 pixels check the welcome and its
   player, all thirty entries and their media references, the eleven open
   stations, the relocated insights, Everyday carry, both essays, the menu,
   and the sale. Compare audio URLs and served sizes to the entries. Test
   playback with the authorized kept media and the local rendering as well as
   the browser fixture. Keep the before and after evidence with the feature,
   including the baseline, activation and served commits, commands, results,
   and the five fragment exceptions. Close the feature when the live outcome
   is verified.
