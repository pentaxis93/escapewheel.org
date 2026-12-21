# 42. The faces are found in Pujie's library by one search

Date: 2026-12-20

## Status

Accepted, amended 2026-12-20 and 2026-12-21.

Amended 2026-12-20 by the operator's decision of 17:05Z, recorded in
[ADR 0043](0043-the-faces-packages-are-not-published.md): the entry's Installation line no longer gives the package, which the
repository no longer keeps, and leads to the face's place on the
Installation page alone. The Consequences below say what held until then.

Amended 2026-12-21 by the operator's decision of 22:58Z: the Installation
page no longer links the library's page on the open web. Its copy still names
the library and the search that finds the faces there. The Consequences'
last sentence says what held until then.

This supersedes the per-face `library` address of the
[sigil-library design](../superpowers/specs/2026-11-25-sigil-library-design.md)
and the Library row of the
[Installation page's design](../superpowers/specs/2026-12-01-install-page-design.md),
and amends the last paragraph of
[ADR 0041](0041-pujie-may-be-named-wherever-it-helps-the-reader.md).

## Context

Every face of the Wheel reaches a watch through Pujie's public library, by
Pujie's app. Since 2026-11-25 an entry could carry `library`, the address of
its face's page there, and the entry and the Installation page linked it,
the Installation page saying "Not linked yet" of every face without one.
The entry routine ended on that step: the address was the operator's to give
once the face was listed, in a patch of its own.

On 2026-12-20 the operator listed the first face's page. The same day their
profile in Pujie's app showed all 26 of the Wheel's faces published, with a
bio naming escapewheel.org. Pujie's website has no public page for a
designer, so no one address leads to the set.

## Decision

On 2026-12-20 (11:33Z) the operator decided that no entry carries a link to
its face's page in Pujie's library. Each face's link into this repository is
its canonical link, and the only one. The Installation page tells a visitor
how to reach the faces in Pujie: in Pujie's app, a search of its library for
pentaxis93, the faces' maker there, or for a face's own name. Pujie's
documentation of its search gives designers as a group of suggestions of
their own, and a designer's profile lists everything they made public, so
the copy says that the search for pentaxis93 leads to the profile that
lists every face. From there the app's own interface governs choosing and
installing.

Their reason: one route for the whole set takes the place of a URL per face
that only the operator's hand can capture. The repository stays the single
home of each face, and the app is better placed than the site to let a
visitor choose and install. If Pujie adds designer pages later, the
question comes back to them.

## Consequences

`library` is no longer a key of `entry.toml`. `site check` refuses it as an
unknown field, so an address set in an entry is refused rather than left
unshown. The Installation page lists no Library row for a face, the entry's
Installation line gives the package alone, and neither twin says "Not linked
yet". The entry routine in `docs/new-entry.md` no longer waits on an
address, and nothing tells a session to add one.

The Installation copy and the README say that the faces are in the library
and how the search finds them, in place of the sentence that no face was
there yet. The copy keeps the link to the library's page on the open web,
which a reader without the app can still see.
