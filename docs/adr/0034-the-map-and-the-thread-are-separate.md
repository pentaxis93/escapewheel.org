# 34. The Map and the Thread are separate, and URLs carry no numbers

Date: 2026-12-16

## Status

Accepted, amended 2026-12-23, and 2026-12-30.

Amended 2026-12-23 by
[ADR 0047](0047-a-song-may-answer-a-closed-face-as-a-working-of-its-own.md):
an entry's directory is its face's, or its own name's where it answers a
face, so the rule that an entry's slug is its face holds for entries that have
one. The dial's rule stands unchanged: its hand points at the latest published
stationed working, and a working that answers is stationed through the face it
answers.

Supersedes [ADR 0005](0005-entries-are-numbered-in-the-wheel-s-order-from-zero.md)
as to entry numbering, entry directories, and entry addresses.
Amends [ADR 0008](0008-a-station-of-the-wheel-holds-its-faces-as-a-chord.md)
as to entry naming, the dial's hand, and the removal of "Coming soon".
Amends [ADR 0013](0013-a-face-of-the-wheel-is-a-sibling-at-its-station-or-has-no-station-yet.md)
as to the address and casting-station reference of a face with no station.
Amends [ADR 0019](0019-the-home-page-is-the-operator-s-welcome-and-the-wheel-and-its-ideas-have-pages-of-their-own.md)
and [ADR 0027](0027-best-practice-navigation-in-the-header-and-footer-is-the-top-priority.md)
as to `/wheel/stations/<slug>/` and `/wheel/thread/`.

## Context

ADRs 0005, 0008, and 0013 used one integer axis (`seq` / `number`) for two
distinct things: a station's place in the Wheel's structural sequence and a
working's entry directory, URL, and place in the linear frontier. As lived
wear matured—adding chords, an unstationed face (Unison), and a nine-pass
Hub—reordering stations broke every downstream entry URL and contradicted
the chronological history of casting.

On 2026-12-16 the operator decided to separate the evolving **Map** (the
Wheel's stations) from the immutable chronological **Thread** (the cast
workings), remove all numbers from canonical URLs, govern the crafting
circle's progression by Map sequence with discernment allowed to depart,
publish a chronological Thread index at `/wheel/thread/`, and move private
`sigil-workings` folders to unnumbered station-slug directories carrying
immutable Thread numbers in `working.toml`.

## Reason

On 2026-12-16 the operator settled the four principles and nine-pass order
because the structure is the engineering's foundation. A slug holds its
address as the Map moves, while a Thread number holds the cast working's
identity. The Thread supplies a chronological view after the Map ceases
to act as a frontier. The operator kept sequence as the default because
the practice is the sequence itself, with room for discernment.

## Decision

1. **Dual integer domains.**
   - **Stations (Map coordinates, 0-indexed `№ n`, mutable).** Each station
     has a globally unique slug (`prana`, `calcination`, `viriya-bala`) and
     a derived structural coordinate `№ n` (0 upward) computed from its
     order across `site/wheel/<n>-<part>.toml`, `[[pass]]`, and
     `[[pass.station]]`. Nothing hand-types `seq`.
   - **Workings (Thread identity, 1-indexed `#k`, immutable).** Every cast
     working carries a permanent chronological integer `thread` (`#1`, `#2`,
     …) assigned when the stage first leaves `forming`, including faces with no
     station (`#10 Unison`). Once assigned, a working's Thread number never
     changes when the Map evolves.
2. **Zero numbers in canonical URLs.**
   - Entries live on disk at `entries/<face>/` and on the site at
     `/entries/<face>/`, mirroring `/faces/<face>/`.
   - Station pages live at `/wheel/stations/<slug>/`.
   - The chronological Thread index lives at `/wheel/thread/`, modeled on
     `/wheel/stations/` and linked from `/wheel/` and the footer.
   - Permanent redirects keep every entry and station address retired at the
     cutover reaching its canonical page, including its Markdown twin.
3. **Notation.** `№ <n>` attaches only to a station and `#<k>` attaches only
   to a working. In Map-ordered listings, a stationed entry is named
   `№ <n> <Station> · #<k> <Face>` and an unstationed entry `#<k> <Face>`.
   In Thread-ordered listings (`/wheel/thread/`), `#<k> <Face>` leads.
4. **Live Thread on the dial, no "Coming soon".** The dial shows map
   coverage across all stations and points its hand at the station of the
   latest published stationed working by `thread`. The single linear
   "Coming soon" frontier marker is removed.
5. **Unstationed faces.** `site/wheel/apart.toml` records `cast_at` as a
   station slug rather than a mutable number. A face with no station carries
   its `#<k>` Thread number everywhere and no station number.
6. **Sequence by default, discernment may depart (standing decision of
   2026-12-16, 10:38Z).** The crafting circle rides the Wheel in the Map's
   current sequence by default: the next casting is the station immediately
   after the station of the working last cast (highest `thread` past
   `forming`). The operator's discernment may depart from that sequence, and
   the sequence then continues from the working last cast.
   Superseded by the operator's decision of 2026-12-20, as the amendment
   below says.
7. **Private working folders.** `sigil-workings/workings/` names folders by
   unnumbered station slug (`<station-slug>`, `<station-slug>-2`, …), and
   each `working.toml` holds `station` and, from the first transition out of `forming`, immutable
   `thread`. The act making that transition sets `thread = max + 1` if absent.
   The folders migrate in one coordinated private commit.

## Consequences

- Future Map changes (inserting, splitting, or reordering stations) change
  no entry directory, no entry URL, no station URL, no working folder name,
  and no working's `#<k>` identity.
- `site check` enforces globally unique station slugs, unique positive
  `thread` integers (warning by notice on gaps so unpublished earlier
  castings never block publication), `entry.slug == entry.facts.face`, valid
  `apart.toml` `cast_at` slugs, and valid non-colliding `site/redirects.toml`
  records.
- Already-syndicated Atom items keep their original `<id>` and `<published>`
  second offsets via `site/redirects.toml`; entries first published after the cutover use
  `/entries/<face>/` as `<id>` and `thread` as their second offset.
- Entry `prev`/`next` navigation and `wheel/manifest` keep the Wheel's
  order (derived station `seq`, then casting order within a chord;
  unstationed faces last in `wheel/manifest` and off entry `prev`/`next`).
- Publication order is `(published day, thread)` descending.
- Each entry's Statistics row includes its former address so its counts
  follow it. Redirects stay outside search, the sitemap, and `llms.txt`.

## Amendment

Amended 2026-12-23, to record the operator's decision of 2026-12-20, which
supersedes point 6. The circle brings the five vāyus to their third casting
first, in the Wheel's order, and passes over a vāyu that already holds
three. A casting counts once it is past `forming` and its station is known.
With all five vāyus at three castings, theirs is the first pass whose every
station holds three, which is the ground for testing a pass cast as one
whole. The rule then names no station, since what follows has not been
decided, and the operator names the casting. As before, the operator's
discernment may choose another casting at any time.
`craft/skills/circle-opening/SKILL.md` holds the rule as the circle follows
it. The Thread keeps its place in every other point: it numbers a casting,
and it has no part in naming the next.

## Amendment of 2026-12-30: the first sequence

On December 30 the operator gave priority to keeping the completed sequence
together and making room for the next casting; they gave no separate reasons
for the individual choices. The operator chose the permanent numbering and
clearing; the two sequence-scoped walks are a design choice.

Amended 2026-12-30. The permanent Thread retains the first thirty and starts the next sequence at 31. Entry walks remain within their sequence, while the dial shows present station occupancy. See [ADR 0051](0051-the-first-sequence-keeps-its-places-while-stations-open.md).
