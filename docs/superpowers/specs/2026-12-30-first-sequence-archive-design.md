# Keep the first thirty workings together and open the stations for the next casting

Date: 2026-12-30
Slug: first-sequence-archive
Home: escapewheel.org
Status: In-city design by gpt-6.3-astra, revised after review by gemini-4-neon-high on December 30. Submitted for design approval. Publication requires approved wording and both entries live. Approved by the liaison on 2026-12-30 at dc2acef005d7c382895da95904cd292ba10f31b9

Sources in escapewheel.org are at `acc97060438dce60657bfd6f51ef204cb552f124`,
with the published tree at `c6b7d85785b398a0ac34b905a898b89589397ca7` and
the offer-tests change now on main at `4f8cdbb35822f1a03e4499673fd4cce1bce46e34`.
The derivation method is at `f91be1961439cc488b3466efa2f0c3664be91662`.
Repository claims beyond those sources are marked unverified.

## Intent

A visitor who remembers Marrow can still open its entry, play its song,
and see what else was cast at Strength. A visitor who opens Strength sees
the three wishes of its primer and, at the foot, the three earlier workings.
When a new face comes to Strength, it will stand there on its own.

The distinction is between where a face was cast and what a station holds
today. The Thread already numbers each working for good. The smallest
change is to read that number when showing a station and to gather the
first thirty on a page of their own. The Thread keeps growing. The first
sequence ends with Ormer.

This takes for granted that the reader wants the actual faces and songs,
that an old bookmark should still lead to its subject, and that the Wheel
can show an open station as it already does. Its name, number, words, and
link remain useful before a new face arrives. No new state of the craft
or recurring procedure for archiving sequences is assumed.

## Decided and proposed

### Decided by the operator before this session

On December 30, 2026, at 10:37 UTC, the operator gave priority to keeping
the completed sequence and making room for the next one. At 10:54 UTC
they approved the following together, with the exact words below, for
publication as ready without a preview. The liaison recorded that approval
in the brief. No separate reasons were given for the individual choices.

- Keep #1 through #30, Salt & Void through Ormer, together on one page
  in casting order. Show each face and each song it has. A visitor can
  reach the page from the Wheel and the menu. Start the new sequence at
  #31 and never reuse a number.
- Keep every entry, face, song, feed item, share card, and working address.
  Mark each old entry near its head. Leave its text, wish, lyrics, and
  Field notes word for word, apart from the approved Unison sentences.
- Clear stations № 0 through № 9 and № 19 on the dial, the Hub, the
  cards, and the station pages. Each station names its former workings
  only in one line at the foot. At Banishing and Strength that replaces
  the whole Workings section. The rest of both primers stays word for word.
- Move the old faces’ insights unchanged to the first sequence. This
  supersedes the December 23 placement decision in ADR 0048 for those
  insights alone. The earlier rule continues for insights from #31 on.
  No separate reason for the earlier placement is recorded here.
- Keep a named first-sequence face and song on the home page until the
  first new working appears. Mark earlier cards too. Keep The First Turn
  on sale unchanged. All of this must read well at 390 CSS pixels.
- Keep Everyday carry on the Wheel with Unison and Libation, open to
  additions. Libation’s publication owns that section and Unison’s edits.
  Both Libation and Ormer must be live before the archive goes live.

Two earlier decisions still apply. On December 15 the operator required
navigation with each new kind of page because readers learn the Wheel’s
structure by moving through it (ADR 0027). On December 20 at 17:20 UTC
they excluded Libation from the welcome’s feature and earlier songs.
The reason is not given here.

### Decided by the operator in this session

None.

### Proposed by this design

Use the Thread to distinguish past from current in the existing records.
Put the page at `/wheel/first-sequence/`. Keep historical links from entries,
including their chords and the walk from face to face within each sequence.
Keep the five insight IDs at their new home. Old bookmarks still open
the original pages under ADR 0048.

## Design

### One record of each casting

In `site/wheel/0-hub.toml`, keep the station lists of faces in casting order.
Keep the separate record for faces without a station. Removing names would
break the one-place check in `tools/site/src/check.rs`, the order of the
prayer wheel in `source::wheel_order`, and the selection of tracks in
`tools/starter-kit/src/album.rs`. Copying those names into another list
would give the next editor two lists to reconcile (library record, 1 and 2).

Let the archive’s own introduction in `site/copy/first-sequence.md` bring
the page into the build. With that file present, the first sequence is
exactly the entries whose Thread numbers run from 1 through 30. Put the
boundary in one place in the site tool. Use it for every selection below.
Check the introduction’s voice and include it when present in the page
copy checks in `check.rs`. Its Markdown must render, with no level-one
heading or repetition of the page title.

A missing file means an ordinary Wheel without an archive, as in the
small invented Wheels in the tests. An unreadable or empty file is an
error. The repository’s own render must show the archive.

With the archive present, require all thirty distinct numbers. Keep the
existing positive, unique Thread check across the entire collection and
its notices for later gaps. A publication date, a count of rows, or the
first thirty entries in Map order would all give the wrong rule. The
checkout has 28 entries and 16 songs, with #27 and #30 absent. Do not
ship a partial archive or invent entries to fill the holes.

| Reader | What it sees |
| --- | --- |
| The Thread, entry places, tags, Installation, Approaches, feed, share cards, and prayer wheel | All existing records in their established orders, with their original station relationships or Everyday carry. |
| Previous and next faces and Next song | Stationed faces in Map order within the entry’s sequence. A song walk skips silent faces. |
| The archive and each station’s closing line | Workings #1 through #30 in Thread order. Each closing line lists only the corresponding station’s earlier faces. |
| Dial, directory, Hub and other domain ledgers, station cards and domain counts, and each station’s current Workings | Only new faces at their stations. A chord appears with the second new face. |
| A face’s own Chord and the chord in a feed item | Siblings at that station in the face’s own sequence. Retain the feed’s existing publication-day rule within that set. |

Resolve station membership once from the full records. In particular,
`destination.rs` needs the historical place for a working but the current
faces for a station card and the current count for a domain. Use the same
selection for HTML and Markdown. Apply it before counting, finding the
last casting, or asking whether a list is empty. The checked entries are
in Map order with the unstationed last. A Thread cutoff cannot slice that
array in two.

Filter the walk before looking up neighbors. If #31 is at Banishing,
#24 Azimuth still leads to #2 Panthera. The new face starts a walk of
its own. Neither walk wraps or bridges into the other.

An answering song keeps its own number and its link to the face it answers
(ADR 0047). Answers stay off both walks and have no adjacent faces. An
answer gets Next song from the face it pictures only if that face occurs
in the answer’s sequence walk. A station shows an answer under a current
face as before. An answer to an archived face would still have its own
entry, Thread position, and feed item. It cannot restore that face to the
dial or ledger. Count only answers whose face is current when finding
the last stationed working.

### The visitor’s route

Show **The first sequence** beside The Wheel in the header, beside The
Thread in the footer’s Wheel group, and among the indexes on the Wheel
and its twin. Include it only when the page exists, using the same
`frame.twins.contains` test as the footer indexes. Keep the four fixed
`NAV` links on sites without it. On the archive itself, only its own
link in each menu has `aria-current="page"`. The Wheel takes no current
mark there. Give the archive links back to The Wheel and on to The
Thread, using those labels alone.

On a narrow screen let the header wrap left-aligned between whole
links. Remove the negative block margins on header links in
`10-frame.css` and leave space between rows of padded touch targets.
Keep the whole featured player in view on a 390 by 844 pixel screen.

Register the path with the other Wheel indexes, including the reserved
domain slug, Markdown twin, sitemap, search, Statistics, and `llms.txt`.
Use the title and approved introduction for descriptive text and the
existing site card for sharing. No new invitation is needed.

After the introduction, show one ordered list. Link the number and
name together to the entry and the live small dial to that same entry.
Omit the compact entry lines and the station names. Link the two
`Everyday carry` labels to the Wheel section, using `apart.heading`
and its `source::anchor` fragment. Where a song exists, give its title
and player. Reuse the home page’s native audio controls with no preload
and its pause-on-other-play behavior. Keep the scheduling of visible
dials. A narrow row can stack its player below the name and face.

The twin gives the same order and labels. Link the number and name to
the entry’s `index.md`, use the existing Full screen link for the face
at `/faces/<face>/`, and link song titles directly to the audio. Follow
the list with the insights in both editions. As on The Thread, put the
list in a navigation element so `text_of` keeps the introduction and
insights searchable without indexing all the names and songs again.

On each of the thirty entries link “the first sequence” in the approved
line near the title. Preserve the existing place and navigation as the
context of that casting. This is page navigation, so no change to the
entry’s text, correction date, feed identity, publication instant, or
update instant follows (ADRs 0014 and 0036). Keep the inputs used to draw
each card, including the historical sign and the home page’s opening
heading. Its address depends on its bytes. If a render changes any
existing card address, resolve the difference before publication. Keep
the old image at the old path even if a new image must be added.

### When the stations clear

Use the existing unoccupied cell, with its number, linked name where a
page exists, and line. Keep each pass, primer, source link, wish, station
anchor, and seed. Old faces contribute no thumbnails, counts, names,
made ticks, or chord marks here. The dial key describes only marks
present. The liaison confirmed on December 30 that the hand and both
latest lines go away until a new stationed working appears. That includes
the fallback in the Hub’s row on the Wheel and the line in the Wheel’s
twin. There is no separate latest line on the Hub page.

Once the first new stationed face appears, resume the latest rules for
the new sequence. The hand and directory follow the latest stationed
working by Thread. If the newest working stands apart, use the actual
heading from `apart.toml` in parentheses in the key and twin, for example
`(Everyday carry)`. Keep the old lowercase fallback for the existing
Wheel without an archive and its original heading. The directory can
use “Latest working at a station.”

An answer to an old face takes no hand or new station placement. If it
is latest, give only its number and name in the key when the hand is
present. Leave the hand pointing to the last current stationed working.

In the two locked primers remove only the authored Workings section up
to the next heading, leaving Sources intact. At all eleven stations place
the approved line after the body, current workings, and any current
insights, before the path navigation. Link each name to its entry and
“the first sequence” to the archive. For `#workings` use one rule in
both editions. An authored heading owns the ID if present. Otherwise
give it to the generated Workings heading, or to the closing line if
there are no current workings. That keeps the former primer bookmarks
useful as a station fills. Preserve the existing rule against repeating a
working already linked in a primer. Any new working gets its ordinary
listing above the historical line.

### Where an insight goes

Keep each file under `site/insights/` unchanged. The casting that raised
an insight establishes which sequence it belongs to. All five records
here name Gossamer. Two stand at Prāṇa and three in the Hub’s first pass.
Continue to validate stations, evidence, and standing against the full
collection. Render the old records once, in the existing date and ID
order, on the archive with their IDs, evidence links, tests, and standing.
Include the archive when gathering glossary uses. Filter these records
out of the ordinary sections **and** their pointers from stations. The
existing `insight_page::section` selects pointers separately. Changing
the home alone would leave the old statements on the stations.

On December 30 the liaison read the address decision in light of the
one-line limit on stations. As in ADR 0048, a bookmark to one of the
five displaced statements opens the old page and loses its place on
it. Add no links or redirects there for those fragments. The menu and
Prāṇa’s closing line lead to the archive. Point internal references to
the new fragments, including in the twins. Preserve the old Wheel
bookmark `/wheel/#station-not-yet-known` for Everyday carry. Check how
Libation handles that alias [unverified] before adding anything.

### The welcome

Apply the established Libation exclusion before either selection. While
there is no new working, feature the most recently published eligible
first-sequence face with a song. Use published day and then Thread number
as the existing welcome does. The next three eligible songs supply More
workings. Put the approved line after the player in the feature and
after the summary in each old card, within its copy. Link “the first
sequence” to the archive separately from the entry link. Keep this
order and these links in the twin.

Once a new working is published, feature the latest eligible new working
even if it has no song. Keep drawing earlier songs from the whole eligible
collection, excluding the feature. Mark only those from the first sequence.
The Atom feed keeps its own complete publication order throughout.

### Approved wording

These are the operator’s December 30 texts. Keep the existing links and
emphasis where the passages carry them. The station names below identify
the pages. Only the words following each station name go in its line.
Use “From the first sequence.” on entries and on the welcome as specified
above. On the archive the label for #10 Unison and #27 Libation is
`Everyday carry`.

Title: The first sequence

> Thirty workings, from Salt & Void to Ormer, published in November and December 2026. Eighteen of them have songs. They stand here in the order they were cast, each with the number it keeps. The next casting opens a new sequence at #31.

> From the first sequence.

**Station pages**

- Banishing: From the first sequence: Salt & Void, Isobar, Azimuth.
- Strength: From the first sequence: Panthera, Marrow, Quick.
- Prāṇa: From the first sequence: Tide Basin, Diastole, Gossamer.
- Apāna: From the first sequence: Nadir, Efflux, Cradle.
- Samāna: From the first sequence: Athanor, Tincture, Tryst.
- Udāna: From the first sequence: Thermal, Camber, Tact.
- Vyāna: From the first sequence: Perfusion, Sinew, Ormer.
- Calcination: From the first sequence: Datum Zero, Calx.
- Dissolution: From the first sequence: Meniscus, Lamina.
- Separation: From the first sequence: Cupel, Interval.
- Suññatā: From the first sequence: Diaphane.

**Home page, Stations and The four Quarters**

> How many ways are there to wish for strength? One wish asks for divine strength poured within. Another asks for strength welling from within, and a third for the living body strong. The three share a place on the Wheel, a *station* called Strength.

> What might you do with strength like that?

**Chora, Zoe, and the Braid, under The open window**

> In the first sequence, one wish at station zero, Banishing, was *CLEAN ATMOSPHERE*. It took the form of a watch face called Isobar and a folk ballad, *After the Squall*.

> At station one, Strength, one wish was *ANIMAL VITALITY*. The watch face is Marrow.

**README, under The entries**

> Several workings can share a station.

> The first sequence is complete, with 30 workings from Salt & Void to Ormer. Eighteen of them have songs, free to hear beside the faces.

In the README end the first paragraph at “Several workings can share
a station.” In the next keep “A working's page is its *entry*.” followed
immediately by the existing sentence beginning “Each entry shows”.
Close the paragraph with the two approved sentences beginning “The first
sequence is complete”. This removes the old counts and Unison claim.
Retain the song links in The open window. The separate passage in The
five domains is the last of the following seven.

### Words still to come

These are the current lines on December 30, **none of them replacement
copy**. No new text for these seven places has been approved. The
liaison’s suggestions remain proposals. The operator’s approved words
will be on the first-sequence-archive epic. Check that record before
setting these lines and do not publish without it.

1. Dial key on `/wheel/`, `tools/site/src/render.rs` near 2900 —
   “A station still to come”
2. Page and sharing description of `/wheel/`, same file near 5528 —
   “A map of the Wheel's five domains, the Hub at the center and the
   Quarters round it, each leading to its page, which holds its stations
   and faces.”
3. Welcome description in `/llms.txt`, same file near 4539 —
   “the latest working and ways into the collection”
4. The Wheel description in `/llms.txt`, same place —
   “a map of the Wheel's five domains, each leading to its page of
   stations and faces”
5. Station in `site/glossary.toml`, line 1658 — “One place in the
   Wheel's sequence. It holds one archetype, under its tradition's name,
   and the faces cast there. Its number, as № 7, is its place in the
   Wheel's present order and moves with it. Its address is made from its
   name.”
6. Somatic voltage in `site/glossary.toml`, line 1615 — “The charge the
   body is given at the Hub's apex, where Strength, Panthera's working,
   stands for Zoe.”
7. The five domains, `site/copy/philosophy.md`, lines 79–80 —
   “Two wishes at the [Hub](/wheel/hub/), the center of the Wheel, are
   *CLEAN ATMOSPHERE* and *ANIMAL VITALITY*.”

The liaison kept the glossary’s Working unchanged and confirmed the
approved sentence about #31 for this release. On December 30 the liaison
confirmed that the seven wordings hold publication alone. The layout and
behavior can be settled while the operator considers the words.

## Tests

Use the repository’s real Wheel to prove the cutover and an invented
Wheel to exercise both sides of the boundary. Keep the existing examples
that have no archive, including the Rust fixtures in
`tools/site/tests/common/mod.rs` and the browser fixture built by
`tools/test/chord-site.sh`. Both copy site files and must omit the new
introduction unless the test supplies it. Exercise selection and completeness
with a smaller boundary in unit tests. Keep the production cutoff fixed
at 30 and run full render and browser checks with the real thirty.
This lets tests vary membership without maintaining thirty invented
watch packages.

- Detect a missing first number even with a later entry present, a reused
  first-sequence number, empty or unreadable copy, invalid Markdown,
  a level-one heading, and a repeated title. A missing #31 with #32
  published still gives notice. Prove a different publication order
  cannot change the archive order or the hand.
- Compare the archive list against the entries in both editions, including
  the two outside stations. Count faces and songs, follow the entry and
  audio links, and play two tracks in succession. Scroll to the last dial
  and check that it draws. Verify the archive’s search result, glossary
  links, Statistics row, sitemap entry, twin, and routes in and out.
  Look for insight text in the archive’s search record and for absence
  of names and song titles found only in the list.
- Check every formerly occupied station against the dial, key, directory,
  cards, ledgers, and twins. Only the closing line names earlier faces.
  Compare the primers outside the removed sections and all old entry
  bodies with the immediate pre-archive sources. Compare insight text and
  standing. Check one full copy with the same ID at the new location
  and no old pointers. Follow all five old bookmarks to their original
  pages. Check both former `#workings` bookmarks before and after a new
  face, including a check for duplicate IDs.
- Add a new face to a formerly occupied station. It alone appears, with
  the correct hand, latest links, and counts. Add a sibling and check
  the chord within its sequence. With #31 at Banishing, check that
  Azimuth still leads to Panthera and its Next song still leads to
  Marrow. Check the first and last neighbors in both walks. Check a new
  insight at its Map home, a later unstationed working, answers to old
  and new faces, a feature with no song, and a later publication of an
  earlier casting. Neither home slot ever offers Libation. The first
  thirty remain accessible throughout.
- Check real and invented pages at 390 pixels in both themes with keyboard
  and touch. Check for sideways scroll, overlapping targets, clipped names,
  and lost controls. Keep the narrower widths, including 360 pixels.
  At 390 by 844 the bottom of `.latest audio` stays in the viewport.
  Check the archive link and current mark in each menu, with and without
  the page. Keep a three-face layout case in the invented data.
- Run `bin/check`. Check with the offer both present and absent as
  offer-tests provides. Compare the rendered paths and anchors with the
  published tree immediately before cutover, including redirects, cards,
  audio, face resources, and both editions. Compare the Atom items by
  identity and dates, the prayer manifest, and The First Turn’s links,
  selection, and checkout destination. No purchase is needed.

Start with these readers of the old behavior and check for others
when planning. Line numbers refer to `acc97060`.

- In `tools/site/tests/render.rs`, check the menus near 123 and 518,
  and the welcome at 2399–2514. Compare the chosen four with eligible
  publications while checking the complete feed separately. Keep the
  compact paragraph and card summary intact. Test the separate archive
  links in both editions. Cover the two old fallback strings at 5750 and
  5763 as well as a changed heading and fragment.
- In `tools/site/src/render.rs` check the header and footer expectations
  at 6522–6641 for a site with and without the new page.
- In `tools/frames/test-site.mjs`, keep the featured control check near
  1718. Revisit the one-row header, the assumption that other Wheel
  children are domains, and the live Hub triple. Check both the station
  list at 2024–2031 and the domain ledger at 2044. An archived entry
  has a link in its station’s last paragraph and none in the ledger.
  Keep following every entry back to its station or its place apart.

Use source comparisons and a second reader for the words at delivery.
Keep tests of order, coverage, addresses, and behavior. Avoid copies of
approved prose in assertions or snapshots that would bar a future casting.

## The records

Record the distinction between historical membership and current
occupancy with the implementation in `docs/adr/` and index it in the
README. Mark the affected decisions beside their originals, with the
December 30 date and reason. Cover chords and station membership (0008,
0013), the welcome and navigation (0019, 0027), the dial, permanent
Thread, and two walks (0034), insights (0048), and the narrow primer
exception (0049).
Retain the truth and correction rules (0014, 0036), the asset policy
(0021), and the identity of an answering song (0047). Update `docs/site.md`
and `docs/new-entry.md` where they explain the lists, next entry, and
publication checks. The editor publishing #31 must bring the last sentence
of the introduction back to the liaison before it becomes stale.

## The parts, in order

One part in escapewheel.org delivers the page, routes, station changes,
approved words, checks, and records together. Design and planning need
neither entry to be live. Integrate with the actual Libation and Ormer
changes before enabling the archive. Their final dates, song records,
Everyday carry section, and home exclusion are [unverified]. Publication
requires both entries live and the operator’s approved words for all
seven lines on the epic.

The research-for-colleagues design keeps the footer’s Feed link. Leave
that link intact and preserve the Research group when adding the archive
to `llms.txt`. Integrate the optional offer tests already on main.

## Completion

After both entries are live, confirm the publication months and eighteen
songs from the actual entries. If either claim fails, the liaison gets the
facts for corrected wording. December 31 is no deadline. Before release
check the operator’s recorded decisions for all seven lines on the epic
against the rendered text, including the previews and `llms.txt`. Hold
publication while any answer is missing or any change lacks approved words.
Publish from the seed’s clean canonical `main` by `target/bin/site publish`
under the repository’s delivery rules.
There is no operator preview gate.

Completion is on the live site. Repeat the address comparison against
what the server serves, including the earlier numeric addresses and
bookmarks, allowing the five changes under Where an insight goes.
Check the home page and playable song, all thirty entries and
their media, the eleven open stations, the relocated insights, Everyday
carry, both essays, the menu, and the unchanged sale at 390 pixels. Keep
the before and after evidence with the feature.

## The outside review

On December 30, 2026, `gemini-4-neon-high` read the draft at
`bd78a1245d1f9706a8b8a36448e36621c4c95e61`, its parent, main, and
the published tree at the three site revisions above. The reviewer
also checked the reading record and downstream uses. The verdict was
approvable after revision. The review covered sources and published
files. Live delivery and the two missing entries remain to be checked.

1. **Blocking, taken.** Require the seven wording decisions before
   publication. The second Hub example in The five domains went to the
   liaison with the six earlier items.
2. **Blocking, taken.** Make the menu conditional, mark one current
   link, and test wrapped touch targets and the player together.
3. **Blocking, taken.** Separate both walks by sequence. A later
   casting cannot insert itself between two archived faces.
4. **Blocking, taken.** Remove the fragment redirects and extra links.
   The liaison confirmed the ADR 0048 reading on December 30.
5. **Should fix, taken.** Specify the welcome links, list and twin
   fields, heading for faces apart, smaller test boundary, introduction
   checks, and searchable text.
6. **Should fix, taken.** Give the Workings heading priority over the
   foot line for its bookmark. Remove the two-station special case.
7. **Should fix, taken.** Include both station and ledger checks, menu
   assertions, welcome selection, visible player, and fallback tests.
8. **Should fix, taken.** Correct the earlier decisions’ attribution
   and account for the remaining choices below.
9. **Minor, taken.** The Research design specifies the footer link.
   Mark the unverified dependencies where they arise.
10. **Minor, taken.** Give the exact Everyday carry label and the order
    of the README sentences.

## Answered from silence

These are the designer’s choices, open to correction.

- Keep the station lists and derive current occupancy at render time.
  Separate lists would be easy to inspect but would make the editor
  reconcile two records. Keep the familiar unoccupied cell, since a
  third kind of cell would suggest a different kind of station.
- Let the introduction enable the archive and require every number
  through #30. A partial build might help preview the page but would
  let a missing working pass under the promise of thirty. A registry
  would add an editing convention before a second archive exists.
- Put the page under the Wheel beside its two indexes. A section within
  The Thread would save a route but would grow out of view. Link back
  with the existing label The Thread for visitors continuing past #30.
- Use the header menu and the footer. The full title may cost a second
  row on every phone page. The footer alone would save space but miss
  the menu, and a shorter label would need new words. Protect the
  featured player’s place on the first screen.
- Use live faces with native players, followed by the insights. Sending
  listeners to an entry for each song would interrupt listening. Leave
  station names and summaries to The Thread and the entries so a narrow
  row has room for the face and song. The twin’s Full screen link gives
  direct access to the face. Keep the list out of search text so entry
  results stay distinct.
- Keep old entry relationships and card signs. Separate chords and
  both walks by sequence. A single walk would be easier to build but
  would rearrange earlier journeys. An answer keeps its own number
  and borrows only a place its face has in that walk. Give the latest
  answer to an old face no location in the key to avoid suggesting
  present occupancy. Use the heading for faces apart in both editions
  so that readers find the right section when its name changes.
- Link the historical line to the archive and each name to its entry.
  Retain the Workings bookmark once, preferring the current list when
  there is one. Dropping it would leave old readers at the page top.
- Use the raising casting to place an insight, since later evidence
  can change without changing where the question arose. Keep no
  redundant anchors on the old pages. Attaching one to a nearby link
  could preserve a scroll position but would point at a different text.
- Use the newest eligible publication with a song during the interval
  and return the feature to new publications afterwards. A fixed
  showcase would need a separate editorial selection. Link the mark
  on each old home card to the whole sequence. Placing the feature’s
  link after the player keeps it from pushing play down the page.

## Non-goals

No new casting or craft change, general archive system, sale change, or
rewrite of entries. Libation owns Everyday carry and Unison’s revisions.
The rest of the site stays current, including Research, Library, Method,
Philosophy, and Glossary.

## Constraints

Keep old public addresses, assets under ADR 0021, licenses, privacy,
the site’s voice, the existing share cards and redirects, and the locked
text outside the specified edits. An unapproved change of public wording
goes to the liaison. Do not repair a failing check by weakening the
membership, numbering, or insight rules.

## Library

What trade-off between deriving two views and copying historical
memberships should guide which facts have one source when the stations
clear but every numbered casting stays? The library was read. The two
passages are in `pentaxis93-library: citations/escapewheel.org/2026-12-30-first-sequence-archive-design.md`.
The record lists no corrections.

## For the operator

None for the design. The seven publication decisions are listed in
[Words still to come](#words-still-to-come).

## Unverified repository claims (for the plan)

Check Everyday carry, the prior section bookmark, the home exclusion,
and the final dates and songs of Libation and Ormer against their
landed changes and the live site.

## Mid-session asks

On December 30 the liaison answered the bookmark question under
[Where an insight goes](#where-an-insight-goes) and confirmed when the
seven wordings are needed under [Words still to come](#words-still-to-come).

## Left to the plan

Locate the smallest shared selection in the live renderer and destination
builder, choose the exact row layout and wrapping widths by phone trials,
and assign the source comparisons, fixture changes, and live verification.
Check for additional readers and newly published fragments at that time.
