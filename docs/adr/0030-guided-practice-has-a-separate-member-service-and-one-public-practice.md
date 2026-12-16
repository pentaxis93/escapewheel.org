# 30. Guided Practice has a separate member service and one public practice

Date: 2026-12-16

## Status

Accepted, amended 2026-12-16.

Amended 2026-12-16 by
[ADR 0032](0032-cognitive-instructions-are-removed-from-published-pages.md),
which updates the public sources a course edition links to and verifies.

## Context

The Wheel's castings, songs, cognitive instructions, and order already form an
open practice. A guided course adds pacing, participation, media, and a
member's progress and writing. The design approved on December 12, 2026,
compared self-hosted course platforms and chose a small shared service because
pacing, purchase verification, journal isolation, and the counts boundary
would still need custom implementation on those platforms.

## Decision

Keep the practice and its sources on the public site. Put the invitation at
`/practice/` only when reviewed copy and the return links are ready. Keep both
checkout links closed until their two checked destinations and reviewed terms
are supplied together. Give the invitation a complete Markdown twin under
[ADR 0009](0009-agents-are-first-class-visitors-and-the-site-serves-them-at-full-depth.md).

Place enrollment, readings, progress, and writing on a distinct origin. A
private authoring tool resolves sources from a verified site publication and
packs the additional lesson material into a reviewed, immutable edition.
Use consecutive lesson numbers as permanent identities so the service's
opening rules stay independent of the station sequence and future source kinds.
The source for the service and its tests is public. Production lessons and
member data stay in protected deployment storage.

Use the serving proxy's established count of successful reading requests under
[ADR 0028](0028-the-site-s-statistics-are-drawn-from-its-own-server-s-requests-and-identify-no-visitor.md).
Course pages share the public counts contract and have zero twin counts. Keep
progress, writing, merchant and session data outside the collector.

## Consequences

The public site serves and builds independently of the course. The
[course procedure](../course.md) coordinates the separate deployment with
site publication, including verification of [Statistics rows](../course-counts.md)
before activating an edition. Existing members keep the return route through
a sale pause. Withdraw outdated purchasing routes under
[ADR 0014](0014-the-site-keeps-nothing-that-is-no-longer-true.md). Deploy steps
gate live offers, sign-in, and lesson activation.
