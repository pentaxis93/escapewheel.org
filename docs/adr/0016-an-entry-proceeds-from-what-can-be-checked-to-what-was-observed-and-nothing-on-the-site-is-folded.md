# 16. An entry proceeds from what can be checked to what was observed, and nothing on the site is folded

Date: 2026-12-03

## Status

Superseded in part

[ADR 0018](0018-an-entry-leads-with-its-art-and-its-text-opens-with-the-lyrics.md)
supersedes this record on 5 December 2026 as to three things: the Song's
place after Function and role; the clause that the Song's lyrics stand open
under it; and the sentence that `SECTIONS` alone sets the order of the page,
the twin, and the feed. An entry leads with its art, the face with the song
under it, and its text opens with the lyrics. What stands of this record is
the six sections' order, from what can be checked to what was only observed;
that nothing on the site is folded; what it kept of ADR 0010; and the
decision of 25 November 2026 on a section's anchor, for the six sections.
The text below is kept as it was decided.

Recorded on 2026-12-04 from the voice design
([2026-12-03-bridges-voice-design.md](../superpowers/specs/2026-12-03-bridges-voice-design.md)),
which gives the operator's decisions with their times and reasons.

Supersedes [ADR 0010](0010-an-entry-leads-with-the-experience-and-folds-its-provenance.md)
as to the order of an entry's sections and the disclosure that held four of
them, and the decision of 1 December 2026 as to the Morphology's fold. What
stands of ADR 0010 is below.

## Context

ADR 0010 set an entry's page to open on its Field notes and its Function and
role, the one first-person section and the Wheel's own scheme, and to hold
the Operational synthesis, the Formulation, the Morphology, and the
Reflections under one closed disclosure, the Morphology with a fold of its
own. The decision of 1 December 2026 had already folded the list under
"Horological Transmutation".

The operator tested the site and found that an entry which opens on its one
first-person section and compresses its technical sections reads softer and
more subjective than before, and that the folds were easy to miss altogether.

## Decision

The operator's decisions of 3 December 2026, each with its reason as the
design gives it.

- **The order of an entry's sections comes into this change (13:44Z).**
  Reason: with the Field notes at the top and the technical sections
  compressed, an entry reads softer and more subjective than before.
- **An entry proceeds from what can be checked to what was only observed
  (14:12Z).** The order is the hand's to choose, as the one most fitting to
  an anthropologist and to the stance, and the hand chose the order of
  25 November 2026: Function and role, the Song where the entry has one,
  Operational synthesis, Formulation, Morphology, Reflections, and Field
  notes. A field study is ordered so: the object is identified and placed,
  described, and compared with its neighbors, and the observer's own account
  comes last, as the most qualified layer of the record. Each section rests
  on something different:

  | Section | What it rests on |
  |---|---|
  | Function and role | the Wheel's own scheme |
  | Operational synthesis | the tradition's account, with its sources |
  | Formulation | the derivation of the statement |
  | Morphology | the face's code, fact by fact |
  | Reflections | a comparison across the faces |
  | Field notes | one observer's experience |

- **No section of the site is folded (14:12Z, reasons at 14:21Z).** Content
  that belongs on the site stands in full display, as a page of a book holds
  all of its text. Reasons: on testing the site, the folds were easy to miss
  altogether; a grimoire and an anthropological field report can be complex
  and detailed, so the site may be as complex and detailed as it has to be;
  and content is edited until it is fit to show, never folded away.

## What stands of ADR 0010

- The working's statement stands in the head, between the station's line and
  the day published, as a block quote, verbatim and whole. It links no term
  and is left out of the entry's search text.
- Nothing is removed. Every section, every heading, and every anchor stays,
  and the language of the site is not made plainer.
- Links and search reach every section. An entry stays one search record
  holding every word of every section.
- The twin and the feed take the page's order, whole
  ([ADR 0009](0009-agents-are-first-class-visitors-and-the-site-serves-them-at-full-depth.md)).

The reason of the decision of 1 December 2026 for the Morphology's fold, in
its last clause, that no field note becomes testimony, stands, as does the
decision of 25 November that each section is its own anchor, named by its
file.

## Consequences

`SECTIONS` alone sets the order of the page, the twin, and the feed, which is
again the order of an entry's files; no other list orders them. No page of
the site renders a `<details>` element: Provenance's disclosure, the folds
over the Morphology's lists, and the Song's closed lyrics are gone, the
lists under "Horological Transmutation" and "Sonic Transmutation" stand open
as the list under "Symbolic Reduction" does, and the Song's lyrics stand
open under it.

`site/unfold.js` has nothing to open, so it is removed, with the line that
loads it. A link to a section arrives by the browser alone, and the browser
scrolls to a target once, as the page first lays out. A font that arrived
afterward and set the text above it in other widths would move the heading
out of view (at 390 px by as much as 59 px, measured on the first entry). So
the stylesheet sets every face `font-display: optional`, which keeps a font
that has not arrived by the first paint out of that page, and the head
preloads the five Latin files so they arrive in time.

There being no region to count apart, a term or a name links at its first
use on a page.

A feed item's `<id>`, `<published>`, and `<updated>` never change, and its
content follows its entry. The feed is rendered from the entries as they
stand, so this decision's order changes an item's content, and nothing
already sent comes back as new to a reader that keys on an item's id and
dates.

A list that reads badly on a small screen is mended by editing it, never by
folding it.
