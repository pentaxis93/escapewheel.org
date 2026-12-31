# 48. An insight of the Wheel's workings is a record of its own, shown where its stations stand

Date: 2026-12-23

## Status

Accepted, amended 2026-12-27, and 2026-12-30.

Amended 2026-12-27 by the liaison's decision: an insight's texts are prose in
paragraphs, with emphasis and with links written as `[words](address)`, to a
page of the site or to an outside source. A list, a quotation, code, HTML, and
any other form of link are refused. The evidence is
at most 120 words of our own prose, so the page and its Markdown twin need to
agree only on the forms such prose uses. Evidence set out casting by casting
takes a sentence or a short paragraph for each. A real insight that cannot be
told plainly without a list is the reason to open this again.

## Context

Formulating a working shows things that no one working holds: how its face
stands to the station's other faces, to the other stations of its pass, and to
the Wheel. They are kept raw and private at a circle's closing.

## Decision

The operator decided on 2026-12-23 (15:18Z) that a reader meets an insight on
the page of the station or pass it belongs to, over a page for each insight
and over no showing at all, taking longer pages as the cost. An insight is a
file under `site/insights/`, apart from a claim and a lens. It names the
stations it is about and the published castings it rests on. Its home is
derived: the smallest unit of the Map that holds every station it is about.
Its standing, untested, held, or did not hold, is derived from the castings
the record names. The record holds the present state, and Git holds its
history. One that did not hold is no longer asserted, and stays as a sentence
that reports the result. What the text says of a casting can be checked in
that casting's entry, and what it concludes is the Wheel's own, marked by its
standing and its test. A second reader reads it beside the private sources
before it is published.

The design was made smaller on 2026-12-24, since what a reader of a station or
a pass never meets costs more to build and keep than to go without. The liaison
accepted these, each open to the operator's correction:

- A record holds its present state, and no list of dated events from which the
  standing would be worked out.
- The number of insights to a home is guidance in the insights pass, and
  `site check` does not fail on it.
- No check looks for the Map's numbers in a text. The second reader does.

A home, too, follows from the stations an insight is about and from nothing
else. A key that moved a home outward was left out the same day, since no
approved insight used it and every check and page would have carried it. A
later insight that cannot be placed without such a key is the reason to open
this again.

On 2026-12-23 the operator approved the wording of the first insights with one
sentence cut, which told a conclusion's possible second explanation: it only
restates what every disciplined scientist already understands. So no insight's
text carries general caution.

The liaison, approving the design on 2026-12-23, answered these questions of
the operator's, each open to their correction:

- A pass's insights are met in the pass's section on its domain's page. A page
  for each pass would give them room to grow, at the cost of a new family of
  pages.
- A hand records that a casting's making bore an insight out or went against
  it, and a second reader checks it. A wear is recorded only at the operator's
  word. So a making can reach the site before the operator has seen it; asking
  their word for each would make every pass wait on their time.
- After the first wording, which the operator approved and which sets the form,
  a second reader and the liaison read an insight's text before it is
  published. The operator's approval of every insight's wording was the other
  choice.
- No voice that took part is named, since the page would then say who said a
  thing, which writing the text fresh is there to avoid.
- An insight that did not hold stays on its home as one sentence, since a
  reader cannot otherwise see that it was tried.

The design (`docs/superpowers/specs/2026-12-23-formulation-insights-shown-design.md`
at commit `d28b90a2be73`) and the plan
(`docs/superpowers/plans/2026-12-23-formulation-insights-shown.md` at the same
commit) give the reasoning in full.

## Consequences

A station's page carries statements about the station as a whole. A record
survives a move of the Map, since its keys hold no path and no number, and an
outside link to its old place lands on that page without its fragment. A link
in its text to a page that moves is mended as any link of the site is. The site
gains a routine that follows each published entry and each correction of one.

## Amendment of 2026-12-30: the first sequence

On December 30 the operator gave priority to keeping the completed sequence
together and making room for the next casting; they gave no separate reasons
for the individual choices. The design places each insight by its raising
casting.

Amended 2026-12-30. The operator moved first-sequence insights to the archive when the stations open. This supersedes their placement here alone; later insights keep this decision’s placement. See [ADR 0051](0051-the-first-sequence-keeps-its-places-while-stations-open.md).
