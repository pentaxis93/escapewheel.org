# Every destination carries multi-resolution metadata in TOML, and its structural facts come from the graph

Date: 2026-12-15

## Status

Accepted with the design. This draft takes its number in the ADR sequence at integration.

Amends [ADR 0019](../../adr/0019-the-home-page-is-the-operator-s-welcome-and-the-wheel-and-its-ideas-have-pages-of-their-own.md):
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
([station pages design](../specs/2026-12-14-station-pages-design.md)).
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

The operator chose, on 2026-12-15, to design this metadata as the site's own
layer before the home page is redesigned on top of it as its first consumer.
Reason: the site's structure is how its knowledge is found and kept honest,
so it is designed first and populated incrementally, and pages are views onto
it.

## Decision

Every addressable destination on escapewheel.org (a working, a station with
a page, a domain, meaning the Hub or a Quarter, or a Philosophy essay)
carries multi-resolution authored metadata in typed TOML alongside its prose.
One typed projection resolves every destination, carrying its authoritative
facts through and computing its relationships from them.

- **Authored description has two scales, each with one job.** A compact
  phrase (a station's `caption`, a working's or domain's or essay's `line`)
  for subtitles and tight lists, and a `summary` of one or two concrete
  sentences that introduce the destination to a visitor who has not opened
  it, for cards, `<meta>` descriptions, and `llms.txt`.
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
  several lineages at once and one field would force them into one box. The
  operator decided this on 2026-12-15. Reason: the meeting of lineages in a
  working is part of what the site's graph exists to show, and computing it
  from concepts keeps it true and typed once. The existing entry lineage
  tags remain authoritative for what they say. Once an entry names concepts,
  differences between its tags and the lineages drawn from those concepts
  appear as notices. The first view that needs a lineage’s kind and display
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
  [ADR 0013](../../adr/0013-a-face-of-the-wheel-is-a-sibling-at-its-station-or-has-no-station-yet.md)
  and [ADR 0017](../../adr/0017-whether-a-working-clears-or-charges-is-said-once-by-the-strand-it-stands-in.md).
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
  under [ADR 0014](../../adr/0014-the-site-keeps-nothing-that-is-no-longer-true.md).

## Consequences

- `tools/site` gains one typed destination projection, written in Rust by
  [ADR 0002](../../adr/0002-machinery-built-for-escapewheel-org-is-written-in-rust.md),
  replacing the flat lookup in `render.rs`.
- The glossary becomes the graph's vocabulary as well as the entries'. Until
  the glossary pass is extended beyond an entry, concepts are drawn from the
  terms it already holds, and a missing concept is reported as a gap rather
  than written as a free string or an unsourced term.
- A station's membership in the Wheel and the existence of its page stay
  distinct: every station's facts resolve, and only a station with a page is
  a destination ([ADR 0018](../../adr/0018-an-entry-leads-with-its-art-and-its-text-opens-with-the-lyrics.md),
  [ADR 0027](../../adr/0027-best-practice-navigation-in-the-header-and-footer-is-the-top-priority.md)).
  A working apart from the Wheel has no station, domain, or strand.
- The Hub becomes addressable as a domain alongside the four Quarters, and
  workings become selectable alongside stations, domains, and essays.
- Existing URLs, station page routes, Philosophy redirects, moved fragment
  bookmarks, share cards, and feed instants remain unchanged.
- Page layouts, starting with the home page's cards, are specified separately
  on top of this schema.
