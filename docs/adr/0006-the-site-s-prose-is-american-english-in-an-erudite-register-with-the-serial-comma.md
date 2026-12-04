# 6. The site's prose is American English in an erudite register, with the serial comma

Date: 2026-11-27

## Status

Accepted, amended 2026-12-03.

Recorded on 2026-12-01, after the fact, from the sigil-library design
([2026-11-25-sigil-library-design.md](../superpowers/specs/2026-11-25-sigil-library-design.md)),
commit e2b60c7 of 2026-11-27, which applied the decision across the site, and
the operator's own record, which the liaison checked.

Amended 2026-12-03 by
[ADR 0015](0015-the-site-speaks-as-an-observer-and-its-voice-is-held-to-one-reference.md):
the rules of voice for the site's prose are in `site/voice.md`, and
`site check` holds their enumerable part. These replace the statements
below that the entry routine holds the further rules of prose and that
the check proves only form; the register stands. The voice has one
reference so the sessions that generate the site's text have guidelines,
and the check holds what can be enumerated while a reading holds the rest.

## Context

escapewheel.org is written for practitioners and scholars of the
traditions the Wheel draws on. Its first copy was drafted in plain public
prose. At the first review of the site, on 2026-11-26, the operator set its
register: erudite and exact, using the exact term, glossed and linked, and
never breaking a precise idea into careful plain words. Their reason: such
a paraphrase reads as machine-written and talks down to the reader the site
is for.

Spelling was not decided then, and British spelling entered the design in
its review before publication, without the operator's word. On 2026-11-27
the operator decided that the site's prose is American English in an
erudite register, with the serial comma, across the whole site. Their
reason: British spelling had entered without their word. The serial comma
was chosen as the American standard.

The same day the operator decided, for all the public text of their
projects, that it is in American English; weforge-commons
[ADR 0037](https://weforge.build/nodes/seed.weforge.build/rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY/tree/docs/adr/0037-the-operator-s-public-text-is-in-american-english.md)
records that rule, which concerns spelling alone and leaves a project's own
decisions on register standing, escapewheel.org's among them.

## Decision

The site's prose is American English in an erudite register, with the
serial comma, across the whole site: the copy, the Wheel's tellings and
lines, the entries, the glossary, the facets' notes, the twins,
`llms.txt`, the feed, and the design system's specimen.

The register is erudite and exact. The site uses the exact term, glossed
and linked, and does not paraphrase a precise idea into plain words.

## Consequences

Spelling and the serial comma are the American standard. A quotation's
comma or period stands inside its closing quotation mark, and a cited
article's title takes double quotation marks; a gloss keeps its single
ones, as scholarly usage sets them. A title cited keeps its own spelling.

The exact term is glossed in the glossary and linked from the page, so the
register depends on the glossary
([ADR 0007](0007-a-glossary-definition-of-a-lineage-s-term-rests-on-a-source-in-its-own-lineage.md)).
Transliteration is the scholarly one, with its marks, wherever the site's
fonts can set them.

The repository's own text, its documents and its records here, is in
American English with the serial comma, by [AGENTS.md](../../AGENTS.md).
The further rules for an entry's prose are in
[docs/new-entry.md](../new-entry.md#what-holds-for-every-entry).

The rules are kept by review, the liaison's and then the operator's. `site
check` proves the copy's form, not its English.
