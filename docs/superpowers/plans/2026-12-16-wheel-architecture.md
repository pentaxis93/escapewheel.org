# Wheel architecture implementation plan

> **For agentic workers:** Use subagent-driven-development or executing-plans
> to carry out the tasks in order. The Mayor routes the parts and deploy tasks.

**Goal:** Publish the new Map and chronological Thread, keeping every earlier
entry and station address usable and preserving each published feed identity.

**Architecture:** Derive traversal coordinates from ordered passes, and use
station slugs and immutable Thread integers for identity. One release switches
the site and craft, the private working store, and the consumers to the new
contract. The release takes its compatibility snapshot from the actual
predecessor publication.

**Tech Stack:** Rust for the site, song release, starter kit, and course tools.
TOML and Markdown for the public sources and working metadata, HTML, CSS, and
JavaScript for the site, the existing shell intake, and Nix for the deployed
song reader.

Slug: `wheel-architecture`

Home: escapewheel.org

Date: 2026-12-16

**Spec:** `docs/superpowers/specs/2026-12-16-wheel-architecture-design.md`

Amended on December 26, 2026: the operator's decision of December 25 takes
the three tracks off the stations. No station states a `track`, and each pass
is one list in the Map's order. It supersedes what this plan says of a station's
track, which is kept as history
([ADR 0035](../../adr/0035-passes-follow-their-traditions-native-sequence-across-three-tracks.md#amendment-of-2026-12-26)).

## Leveled on December 23, 2026

The inventory was read again with the site at `69ed7fd1` and Pages at
`949c5d07`. The design and the order of the tasks stand. What moved is
corrected in place below:

- **The baseline.** Five workings were published after the plan: Camber,
  Sinew, Azimuth, Quick, and Gossamer, `#22` to `#26`. The snapshot now holds
  26 entries and 26 Atom items. The 58 station pages are the same.
- **The next casting.** The operator's decision of December 20, 2026, brings
  the five vāyus to three castings first, and supersedes sequence by default.
  Task 1.5 carries the later rule. ADR 0034 records the amendment.
- **New readers.** The source library reads passes and stations, each song
  links to the next, and each kept face's manifest holds the old number.
  Tasks 1.2, 1.3, and 1.4 take them in.
- **The deployed song reader.** `weforge-infra` now pins this repository
  itself, so Part 4 decides what Babbie runs. Part 3 leaves the release
  window's critical path.
- **Prose.** The five new entries state the old structure, as does the
  glossary's Vessel. Task 1.6 takes them in.
- **The order.** Of the three changes Part 1 waited on, metadata-emergence
  Part 1 alone is still to merge.
- **Cradle, after the leveling.** Cradle, `#28`, was published on December
  23, 2026 (`b41891c1`), the third face at Apāna, and this branch has carried
  it over: its folder is `entries/cradle/` with `thread = 28`;
  `site/redirects.toml` takes `5-cradle` with `legacy_seq = 5`;
  `site/concept-gaps.toml` takes its new address; and its Function and role
  and Operational synthesis, which placed Apāna on the charging strand, are
  aligned under Task 1.6. The baseline is now 27 entries and 27 Atom items.
  A working published before the cutover is carried over the same way.
  *Corrected on December 24, 2026: this gave Cradle `#27`, from the order of
  publication. The Thread is the order of casting, and the private record
  settles every number cast before the cutover: the private part gives each
  published face's number, once now and once more just before the cutover.
  `#27` is a gap, which `site check` reports as a notice.*
- **Tact, at the rehearsal.** Tact, `#29`, was published on December 24,
  2026 (`dc424c02`), the third face at Udāna, and this branch has carried it
  over: `entries/tact/` with `thread = 29`, as the private record's plan
  gives it; `site/redirects.toml` takes `8-tact` with `legacy_seq = 8`; and
  its Function and role and Operational synthesis, which placed Udāna on the
  charging strand, are aligned under Task 1.6. The baseline, taken again from
  the publication of `80e076b1` (Pages `3ab00a50`), is 28 entries, 28 Atom
  items, and 58 station pages.
- **Apāna's words.** The operator's decision of December 23, 2026: the
  station's line is "Grounding downward, full release, and the hold of the
  earth.", and its account gains a last sentence on the same pull holding the
  body close to the earth. The caption stays. Reason: the station then
  describes all three of its faces, Nadir and Efflux as release and Cradle as
  the hold. The words go live with this change.
- **The answering song, on December 24, 2026.** Main holds a working that
  answers a closed face (ADR 0047), and this branch carries it onto the Map
  and the Thread, as the spec's
  [A working that answers a face](../specs/2026-12-16-wheel-architecture-design.md#a-working-that-answers-a-face)
  says. The key `face` of `site/redirects.toml` became `entry`.
- **The library's shelves, on December 24, 2026.** On main a shelf is a
  heading of `site/copy/library.md`, and a pass takes the shelf whose heading
  is its name, so Task 1.2 changes no code for the shelves. *Corrected at the
  rehearsal: this said a heading names no pass.* The first shelf, headed
  `Pass 1 · The body` on main, holds the texts of Calcination, Dissolution,
  and Separation, so it is headed `Pass 2 · Alchemy` here. A shelf that main
  gains takes its pass's name on the new Map the same way. Nothing refuses a
  heading that names no pass: the pass only loses its link. The shelf of the
  five vāyus, gained at `74034b38`, arrived under that same heading and has
  its own section here, headed `Pass 1 · The vāyus`. Main's publication of
  that day served `/library/#pass-1-the-body`, so a shelf answers the old
  bookmarks of its pass from `site/redirects.toml`, as the pass's place on the
  Hub does.

## Change boundaries and order

Part 1 merges after working-placement Part 2, instructions-retired Part 1,
and metadata-emergence Part 1. The first two are on main. A task of Part 1
that metadata-emergence would not make anyone write twice is written before
that change merges, stacked on its branch `metadata-claims-2`, as
[What can be written first](#what-can-be-written-first) says. Read the
resulting craft, intake, and destination projection. Generation-by-choice is
on main since `8442954b`. The craft reads track as a Map property, and
choice and evocation supply the shape of the song and face. Keep the four
new station accounts and the provisional readings approved in the spec. Metadata population
begins after this and metadata-emergence. The Wheel page redesign and a new
Guided Practice design follow separately.

Prepare Part 2 in parallel with Part 1 once the public slug and Thread
contract is in place. The main branches of the site and sigil-workings
stay on their old working contract until D2. Rehearse Part 3 and Part 4
against the reviewed Part 1 candidate under D1, then advance Part 4's
pin under D2 and Part 3's after D3. The Mayor assigns the two non-rig parts to
hands, derives the infrastructure rig part, and reserves the same
between-circles window for activation. Workings publish in their
ordinary turn until then, and each one published before the cutover is
legacy. Only the short activation window suspends cutover writers.

The public baseline for the inventory, read on December 23, 2026, is
`b41891c1`. The Pages snapshot is `5b0c078c` (`Publish main at b41891c1`),
with 27 entries, 27 Atom items, and 58 numeric station pages. Its feed
matches the live feed byte for byte. The history of that Pages tree
contains the same set of entry and station page paths. It also holds four
domain pages retired on November 28, 2026, before this change
(`wheel/brahmaviharas/`, `wheel/daoist/`, `wheel/hermetic/`, and
`wheel/tantric/`). They answer 404 today and are outside the comparison.
At cutover, drain normal publishes before taking the snapshot and derive
its membership again.
A publication may give an entry's share card another name, and only the
latest is served, so set each `card` of `site/redirects.toml` from that
snapshot too. The publication `0f0eb810` renamed all 27, entered here on
December 24, 2026.
Read sigil-workings at its current main for the private inventory and
repeat against the private hand's release base. Keep that evidence there.

### What can be written first

| Task | Before metadata-emergence merges |
| --- | --- |
| 1.1 | All of it. The comparison reads a published tree and a rendered one, and no source that metadata-emergence changes. |
| 1.4 | The song reader's Markdown alternate, which the present feed already gives, and the intake's folder argument. The starter kit, the course, and the kept faces' manifests follow 1.2. |
| 1.2, then 1.3 | Once `metadata-claims-2` holds its own Tasks 1.2 and 1.3, which rewrite the same source model, projection, checks, and rendering. |
| 1.5 | Once `metadata-claims-2` holds its Task 1.4, which rewrites the same craft and intake texts. |
| 1.6 | Last, since it aligns and proves the whole. |

A task already written is rebased as `metadata-claims-2` moves, and its tests
are run again on the new base.

## Readers and writers at the boundary

Task 1.1 refreshes this inventory and D1 reconciles any movement. A match in
a current reader or writer gets a new contract or a documented compatibility
use. Historical specifications, dated ADR decisions, and evidence stay as
historical records. Read fixture matches individually, since some deliberately
exercise old formats.

| Surface and source | Cutover behavior and owner |
| --- | --- |
| `site/wheel/0-hub.toml` through `4-north.toml`, `apart.toml`, `entries/*/entry.toml`, `wheel/manifest` | Ordered passes and track enums, slug membership, `cast_at`, and `thread`. Regenerate the manifest in Map and chord order. 1.2 |
| `tools/site/src/{source,check,destination,glossary,markdown,door,render,dial}.rs`, `site/copy/door.md` | Replace path and projection lookups, pass and station notes, automatic links, card tokens, names, dial position, and neighboring workings. Claims, glosses, tags, and gap checks follow the destination. 1.2–1.3 |
| `tools/site/src/library.rs`, `tools/site/tests/library.rs`, `docs/library.md`, `library/shelves.toml` where it exists, and later the library's pages | A passage's `at_station` resolves by domain and station slug, and a shelf's `pass` by the pass's `name`, with the pass marked `apex` left out. Whichever change lands second edits each shelf's `pass` and refuses two shelves on one pass. 1.2–1.3 |
| `faces/*/manifest.toml`, `tools/unpack/src/tree.rs`, `tools/unpack/tests/unpack.rs`, `docs/face-code.md`, `docs/new-entry.md` | `[person].number` is the old station number. The kept manifests stay byte for byte. A face kept after the cutover records `thread`. 1.4 |
| `tools/site/src/{render,assets,output,links,publish,preview,served}.rs`, `site/templates/`, `site/{search,statistics,songs,count,share,alone,face}.js` | Trace each rendered address through output, asset hashing, link validation, preflight, and Pages. Update route producers and canonical links. Scripts that consume emitted links or arbitrary paths keep that interface. 1.3 |
| Legacy public entry and station pages, index twins, named domain bookmarks, search and count listings, and Atom | Checked redirects and bookmark aliases, canonical targets, original Atom IDs and instants, and counts combined on the canonical row. Published song and guide links remain usable. 1.1–1.3 |
| `tools/take-entry.sh`, `tools/test/test-take-entry.sh`, `docs/new-entry.md`, `docs/site.md`, `site/concept-gaps.toml` | Validate the actual folder argument and stage metadata, insert into the station by slug, write the entry by face, and use the new paths throughout intake, preview, publication, correction, and private backlink handoff. 1.4–1.6 |
| `craft/skills/{circle-opening,circle-closing,archetypal-invocation,archetypal-correspondences,pujie-sigils,suno-sigils,working-note,field-notes,field-notes-voice,wear-interview}/`, `craft/docs/workflows.md`, `craft/glossary/glossary-pass/`, `craft/{AGENTS,README}.md`, `craft/voice/voice.md` | Translate the stage writers and readers, next-casting lookup, historical reading, renderer handoffs, entry examples, and YouTube package reference. Prerequisite changes may remove readers, so inventory the resulting tree. 1.5 |
| sigil-workings | Inventory the metadata, folder and stage writers and readers, keeper commands and tests, renderer briefs, private indexes and incoming links, and pending song packages. Maintain the detailed path manifest and evidence in the private part. 2.1–2.2 |
| `tools/song-release/src/{feed,site,run,working,decide,package,ledger}.rs`, `tools/take-release.sh`, `tools/test/test-take-release.sh`, `docs/song-release.md` | Resolve song text at the Markdown alternate while the Atom ID remains the release key. The take script walks every working and the release tool matches packages by MP3 hash. Validate both old and new folder layouts and keep the ledger and channel matching contract. 1.4 and 3.1 |
| `tools/starter-kit/src/album.rs`, `tools/starter-kit/tests/`, `docs/starter-kit.md`, `guides/the-first-turn.html`, `tools/frames/{first-turn-guide,test-first-turn-guide}.mjs` | Select the same seven recordings by face in the same album order. Keep the released guide's bytes under ADR 0026. Its links take the redirects. 1.4 |
| `tools/course/src/{author,edition,fixture,inventory,reader,place,export}.rs`, `tools/course/src/bin/`, `tools/course/templates/`, `tools/course/tests/`, `docs/course.md` | Resolve the course's historical slug, station sequence, and casting position against the new source. Keep released lesson bytes, the edition contract, and member behavior. Verify both the old prefix and another lesson in its existing course sequence. 1.4 |
| `README.md`, `wheel/docs/README.md`, `site/copy/{approaches,door,philosophy,method,install,statistics}.md`, `site/wheel/*.md`, `site/glossary{.toml,-readings.md}`, `entries/*/*.md`, `design/components/{40-entry,60-home,70-wheel}.css`, `design/specimen/specimen.html`, `design/README.md` | Replace the old structure in public links and explanations under the change's warrant. Keep meaningful historical coordinates and the evidence of wear. 1.3 and 1.6 |
| `tools/test/{chord-site.sh,chord/}`, `tools/site/tests/`, `tools/frames/{test-site,test-course,test-first-turn-guide}.mjs`, `tools/frames/fixtures/{counts,course-counts}/`, `bin/check` | Cover the cutover through render, browser, release, course, and statistics fixtures. Use both axis orders, both publication cohorts, and an appendable legacy course prefix. 1.2–1.6 |
| `pentaxis93-nix-config` song-release package, module, and timer | It builds the song reader and defines its unit. Its own `escapewheel-org` pin serves its own checks, and the deployment does not read it. 3.1 |
| `weforge-infra/flake.nix`, `flake.lock`, and the Babbie deployment routine | Since December 18, 2026, the flake pins `escapewheel-org` itself, and its `pentaxis93-nix-config` input follows that pin. Advance it and deploy from the prepared controller. 4.1 and D2 |
| Pages host, audio, and Statistics collector in `weforge-infra`, and the deployed course service | Pages serves static files. Alias attribution belongs in the site, while the collector keeps reporting the same path keys. Course editions and audio are served through their existing contracts. D1 and D3 verify those boundaries. |

## The integration station

Entered on December 23, 2026. The operator decided that day that an
integration of a group of stations is a station of its own on the Map. The
first closes the opening pair, Banishing and Strength, and each pass may
later have one, where it is found helpful. Reason: such a station exists,
or could exist, by structural exigence; it gathers what is already there,
and each group of stations is a complete small working. Not chosen: an
integration as a working that spans several stations and has no place on
the Map. The cost taken: the opening group becomes three, and the number
of every later station moves up by one. The decision replaces one point of
the design, that the Apex stays a dyad, and the rest stands.

The operator left open what such a station is, whether it holds a chord of
its own and how large, its name, and its track. The spec's section
[The integration station](../specs/2026-12-16-wheel-architecture-design.md#the-integration-station)
gives the whole.

The tasks below are corrected in place. This is what each said before and
what it takes from the decision:

- **Task 1.2** said to check that the Apex has one Clearing and one
  Charging station, and gave every station a track. The Apex opens with
  its pair, its first two stations, and stations may follow it. A station
  after the pair, or in any other pass, may leave `track` out, and the
  check reports each one that does as a notice. No key marks a station as
  an integration, and the check asks one of no pass.
- **Task 1.3** said to render the Apex as a dyad. A page states no track
  for a station that has none, and its cell takes a row of its own across
  the ledger's columns. The Apex keeps two columns while none of its
  stations is of the third force, and takes three once one is.
- **Task 1.5** had nothing on a station with no track. The craft states no
  track for a working whose station has none.
- **Task 1.6** asks `docs/site.md` for the maintained descriptions. It
  gives the opening group and the station with no track, with the
  decision's date and reason.

The Map that this plan builds is the spec's table, of 67 stations since
the decisions of December 25, 2026
([Alchemy's pass in twelve gates](#alchemys-pass-in-twelve-gates)). Writing
the first integration station is outside this plan. It waits for the
operator to name the station, and the spec says under
[When the first one is written](../specs/2026-12-16-wheel-architecture-design.md#when-the-first-one-is-written)
what that change moves and brings level. Until then no task writes a
station, a name, or a track for it in the site's source. A test's fixture
uses a made-up station.

A casting whose station has no name yet opens and runs under a neutral
handle, and its folder takes the station's slug once the operator has named
it. The liaison settled this on December 23, 2026, and the spec gives it
with its reason under
[A casting at a station not yet named](../specs/2026-12-16-wheel-architecture-design.md#a-casting-at-a-station-not-yet-named).
Task 1.5 and Part 2 carry it.

## Alchemy's pass in twelve gates

Entered on December 25, 2026. The operator decided that day that alchemy's
pass follows George Ripley's twelve gates, and that solve and coagula are
two poles that work through the whole pass and do not divide it. The spec's
section
[Alchemy's pass in twelve gates](../specs/2026-12-16-wheel-architecture-design.md#alchemys-pass-in-twelve-gates)
gives both decisions with their reasons and what they change. This is what
the tasks below said before and what they take from them:

- **Tasks 1.3 and 1.6** carried four coagula station pages. No station from
  Conjunction on has an account, so none of them has a page. The operator's
  approved words for the pass, its three published stations, the two
  glossary entries, and the Library's shelf take their place.
- **Task 1.6** reviews the entries for structural alignment. That includes
  each sentence that gave solve or coagula a first station, a last, or a
  count.

## Parts

### Part 1: escapewheel.org, put the Map and Thread into one releasable patch

Build the whole public change in a stacked worktree. The normal factory
publish step can merge a checked proposal on its own. Run the build through
finalization with both publish flags disabled, overriding the derive
preview's defaults. The Mayor assigns the finalized stack to the cutover
hand, which verifies the tested tree, opens the Radicle proposal, and holds
its merge for D2. Rust programs use the repository's pinned toolchain.
The check commands below run from the root.

**Requirements**

1. Refresh the reader inventory and provide a repeatable comparison of the
   actual predecessor Pages snapshot and the candidate render.
2. Model the Map and Thread independently, incorporate the approved station
   order, and check the new source and redirect data.
3. Render the new Map, dial, Thread, canonical links, and permanent aliases
   on all surfaces. Preserve published feed and statistics identities.
4. Keep intake, song-release, the starter kit, and the course working with
   mixed legacy and first-after-cutover entries.
5. Give the next circle the new folder, stage, station, and package contract.
6. Align the public prose, decision records, and docs under the approved
   warrant and prove the candidate as one release.

#### Task 1.1: Capture the compatibility baseline and checks

**Covers:** 1

- [ ] Fetch canonical main and Pages, then record the source and Pages
  commit independently. Inspect `git log -1 --format=%s <pages-commit>`
  for the published source revision. Inventory public paths from
  `git ls-tree -r --name-only <pages-commit> entries wheel`, join those
  paths to the predecessor source, and read `feed.xml` from the same
  Pages commit. Compare the public tree with live responses at D1.
- [ ] Run `git ls-files` and `rg -n` over active sources, tests, and docs
  for literal `[[set` (use `rg -F`), `facts.sets`, `facts.number`, `seq`, `strand`,
  `working.toml`, old working folder shapes, `/entries/[0-9]`,
  `/wheel/stations/[0-9]`, `site/wheel`, and `wheel_order`. Follow
  path construction even when the path literal has no number. Repeat in
  the related parts. Reconcile this table with the result, including new
  placement and concept readers.
- [ ] Save the pre-cutover manifest outside the source tree. For each
  old entry record the face, canonical HTML and twin address, legacy
  numeric offset, Atom ID and published/updated strings, and selected
  media and anchor URLs. For stations record the old rendered address,
  stable target slug, former domain fragment, and their twins. Collect
  every served pass bookmark, with explicit destinations for split or
  renamed passes. Derive these mappings from the old source and
  rendered links before overwriting either. Keep historical numeric
  addresses distinct from new derived coordinates.
- [ ] Add a repeatable release comparison under
  `tools/test/wheel-cutover.py` using Python's standard library. Read
  the previous Pages tree and candidate directory without network
  writes. Give it a `snapshot --source OLD_SOURCE --pages OLD_PAGES
  --out MANIFEST` mode and a `compare --manifest MANIFEST --render
  CANDIDATE` mode. In snapshot mode require the source, Atom items,
  and archived routes to agree. Parse Atom with `xml.etree.ElementTree`, and HTML links and
  IDs with `html.parser.HTMLParser`. Join the old/new items by the
  original ID, require equal `published`, and check each HTML and
  Markdown alternate resolves to the face in the migration manifest.
  Compare `updated` byte for byte for unchanged correction dates and
  report each warranted increase with its unchanged offset. Check
  aliases for direct targets, twin links, all baseline domain IDs
  (including named anchors), and absence from the canonical indexes.
  Exit nonzero on any missing or ambiguous record. Keep the same
  checks callable against downloaded live files. Browser checks in
  Task 1.3 cover fragment navigation.

Verify: Run `python3 tools/test/wheel-cutover.py snapshot --source
"$OLD_SOURCE" --pages "$OLD_PAGES" --out "$MANIFEST"`. Check that it
captures exactly the IDs, timestamps, paths, and fragments in that archive.
Run `python3 tools/test/wheel-cutover.py compare --manifest "$MANIFEST"
--render "$CANDIDATE"` with an entry and station alias deliberately omitted
from a fixture render. It exits nonzero and reports both missing paths.
Record the inventory and the invocation in the release evidence.

#### Task 1.2: Separate station coordinates from working identity

**Covers:** 2

- [ ] In `tools/site/tests/{check,render,links}.rs` and
  `tools/test/chord/`, introduce a reordered Map fixture with two
  castings at one station, a cast-away face, gaps in published Thread,
  same-name stations with explicit distinct slugs, an Apex whose pair a
  third station follows, and a station with no track. Assert stable
  station/entry URLs through reordering. Add failure cases for invalid
  and duplicate slugs, malformed pass/track/format values, invalid
  operations, bad or duplicate membership, and zero/duplicate Thread.
- [ ] Replace `Set` with `Pass` and add a deserialized `Track` enum
  in `source.rs`, which a station may leave out. Expose the station slug
  and the derived coordinate
  from document order by `station_seqs(&[Part])`. Keep `wheel_order`
  for Map position and chord position, with apart faces last. Sort
  source entries by `thread`, and make the unstationed Map fallback
  sort last, with Thread as its deterministic secondary key. Derive
  entry identity from `face`.
  Use an ordered projection keyed by slug in `destination.rs`, carrying
  pass, track, coordinate, and thread to their respective destinations.
  Migrate the claims, lens projection, and concept-gap path lookup from
  metadata-emergence with their validation intact.
- [ ] In `tools/site/src/library.rs` resolve `at_station` by domain and
  station slug and a shelf's `pass` by the pass's `name`, leaving out the
  pass marked `apex`, and drop the comparison with "The apex". Keep
  `destination::citations()` finding every station's citations through
  `passes`. If the shelves are on main by then, edit each shelf's
  `pass` to the new pass names and refuse two shelves on one pass, as the
  library's design
  (`docs/superpowers/specs/2026-12-22-source-library-design.md`
  at commit `08f6996b3f9d`) asks of the change that lands second. If they
  are not, add nothing for them.
- [ ] Replace the five domain tables with the approved Apex and nine-pass
  Map and the Quarters' ordered schema. Populate every slug, displaying
  the names and tracks in the spec's order. Give repeat-name stations
  explicit distinguishing slugs such as `viriya` and `viriya-bala`.
  Preserve source contents by stable station through the move,
  Apāna's citations of December 20, 2026, among them.
  Replace `apart.at` with `cast_at = "vyana"` for Unison. Renumber
  entries by the approved historical assignments and the private hand's
  public-face-to-Thread reconciliation for any later publications.
  Move whole entry directories with `git mv`. Update
  `site/concept-gaps.toml`, the glossary-pass fixture, and
  `wheel/manifest`; keep chord member order by casting.
- [ ] Add typed `site/redirects.toml` input and validate each old path and
  target, every collision with a canonical route, duplicate aliases and
  destinations as specified, invalid legacy offsets, and station/pass
  fragment coverage. The legacy number describes the former publication
  offset. Check the relationship to the old slug and allow consecutive
  castings at a station to share the offset. Keep distinct legacy
  station and entry maps. Record changed domain IDs as
  `[[fragment]]` with `domain`, `from`, and `to` slugs. Validate
  that each former ID has one target ID in its domain and does not
  shadow a live ID. Keep stable IDs directly. A gap in Thread is a
  notice. Check that the Apex opens with one Clearing and one Charging
  station, and ask nothing of the tracks of the stations after them.
  Pass a station with no track, except as one of the Apex's first two,
  and report it as a notice. Check that
  every canonical
  operation reference resolves, including own terms. Report an empty
  operation list on a non-Apex pass as a notice. Reserve `main` and
  `index` from station slugs and `stations` and `thread` from domain
  slugs. Reject collisions among station, pass, and seed anchors and
  refuse `direction:`, `strand:`, and `track:` tags. Preserve
  terminology and claim validators.

Verify: `cargo test -p site --test check`,
`sh tools/test/chord-site.sh "$CUTOVER/chord"` with a fresh fixture
destination, and `target/bin/site check` with the rebuilt tool pass. Map reordering changes `№` and leaves the URL and `#` stable.

#### Task 1.3: Serve canonical routes, the Thread, and permanent aliases

**Covers:** 3

- [ ] In `render.rs`, `door.rs`, `dial.rs`, and `markdown.rs` consume
  the single destination projection. Apply the spec's surface table
  to entries, twins, title, cards, tags, Installation, Approaches,
  search, and feed. Update door card tokens and any URLs in
  `site/copy/door.md`. Render the dyad and desktop triads with one
  station per row in Map order and a single mobile column with track
  marks. While no station of the Apex is of the third force, set its
  pair side by side in two columns and each later station in a row
  below. Once one is, render the Apex as a triad. Give a station with no
  track a row of its own across the columns that stand, and leave the
  track's term, mark, and separator out of every surface that names its
  place. Add the ringed-dot mark. Update track styles in
  `design/components/70-wheel.css`, home and genesis marks in
  `60-home.css`, entry Thread and station display in `40-entry.css`,
  and the specimen.
  Show derived coordinates of unpopulated stations, remove Coming soon,
  and preserve the wheel's Map-ordered adjacency. Lead each song to the
  next entry with a song by its face address, by the same rule as today's
  link: the Wheel's own order, which is now the new Map's.
- [ ] Point the dial at the highest-Thread published stationed working
  and name the latest published working in its key even when apart.
  Render `/wheel/thread/` and its twin from published entries sorted
  ascending by `thread`. Include dates and station links or the apart
  anchor. Wire the Wheel page/sidebar where applicable, footer, search,
  `llms.txt`, sitemap, Statistics, and header current state.
- [ ] Render legacy entry and station pages using the Philosophy alias
  precedent, with canonical link, meta refresh fallback, `noindex`,
  and a visible link. Emit link-only Markdown twins. Use the existing
  hashed asset pipeline for a redirect script that copies the original
  fragment before navigating to the canonical target. Ensure the
  script takes precedence over the fallback. Preserve old domain IDs
  on the relevant targets in HTML and twins. The Hub serves nine group
  ids today, `the-apex` and eight passes: `pass-1-the-body`,
  `pass-2-the-mind`, `pass-3-agency`, `pass-4-the-heart-will`,
  `pass-5-unshakable-power`, `pass-6-the-pulse`, `pass-7-emergence`, and
  `pass-8-the-bridge`. Route the first pass to the vāyus and each of the
  others to the renumbered pass of its name. The Apex's id and all 58
  station ids stay as they are. Escape all hrefs and keep redirect targets same-site.
- [ ] Use entry identity for canonical links in HTML and twins and for
  both Atom alternates. Use `legacy_seq` with the existing instant
  formatter and the original ID for every legacy item. First
  publications after cutover use their face URL and Thread offset.
  The warranted corrections advance `<updated>` and sitemap
  `<lastmod>` through each changed entry's correction date, keeping
  its original offset. Keep publication ordering by day and then Thread descending, distinct
  from the chronological index. Keep aliases out of search, sitemap,
  Statistics rows, and `llms.txt`. Add former paths as explicit aliases
  on each canonical Statistics row and sum those paths with its own.
  Keep face links distinguishable from former paths to prevent double
  counting.
- [ ] Extend `tools/site/tests/{render,links,counts_fixture}.rs` and
  `tools/frames/test-site.mjs` to cover canonical HTML/twin linkage,
  browser redirects with `#song`, `#lyrics`, and `#formulation`,
  old pass and station hashes, canonical indexes, and legacy counts
  joining the correct row. Use the existing byte-pinned shared counts
  fixtures unchanged, and add local cases for station aliases and the
  sum of old and canonical paths. Test the dyad, a triad with an empty track,
  a station after the Apex's pair on each track and with none, a station
  with no track on a wide and a narrow screen and in an entry's place line
  and twin,
  narrow-screen DOM order, and the dial's latest-apart case.

Verify: `cargo test -p site`, the site browser test through `bin/check`,
and Task 1.1's comparison pass against the rendered candidate. Exercise all
coagula pages and both Thread and Map traversal in the browser.

#### Task 1.4: Migrate intake and consumers of published source

**Covers:** 4

- [ ] In `tools/take-entry.sh` accept URL-safe `<slug>` and
  `<slug>-<k>` as whole working folder names, validating the path before
  Git access. Take the same working metadata and entry subtree. Resolve
  the station from `station` and Thread from `thread` in
  `working.toml`, never by splitting the path. Exercise an unnumbered
  slug, a hyphenated slug, a repeated casting, a missing folder or
  metadata file, and a rejected traversal or old numeric-prefix input.
  Leave the take-release wildcard and its least-data boundary intact.
- [ ] In `tools/song-release/src/feed.rs` read the existing
  `rel="alternate" type="text/markdown"` from the Atom item. Validate
  one same-origin HTTPS canonical entry twin, with no traversal, query,
  or fragment, against the feed origin. Keep `Live.entry` equal to the
  literal Atom ID and the existing audio hash and feed-position logic.
  Fixture tests feed the old format (which already emits this alternate)
  and the new mixed format. Assert legacy items fetch the canonical twin
  and authorize a package with the old closing ID. Assert new items
  fetch their face twin and use the new closing ID. Missing, ambiguous,
  or unsafe alternates fail the read instead of leading to an upload
  made from a different page. Exercise both cases through the actual
  run adapter and verify a settled ledger entry causes no new upload.
- [ ] In `tools/starter-kit/src/album.rs` preserve the seven-recording
  selection and released order. Select by face, verify the expected
  stable station from the Map as well as display name, title, and
  audio hash, and leave the released guide and archive tests intact.
  Regenerate only test fixtures and update source references in
  `docs/starter-kit.md`.
- [ ] In `tools/unpack/src/tree.rs` have `default_person()` start a new
  face with `thread` in place of `number`, and carry the `[person]` table
  of a face already kept through unchanged. Prove that no kept
  `faces/*/manifest.toml` changes and that `face-unpack check` still
  passes on one. In `docs/face-code.md` say that the numbers in its table
  are the old Map's, and in `docs/new-entry.md` ask for `thread`.
- [ ] In `tools/course/src/author.rs` key `Author::stations()` by
  the former course coordinate, mapping each old station integer
  through `[[station]]` to its stable slug. Feed the legacy maximum
  from that map to `validate_edition`; adding a Map station leaves
  the course's traversal and wrap as they are. In `resolve()` accept
  an old entry token through `[[entry]]` only with its matching
  `legacy_seq`, or accept a canonical face token. For either token,
  resolve the canonical entry and validate that the mapped station's
  `faces[position - 1]` equals that face. Keep the existing
  second-casting condition, readiness checks, and edition validator.
- [ ] In `suggest()` output canonical face tokens for new lessons
  in that same course sequence. In `candidate()` use the lesson
  source's stored token for the rendered song link and allowed
  Markdown links. Keep a separate canonical entry address in
  `Selection` for `verify_candidate()` to check the real entry,
  the standalone face's canonical, and served song media and anchor.
  Released lesson source identities and generated bytes stay stable,
  and editions and the member service keep their existing contracts.
- [ ] In `tools/course/tests/{author,edition}.rs` add a released-form
  lesson prefix and a prospective lesson in the existing sequence
  whose current Map coordinate differs from its course coordinate.
  Cover `suggest()`, preview, and verify on a newly published casting
  absent from redirects, verification against canonical pages,
  preservation of released prefix bytes and source identities, and
  rejection of the wrong station or wrong casting.
  Add the first-after-cutover song fixture jointly with the release
  tests. Check a publication with a song just before and just after the
  boundary end to end using the render and song reader together
  (library record, 1).

Verify: `sh tools/test/test-take-entry.sh`,
`sh tools/test/test-take-release.sh`, `cargo test -p song-release -p starter-kit`,
`cargo test -p course --all-features`, and `sh tools/test/course-db.sh` pass.
With the course hand, exercise the current released edition in a protected
workspace from the new clean source, preserve the released prefix, and
use a stub publication for candidate checks and live `course-author verify`
after D2. Keep course evidence private except safe results.

#### Task 1.5: Bring the craft and intake routine onto the new contract

**Covers:** 5

- [ ] In `circle-opening` carry the vāyus-first rule of December 20,
  2026, onto the new contract, its meaning unchanged. A vāyu's castings
  are the folders whose `station` in `working.toml` is `prana`, `apana`,
  `samana`, `udana`, or `vyana`. Name the five with their new numbers,
  № 2 to № 6, read from the published Map. A casting still counts once it
  is past `forming` and its station is known, so one whose `entry` stands
  under *Station not yet known* does not count toward its vāyu. The next
  casting is at the first vāyu, in Map order, that holds fewer than three.
  With all five at three the rule names no station, and the operator names
  the casting. Walk a vāyu with two castings, one with three, a face with
  no station, all five at three, and a departure by discernment. Align
  `craft/README.md` and `craft/docs/workflows.md`, which name the rule.
- [ ] In `circle-opening`, `circle-closing`, and every other writer
  found by Task 1.1, make first departure from `forming` assign the
  next available Thread exactly once under the private part's
  serialized update. An uncast folder carries its slug identity and
  stage. All later transitions carry the same Thread. Form a folder
  by station slug plus casting occurrence as defined by the spec and
  private contract. Use authoritative metadata for either axis.
- [ ] Update `archetypal-invocation` and its references,
  `archetypal-correspondences`, `pujie-sigils`, `suno-sigils`,
  `sound_atlas.md`, `site_entry_standard.md`, and the note,
  interview, and renderer handoffs. Read and state `#k` for the
  working, `№ n` live for the station. The orientation reads each
  entry at `/entries/<face>/` and its `crafting.md` at
  `entries/<face>/`, in the Wheel's order as `llms.txt` lists it. Treat the Braid as three tracks
  and preserve generation-by-choice in song and face guidance. In the
  YouTube package reference write the closing line from the expected
  feed ID, which is the face URL for first publication after cutover.
  For a legacy public item take that line's address from its live
  Atom ID. Define `entry` in published working metadata as the
  canonical page URL, so circle opening fetches the complete twin
  directly and package validation continues to use the Atom ID.
- [ ] Bring `docs/new-entry.md` intake, placement, publication, and
  correction sections, craft indexes, and the glossary-pass example
  onto that same contract. Re-prove working-placement's `placement.md`
  listing against `[[pass]]`, station slugs, and `thread`, and
  preserve the claims that metadata-emergence adds. Remove stale
  forward references to retired instructions from surfaces still
  present after instructions-retired. In `craft/voice/voice.md` have
  *Function and role* state the working's relation to its station,
  track, and pass without hardcoding mutable coordinates or pass
  numbers. In *What the check holds* name the new pass fields.
  Verify the updated guidance through `target/bin/site check`.
- [ ] Where a skill or its reference reads a station's track from the
  published Map, have it read none for a station that states none, and
  state none for the working. It chooses no track and no name for such a
  station.
- [ ] In `circle-opening`, form the folder of a casting whose station has
  no name yet under the private part's neutral handle, with the station
  recorded as not yet named, and ask the operator for no name. Every later
  act runs on that folder as on any other. Once the operator names the
  station, the folder and its record take the station's slug, before the
  station is written into the Map. Such a casting counts toward no
  station.

Verify: `python3 craft/bin/check` passes. Walk forming, initial cast,
repeat at the same station, departed sequence, build and keeper handoff,
and placing a synthetic entry with the private hand. Confirm that labels,
packages, and intake represent the same new working and preserve the first
cast's Thread on reopen. Private examples stay in the private part.

#### Task 1.6: Align public prose and verify the assembled patch

**Covers:** 1, 3, 5, 6

- [ ] Set alchemy's twelve stations and the operator's approved words in
  `site/wheel/0-hub.toml`, with no account from Conjunction on. Update
  `site/glossary.toml` and the glossary readings with Coagula, the
  Thread, Third Force, and the glossary forms and references in the
  spec. Use the glossary-pass source guard and its second reader.
  Update the Hub, Quarters, `layers.toml`, and *Chora, Zoe, and the
  Braid*. Check the other live copy and docs from the inventory for
  old directions, coordinates, and links.
- [ ] Review all entries published at cutover for structural alignment
  in the warranted sections including Formulation. Of the five published
  since the plan, each `function.md` states the old structure: Azimuth
  and Quick count eight passes, Camber and Gossamer name Pass 1's charging
  strand, and Sinew places Suññatā at the opening of Pass 2. Correct historic
  references only where the new structure needs present-tense
  clarification. Under ADR 0036 change a first-person wear
  observation only against the raw record or at the operator's word.
  Keep any raw record out of the public patch. Give each modified
  entry a second reading of its old and new prose against the
  craft's voice and the empirical guard. Preserve kept faces, song
  audio, and released course and guide bytes.
- [ ] Reconcile the filed ADRs 0034–0036, the README index, and the
  amendments they add to earlier decisions after rebasing over
  prerequisites. Take out of ADRs 0034 and 0035 the paragraph that says
  the decision is not yet carried out in the tree, which the cutover makes
  untrue. Update the README's links into `entries/` and its layout row.
  Preserve dated decisions and carry the new
  maintained descriptions in `docs/site.md` and
  `docs/new-entry.md`. Update any docs or evidence required by the
  cutover tests, and keep the public evidence limited to revisions,
  commands, invariants, and safe results.
- [ ] Run `flock /var/mnt/scratch/heavy-run.lock bin/check` and
  `flock /var/mnt/scratch/heavy-run.lock sh tools/test/course-db.sh`
  on Babbie. Run `python3 craft/bin/check` and
  `sh tools/test/test-adr-index.sh`. Build the site tool with
  `sh tools/build-tool.sh site`, then run
  `target/bin/site render --out "$CANDIDATE"`. Its
  `output::check` and `assets::check` validate links and assets. Use `target/bin/site links "$CANDIDATE"` to audit
  automatic glossary links. Compare the release candidate with the
  latest predecessor snapshot using Task 1.1. Review the patch as a whole with a cross-family reader.

Verify: All listed commands exit zero, the path and Atom comparison accounts
for every predecessor address and item, and the reviewed patch records its
exact tested base and head. Keep it open until D2.

### Part 2: sigil-workings, prepare the private migration and keeper

A hand's part. Prepare the change from the current private main and keep the
rename and files ready to land alongside the reviewed public patch.
Its inventory, assignment evidence, and package reconciliation stay in
sigil-workings. Coordinate only the part's state and readiness publicly.

**Requirements**

1. Keep all existing working identities, assign Thread exactly once per cast,
   and carry the station slug and casting's own folder identity.
2. Continue keeper and renderer handoffs and carry every song package across
   the publication boundary.

#### Task 2.1: Prepare the working migration and the casting update

**Covers:** 1

- [ ] Inventory every private writer and reader, including schema and
  handoff guidance, renderer briefs, plugins, tests, links, reference
  indexes, staged work, and ongoing circles. Keep a private ledger of
  old folder, destination, station slug, stage, cast order, and entry
  link. Reconcile the approved sequence with any castings since the
  design, including cast workings awaiting publication and forming
  folders. Share only the public mapping needed by the site.
- [ ] Prepare the rename and metadata edits together. The first
  casting's slot is `<slug>`, subsequent slots `<slug>-<k>` with
  the ordinal for that station's folders. Distinguish that suffix from
  global Thread. Persist `station` and `thread` for cast workings.
  Keep a forming folder without Thread. Update each published
  working's `entry` to its canonical face URL for reading. Preserve
  historical prose and the identity in any existing legacy song
  package. The legacy entry URL remains resolvable through its
  permanent redirect.
- [ ] Make first transition out of `forming` validate the current
  head, allocate `max(thread) + 1` under the writer lock or equivalent
  serialization, and write stage and Thread as one change. Preserve a
  Thread on every retry. A competing writer refreshes then retries
  rather than pushing a second assignment based on stale max. Prove a
  concurrent or resumed update, an invalid station, and a forming
  folder which does not consume any Thread. Update private callers,
  backlinks, and working references as part of the rename.
- [ ] Give a casting whose station has no name yet a neutral handle
  that nobody can take for a name, and a record that says the station
  is not yet named. Let it be cast, take its Thread, and run every act
  under that handle. Rename the folder and its record to the station's
  slug once the operator has named the station, keeping the Thread.
  Prove the rename, and that no reader takes the handle for a station.

Verify: Compare the old and prepared manifests one to one, check old public
castings against the approved Thread assignments, and run a two-writer fixture
plus a repeat after interruption. Keep the results and exact commands in the
private part.

#### Task 2.2: Prove the keeper, renderer, and packages against both cohorts

**Covers:** 1, 2

- [ ] Update keeper folder validation, the metadata reader, the phone
  label, and its tests. The label starts with `#<k> <Face>` followed by
  the station's name. Review all keeper entry points, not just the
  sending path. Exercise ordinary and repeated castings, malformed
  paths, and stages the keeper already supports. Read the updated
  renderer briefs through both handoff paths. A casting under the
  neutral handle is kept and sent like any other, and its label gives
  no station's name.
- [ ] Reconcile pending packages with the actual feed snapshot and
  release ledger before changing any closing line. Retain the Atom
  ID for every legacy song. Give every genuinely unpublished package
  the new first-publication ID and keep its existing audio and frame
  bytes. Where a package has already been published to the channel,
  retain those bytes and use the redirect for its closing link.
  Prove the private package take and MP3 matching for each due song.
- [ ] Have the private candidate reviewed under the private record.
  Ready the activation only outside circle hours with no open circle
  on a folder it migrates. Reconcile private main again at D1 and keep
  the tested commit and inverse available for recovery.

Verify: The keeper's native test suite passes, synthetic deliveries show the
new labels, and the release join accounts for every due song without sending
to a device or uploading during the rehearsal.

### Part 3: pentaxis93-nix-config, prove the compatible song reader

A hand's part. The timer runs a Nix-wrapped executable built by this
configuration's package from the `escapewheel-org` input. In the deployed
system that input follows `weforge-infra`'s own pin, so a site merge alone
leaves the service on its old twin derivation, and so does a change of the
pin here. Prove the package and frame against the candidate in D1. Where
the package or module must change, merge that change before D2, compatible
with the old source. The pin here is brought level after the
release, outside D2.

**Requirements**

1. Build and verify the new song-release package, and give Part 4 the
   configuration revision to use, changed or not.

#### Task 3.1: Prove the song-release build, then pin it

**Covers:** 1

- [ ] Read the deployment's `flake.nix`, `flake.lock`,
  `modules/song-release.nix`, and `modules/song-release/package.nix`.
  Run the package and frame checks in the host's supported Nix build
  against a local override from the candidate. From that configuration
  checkout, run:

  ```sh
  flock /var/mnt/scratch/heavy-run.lock nix build \
    '.#checks.x86_64-linux.song-release' \
    '.#checks.x86_64-linux.song-release-frame' \
    --override-input escapewheel-org "path:$SITE_CANDIDATE"
  ```

  `SITE_CANDIDATE` is the absolute path to the checked public source.
  Verify both feed shapes and the compatible take script while the
  service continues using its current package.
- [ ] After D3, with the seed serving the public merge, set the
  `escapewheel-org` input's explicit `rev=` in `flake.nix` and
  update the corresponding lock entry. Compare this source and lock
  with the rehearsal, then run
  `flock /var/mnt/scratch/heavy-run.lock tests/run` on Babbie.
  Merge the pin to configuration main and announce it.

Verify: The package and frame checks pass against the candidate at D1 and
against the locked pin after D3, and the merged input resolves to the new
site source. Keep credentials, ledger contents, and
per-song channel details in the protected record.

### Part 4: weforge-infra, carry the song reader to the deployed system

Prepare and check the change with the candidate inputs in D1. The
Mayor assigns an infrastructure hand for the coordinated D2 merge
and D2 deploy, since the dependency on Part 1's exact merge commit
is settled in the window. Build and review the pin without
automatic factory delivery.

**Requirements**

1. Advance the deployed flake's own `escapewheel-org` pin to the public
   merge and make its effective song-release unit available for activation.

#### Task 4.1: Advance the deployment's pin of this repository

**Covers:** 1

- [ ] Read `flake.nix`, `flake.lock`, and
  `docs/operations.md` in weforge-infra. Use `bin/nix` there and
  rehearse the target system closure with its `escapewheel-org` input
  overridden to the candidate. Confirm that
  `inputs.pentaxis93-nix-config.inputs.escapewheel-org.follows` still
  names that input, and which host runs the timer on the day. Record candidate commits and the tested closure. Have the Mayor
  check whether the prepared switch restarts Babbie. Arrange the
  operator's workstation step if the switch requires it. Keep the
  deployed host on its present system until D2.
- [ ] At D2 set the `escapewheel-org` input's `rev=` in the infra flake
  to the public merge and run `bin/nix flake lock`. Advance
  `pentaxis93-nix-config` as well only where Part 3 changed its package
  or module. Check that the lock diff holds only the intended inputs, that
  the lock policy's check passes, and that the build uses the same song
  executable tested by Part 3. Run
  `flock /var/mnt/scratch/heavy-run.lock tests/run --quick` on Babbie
  and review and merge the pin. Hand the exact revision to the
  D2 controller after the seed serves the new input revision.

Verify: The locked input resolves to the public merge,
infra's checks pass, and the target system closure contains the tested
song-release build. The host switch and service readback are D2.

## Deploy tasks

The Mayor places these under the change with the `deploy` label. Use one
release window for D2 and carry the verification into D3. The parts' build
checks and D1 are readiness work.

### D1 · deploy · Rehearse the combined release and freeze its inputs

- [ ] Arrange a window after the closing mail, before the next circle,
  and release it if the prerequisites miss the window. Let
  ordinary publications complete before the boundary. Prepare
  the public and private candidates, released-course verification,
  and the configuration and infrastructure pin rehearsal while normal
  operation continues. Use the reviewed candidate commit IDs to prepare
  downstream pins and checks early. Require the exact tested trees at
  activation, and reschedule if a moved input needs a new review or
  rebuild that will miss the window. Reserve the controller required by
  the deployment procedure, and retain the prior system generation.
- [ ] At the start of the window, briefly stop new entry publishes,
  casts, and course edition promotions. Stop the song timer and
  let its active job finish before the snapshot. Hold the timer
  across deployment and any restart. Where needed, verify a
  persistent user timer mask before switching the host. Verify the
  circle is closed, no circle has the affected folders open, and the
  craft reader is ready to advance from canonical main.
- [ ] Re-fetch both heads and the canonical Pages commit after the last
  old-format publication. Compare the deployed live Atom, route list,
  and boundary artifacts against it, allowing for Pages polling.
  Compare the two pin repositories' heads with their rehearsal bases.
  Include any publication since the first rehearsal. A post-rehearsal
  cast also moves the private baseline. Rebase, reconcile, retest,
  and update the required reviews whenever input moved. Abort the
  window rather than merging an unchecked result.
- [ ] Verify the actual predecessor IDs, publication instants, old
  paths and fragments, legacy course lesson prefix and first-turn
  links, keeper and intake, and the two song cohorts in the assembled
  candidate. Compare the pending song packages with the stopped
  ledger and leave the ledger itself intact. Stage known compatible
  recovery revisions and save the old Pages commit. Check the old
  and new source/consumer pairs before activation (library record, 2).

### D2 · deploy · Switch the site and working store between circles

- [ ] With D1's exact heads and window still valid, merge the reviewed
  public patch to canonical main and land the prepared sigil-workings
  rename beside it. Keep the writers parked through the coordinated
  switch and confirm both heads. Confirm the craft submodule's remote
  serves the public merge, then apply the same submodule update used
  by circle opening and read the resulting commit back.
- [ ] Build the site from clean canonical main with
  `(cd tools/frames && corepack pnpm install --frozen-lockfile)`,
  `sh tools/build-tool.sh site`, and `target/bin/site publish` from
  the canonical seed checkout. Read back the source named by Pages.
  Wait for live service to serve that publication before opening D3's
  checks. The timer stays held even after live Pages changes.
- [ ] Advance Part 4's pin to the actual public merge
  while the timer is held. Deploy the reviewed infra revision using
  the documented procedure. Verify the hold survives the switch and
  the installed service declares the tested executable. Start the
  pin alongside site publish, and use the service readback
  to gate resuming the job in D3.
- [ ] Before either source merge, a failure releases the old stack
  together. After a source merge, keep writers parked and finish
  the matching switch, or recover the public and private source
  with coordinated forward commits. If the new Pages tree has
  never been pushed, leave the prior Pages tree served during source
  recovery. After a Pages push, fix forward on the new contract
  from canonical main, keeping every exposed canonical and legacy
  address and the syndicated IDs and instants. Verify both cohorts
  before reopening the writers. Preserve the ledger and keep the
  Thread assignments in the private migration record through recovery.

### D3 · deploy · Verify live compatibility and resume normal work

- [ ] Repeat Task 1.1's comparison with live HTML, Markdown, and Atom
  after Pages serves the new source. Exercise old URLs and inbound
  fragments including released YouTube and First Turn links, canonical
  station and entry pages, Map order, Thread order, the dial, and
  statistics attribution. Compare the complete baseline Atom set
  and verify the canonical alternates and on-page song sections.
- [ ] Use the rebuilt course author to verify the released sources from
  the private workspace. Smoke-check the existing member reading and
  practice routes without changing editions or member state.
  Confirm the private keeper and intake use the new contract and
  verify the deployed unit uses the tested executable that passes
  both old and new feed checks. Leave the timer held if deployment
  or any due-song check is pending.
- [ ] Remove the timer hold and resume it and the other writers.
  Observe the first normal run and account for each song due at
  the boundary. Confirm the
  next circle follows the published Map and the next first publication
  uses its face URL and Thread without changing legacy feed items.
  Use the release rehearsal to check both cohorts even when no
  publication or due song occurs immediately. Record live evidence
  and the remaining routine observation, if any, with the Mayor.
  The change is delivered when the live map, Thread, old addresses,
  feed continuity, course, and due-song checks all pass.

## Library

The release question was how to prove a coordinated schema cutover through
the consumers that depend on the old form. The spec's Library section
settles stable identities. The plan applies consumer checks to the rendered
candidate and stages compatible revisions together for recovery. The reading
is recorded in
`pentaxis93-library: citations/escapewheel.org/2026-12-16-wheel-architecture.md`.
The record lists no catalogue corrections.
