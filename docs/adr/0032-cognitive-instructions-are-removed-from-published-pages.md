# 32. Cognitive instructions are removed from published pages

Date: 2026-12-16

## Status

Accepted, amended 2026-12-16.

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

## Consequences of the publication decision

The initial change retained `instructions.md` and its dates in the
entry source. Existing addition dates kept the feed and sitemap's
published update dates steady. The checks of the instructions' text and
generated introduction went with the section. Search follows the rendered
page.

## Retirement of the former source

Amended 2026-12-16: at 13:11 UTC the operator retired the instructions
from the workings, their entry source, and the craft that made them. The face and song carry the
practice, and Git history preserves the former source. This supersedes
retention of the file and its dates. The publication decision stands.

The strict entry schema no longer accepts `instructions.md`,
`instructions_added`, or `instructions_written`. Entry intake carries
the files for the entry's remaining sections and placement. Station
lessons resolve and verify the kept face and song. Atom's item update
day and the sitemap's last modification day derive from publication
and correction dates. An earlier addition day can fall away from both.
Feed identities, publication instants, and order stay as they were.
