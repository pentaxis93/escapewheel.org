# 51. The first sequence keeps its places while stations open

Date: 2026-12-30

## Status

Accepted.

## Context

The operator gave priority on December 30, 2026 to keeping the completed
sequence together and making room for the next casting. That day they
approved the first thirty together, their original entries and media, and
new station presentations. They gave no separate reasons for the individual
choices. The [approved design](../superpowers/specs/2026-12-30-first-sequence-archive-design.md)
records the decisions and their exact scope.

## Decision

The operator decided on December 30 to keep numbers 1–30 together, begin
again at 31, clear the former stations, retain an old face and song on the
welcome until a new working appears, and move the old insights. The priority
and absence of separate reasons are recorded above. Their December 15
navigation decision serves readers learning the Wheel by moving through it;
the December 20 Libation exclusion has no recorded reason. The details
below include choices derived by the design: historical lists and derived
occupancy, sequence-scoped chords and walks, placement by raising casting,
and selection of eligible welcome publications, including silent new ones.

The first sequence holds Thread numbers 1 through 30. The Thread keeps every
working's number; the next sequence starts at 31. Historical station lists
and the apart record remain the record of where castings were made. Once the
archive is present, stations, the dial, domain ledgers, and their counts show
current faces. The old faces and their songs remain on their entries and on
The first sequence. Each former station names its old workings in a closing
line. The two primers keep their other text and Sources.

The welcome features an eligible old face with a song until an eligible new
working appears, then features the newest eligible new working, even when it
is silent. Old cards and entries link to the archive. The existing welcome
exclusion still applies. The operator's December 15 navigation decision
continues: readers learn the Wheel's structure by moving through it.

The raising casting places an insight: those raised by the first sequence
move to the archive with their IDs and evidence; later insights stay at their
Map homes. This amends ADR 0048 for the first sequence alone. Old bookmarks
continue to open their pages but the displaced insight fragments no longer
have landing places there. Entries retain their historical places. Chords and
walks on entries stay within each sequence; answers retain their own identity.
ADRs 0014, 0021, 0036, and 0047 continue to govern truth, assets, corrections,
and answers.

## Implementation and release

The approved design derives occupancy from the permanent Thread and the full
station records, avoiding a second list to reconcile. The checked optional
`site/copy/first-sequence.md` is the release switch: its absence keeps the
ordinary Wheel, while its presence requires the complete first thirty. The
machinery can merge to `main` without the introduction, allowing unrelated
publications to continue. The introduction and approved editorial changes
arrive together in a later content patch. The seven pending wordings and the
live entries required by the plan remain publication gates.

The publisher follows the [publication procedure](../superpowers/plans/2026-12-30-first-sequence-archive-plan.md),
compares the live cutover with the immediately preceding site, and records the
before and after evidence. Before publishing #31, its editor brings the last
sentence of the archive introduction back to the liaison for approval before
it becomes stale.
