# 12. The site loads nothing from another host and sets no cookies

Date: 2026-11-25, 2026-12-03

## Status

Accepted

Recorded on 2026-12-03, after the fact, from the bridges design
([2026-12-02-bridges-structure-design.md](../superpowers/specs/2026-12-02-bridges-structure-design.md)),
since that change rests on it and no record states it.

## Context

The site's design of 25 November 2026
([2026-11-25-sigil-library-design.md](../superpowers/specs/2026-11-25-sigil-library-design.md)),
which the operator approved, sets the promise in these words: "The site sets
no cookies, runs no analytics, and loads nothing from another host." No
reason of theirs is recorded for it, and this record supplies none. The
colophon says it to a reader, in its own words.

The song's audio rests on the promise
([ADR 0011](0011-a-song-s-audio-is-kept-outside-the-repository-and-named-by-its-bytes.md)):
it is served from the site's own origin so that the promise holds, and
the feed's enclosure names it there.

## Decision

The site loads nothing from another host, and it sets no cookies. Every
font, script, stylesheet, image, and audio file a page uses is served from
the site's own origin.

Beside it stands the operator's decision of 3 December 2026 (03:32Z): the
site never shows a consent or privacy banner. Their reason: it should not
put off the people who come to it.

This record decides nothing about what the site, or the server that serves
it, keeps about a visitor. That belongs to the design of the site's
statistics and of its logging, and neither is yet designed. The operator
said at the same hour that logging has not been designed, and that this
does not mean nothing will ever be collected.

## Consequences

A change that would load a resource from another host, or set a cookie,
supersedes this record first.

The colophon's words "runs no analytics" are the operator's to revisit when
the site's statistics are designed. This record rules on nothing more of
them.
