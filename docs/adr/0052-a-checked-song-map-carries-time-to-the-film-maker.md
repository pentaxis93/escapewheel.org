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

The song's finisher writes one versioned map from the kept recording and the
maker's hearing. The map describes its own fields, distinguishes unknowns
from observed absence, and binds its measurements to the kept take. The act
checks the map against that take at handoff and when work resumes and is
gathered. A changed recording makes the map stale; a changed map identifies
a different film build. Reason: the maker needs a reliable clock, and a
later maker must be able to understand the choices without a separate
potentially stale description.

The film maker receives the locked wish and root needed to work its mark,
the mark, and the checked map in a fresh context. The song, its other
renditions, and notes stay outside that handoff. The maker returns the
picture and nominates a still; the act checks the scene and visible frame,
and the keeper joins the master and gathers the checked film and cover.
Reason: the shared mark keeps the work one sigil while separate contexts
keep one rendering from supplying another. The keeper holds the recording
and can join sound without sending it to the maker.

## Consequences

The map can serve another medium, and the film can begin while the face is
still outstanding. A correction to the mark or map sends affected work back
for checking. Gathering records the identities of the map and master used.
The film's separate release package holds the installed still-upload job as
[ADR 0023](0023-a-song-goes-up-on-youtube-by-a-job-that-reads-the-live-site.md)
records; publishing a film follows separately.
