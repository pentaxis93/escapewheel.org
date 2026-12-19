# 27. Navigation is a priority throughout the site

Date: 2026-12-14

## Status

Accepted, amended 2026-12-15, 2026-12-16, and twice on 2026-12-19.

Amended 2026-12-19 by the operator's decision of that day (16:21Z): the
footer is designed at the project's discretion, and nothing in it is a
requirement of the operator's, as the last amendment gives. It supersedes
the 15:00Z amendment as a requirement.

Amended 2026-12-19 by the operator's decision of that day (15:00Z): the
footer links to the site's source, as the amendment after the 2026-12-15
one gives.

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

## Amended 2026-12-19, 16:21Z

On 2026-12-19 (16:21Z) the operator decided that the site's footer is
designed at the project's discretion, by convention, like every other part
of the site, with no requirement of theirs on what it holds. The decision
confirms the 2026-12-14 withdrawal of "Notes from the escapement" and
withdraws decision 10 of
[ADR 0028](0028-the-site-s-statistics-are-drawn-from-its-own-server-s-requests-and-identify-no-visitor.md),
the Witnesses count at each page's foot. Their reason: both lines were
their own additions, and with the site about to meet its first outside
readers they read as out of place even to them; the footer should serve
readers as convention does, the goal this record already set. The same
day the liaison recorded, on the city's record of the decision, that the
Source link of the 15:00Z amendment is no requirement of the operator's
either. That amendment is kept as the record of why the link was added.

Judged by convention, the footer is now the site map in its three groups,
Wheel, Explore, and Site, with Source last in Site, and under it one line:
the license on the left and the feed on the right. Both lines the
operator withdrew are gone. The license line stays because an open-source
site states its license where every visitor sees it, which also meets the
operator's decision of the same morning, recorded in
[ADR 0039](0039-the-code-is-under-mit-the-content-under-cc-by-4-0-and-a-face-is-content.md),
that every visitor is told the work is theirs to use. The Source link stays because an open-source site links its
source from its footer. The license moved up into the last line, beside
the feed, where a site's license and its small links conventionally stand.
