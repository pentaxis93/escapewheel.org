# 52. A checked song map carries time to the film maker

Date: 2026-12-31

## Status

Accepted.

Recorded from the operator's decisions and the approved
[film design](../superpowers/specs/2026-12-31-film-sigils-design.md).

## Context

Each maker works from the same wish and mark in a separate context. A film
needs the song's timing to place changes in a full-length picture, but hearing
the song would bring another maker's words and images into that context.
The entry can go live while the film is still being made.

## Decision

On 2026-12-06 the operator set the one-sigil rule: each maker works from
one root in a separate context, so one rendering does not supply another.
On 2026-12-30 the operator chose full-length films for songs; no separate
reason was recorded. That day they specified the map because a film has time
to fill as a face has a circle. On 2026-12-31 they chose to keep each new
casting's choices and reasons in a common form for a later maker, and to put
the map's description on the map itself so each part can change without
leaving a false description in another. That day they also placed the circle's
boundary at the making so the whole act takes place within it.

The approved design derives the following from those decisions. The song's
finisher writes one versioned map from the kept recording and the maker's
hearing. The map describes its own fields, distinguishes unknowns from
observed absence, and binds its measurements to the kept take. The act checks
the map against that take at dispatch, on resume, before joining sound, and
at gathering. A changed recording makes the map stale; a changed map
identifies a different film build. The maker needs a reliable clock, and a
later maker needs a description that remains current.

The film maker receives the locked wish and root needed to work its mark,
the mark, and the checked map in a fresh context. The song, its other
renditions, and notes stay outside that handoff. The maker returns the
picture and nominates a still; the act checks the scene and visible frame.
The keeper rechecks the recording, joins the master, checks the result, and
keeps the finished film and nominated still outside Git. The act alone
gathers the checked film, cover, and release package into the working and
commits the gathering. The keeper can join sound without sending the recording
to the maker.

## Consequences

The map can serve another medium, and the film can begin while the face is
still outstanding. A correction to the mark or map sends affected work back
for checking. Gathering records the identities of the map and master used.
The film's separate release package holds the installed still-upload job as
[ADR 0023](0023-a-song-goes-up-on-youtube-by-a-job-that-reads-the-live-site.md)
records; publishing a film follows separately.
