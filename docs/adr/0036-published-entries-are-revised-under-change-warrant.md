# 36. Published entries are living records revised under change warrant, with one empirical guard

Date: 2026-12-16

## Status

Accepted, amended 2026-12-26.

Amended 2026-12-26 by [ADR 0035](0035-passes-follow-their-traditions-native-sequence-across-three-tracks.md#amendment-of-2026-12-26): no station has a track.

Supersedes the 17:23Z guards and per-entry operator gate of
[ADR 0014](0014-the-site-keeps-nothing-that-is-no-longer-true.md), while
retaining ADR 0014's core principle that the site keeps nothing that is no
longer true and its Atom feed `<updated>` rule.

## Context

The 17:23Z decision on December 2, 2026, in ADR 0014 let a correction
remove or reword a structural claim at the operator's word. It forbade
altering what was seen, felt, or done in a wear because the notes would
stop being a record if later readings could rewrite observations. The
December 5 amendment already let an approved design and a second reader
carry a voice re-pass, including rewording a field note while preserving
its observation.

## Decision

On December 16, 2026, the operator replaced the per-entry gate and the
observation freeze with change-warranted editing under one empirical
guard. The gate held up routine structural alignment and could leave
published claims stale when the Map moved. Git history and the private
record preserve earlier text and evidence.

1. An approved change carries its stated warrant to revise the published
   sections of an entry and `site/wheel/apart.toml` where it applies. This
   includes Function, Synthesis, Formulation, Reflections, and Field notes.
   A second reader compares each revised entry with its prior published
   text and the voice reference before merge.
2. A first-person wear observation changes only to match the raw record
   or at the operator's word. This preserves the reason of the 17:23Z
   decision: a session's new reading cannot change what was observed.
   Other field-note text follows the same change warrant as any section.
3. Function prose names the relation to the station, track, or pass.
   Page chrome carries mutable station and pass numbers.
4. Substantive changes set `corrected` in `entry.toml` for Atom
   `<updated>` and sitemap `<lastmod>`. The original `<id>` and
   `<published>` hold. Metadata enrichment and layout changes leave
   the correction date as it stands.

## Consequences

- This change carries warrant for a structural alignment pass across the entries published by the
  cutover and `apart.toml`, reviewed by a second reader.
- The separate re-pass exception mechanism of ADR 0014's 2026-12-05
  amendment is superseded by this change-warranted rule.
- `craft/voice/voice.md` updates its *Function and role* section to keep
  mutable station and pass numbers out of prose.
