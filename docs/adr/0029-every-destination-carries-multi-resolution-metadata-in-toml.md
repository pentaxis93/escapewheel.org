# 29. Every destination carries multi-resolution metadata in TOML, and its structural facts come from the graph

Date: 2026-12-15

## Status

Accepted, amended 2026-12-16 and 2026-12-26.

Amended 2026-12-26 by [ADR 0035](0035-passes-follow-their-traditions-native-sequence-across-three-tracks.md#amendment-of-2026-12-26): no station has a track.

Amended 2026-12-16 by [ADR 0035](0035-passes-follow-their-traditions-native-sequence-across-three-tracks.md). The graph supplies a station’s pass and track. A pass has an array of operation references.

Amended 2026-12-16 by
[ADR 0033](0033-a-destination-s-metadata-is-claims-indexed-by-the-wheel-s-own-lenses.md),
on the operator's decision of that day to pay the cost of changing this
record now, to build the right long-term emergent structure. A
destination's `summary`, `concepts`, and `images` are retired into claims
that say where they come from, indexed by the Wheel's own lenses. Its
concepts are computed from its claims, and its card, its page's
description, and its line of `llms.txt` compose from its compact phrase and
its claims. This supersedes the Decision's items on the summary, on
`concepts` as an authored list, and on `images`, and the text of each is
kept below. The compact phrase, lineage flowing through concepts, a
strand's operation, the carried facts and computed relationships, the
Philosophy companion file, incremental population, and enrichment that is
no correction stand.

Amended 2026-12-16 by the
working-placement design (`docs/superpowers/specs/2026-12-16-working-placement-design.md` at commit `f012467843f1`).
The circle makes a new working's line, summary, concepts, and images during
crafting, and the entry routine carries them. ADR 0033 changes the form of
the last three fields to claims when its cutover lands. The circle still
makes the placement during crafting.

Amends [ADR 0019](0019-the-home-page-is-the-operator-s-welcome-and-the-wheel-and-its-ideas-have-pages-of-their-own.md):
a Philosophy essay's line and its other metadata move from the manuscript
into a companion TOML file, and every addressable destination carries
multi-resolution metadata projected through one typed destination model
rather than a single flat line.

## Context

escapewheel.org is a research project as much as a publication. Its knowledge
is still forming: how the stations connect, and how the workings form, is
learned by building. The site's structure is built first and populated
incrementally, with care for the craft at each step. The craft keeps the
whole cohesive, and the structure is relied on to flag early, by its checks,
anything placed wrongly.

On December 14, 2026, the site introduced destination-owned card metadata so
that a working, a station, a Quarter, or a Philosophy essay supplies its own
title, canonical path, and short description wherever the site links to it
([station pages design](../superpowers/specs/2026-12-14-station-pages-design.md)).
In `tools/site/src/render.rs`, that lookup collapsed all four kinds of
destination into one flat record (`title`, `path`, `line`, and an optional
`aspect`).

One short string then had to serve as a compact subtitle, a card invitation,
a `<meta name="description">`, and an `llms.txt` gloss, and every card was
sparse. Facts the repository already holds, such as a station's strand and
sibling faces, a Quarter's theme and seeds, a working's station and song, and
a Philosophy concept's place in its series, were dropped at the lookup
boundary. Philosophy kept each essay's line in a Markdown blockquote rather
than typed TOML. And nothing recorded which concepts a destination is about,
so the connections among destinations, which the site exists to discover,
were invisible to its structure.

On 2026-12-15, the metadata schema was placed ahead of the welcome's card
design so that pages can read from a common checked source while the
descriptions are populated in passes.

## Decision

Every addressable destination on escapewheel.org (a working, a station with
a page, a domain, meaning the Hub or a Quarter, or a Philosophy essay)
carries multi-resolution authored metadata in typed TOML alongside its prose.
One typed projection resolves every destination, carrying its authoritative
facts through and computing its relationships from them.

- **Authored description has two scales, each with one job.** A compact
  phrase (a station's `caption`, a working's or domain's or essay's `line`)
  for subtitles and tight lists, and a `summary` of one or two concrete
  sentences to introduce the destination. The current welcome uses the
  compact phrase. `llms.txt` and the page descriptions for stations, domains,
  and essays use the summary, with the compact phrase as a fallback.
- **A destination names the concepts it is about by the glossary.**
  `concepts` lists glossary terms by their canonical `name`, so that two
  destinations about one concept are linked in the graph and `site check`
  refuses a name the glossary does not hold. A concept is listed because the
  destination develops, embodies, or depends on it, not because it is
  mentioned, compared, or set aside. A list may be empty while the judgment
  is unsettled. These references add no link to any page's prose.
- **Lineage flows through concepts.** A destination's lineages are computed
  from the glossary terms it names: several, one, or none, never typed. No
  destination carries a lineage or tradition field, since a working may hold
  several lineages at once. Computing them from concepts keeps each
  definition's source in the glossary, where it is already recorded. An
  entry's lineage tags retain their own meaning. Once an entry names
  concepts, differences between its tags and the lineages drawn from those
  concepts appear as notices. The first view that needs a lineage’s kind and display
  name will define them.
- **A destination may carry images, which are not concepts.** `images` is an
  optional short list of concrete touchstones, such as a figure, a scene, or
  a mechanism of the dial. They describe, and link nothing.
- **A strand may name its operation by the glossary.** Where a braided set's
  operation is a glossary term, the set may reference it by canonical name,
  and the term and its lineage become facts of the strand. A strand need not
  reference one, and a strand whose operation the glossary does not hold, or
  holds as the site's own, stays valid. The site makes no claim of a strand's
  tradition until a view needs one and says what it means by it.
- **Facts are carried, relationships are computed.** Authored facts (a
  working's publication date and song, a station's sequence number, a
  domain's label, element, hour, theme, and seeds) stay where they are
  authored. The domain’s aspect uses its element and hour. A station's
  domain, strand, position within its braid, and faces follow from the
  Wheel. A working's station and an essay's place in its series follow
  from their sources. The projection computes these relationships, consistent with
  [ADR 0013](0013-a-face-of-the-wheel-is-a-sibling-at-its-station-or-has-no-station-yet.md)
  and [ADR 0017](0017-whether-a-working-clears-or-charges-is-said-once-by-the-strand-it-stands-in.md).
- **Philosophy takes a companion TOML file** keyed by essay ID, holding each
  essay's line and new metadata. The manuscript stays the authority for
  titles and reading order.
- **Every destination and every reference is checked**, whether or not a
  page shows it, by the same resolution the renderer uses.
- **The metadata is populated incrementally.** A new field falls back to what
  the destination already has until it is written, and its text is written
  in passes held to the site's voice, not in one batch.
- **Enriching metadata is not a correction.** Adding `summary`, `concepts`,
  `images`, or a song's `style` to a published entry, leaving its record and
  its structural claims intact, does not set `corrected` and does not move
  Atom instants, as adding `line` to every published entry did on 2026-12-14.
  Correcting a false claim a working's metadata makes remains a correction
  under [ADR 0014](0014-the-site-keeps-nothing-that-is-no-longer-true.md).

Amended 2026-12-16: At 11:04Z the operator decided that placing a
working is part of its crafting. The metadata connects a working to
every other destination, and the graph of those connections is the
heart of the research. For a working from this change on, this
supersedes the schema design's giving of that composing to the entry
routine.

## Consequences

- The rule lives in the craft's
  [placement reference](../../craft/skills/archetypal-invocation/references/placement.md).
  The circle reads the graph from the site's own TOML sources. The
  routine makes a placement only where the draft supplies none that
  keeps its shape.

- `tools/site` gains one typed destination projection, written in Rust by
  [ADR 0002](0002-machinery-built-for-escapewheel-org-is-written-in-rust.md),
  replacing the flat lookup in `render.rs`.
- The glossary becomes the graph's vocabulary as well as the entries'. Until
  the glossary pass is extended beyond an entry, concepts are drawn from the
  terms it already holds, and a missing concept is reported as a gap rather
  than written as a free string or an unsourced term.
- A station's membership in the Wheel and the existence of its page stay
  distinct: every station's facts resolve, and only a station with a page is
  a destination ([ADR 0018](0018-an-entry-leads-with-its-art-and-its-text-opens-with-the-lyrics.md),
  [ADR 0027](0027-best-practice-navigation-in-the-header-and-footer-is-the-top-priority.md)).
  A working apart from the Wheel has no station, domain, or strand.
- The projection exposes the Hub alongside the four Quarters and gives
  views one lookup for workings, stations, domains, and essays. The
  welcome's existing Quarter rows continue to select the four Quarters.
- Existing URLs, station page routes, Philosophy redirects, moved fragment
  bookmarks, share cards, and feed instants remain unchanged.
- Page layouts, starting with the home page's cards, are specified separately
  on top of this schema.
