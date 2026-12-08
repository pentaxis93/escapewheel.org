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

1. **Page head (`<header class="wheel-head">`).** Replaces the stacked uppercase
   mono labels (`THE WHEEL` over `THE FIVE DOMAINS`) with the same head pattern
   used by the domain pages: a quiet mono label (`The five domains`) over a
   bold Source Serif `<h1>The Wheel</h1>`.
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
  2. **Station description (`.line`):** The station's line in quiet ink, full
     width of the content column, with glossary links as today.
  3. **Faces row (`<ul class="station-faces">`, rendered only when made):**
     A wrapping horizontal flex row (`gap: var(--space-4) var(--space-6)`)
     aligned to the left edge of column 2. Each face in casting order is one
     `<li>` containing:
     - its linked live small dial (`.face-link > .well`, `112 px` dial on
       desktop, `96 px` dial on phones, `tabindex="-1" aria-hidden="true"` for
       pointers, matching the existing accessibility pattern); and
     - **its own face name** (`<a class="face-name" href="/entries/…">`) centered
       directly underneath its dial, in IBM Plex Mono (`--type-note`), with no
       station number attached.

Single-face stations (`№ 2 Calcination` → `[dial] Datum Zero`) and chords
(`№ 0 Banishing` → `[dial] Salt & Void` `[dial] Isobar`) therefore share exact
vertical and horizontal alignment down every column. A chord of three or more
faces wraps naturally within `.station-faces` at the same dial size without
shrinking single faces or pushing text out of line.

Non-braided plain station lists (`.stations`, if any domain uses a single
unpaired set) adopt the same station-header-over-faces structure so every
domain page speaks one visual grammar.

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
    chords sit side by side at `96 px` without crowding.

Unworked Quarter pages (`/wheel/east/` through `/wheel/north/`) keep their
existing head, anchor seeds, four layers, and foot path; once a Quarter gains
passes, it automatically renders with this unified ledger.

### Station-first numbering across twins and listings

Every surface that names both a station and a face attaches `№ <n>` to the
station, never to the face:

- **Domain Markdown twins (`/wheel/<name>/index.md`):** Made stations render as
  `- № 0 **Banishing** (Clearing): [Salt & Void](/entries/0-salt-and-void/index.md), [Isobar](/entries/0-isobar/index.md) — …`
  (and single-face stations identically, as `- № 2 **Calcination** (Clearing, by solve): [Datum Zero](/entries/2-datum-zero/index.md) — …`).
- **Multi-station listings (`/tags/<facet>/<value>/`, `/install/`,
  `/approaches/`):** `numbered_at` uses the station-first form
  `№ <n> <Station> · <Face>` for every entry that stands at a station—not only
  for chords—while a face with no station yet stays `<Face>` alone with no
  number.
- **Design specimen (`design/specimen/specimen.html`):** Updated to demonstrate
  the five-zone directory and the unified station/chord ledger (replacing the
  retired map-ledger layout) while keeping every contrast pair in
  `design/contrast.json` valid.

---

## 3. Entry pages and Morphology (object level and meta level)

### Entry head (upper left)

For an entry standing at a station, `.entry-head` renders three distinct lines
above the dial well:

1. **Place breadcrumb (`<nav class="place">`).** Links the domain and pass, and
   names the strand without repeating the station name:
   `The Hub / The apex / Charging` (or, in Pass 1,
   `The Hub / Pass 1 · The body / Charging, by the five vāyus`).
2. **Station line (`<div class="station-id">`).** Shows the station's number
   paired directly with the station's name, linked to its anchor on the domain's
   page:
   `№ 1 · Strength` (`№ 1` in mono tabular figures `--type-number`, quiet ink;
   `Strength` in bold Source Serif 4 `--type-lead`, linked to
   `/wheel/hub/#strength`).
3. **Face title (`<h1>`).** The face's own name alone: `Marrow`.

Everything below the face title on the left column remains in its existing
order and format: the dial and Active/Ambient switcher, the song and lyrics,
`Statement of intent`, `Chord`, `Metadata` (data, tags, Share), and the
published date.

- **Page `<title>` and twins:** An entry's `<title>` follows the same
  station-first order (`№ 1 Strength · Marrow · escapewheel.org`), and its
  Markdown twin opens with `# Marrow` and `№ 1 Strength` in its place line.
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
- **Edge cases:** Any *later* block quote inside `formulation.md` still renders
  in `Formulation` with its paired rules. If an entry's `formulation.md` ever
  holds only the opening block quote and no commentary paragraphs, the
  extracted statement still renders in `Statement of intent` and no empty
  `Formulation` section is emitted.
- **Search index:** Because the opening block quote is no longer repeated in
  `Formulation`, the search indexer includes the extracted statement's text
  once (rather than omitting it in both places) so statements remain
  searchable without duplication.

### Morphology: new style and structure

Morphology keeps its craft backbone while shedding the machine-generated
specification template:

1. **Opening line(s):** One or two crisp sentences naming what the face's name
   honors (and, when the entry has a song, what the song's title names).
2. **Flat top-level list (no nested sub-bullet template):** Retires the rigid
   sub-headings (`Palette and material`, `Parametric encoding`, `Kinetic
   choreography`, `Stealth ambient mode`, `Lineage and voice`, `Tempo, meter,
   and key`, `Arc and ending`). Four compact top-level items stand directly in
   one list:
   - **`Engine:`** Names the method (`Spare Direct` or
     `Spare Direct, letter wheel`) so
     [ADR 0022](../../adr/0022-each-method-has-a-section-and-an-entrys-engine-links-to-it.md)'s
     automatic link to `/method/#…` works unchanged, plus the short launch
     phrase.
   - **`Symbolic Reduction:`** One compact item (1–2 lines) holding the
     statement's clauses and counts (for Spare Direct entries) or its two
     clauses with kept letters and wheel positions (for letter-wheel entries,
     keeping ADR 0022's rule).
   - **`Horological Transmutation:`** Two to four vivid, pithy sentences written
     with heart: what the dial looks like in plain visual language, how it
     moves, how the sigil's numbers or letter-wheel rule live in its geometry,
     and what stays in ambient mode. **Excluded:** hex color codes (`#D88C56`),
     stroke widths in `pt`/`px`, degree decimals (`276.3°`), and technical
     boilerplate such as "effect-free, natively drawn"—the live rendered dial
     and linked `watchface.xml` already hold the exact bytes.
   - **`Sonic Transmutation:`** *(Present when and only when `entry.toml` has
     `[song]`.)* Two to three crisp, musical sentences: the song's genre/feel,
     voice and instrumentation, tempo and key in plain musical terms (whole
     BPM, no decimal tenths or `A–A–B–C…` section strings), and how the
     reduction or letter-wheel rule (including any recording departure) lives
     in the music.

Every fact of form still rests on the face's kept code (`watchface.xml` and
images), every fact of sound still rests on the song's recording, and every
general clause of [site/voice.md](../../../site/voice.md) still binds (no
maker's "I", no claim of effect, no promotion).

#### Object-level rewrite (all 14 published entries)

Authorized under
[ADR 0014](../../adr/0014-the-site-keeps-nothing-that-is-no-longer-true.md)'s
voice re-pass rule by the operator's decision of 2026-12-08 above, the
implementation rewrites `crafting.md` across all fourteen published entries:

- `entries/0-salt-and-void/crafting.md`
- `entries/0-isobar/crafting.md`
- `entries/1-panthera/crafting.md`
- `entries/1-marrow/crafting.md`
- `entries/2-datum-zero/crafting.md`
- `entries/3-tide-basin/crafting.md`
- `entries/4-meniscus/crafting.md`
- `entries/5-nadir/crafting.md`
- `entries/6-cupel/crafting.md`
- `entries/7-athanor/crafting.md`
- `entries/8-thermal/crafting.md`
- `entries/9-perfusion/crafting.md`
- `entries/9-unison/crafting.md`
- `entries/10-diaphane/crafting.md`

For every entry:
- Only `crafting.md` (and `corrected` in `entry.toml`, dated to the day the
  change lands) is edited; no Field notes, Reflections, Formulation prose,
  lyrics, or kept face bytes are altered.
- Every retained fact of form is verified against `faces/<face>/face/`, and
  every fact of sound (for `0-isobar` and `1-marrow`) against its recording.
- `sh tools/glossary-links.sh diff` is run and reviewed; any sealed glossary
  definition made untrue by the rewrite is updated and given a second reading.
- A second reader reviews all 14 rewritten `crafting.md` files beside the
  published text before merge, per `docs/new-entry.md`.

#### Meta-level updates (carrying the style forward)

1. **`site/voice.md`:** Amend the `Morphology` clause under "An entry" to state
   the new rule with its date (`2026-12-08`) and reason: short, pithy, written
   with heart; flat items for Engine, Symbolic Reduction, Horological
   Transmutation, and (when present) Sonic Transmutation; no nested spec-sheet
   sub-bullets, no hex codes, point sizes, degree decimals, or rendering
   boilerplate. Keep the existing passing/failing examples true (recording any
   mended earlier example as mended, and adding a mended failing spec-dump
   example from before this change).
2. **`site/voice-passages.md`:** Add a made-up `Morphology` pair (`fails`
   spec-sheet dump vs. passing `crafting` passage in the short, pithy style) so
   future sessions and skills have a concrete model at passage length, and add
   `"crafting"` to `MODELED` in `tools/site/src/voice.rs` so `site check`
   enforces it.
3. **`docs/new-entry.md` & `docs/site.md`:** Update Morphology documentation,
   the `song-crafting.md` join rule (joining the song's title sentence into the
   opening paragraph and `- Sonic Transmutation: …` as the final flat top-level
   list item), and the Formulation statement-extraction rule.
4. **`tools/site` checks (`markdown.rs`, `check.rs`, `method.rs`):** Update the
   Morphology check so `Horological Transmutation` and `Sonic Transmutation`
   are recognized as flat top-level list items (`- Sonic Transmutation: …`
   carrying non-empty prose) rather than requiring nested sub-lists, while
   continuing to enforce:
   - `Sonic Transmutation` appears exactly once iff `[song]` is set in
     `entry.toml` (and zero times otherwise);
   - `Engine:` names a supported method with a section on `/method/`; and
   - `site/voice.md`'s automated check cases still pass.
5. **Upstream handoff (outside this repository):** Once merged, the build
   session mails the liaison noting the updated `/voice.md`,
   `/voice-passages.md`, and `docs/new-entry.md` Morphology format so the
   drafting skills in `sigil-workings` produce short, pithy drafts from the
   start.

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
remain unchanged. The text satisfies every clause of `site/voice.md` that holds
at the door (no "we"/"our", no claim of effect, no exclamation or promotion,
no glossary term links).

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
  the extracted opening Statement of intent across HTML, twin, and feed.
- **[ADR 0019](../../adr/0019-the-home-page-is-the-operator-s-welcome-and-the-wheel-and-its-ideas-have-pages-of-their-own.md):**
  `/wheel/` becomes the compact five-domain map and navigator (moving pass and
  station ledgers exclusively to `/wheel/<name>/`), and paragraph 2 of
  `site/copy/door.md` takes the operator-approved revision of 2026-12-08.

No new ADR is required; ADR 0013 (faces with no station yet), ADR 0014 (voice
re-pass authorization, satisfied by the explicit list of 14 entries above),
ADR 0020 (header and grouped footer), and ADR 0022 (method sections and Engine
links) remain in force as written.

---

## Verification

Before the implementation patch merges:

1. **Rust checks and unit tests:** `target/bin/site check` and `bin/check`
   pass. Unit tests cover:
   - `/wheel/` HTML and twin containing the five-zone directory and `Station
     not yet known` with no duplicated pass/station ledger;
   - domain pages' unified station cells (0, 1, and 2+ faces), station-first
     numbers, per-face labels, and `Coming soon` placement on the domain page;
   - `numbered_at` station-first formatting on `/tags/`, `/install/`, and
     `/approaches/`;
   - entry head `.station-id` (`№ <n> · <Station>`), `<title>`, non-repeated
     Statement of intent in `Formulation` (HTML, twin, feed), quote-only
     `Formulation` edge case, and single inclusion in search;
   - `Sonic Transmutation` prose-item check (accepted with non-empty prose,
     refused when empty, refused when missing for a song entry or present
     without `[song]`);
   - `site/voice.md` check passing on `site/copy/door.md`,
     `site/voice-passages.md`, and all 14 entries.
2. **Design system & browser tests:** `tokens check` passes on
   `design/contrast.json`. Browser assertions verify at 390 px and 1280 px, in
   both light and dark themes:
   - zero horizontal overflow on `/`, `/wheel/`, `/wheel/hub/`, `/wheel/west/`,
     and `/entries/1-marrow/`;
   - `/wheel/` displays the 2×2 Quarters grid at 1280 px and single column at
     390 px;
   - `/wheel/hub/` aligns single-face stations and chords on identical left
     edges at 1280 px, and flows as one column in canonical sequence at 390 px;
   - `/entries/1-marrow/` shows `№ 1 · Strength` above `Marrow` and renders
     `THIS MY WISH ANIMAL VITALITY` once on the page (in `Statement of intent`
     and not in `Formulation`).
3. **Visual and editorial review:** Review-pack screenshots of `/`, `/wheel/`,
   `/wheel/hub/`, `/wheel/west/`, `/entries/1-marrow/`, and `/entries/9-unison/`
   at phone and desktop widths in light and dark themes; `sh
   tools/glossary-links.sh diff` reviewed; and second-reader check of all 14
   rewritten `crafting.md` files against their kept faces and recordings.
