# Emergent destination metadata

Slug: metadata-emergence

Home: escapewheel.org

Date: 2026-12-16

Status: Approved on 2026-12-16 at 14:47Z by the liaison as the operator's
envoy. It is the operator's design of that day, revised after two outside
reviews and the disposition of their findings.

Amends the
[destination metadata schema](2026-12-15-destination-metadata-schema-design.md),
the [home page cards](2026-12-15-home-page-cards-design.md), and
[the placement of a working](2026-12-16-working-placement-design.md). Its
decision record is
[ADR 0033](../../adr/0033-a-destination-s-metadata-is-claims-indexed-by-the-wheel-s-own-lenses.md),
which amends
[ADR 0029](../../adr/0029-every-destination-carries-multi-resolution-metadata-in-toml.md).
The design's two outside reviews, the
[first](2026-12-16-metadata-emergence-design-review.md) and the
[second](2026-12-16-metadata-emergence-design-review-2.md), are kept beside
it.

## Intent

A reader new to the Wheel meets a destination first as a card: a working, a
station, a Quarter, or an essay, with a few lines under its title. ADR 0029
gave each destination three authored fields for those lines (`summary`,
`concepts`, and `images`). The first population trial, Batch 1 of
metadata-population, drafted them for the home page's fourteen destinations.
The draft passed every rule and showed two limits:

1. **The traditions could not meet.** Two destinations were joined only when
   they named the same glossary term. Martin Ruland's *separatio* at Station
   6 and the *Aṣṭāṅga Hṛdaya*'s division of food into essence and waste in
   Tincture describe one act, a parting, in two traditions' words, and the
   graph held nothing in common between them. A recurring concrete figure,
   such as a hearth or a reflection in water, was a free string no structure
   could see.
2. **The summary restated the card.** A card already shows the destination's
   number, strand, title, faces, and song. Asked for a summary beside those,
   a drafter wrote a catalog abstract that repeated them.

This design replaces the three fields with one unit, a **claim**: a single
attributed sentence, or a named touchstone, that says where it comes from.
Claims are indexed by **lenses**, a small vocabulary of literal acts, bodily
sites, and concrete figures that the Wheel owns. Three things follow.

- **Destinations find each other without a hand-wired link.** Two claims
  that carry the lens `parting` stand on one shelf, whatever their
  traditions, and no file names one destination from another.
- **What a tradition says stays sealed apart from what the Wheel asserts.**
  A tradition's statement lives on a sealed glossary term, read against its
  source. A destination takes it up under that guard, and marks its own
  addition as its own.
- **A card says something.** A card composes at render time from the
  destination's compact phrase and its claims, each a sentence a newcomer
  can read without knowing the tradition.

The schema, its checks, the composition, and the craft's texts are built
here. No destination's metadata is written by this change:
metadata-population waits on it. The change's one edit of data is a
removal: where an entry already holds the retired fields, they are taken
out ([Fields already written](#fields-already-written)).

## Non-goals

- Writing any destination's claims, any lens, or any term's claims. The
  first lenses, the glossary splits they need, and Batch 1 belong to
  metadata-population.
- A view of the graph: a lens page, a contrast view, or wayfinding. This
  change builds one read-only report for the people who populate and judge
  the vocabulary, and no route.
- A graph database. The TOML in Git stays the one authority, and any
  database is a projection rebuilt from it.
- The Wheel's strands, passes, and the layout of `site/wheel/`, which are
  wheel-architecture's.
- ADR 0029's carried facts and computed Wheel and series relationships, a
  song's `style`, a braided set's `operation`, and the companion
  `site/copy/philosophy.toml`.
- Any URL, station number, feed identity, order or instant, share card,
  Philosophy redirect, or moved-fragment bookmark.
- Prose linking. A claim and a lens add no link to any page's prose and
  touch neither first-use accounting nor the glossary's locators.
- The tags and a Quarter's seeds ([The tags and the seeds stay](#the-tags-and-the-seeds-stay)).
- `site/copy/door.md` and every page's own text.

## What the operator decided

Each decision below is the operator's, with its time on 2026-12-16 (UTC)
and the reason they gave.

**At 12:36Z: this is designed before any destination is populated.** What
makes the destinations' authored metadata support emergent structure and
carry understanding, even to a reader new to the Wheel, is a change of its
own, and metadata-population's batches wait on it. Reason: even a small
improvement before population may make a large difference, and populating
first would fill the site with metadata the design may change. The glossary
stays central, since it keeps every connection grounded in a source and
apart from what the Wheel asserts.

**At 12:55Z: the design is the operator's own,** made with Gemini from a
packet of the repository's public source, and reviewed by a model of
another family before it is approved. Reason: the design's principles are
still being found, and a design whose principles are still being found
stays in the operator's chair.

**In that design: ten decisions.** Each holds in full, and is given here
in this repository's words. The design's document gives no reason for each
of them apart; the
reasons it gives for the whole are the two limits under
[Intent](#intent). The first supersedes the change's brief, which asked
that the schema be improved and not replaced.

1. Pay the cost of changing ADR 0029 and the existing specifications now,
   to build the right long-term emergent structure.
2. Bridge across traditions with a small, closed, bottom-up vocabulary that
   the Wheel owns (`own = true`), of literal operations and concrete
   anchors (motifs and bodily loci). It is an index, always paired with the
   source's own claim, and never a set of doctrinal buckets.
3. Use one uniform `[[claim]]` unit across glossary terms and destinations,
   in place of the free strings of `images`.
4. Retire `summary` from a destination's TOML. Cards, the page's
   description, and `llms.txt` compose at render time from the `line` or
   `caption` and the claims.
5. House the lenses in a sibling file, `site/lenses.toml`. Keep a reusable
   claim of a tradition on a sealed glossary term first, splitting umbrella
   terms such as `Solve` and `Vāyus`. Reserve a destination's own `source`
   for a one-off passage or a print citation that the destination's prose
   already cites.
6. Fold `concepts` into the claims. A destination's concepts and lineages
   are computed from its `takes` and `extends` claims that name glossary
   terms. A `sets-aside` claim stays in the graph as a negative boundary
   that can be asked about.
7. Compose a card by its context. A general door composes the compact
   phrase, a lead claim, and the `figures` touchstones. A discovery view
   reuses the same card and sets in the lead's place the claim that matched
   the view's question.
8. Govern `site/lenses.toml` with operator-gated growth and a non-blocking
   gap queue mirroring the glossary guard, with `site check` notices for a
   lens used once and a lens used very often. *The gate is superseded by
   the decision of 14:16Z below. The queue and the notices stand.*
9. Declare `lenses` on each destination's claim explicitly. A claim
   inherits no lens blindly from the terms it names.
10. Keep Git's TOML the one authority, with any graph database a derived
    projection. A claim's `terms` is plural, its `source` has the shape of
    a glossary source (`cite`, `at`, and an optional `url`), and it holds
    no identifier and no hand-wired edge to another destination.

**At 13:11Z: the workings drop their Cognitive instructions.** The decision
belongs to another change, and
[ADR 0032](../../adr/0032-cognitive-instructions-are-removed-from-published-pages.md)
records its first part, their removal from the pages. It bears here on
what a claim may rest on
([What a claim rests on](#what-a-claim-rests-on)).

**At 14:16Z: the lens vocabulary grows as the glossary does,** its first
seed included. A session adds a lens when a sealed source states the
operation, the locus, or the motif, and a second reader checks that its
one-line definition is literal. The operator sees every addition in the
site's lens report and rules only on a contested one. No new lens waits on
the operator. Reason: it is the same guard as the glossary, which the
operator chose to keep at the center, and daily crafting and population
never wait on the operator for a lens. It supersedes "operator-gated
growth" in decision 8, which described two different guards as one: the
glossary's is a source and a second reader, and it waits on the operator
only for a gap.

## What changes from ADR 0029, and what holds

| Aspect | ADR 0029 | This design |
| --- | --- | --- |
| Compact phrase | A station's `caption`; the `line` of a working, a domain, or an essay | Unchanged |
| `summary` | One or two authored sentences | Retired. Composed from the compact phrase and the lead claim |
| `concepts` | An authored list of canonical glossary names | Retired as a list. Computed from the terms that `takes` and `extends` claims name |
| `images` | An authored list of free strings | Retired. A touchstone is a `figures` claim |
| A join across traditions | None beyond a shared glossary term | A shared lens from `site/lenses.toml` |
| A glossary term | A definition and its sources | May also carry sealed `[[term.claim]]` records |
| Lineages | Computed from `concepts` in `LINEAGES` order | The same rule, over the computed concepts |
| A song's `style`; a set's `operation` | Optional | Unchanged |
| Enrichment | Sets no `corrected` and moves no Atom instant | Unchanged |
| What is not yet known | An empty list or an absent field | Unchanged: no claim, no lens, or a gap in the queue |

The three fields leave the program and the documents in one step, with no
interval in which both forms are accepted, because the craft's texts that
would write them change in the same patch (library record, 8).
[Fields already written](#fields-already-written) says what becomes of the
fields an entry holds by then.

## The design

### The lenses

A lens is an index key that claims share. `site/lenses.toml` holds them,
apart from the glossary, so that an everyday key such as `water` or `navel`
gains no entry on `/glossary/` and links no word of any page's prose.

A lens is one of three kinds, each literal:

- an **`operation`**: a concrete act a source text states, such as
  `parting`, `burning`, `dissolving`, `taking-in`, or `containing`;
- a **`locus`**: a bodily seat, such as `navel`, `heart`, or `throat`;
- a **`motif`**: a concrete figure or object, such as `water`, `hearth`, or
  `vessel`.

A lens is a shelf and never a statement. Two claims on one lens are two
traditions' accounts set side by side under a plain word, each in its own
terms. The lens says nothing about whether the traditions teach the same
thing, and replaces neither one's word (library record, 1 and 4). Each
record keeps its source's account as it stands and is joined to the others
by the shared key alone (library record, 3).

A doctrinal bucket, such as `harmony`, `awareness`, or `transformation`, is
no lens. The test is whether a reader can point at what the word names in
the source's passage (library record, 2).

```toml
# site/lenses.toml
[[lens]]
id = "parting"
kind = "operation"
line = "Separating a composite into distinct portions, or keeping one portion apart from what is left over."
own = true
```

- `id`: lowercase words joined by single hyphens, at most 40 characters,
  unique in the file. The rule is the tag value's.
- `kind`: `operation`, `locus`, or `motif`.
- `line`: one line of plain text that says what the lens names, held to the
  voice reference.
- `own`: required, and `true`. It marks the lens as the Wheel's own
  apparatus, as voice clause 8 asks of a coinage.

**How a lens enters the file.** By the decision of 14:16Z, a session adds a
lens when a sealed source states the act, the site, or the figure, and a
second reader finds its `line` literal. This design gives that rule a form
the check can hold: every lens is carried by at least one `[[term.claim]]`
of a sealed term, and the lens's `id` and `line` are part of that term's
seal ([The seal](#the-seal)). So a lens arrives in the same patch as the
sealed claim that grounds it. Its reading is part of that term's reading.
A later change to its `line` breaks the seal of every term that carries it
and sends each to be read again, as a changed definition does.

The glossary pass's report names each lens added, beside the terms added.

A lens no source yet states is a gap ([The gap queue](#the-gap-queue)), and
the work it was wanted for goes on without it. A lens the second reader
refuses, or one a session and its reader disagree on, is contested, and the
liaison brings it to the operator as the glossary's gaps are brought.

### Glossary claims

The glossary stays the first home of what a tradition says. **The rule of
first home:** a statement of a tradition that more than one destination
could take up is written on a sealed `[[term]]` before any destination
takes it.

A term may carry `[[term.claim]]` records:

```toml
[[term]]
name = "Pācaka pitta"
# forms, definition, lineage, sealed, and [[term.source]] as today

[[term.claim]]
lenses = ["parting"]
text = "In the Aṣṭāṅga Hṛdaya, pācaka pitta digests food and divides it into essence (sāra) and waste (kiṭṭa)."
```

- `text`: required. One line of plain text, at most 280 characters, in the
  glossary's voice. On a sourced term it says only what the term's recorded
  sources say, attributed, as a definition does.
- `lenses`: optional, the `id`s of lenses the passage states. No `id`
  twice.
- A term the site marks as its own may carry claims too. They are the
  site's own statements, read as its definition is, and take no seal, since
  the term takes none. Such a claim carries no lens, and the check refuses
  one that does: a lens there would stand under no seal, and a change to
  its `line` would reach the claim unread.

A term's claim is the glossary pass's to write and to have read. The second
reader returns, for each claim, the verdict a definition's sentence gets,
and for each lens on it whether the passage states what the lens's `line`
names. The reading is written under the term's heading in
`site/glossary-readings.md` with the rest of the term's reading.

A sealed term that gains a claim, or carries a lens whose `line` changes,
is read again, since its seal no longer holds. Where that is all that
changed, the reading gives fresh verdicts on the term's claims and their
lenses, and carries the definition's verdicts forward as long as the
definition and its sources are unchanged. The guard is that nothing reaches
a page unread, and reading a whole definition again for a one-word change
to a lens's `line` would cost much and guard nothing more.

A lens needs a term to carry it. Where no term's source states a figure or
a site that is wanted as a lens, a term is added to ground it. That is a
glossary pass like any other: the new term's forms link in prose as any
term's do, and its patch names the pages on which a link is made, from the
link helper's `diff`.

#### The seal

`glossary::seal()` hashes a term's name, definition, and lineage, then each
source's four fields. After the last source it now adds, for each claim in
authored order: the claim's `text`; the number of its lenses; and each of
its lenses, sorted by `id` in byte order, as the lens's `id` and then its
`line` from `site/lenses.toml`. Each is a field like the others, with its
line endings made line feeds and U+001F after it. The lenses are sorted
because the order a claim lists them in carries no meaning, so changing it
should break no seal. `site seal` fails, naming the lens, for a claim whose
lens the file lacks.

A term with no claim adds nothing, so every seal in the glossary today
stands unchanged. The addition is a loop after the sources and never a
field written once for every term, which would change them all. Adding
only what a term newly holds is the kind of change that breaks no reader
of the old form, and the strict place to start (library record, 5 and 7).
Whether the bytes still mean what they did is something only a pinned
value can show (library record, 5), so two tests hold it: every sealed term
of the live glossary still verifies with no edit to its `sealed`, and the
fixed vector in the glossary pass (Tonos, `92e4626f94fa`) still computes.
A second fixed vector stands beside Tonos, in the glossary pass and in the
tests: a term with a claim whose lenses are listed out of order. It pins
the new fields' layout and their sorting.

### Destination claims

Each destination's file may hold claims, in place of the three fields:

| Destination | Where its claims stand |
| --- | --- |
| A working | `[[claim]]` in `entries/<n>-<face>/entry.toml` |
| A station | `[[set.station.claim]]` under its station in `site/wheel/*.toml` |
| A domain | `[[claim]]` in its `site/wheel/<n>-<name>.toml` |
| An essay | `[["<id>".claim]]` in `site/copy/philosophy.toml`, the id quoted where it holds a slash, as `[["magic-as-technique/one-mind".claim]]` |

A destination with no claim is valid, and stays so for as long as its
placement is unsettled.

```toml
[[claim]]
stance = "takes"           # takes | extends | sets-aside | figures
text = "…"                 # one line of plain text, at most 280 characters
lenses = ["parting"]       # optional: ids from site/lenses.toml
terms = ["Pācaka pitta"]   # optional: canonical names from site/glossary.toml

[claim.source]             # optional: a one-off citation
cite = "…"
at = "…"
url = "https://…"          # optional; left out for a work in print alone
```

A claim's source table is named under its claim: `[claim.source]` in a
working's or a domain's file, `[set.station.claim.source]` at a station,
and `["<id>".claim.source]` for an essay. Two more keys, `own` and `form`,
are given below with the stance that takes them. A claim, a term's claim,
and a lens take these keys and no other: each new table refuses a key it
does not know, as every table of the site's sources does, so a misspelled
key is caught where the file is read (library record, 6).

#### The four stances

A claim's stance says how the destination stands to what the claim states.

- **`takes`**: the destination rests on what a tradition or a cited text
  says.
- **`extends`**: the Wheel's own assertion. The destination carries a
  borrowed term or source past its tradition, crosses between two
  traditions (voice clause 9), or develops a term of the Wheel's own.
- **`sets-aside`**: the destination refuses a term or a comparison, or
  distinguishes itself from one, as Unison discusses the vāyus to say why
  it reaches beyond them.
- **`figures`**: a concrete touchstone of the destination: a mechanism of
  the dial, a figure of the song, a scene.

What each rests on:

- A `takes` claim names at least one term or gives a source. It takes no
  `own`, and it names no term the site marks as its own, since nothing
  outside the site stands behind such a term.
- An `extends` claim carries `own = true`. It may also name terms and give
  a source.
- A `sets-aside` claim names a term, gives a source, or carries
  `own = true`, and may do more than one of these.
- A `figures` claim names no term and rests on exactly one of `form = true`,
  `own = true`, or a source. A touchstone that names a term is a `takes`
  claim.
- `own` is required on `extends`, optional on `sets-aside`, and refused on
  `takes`. `form` stands only on a `figures` claim, and only on a working's,
  where the face's code or the song's recording can bear it out. Neither
  key is ever `false`: a key that would say `false` is left out.

The first three stances are **substantive**: each is a sentence that states
something. A `figures` claim is a noun phrase.

#### A `takes` claim stays under the glossary's guard

The term's claim is sealed and read. The destination's claim is what
reaches the home page, so the guard is carried to it by two rules.

1. **Its lenses are its terms' lenses.** Each lens on a `takes` claim is a
   lens on a sealed `[[term.claim]]` of a term the claim names. `site check`
   holds this. A `takes` claim that rests on a one-off source alone carries
   no lens: a passage that needs one graduates to a sealed term, by the
   rule of first home. The claim still lists its lenses itself and inherits
   none it does not list, so two workings that take different acts of one
   term never share each other's shelf.
2. **Its text says only what its ground says.** A `takes` claim's `text`
   says what the definitions and the sealed claims of its terms say, and
   what its own source says where it gives one. What the Wheel adds is a
   separate `extends` claim with `own = true`. The glossary pass's second
   reader reads each `takes` claim of an entry against the terms it names,
   and a sentence the terms do not support is cut or moved to an `extends`
   claim. A `takes` claim on a station, a domain, or an essay gets the same
   reading before its patch, in the pass that writes it.

A destination's claim has no seal, so two moments are held by rule. A
`takes` claim not read by the sealing stays out of `entry.toml` and
follows as a quick revision, as an unread term does. A change to a
published `takes` claim's `text` or `terms` runs the pass's reading of it
again.

A lens that a destination's `extends`, `sets-aside`, or `figures` claim
carries need not be on its terms: the claim is the Wheel's own, or a
touchstone, and says so. The lens must still be one the file holds.

This is the decision of 12:36Z applied to the layer a reader meets: every
connection that emerges is either grounded in a source or marked as the
Wheel's own.

#### What a claim rests on

A claim rests on the face, the recording, text that its destination's own
page shows (a section of an entry, a station's account, a domain's telling,
an essay), a cited text, a sealed term, or the Wheel's own word, marked
`own`. Three files stay out of every claim:

- `crafting.md`, the Morphology, which no surface shows
  ([ADR 0031](../../adr/0031-an-entry-s-morphology-stays-in-its-source-and-no-surface-shows-it.md));
- `instructions.md`, by the decision of 13:11Z, which no page shows
  ([ADR 0032](../../adr/0032-cognitive-instructions-are-removed-from-published-pages.md));
- `field-notes.md`, since a field note stays in its frame (voice clause
  11).

A claim neither quotes nor paraphrases them. A fact of form in a claim is
checked against the code or the recording, and its wording is the claim's
own: a `form = true` figure that the code bears out, set in the Morphology's
phrase, still surfaces the Morphology.

#### The other rules of a claim

- **A source is a one-off.** `[claim.source]` is for a passage or a print
  citation that the destination's own shown prose already cites. `site
  check` reports a source that stands on two or more destinations, so that
  it can graduate to a sealed term.
- **The shared method stays out,** by working-placement's boundary: a term
  of the method or of the Wheel's own structure is named only where the
  destination develops it in particular.
- **A claim reads alone.** A substantive claim is one complete declarative
  sentence that can follow the destination's compact phrase. It names the
  thing in plain words first and gives the tradition's term after it, so a
  reader who knows none of the traditions can follow it. It opens with what
  it is about and never with its stance's verb, since the stance is a field.
  It repeats nothing the card already shows: the compact phrase it
  follows, a domain's theme, the touchstones, the title, the number, the
  strand, the element and hour, the seeds, the faces, or the song's title.
  It holds no word that points to another claim, such as "that act" or
  "this division", since a view may set any claim alone in the lead's
  place and the lens report prints each on a line of its own.
- **The author chooses the lead.** A destination's lead claim is its first
  substantive claim in authored order.
- **No claim names another destination.** Pairs emerge from shared lenses,
  shared terms, shared sources, and contrasting stances.
- **No two claims of one destination** have the same stance and text, and
  no claim names a lens or a term twice.

The bounds the check holds are `text` at 280 characters, which is the
retired summary's, and a lens's `id` at 40, which is a tag value's. How
many claims a destination carries, and how long a touchstone runs, are
drafting guidance that the craft's placement reference gives.

### What is computed

The projection in `tools/site/src/destination.rs` resolves each
destination's claims and computes from them:

- **`concepts()`**: the distinct terms its `takes` and `extends` claims
  name, in authored order.
- **`lineages()`**: the source lineages of those terms in `LINEAGES` order,
  as ADR 0029 has it. A `sets-aside` claim adds neither a concept nor a
  lineage, so Unison's setting aside of the vāyus never gives it `yoga`.
- **`lenses()`**: the distinct lenses of its `takes`, `extends`, and
  `figures` claims, by kind. A lens on a `sets-aside` claim joins the
  destination to nothing, since a refusal is no meeting.

The lineage notice still compares an entry's `lineage:` tags with its
computed lineages. Its present guard compares the count of resolved
concepts with the length of the authored list, which goes. It becomes: the
notice is made when the entry has at least one concept and every term its
claims name resolved.

Every station's claims resolve and are checked, a station without an
account included, as its metadata is today. Only a station with a page is a
destination: it alone has a card, appears in the lens report, counts in a
notice, and can be named by a gap.

Nothing computed is stored. The projection is rebuilt from the files at
every check and every render, and a later graph database would be loaded
the same way and never edited (library record, 9 and 10). A claim needs
no identifier for any of this, and holds none (decision 10).

#### The lens report

`site lenses [<id>]` prints the join, beside `site sources`. For each lens
it gives the `id`, the kind, and the `line`, then each term claim on it
with its term, and each destination claim on it with its destination, its
stance, and its text. With an `id` it prints that lens alone, and an `id`
the file lacks is refused.

The report is how a drafter sees whether a lens joined anything, how the
operator sees every lens added, and how the design is tested. It is no
page and no route.

### Composing a card

The [home page's card](2026-12-15-home-page-cards-design.md#card-anatomy)
keeps its anatomy. Its body and its touchstones change source.

- **Body.** The destination's compact phrase, then its lead claim where it
  has one, as one paragraph composed as the description below is. A
  domain's card keeps its `theme` in the quiet italic, and leaves the
  compact phrase out where it only repeats the theme.
- **Touchstones.** Up to three, as plain text joined by middots and never
  links: the `figures` claims' texts in authored order, then the names of
  `concepts()`, passing over a name that matches the card's title. With
  neither, the line and its rule are left out.
- **Without claims.** A destination with no claim shows its compact phrase
  as it does today.

The page description of a station, a domain, and an essay, and every
listing in `llms.txt`, is the compact phrase followed by the lead claim,
or the compact phrase alone. An entry's page keeps `introduce()` for its
description. The two parts are joined by one space. Where the compact
phrase closes on no full stop, question mark, or quotation mark, as a
domain's theme does, the composition supplies the full stop, and no source
text changes.

The Markdown twin emits what the HTML card does. The opening keeps the
latest entry's `line` alone.

The lead claim is chosen in one place. A later discovery view sets there
the claim that matched its question (decision 7). No such view is built
here.

A destination that holds none of the three fields when this change lands
is published the same before and after it: its page, its twin, its card,
its feed item, its place in the search index, and its line of `llms.txt`.
The plan holds that by comparing a rendering of `main` with a rendering of
the branch, as the link helper's `diff` compares two renderings. It is no
unit test.

### The tags and the seeds stay

**The tags stay as they are.** An entry's five facets (`condition`,
`state`, `lineage`, `element`, `body`) have their pages and their own
vocabulary in `site/tags.toml`. A lens is a separate index: it carries its
provenance, and it reaches stations, domains, and essays, which have no
tags. A `locus` lens may be finer than a `body:` value and need not match
one. A later change may reconcile the two.

**A Quarter's seeds stay as they are.** A `[[seed]]` already holds a name,
a line, and a source in its own shape. It is no claim in this change, and a
domain's claims repeat no seed.

### Splitting a glossary family

A lens belongs on the member whose source states it, and several members
are forms of a family's term today: `Separatio` is a form of `Solve`, and
`Samāna Vāyu` of `Vāyus`. A member that needs a claim of its own takes a
term of its own, as the glossary pass's rule for a family already allows.
A split is a glossary pass, with the member's own source, reading, and
seal, and it holds to three rules:

- the member's forms move to the new term, since a form belongs to one
  term;
- the family's term keeps its name and its anchor;
- the patch names every page on which a link's target changes, from the
  link helper's `diff`.

A split, and a term added to ground a lens, are the two ways this design
changes a prose link, and each is a glossary pass whose patch names the
pages. Neither is made by this change: the splits and the terms that the
first lenses need are metadata-population's work, done before the batch
that needs them.

### The gap queue

`site/concept-gaps.toml` keeps what a drafter needed and could not yet
reference. Each `[[gap]]` gains a `kind`:

```toml
[[gap]]
kind = "lens"            # concept | lens | split
path = "/entries/7-tincture/"
candidate = "…"
```

- `concept`: a term the glossary lacks.
- `lens`: a lens no sealed source yet states.
- `split`: a member that needs a term of its own.

Every gap names the destination it was needed for, whatever its kind. A
valid gap is a notice and never an error. `kind` is required
([Fields already written](#fields-already-written) says what becomes of a
gap written before it was).

### A specimen

The cluster below shows the design at work. **It illustrates form. Its
text is not copy to publish, and no file is to take a claim from it.** It
assumes terms the glossary does not hold yet (`Separatio` after its split)
and term claims no one has read.

```toml
# site/lenses.toml
[[lens]]
id = "parting"
kind = "operation"
line = "Separating a composite into distinct portions, or keeping one portion apart from what is left over."
own = true

[[lens]]
id = "taking-in"
kind = "operation"
line = "Receiving something from outside into the body."
own = true

# site/glossary.toml: one claim on each of three sealed terms
# Separatio:
[[term.claim]]
lenses = ["parting"]
text = "Ruland's Lexicon of Alchemy gives separatio as the portions of a composite substance standing apart."

# Pācaka pitta:
[[term.claim]]
lenses = ["parting"]
text = "In the Aṣṭāṅga Hṛdaya, pācaka pitta digests food and divides it into essence (sāra) and waste (kiṭṭa)."

# Gṛhṇāti:
[[term.claim]]
lenses = ["taking-in"]
text = "The Aṣṭāṅga Hṛdaya names taking in food, gṛhṇāti, as the first act of samāna upon it."

# site/wheel/0-hub.toml: Station 6, Separation
[[set.station.claim]]
stance = "takes"
terms = ["Separatio"]
lenses = ["parting"]
text = "The portions of a mixture come to stand apart, which Ruland's Lexicon of Alchemy calls separatio."

# entries/7-tincture/entry.toml
[[claim]]
stance = "takes"
terms = ["Pācaka pitta", "Sāra", "Kiṭṭa"]
lenses = ["parting"]
text = "The Aṣṭāṅga Hṛdaya has the digestive fire divide food into a nourishing essence (sāra) and waste (kiṭṭa)."

[[claim]]
stance = "extends"
own = true
terms = ["Sāra"]
text = "The working carries the division of food into essence and waste down to a single morsel."

# entries/7-tryst/entry.toml
[[claim]]
stance = "takes"
terms = ["Gṛhṇāti"]
lenses = ["taking-in"]
text = "Food is first taken in, the act the Aṣṭāṅga Hṛdaya names gṛhṇāti."

[[claim]]
stance = "extends"
own = true
terms = ["Pañca-kośa"]
lenses = ["taking-in"]
text = "The working sets a teaching's figure of food as a lover beside the taking in of food, a crossing from the vital sheath to the mental one."

[claim.source]
cite = "…"
at = "…"

[[claim]]
stance = "figures"
form = true
text = "The first bite of a peach"

# entries/6-interval/entry.toml
[[claim]]
stance = "extends"
own = true
terms = ["Separatio"]
lenses = ["parting"]
text = "The working carries the parting of a composite's portions into sound, as two voices heard apart."

[[claim]]
stance = "sets-aside"
own = true
terms = ["Cupel"]
text = "No voice is sorted out as waste, as the cupel sorts dross from metal."

# entries/9-unison/entry.toml
[[claim]]
stance = "sets-aside"
terms = ["Vāyus"]
text = "The five vāyus are discussed to say why the working reaches beyond them."
```

What emerges, with no link written:

- `site lenses parting` lists Station 6, Tincture, and Interval, each with
  its own attributed sentence: alchemy, Āyurveda, and the Wheel's own
  extension. Tryst is absent from it and stands on `taking-in`.
- Interval's concepts are `Separatio` alone. `Cupel` is set aside and is no
  concept of it.
- Unison's lineages do not include `yoga`.
- Tincture's card reads its `line`, then the sentence on the digestive
  fire. A newcomer learns what is parted before meeting a Sanskrit word.

One fixture test builds this cluster in a fixture tree and holds the first
three of those facts. The card is the composition's test to hold.

### The placement's contract

[working-placement](2026-12-16-working-placement-design.md) has the
crafting circle write a new working's metadata into `entry/placement.toml`,
and the entry routine carry it to `entry.toml`. By the Mayor's ordering of
2026-12-16, that change's build lands first, on the three fields. This
change carries the claim contract over what it built. If the order turns,
whichever lands second carries the contract.

- **The file** holds a required `line`, zero or more `[[claim]]` records in
  the form of this design, and zero or more `[[candidate]]` records, each
  with a `kind` of the gap queue's three and a `name`. It holds no
  `summary`, `concepts`, or `images`.
- **The ground at the lock** is found as before: each term kept, with its
  reason; each candidate; each term set aside, with why. It now also notes,
  for each term kept, the lens its sealed claims carry that the working
  takes.
- **The gathering writes the claims** from the ground and the finished
  forms. A term the working rests on becomes a `takes` claim. What the
  working adds becomes an `extends` claim. A touchstone of the validated
  face or the kept song becomes a `figures` claim with `form = true`. A
  term set aside becomes a `sets-aside` claim only where a shown section of
  the entry itself sets it aside. The claim that should lead stands first.
- **A claim names only what the craft's checkout holds:** a canonical term,
  and a lens of `site/lenses.toml`. What it lacks is a candidate. The
  circle adds no lens and no term: the entry routine's glossary pass does,
  where a sealed source states it.
- **The gathering's moment** is the first gathering where the validated
  face and its rule check out. The amended text makes no mention of the
  instructions.
- **The circle's own files stay the circle's.** It reads `crafting.md` for
  the finished face, and its claims neither quote nor paraphrase it
  ([What a claim rests on](#what-a-claim-rests-on)).
- **What the circle reads** gains `site/lenses.toml`, and its listing
  prints each destination's claims in place of the three fields.
- **The entry routine** carries the claims to `entry.toml`, checks each
  `form = true` figure against the code or the recording, and runs the
  glossary pass, which now has each `takes` claim read. A candidate the
  pass resolves is attached only where exactly one claim of the working
  can take it: a term to the one claim that names none, a lens to the one
  `takes` claim whose term now carries it, a member's own term in place of
  its family's on the one claim that names the family. Otherwise it waits
  for the Attach step of [Population](#population), so that no routine
  guesses. One the pass cannot resolve goes to the gap queue with its kind,
  and never holds the entry back. Where a draft holds no placement, or one
  that fails its shape, the routine's fallback makes the placement as
  claims. A draft in flight with a file of the first contract's shape is
  such a draft.

The plan amends working-placement's texts to this contract: its design and
plan by a dated amendment that keeps the earlier text, and the craft's
placement reference, the skills, and `docs/new-entry.md` as they stand when
this change is built.

### Fields already written

working-placement lands first, so by the time this change is built a
published working may hold `summary`, `concepts`, and `images` in its
`entry.toml`, and `site/concept-gaps.toml` may hold gaps in today's form,
with no `kind`. The program will read neither. The landing patch makes two
mechanical edits, and writes no claim:

- it removes the three fields from every `entry.toml` that holds any of
  them when the build runs;
- it gives every gap the file holds then `kind = "concept"`, which is what
  a gap written under the first contract is.

Each such working's card and its line of `llms.txt` then show its compact
phrase, as every other destination's do. The removed values are listed in
the patch's description and in the build's closing mail, and
metadata-population's first batch writes those entries' claims under the
guard every claim meets. No lens exists when this change lands, so nothing
is seeded to stand in for what was removed. The removal sets no `corrected`
and moves no Atom instant, as the fields' adding did not.

Which entries and gaps these are is known only when the build runs. The
plan finds them then.

## Validation

`site check` holds the following. A reference is checked whether or not a
page shows it.

1. **Text.** Every lens's `line`, every claim's `text`, and a claim
   source's `cite` and `at` is plain text in NFC on one nonempty line. A
   claim's `text` holds at most 280 characters. A song's `style` keeps its
   48.
2. **The lenses.** Each `id` is unique, well formed, and at most 40
   characters. `kind` is one of the three. `own` is `true`. Every lens is
   carried by at least one claim of a sealed term. Every lens a claim names
   is in the file, once per claim. A claim of a term the site marks as its
   own names no lens.
3. **The terms.** Every term a claim names resolves by its exact canonical
   name, and no claim names one term twice, by name or by identity.
4. **The seal.** A sealed term's `sealed` is the seal of its text with its
   claims and their lenses, so a claim added or changed, or a lens's `line`
   changed, is refused until the term is read again.
5. **The stances.** Each claim's stance is one of the four and keeps its
   stance's rule on `terms`, `source`, `own`, and `form`. A `takes` claim's
   lenses are its terms' lenses. A source's `url`, where given, is `https`.
   No destination holds two claims of one stance and text.
6. **Voice.** `check::texts()` reads every lens's `line`, every term
   claim's `text`, every destination claim's `text`, and every gap's
   `candidate` as plain text standing elsewhere. A source's `cite` and `at`
   pass unread, as a glossary source's do.
7. **The gap queue.** Each gap has a known `kind`, a `path` that is an
   addressable destination, and a plain `candidate`, with none twice.
8. **Notices,** printed apart from errors and never failing the check:
   - those of today: a numbered set with no `operation`, a referenced
     operation with no lineage, a difference between an entry's `lineage:`
     tags and its computed lineages, and each valid gap;
   - a lens that fewer than two destinations carry, which joins nothing
     yet;
   - a lens that more than a quarter of the destinations with claims carry,
     once twenty destinations have claims. The notice gives the share, so
     that whoever reads it can judge whether the lens has drifted toward a
     bucket. In both notices a destination carries a lens when its
     `lenses()` holds it, so a lens on a `sets-aside` claim alone does not
     count;
   - a claim source, by its `cite` and `url`, that stands on two or more
     destinations.

Both lens notices are the operator's (decision 8). They are notices and
not refusals, since a vocabulary's health is better steered than gated
(library record, 11). The first marks a boundary known in advance: a key
meant to join cannot join with one holder. The second's quarter has no
such boundary and no data behind it yet, which is why the notice shows the
measured share beside it (library record, 12).

The tests, beside the check's own cases:

- the specimen's cluster, as above;
- the two seal tests and the second fixed vector, one test that a claim
  and a change to a lens's `line` each change a term's seal, and one that
  reordering a claim's lenses changes none;
- no glossary link made from a claim or a touchstone, and the glossary's
  locators unchanged;
- no drift in any Atom item's identity, order, `<published>`, or
  `<updated>` when a published entry gains claims;
- a card, its twin, a page description, and an `llms.txt` listing, each on
  a fixture with no claim and on one with claims, including a compact
  phrase with no closing stop;
- outside `cargo test`, the comparison of two renderings under
  [Composing a card](#composing-a-card).

`bin/check` and `python3 craft/bin/check` pass.

## Population

Population is metadata-population's, after this change. This design fixes
what a batch does, in four steps:

1. **Draft.** Read the batch's destinations beside `site/glossary.toml` and
   `site/lenses.toml`. Write claims from terms and lenses the files hold.
   What is missing (a term, a lens, or a member's own term) is left out and
   entered in the gap queue.
2. **Check.** Run `site check`, read the batch against the voice
   reference, and read the rendered cards: the compact phrase and the lead
   claim should read as one thought and repeat nothing the card shows.
3. **The glossary pass.** Term claims, the lenses they ground, and splits
   are written, read by a second reader, and sealed. A second reader also
   reads the batch's `takes` claims against their terms. The pass's report names
   each lens added, with its block of the lens report, and each gap.
4. **Attach.** A small change after the pass gives the waiting destinations
   the terms and lenses they were missing and clears their gaps.

The first batch redrafts Batch 1's fourteen destinations, once the first
lenses are seeded with their term claims and the splits it needs are made.

## The tree today

The design was drawn from a packet of the repository at `989ab75d`. Its
first review read the tree at `931a2982`, and its second read `main` at
`d4899dce`, which is the base a plan starts from. These are the facts a
plan needs, as the two reviews found them. The second corrected the first
on the tests.

| Subject | What the tree holds |
| --- | --- |
| The three fields | Declared in `source.rs` on a working's facts, a domain's facts, a station, and an essay's facts. Projected in `destination.rs` (`Destination`, `Authored`, `descriptions`, `page`). Read for voice in `check::texts()`. No file of data holds any of them |
| The card | `render.rs` sets a card's body from `page.summary`, which falls back to the compact phrase, and `home_touchstones()` takes `images` and then `concepts`. A domain's card drops a body equal to its `theme` |
| Descriptions | A station's, a domain's, and an essay's page description is `page.summary`. An entry's is `introduce()`. Every `llms.txt` listing is `page.summary` |
| The compact phrase | A working's and an essay's `line`; a station's `caption`, then `line`; a domain's `line`, then `theme`. The domains' themes and the Hub's `line` close on no full stop |
| The seal | `glossary::seal()` writes name, definition, and lineage, then each source's `cite`, `url`, `at`, and `rung`, each ended by U+001F, and returns no seal for a term with no lineage. An own term with a lineage, a source, or a seal is refused |
| The glossary | 154 terms: 107 sourced and sealed, 47 the site's own. `Separatio` is a form of `Solve`; `Samāna Vāyu` is a form of `Vāyus`. A form belongs to one term |
| The gap queue | `destination.rs` reads `site/concept-gaps.toml` into `Gap { path, candidate }` and treats an absent file as empty. The file does not exist |
| The lineage notice | `lineage_notice()` returns early unless the resolved concepts number as many as the authored list |
| A tag's value | `value_plain()` and `VALUE_LENGTH = 40` in `check.rs` |
| The commands | `site sources [<lineage>]` in `main.rs` is the model for `site lenses`. `site seal <name>` calls `glossary::seal(term)`, which must now read `site/lenses.toml` too |
| Tests | Both `tools/site/tests/check.rs` and `tools/site/tests/render.rs` use all three fields. `render.rs` reads an entry's `summary`, writes the three into fixtures of a working, the Hub, stations, a Quarter, and an essay, and asserts the card's body, its touchstones, and the class `home-card-summary` from them |
| The documents | `docs/site.md`: the card's summary and touchstones under "The home page and its door", "Destination metadata", the passage on adding metadata to a published entry, and the glossary's file and seal. `docs/new-entry.md` steps 5 and 7. The specimen at `design/specimen/specimen.html`, with `.home-card-summary` in `design/components/60-home.css` |
| The voice's account of the check | `craft/voice/voice.md`, "What the check holds", lists the texts the check reads. It does not list a gap's `candidate`, which the check reads today |
| The decision records | The index is the root `README.md`. A test, `tools/test/test-adr-index.sh`, holds each record to its row |
| working-placement | Its design and plan are on `main`. Its build is not: there is no placement reference in the craft and no `entry/placement.toml` |

## What this change touches

**The program,** `tools/site`: `source.rs`, `glossary.rs`, `destination.rs`,
`check.rs`, `render.rs`, and `main.rs`, with their tests.

**The site's files:** the two removals of
[Fields already written](#fields-already-written), and nothing else of
data. Whether an empty `site/lenses.toml` is added is the plan's.

**The documents:** `docs/site.md`, `docs/new-entry.md`, the root `README.md`
where it gives the commands, the design specimen, and `60-home.css` where a
class is renamed.

**The craft,** merged outside the crafting circle's hours:
`craft/glossary/glossary-pass/SKILL.md` (a term's claims and lenses in the
shapes, the seal, the reading's form and the second reader's brief, and the
reading of an entry's `takes` claims), and the placement's texts as
[The placement's contract](#the-placements-contract) gives them, with
`craft/docs/workflows.md` wherever a skill's writing changes. The voice
reference's account of what the check reads gains the lenses' lines, the
claims' texts, and the gaps' candidates; no clause of the voice changes.

**The records:** ADR 0033, the dated amendment of ADR 0029, and the
README's index, which are written with this design. A dated amendment,
keeping the earlier text, in each of the three specifications this design
amends and in working-placement's plan.

How the build is staged is the plan's. Each stage leaves `site check`
passing.

## What must not break

- The schema's carried facts and computed Wheel and series relationships.
- A song's `style`, a set's `operation`, and `philosophy.toml`'s
  one-to-one match with the manuscript.
- Every URL, the feeds and their instants.
- First-use accounting and the glossary's locators, except as the patch of
  a split or of a new term names them.
- `site/copy/door.md` and each page's own text.
- Every seal in the glossary.

## Delivery

One patch to `main` carries the program, the documents, the craft's texts,
and the records. It is merged outside the crafting circle's hours, which
the Mayor keeps, because it changes `craft/`. It changes what the site
publishes only for a working whose fields it removes
([Fields already written](#fields-already-written)). Where there is one,
the next publication carries its card and its line of `llms.txt`;
otherwise no publication follows.

The change is complete when its patch is merged with `bin/check` and the
craft's check passing, and every destination that held none of the three
fields is rendered from `main` as it was before. metadata-population then
opens on it.

## Answered from silence

The operator reads this section. Each answer below was given where the
operator's decisions left a choice open, and each is open to their
correction.

**The liaison's, as the operator's envoy, on 2026-12-16:**

| Choice | Reason |
| --- | --- |
| A `takes` claim's lenses come from its terms' sealed claims, and the glossary pass's second reader reads the claim against those terms. | The decision of 12:36Z keeps every emergent connection grounded in a source and apart from what the Wheel asserts. The destination's claim is the layer that reaches the page. |
| A `figures` claim names no term and rests on exactly one of `form`, `own`, or a source. | The design's row for it contradicted itself and needed one reading. The simpler one keeps concepts and lineages computed from substantive claims alone. |
| The lead claim is the first substantive claim in authored order, and a claim names the thing in plain words before the tradition's term. | The reader is new to the Wheel. The Wheel's own crossing is the densest claim and should not lead by rule. |
| The check holds two bounds, a claim's text at 280 characters and a lens's `id` at 40. Counts of claims and words are the craft's guidance. | The two bounds are today's summary and tag-value limits. A target for drafting is no rule for a check. |
| Both lens notices stay at the proposed numbers, the source notice stays, and a read-only report with one fixture test shows the join. | The notices are the operator's. Without the report no one could see or test that a lens joined anything. |
| A term's claims enter the seal as a loop after its sources, a test pins every existing seal, and a change to a lens's `line` is reviewed as a changed definition is. | A term with no claim keeps its seal only if nothing is written for every term. A lens's meaning should not change unread. |
| The gap queue gains a `kind`, and every gap names its destination. | One file is simpler than two, and a gap with no destination could not be cleared. |
| The tags stay, and the lenses are a separate index. | The tags are populated and have pages. A lens carries provenance and reaches every kind of destination. |
| The splits, the first lenses, and Batch 1 are metadata-population's, and the specimen is marked as no copy. | `Separatio` and `Samāna` are forms today. A split moves links and needs its own reading, and the specimen's text was not drawn from the entries. |
| The account of a graph database is one sentence. | It sits in a non-goal. The decision it records stands without the account. |
| A Quarter's seeds are not claims in this change. | A seed is already a sourced unit in a shape of its own. |
| Where an entry already holds the three fields, the landing patch removes them and gives each existing gap `kind = "concept"`. The removed values are listed, and metadata-population's first batch writes those entries' claims. | No authored metadata is written by this change, so every claim meets the same guard. A claim written in a build's patch would have had no named writer and no reader. |
| A seal takes a claim's lenses sorted by `id`, pinned by a second fixed vector, and `site seal` fails for a lens the file lacks. | Reordering a claim's lenses is no change of meaning. |
| A reading prompted only by a term's claims or a lens's `line` gives fresh verdicts on those and carries the definition's verdicts forward while its sources are unchanged. | The guard is that nothing reaches the page unread. A full reading for a one-word fix costs without guarding more. |
| A resolved candidate is attached only where exactly one claim can take it, and otherwise waits for population's Attach step. | It is simpler than a pointer from a candidate to its claim, and no routine guesses. |

**The hand's, in revising the design from the live tree.** These give a
mechanical form to an answer above or to a decision, and each names what it
could have been. The liaison accepted each on 2026-12-16 as the operator's
envoy:

| Choice | Reason, and the alternative |
| --- | --- |
| A lens's `id` and `line` are part of the seal of each term claim that carries it, and every lens is carried by at least one sealed term claim. | It makes the decision of 14:16Z, and the answer on a lens's `line`, something `site check` holds, with no second seal and no new file of readings. The alternative is a rule of routine alone, which a patch in passing could skip. |
| A `takes` claim names no term of the site's own. A destination that develops one says so in an `extends` claim. | An own term has no source and no sealed claim for a `takes` to rest on. The alternative lets a `takes` claim stand on the Wheel's own word. |
| `form = true` stands only on a working's `figures` claim. | Only a working has code or a recording to bear it out. |
| A lens on a `sets-aside` claim joins nothing, and is shown in the report under its stance. | A refusal is no meeting. It follows the rule that a term set aside is no concept. |
| The notice for a little-used lens counts the destinations that carry it. | Under the first answer above, every lens a claim takes is already named twice, by the term's claim and the destination's, so a count of references would never fire. |
| A gap's `kind` is required, and the placement's candidates carry a `kind`. | A gap with a default kind could be entered without thought. A candidate without its kind would leave the routine to guess the queue's entry. |
| The composition supplies a full stop where a compact phrase has none. | The domains' themes close on none, and the pages' own text is not this change's to alter. |
| The reading of a `takes` claim is reported with its pass and kept in no file. | `site/glossary-readings.md` is held to one heading for each sealed term, and a destination's claim has no seal. |
| The field names stand as the design proposed them. | The triage changed none of them. |

## Outside review

The design had two outside reviews on 2026-12-16, each by a model of
another family than its author. The liaison triaged both as the operator's
envoy.

**The first,** by Claude Sonnet 5.5, read the design and its draft record
as the operator brought them back, against the tree at `931a2982`. It
found the diagnosis, the rule of first home, the lens as a shelf, the one
claim unit, the computed concepts, and the allowance for what is not yet
known sound.

| Finding | Disposition |
| --- | --- |
| 1. A destination's `takes` text was unguarded, and the specimen mixed the source's statement with the Wheel's. | Accepted. The two rules under [A `takes` claim stays under the glossary's guard](#a-takes-claim-stays-under-the-glossarys-guard). |
| 2. Nothing let anyone see or test the join. | Accepted. [The lens report](#the-lens-report) and the specimen's test. |
| 3. The design was silent on the tags. | Accepted. [The tags and the seeds stay](#the-tags-and-the-seeds-stay). |
| 4. Operator-gated growth did not mirror the glossary's guard. | Put to the operator, who decided at 14:16Z that the lenses grow as the glossary does. |
| 5. Leading with `extends` put the densest claim first. | Accepted. The author's order, and plain words first. |
| 6. A claim's text could surface the Morphology. | Accepted. [What a claim rests on](#what-a-claim-rests-on), and the placement's timing no longer mentions the instructions. |
| 7. The `figures` row contradicted itself. | Accepted. The rules of [The four stances](#the-four-stances). |
| 8. Splits are larger than "as needed" and move prose links. | Accepted. [Splitting a glossary family](#splitting-a-glossary-family), and the splits are metadata-population's. |
| 9. working-placement was amended as though built. | Accepted. [The placement's contract](#the-placements-contract), with the Mayor's ordering. |
| 10. The seal's safety was unpinned, and a lens's `line` was in no seal. | Accepted. [The seal](#the-seal). |
| 11. The change bundles much with no phasing. | Left to the plan. |
| 12. The graph database, and the two lens notices, are apparatus. | Taken in part. The account of a database is one sentence. The notices are the operator's and stay. |
| 13. A Quarter's seeds are sourced units the design ignored. | Accepted. [The tags and the seeds stay](#the-tags-and-the-seeds-stay). |
| 14. A term could carry a list of lenses in place of claims. | Declined. One claim unit across terms and destinations is the operator's decision. |
| 15. Smaller points: the count of population's steps, the lineage notice's guard, a station claim's source table, the specimen's Interval figure, the table of unverified claims, and the record's form. | Accepted. Population has four steps; the guard is restated; the table's path is given for each kind; the figure is gone and the specimen is marked; [The tree today](#the-tree-today) replaces the unverified table; ADR 0033 has the house's sections, with ADR 0029's amendment and the index's row. |

**The second,** by Claude Opus 5.5, read the first revision against `main`
at `d4899dce`. It was asked for because the first reviewer stood below the
tier a review is held to. It found the `takes` guard, the stances, the
seal's extension, the lens report, and the record of decisions sound, and
confirmed the ten decisions carried over faithfully. All eleven of its
findings are taken.

| Finding | Disposition |
| --- | --- |
| 1. The rewriting of fields already written put authored claims in a build's patch with no named writer or reader, missed gaps written without a `kind`, and contradicted four passages. | Accepted, in its simpler shape. [Fields already written](#fields-already-written): the landing patch removes and writes nothing. This replaces the hand's first answer, which the liaison had accepted. |
| 2. The record's number was taken on `main`. | Accepted. The branch is rebased on `d4899dce` and the record is ADR 0033. |
| 3. "The tree today" held a false row on the render tests and a stale base. | Accepted. The row is corrected, the base restated, and `site seal` and the further places in `docs/site.md` added. |
| 4. The rule that a claim reads alone left out the compact phrase, the theme, and the touchstones, and two specimen sentences leaned on another claim. | Accepted. The list is completed, a claim points to no other claim, and both sentences are rewritten. |
| 5. The seal's order of lenses was ambiguous. | Accepted. Sorted by `id` in byte order, with a second fixed vector, and `site seal` fails for a lens the file lacks. |
| 6. The lens's coupling to the seal was sound, with its cost, an own term's lenses, and terms added to ground a lens unsaid. | Accepted. A reading prompted by claims or a lens's `line` alone carries the definition's verdicts forward; an own term's claim carries no lens; a grounding term is a glossary pass that names the pages it links. |
| 7. An unread or later-edited `takes` claim could publish. | Accepted. The two sentences under the `takes` guard. |
| 8. A candidate did not say which claim it was for. | Accepted. Attached only where exactly one claim can take it. |
| 9. "Grounded in a source" overstated the Wheel's own joins. | Accepted. "Either grounded in a source or marked as the Wheel's own", and both lens notices count by `lenses()`. |
| 10. The card's body did not say how its two parts join. | Accepted. One paragraph, composed as the description is. |
| 11. Smaller points: stations without a page, an essay's quoted id, the before-and-after test, what a claim rests on, working-placement's plan in the record, and the voice reference's account of the check. | Accepted, each where it stands. |

## Library

How should a small closed vocabulary of index keys be governed and joined
across independently sourced records while each record's assertion keeps
its provenance apart from the indexer's own, and how is a sealed hash and a
checked file format extended without breaking what is already sealed, to
settle the lenses' rules, the claim's contract, the seal's change, and the
derived projection?

The library was consulted, and twelve passages are cited above by number.
They bear on what an index key is as against a replacement for a source's
word, on keeping a vocabulary's kinds literal, on mapping separately kept
records to one shared list, on adding to a format without breaking its
readers, on rebuilding a derived store from its source, and on steering by
notices. The library holds nothing on who may add a term to a controlled
vocabulary or on what warrant, on recording who asserted a statement, on
extending a hash's input, or on what number a health notice should use.
The lens's rule of growth is the operator's decision, the stances and
their provenance are the design's own, and the notices' numbers are the
operator's. The passages, the terms searched without result, and the limits
of the reading are in
`pentaxis93-library: citations/escapewheel.org/2026-12-16-metadata-emergence-design.md`.
The record lists two corrections.
