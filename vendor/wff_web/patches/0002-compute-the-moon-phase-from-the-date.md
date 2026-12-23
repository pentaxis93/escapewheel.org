# Compute the moon's phase from the date

The format gives a face three sources for the moon, computed from the
date: `MOON_PHASE_POSITION`, the whole days since the new moon, 0 to 28;
`MOON_PHASE_TYPE`, one of eight phases; and `MOON_PHASE_TYPE_STRING`,
that phase's name. The pinned renderer names none of them, so a face
reading one drew it at 0, and the gap check held it as a gap.

The patch finds the most recent true new moon by the largest terms of
Meeus's series (Astronomical Algorithms, chapter 49) and gives the three
sources by the days since it, in the bands of the
[format's reference](https://developer.android.com/reference/wear-os/wff/common/attributes/source-type).
The reference leaves exactly 27.5 days unassigned; here it is the new
moon's. Where a time zone is given, the sources are computed from the
true instant and not from the zone's wall clock.

The reference defines the values and the bands and not the watch's own
computation, so near a boundary the renderer and a watch can differ by
the minutes between their two computations.

It applies to `src/expressions.ts` and `src/expressions.test.ts` at the
commit in `../COMMIT`, after 0001. Build the bundle after applying the
patches with `git apply`. The coverage list, remade from the patched
source, names the three sources. Drop the patch when the pin includes an
upstream moon.

The unit cases rest on the U.S. Naval Observatory's tables of the moon's
phases. The dated cases are reckoned from the new moons of 2024-01-11
11:57, 2024-06-06 12:38, and 2024-07-05 22:57 and the full moons of
2024-01-25 17:54 and 2024-06-22 01:08, all UTC
([2024](https://aa.usno.navy.mil/api/moon/phases/year?year=2024)). The
computed new moon is held within three minutes of every new moon of 2024
and of those of 1977-02-18 03:37, 2020-01-24 21:42, and 2030-01-04 02:49,
and each edge between two bands is checked on both sides. Against the
observatory's 136 new moons of 2020 to 2030, the computed instant was at
most 2.9 minutes from the published one. The proof fixture
`proof/test/moon-phase/` draws the three sources at a new moon, a waxing
gibbous, and a full moon.
