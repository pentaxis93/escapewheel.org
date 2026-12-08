# The Wheel's map, station numbering, entry pages, Morphology, and the welcome: implementation plan

Date: 2026-12-08. Status: planned by the plan hand `wheel-page` on
2026-12-08, on the design the operator approved at 17:12Z and its outside
review's triage. Slug: `wheel-page`. Home: escapewheel.org
(`rad:z3qzBQqJpzAQnQ1NRfUXxUT7eXNb6`).

> **For agentic workers:** Parts 1 to 4 are rig parts of escapewheel.org
> and Part 5 a rig part of sigil-craft, each built by the dispatched path
> over one convoy, slung by the Mayor. A task's bead carries its brief and
> nothing else of this plan, so every brief names what it needs from
> [Global Constraints](#global-constraints) and the spec, which the builder
> reads before the task. Steps use checkbox (`- [ ]`) syntax.
> REQUIRED SUB-SKILL for a session that works a part by hand:
> superpowers:subagent-driven-development or superpowers:executing-plans.

**Goal:** `/wheel/` becomes a compact map of the five domains; each domain's
page sets every station in one layout, numbered as the station's and read
as one column on a phone; an entry's head names its station, number first,
above the face, and its Formulation stops repeating the statement; every
entry's Morphology is short prose with heart, and the craft writes it so
from now on; the welcome's second paragraph speaks with confidence.

**Architecture:** all of the site's change is in `tools/site` (the Rust
renderer and checker), `design/components/` (the stylesheet), the sources
under `site/` and `entries/`, the documents, and the decision records. One
function names an entry station-first everywhere. A cell function sets a
station the same way on every domain page, and the ledger's place on
`/wheel/` gives way to a directory of the five zones. The Morphology's check
reads flat items. It accepts both forms while the fifteen entries are
rewritten, then refuses the nested one. The craft's skills in sigil-craft
change last, once the site serves the new rule.

**Tech Stack:** Rust (the workspace's toolchain, `rust-toolchain.toml`) with
`pulldown-cmark` as `tools/site` uses it; CSS by the design system's tokens;
Node 24 with the Playwright that `tools/frames/` pins for the browser tests;
Markdown for the sources and the craft's skills; Radicle for delivery.

**Spec:** `docs/superpowers/specs/2026-12-08-wheel-page-design.md`
(escapewheel.org), approved by the operator on 2026-12-08 at 17:12Z and
corrected by its outside review the same day. This plan restates none of its
reasons.

## Global Constraints

Every task's brief rests on these.

- **Everything committed here is public** (`AGENTS.md`). sigil-craft is
  private: public text, meaning this plan, a commit, a patch, a bead, or a
  mail, names its files by path and states only the change, never what a
  file holds.
- **Checks.** `bin/check` from the repository's root is the whole of the
  checks, and it passes at the end of every task. Narrower runs while
  working: `cargo test -p site`, one test by `cargo test -p site --test
  render <name>` or `--lib <name>`, `sh tools/build-tool.sh site` then
  `target/bin/site check`, and `node tools/frames/test-site.mjs` after
  `target/bin/site render --out target/check-a` (the browser tests read
  the render and the made-up Wheel of `tools/test/chord-site.sh`).
- **A test that holds today's layout is rewritten to hold the new one,
  never deleted to pass.** The spec's Verification names them.
- **Kept bytes do not change:** `faces/<face>/` and `vendor/wff_web/`.
- **Writing:** American English with the serial comma. The site's prose
  follows `site/voice.md` and `site/voice-passages.md`. A document that
  records an operator's decision gives its date and reason, and a later
  decision is recorded beside the first, saying what it supersedes, with
  the first kept. An amended ADR's Status reads `Accepted, amended <date>`
  and gains an `Amended <date>` paragraph, and the README's index row
  follows (`tools/test/test-adr-index.sh` holds this).
- **Text the circle reads is written to encourage, never to forbid,** with
  every guard keeping its whole line (the operator's word of 2026-12-08
  16:40Z). That covers `site/voice.md`, `site/voice-passages.md`,
  `docs/new-entry.md`'s account of the Morphology, and the craft's skills:
  each states what to write.
- **Commits:** one imperative sentence as subject, no prefix, a body for the
  reason, no `Co-Authored-By`, no session link. Under zsh, a refspec's
  variable is braced: `"${HEAD}:refs/heads/<branch>"`.

## Decisions this plan makes

These settle what the spec leaves to the build. A builder follows them, and
a reviewer holds the part to them.

### The station-first name

One function in `tools/site/src/render.rs` names an entry wherever a
surface names it by number, and `titled`, `numbered`, and `numbered_at` go:

```rust
/// An entry's name as a listing gives it: its station's number and name,
/// then the face, as `№ 1 Strength · Marrow`; a face with no station by its
/// name alone, as `Unison`. As HTML, the number in its own span, and as
/// Markdown.
fn named(entry: &Entry, parts: &[Part]) -> (String, String) {
    match (number(entry), place(parts, &entry.facts.face)) {
        (Some(n), Some(p)) => (
            format!(
                "<span class=\"number\">{}</span> {} · {}",
                escape(&n),
                escape(&p.station.name),
                escape(&entry.facts.name)
            ),
            format!("{n} {} · {}", p.station.name, entry.facts.name),
        ),
        _ => (escape(&entry.facts.name), entry.facts.name.clone()),
    }
}
```

`number(entry)` stays as it is. Where a row already names its station (a
tag page's row, a domain's cell), the number joins the station's name,
`<span class="name"><span class="number">№ 1</span> Strength</span>`, and
the face's link carries the face's name alone. A plain-text surface (a
`<title>`, an `aria-label`, the feed's `<title>`, `llms.txt`) takes the
Markdown form, which holds no markup.

### Coming soon

```rust
/// The station the marker stands beside: the one whose sequence number is
/// one more than the frontier's, wherever the sources list it. None when
/// the Wheel has no face at a station, or when no station carries that
/// number.
fn soon_station<'a>(parts: &'a [Part], entries: &[Kept]) -> Option<&'a Station> {
    let (place, _) = stands(parts, entries)?;
    let next = place.station.seq? + 1;
    parts
        .iter()
        .flat_map(|p| &p.facts.sets)
        .flat_map(|s| &s.stations)
        .find(|s| s.seq == Some(next))
}
```

`seq` is `Option<u32>` on `Station` (`source.rs`). A builder who finds it
otherwise adapts the comparison and keeps the rule. `Soon`, its `after` and
`here`, and the `SOON` marker's uses on `/wheel/` go with the map. The
domain page compares each station to `soon_station` by address
(`std::ptr::eq`).

### The station cell

On a domain's page, every station of a braided pass is:

```html
<li class="turn a made chord" id="banishing"><span class="breath a" aria-hidden="true"></span><div class="what"><div class="station-head"><span class="station-num">№ 0</span> <span class="name">Banishing</span><span class="strand-of">Clearing</span></div><span class="line">…</span><ul class="station-faces"><li><a class="face-link" href="/entries/0-salt-and-void/" tabindex="-1" aria-hidden="true">…dial…</a><a class="face-name" href="/entries/0-salt-and-void/">Salt &amp; Void</a></li><li>…Isobar…</li></ul></div></li>
```

- `made` where the station holds a face, `chord` where it holds two or more.
- An unmade station has no `.station-num` and no `.station-faces`. The
  station that `soon_station` names carries
  `<span class="soon">Coming soon</span>` after its name.
- `.strand-of` holds the strand's heading with no trailing colon. At
  `≥ 721 px` it is visually hidden (the existing rule, which keeps it for a
  screen reader). Below 721 px it shows at the row's right in quiet mono.
- A plain list's station is the same, with `class="station"` for
  `class="turn a"`, no breath, and no `.strand-of`.
- `.station-faces` is `display: flex; flex-wrap: wrap; gap: var(--space-4)
  var(--space-6)`, and each `li` a column with its name centered under its
  dial. The dial is `--geometry-face-small` (112 px wide screens, 88 px
  phones), by the liaison's answer to the review's second question, recorded
  in the spec's [Review and triage](../specs/2026-12-08-wheel-page-design.md#review-and-triage).

### The flat Morphology item

`tools/site/src/markdown.rs` gains a reader of an entry's Morphology list,
which `check.rs` uses and which replaces `grouped`, `GROUPS`, and `SONIC`
once Part 3 ends:

```rust
/// A top-level item of a Morphology's list: the words of its first line up
/// to the first colon, the prose after the colon, and whether a list stands
/// under it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub name: String,
    pub prose: String,
    pub nested: bool,
}

/// The items of `text`'s top-level lists, in order. An item whose words
/// hold no colon is named by all its words, with no prose.
#[must_use]
pub fn items(text: &str) -> Vec<Item>
```

The words are gathered as `method.rs`'s `engines` gathers them: text and
code at list depth 1, outside a block quote, a soft or hard break as one
space, so bold or plain names read alike. `nested` is set when a list opens
at depth 2 inside the item. `name` and `prose` are trimmed.

The check (`check.rs`, the Morphology's rules) holds, with these messages:

- `Horological Transmutation` once in every entry:
  `{at}/crafting.md: its Morphology holds one Horological Transmutation, a line of prose after its name`;
- `Sonic Transmutation` once with `[song]`, never without:
  `{at}/crafting.md: an entry with a song says how it was made, once, in its Morphology's Sonic Transmutation`
  and
  `{at}/crafting.md: a Sonic Transmutation stands beside a [song] in entry.toml, and this entry has none`;
- each Transmutation with prose after its colon:
  `{at}/crafting.md: its {name} gives its prose after the colon`;
- from Task 3.6 on, no list under either Transmutation:
  `{at}/crafting.md: its {name} is a line of prose, with no list under it`.

During Tasks 3.1 to 3.5, an item named exactly `Horological
Transmutation` or `Sonic Transmutation` with no colon and a list under it is
read as that item with its list standing for its prose, so the published
entries pass while they are rewritten.

### The Formulation's commentary

```rust
impl Entry {
    /// The Formulation as it is set below the statement: its text with its
    /// opening quote cut, where it opens with one, and trimmed. Empty where
    /// the Formulation holds the quote alone; None where the entry has no
    /// Formulation.
    #[must_use]
    pub fn commentary(&self) -> Option<&str>
}
```

It cuts `markdown::opening_quote(text)`'s range from the text's start and
trims the leading blank lines. The page's sections, the twin, and the feed
set the Formulation from `commentary()`, and set no Formulation where it is
empty.

## Review Focus

What the spec implies that no one task's tests show by themselves. Each
line's test is added to the task that owns it.

1. **No anchor lost.** After Part 2, every station anchor that a published
   entry's head links (`/wheel/<name>/#<anchor>`) resolves on its page
   (Task 2.5's browser test walks every entry's station link).
2. **The strand said once.** No page holds a strand's heading twice for one
   station, on a phone or wide (Task 2.2).
3. **The statement searched once.** In `search.json`, an entry's record
   holds its statement's words exactly once (Task 1.3).
4. **Unison stays apart.** No surface gives Unison a number or a station
   (Tasks 1.1, 2.3).
5. **The rewrite adds nothing.** A second reader holds each rewritten
   Morphology beside the published one for any fact the code or the
   recording does not bear out, and for anything of a wear (Task 3.5).
6. **Every page is whole at every merge.** Each part leaves `bin/check`
   passing and every published page coherent when it merges, though a
   later part may change that page again.

## Parts, in order

Five parts. Parts 1 to 4 are escapewheel.org's, and each is merged and may
be published before the next begins, in the operator's order: the entry
pages, the page that shows the Wheel with its domain pages, the Morphology
(the entries' text, which the entry pages show), and the home page. Part 5
is sigil-craft's, and waits for Part 3 to be live on escapewheel.org, since
the craft reads the voice reference as the site serves it.

Where the Morphology rewrite sits: Part 3, Tasks 3.3 and 3.4, after the
voice reference's Morphology clause is amended (Task 3.2) and before the
check refuses the nested form (Task 3.6).

**field-notes-voice.** That change's site branch (unmerged, based on
`4a331ba`) changes `site/voice.md`'s Field notes section,
`site/voice-passages.md`'s Field notes models, ADR 0015, and
`tools/site/tests/check.rs`. Of this plan, only Part 3 touches those files,
in other sections of each: the Morphology clause, a new Morphology pair, and
a second amendment paragraph of ADR 0015. Whichever of field-notes-voice and
Part 3 merges second rebases over the other. The expected conflicts are
ADR 0015's Status line and amendment paragraphs, which keep both amendments
in date order, and README's index row for ADR 0015. Parts 1, 2, and 4 touch
none of its files. field-notes-voice is further along, so Part 3 expects to
rebase over it.

**What this plan does not cover, named for the Mayor:** sigil-workings
reads the craft through a pinned pointer. Moving that pin to Part 5's merge
is a deploy step in sigil-workings, outside circle hours, as the city's
other craft changes deploy. A working whose draft predates Part 5 is brought
to the new form by the entry routine when it is published.

### Part 1: escapewheel.org, the entry pages: station-first names, the head, and the Formulation said once

Repository escapewheel.org, `rad:z3qzBQqJpzAQnQ1NRfUXxUT7eXNb6`, public,
default branch `main`, rig `escapewheel.org`. Built by the dispatched path
over one convoy of Tasks 1.1 to 1.4 in order, with `bin/check` at publish's
preflight. The part changes how every surface names an entry by number, the
entry's head, and the Formulation's text, and nothing of the Wheel's pages'
layout. The ledger's own station links (`unit`, `faces_linked`) keep
today's form until Part 2 rewrites them. The part is done when the four
tasks are on `main` and `bin/check` passes there.

**Requirements**

1. One function names an entry station-first, `№ <n> <Station> · <Face>`,
   or by its name alone for a face with no station, on the tag pages,
   `/install/`, `/approaches/`, an entry's `<title>`, the alone page, the
   door's label, the feed's entry titles, and `llms.txt`, as HTML and as
   Markdown.
2. An entry's head shows its breadcrumb ending at its strand, the line
   `№ <n> · <Station>` linked to the station's anchor, and the face's name
   as its `<h1>`; the twin opens with `# <Face>` and keeps the strand before
   the station in its place line.
3. The Formulation is set without its opening quote on the page, in the
   twin, and in the feed; an empty one is not set; the statement enters the
   search text once.
4. ADRs 0008 and 0018 and `docs/site.md` say what the site now does, with
   the operator's decision of 2026-12-08 beside the earlier ones.

#### Task 1.1: the station-first name, on every surface that numbers an entry

**Covers:** 1

**Files:**
- Modify: `tools/site/src/render.rs` (`titled`, `numbered`, `numbered_at` replaced by `named`; their callers in `alone_page`, `tag_page`, `install_page`, `approaches_page`, `door`, `describe`, `feed`, `twin::tag`, `twin::install`, `twin::approaches`, `twin::llms`, and the entry `<title>` in `render`)
- Modify: `design/components/85-tags.css` only if the tag row's number needs a style it lacks
- Test: `tools/site/tests/render.rs`

**Brief:**

Read this plan's Global Constraints and "The station-first name", and the
spec's "Station-first numbering across twins and listings". Write `named` as
given. Replace each call of `titled`, `numbered`, and `numbered_at` outside
the Wheel's map and ledger with
`named`. Those callers (`map_faces`, `unit`, `faces_linked`,
`faces_linked_md`, `twin::wheel_page`, and `twin::part`) keep `titled` and
`numbered` as they are, and Part 2 removes both with them. Replace each
other call with
`named(entry, parts).0` for HTML and `.1` for text. An entry's `<title>`
becomes `№ 1 Strength · Marrow · escapewheel.org`, and Unison's stays
`Unison · escapewheel.org`. The tag page's row sets the number with its
station's name and the face's name alone as the link, as "The station-first
name" gives it. `describe`'s fallback for an entry with no place gives the
face's name.

Tests, in `tools/site/tests/render.rs`, over `common::chords` and a face
with no station (`common::apart`): `an_entry_is_named_by_its_station_first_wherever_it_is_numbered`
(the tag page, `/install/`, `/approaches/`, the entry's `<title>`, the alone
page's `<title>` and `<h1>`, the door's `aria-label`, the feed's `<title>`,
and `llms.txt`, each holding `№ <n> <Station> · <Face>` for a single face
and for each face of a chord), and
`a_face_with_no_station_is_named_alone_everywhere` (the same surfaces,
Unison's name with no `№`). Rewrite the existing assertions that hold the
old forms, as the spec's Verification lists them, to the new ones.

Verify: `cargo test -p site`, `cargo clippy --all-targets -- -D warnings`,
and `cargo fmt --check` pass; `bin/check` passes.

Commit: `Name every numbered entry by its station first, as № 1 Strength · Marrow`.

- [ ] **Step 1: the two tests**, run; expected: fail on the old forms.
- [ ] **Step 2: `named`, and each caller moved to it.**
- [ ] **Step 3: the old assertions brought to the new forms**, the tests run; expected: pass.
- [ ] **Step 4: `bin/check`**; expected: `bin/check: everything passes`.
- [ ] **Step 5: commit.**

#### Task 1.2: the entry's head

**Covers:** 2

**Files:**
- Modify: `tools/site/src/render.rs` (`entry_page`'s head, `text_of`'s list, `twin::entry`'s opening and place line)
- Modify: `design/components/40-entry.css` (`.entry-head .number` gives way to `.station-id`)
- Test: `tools/site/tests/render.rs`, `tools/frames/test-site.mjs`

**Brief:**

Read the spec's "Entry head (upper left)". The head is the breadcrumb, then
`<div class="station-id"><span class="number">№ 1</span> · <a href="/wheel/hub/#strength">Strength</a></div>`,
then `<h1>Marrow</h1>`. The breadcrumb keeps its links to the domain and
the pass, and ends with the strand as plain text (`Charging`, or
`Charging, by the five vāyus`). Where the part has no braid it ends at the
pass, or at the domain. A face with no station keeps its breadcrumb to
`/wheel/#station-not-yet-known` and has no `.station-id`. `text_of` strips
`<div class="station-id"` to `</div>` in place of `<div class="number"`.
`.station-id`'s number is mono tabular figures at `--type-number` in quiet
ink, and its name bold Source Serif 4 at `--type-lead`, as the spec gives.
The twin opens `# Marrow` and its place line keeps the strand before the
station with `№ 1 Strength` in it (ADR 0017).

Tests: `an_entry_head_names_its_station_by_number_above_the_face` (HTML: the
breadcrumb ends at the strand with no station link in it; `.station-id`
links `/wheel/hub/#strength`; the `<h1>` is the face's name),
`an_entry_twin_opens_on_the_face_with_its_station_in_the_place_line`,
`a_face_with_no_station_has_no_station_line` (Unison), and
`a_station_name_does_not_enter_its_faces_search_text`. In
`tools/frames/test-site.mjs`, the entry head's measures read `.station-id`
where they read `.number`.

Verify: `cargo test -p site`, clippy, fmt; `bin/check` passes.

Commit: `Set an entry's station above its face, number first, and end the breadcrumb at the strand`.

- [ ] **Step 1: the tests**, run; expected: fail.
- [ ] **Step 2: the head, the twin, `text_of`, and the style.**
- [ ] **Step 3: the tests and the browser test brought to the head**; expected: pass.
- [ ] **Step 4: `bin/check`**, then commit.

#### Task 1.3: the Formulation said once

**Covers:** 3

**Files:**
- Modify: `tools/site/src/source.rs` (`Entry::commentary`)
- Modify: `tools/site/src/render.rs` (`entry_page`'s sections, `twin::entry`, `feed_content`, `text_of`'s list and its comment)
- Test: `tools/site/src/source.rs` (unit), `tools/site/tests/render.rs`, `tools/frames/test-site.mjs`

**Brief:**

Read this plan's "The Formulation's commentary" and the spec's "Formulation
without repeated Statement of intent". Add `Entry::commentary`. In each of
the three renderers, the Formulation's text is `commentary()`, and no
Formulation is set where it is empty. The page's loop over
`entry.sections` substitutes it for the `Formulation` label alone. Remove
`("<blockquote class=\"statement\"", "</blockquote>")` from `text_of` and
the sentence of its comment that says the Formulation holds the statement's
words.

Tests. In `source.rs`:
`the_commentary_is_the_formulation_without_its_opening_quote`,
`a_formulation_of_a_quote_alone_has_empty_commentary`,
`a_later_quote_stays_in_the_commentary`. In `tests/render.rs`:
`the_formulation_does_not_repeat_the_statement` (page, twin, feed: the
statement's words stand under `Statement of intent` and not under
`Formulation`), `a_formulation_of_a_quote_alone_is_not_set` (no
`id="formulation"` on the page, no `## Formulation` in the twin, no
`<h2>Formulation</h2>` in the feed), and
`an_entry_search_record_holds_its_statement_once`. In
`tools/frames/test-site.mjs`, the list of an entry's section anchors that
holds `#formulation` stays as it is for the published entries, all of
whose Formulations hold commentary; add the assertion that
`/entries/1-marrow/`'s `#formulation` section does not contain
`THIS MY WISH ANIMAL VITALITY` and its Statement of intent does.

Verify: `cargo test -p site`, clippy, fmt; `bin/check` passes.

Commit: `Set the Formulation without the statement the entry already shows, and search the statement once`.

- [ ] **Step 1: the unit and render tests**, run; expected: fail.
- [ ] **Step 2: `commentary`, the three renderers, `text_of`.**
- [ ] **Step 3: the tests**; expected: pass. Then `bin/check`, and commit.

#### Task 1.4: the records and the site's account

**Covers:** 4

**Files:**
- Modify: `docs/adr/0008-a-station-of-the-wheel-holds-its-faces-as-a-chord.md`, `docs/adr/0018-an-entry-leads-with-its-art-and-its-text-opens-with-the-lyrics.md`, `README.md` (their index rows), `docs/site.md`

**Brief:**

Read the spec's "Operator decisions" and "Architectural Decision Records",
and `docs/site.md` whole. ADR 0008 gains `Amended 2026-12-08`: the number
belongs to the station wherever an entry is named by it, with the
operator's decision of 2026-12-08 and its reason as the spec gives it (Part
2 adds the layout to the same amendment). ADR 0018 gains `Amended
2026-12-08`: the head's station line and the breadcrumb ending at the
strand, the Formulation set without its opening quote everywhere, and the
statement now searched from under the art, with the operator's reason, and
the sentence that the head's statement is left out of search recorded as
superseded. `docs/site.md`'s account of an entry's head, its Formulation,
the search text, and the numbering of listings is brought true, each change
beside the decision it supersedes.

Verify: `sh tools/test/test-adr-index.sh` passes; `bin/check` passes; a
reading of the two records and `docs/site.md` finds no sentence the site no
longer bears out about the head, the Formulation, search, or numbering.

Commit: `Record the station-first name, the entry's head, and the Formulation said once`.

- [ ] **Step 1: the two records and the index.**
- [ ] **Step 2: `docs/site.md`.**
- [ ] **Step 3: `bin/check`**, then commit.

### Part 2: escapewheel.org, the Wheel's map and its domain pages

Repository escapewheel.org, rig `escapewheel.org`, as Part 1. Built over
one convoy of Tasks 2.1 to 2.5 in order, after Part 1 is merged. It
replaces `/wheel/`'s map of passes and faces with the five zones'
directory, and sets every station on a domain's page by one cell, read as
one column on a phone. Between Tasks 2.1 and 2.3 the marker `Coming soon`
may stand on both `/wheel/` and a domain's page. The part is merged whole,
so no published page shows it twice. The part is done when the five tasks
are on `main` and `bin/check` passes there.

**Requirements**

1. Every station on a domain's page, made or not, single or chord, stands in
   the one cell this plan gives, its number on the station, each face named
   under its own dial, its anchor kept.
2. Below 721 px a braided pass is one column in the Wheel's sequence, its
   two strands' headings a legend above it, and each station's strand shown
   by its `.strand-of`, said once.
3. `Coming soon` stands beside the station after the frontier by sequence,
   on its domain's page alone.
4. `/wheel/` is the head, the dial with its key, the five zones' directory,
   and `Station not yet known`; its twin, description, `llms.txt` line, and
   search record say so.
5. A domain's twin names each made station `№ <n> **<Station>** (<strand>): <faces> — <line>`.
6. The specimen shows the directory and the cell; ADRs 0008 and 0019 and
   `docs/site.md` are brought true; the browser tests hold the new layout
   in light and dark, at 390 px and 1280 px.

#### Task 2.1: the station cell on a domain's page, and Coming soon by sequence

**Covers:** 1, 3

**Files:**
- Modify: `tools/site/src/render.rs` (`ledger`'s `Page` mode, `station_item`, `stations`, `part_page`, `soon_station`)
- Modify: `design/components/70-wheel.css`, `design/components/72-chord.css`
- Test: `tools/site/tests/render.rs`

**Brief:**

Read this plan's "The station cell" and "Coming soon", and the spec's
"Unified station cell", "The cell's markup contract", and "Coming soon".
Write one function `cell(station, strand, entries, soon, links) -> String`
that both `ledger`'s `Page` mode and `station_item` call, setting the
markup given. `part_page` computes `soon_station(parts, entries)` once and
passes it down, so `part_page` takes `parts`. The styles: the outer grid
`9px minmax(0, 1fr)` with `column-gap: var(--space-3)`, the breath at
`margin-top: calc((1lh - 9px) / 2)`, `.station-head` on one line,
`.station-num` mono tabular figures at `--type-note` in quiet ink with an
8 px gap, `.station-faces` as given. Retire `.ledger.faced`, the `.faces`
grid's rules, and the station's `.entry-link` rules where only the domain
pages used them. `.map-faces` and `Ledger::Map` stay until Task 2.3.

Tests: `a_station_is_one_cell_whether_it_holds_no_face_one_or_a_chord`
(over `common::chords`: the three forms, each `li` keeping its `id`, the
number on the station, each face named under its dial with no number),
`an_unmade_station_has_no_number`,
`coming_soon_stands_beside_the_station_after_the_frontier_by_sequence`
(frontier in the Hub; the marker on the next `seq`'s station, once across
all five pages), `no_station_is_marked_when_none_carries_the_next_sequence`.
Rewrite the domain-page assertions of `tests/render.rs` that hold the old
`turn` markup.

Verify: `cargo test -p site`, clippy, fmt; `bin/check` passes but for the
browser tests that Task 2.2 rewrites. Run `node tools/frames/test-site.mjs`
and note which fail, in the commit's body.

Commit: `Set every station of a domain's page in one cell, numbered as the station's`.

- [ ] **Step 1: the tests**, run; expected: fail.
- [ ] **Step 2: `soon_station`, `cell`, and the two callers.**
- [ ] **Step 3: the styles.**
- [ ] **Step 4: the tests**; expected: pass. Then commit.

#### Task 2.2: a pass as one column on a phone

**Covers:** 2

**Files:**
- Modify: `design/components/70-wheel.css`
- Test: `tools/frames/test-site.mjs`

**Brief:**

Read the spec's "Responsive ledger (desktop vs. phone)" and this plan's
"The station cell". At `≥ 721 px` the ledger keeps its two columns and its
center hairline. Below, `.turns` is one column in source order, which is
the Wheel's sequence; the two `.strand-head`s stand stacked above it as a
legend; `.strand-of` shows at the station head's right in quiet uppercase
mono, with no second copy of the strand written anywhere. Rewrite the
ledger's browser tests (`test-site.mjs`, the ledger's measures near
`turns`, `columns`, `across`, `paired`): wide, each strand is one column
and a clearing and the charging after it share a row; at a phone's width,
every station stands in one column, left edges equal, tops increasing in
the Wheel's sequence, each `.strand-of` visible once, and no strand's
heading appears twice in one station's text. Rewrite the chord's measures
(`.faces`, `#calcination .faces .well`) to `.station-faces`: a chord's
dials are one size, at `--geometry-face-small`, and two stand in one row
at 390 px.

Verify: `node tools/frames/test-site.mjs` passes against a fresh render;
`bin/check` passes.

Commit: `Read a pass as one column on a phone, each station's strand shown once`.

- [ ] **Step 1: the browser tests rewritten**, run; expected: fail at a phone's width.
- [ ] **Step 2: the styles.**
- [ ] **Step 3: the browser tests**; expected: pass. `bin/check`, then commit.

#### Task 2.3: `/wheel/` as the five zones' directory

**Covers:** 4

**Files:**
- Modify: `tools/site/src/render.rs` (`domains` replaced by `zones`; `figure`'s frontier line; `map_faces`, `Soon`, `SOON`'s map uses, `Ledger::Map`, `in_rows`, `unit`'s map form removed; `twin::wheel_page`; the `/wheel/` page's description; `twin::llms`'s line; `text_of`'s comment)
- Modify: `design/components/70-wheel.css` (the directory; the map's rules removed)
- Modify: `tools/test/chord-site.sh`, `tools/test/chord/` (only where they set what the map showed)
- Test: `tools/site/tests/render.rs`, `tools/frames/test-site.mjs`

**Brief:**

Read the spec's section 1 whole. The page is `<header class="part-head
wheel-head">`, then the figure, then `<section class="zones">` with the Hub
row (`.zone-hub`) and `<div class="quarters">` of four cells, then
`.apart`. Each zone's heading is a link to its page holding the kicker
(`The Hub · Spirit`, `Quarter I · Air · Dawn`), the name, and `→`; then
its italic theme; then, where the frontier stands in it, one status line
`Standing at <a href="…#sunnata">№ 10 Suññatā</a> · <a href="/wheel/hub/#pass-2-the-mind">Pass 2 · The mind</a>`
(the group's full name; for a group with no pass number, its name); then,
for a Quarter that still lists anchor seeds, its seeds as today. The key's
frontier line reads `Where the Wheel stands: <a>№ 10 Suññatā</a>, in The
Hub · Pass 2 · <a>Diaphane</a>` (each face of the station linked, joined by
` · `). The styles: the directory below a `1px solid var(--color-ink-quiet)`
rule; the Hub full width with a hairline below; the Quarters a 2×2 grid at
`≥ 721 px` with a center hairline, one column below; the arrow takes
`--color-accent` on hover with the name. The twin lists the five domains
with links, aspects, themes, and seeds, where the Wheel stands as
`№ 10 **Suññatā**`, and `Station not yet known`. The page's description and
`llms.txt` line describe the map of the five domains and say that each
domain's page holds its stations and faces.

Tests: `the_wheel_page_is_the_five_zones_directory_with_no_ledger` (no
`.ledger`, no `.turn`, no `.map-faces`, five zone links in canonical
order, `.apart` after `.zones`), `the_frontier_is_named_station_first_in_the_key_and_its_zone`,
`a_quarter_shows_its_seeds_until_its_toml_drops_them`, and
`the_wheel_twin_mirrors_the_directory`. Rewrite the `/wheel/` assertions
that hold the map. In `test-site.mjs`, replace the map's dial measures with
the directory's: at 1280 px the Quarters are two columns, at 390 px one,
and every zone link reaches its page.

Verify: `cargo test -p site`, clippy, fmt; `node tools/frames/test-site.mjs`;
`sh tools/glossary-links.sh diff` read (term links move from `/wheel/` to
the domain pages, and each first use on a page still links once);
`bin/check` passes.

Commit: `Make the Wheel's page a map of its five domains, leading to each`.

- [ ] **Step 1: the tests**, run; expected: fail.
- [ ] **Step 2: `zones`, the key's line, and the map's code removed.**
- [ ] **Step 3: the twin, the description, `llms.txt`.**
- [ ] **Step 4: the styles, the fixtures.**
- [ ] **Step 5: the tests and the glossary diff**; expected: pass, and every moved link read. `bin/check`, then commit.

#### Task 2.4: a domain's twin, station first

**Covers:** 5

**Files:**
- Modify: `tools/site/src/render.rs` (`twin::part`'s station line)
- Test: `tools/site/tests/render.rs`

**Brief:**

Read the spec's "Station-first numbering across twins and listings". A made
station's line is
`- № 4 **Dissolution** (Clearing, by solve): [Meniscus](/entries/4-meniscus/index.md) — <line>`,
a chord's faces joined by `, `, the links unnumbered, and the line after
` — ` where the station has one. An unmade station's line keeps today's form.

Tests: `a_domain_twin_names_its_made_stations_number_first_with_their_faces`
(a single face and a chord), `an_unmade_station_keeps_its_line_in_the_twin`.
Rewrite the twin assertions that hold the old form (the spec's Verification
names them).

Verify: `cargo test -p site`, clippy, fmt; `bin/check` passes.

Commit: `Write a domain's twin station first, each face linked by its name`.

- [ ] **Step 1: the tests**, run; expected: fail.
- [ ] **Step 2: the line**, the tests; expected: pass. `bin/check`, then commit.

#### Task 2.5: the specimen, the records, and the pages proven whole

**Covers:** 6

**Files:**
- Modify: `design/specimen/specimen.html` (and its stylesheet only if needed), `design/README.md` (where it describes the map)
- Modify: `docs/adr/0008-a-station-of-the-wheel-holds-its-faces-as-a-chord.md`, `docs/adr/0019-the-home-page-is-the-operator-s-welcome-and-the-wheel-and-its-ideas-have-pages-of-their-own.md`, `README.md`, `docs/site.md`
- Test: `tools/frames/test-site.mjs`

**Brief:**

Add the directory and the cell to the specimen beside what it shows, every
pair in `design/contrast.json` still valid. ADR 0008's amendment of
2026-12-08 gains the layout: one cell for every station, each face named
under its dial, one column below 721 px, `Coming soon` on the domain's page.
ADR 0019 gains `Amended 2026-12-08`: `/wheel/` is the map of the five
domains, and the passes and stations stand on their domains' pages alone.
`docs/site.md`'s account of the Wheel's page, the domain pages, the marker,
and the map's rows is brought true. Add to `test-site.mjs`, at 390 px and
1280 px, in light and dark: no horizontal overflow on `/`, `/wheel/`,
`/wheel/hub/`, `/wheel/west/`, and `/entries/1-marrow/`; and every entry's
`.station-id` link resolves to an element with that `id` on its domain's
page.

Verify: `target/bin/tokens check design/tokens.json --dark
design/tokens.dark.json --pairs design/contrast.json` passes;
`sh tools/test/test-adr-index.sh` passes; `bin/check` passes. Take the
review pack's screenshots of `/`, `/wheel/`, `/wheel/hub/`, `/wheel/west/`,
`/entries/1-marrow/`, `/entries/2-calx/`, and `/entries/9-unison/` at both
widths in both themes, for the patch's review.

Commit: `Show the directory and the cell in the specimen, and record the Wheel's pages`.

- [ ] **Step 1: the specimen, the tokens check.**
- [ ] **Step 2: the records, the index, `docs/site.md`.**
- [ ] **Step 3: the browser tests**, run; expected: pass.
- [ ] **Step 4: `bin/check`, the screenshots**, then commit.

### Part 3: escapewheel.org, the Morphology short and with heart

Repository escapewheel.org, rig `escapewheel.org`. Built over one convoy of
Tasks 3.1 to 3.6 in order. It is independent of Parts 1 and 2 in code and
may be built beside them, but it merges after Part 2 in the operator's
order. It rebases over field-notes-voice if that lands first ([Parts, in
order](#parts-in-order)). Tasks 3.3 and 3.4 are a re-pass under ADR 0014 by
the operator's decision that every published entry is rewritten, and Task
3.5 is its second reading by a session other than the one that wrote them.
The part is done when the six tasks are on `main`, `bin/check` passes
there, and the second reader's report is on the patch.

**Requirements**

1. The check reads the Morphology's flat items: the Horological
   Transmutation once, the Sonic Transmutation once exactly with a song,
   each with prose after its colon; while the entries are rewritten it also
   reads the nested form.
2. `site/voice.md`'s Morphology clause states the new form as what to
   write, with its date and reason, beside the earlier decisions it
   supersedes; `site/voice-passages.md` holds a Morphology pair for Gnomon,
   which `site check` reads.
3. All fifteen published entries' `crafting.md` are in the new form, every
   retained fact true to the face's code and the song's recording, each
   `corrected` set to the day the part lands.
4. A reader other than the writing session has read each rewritten
   Morphology beside the published one, and the glossary's links and
   definitions hold.
5. The check refuses a list under a Transmutation; `docs/new-entry.md`,
   `docs/site.md`, ADRs 0011, 0015, and 0016, and the voice reference's
   examples say what the site now holds.

#### Task 3.1: the check reads flat items, and still the nested ones

**Covers:** 1

**Files:**
- Modify: `tools/site/src/markdown.rs` (`Item`, `items`), `tools/site/src/check.rs` (the Morphology's rules in `song` and beside the Engine's)
- Test: unit tests in `markdown.rs`; `tools/site/tests/check.rs`

**Brief:**

Read this plan's "The flat Morphology item" and the spec's "How the check
reads the list". Write `items`, and move the Sonic Transmutation's count
and the new Horological rule onto it. During this task and until Task 3.6,
an item named exactly by a Transmutation's name, with no colon and a list
under it, passes. `grouped`, `GROUPS`, and `SONIC` stay until Task 3.6.

Tests. In `markdown.rs`: `items_are_named_by_their_words_up_to_the_colon`
(plain and bold), `an_item_with_a_list_under_it_is_nested`,
`an_item_with_no_colon_is_named_by_all_its_words`,
`a_quote_and_a_nested_item_are_not_top_level_items`. In `tests/check.rs`:
`a_flat_horological_transmutation_passes`,
`a_morphology_without_a_horological_transmutation_is_refused`,
`an_empty_transmutation_is_refused`,
`a_flat_sonic_transmutation_passes_beside_a_song`,
`a_sonic_transmutation_without_a_song_is_refused`,
`a_song_without_a_sonic_transmutation_is_refused`, and
`the_nested_form_passes_while_the_entries_are_rewritten`.

Verify: `cargo test -p site`, clippy, fmt; `target/bin/site check` passes
on the published entries; `bin/check` passes.

Commit: `Read the Morphology's Transmutations as flat items of prose, the nested form still accepted`.

- [ ] **Step 1: the tests**, run; expected: fail.
- [ ] **Step 2: `items`, and the check moved to it.**
- [ ] **Step 3: the tests**; expected: pass. `bin/check`, then commit.

#### Task 3.2: the voice reference and its companion

**Covers:** 2

**Files:**
- Modify: `site/voice.md` (the Morphology clause under "An entry"), `site/voice-passages.md` (Gnomon's Morphology pair, "How a pair is read"), `tools/site/src/voice.rs` (`MODELED`), `docs/site.md` (the count of modeled sections), `docs/adr/0015-the-site-speaks-as-an-observer-and-its-voice-is-held-to-one-reference.md`, `README.md`
- Test: `voice.rs`'s unit tests; `target/bin/site check`

**Brief:**

Read the spec's "Morphology: new style and structure" and "Meta-level
updates", this plan's Global Constraints on text the circle reads, and
`site/voice.md` and `site/voice-passages.md` whole. The clause states the
form as what to write: a sentence or two on what the name honors (and a
paragraph on what the song's title names), then the four items, each a line
of prose; the exact values left to the kept code, which the page draws live
and links; what the eye and the ear meet, in horology's and music's plain
words; warmth from what is shown (clause 12). It keeps "true to the face's
code in every fact of form" and "true to the recording in every fact of
sound", and its earlier reason of 2026-12-02 and 2026-12-06 stays beside
the new decision of 2026-12-08, its reason the operator's as the spec
gives it, and what it supersedes. Its passing and failing examples stay as
they are in this task; Task 3.6 mends them. Gnomon's pair stands after its
Formulation: a `fails` block that is a spec-sheet dump of a made-up face,
and a `crafting` block in the new form for the same made-up face, which
holds nothing the dump lacks. `MODELED` gains `"crafting"` (an array of
six). ADR 0015 gains `Amended 2026-12-08` for the Morphology's rule.

Tests: `voice.rs`'s companion tests pass with the new label;
`a_crafting_passage_is_read_by_the_check` (a made-up companion whose
`crafting` block breaks clause 2 is refused, at its line).

Verify: `cargo test -p site`, clippy, fmt; `target/bin/site check` passes;
`sh tools/test/test-adr-index.sh` passes; `bin/check` passes.

Commit: `State the Morphology as short prose with heart in the voice reference, with a model passage`.

- [ ] **Step 1: the test**, run; expected: fail.
- [ ] **Step 2: the clause, the pair, `MODELED`, the count.**
- [ ] **Step 3: ADR 0015 and its index row.**
- [ ] **Step 4: the tests and `bin/check`**; expected: pass. Commit.

#### Task 3.3: the Morphology rewritten, the apex and Calcination

**Covers:** 3

**Files:**
- Modify: `entries/0-salt-and-void/crafting.md`, `entries/0-isobar/crafting.md`, `entries/1-panthera/crafting.md`, `entries/1-marrow/crafting.md`, `entries/2-datum-zero/crafting.md`, `entries/2-calx/crafting.md`, and each one's `entry.toml` (`corrected`)
- Read: `faces/<face>/face/` for each; the three songs' recordings (Isobar, Marrow, Calx), by `target/bin/site song --served <entry>` or the keepers' store as `docs/song-release.md` names it

**Brief:**

Read the spec's "Morphology: new style and structure" and "Object-level
rewrite", `site/voice.md` as Task 3.2 left it, the Gnomon pair, and
`docs/new-entry.md`'s routine for a re-pass. For each entry, read its
published `crafting.md` whole and its face's `watchface.xml`. Write the new
`crafting.md`: the name's sentence as it stands, reworded only where the
reference asks; for a song, the title's paragraph as it stands; then
`- Engine: …` as it stands; `- Symbolic Reduction: …` with each clause's
kept letters and count, the core payload's count, and the full unique set
with its count (or, for a letter-wheel entry, the two clauses with their
kept letters and positions); `- Horological Transmutation: …` in two to
four sentences; and `- Sonic Transmutation: …` in two or three sentences
where there is a song. Every fact kept is one the published text gives and
the code or the recording bears out. Nothing is added that the published
text does not hold, and no fact of a wear enters. Set each `corrected` to
the day the part will land; if that day moves, Task 3.6 sets it again.

Verify: `target/bin/site check` passes; `bin/check` passes; each new
`crafting.md` holds no hex code, no `pt` or `px`, no decimal degree
(`grep -n -E '#[0-9A-Fa-f]{6}|[0-9] ?(pt|px)\b|[0-9]\.[0-9]+°' entries/{0,1,2}-*/crafting.md`
prints nothing).

Commit: `Rewrite the Morphology of the apex's and Calcination's faces as short prose`.

- [ ] **Step 1: the six entries, one at a time, each against its code (and recording).**
- [ ] **Step 2: `site check`, the grep, `bin/check`**; expected: pass, nothing printed. Commit.

#### Task 3.4: the Morphology rewritten, Pass 1's later stations, Pass 2, and Unison

**Covers:** 3

**Files:**
- Modify: `entries/3-tide-basin/crafting.md`, `entries/4-meniscus/crafting.md`, `entries/5-nadir/crafting.md`, `entries/6-cupel/crafting.md`, `entries/7-athanor/crafting.md`, `entries/8-thermal/crafting.md`, `entries/9-perfusion/crafting.md`, `entries/9-unison/crafting.md`, `entries/10-diaphane/crafting.md`, and each one's `entry.toml` (`corrected`)
- Read: `faces/<face>/face/` for each

**Brief:**

As Task 3.3's brief, for these nine entries, none of which has a song.

Verify: `target/bin/site check` passes; `bin/check` passes; the grep of
Task 3.3 over `entries/{3,4,5,6,7,8,9,10}-*/crafting.md` prints nothing.

Commit: `Rewrite the Morphology of Pass 1's later faces, Pass 2's, and Unison's as short prose`.

- [ ] **Step 1: the nine entries, each against its code.**
- [ ] **Step 2: `site check`, the grep, `bin/check`**; expected: pass. Commit.

#### Task 3.5: the second reading, and the glossary

**Covers:** 4

**Files:**
- Modify: only what the reading finds, in the fifteen `crafting.md` files; `site/glossary.toml` only where a definition is made untrue
- Read: `git show main:entries/<entry>/crafting.md` beside each new one; `faces/<face>/face/`

**Brief:**

A session other than the one that worked Tasks 3.3 and 3.4 reads each of
the fifteen rewritten Morphologies beside its published text, for anything
added, for any fact the code or the recording does not bear out, for
anything of a wear, and against `site/voice.md`'s clauses. It mends what
it finds and lists, in the commit's body, each entry and what it mended or
that it found nothing. Then `sh tools/glossary-links.sh diff` is read: each
term link the rewrite makes or unmakes is right, and each definition of
`site/glossary.toml` that the Morphologies bear on (Morphology, Symbolic
reduction, and any the diff names) is still true. A definition made untrue
is mended and resealed with `target/bin/site seal <name>`, and given a
second reading by the same rule.

Verify: `bin/check` passes; the commit's body lists all fifteen entries.

Commit: `Read the rewritten Morphologies against the published text, the code, and the recordings`.

- [ ] **Step 1: the fifteen readings, mended where found.**
- [ ] **Step 2: the glossary diff and the definitions.**
- [ ] **Step 3: `bin/check`**, then commit with the list.

#### Task 3.6: the nested form refused, and the records

**Covers:** 5

**Files:**
- Modify: `tools/site/src/markdown.rs` (`grouped`, `GROUPS`, `SONIC` removed, with their tests; the published-entry test rewritten to the flat form), `tools/site/src/check.rs`
- Modify: `site/voice.md` (the Morphology clause's examples), `docs/new-entry.md`, `docs/site.md`, `docs/adr/0011-a-song-s-audio-is-kept-outside-the-repository-and-named-by-its-bytes.md`, `docs/adr/0016-an-entry-proceeds-from-what-can-be-checked-to-what-was-observed-and-nothing-on-the-site-is-folded.md`, `README.md`
- Test: `tools/site/tests/check.rs`, `markdown.rs`'s unit tests

**Brief:**

Remove the nested form's acceptance: a list under either Transmutation is
refused with the message this plan gives. The unit test that held every
published entry to a nested Horological Transmutation holds each to the
flat one. In `site/voice.md`, the Morphology clause's passing example
becomes a sentence of a rewritten entry, quoted as it now stands, and
Datum Zero's earlier example is recorded as mended. Its failing example
quotes a spec-sheet sentence of a published entry from before this change,
marked as mended. `docs/new-entry.md`'s account of the Morphology and the
join of section 5 gives the flat form: the song's paragraph after the
face's, its one item `- Sonic Transmutation: …` after the face's last
item. `docs/site.md`'s "The song's making", the open lists, and the check's
list are brought true, each beside the decision of 2026-12-02 or 2026-12-03
it supersedes, keeping that nothing is folded. ADRs 0011 and 0016 gain
`Amended 2026-12-08` as the spec gives. If the part's landing day has moved
since Task 3.3, set every `corrected` to it.

Tests: `a_list_under_a_transmutation_is_refused` (Horological and Sonic),
and the rewritten published-entry test.

Verify: `cargo test -p site`, clippy, fmt; `target/bin/site check` passes;
`sh tools/test/test-adr-index.sh` passes; `bin/check` passes.

Commit: `Refuse a list under a Transmutation, and record the Morphology's short form`.

- [ ] **Step 1: the tests**, run; expected: fail.
- [ ] **Step 2: the check, `grouped` removed.**
- [ ] **Step 3: the examples, the routine, the site's account, the records.**
- [ ] **Step 4: `bin/check`**; expected: pass. Commit.

### Part 4: escapewheel.org, the welcome's second paragraph

Repository escapewheel.org, rig `escapewheel.org`. Built over one convoy of
Task 4.1, after Part 3 is merged. The welcome speaks as the operator, so its
words are theirs: the spec's section 4 gives the paragraph they approved,
and the spec's [Review and triage](../specs/2026-12-08-wheel-page-design.md#review-and-triage)
records their answer on how it stands beside their decision of 2026-12-06.
The part is done when the task is on `main` and `bin/check` passes there.

**Requirements**

1. `site/copy/door.md`'s second paragraph is the operator's approved text of
   2026-12-08, word for word, and nothing else of the door changes.
2. `docs/site.md` and ADR 0019 record the new paragraph's decision beside
   the operator's decision of 2026-12-06 as a refinement of it: the welcome
   still names no source and speaks as the maker's own understanding, which
   is no longer marked as tentative.

#### Task 4.1: the paragraph and its record

**Covers:** 1, 2

**Files:**
- Modify: `site/copy/door.md`, `docs/site.md` (the welcome's account), `docs/adr/0019-the-home-page-is-the-operator-s-welcome-and-the-wheel-and-its-ideas-have-pages-of-their-own.md`, `README.md`

**Brief:**

Read the spec's section 4 and its Review and triage. Replace the second
paragraph of `site/copy/door.md` with the approved text, keeping its line
width as the file sets it. In `docs/site.md`, beside the second decision of
2026-12-06 (that the welcome names no source for the defense mechanism and
speaks of it as the maker's own understanding), record the operator's
decision of 2026-12-08 (asked for at 16:20Z, the paragraph approved at
16:44Z) with its reason, to make the voice a little more confident, and a
little more compassionate and warm. Record it as a refinement of the
decision of 2026-12-06, not a reversal: that decision still holds in what it
settled, since the welcome names no source and speaks as the maker's own
understanding, at the door where the maker speaks for themselves, so clause
8 stays answered as before. What changes is that the understanding is no
longer marked as tentative. ADR 0019 gains the same, under its amendment of
2026-12-08 that Part 2 wrote.

Verify: `target/bin/site check` passes (the door's clauses); `sh
tools/test/test-adr-index.sh` passes; `bin/check` passes; the rendered `/`
shows the paragraph and the screenshot of `/` at both widths and themes is
on the patch.

Commit: `Speak the welcome's second paragraph with confidence, as the operator approved`.

- [ ] **Step 1: the paragraph.**
- [ ] **Step 2: the records.**
- [ ] **Step 3: `bin/check`**, then commit.

### Part 5: sigil-craft, the craft writes the Morphology short and with heart

Repository sigil-craft, `rad:z3Sog9utKVCh7LtJbeexN6qzijvgL`, private,
default branch `main`, rig `sigil-craft`. Built over one convoy of Tasks
5.1 and 5.2, after Part 3 is merged and published, so that the voice
reference the craft reads at `https://escapewheel.org/voice.md` holds the
new rule. The repository is private: these briefs name its files by path
and give the change in the spec's terms, and the builder reads each file
whole before changing it, by that repository's `AGENTS.md`. Its rule of
one home holds: the site's voice is `site/voice.md`'s, which a skill names
by clause. The part is done when both tasks are on `main`. Moving
sigil-workings' pin to it is the deploy's ([Parts, in order](#parts-in-order)).

**Requirements**

1. The face's renderer writes the draft's Morphology in the site's new form:
   the name's sentence, then `Engine`, `Symbolic Reduction`, and
   `Horological Transmutation`, each a line of prose, the exact values left
   in the face's code, and the entry's common standard says the same.
2. The song's renderer writes `song-crafting.md` as the title's paragraph
   and one flat item, `- Sonic Transmutation: …`, in two or three sentences.
3. Every changed line says what to write, and every guard keeps its whole
   line; `bin/check` passes.

#### Task 5.1: the face's Morphology in the craft

**Covers:** 1, 3

**Files:**
- Modify: `skills/pujie-sigils/SKILL.md` (its Morphology rule and Step 7's line on the public draft), `skills/archetypal-invocation/references/site_entry_standard.md` (its rule on describing the face in the entry)

**Brief:**

Read escapewheel.org's spec, "Morphology: new style and structure", and the
voice reference's Morphology clause as Part 3 left it. Bring the two files'
rules for the entry's Morphology to that form, as what to write, pointing to
the voice reference's clause rather than restating it. The rule that every
fact of form is read back from the validated face's layers stays whole. The
private notes keep the full specification. The public draft gives what the
eye meets, and leaves the exact values to the code the site draws.

Verify: `bin/check` passes in sigil-craft; a reading of both files finds no
line that still asks the public draft for the retired sub-headings or for
exact values.

Commit: `Write the face's Morphology as short prose with heart, as the site's voice now asks`.

- [ ] **Step 1: both files, each read whole first.**
- [ ] **Step 2: `bin/check`**, then commit.

#### Task 5.2: the song's Morphology in the craft

**Covers:** 2, 3

**Files:**
- Modify: `skills/suno-sigils/SKILL.md` (its rule for `entry/song-crafting.md`)

**Brief:**

As Task 5.1, for the song: `song-crafting.md` is the paragraph on what the
title names, then one flat item, `- Sonic Transmutation: …`, two or three
sentences in plain musical terms, as the voice reference's clause gives it.
Every fact of sound still rests on the recording.

Verify: `bin/check` passes in sigil-craft; a reading of the file finds no
line that still asks for a list under the Sonic Transmutation.

Commit: `Write the song's Sonic Transmutation as one item of prose, as the site's voice now asks`.

- [ ] **Step 1: the file, read whole first.**
- [ ] **Step 2: `bin/check`**, then commit.

## Library

This plan's charge is not a `phase:plan` bead, so by the hand's rule it
consulted no library. The spec has no Library section, since the design
was the operator's own session.

## Derive's dry run

Each part was run through `gc weforge-method derive --dry-run` before this
plan was called done. The plan hand's closing mail gives each result.
