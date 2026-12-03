# 14. The site keeps nothing that is no longer true

Date: 2026-12-02

## Status

Accepted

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
