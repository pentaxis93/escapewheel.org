# 31. An entry's Morphology stays in its source, and no surface shows it

Date: 2026-12-16

## Status

Accepted.

Supersedes [ADR 0022](0022-each-method-has-a-section-and-an-entrys-engine-links-to-it.md)
as to the Engine's link and its check, and amends
[ADR 0011](0011-a-song-s-audio-is-kept-outside-the-repository-and-named-by-its-bytes.md),
[ADR 0016](0016-an-entry-proceeds-from-what-can-be-checked-to-what-was-observed-and-nothing-on-the-site-is-folded.md)
and [ADR 0018](0018-an-entry-leads-with-its-art-and-its-text-opens-with-the-lyrics.md)
as to the Morphology on an entry's page.
Amends [ADR 0023](0023-a-song-goes-up-on-youtube-by-a-job-that-reads-the-live-site.md)
as to the closing line of a song's video description.

## Context

An entry's Morphology, `crafting.md`, is the record of its working's making:
the Engine, the Symbolic Reduction, the Horological Transmutation, and, for
an entry with a song, the Sonic Transmutation. It stood as the fourth of six
sections on the entry's page, its Markdown twin and its feed item, and search
read it with the page. The crafting circle writes it, and the craft read the
earlier makings back from the published entries.

## Decision

The operator decided on 2026-12-16 at 11:12Z that no entry's page shows a
Morphology section, on any surface a reader meets the entry on: the page, its
Markdown twin, the feed, and search. Reason: the section is very long and
adds nothing for the reader, and it draws the eye from what matters on each
page.

The source keeps the record. `crafting.md` stays a file an entry holds, and
the circle writes it as before, with the song's Sonic Transmutation joined
into it. `source::RECORD` names the section, and `Entry::shown` gives the
sections the page, the twin and the feed render; search reads the page, so
it follows. The craft reads the earlier makings from `crafting.md` in the
circle's checkout of this repository, in place of the published entries.

## Reason

The record serves the craft, and the craft can read it where it is written.
A reader meets the face, the song, the statement, and the prose around them;
the specification behind them belongs with the work that made them. One
filter in the source, which every surface takes its sections from, keeps the
page, the twin, the feed, and search from drifting apart.

## Consequences

The rules that held the published section go with it: the Engine item's link
to its method's section on the Method page and the check of its name
(`tools/site/src/method.rs` is removed); the Sonic Transmutation that an entry
with a song had to hold; and the voice's and the Markdown's checks of the
Morphology's text. The Method page keeps both methods' sections and anchors,
and no longer says that an entry records its reduction, its Engine, or its
rule. The glossary's Engine and Morphology terms are removed; the terms the
Morphologies alone used stay. A glossary locator follows a use on the
published page. Where a term has no such use, its definition and any
sources stand alone. A link to
`#crafting` reaches the entry's page and no section. The design specimen
shows no Morphology. Whether the circle keeps writing a Morphology, and in
what form, is not part of this decision.
[docs/site.md](../site.md#the-morphology-stays-in-the-source) gives the
account.
