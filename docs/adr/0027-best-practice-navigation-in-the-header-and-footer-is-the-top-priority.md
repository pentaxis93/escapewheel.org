# 27. Navigation is a priority throughout the site

Date: 2026-12-14

## Status

Accepted, amended 2026-12-15, 2026-12-16, and 2026-12-19.

Amended 2026-12-19 by the operator's decision of that day (15:00Z): the
footer links to the site's source, as the amendment at the end gives.

Amended 2026-12-16 by [ADR 0034](0034-the-map-and-the-thread-are-separate.md). The Wheel and its footer link to the Thread alongside Stations.

The 2026-12-15 decision extends the navigation goal
to the entire site. The 2026-12-14 decisions are recorded below.

## Context

[ADR 0020](0020-the-footer-maps-every-page-and-repeats-the-header.md)
recorded the navigation design judged best practice in December 2026.
Keeping that design as a requirement would tie future changes to the
judgment made at the time. The operator's goal was for the site's links,
including those in the footer, to follow best practice as the site evolves.

## Decision

On 2026-12-14, the operator made best-practice navigation in the site's header
and footer the top priority for both. The builder chooses how to meet that
goal. This supersedes ADR 0020.

On the same date, the operator withdrew the request recorded in
[ADR 0003](0003-the-site-is-the-wheel-s-sigil-library-and-the-notes-of-its-workings.md)
to keep "Notes from the escapement" at the foot of every page. No separate
reason was recorded for the withdrawal. The builder decides whether the line
serves the footer under the same goal.

## Consequences

Judge future changes to the header and footer by current best practice for
helping readers find and follow links across the site.

## Amended 2026-12-15

Amended 2026-12-15. The operator made navigation a critical capability throughout the site,
from the shared header and footer to the links within a page. A change
that introduces a kind of page gives it its place in the site in the
same change. Its links show where it stands, how to reach neighboring
pages, and how to move up or down the structure where those routes exist.
The links follow the subject's structure and use the site's spare voice.

For the Wheel, moving through the pages is how a reader learns how the
Wheel is arranged. Station pages therefore link to their neighbors in the
Wheel's sequence, across passes and domains. The Stations index lists the
pages in that order. A station leads back to its place in its domain
ledger and down to its workings. A working leads back to its station.

## Amended 2026-12-19

On 2026-12-19 (15:00Z) the operator decided that the footer carries a Source
link to the site's repository on WeForge, on every page that has the footer.
Their reason: a Source link is the convention of an open-source site, and the
footer's license line tells every visitor that the faces and the craft are
theirs to use, so the footer should show them where to take them; until then
the only link to the source was a line in the colophon. The link leads to
WeForge, by the standing decision on where a shared link to the repository
leads.

The link is the last of the footer's Site group, named Source, and leads to
the repository the site's settings name, so it moves with them. It stands
among the site's own pages because the source is the site's too: the group
holds what the site is and how it was made, and the source is where both
can be read whole.
