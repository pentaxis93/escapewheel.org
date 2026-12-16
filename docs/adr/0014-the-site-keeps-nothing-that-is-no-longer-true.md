# 14. The site keeps nothing that is no longer true

Date: 2026-12-02

## Status

Accepted, amended 2026-12-05, 2026-12-09, 2026-12-12, and 2026-12-16.

Amended 2026-12-16 by [ADR 0036](0036-published-entries-are-revised-under-change-warrant.md). Change-warranted editing and the empirical guard supersede the 17:23Z limit and the separate voice re-pass exception.

Amended 2026-12-05: the operator decided (17:12Z, and 17:41Z on the
design) that a published entry may change in a second way beside the
correction below: a re-pass of voice, which reads the entry against
the voice reference, which the craft keeps privately, and brings it
within it. The
limit of 2 December has two guards, one on what may change and one on
whose word changes it. A re-pass relaxes the first for the voice alone.
In place of the operator's word naming each text, it sets a design the
operator approved and a second reader. It keeps the limit's reason, that
no later session rewrites what was observed whenever the reading of it
shifts.

- It may reword a sentence of any section so that the sentence keeps the
  reference, and remove a sentence that the reference refuses, a sentence
  of the Field notes among them. In the Field notes it rewords only where
  the observation reported stays the same.
- It adds nothing of a wear. An addition to a published note is no part
  of a re-pass: it is the rare case, by the operator's guidance of the
  same day, and it enters only at their word naming the text.
- It runs only under a design the operator approved, which names the
  entries it covers and gives its reason. A later session cannot call on
  an earlier design again, or for other entries. The operator does not
  name each sentence.
- Before it lands, each entry is read by a reader other than the session
  that passed it, the published text beside the new, for anything added
  and for any observation changed.
- It sets `corrected`, as a correction does, and the rest of the
  correction's routine holds.

The operator took the hand's recommendation. Its reason: a re-pass runs
only under a design the operator approved, so no session rewrites an
entry on its own judgment, and a record that the history contradicts
would mislead the next session. Chosen over treating each entry as a
correction, which would have the operator read every entry before it
lands, and over changing no record.
[The routine](../new-entry.md#passing-a-published-entry-again-against-the-voice)
gives the steps.

Amended 2026-12-09 by
[ADR 0025](0025-the-craft-is-kept-in-this-repository-and-a-commit-is-checked-by-the-rules-it-holds.md):
the voice reference that a re-pass reads is kept in this repository, at
`craft/voice/voice.md`.

Amended 2026-12-12 under the
[design for cognitive instructions](../superpowers/specs/2026-12-12-cognitive-instructions-design.md).
The operator decided that each casting, earlier ones included, takes its
own instructions and that a finished working stands. To give an earlier
casting this part without attributing it to the original wear, a dated
addition is permitted. This supersedes the restriction to corrections
and passes for voice. The limits on both still hold.

The liaison chose to add only the missing `instructions.md` and its
dates, leaving all earlier parts intact. A set already given is recovered
verbatim. The writing day tells the reader when the words were made.
The addition day tells the feed and sitemap when they became available.
The two can differ. The entry keeps its publication and correction dates.

Amended 2026-12-16 by
[ADR 0032](0032-cognitive-instructions-are-removed-from-published-pages.md),
which supersedes the part of this decision that publishes the instructions.

## Context

When the operator saw on 2 December 2026 that Unison and Perfusion are not
one chord, and that Unison is not a casting of Vyāna
([ADR 0013](0013-a-face-of-the-wheel-is-a-sibling-at-its-station-or-has-no-station-yet.md)),
published texts said otherwise. Unison's entry read it as Vyāna's, and
its tags came from Vyāna's circulation; the entries of Perfusion and
Diaphane set Unison at Vyāna; the glossary joined Unison's statement to the
five vāyus; and the site showed No 9 as a chord. A first proposal, approved
at 16:31Z, left Unison's sections as written under a dated note. The
design is
[A station's siblings, and a face with no station yet](../superpowers/specs/2026-12-02-station-faces-design.md),
which gives every decision below with its time and the corrected texts.

## Decision

These are the operator's decisions of 2 December 2026.

- **The site keeps no note or line that is no longer true, even one that
  was true when it was written (16:34Z).** Their reason: it confuses, and
  it serves no purpose to propagate something that was never correct. It
  replaced the part of their decision of 16:31Z that left Unison's
  sections as written.
- **The rule has a limit (17:23Z).** A correction removes or rewords a
  claim about the Wheel's structure: a station, a place, a relation between
  faces. It never alters what was seen, felt, or done in a wear. And a
  correction is made only at the operator's word. The operator took the
  hand's recommendation, whose reason was that without the limit a later
  session could rewrite what was observed whenever the reading of it
  shifts, and the notes would stop being a record.
- **The feed's rule follows from it.** A reader's feed program that keeps
  the old text goes on propagating it, so an item follows its own entry,
  and nothing else moves it. Its id and its `<published>` never change; its
  content is its entry's sections as they stand; and its `<updated>` is its
  published instant until the entry is corrected, and from then the instant
  of the day of the correction, so that a feed reader shows the item as
  changed. Nothing published after an item moves it.

## Consequences

An entry gains `corrected`, the day its text or tags were last corrected,
which no page shows: the feed reads it for an item's `<updated>`, and the
sitemap for the entry's last change. Two items may bear one instant, as
two faces of one number corrected on one day do, and the instant's form is
not changed to part them, since any other form would move the instants
already syndicated. A change of arrangement, as Bridges into the site's new
order of an entry's sections, is not a correction and moves no `<updated>`.

[Chords on the Wheel](../superpowers/specs/2026-12-01-wheel-chords-design.md)'s
rule that an item, once syndicated, does not change is replaced.

`site check` cannot tell whether a text is true, so the rule is kept by the
people and sessions who correct an entry, by the routine in
[docs/new-entry.md](../new-entry.md#correcting-a-published-entry), which
also holds the rule among what holds for every entry.

The rule is the site's: it governs what a reader of escapewheel.org reads.
This repository's records of decisions are not the site. They keep an
earlier decision beside the later one that replaces it, by the rule in
`AGENTS.md`, so the history of a decision can be read; this record and
[ADR 0013](0013-a-face-of-the-wheel-is-a-sibling-at-its-station-or-has-no-station-yet.md)
leave ADRs 0005 and 0008 whole and add the later decision beside them.
