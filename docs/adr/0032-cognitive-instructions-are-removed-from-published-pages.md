# 32. Cognitive instructions are removed from published pages

Date: 2026-12-16

## Status

Accepted.

Amends [ADR 0014](0014-the-site-keeps-nothing-that-is-no-longer-true.md)
and [ADR 0018](0018-an-entry-leads-with-its-art-and-its-text-opens-with-the-lyrics.md)
as to the published instructions, and
[ADR 0030](0030-guided-practice-has-a-separate-member-service-and-one-public-practice.md)
as to the parts of a casting an edition links to and verifies.

## Decision

On December 16, 2026, the operator chose to present each working through
its face and song and to take the Cognitive instructions section off every
entry page, Markdown twin, feed item, and search record. The Method
page, agent index, and course lessons describe or link to the rendered work.

## Consequences

The entry source retains `instructions.md` and its dates. Existing addition
dates keep the feed and sitemap's published update dates steady. The page's
checks of the instructions' text and generated introduction go with the
section. Search reads the rendered page, so it follows the page's change.
