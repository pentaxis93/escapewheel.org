# 8. A station of the Wheel holds its faces as a chord

Date: 2026-12-01

## Status

Accepted, amended 2026-12-02, 2026-12-08, 2026-12-16,, 2026-12-23, and 2026-12-30.

Amended 2026-12-23 by
[ADR 0047](0047-a-song-may-answer-a-closed-face-as-a-working-of-its-own.md):
a working is not always one face. A song that answers a face is a working
with its own entry and number, standing under that face at its station. A
station's `faces` stays its faces, and the chord, its mark on the dial, and
casting order are theirs alone.

Amended 2026-12-16 by [ADR 0034](0034-the-map-and-the-thread-are-separate.md). Map order is derived, each chord is ordered by Thread number, and the dial shows the latest stationed working.

Amends [ADR 0005](0005-entries-are-numbered-in-the-wheel-s-order-from-zero.md):
an entry's number is its station's, and the faces of one station share it.

Amended 2026-12-02 by
[ADR 0013](0013-a-face-of-the-wheel-is-a-sibling-at-its-station-or-has-no-station-yet.md):
the chord's first instance, No 9, was not a chord, and the
decision stands for siblings.

Amended 2026-12-08: a numbered entry is named by its station first, as
the amendment below records.

## Context

Until 1 December 2026 each place of the Wheel held one watch face, and the
site, its checks, and the Escape Wheel were built on that. A place's
number was also its face's number, its entry's number, and the first part
of the entry's address; one word, working, named both the place and what
was made there; and the dial, the map's "Coming soon", and the feed all
followed "the highest number", which was also the newest entry. On
30 November the operator had kept that shape in so many words, deciding
that the Wheel's sequence keeps one face per number.

On 1 December the operator cast a second face, Perfusion, at No 9, where
Unison already stood, and decided that this is how the Wheel is shaped. They
expect to return to other stations and add a face there, as one returns to a
textbook for a deeper understanding, and they wanted the shape represented
rightly in the Wheel's model, carried into the prayer wheel, and shown on
the site so that a reader sees the relationship (17:14Z). The design was
brainstormed with the liaison in the operator's chair, as their envoy, and
is Chords on the Wheel (`docs/superpowers/specs/2026-12-01-wheel-chords-design.md` at commit `fe313b54bcf9`),
which gives every decision below with its time.

## Decision

These are the operator's decisions of 1 December 2026, each with their
reason.

- **A station holds one or more faces, arranged in the order they were cast
  and sounding together as one chord, with no root and no rank among them
  (17:24Z).** The faces of a station are harmonics of its one archetype,
  and the order of casting is part of how the working is woven. "Chord" is
  the operator's word.
- **The structure shows that a station's faces are there together, in the
  order they were cast, and nothing more (17:20Z).** How one face stands to
  another, such as a descent of one from another, is one way of
  conceptualizing it, and the structure need not show it.
- **The words (17:54Z).** A station is one place in the Wheel's sequence,
  with its number and its archetype. A face is a watch face cast at a
  station. A working is the whole act of one face, from formulation to
  publication, and a station is no longer called a working. An entry is a
  face's page. A chord is the faces of a station that holds more than one.
  Casting is the act of making a face at a station; going back to a station
  to cast another is a return, and the face it brings a later casting. The
  reason: "face" is the site's concrete word, where "note", "harmonic", and
  "octave" each collide with a word already in use or imply a rank, and
  "return" is the operator's own image.
- **The prayer wheel carries a chord by arrangement (17:50Z).** The Escape
  Wheel's manifest follows the Wheel's order, so a station's faces stand on
  adjacent lines in casting order, and Prayer Wheel itself takes no change.
  Teaching the tool a chord is a later change of its own, after its 0.1.0
  field test, since a change to a public tool's format, on which other
  keepers' wheels depend, gets a design of its own.
- **The Five Domains dial marks a chord (18:29Z).** A station that holds
  more than one published face has a small mark beside its tick, placed
  radially so that the ticks keep their spacing, and the dial's key names
  it. The reason: the dial is the only figure of the whole Wheel, and it is
  where a reader sees at a glance where the Wheel has been returned to.

From these the design takes the form of the sources, as the liaison
answered as envoy and the design settled:

- **The station lists its faces,** first cast first, in its `faces` in
  `site/wheel/`. The chord has that one home, and a face carries nothing
  about it. The list is the record of casting order, which publication
  need not follow.
- **A face bears its station's number and no mark of its casting.** Casting
  order lives in position wherever a station's faces are set down, since a
  mark on the later faces alone would make the first the root.
  The amendment of 2026-12-08 supersedes the presentation of that number
  beside the face's name; the shared number and casting order stand.
- **The lists and the entries agree one to one.** Every face a station
  lists has an entry, and every entry's face is listed by its station. A
  face joins its station's list in the change that publishes its entry.
- **Two orders, each with its own use.** The Wheel's order, the station's
  number and then casting order, orders every listing of the Wheel and the
  Escape Wheel's manifest. Publication's order, the published day and then
  the Wheel's order, orders the feed and picks the door's face. The dial's
  hand and the map's "Coming soon" stand at the frontier, the
  highest-numbered station that holds a face, which a return does not
  move.

(On 2 December 2026 the decision's first instance, No 9, proved not to be
a chord: Unison and Perfusion do not hold the same archetype, and Unison
is not a casting of Vyāna. The decision stands for siblings, the faces of
a station that all hold its one archetype, and the test of a face's
belonging at a station is in
[ADR 0013](0013-a-face-of-the-wheel-is-a-sibling-at-its-station-or-has-no-station-yet.md).
No 9 holds Perfusion alone, and the chord waits for its first true case.)

## Consequences

The decision of 30 November 2026 that the Wheel keeps one face per number
is replaced. What stands of it: Unison keeps its page and its address, it is
linked both ways with Perfusion, and it is never named superseded.

[ADR 0005](0005-entries-are-numbered-in-the-wheel-s-order-from-zero.md)
stands, and what its number belongs to is now the station: two entries share
a number only by being faces of one station, and `site check` refuses two
stations of one number instead of two entries of one.

Wherever a station stands on the site, its faces stand together as one
unit, in casting order and at one size, and a station with one face is shown
as before. Each face keeps its own entry, prayer, package, and card, and the
entry of a face of a chord shows the chord, its own face unlinked among the
others. A feed item's instant is its face's published day and its station's
number, so no item already syndicated moves when a later casting is
published. The glossary gains Chord and Station and rewrites Working, and
the site's own words say station where they said working of a place; the
operator's own copy is reworded only at their word.

The Escape Wheel's manifest is no longer appended to at a return: a later
casting's line goes after its station's earlier faces, and the position of
every later prayer moves by one, which nothing reads but Prayer Wheel's own
log. A later change that teaches Prayer Wheel a chord must find nothing here
that makes it harder, so `site check` asks no more of the manifest's form
than Prayer Wheel 0.1.0 does.

[docs/site.md](../site.md#the-wheels-domains) is the reference for a
station's faces and the two orders, and
[docs/new-entry.md](../new-entry.md) gives the steps by which a later
casting joins its station.

## Amendment: the number stands with the station's name

On 2026-12-08 the operator decided that numbers belong to stations, and
that `№ <n>` attaches to the station wherever an entry is named by number.
Reason: the earlier layout made the number read as the watch face's number
rather than the station's. This supersedes the presentation of a number
beside a face's name alone; the earlier decision is kept above as history.

A numbered entry is named `№ <n> <Station> · <Face>`, as
`№ 1 Strength · Marrow`, whether its station holds one face or a chord.
A face with no station is named alone, as `Unison`. The tag pages,
Installation, Approaches, entry titles, full-screen pages, the door's
face label, feed titles, and `llms.txt` follow this form, in HTML and text.
Where a tag row names the station separately, its number joins that name,
and the face's link bears the face's name alone. An entry's head gives the
station its own line above the face, as
[ADR 0018](0018-an-entry-leads-with-its-art-and-its-text-opens-with-the-lyrics.md)
records. The entry's address and its place in either order do not change.

The same decision gives the station one layout wherever the Wheel's
stations stand, on a domain's page: one cell for every station, whether it
holds no face, one, or a chord. Its head holds the number where the
station is made, its name, and, in a braided pass, its strand, said once.
Under its line each face stands in casting order, the dial over the face's
own name, which is the link a keyboard meets, so that a chord is the same
cell with more faces in it and a station with one face is not shown as
anything else. Below 721 px a pass is one column, in the Wheel's order, and
each station says its strand in text. A station not yet made is marked
Coming soon on its domain's page, where it is the first place after the
frontier; the Wheel's own page no longer sets it, since that page is the
map of the five domains and holds no station
([ADR 0019](0019-the-home-page-is-the-operator-s-welcome-and-the-wheel-and-its-ideas-have-pages-of-their-own.md)).
This is the layout part of the same
design (`docs/superpowers/specs/2026-12-08-wheel-page-design.md` at commit `f012467843f1`), and the
specimen shows the cell.

## Amendment of 2026-12-30: the first sequence

On December 30 the operator gave priority to keeping the completed sequence
together and making room for the next casting; they gave no separate reasons
for the individual choices. The sequence-scoped chord is a design choice.

Amended 2026-12-30. The operator kept the first sequence together and opened the stations to the next sequence. Chords shown on entries and in feed items are now selected within the working’s sequence; historical station membership remains. See [ADR 0051](0051-the-first-sequence-keeps-its-places-while-stations-open.md).
