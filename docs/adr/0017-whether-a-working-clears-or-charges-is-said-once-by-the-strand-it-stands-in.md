# 17. Whether a working clears or charges is said once, by the strand it stands in

Date: 2026-12-05

## Status

Superseded in part

Amended 2026-12-16 by [ADR 0035](0035-passes-follow-their-traditions-native-sequence-across-three-tracks.md). The track belongs to the station once. Three tracks across one ordered pass supersede the interleaved sets.

Amended 2026-12-26 by [ADR 0035](0035-passes-follow-their-traditions-native-sequence-across-three-tracks.md#amendment-of-2026-12-26). No station states a force. The rule that no tag states one stands.

## Context

Each pass of the Wheel is a braid of two strands, a clearing strand and a
charging strand, and `site/wheel/` places every station in one of them
under the strand's heading, as Apāna stands in "Charging, by the five
vāyus". An entry's tags also said it. On 26 November 2026 the tag's facet
was `strand`, the braid's strand. That night it was renamed `direction` and
defined as the way a face works, so that a face could be clearing in a
charging strand, and `site check` held every tagged entry to exactly one.
Nadir, Apāna's face, was tagged `direction:clearing`. The conflict never
reached the operator. Of the twelve faces then published, Nadir's was the
one whose direction differed from its strand.

## Decision

This is the operator's decision of 5 December 2026 (17:35Z): the tags lose
the direction facet. Whether a working clears or charges is said in one
place, the strand its station stands in, in `site/wheel/`, and wherever the
site shows it, it is derived from there. They chose it over keeping a
clearing or charging tag defined as the strand and kept in step with it by
hand. Their reason: a hand-typed tag beside the Wheel's structure can only
agree with it or be wrong, and it was wrong.

It supersedes the `direction` facet of
[the sigil library's design](../superpowers/specs/2026-11-25-sigil-library-design.md#an-entry),
with its rule of exactly one, and the line of
the station-faces design (`docs/superpowers/specs/2026-12-02-station-faces-design.md` at commit `fe313b54bcf9`)
that kept Unison's direction as its face's own way of working.

## Consequences

- **The facets are five:** condition, state, lineage, element, and body.
  `site check` refuses a tag under `direction` or `strand`, saying that the
  strand says it.
- **An entry's place names its strand.** Where its station's group is a
  braid of two strands, the place line at the head of its page, and in its
  twin, gives the strand's heading before the station, as the part's own
  page writes it: "Charging, by the five vāyus: Apāna". A station in a group
  of one set stands in no strand, and a face with no station has none, so
  their places name none. The render takes it from `site/wheel/` alone.
- **The tags' pages of the facet go.** `/tags/direction/` and its two pages
  are no longer rendered, so they leave the sitemap and are no longer
  served once the site is published, as anything no longer true goes
  ([ADR 0014](0014-the-site-keeps-nothing-that-is-no-longer-true.md)).
  The feed's items lose the facet's category, and search its tag.
- **Nadir's is a correction.** Its tag was a claim about the Wheel's
  structure that the Wheel contradicted, and the operator's word is given,
  so its entry takes `corrected` by
  [Correcting a published entry](../new-entry.md#correcting-a-published-entry).
  The other entries' tags agreed with their strands, and Unison's, which
  stands in no strand, claimed none; dropping the facet from them is a
  change of the site's arrangement, not a correction, and moves no
  `<updated>`.
- **The craft follows.** The craft's tagging rules, and what read the tag,
  are in private repositories and change with this decision:
  `sigil-craft/skills/archetypal-invocation/SKILL.md`,
  `sigil-craft/skills/suno-sigils/SKILL.md`, `sigil-workings/AGENTS.md`,
  and, for the working not yet published,
  `sigil-workings/workings/0-banishing-2/working.toml`. A
  working's drafts that are already published are not brought level.
- **The strands themselves do not change.** Where a face is found to work
  otherwise than its strand, that is a question of the Wheel's structure,
  for the operator, and is answered in `site/wheel/`.
