# 5. Entries are numbered in the Wheel's order from zero

Date: 2026-11-24

## Status

Superseded in part

Amended 2026-12-16 by [ADR 0034](0034-the-map-and-the-thread-are-separate.md). Thread numbers identify workings. Stable slugs name entry directories and addresses.

Recorded on 2026-12-01, after the fact, from the sigil-library design
([2026-11-25-sigil-library-design.md](../superpowers/specs/2026-11-25-sigil-library-design.md)),
the face-code design
([2026-11-24-face-code-design.md](../superpowers/specs/2026-11-24-face-code-design.md)),
and the operator's own record, which the liaison checked.

Amended 2026-12-01 by the operator's decision that a station of the Wheel
holds its faces as a chord
([ADR 0008](0008-a-station-of-the-wheel-holds-its-faces-as-a-chord.md)):
the number below belongs to the station, the place in the Wheel's sequence
that this record calls a working, and the faces of one station share it.
`site check` refuses two stations of one number, and two entries share one
only by being faces of one station.

Amended 2026-12-02 by
[ADR 0013](0013-a-face-of-the-wheel-is-a-sibling-at-its-station-or-has-no-station-yet.md):
a face may be of the Wheel with no station yet, and its
entry keeps the number of the station it was cast at.

## Context

The site gives each published working an entry, and an entry needs a
number: on its page, in its address, and in the order the site sets entries
in. The numbers could have counted entries as they were published, from
one, or followed the Wheel's own sequence of workings.

On 2026-11-24 the operator decided that entries are numbered in the Wheel's
own order, from zero. Salt & Void is No 0 and Panthera No 1, and each later
working follows in the Wheel's sequence. The operator held this as settled
by the Wheel's own architecture, in which Salt & Void is the zero point.

## Decision

Entries are numbered in the Wheel's own order, from zero. Salt & Void is
No 0, the Wheel's zero point.

(On 2 December 2026, by
[ADR 0013](0013-a-face-of-the-wheel-is-a-sibling-at-its-station-or-has-no-station-yet.md):
the entry of a face with no station keeps the number of the station it was
cast at, in its address alone, as Unison keeps `entries/9-unison/`. The
number says where the face was cast, and no page shows it as the face's
place.)

## Consequences

The Wheel's sequence is settled in the operator's own record, and
`site/wheel/` carries it: every working there has a `seq`, its number in
that sequence. An entry's `number` is the `seq` of the working that names
its face, and its directory and address are `<number>-<face>`, as
`entries/0-salt-and-void/`. `site check` refuses a working with no `seq`, a
number used twice or left out, and an entry whose number is not its
working's. The site derives no order of its own; where the sources and the
record disagree, the record is right and the sources are corrected
([docs/site.md](../site.md#an-entry)).

Since the number is the Wheel's, a working added before the last shifts
the number, and with it the directory and the address, of every later
entry.
