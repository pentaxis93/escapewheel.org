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
moon's. It defines the bands and not the watch's own computation, so near
a boundary the renderer and a watch can differ by minutes. The computed
new moon was at most 2.9 minutes from the U.S. Naval Observatory's
[published times](https://aa.usno.navy.mil/api/moon/phases/year?year=2024),
over its 136 new moons of 2020 to 2030.

Apply it after 0001. Drop it when the pin includes an upstream moon.
