# 47. A song may answer a closed face, as a working of its own

Date: 2026-12-23

## Status

Accepted.

Recorded from the answering-song design
([2026-12-23-answering-song-design.md](../superpowers/specs/2026-12-23-answering-song-design.md)),
which gives each decision with what was answered around it.

## Context

Twelve published workings were made before the songs came, eleven at
stations and Unison, and the operator will cast songs for them. A song made
later is a fresh act that answers what is already there. Nothing could carry
such a working: the site required a face of every entry and found an entry's
station by its face, and the entry routine began at a sealing, which a song
alone never has.

## Decision

The operator's decisions of 23 December 2026:

- **A song for a closed face is a fresh working that answers it,** with its
  own place in the Thread, its own page, its own wear, Field notes, and
  close. The closed working's page, Field notes, and records stay as they
  are. Reason: going back to a closed working to add what it lacks would
  take up again, as unfinished, a wish that was closed and let go, and would
  rewrite a record that is true as it stands.
- **The answering song takes over the locked wish of the face it answers**
  and needs no new formulation. The operator gave no reason beyond that of
  the first decision.
- **Its wear is a pair:** for its 24 hours the operator wears the closed
  face again while living with the song, and observes both the song and the
  two together. No reason beyond that of the first decision was given.
- **A face and a song made together stay one working,** with one wish, one
  wear, and one number (16:42Z). Reason: the fifteen published workings that
  have a song are all built so. A separate working is only for a song that
  comes later. The cost taken: one working can hold more than one medium.

The liaison's, on the same day, from the Wheel's own practice, which the
operator has been told and may correct:

- **The working is named by its song's own title,** as every published song
  has one.
- **A station shows one harmonic once,** with the face and the answering
  song under it, so the song adds no harmonic to the station's count. The
  Thread lists the two workings apart, each where it was cast.
- **A working says once what medium it is in, and no tag repeats it,** as
  the track is said once
  ([ADR 0017](0017-whether-a-working-clears-or-charges-is-said-once-by-the-strand-it-stands-in.md)).
  No tag for hearing is added until a casting works there.
- **A face is answered by one song, and a song may answer a face with no
  station.** Its tags are those of the entry it answers.
- **The operator's close of its Field Notes is their word to publish,** after
  its closed wear. Reason: a working that answers has no sealing, which
  [ADR 0037](0037-a-new-entry-follows-the-sealing-and-field-notes-close.md)
  chose as that word because it already gave it, and that close is the act
  that gives it here. Nobody asked for a second.

On the site these take this shape:

- **One key says it.** An `entry.toml` holds exactly one of `face` and
  `answers`, and `answers` names the face of an entry that holds no song.
  The answering entry's station, its statement, and where it stands in every
  listing are derived from that key, and nothing else records the link.
- **A station's `faces` stays its faces.** No station and no record of
  `site/wheel/apart.toml` names a working that answers. It is in no count of
  faces, chord, casting order, Escape Wheel manifest, or page about a face's
  code, and the walk of previous and next does not pass through it.
- **It is listed wherever a working is,** under the face it answers, and in
  the feed, the sitemap, `llms.txt`, the tag pages, search, the door, and
  its share card, pictured by the face it answers.
- **The closed entry is rendered as before.** Its page, its Markdown twin,
  and its feed item are the same byte for byte with the answering entry
  published as without it, and the answering working's name links no word of
  the site's prose.
- **Its entry follows its two closes,** the wear's and the Field Notes'.

## Consequences

An entry is one of two kinds, and the site's code holds the kind as a type
with two cases, so that an entry with both or neither cannot be loaded.

The page of a closed face gives no way to the song that answers it. That is
the cost of leaving it as it is: a reader finds the song from the station,
the door, or the feed.

The operator's own copy that speaks of a working as a watch face and its song
is reworded only at their word, and the first answering entry's publication
does not wait on it.

This amends
[ADR 0008](0008-a-station-of-the-wheel-holds-its-faces-as-a-chord.md),
[ADR 0013](0013-a-face-of-the-wheel-is-a-sibling-at-its-station-or-has-no-station-yet.md),
[ADR 0018](0018-an-entry-leads-with-its-art-and-its-text-opens-with-the-lyrics.md),
[ADR 0034](0034-the-map-and-the-thread-are-separate.md), and
[ADR 0037](0037-a-new-entry-follows-the-sealing-and-field-notes-close.md).
[docs/site.md](../site.md#a-working-that-answers-a-face) is the reference, and
[docs/new-entry.md](../new-entry.md#a-working-that-answers-a-face) gives the
routine.
