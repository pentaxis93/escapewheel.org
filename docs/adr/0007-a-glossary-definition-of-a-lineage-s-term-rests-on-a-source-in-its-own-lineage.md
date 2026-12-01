# 7. A glossary definition of a lineage's term rests on a source in its own lineage

Date: 2026-11-30

## Status

Accepted

Recorded on 2026-12-01, after the fact, from the glossary-pass design
([2026-11-30-glossary-pass-design.md](../superpowers/specs/2026-11-30-glossary-pass-design.md)),
whose third decision it is, and the header of `site/glossary.toml`.

## Context

The site writes in exact terms: a tradition's own word for a thing, a
watchmaker's, a physiologist's. Its glossary defines them, and the render
links the first use of a term on a page to its definition. On 2026-11-30
the operator decided that the glossary and its cross-links are among the
site's greatest values, since the linking multiplies the site's value.

When the glossary pass was designed, most definitions cited nothing, some
cited a page that could not be read at the passage, and some rested on
another tradition's source, as a term of Hermetic Qabalah on a page about
the Jewish Kabbalah. The glossary file's header then called the
definitions the operator's to change.

On 2026-11-30 the operator decided that a definition's authority is its
source in its lineage, not the operator: a definition is sourced in its own
lineage and links back to it, so the definitions are not the operator's to
change at will. The reason recorded is the one the decision carries: a
definition's authority is its source, and the glossary's value rests on
it.

## Decision

A glossary definition of a term of a lineage or a discipline rests on a
source in that term's own lineage, and links to it. The definition says
only what its source says; a sentence of the site's own says so in the
site's voice. A definition is not changed at will, by the operator or by a
session: a change to it rests on its source again.

A coinage of the site's own has no outside source, and says that it is the
site's own.

## Consequences

A term of a lineage names its `lineage`, from a closed list in
`tools/site/src/glossary.rs`, and records each source its definition rests
on: what is cited, an address that opens at the passage, the place, and
its rung, the primary account or a recognized scholarly reference. A
source of one tradition does not stand for another's term, a refinement
the outside review of the design proposed and the liaison took.

No definition goes up before a second reader has checked it against its
source. The term's seal records that reading, and
`site/glossary-readings.md` holds the reading with the source's own words.
Any change to a sealed definition or its sources breaks the seal, and `site
check` refuses the glossary until the term is read again. The seal is a
tripwire and no proof ([docs/site.md](../site.md#the-seal)).

A term of a lineage for which no source is found is not written, and the
word reads bare until the operator rules on it.

[docs/site.md](../site.md#the-glossary) is the reference that governs the
glossary's file, and
[skills/glossary-pass/SKILL.md](../../skills/glossary-pass/SKILL.md) is the
procedure that writes to it.
