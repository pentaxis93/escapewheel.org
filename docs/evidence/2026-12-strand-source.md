# Evidence: whether a working clears or charges, said by its strand (strand-source)

## Summary

By the operator's decision of 5 December 2026 (17:35Z), recorded in
[ADR 0017](../adr/0017-whether-a-working-clears-or-charges-is-said-once-by-the-strand-it-stands-in.md),
the tags lose the direction facet. Whether a working clears or charges is
said in one place, the strand its station stands in, in `site/wheel/`, and
the site derives it from there wherever it shows it. Their reason: a
hand-typed tag beside the Wheel's structure can only agree with it or be
wrong, and it was wrong. Nadir, the face of Apāna, which stands in
"Charging, by the five vāyus", was tagged `direction:clearing`.

## What changed

- **`tools/site`.** The facets are five: condition, state, lineage,
  element, and body. `site check` no longer holds a tagged entry to one
  direction, and refuses a tag under `direction` or `strand`, saying that
  the strand its station stands in says it. `llms.txt` names five facets.
- **An entry's place.** Where a station's group is a braid of two strands,
  as every group of the Hub is, the place line at the head of the entry's
  page and in its twin gives the strand's heading before the station, in
  the form the Hub's own ledger uses. Nadir's reads "The Hub / Pass 1 ·
  The body / Charging, by the five vāyus: Apāna". The apex is a braid of
  "Clearing" and "Charging", so Salt & Void's reads "The Hub / The apex /
  Clearing: Banishing" and Panthera's "… / Charging: Strength". The
  render takes the heading from the station's set in `site/wheel/`, by
  `source::braids`, which already says which groups are braids. A station in a group of one
  set, and a face with no station, name no strand.
- **The entries.** The twelve entries' tags lose their `direction:` tag.
  Nadir's entry takes `corrected = 2026-12-05`, since its tag was the
  false claim and the operator's word is given; the others' removal is a
  change of arrangement, by ADR 0017, and moves no feed item.
- **The tags' pages.** `/tags/direction/`, `/tags/direction/clearing/` and
  `/tags/direction/charging/` are no longer rendered. The tags' index and
  its twin lose the Directions section, the sitemap their three addresses,
  the feed its `direction:` categories, and the search index its Direction
  tags. Publishing replaces the pages' whole tree, so the addresses stop
  being served when the change is published.
- **The documents.** `docs/site.md` gives the five facets and the place's
  strand, with the decision. The sigil library's design keeps its
  `direction` facet with a dated note beside each of its four statements
  of it, saying that ADR 0017 supersedes it, and the station-faces design
  the same beside its two lines on Unison's direction. The README indexes
  ADR 0017.

## In the private repositories

Named by path alone, by `AGENTS.md`.

- `sigil-craft/skills/archetypal-invocation/SKILL.md` and
  `sigil-craft/skills/suno-sigils/SKILL.md`, by a patch to that
  repository's `main`.
- `sigil-workings/workings/0-banishing-2/working.toml`, the working not
  yet published, and `sigil-workings/AGENTS.md`, brought to its `main`
  after this repository's patch merges and outside the circle's hours, so
  that the working's entry never meets a check that asks for the tag it
  dropped.

## Checks

- `bin/check` passes from the change's head.
- The site's tests cover the change: `a_workings_strand_is_said_by_its_place_alone`
  (Nadir's place in a braid, in the page and the twin, and a station in a
  group of one set with none), `a_stationed_entrys_head_and_foot_are_what_they_were`
  (Cupel's head in the chord Wheel, with its strand), and
  `a_tag_is_a_facet_and_a_value_under_the_facets_rules` (`direction:` and
  `strand:` refused with the reason).
- `bin/check`'s render of the repository's own sources was read: the
  places of Salt & Void, Panthera, and Nadir give their strands as above,
  in the pages and the twins; Unison's gives "Station not yet known" and
  no strand; `tags/` holds condition, state, lineage, element, and body
  and no `direction/`; the sitemap and `llms.txt` hold no `direction`,
  and the feed and the search index hold it only as a word of the
  entries' and the glossary's prose.
