# 33. A destination's metadata is claims that say where they come from, indexed by the Wheel's own lenses

Date: 2026-12-16

## Status

Accepted, amended 2026-12-16, 2026-12-26, and 2027-01-02.

Amended 2027-01-02: a station is described by its compact phrase alone. See [the amendment](#amendment-of-2027-01-02).

Amended 2026-12-26 by [ADR 0035](0035-passes-follow-their-traditions-native-sequence-across-three-tracks.md#amendment-of-2026-12-26): no station has a track.

Amended 2026-12-16 by [ADR 0035](0035-passes-follow-their-traditions-native-sequence-across-three-tracks.md). Station claims live under `[[pass.station.claim]]`. The graph supplies pass and track as structural facts.

Amends [ADR 0029](0029-every-destination-carries-multi-resolution-metadata-in-toml.md):
a destination's authored `summary`, `concepts`, and `images` are retired
into claims, its concepts and lineages are computed from them, and its
card, its page's description, and its line of `llms.txt` compose from its
compact phrase and its claims.

## Context

ADR 0029 gave every destination of escapewheel.org authored metadata at
several scales: a compact phrase, a `summary`, a list of `concepts` by
glossary name, and a list of `images`. Its first population trial drafted
them for the home page's fourteen destinations. The draft passed every
rule, and showed two limits of the schema itself.

Two destinations were joined only when they named one glossary term, so
two traditions that describe one act in their own words stayed apart:
Martin Ruland's *separatio* at Station 6 and the *Aṣṭāṅga Hṛdaya*'s
division of food into essence and waste in Tincture shared nothing the
graph could see. A recurring concrete figure was a free string in `images`.

A card already shows a destination's number, strand, title, faces, and
song. A `summary` written beside those became a catalog abstract that
repeated them.

On 2026-12-16 at 12:36Z the operator decided that what makes this metadata
support emergent structure and carry understanding, even to a reader new to
the Wheel, is designed before any destination is populated. Reason: even a
small improvement before population may make a large difference, and
populating first would fill the site with metadata the design may change.
The glossary stays central, since it keeps every connection grounded in a
source and apart from what the Wheel asserts.

## Decision

The operator made the design on 2026-12-16, and chose in it to pay the
cost of changing ADR 0029 and the existing specifications now, to build
the right long-term emergent structure. The
design (`docs/superpowers/specs/2026-12-16-metadata-emergence-design.md` at commit `f012467843f1`)
gives each decision with its time and what was answered on the operator's
behalf.

- **A destination's authored metadata, beyond its compact phrase and a
  song's `style`, is a list of claims.** A claim is one unit across
  glossary terms and destinations: a line of text, the lenses it stands
  under, and what it rests on. A destination's claim has one of four
  stances. It `takes` what a tradition or a cited text says, `extends` it
  as the Wheel's own assertion, `sets-aside` a term or a comparison, or
  `figures` a concrete touchstone. It rests on glossary terms, on a
  one-off source that its destination's prose already cites, on a fact of
  the face's code or the song's recording, or on the Wheel's own word,
  marked `own`. It names no other destination and holds no identifier.
- **The lenses are the Wheel's own index.** `site/lenses.toml` holds a
  small vocabulary of literal operations, bodily loci, and concrete motifs,
  each marked `own`. A lens is a shelf on which claims of different
  traditions stand side by side, each in its own words. It asserts no
  equivalence between them, and a doctrinal bucket is no lens.
- **What a tradition says is on a sealed glossary term first.** A term may
  carry claims, which are part of its seal and of its reading. A family's
  term that bundles members with different acts or seats is split, by the
  glossary pass, when a member needs a claim of its own.
- **A `takes` claim stays under the glossary's guard.** Its lenses are
  lenses of its terms' sealed claims, its text says only what its terms and
  its source say, and the glossary pass's second reader reads it against
  them. What the Wheel adds is a separate `extends` claim.
- **The lens vocabulary grows as the glossary does.** The operator decided
  at 14:16Z that a session adds a lens when a sealed source states the
  operation, the locus, or the motif, and a second reader checks that its
  one-line definition is literal. The operator sees every addition in the
  site's lens report and rules only on a contested one. This supersedes the
  design's "operator-gated growth". A lens is carried by at least one
  sealed term claim, and its definition is part of that term's seal.
- **Concepts and lineages are computed.** A destination's concepts are the
  terms its `takes` and `extends` claims name, and its lineages follow from
  them as ADR 0029 has it. A `sets-aside` claim stays in the graph and adds
  neither.
- **A card composes at render time.** A general door sets the compact
  phrase, the lead claim, which is the first substantive claim in authored
  order, and the `figures` touchstones. A later view of the graph reuses
  the card and sets in the lead's place the claim that matched its
  question.
- **No surface a reader meets shows a Morphology, the Cognitive
  instructions, or a field note through a claim.** A claim neither quotes
  nor paraphrases them
  ([ADR 0031](0031-an-entry-s-morphology-stays-in-its-source-and-no-surface-shows-it.md),
  [ADR 0032](0032-cognitive-instructions-are-removed-from-published-pages.md)).
- **Git's TOML stays the one authority.** Any graph database is a
  projection rebuilt from the checked tree.

Everything else of ADR 0029 stays in force: the carried facts, the
computed Wheel and series relationships, a song's `style`, a braided set's
`operation`, the Philosophy companion file, incremental population, no
prose link from metadata, and enrichment that moves no Atom instant.

## Reason

The operator's reasons are those given with each decision above: that an
improvement made before population may make a large difference, that the
glossary keeps every connection grounded in a source and apart from what
the Wheel asserts, and that the lenses' guard is the glossary's own, so
that daily crafting and population never wait on the operator for a lens.

The design's own reasons are the two limits in the Context. A claim asks
for one statement and where it comes from, so each can be checked,
attributed, and set beside another, where a summary beside a card repeated
the card. A shared lens lets two traditions stand together on a plain word
while the site asserts nothing about whether they agree.

## Consequences

- `tools/site` drops the three fields and gains the lenses, a term's
  claims with the seal's extension, a destination's claims with their
  stances, the computed concepts and lenses, the composed card and
  descriptions, a `kind` on each gap of `site/concept-gaps.toml`, and a
  read-only report, `site lenses`.
- Every seal in the glossary stands until its term gains a claim, since a
  term with no claim adds nothing to the seal's text. A change to a lens's
  definition breaks the seal of each term that carries the lens.
- The glossary pass gains a term's claims and lenses, and the reading of an
  entry's `takes` claims. Its change to `craft/` is merged outside the
  crafting circle's hours.
- The specifications of the destination metadata schema, the home page's
  cards, and the placement of a working take dated amendments, as does the
  placement's plan, and the placement's public file carries claims in
  place of the three fields.
- Where an entry already holds the three fields when this change lands,
  its patch removes them, and it gives each gap already in
  `site/concept-gaps.toml` the kind `concept`. It writes no claim. Such a
  working's card shows its compact phrase until metadata-population writes
  its claims.
- The tags and a Quarter's seeds are unchanged. A lens is a separate index
  that carries its provenance.
- The first lenses, the glossary splits and terms they need, and every
  destination's claims are written by metadata-population, after this
  change.
- Existing URLs, feeds and their instants, share cards, Philosophy
  redirects, and moved-fragment bookmarks are unchanged. A split, and a
  term added to ground a lens, change prose links as any glossary pass
  does, and each one's patch names the pages.

## Amendment of 2027-01-02

The operator decided on 1 January 2027 that the search description and the
shared-link description of Strength's page say only the station's short line,
as Banishing's do, and on 2 January that Strength, Samāna, and Separation, the
three stations whose line a claim followed, are each described by that line
alone, on their cards and in `llms.txt` too. Reason: every station is then
described the same way. So no lead claim follows a station's compact phrase in
any of these places. A station's claims still give its card the touchstones,
and its page the concepts and lenses that join it to others.
