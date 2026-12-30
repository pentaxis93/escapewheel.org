# 28. The site's statistics are drawn from its own server's requests and identify no visitor

Date: 2026-12-12

## Status

Accepted, amended 2026-12-16, twice on 2026-12-19, and 2026-12-30.

Amended 2026-12-19 by the operator's decision of that day (16:21Z): decision
10 is withdrawn, and no page of the site shows a count at its foot, as the
section "Amended 2026-12-19" gives. Later the same day the course reader's
pages followed, as the section on the course's pages gives.

Amended 2026-12-16 by [ADR 0034](0034-the-map-and-the-thread-are-separate.md). A canonical Statistics row claims its retired paths, so the counts follow the page.

## Context

Server requests give the site a way to measure its reach and readership.
The statistics design (`docs/superpowers/specs/2026-12-12-wheel-statistics-design.md` at commit `f012467843f1`)
gives the contract between this repository and weforge-infra, which owns
collection, counting, and serving the public files.

## Decision

The operator made these decisions on 2026-12-12. Decisions 4 and 9
have no separate reason recorded.

1. **One set of counts per page.** The page is the site's unit. Its
   Markdown twin counts toward the same page.
2. **Count requests that reach the site's server.** This includes requests
   from agents and crawlers that a page script would miss
   ([ADR 0009](0009-agents-are-first-class-visitors-and-the-site-serves-them-at-full-depth.md)).
   Collection uses no tracking script, cookie, storage on a visitor's
   device, or third-party analytics.
3. **Keep no visitor identifier.** Edge reads the country and drops the
   address at once. The site keeps no fingerprint or daily hash. This
   keeps trackers out of the system, avoids the need for a privacy notice
   for this collection, and is the fastest design to build. Unique
   visitors, return visits, and paths cannot be counted or recovered.
4. **Keep the request's page and time, visitor kind and name, source,
   country, language, and device class.** The store keeps the fields from
   which those dimensions are drawn, within the privacy rule above.
5. **Count rotations and witnesses separately and give them equal
   standing.** Rotations measure reach and include crawler loads and
   reloads. Witnesses measure readership and include browser reads and
   requests by agents fetching for a conversation. A reload that meets
   the witness rules counts again because the site cannot distinguish it
   from another read.
6. **Classify requests when the store is read.** Keep the request's
   descriptions of itself, including user agent and referrer, on the
   server in the form allowed by decision 3. Visitor kinds change, and a
   classification fixed at collection would lose what it did not foresee.
7. **Keep as much as the data structure allows within decision 3.** A
   small relational database supports analysis over time. The server
   uses SQLite.
8. **Keep the data in the site's own store.** The dashboard is on the site,
   and a third-party counter would add an integration and a privacy
   notice.
9. **Give Statistics a first-class public page in the main navigation.**
   Its place in the header and footer follows
   [ADR 0027](0027-best-practice-navigation-in-the-header-and-footer-is-the-top-priority.md).
10. **Show one number at each counted page's foot.** It is the page's
    witness count, linked to that page's row on Statistics, so the number
    describes the reading of the page at hand. *Withdrawn on 2026-12-19;
    see the amendment below.*
11. **Use the counts to understand the site's readership.** Later changes
    to the site can rest on what is learned.
12. **Begin public counts at zero on one UTC day after country collection
    is verified.** This decision of 08:11Z supersedes the design's
    earlier collection-before-country order for public counts. Collection
    can run privately before the start. The public counts use requests from
    the start day forward, so every count has country data from the first
    hour. The kept logs seed nothing. Statistics has no start-date lines,
    and its copy says that breakdowns cover whole days through yesterday.
    Publish the page once the counts begin. The operator accepted losing
    six weeks of history without country data and publishing about a day
    later to keep that history out of the unknown-country totals.

## Consequences

Decision 3 governs wherever it meets decisions 6 and 7. The store holds
request descriptions within that limit. The site publishes aggregates,
and a page's address is the only request string that can appear in the
public files. The counting rules can redraw the whole retained history.
A finer public view requires a later decision by the operator.

## Amended 2026-12-19

On 2026-12-19 (16:21Z) the operator decided that the site's footer is
designed at the project's discretion, by convention, like every other part
of the site, and holds nothing as a requirement of theirs. That decision
withdraws decision 10: the Witnesses count leaves the foot of every page of
the site. Their reason: the count was their own addition, and with the site
about to meet its first outside readers it read as out of place even to
them; the footer should serve readers as convention does, the goal
[ADR 0027](0027-best-practice-navigation-in-the-header-and-footer-is-the-top-priority.md)
already set. Convention puts no counter in a footer.

The other decisions stand. Statistics keeps its page, its place in the
header and footer, and a row for each counted page, under the same
fragment as before, so a link to a page's row still lands. The site's
pages no longer load `site/count.js`. The course reader serves that script
to its own pages, whose footer is the course's and is not changed here.

## Amended 2026-12-19, the course's pages

Later on 2026-12-19 the course reader's reading index and lessons followed
the site's footer. They no longer show the Witnesses count or load
`site/count.js`, which nothing else loaded and which is removed. The Mayor
judged that the operator's reason for the site's footer carries to the
course's: a footer serves readers as convention does, and convention puts
no counter there. The course's readings are still counted and keep their
rows on Statistics. The reading index still tells a reader that a low count
can show that someone visited a lesson few others read, and links to Statistics,
where the counts are.

## Amended 2026-12-30, the course implementation is archived

Amended 2026-12-30. The course reading rows leave the site renderer with the
first Guided Practice implementation, for the reasons recorded in
[ADR 0030](0030-guided-practice-has-a-separate-member-service-and-one-public-practice.md#amended-2026-12-30-the-first-course-implementation-leaves-main).
The public site's Statistics still uses the same counts contract.
