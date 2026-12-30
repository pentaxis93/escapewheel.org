# Destination metadata schema

Slug: destination-metadata-schema

Home: escapewheel.org

Date: 2026-12-15

Status: Approved design. See the
[destination metadata decision record](../../adr/0029-every-destination-carries-multi-resolution-metadata-in-toml.md).

## Intent

Give every addressable destination on escapewheel.org (workings, stations
with pages, domains, meaning the Hub and the four Quarters, and Philosophy
essays) multi-resolution metadata in typed TOML, resolved through one typed
projection that carries the repository's authoritative facts, computes the
relationships that follow from them, and records through the site's glossary
which concepts each destination is about.

The site is a research project: how its stations connect and its workings
form is learned by building. Its structure is built first and populated
incrementally, the craft keeps it cohesive, and its checks are relied on to
flag early anything placed wrongly. This change builds that structure for the
site's destinations. The home page is its first consumer and is designed
separately on top of it.

The line this design draws throughout is between what the repository has
established and what the research has not yet settled. The schema must be
able to say "not yet known" (an empty list, an absent reference, a fallback)
and must never push a builder to invent a fact to satisfy a check.

## Non-goals

- Redesigning the home page layout, card CSS, curation in `site/copy/door.md`,
  or its row syntax. That takes a design of its own on top of this schema.
- Writing the new metadata for existing destinations. This change builds the
  schema, its checks, and the craft's routine for it; the text is written
  afterwards in passes (see Population).
- Extending the glossary pass beyond an entry.
- Changing any URL, station sequence number, feed identity, order, or
  instant, share card (`tools/frames/cards.mjs`, `render::sign()`),
  Philosophy redirect, or moved-fragment bookmark.
- Altering the prose body, formulation, lyrics, or
  field notes of any published working.

## Three kinds of field

A fresh builder must keep these apart:

1. **Authored descriptions**, new in this change: `summary`, `concepts`,
   `images`, a song's `style`, and a strand's optional operation reference.
2. **Authoritative facts that already exist** and are carried through the
   projection unchanged: a working's `published` date and `[song]` (with its
   `sha256` and `bytes`, ADR 0011), a station's `seq` (settled at the
   operator's word; nothing derives it), its `line` and `caption`, a domain's
   label, element, hour, theme, and seeds, and an essay's title and reading
   order.
3. **Relationships computed from those facts** and never typed again: a
   station's domain, group, strand, position within its braid, and faces; a
   working's station, domain, and strand (none for a working apart from
   the Wheel, per ADR 0013); an essay's parent and place in its series
   (`Essay::parent()` already derives the parent from the ID); a domain's
   aspect, station count, and published-face count; and a destination's
   lineages from its concepts.

## Authored descriptions

| Field | On | Role |
| --- | --- | --- |
| `summary` | every destination | One or two concrete sentences introducing the destination to a visitor who has not opened it: cards, `<meta name="description">`, `llms.txt` |
| `concepts` | every destination | Glossary terms the destination is about, by canonical name |
| `images` | every destination | Concrete touchstones that are not concepts, for card footings |
| `style` | a working's `[song]` | A 2–4 word genre label, distinct from `credit` |
| operation | a braided `[[set]]` | Its operation's glossary term, where the glossary holds it |

The compact phrase each kind already has stays its compact phrase: a
station's `caption`, and the `line` of a working, domain, or essay. A
station's `line` is its ledger line and supplies `introduce()`; it is not a
micro description and keeps its present length (Banishing's is 151
characters, and a render test asserts it).

Targets for drafting, not hard limits: a summary of 80–240 characters;
up to four concepts and three images. The check holds only what protects the
site: plain text, NFC, no line breaks, a summary of at most 280 characters,
no empty item, no duplicate, and a `style` of at most 48 characters.

All fields are optional in deserialization. `summary` falls back to the
destination's compact phrase (a station's `caption`, then `line`; a domain's
`line`, then `theme`); the lists default to empty; an absent operation
reference is valid.

### Concepts

- A concept is the exact canonical `name` of a `[[term]]` in
  `site/glossary.toml`. Forms are not accepted: they exist to control prose
  linking and change for that reason, and the glossary's seal excludes them.
  Resolve to the `Term` and address it by `Term::anchor()`. Two references
  that resolve to one term are refused.
- A concept is listed because the destination develops, embodies, or depends
  on it. A passing mention, a comparison, or an identification the
  destination sets aside is not enough. Unison is the test case: its
  synthesis discusses the vāyus precisely to explain why it reaches beyond
  them, so the vāyus are not among its concepts. The list may be empty while
  the judgment is unsettled.
- Concepts are drawn from terms the glossary already holds. The glossary
  pass gathers from one entry and nothing else, and a term may stay absent
  while its source or reading is unsettled. Until the pass's scope is
  deliberately extended, a concept the glossary lacks stays out of the
  metadata and is reported as a gap; it never becomes a free string or an
  unsourced `own = true` term, and it never delays publication.
- Concept references add no link to any page's prose and do not touch
  first-use accounting or the glossary's locators. A test holds this.

### Lineage flows through concepts

A destination's lineages are computed from its concepts: the set of the
`lineage` values of the glossary terms it names, in `LINEAGES` order, with
each term the site marks as its own (`own = true`) noted as such. The set may
hold several lineages, one, or none. No destination carries a lineage or
tradition field. Tryst’s existing tags name yoga and Spare. The projection
can represent both when its selected concepts establish them.

- "Lineage" is the site's inclusive word, as `docs/site.md` already defines
  it: the tradition or the discipline. Whether a lineage is a tradition or a
  discipline, and its display name, wait for the first view that needs them.
- A glossary term keeps its one lineage: where its definition is sourced
  from. If a term is found to belong to two, the glossary's shape changes
  then, by its own decision.
- An entry's hand-written `lineage:` tags stay as they are. Once concepts are
  populated, `site check` reports differences between an entry's tags and
  its computed lineages as notices. Method can account for a difference.
  Every working uses Spare's method.

### A strand's operation

On 2026-12-15 the Hub holds nine braids of two sets: eight numbered passes
and the apex. Of the sixteen numbered sets, thirteen name an operation the
glossary holds with a sourced lineage; madhya and spanda are terms marked as
the site's own; "Clearing, by the Stoics' calm" has no corresponding term.
The apex headings name no operation.

- A braided set may reference its operation's glossary term by canonical
  name. A reference that does not resolve is refused; an absent one is valid.
- Where a reference is given, it must agree with the set's heading. How
  (derived, or checked against it) is the builder's.
- The projection exposes the term and its `lineage` as facts of the strand.
  A glossary lineage records the authority a definition is sourced from, and
  includes disciplines such as music and horology, so the projection does not
  call it the strand's tradition. What a view means by a strand's tradition
  is settled when a view first needs it, along with a display name for each
  lineage identifier (`daoism` is an identifier; a reader needs "Daoism").
- `site check` reports, separately from errors, each numbered set with no
  operation reference and each referenced term with no lineage, so the open
  questions stay visible.

## Source contracts by kind

All TOML structs keep `#[serde(deny_unknown_fields)]`. The TOML below is an
excerpt; its values are illustrations, not text to publish.

**Workings** (`entries/<n>-<face>/entry.toml`, `source::Facts` and
`source::Song`):

```toml
line = "The first bite of a peach, as intimate as a kiss."
summary = "…"
concepts = ["Vāyus"]
images = ["A peach", "Paired retrograde hands"]

[song]
title = "Ripe on the Tongue"
style = "Bossa nova & bolero"
# credit, sha256, and bytes as today
```

**Stations and strands** (`site/wheel/*.toml`, `source::Set` and
`source::Station`): a set gains its optional operation reference; a station
gains `summary`, `concepts`, and `images`. Every station's facts and
relationships resolve, including a station with no page and a station whose
faces are not yet cast. Only a station with a page (`text` present) is a
destination: only it enters destination rows, the station index,
neighbouring-page navigation, and `llms.txt`, as ADR 0018 and ADR 0027
already govern.

**Domains** (`site/wheel/<n>-<name>.toml`, `source::PartFacts`): `0-hub.toml`
gains `line`, so the Hub is a destination alongside the Quarters; all five
gain `summary`, `concepts`, and `images`.

**Philosophy**: a companion `site/copy/philosophy.toml`, keyed by essay ID,
holds each essay's `line` and its `summary`, `concepts`, and `images`. The
manuscript `site/copy/philosophy.md` stays the authority for titles and
reading order, and the parent stays derived from the ID.

- `site check` requires an exact one-to-one match of IDs between the two
  files.
- The single-line `> ` blockquote directly under each essay's heading, which
  is its line, moves to the TOML. Blockquotes in an essay's body are
  quotations and stay (Clarke's law under Magic as technique, and the
  one-mind quotation).
- The existing check that requires that blockquote is replaced by the TOML's
  requirement of `line`. Every other existing check on the manuscript stays,
  including global uniqueness of fragment IDs across essays, section
  headings, and `main`, and the redirect and bookmark tests.
- Two current lines fail the voice reference's refusal of the second person
  once they leave the blockquote, which the voice check skips today: "What
  becomes of magic once you know how it works." and "A wish you can meet
  again in a watch dial and a song." The migration rewrites both to pass,
  keeping their sense, and the change's account names the new wording. The
  first appears on the home page through `door.md`, so the welcome's text
  changes by that line and nothing else.

## The projection

One typed projection resolves every destination to its ID, title, path,
compact phrase, summary (with fallback), resolved concepts, images, and its
kind's carried facts and computed relationships. The existing `Quarter` ID
admits the Hub as a domain. A domain’s aspect comes from `PartFacts::aspect()`.
Each station in a braid follows its set’s order in that braid: first for
clearing, second for charging. Stations outside a braid have no strand
position. Module and type names are the builder's.

Validation does not depend on a consumer. Every destination and every
supplied reference is resolved and checked, including those no page shows,
by the same resolution the renderer uses; nothing is checked only when the
welcome happens to request it.

The current welcome's row directives keep working, and a `quarter` row still
refuses the Hub. New row syntax (a domain row, a working row, mixed rows) is
the home page design's.

## Surfaces this change updates

- `<meta name="description">` on station, Quarter, Hub, and Philosophy pages
  uses the summary with its fallback. Entry pages keep `introduce()`.
- `llms.txt` (ADR 0009) reads the projection. Its listings use the effective
  summary.
- The current home page renders through the projection with no visual change
  beyond the one Philosophy line above.
- The craft's entry routine composes a new working's public `summary`,
  `concepts`, `images`, and `[song].style` alongside its `line`, from the
  entry's permitted material. The genre label comes from the finished
  recording, never from the song skill's private generation `style`, which
  stays private. The plan names which act writes each field, where the draft
  hands it over, and when its references are resolved; where a skill of the
  craft changes, `craft/docs/workflows.md` changes with it, as
  `craft/AGENTS.md` requires.

## Validation (`site check`)

1. Plain text, NFC, no line breaks for every authored description.
2. The bounds above: summary ≤ 280 characters, style ≤ 48, no empty item, no
   duplicate, no two references to one term.
3. References: every concept and operation reference resolves to a term by
   canonical name; an operation reference agrees with its heading; IDs match
   one to one between `philosophy.toml` and `philosophy.md`; every card
   directive in `door.md` resolves.
4. Reported apart from errors: numbered sets with no operation reference,
   referenced operation terms with no lineage, concept gaps where a pass
   records them, and differences between an entry’s lineage tags and the lineages
   computed from its populated concepts.
5. Voice: every authored string reads clean against `craft/voice/voice.md`.
6. Feed: enrichment of a published entry leaves every Atom item's identity,
   order, `<published>`, and `<updated>` unchanged, as adding `line` did in
   `c9e312bd`. Correcting a false claim in a working's metadata remains a
   correction under ADR 0014.

## Population

The metadata is written in passes after this change, not in it. Each pass is
a small change of its own (a Quarter's stations, a group of workings, the
Philosophy essays), its text held to the site's voice, its concepts chosen by
the rule above from terms the glossary holds. Until a destination's summary
is written, its fallback serves. Whether `summary` later becomes required
for published destinations is decided once the passes are done.

## Outputs

1. The projection, the new fields, the Philosophy companion file and its
   move, the checks and reports, and their tests.
2. The destination metadata ADR and its row in `README.md`; the dated
   amendment and backlink in ADR 0019 and its README row, as ADR 0001
   requires; `docs/site.md`,
   `docs/new-entry.md`, and the craft's entry routine updated.
3. `bin/check` clean; a rendered site with unchanged URLs, feed, share
   cards, Markdown twins, and `llms.txt` as tested.

## Amended 2026-12-16: claims replace the summary, concepts, and images

[ADR 0033](../../adr/0033-a-destination-s-metadata-is-claims-indexed-by-the-wheel-s-own-lenses.md) and the
emergent destination metadata design (`docs/superpowers/specs/2026-12-16-metadata-emergence-design.md` at commit `f012467843f1`)
change this design, on the operator's decision of that day to pay the cost
of changing it now, to build the right long-term emergent structure. The
change lands with that design's build, and the text above is kept.

A destination's `summary`, `concepts`, and `images` are retired. It holds
claims instead, each with its stance, what it rests on, and the lenses it
names. Its concepts are computed from the terms that its `takes` and
`extends` claims name. Its card, its page's description, and its line of
`llms.txt` compose from its compact phrase and its lead claim. Each gap
takes a `kind`. The compact phrase, lineage flowing through concepts, a
strand's operation, the carried facts and computed relationships, the
Philosophy companion file, incremental population, and enrichment that is no
correction stand. [`docs/site.md`](../../site.md#destination-metadata) is
the reference.
