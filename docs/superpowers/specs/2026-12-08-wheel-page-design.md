# wheel-page: The Wheel's map, station numbering, entry pages, Morphology, and the welcome

Date: 2026-12-08
Slug: wheel-page
Home: escapewheel.org (`rad:z3qzBQqJpzAQnQ1NRfUXxUT7eXNb6`)

## Intent

The operator's intent for this design iteration is to simplify escapewheel.org's
Wheel overview into a clear high-level map of the five domains with navigation
to each domain's own page, align how stations and their faces are numbered and
laid out across the domain and entry pages, remove repetition on entry pages,
make every entry's Morphology short, pithy, and written with heart (and encode
that standard for future workings), and give the home page welcome's second
paragraph a more confident, compassionate, and warm voice.

The operator wrote this design with Gemini 4 Neon in their own design session
and approved it at 2026-12-08 17:12Z. A model of another family reviewed it
the same day, and the plan hand took the corrections that change no decision
of the operator's into the text below.
[Review and triage](#review-and-triage) lists them, with the questions that
went to the operator and their answers.

## Non-goals

- The dial's figure on `/wheel/`, its SVG, and its coordinates do not change.
- An unworked Quarter's page keeps its head, anchor seeds, four layers, and
  foot path.
- The rewrite of an entry touches its `crafting.md` and its `corrected` date
  alone. Field notes, Reflections, Function and role, Operational synthesis,
  Formulation's prose, lyrics, songs, and kept face bytes stay as they are.
- No page gains a fold: every section stays open
  ([ADR 0016](../../adr/0016-an-entry-proceeds-from-what-can-be-checked-to-what-was-observed-and-nothing-on-the-site-is-folded.md)).
- The welcome changes in its second paragraph alone.
- No route or anchor that a published page or link reaches goes away:
  `/wheel/`, `/wheel/<name>/`, every station's anchor on its domain's page,
  `/wheel/#station-not-yet-known`, and every entry's section anchors (except
  `#formulation` on an entry whose Formulation would be empty, of which none
  is published) all remain.

## Operator decisions

Every decision below is the operator's of 2026-12-08, recorded with its reason
(where they gave no separate reason, this says so).

- **Scope: one design iteration covering all four areas.** The redesign covers
  `/wheel/` and all five domain pages (`/wheel/<name>/`), the entry pages'
  upper-left head and Formulation, every entry's Morphology at both object and
  meta level, and the home page welcome's second paragraph. Reason: it is one
  design iteration, best run in one pass across multiple sections, with
  implementation context isolated by subagents as needed.
- **The Wheel overview (`/wheel/`) becomes a compact five-domain map and
  navigator.** The Hub's pass-by-pass ledger leaves `/wheel/` so each of the
  five zones (the Hub and the four Quarters) lives on its own page, while
  `/wheel/` shows the five-domain dial over a compact, clickable five-zone
  directory, with `Station not yet known` kept beneath. Reason: `/wheel/` as it
  stood was far too complicated; splitting the five zones onto their own pages
  with one high-level map makes the information digestible.
- **Numbers belong to stations, not to watch faces.** Wherever a station and
  its faces appear together—on `/wheel/`, on `/wheel/<name>/`, on entry pages,
  and in listings—`№ <n>` attaches to the station, and the faces cast there
  stand inside it as its harmonics. Reason: the current layout made the number
  read as the watch face's number rather than the station's.
- **Single-face stations and chords align identically on domain pages, and a
  phone renders a pass as one braided column in sequence.** Every station in a
  domain's pass uses the same alignment whether it holds zero, one, or several
  faces, with each face named directly beneath its dial. Below 721 px, a pass
  flows in one column in canonical Wheel order instead of two narrow columns.
  The operator approved this layout and gave no separate reason beyond making
  stations line up visually the same way.
- **Entry page upper-left head and Formulation.** The entry head shows the
  station's number and name above the face's name, followed unchanged by the
  face, switcher, song, lyrics, Statement of intent, Chord, Metadata, and date.
  Formulation no longer repeats the Statement of intent. Reason: the left
  column already presents the Statement of intent cleanly, so repeating it in
  Formulation is redundant.
- **Morphology: short, pithy, written with heart, at object and meta level.**
  The rigid nested sub-bullet template (`Palette and material`, `Kinetic
  choreography`, `Stealth ambient mode`, `Arc and ending`, etc.) and spec-sheet
  details (hex codes, point widths, degree decimals, rendering boilerplate) are
  retired in favor of short prose per transmutation. Every published entry is
  rewritten to this standard (object level), and the site's voice reference,
  model passages, entry routine, and checks are updated so future workings
  follow it (meta level). Reason: the current Morphology sections are far too
  long and look machine-generated; they should read as short, pithy, and
  written with heart.
  The operator's decision of 2026-12-16 supersedes the published half of
  this: no surface shows an entry's Morphology, so the rewrite of every
  published Morphology no longer serves the page. Reason: the section is very
  long and adds nothing for the reader. The Morphology stays in the source as
  the record of the making, and whether its form changes is not settled
  there ([docs/site.md](../../site.md#the-morphology-stays-in-the-source)).
- **Home page welcome (`site/copy/door.md`), paragraph 2.** The operator
  approved the revised second paragraph below, removing the hedging ("As I
  understand it"). Reason: to make the voice more confident and a little more
  compassionate and warm.

---

## 1. The Wheel overview (`/wheel/`)

`/wheel/` is the high-level atlas of the five domains and the router into each
domain's own page. It no longer expands any domain's passes, stations, or face
grids.

### Page structure

1. **Page head.** Replaces the stacked uppercase mono labels (`THE WHEEL`
   over `THE FIVE DOMAINS`) with the domain pages' own head, in their markup:
   `<header class="part-head wheel-head"><div class="part-label">The five
   domains</div><h1>The Wheel</h1></header>`. The label's words come from
   `domains_heading` as today. `.part-label` stays out of the search text, as
   it is on a domain's page, and `.wheel-head` holds only what differs from
   `.part-head`, if anything.
2. **The dial and its key (`.wheel-figure`).** Unchanged in visual grammar and
   SVG coordinates: dial on the left, key beside it on desktop (`≥ 900 px`),
   stacked below on narrower screens. Every domain on the dial links directly
   to `/wheel/<name>/`.
   - **Station-first frontier line in the key:** The hand's key line attaches
     the number to the station rather than the face:
     `Where the Wheel stands: № 10 Suññatā, in The Hub · Pass 2 · Diaphane`
     (linking `№ 10 Suññatā` to `/wheel/hub/#sunnata` and each face of that
     station—`Diaphane`, or faces separated by ` · ` for a chord—to its entry).
3. **Five-zone directory (`<section class="zones">`).** Separated below the
   figure by a `1px solid var(--color-ink-quiet)` rule, ordered in the Wheel's
   canonical order:
   - **The Hub (`.zone-hub`)** spans full width at the top of the directory,
     bounded below by a hairline. Its heading links to `/wheel/hub/` with its
     mono kicker (`The Hub · Spirit`), bold serif name (`The vessel and the
     engine`), and a quiet right-aligned arrow (`→`) that takes `--color-accent`
     on hover alongside the name. Below the heading sit its italic theme
     (`Clearing and ignition`) and, when the frontier stands in the Hub, one
     quiet mono status line linking to the frontier station and its pass
     (`Standing at № 10 Suññatā · Pass 2 · The mind`). No pass list, station
     list, or watch face grid appears inside the Hub row.
   - **Quarters I–IV (`.quarters`)** stand directly beneath the Hub in a
     hairline-ruled **2×2 grid** on desktop (`≥ 721 px`, with a center vertical
     hairline between odd and even columns) and a **single stacked column** on
     phones (`≤ 720 px`), ordered clockwise: East, South, West, North. Each
     Quarter cell shows its linked heading (`Quarter I · Air · Dawn` / `East` /
     `→`), its italic theme, and—while unworked—its lozenge-marked anchor seeds
     linking to `/wheel/<name>/#<seed>`. Once a Quarter gains passes, its cell
     shows the same compact frontier status line when the frontier stands there
     (and keeps its anchor seeds only while they remain in its `.toml` file);
     it never expands pass ledgers or face grids on `/wheel/`.
4. **Faces with no station yet (`<section class="apart">`).** Stands beneath
   the five zones, separated by a hairline rule, outside the five-domain
   directory. Its content and behavior remain as recorded in
   [ADR 0013](../../adr/0013-a-face-of-the-wheel-is-a-sibling-at-its-station-or-has-no-station-yet.md):
   the heading (`Station not yet known`), each face's sentence, and its live
   small dial over its unnumbered name linking to its entry.

`/wheel/` shows no `Coming soon` marker: the frontier's status line says where
the Wheel stands, and the marker stands on the domain page
([Coming soon](#coming-soon)). The page's search record keeps the words of the
directory and of `Station not yet known`. The names of stations and faces
leave it, and each domain's page holds them in its own record.

Three texts describe `/wheel/` as holding every face at its station, and are
brought true by this change: the page's description (`render.rs`, the
`/wheel/` page's `Page`), its line in `llms.txt`, and the Wheel page's
account in `docs/site.md`.

### Markdown twin (`/wheel/index.md`)

`/wheel/index.md` mirrors the simplified page: the page title, the one-line
statement of where the Wheel stands (using station-first numbering, as
`№ 10 **Suññatā**`), the five domains with their links, aspects, themes, and
anchor seeds (without expanding pass or station ledgers), and `Station not yet
known` at the end.

---

## 2. The domain pages (`/wheel/<name>/`) and station numbering

Each domain page (`/wheel/hub/`, `/wheel/east/`, `/wheel/south/`,
`/wheel/west/`, `/wheel/north/`) is the full home of that domain's telling,
seeds, layers, passes, stations, and faces.

### Unified station cell

Every station inside a braided pass ledger (`.turn`) uses **one invariant
layout** whether it holds zero faces, one face, or a chord of two or more faces:

- **Outer grid:** `grid-template-columns: 9px minmax(0, 1fr)` with
  `column-gap: var(--space-3)`. The breath bead (`○` for clearing, `●` for
  charging) stays pinned in column 1, optically aligned with the first line of
  the station header (`margin-top: calc((1lh - 9px) / 2)`). It never shifts
  down to a second row, and no empty dial track is reserved beside unmade
  stations.
- **Content stack (column 2), top to bottom:**
  1. **Station header (`.station-head`):**
     - For a made station (holding one or more published entries):
       `<span class="station-num">№ 0</span>` in IBM Plex Mono tabular figures
       (`--type-note`, quiet ink, `8 px` gap) followed directly by
       `<span class="name">Banishing</span>` in bold Source Serif 4.
     - For an unmade station: `<span class="name">Animitta</span>` alone in
       quiet ink (no number, preserving the rule that the site states no count
       of workings).
     - On the single unmade station immediately following the Wheel's frontier,
       the quiet uppercase mono marker `Coming soon` (`.soon`) sits beside the
       station name in the header row. (Because the ledger leaves `/wheel/`,
       this marker moves to the domain page where the frontier sits.)
       [Coming soon](#coming-soon) says which station that is.
  2. **Station description (`.line`):** The station's line in quiet ink, full
     width of the content column, with glossary links as today.
  3. **Faces row (`<ul class="station-faces">`, rendered only when made):**
     A wrapping horizontal flex row (`gap: var(--space-4) var(--space-6)`)
     aligned to the left edge of column 2. Each face in casting order is one
     `<li>` containing:
     - its linked live small dial (`.face-link > .well`, `112 px` dial on
       desktop, `88 px` dial on phones, the site's small-face token
       `--geometry-face-small`, `tabindex="-1" aria-hidden="true"` for
       pointers, matching the existing accessibility pattern); and
     - **its own face name** (`<a class="face-name" href="/entries/…">`) centered
       directly underneath its dial, in IBM Plex Mono (`--type-note`), with no
       station number attached.

Single-face stations (`№ 4 Dissolution` → `[dial] Meniscus`) and chords
(`№ 0 Banishing` → `[dial] Salt & Void` `[dial] Isobar`) therefore share exact
vertical and horizontal alignment down every column. A chord of three or more
faces wraps naturally within `.station-faces` at the same dial size without
shrinking single faces or pushing text out of line.

Non-braided plain station lists (`.stations`, if any domain uses a single
unpaired set) adopt the same station-header-over-faces structure so every
domain page speaks one visual grammar. The tag pages build their rows by
their own function and keep their layout. Only their numbering changes
([Station-first numbering](#station-first-numbering-across-twins-and-listings)).

### The cell's markup contract

What a link, a test, or a style reaches stays where it is:

- Each station is still an `<li>` carrying its anchor as `id`
  (`id="sunnata"`), so `/wheel/hub/#sunnata` and every entry head's station
  link still land, and the `:target` highlight still applies to the cell.
- A braided pass's station keeps `class="turn a"` or `class="turn b"`, with
  `made` where it holds a face and `chord` where it holds two or more. A
  plain list's station keeps `class="station"`, with the same two
  modifiers.
- `.strand-of` stays the one place that names a station's strand. On phones
  it is the visible strand tag, set at the right of the station's header row
  in quiet mono with no trailing colon. At `≥ 721 px` it is visually hidden,
  as today. No second copy of the strand's name is written, so the strand is
  said once
  ([ADR 0017](../../adr/0017-whether-a-working-clears-or-charges-is-said-once-by-the-strand-it-stands-in.md)).
- Retired: the station's `.entry-link` with its number, the `.faces` grid
  that shrank a chord's dials, the ledger's `.faced` modifier, and the
  `.map-faces` and `.map-face` figures on `/wheel/` (`.apart`'s own figures
  keep their class). `design/components/70-wheel.css` and
  `design/components/72-chord.css` lose the rules that only these served.

### Coming soon

The marker stands beside the station whose sequence number (`seq` in
`site/wheel/<n>-<name>.toml`) is one more than the frontier's, on whichever
domain's page that station stands. The frontier is the highest-numbered
station holding a face, as `stands` finds it. Where no station of the
sources carries that number, as when the next station belongs to a pass or a
domain whose stations are not yet listed, no marker stands anywhere. The
marker is found from the sources, not from the order in which a page is
written, so each domain's page can find it alone. `docs/site.md`'s account of
the marker and ADR 0008's sentence that the map shows it are brought true.

### Responsive ledger (desktop vs. phone)

- **Desktop (`≥ 721 px`):** Keeps the two-column Clearing (left) | Charging
  (right) ledger separated by a center hairline, with each strand's `<h3>`
  heading above its column and rows advancing turn by turn in canonical Wheel
  order.
- **Phone (`≤ 720 px`):** Switches the ledger to a **single braided column** in
  canonical Wheel sequence (`№ 0 Banishing`, `№ 1 Strength`, `№ 2 Calcination`,
  `№ 3 Prāṇa`, …):
  - The pass's two strand headings stand cleanly stacked as a compact two-line
    legend above the turns list (`○ Clearing, by solve` / `● Charging, by the
    five vāyus`).
  - Each turn keeps its breath bead on the left and shows a quiet right-aligned
    mono strand tag (`Clearing` or `Charging`) on its station header row (hidden
    at `≥ 721 px` where column position already states the strand; screen
    readers still receive the full `.strand-of` heading text).
  - Station descriptions read at comfortable full phone width, and two-face
    chords sit side by side at `88 px` without crowding.

Unworked Quarter pages (`/wheel/east/` through `/wheel/north/`) keep their
existing head, anchor seeds, four layers, and foot path; once a Quarter gains
passes, it automatically renders with this unified ledger.

### Station-first numbering across twins and listings

Every surface that names both a station and a face attaches `№ <n>` to the
station, never to the face:

- **Domain Markdown twins (`/wheel/<name>/index.md`):** Made stations render as
  `- № 0 **Banishing** (Clearing): [Salt & Void](/entries/0-salt-and-void/index.md), [Isobar](/entries/0-isobar/index.md) — <line>`
  (and single-face stations identically, as `- № 4 **Dissolution** (Clearing, by solve): [Meniscus](/entries/4-meniscus/index.md) — <line>`),
  with the faces' links unnumbered. An unmade station's line keeps its present form,
  `- № <seq> **<Station>** (<strand>): <line>`.
- **Every surface that names an entry by number** names it station-first:
  `№ <n> <Station> · <Face>` for every entry standing at a station, whether
  or not its station holds a chord, and `<Face>` alone for a face with no
  station yet. One function gives the form, as HTML (the number in
  `<span class="number">`) and as Markdown, and replaces `titled`,
  `numbered`, and `numbered_at`. Where the code calls them today:
  - the tag pages (`/tags/<facet>/<value>/`), HTML and twin;
  - `/install/` and `/approaches/`, HTML and twin;
  - an entry's `<title>`, and so its search record's title;
  - the alone page's `<title>` and heading;
  - the door's newest face's `aria-label`;
  - the Atom feed's entry `<title>`, which changes with the same `corrected`
    date the Morphology's rewrite sets, so each item is updated once;
  - `llms.txt`'s list of entries;
  - the frontier's line in the dial's key and the `/wheel/` twin's line of
    where the Wheel stands (`№ 10 **Suññatā**`, the station's name only).
  The path's steps between entries name the face alone and do not change.
- **Design specimen (`design/specimen/specimen.html`):** Gains the five-zone
  directory and the unified station/chord cell, beside what it shows today,
  while keeping every contrast pair in `design/contrast.json` valid.

---

## 3. Entry pages and Morphology (object level and meta level)

### Entry head (upper left)

For an entry standing at a station, `.entry-head` renders three distinct lines
above the dial well:

1. **Place breadcrumb (`<nav class="place">`).** Links the domain and pass, and
   names the strand without repeating the station name:
   `The Hub / The apex / Charging` (or, in Pass 1,
   `The Hub / Pass 1 · The body / Charging, by the five vāyus`). The domain
   and the pass are links, as today; the strand is plain text, the last
   crumb. In a part with no braid the breadcrumb ends at its pass, or at the
   domain. The strand still stands before the station in reading order,
   since the station's line follows the breadcrumb, as
   [ADR 0017](../../adr/0017-whether-a-working-clears-or-charges-is-said-once-by-the-strand-it-stands-in.md)
   asks.
2. **Station line (`<div class="station-id">`).** Shows the station's number
   paired directly with the station's name, linked to its anchor on the domain's
   page:
   `№ 1 · Strength` (`№ 1` in mono tabular figures `--type-number`, quiet ink;
   `Strength` in bold Source Serif 4 `--type-lead`, linked to
   `/wheel/hub/#strength`). It replaces today's `<div class="number">`, and,
   like it, it is left out of the search text (`text_of` strips
   `<div class="station-id"`), so a station's name does not enter every
   record of its faces.
3. **Face title (`<h1>`).** The face's own name alone: `Marrow`.

Everything below the face title on the left column remains in its existing
order and format: the dial and Active/Ambient switcher, the song and lyrics,
`Statement of intent`, `Chord`, `Metadata` (data, tags, Share), and the
published date.

- **Page `<title>` and twins:** An entry's `<title>` follows the same
  station-first order (`№ 1 Strength · Marrow · escapewheel.org`), and its
  Markdown twin opens with `# Marrow` and `№ 1 Strength` in its place line.
  The twin's place line keeps the strand before the station, as ADR 0017
  asks.
- **A face with no station yet (Unison):** Preserves ADR 0013 unchanged:
  breadcrumb `Station not yet known` linking to
  `/wheel/#station-not-yet-known`, no `.station-id` line, `<h1>Unison</h1>`,
  and `<title>Unison · escapewheel.org</title>`.

### Formulation without repeated Statement of intent

- **Source format unchanged:** `entries/<n>-<face>/formulation.md` keeps its
  opening block quote (`> THIS MY WISH …`) as the single source of truth for
  the working's statement.
- **Rendered once:** The renderer extracts that opening block quote once for
  the `Statement of intent` section (left column on HTML, `## Statement of
  intent` in the Markdown twin and Atom feed) and **omits that extracted
  opening block quote from `Formulation`** on HTML, twin, and feed alike.
  `Formulation` opens directly on its commentary paragraphs.
- **Where it is cut:** three renderers set the Formulation, and each sets it
  without its opening quote: the page's `section`, the twin's entry, and the
  feed's `feed_content`. One function of `Entry` gives the Formulation's text
  without its opening quote, beside `Entry::statement`, and all three use it.
- **Edge cases:** Any *later* block quote inside `formulation.md` still renders
  in `Formulation` with its paired rules. If an entry's `formulation.md` ever
  holds only the opening block quote and no commentary paragraphs, the
  extracted statement still renders in `Statement of intent` and no empty
  `Formulation` section is emitted, on the page, in the twin, or in the
  feed. Every published Formulation holds commentary, so no published
  `#formulation` anchor goes away.
- **Search index:** Today the statement under the art is left out of the
  search text (`text_of` strips `<blockquote class="statement"`) because the
  Formulation holds its words. Once the Formulation no longer holds them,
  that strip is removed, so the statement is searched once, from its place
  under the art. `docs/site.md` and ADR 0018, which say the head's statement
  is left out of search, are brought true.

### Morphology: new style and structure

Morphology keeps its craft backbone while shedding the machine-generated
specification template:

1. **Opening line(s):** One or two crisp sentences naming what the face's name
   honors. When the entry has a song, the sentence naming what the song's
   title names follows as a paragraph of its own: the entry routine joins the
   song's making into `crafting.md` verbatim, its paragraph after the face's,
   and does not reword either (`docs/new-entry.md`, the join of section 5).
2. **Flat top-level list (no nested sub-bullet template):** Retires the rigid
   sub-headings (`Palette and material`, `Parametric encoding`, `Kinetic
   choreography`, `Stealth ambient mode`, `Lineage and voice`, `Tempo, meter,
   and key`, `Arc and ending`). Four compact top-level items stand directly in
   one list, each a line of prose after its name and a colon, with no list
   under it:
   - **`Engine:`** Names the method (`Spare Direct` or
     `Spare Direct, letter wheel`) so
     [ADR 0022](../../adr/0022-each-method-has-a-section-and-an-entrys-engine-links-to-it.md)'s
     automatic link to `/method/#…` works unchanged, plus the short launch
     phrase.
   - **`Symbolic Reduction:`** One compact item (1–2 lines). For a Spare
     Direct entry: each clause with its kept letters and their count, then
     the core payload's count and the full unique set with its count, so the
     Method page's account of what an entry's Symbolic Reduction records
     stays true (`site/copy/method.md`, Spare Direct). For a letter-wheel
     entry: its two clauses with kept letters and wheel positions, keeping
     ADR 0022's rule. The statement itself stands under the art and is not
     repeated here.
   - **`Horological Transmutation:`** Two to four vivid, pithy sentences written
     with heart: what the dial looks like in plain visual language, how it
     moves, how the sigil's numbers or letter-wheel rule live in its geometry,
     and what stays in ambient mode. The exact values, colors as hex codes,
     stroke widths, and angles, live in the kept code, which the page draws
     live and links as `watchface.xml`. The prose gives what the eye meets,
     in horology's plain words, and names a material or an effect only where
     the code bears it out.
   - **`Sonic Transmutation:`** *(Present when and only when `entry.toml` has
     `[song]`.)* Two to three crisp, musical sentences: the song's genre and
     feel, voice and instrumentation, tempo in whole beats per minute and key
     in plain musical terms, and how the reduction or letter-wheel rule
     (including any departure the recording makes) lives in the music. The
     song's form is told in words, as its arc, rather than as a string of
     section letters.

Every fact of form still rests on the face's kept code (`watchface.xml` and
images), every fact of sound still rests on the song's recording, and every
general clause of [site/voice.md](../../../site/voice.md) still binds.

**How the check reads the list.** An item is named by the words of its first
line up to the colon, at the list's top level, in plain text or in bold, as
the Engine item is read today (`method.rs`). `site check` holds that:

- `Engine:` names a supported method with a section on `/method/`, as today;
- `Horological Transmutation:` stands once in every entry, with prose after
  its colon;
- `Sonic Transmutation:` stands once, with prose after its colon, exactly
  when `entry.toml` has `[song]`, and never otherwise; and
- neither Transmutation has a list under it, so the retired template cannot
  return unnoticed.

`markdown::grouped`, which finds a Transmutation by a nested list under its
name, gives way to a reader of these flat items, and its unit test that every
published entry holds a nested Horological Transmutation is rewritten to hold
the flat form.

#### Object-level rewrite (all 15 published entries)

Authorized under
[ADR 0014](../../adr/0014-the-site-keeps-nothing-that-is-no-longer-true.md)'s
voice re-pass rule by the operator's decision of 2026-12-08 above, that every
published entry is rewritten, the implementation rewrites `crafting.md` across
all fifteen published entries. Calx was published after the design was
written and before its review, and the decision covers it:

- `entries/0-salt-and-void/crafting.md`
- `entries/0-isobar/crafting.md`
- `entries/1-panthera/crafting.md`
- `entries/1-marrow/crafting.md`
- `entries/2-datum-zero/crafting.md`
- `entries/2-calx/crafting.md`
- `entries/3-tide-basin/crafting.md`
- `entries/4-meniscus/crafting.md`
- `entries/5-nadir/crafting.md`
- `entries/6-cupel/crafting.md`
- `entries/7-athanor/crafting.md`
- `entries/8-thermal/crafting.md`
- `entries/9-perfusion/crafting.md`
- `entries/9-unison/crafting.md`
- `entries/10-diaphane/crafting.md`

The re-pass runs after the voice reference's Morphology clause is amended,
since a re-pass brings an entry within the reference as it stands. It rewords
and cuts, keeping every fact it retains true to the code, and adds nothing of
a wear.

For every entry:
- Only `crafting.md` (and `corrected` in `entry.toml`, dated to the day the
  change lands) is edited; no Field notes, Reflections, Formulation prose,
  lyrics, or kept face bytes are altered.
- Every retained fact of form is verified against `faces/<face>/face/`, and
  every fact of sound (for `0-isobar`, `1-marrow`, and `2-calx`, the three
  entries with a song) against its recording.
- `sh tools/glossary-links.sh diff` is run and reviewed; any sealed glossary
  definition made untrue by the rewrite is updated and given a second reading.
- A second reader reviews all 15 rewritten `crafting.md` files beside the
  published text before merge, per `docs/new-entry.md`.

A working drafted before this change lands and published after it is brought
to the new form by the entry routine, as any draft that misses a rule is.

#### Meta-level updates (carrying the style forward)

The circle reads these texts when it writes an entry, so each states its rule
as what to write, and every guard keeps its whole line: what a Morphology
gives, what rests on the code and the recording, and where the exact values
live (the operator's word of 2026-12-08 16:40Z, that everything the circle
reads is written to encourage, never to forbid).

1. **`site/voice.md`:** Amend the `Morphology` clause under "An entry" to state
   the new rule with its date (`2026-12-08`) and reason: short, pithy, written
   with heart; flat items for Engine, Symbolic Reduction, Horological
   Transmutation, and (when present) Sonic Transmutation, each a line of
   prose; the exact values left to the kept code, which the page draws live
   and links, and the prose giving what the eye and the ear meet. The clause
   keeps "true to the face's code in every fact of form" and "true to the
   recording in every fact of sound". Its earlier reason (the decisions of
   2026-12-02 and 2026-12-06 on why the song's making stands beside the
   face's) is kept, and the new rule is recorded beside it as superseding the
   nested form. Its passing example, Datum Zero's "Full unique consonants
   (10): …", is published text that the rewrite removes: it is replaced by a
   sentence of a rewritten entry, and the earlier example is recorded as
   mended. A failing example quotes a spec-sheet sentence of a published
   entry from before this change, marked as mended.
2. **`site/voice-passages.md`:** Add a made-up `Morphology` pair for Gnomon,
   a `fails` block (a spec-sheet dump) and a `crafting` passage in the new
   form, so later sessions and skills have a model at passage length. Its
   warmth comes from what it shows (clause 12), and its impressions are told
   as felt (clause 4). "How a pair is read" gains the Morphology's pair. Add
   `"crafting"` to `MODELED` in `tools/site/src/voice.rs` (an array of six) so
   `site check` reads it, and bring `docs/site.md`'s count of modeled
   sections to six.
3. **`docs/new-entry.md` & `docs/site.md`:** Update the Morphology's account:
   its form, the check's rule, and the join of `song-crafting.md`, whose
   paragraph still follows the face's and whose single top-level item is now
   the flat `- Sonic Transmutation: …`, set after the face's last item. Update
   the Formulation's account (the statement cut from it), the search's, and
   the Wheel page's and domain pages'. Where these documents record the
   operator's earlier decisions on the Morphology's lists (2026-12-02: the
   Sonic Transmutation as a group with a list under it; 2026-12-03: the lists
   standing open), the new decision is recorded beside them, saying what it
   supersedes. That nothing is folded still holds.
4. **`tools/site` checks (`markdown.rs`, `check.rs`, `method.rs`):** As
   [How the check reads the list](#morphology-new-style-and-structure) gives
   them, with unit tests for each rule and `site/voice.md`'s automated cases
   still passing.
5. **The craft's own rules (sigil-craft):** The circle writes each entry's
   Morphology by the craft's skills, which give the form being retired. A
   separate part of the plan, in sigil-craft, brings them to this form. The
   plan names their files by path, and public text states only the change.

---

## 4. Home page welcome (`site/copy/door.md`)

Paragraph 2 of `site/copy/door.md` is replaced with the operator-approved text
of 2026-12-08:

> That guard is the mind's own, and it stands against the very ideas most worth
> living by. Nearly everyone admires compassion, stillness, and clarity, and
> nearly everyone knows how hard they are to live out. Taking any one of them
> all the way in changes who you are. The ego does not resist out of
> stubbornness; it resists because change feels like loss, and protecting what
> already exists is its job. That is the defense mechanism of the human
> biological machine.

All other paragraphs, links, and the "Three ways in" list of `site/copy/door.md`
remain unchanged. The text keeps the clauses of `site/voice.md` that hold at
the door: it speaks for the maker, claims no effect, promotes nothing, and
links no glossary term.

The operator's decision of 2026-12-06 stands in what it settled: the welcome
names no source for the defense mechanism, and speaks of it as the maker's
own understanding, at the door where the maker speaks for themselves, which
answers the voice reference's clause 8 as before. The revision refines it:
the understanding is no longer marked as tentative. `docs/site.md` and ADR
0019 record it so, beside the decision of 2026-12-06.

---

## Architectural Decision Records

In the same change that implements this design, the following records in
`docs/adr/` are amended (keeping earlier decisions beside the amendments as
history) and `README.md`'s index is updated where statuses or dates change:

- **[ADR 0008](../../adr/0008-a-station-of-the-wheel-holds-its-faces-as-a-chord.md):**
  Station-first numbering (`№ <n>` attached to the station everywhere), unified
  station/chord layout with each face named directly beneath its dial, and
  single-column braided ledgers below 721 px.
- **[ADR 0015](../../adr/0015-the-site-speaks-as-an-observer-and-its-voice-is-held-to-one-reference.md):**
  Morphology voice rule amended in `site/voice.md` and modeled in
  `site/voice-passages.md` (short, pithy, written with heart; spec-sheet dumps
  retired).
- **[ADR 0018](../../adr/0018-an-entry-leads-with-its-art-and-its-text-opens-with-the-lyrics.md):**
  Entry head displays `№ <n> · <Station>` above the face title (with the
  redundant station name dropped from the breadcrumb), and `Formulation` omits
  the extracted opening Statement of intent across HTML, twin, and feed. The
  statement under the art enters the search text, which the record now says
  it is left out of.
- **[ADR 0011](../../adr/0011-a-song-s-audio-is-kept-outside-the-repository-and-named-by-its-bytes.md):**
  The Sonic Transmutation stays the song's making, once, exactly when the
  entry has a song, now as a flat item of prose rather than a group with a
  list under it. The operator's decision of 2026-12-02 (05:39Z) and its
  reason stand beside the amendment.
- **[ADR 0016](../../adr/0016-an-entry-proceeds-from-what-can-be-checked-to-what-was-observed-and-nothing-on-the-site-is-folded.md):**
  Its consequence that the lists under the two Transmutations stand open
  gives way: the Transmutations hold no list. Nothing is folded, as before.
- **[ADR 0019](../../adr/0019-the-home-page-is-the-operator-s-welcome-and-the-wheel-and-its-ideas-have-pages-of-their-own.md):**
  `/wheel/` becomes the compact five-domain map and navigator (moving pass and
  station ledgers exclusively to `/wheel/<name>/`), and paragraph 2 of
  `site/copy/door.md` takes the operator-approved revision of 2026-12-08.

No new ADR is required; ADR 0013 (faces with no station yet), ADR 0014 (voice
re-pass authorization, satisfied by the explicit list of 15 entries above),
ADR 0017 (the strand said once, before the station), and ADR 0022 (method
sections and Engine links) remain in force as written. The header and footer
follow the [navigation goal](../../adr/0027-best-practice-navigation-in-the-header-and-footer-is-the-top-priority.md).
Each amended record's Status reads "Accepted, amended
<date>" with an `Amended <date>` paragraph, as `tools/test/test-adr-index.sh`
holds, and the README's index rows follow.

---

## Verification

Before the implementation patch merges:

1. **Rust checks and unit tests:** `target/bin/site check` and `bin/check`
   pass. Unit tests cover:
   - `/wheel/` HTML and twin containing the five-zone directory and `Station
     not yet known` with no duplicated pass/station ledger;
   - domain pages' unified station cells (0, 1, and 2+ faces), station-first
     numbers, per-face labels, and `Coming soon` placement on the domain page;
   - station-first naming on every surface the numbering section lists
     (`/tags/`, `/install/`, `/approaches/`, `<title>`, the alone page, the
     door's label, the feed, `llms.txt`), and `<Face>` alone for Unison;
   - entry head `.station-id` (`№ <n> · <Station>`), `<title>`, non-repeated
     Statement of intent in `Formulation` (HTML, twin, feed), quote-only
     `Formulation` edge case, and single inclusion in search;
   - the flat-item checks: each Transmutation accepted with prose after its
     colon, and refused when empty, when it has a list under it, when the
     Horological Transmutation is missing, and when the Sonic Transmutation is
     missing for a song entry or present without `[song]`;
   - `site/voice.md` check passing on `site/copy/door.md`,
     `site/voice-passages.md` (its new `crafting` passage among them), and
     all 15 entries.
2. **Design system & browser tests:** `tokens check` passes on
   `design/contrast.json`. Browser assertions verify at 390 px and 1280 px, in
   both light and dark themes:
   - zero horizontal overflow on `/`, `/wheel/`, `/wheel/hub/`, `/wheel/west/`,
     and `/entries/1-marrow/`;
   - `/wheel/` displays the 2×2 Quarters grid at 1280 px and single column at
     390 px;
   - `/wheel/hub/` aligns single-face stations and chords on identical left
     edges at 1280 px, and flows as one column in canonical sequence at 390 px;
   - `/entries/1-marrow/` shows `№ 1 · Strength` above `Marrow`, its
     `Statement of intent` holds `THIS MY WISH ANIMAL VITALITY`, and its
     `#formulation` section does not. (The assertion reads those two
     sections: the Symbolic Reduction names the statement's clauses.)
   - the tests that hold today's layout are rewritten to hold the new one,
     not deleted: in `tools/frames/test-site.mjs`, the `/wheel/` map's dial
     sizes, the ledger's columns at a phone's width (now one braided column
     in sequence), the chord's `.faces` row, and `.apart` measured against
     `.domains`; in `tools/site/tests/render.rs`, the Wheel page's map and
     `Coming soon`, the `№` forms, the entry titles, and `#formulation`'s
     content; and the made-up Wheel of `tools/test/chord-site.sh` and
     `tools/test/chord/`, which the browser tests read.
3. **Visual and editorial review:** Review-pack screenshots of `/`, `/wheel/`,
   `/wheel/hub/`, `/wheel/west/`, `/entries/1-marrow/`, `/entries/2-calx/`,
   and `/entries/9-unison/` at phone and desktop widths in light and dark
   themes; `sh tools/glossary-links.sh diff` reviewed; and second-reader check
   of all 15 rewritten `crafting.md` files against their kept faces and
   recordings.

---

## Review and triage

A Sonnet reviewer read this design on 2026-12-08 against the code, the
site's standards, and its records, as a model of another family than the one
that wrote it. The plan hand took these corrections into the text above,
since each makes the design buildable or true without changing a decision of
the operator's:

- Calx, published on 2026-12-08 after the design was written, is the
  fifteenth entry, with a song, and Calcination is now a chord; the examples
  of a single-face station use Dissolution.
- `/wheel/`'s head reuses the domain pages' markup. The page shows no
  `Coming soon`, and the texts that describe it as holding every face are
  brought true.
- `Coming soon` is placed by the next station's sequence number, which each
  domain's page can find alone.
- The station cell keeps its anchor, its classes, and `.strand-of`, which on
  phones is the visible strand tag, so the strand is said once.
- Station-first naming reaches every surface that names an entry by number,
  listed with where the code writes each.
- The Formulation is cut in all three renderers by one function. The
  statement enters the search text once, from under the art, where until now
  it was left out because the Formulation held it.
- The Symbolic Reduction keeps the core payload and the full unique set, so
  the Method page stays true. The song's title sentence stays a paragraph of
  its own, so the routine's verbatim join holds. The check's rule for the
  flat items is stated.
- The meta-level texts state the Morphology's rule as what to write, by the
  operator's word of 2026-12-08 16:40Z. The voice reference's examples that
  the rewrite removes are recorded as mended, and the records of the earlier
  decisions on the Morphology's lists (docs/site.md, docs/new-entry.md, ADRs
  0011 and 0016) gain the new decision beside them.
- The craft's own rules move by a part in sigil-craft, not by a mail.
- The tests that hold today's layout are named, to be rewritten.

Two findings would have changed what the operator approved. They went to the
liaison, who answered at 2026-12-08 17:25Z:

1. The welcome's revised paragraph states the defense mechanism without "As
   I understand it". The operator's decision of 2026-12-06 was that the
   welcome names no source for it and speaks of it as the maker's own
   understanding, which answered a reading of the voice reference's clause
   8. Answer, from the operator's own decision: in their design session at
   16:20Z they asked for the hedge to go and the voice to be a little more
   confident, compassionate, and warm, and at 16:44Z they approved the
   revised paragraph. The decision of 2026-12-06 still holds in what it
   settled. The welcome still names no source and speaks as the maker's own
   understanding, which is no longer marked as tentative. It is recorded as
   a refinement of that decision, not a reversal, so clause 8 stays
   answered as before.
2. The phone size of a station's dials: the spec's 96 px, or the site's
   small-face token of 88 px, which the chord, the faces with no station,
   and the tag pages share. Answer, the liaison's own by judgment, which the
   operator may correct: 88 px. The operator approved the station's layout
   at 16:38Z, not the number, and 96 px was the design session's own
   figure. The aim, a chord's two faces side by side without crowding,
   holds at 88, and one small-face size keeps every surface consistent.

