# 50. The Wheel's own research is published as studies, beside the Library

Date: 2026-12-28

## Status

Accepted, amended 2026-12-28, 2026-12-30, and 2026-12-31.

Amended 2026-12-28 by the operator: the section is called **Research**, at
`/research/`. This supersedes the specification's Studies, at `/studies/`,
under which no study was published. The reason: the section now serves
colleagues too, with studies, results on the method, and open tests. It is the
one section for writing addressed to them, with no separate blog. What a single
page is called is open again, since a result or an open test may not be a
study. Until that is decided, a page is a study.


Amended 2026-12-30 by [the Research for colleagues design](../superpowers/specs/2026-12-30-research-for-colleagues-design.md),
which carries out the operator's 28 December decision that Research serves
fellow researchers. It replaces the first specification's choices that a study
is in no feed, is one file of words without images or tables, and shows only its
last correction day. Pieces have their own feed so readers can follow them,
the faces, or both. A piece may have files beside it, of kinds a reader can
inspect whole before publication. The site publishes files named in its text
at addresses carrying their byte hashes, so a page and its evidence arrive
together. `site check` refuses other files in that tree, and the routine runs it
before the commit because every committed file is public. Each correction gives
its day and what changed, so a reader can see what has changed since reading it.
By the liaison's reading, open to the operator's correction, the operator's
approval of a piece covers its files as well as its text.

Amended 2026-12-31 by the operator: one page is an **inquiry** for now. This
replaces the interim name study above, because the site does not qualify for
“study” or “paper” in a strict sense. The source folder and code retain the
name `studies`.

## Context

The project has begun research of its own. The Library holds the source texts
of others
([ADR 0044](0044-the-wheel-keeps-a-library-of-its-source-texts.md)), and an
insight rests on the Wheel's castings
([ADR 0048](0048-an-insight-of-the-wheel-s-workings-is-a-record-of-its-own-shown-where-its-stations-stand.md)).

## Decision

The operator decided on 2026-12-25 (06:35Z) that this research gets a public
home on the site, beside the Library, since it had none.

The brief of that day requires that a study show its date, who made it, its
sources, what could not be verified, and the decision it led to where there is
one; that a pass and its studies lead to each other; that a further study take
words alone; and that no study be public before the operator has approved its
text.

The liaison answered, open to the operator's correction, that a study may set
several old lists side by side (2026-12-25), which is no table under
[ADR 0045](0045-a-correspondence-table-enters-by-admission-after-its-back-test.md),
since it binds nothing in the site's graph; and that a study may quote a short
passage of a text that the Library may not hold, with its author, work, and
place (2026-12-28), since a sentence quoted as evidence keeps no text.

By the design's choices, approved with its
[specification](../superpowers/specs/2026-12-28-research-section-design.md), a
study is one file under `site/studies/`: its text, its title, its days, and its
passes. A second reader, and no program, checks that the text says what the
brief requires. The text is approved before it is committed, since what is
committed is public. A study is no part of the site's graph.

## Consequences

The program cannot tell whether a study states its limits or whether its text
was approved, so both rest on the routine in
[docs/site.md](../site.md#research). Whether a station's account may cite a
study was not needed and is not decided here. It is the operator's.
