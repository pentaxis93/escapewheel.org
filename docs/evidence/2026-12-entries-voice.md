# Evidence: the published first castings passed again against the voice (entries-voice)

## Summary

The change passes each of the twelve published first castings again
against [the voice reference](../../site/voice.md), with
[its companion](../../site/voice-passages.md) as the model at the length
of a section, and records the decisions the pass rests on. Every sentence
that the audit of 4 December 2026 found failing in the entries is cut,
recast, or fixed, or, in one case the design names, kept and reworded;
every place it found near the line is judged; and each
Morphology is read again against its face's code.

The design is
[2026-12-05-entries-voice-design.md](../superpowers/specs/2026-12-05-entries-voice-design.md),
from a brainstorm the operator sat in, and the plan is
[2026-12-05-entries-voice.md](../superpowers/plans/2026-12-05-entries-voice.md).
The audit's numbered list is the comment of 2026-12-04 (23:09Z) on the
closed bead of bridges-voice's audit, in this repository's scope of the
city's store.

## The design's review and approval

- **The outside review of the design.** Gemini 4 Neon, through agy,
  read-only, on 5 December 2026: fourteen findings, thirteen taken whole
  and one in part. The design's section "The outside review" holds the
  triage.
- **The operator's approval.** Given on 5 December 2026 (17:41Z), with the
  five things the review brought out.

## The patches

Each part is one patch to `main`, reviewed by a model of another family
before it merged, published by `target/bin/site publish` from the merged
commit, and checked live. The reviewer of the entries alternated, from
Salt & Void on, between Gemini 4 Neon at high effort, through agy, and
GPT-6 Astra at high effort, through codex exec, both read-only and told
not to open `sigil-workings`; the records were read by Gemini. Each
entry's reviewer read the entry as `main` held it beside the entry as
the patch left it, and the records' reviewer read each amendment against
the decision it records, by the briefs the design's "How it is proven"
gives. On every
patch, `bin/check` on the final tree ended `bin/check: everything
passes`.

| Part | Merged | Reviewer | Findings | Taken | Live |
|---|---|---|---|---|---|
| The records | `be7faa4` | Gemini | 13 | 13 | `/voice.md` is the repository's file |
| Salt & Void | `3cf962b` | Gemini | 5 | 3 | 2026-12-05 |
| Panthera | `c033919` | GPT | 3 | 2 | 2026-12-05 |
| Datum Zero | `56fb194` | Gemini | 10 | 5 | 2026-12-05 |
| Tide Basin | `bc5af52` | GPT | 7 | 4 | 2026-12-05 |
| Meniscus | `e2a3984` | Gemini | 10 | 6, and 1 in part | 2026-12-05 |
| Nadir | `8664824` | GPT | 3 | 2 | 2026-12-05 |
| Cupel | `afe3d57` | Gemini | 7 | 5 | 2026-12-05 |
| Athanor | `0909d40` | GPT | 3 | 3 | 2026-12-05 |
| Thermal | `dd2af98` | Gemini | 6 | 3 | 2026-12-05 |
| Perfusion | `e296d8b` | GPT | 8 | 3 | 2026-12-05 |
| Diaphane | `aa355e4` | Gemini | 9 | 8 | 2026-12-06 |
| Unison | `c1b61a5` | GPT | 3 | 2 | 2026-12-06 |

A finding not taken is one of three kinds, and each patch's description
gives which: a sentence the audit did not list and that does not plainly
fail a clause, since the audit's list bounds the pass; a mending that
would supply what the published text lacks, such as an occasion or a
first-person marker; or an inventory of what the patch added, which asks
for no change. The reviewer of Perfusion also asked that the commit's
session trailer be dropped; the hand kept it, as the attribution every
commit of the change carries, and names the question to the operator.

**Live**, for each entry: every line of every section the entry holds
stands in its Markdown twin; a section the pass removed has no heading
there; a run of the removed words is in neither the twin, the page, nor
the feed; the feed's item keeps its `<id>` and `<published>`, and its
`<updated>` is the corrected day in the table; the sitemap dates the
entry by that day; and `/voice.md` is the repository's file. The column
gives the corrected day each entry took: the day it went live, in UTC.

## What became of the audit's list

The audit lists one hundred failing sentences in the entries and fifteen
places near the line.

| Entry | Cut | Recast | Kept and reworded | Fixed | Near the line |
|---|---|---|---|---|---|
| Salt & Void (1 to 9) | 6 | 3 | | | |
| Panthera (10 to 15) | 2 | 4 | | | 1 mended, 2 kept |
| Datum Zero (16 to 27) | 6 | 6 | | | |
| Tide Basin (28 to 39) | 6 | 4 | 1 | 1 | |
| Meniscus (40 to 58) | 12 | 7 | | | |
| Nadir (59 to 64) | 2 | 4 | | | 2 kept |
| Cupel (65 to 71) | 2 | 5 | | | 1 mended |
| Athanor (72 to 79) | 5 | 3 | | | 1 mended, 1 kept |
| Thermal (80 to 87) | 5 | 3 | | | 1 mended, 1 kept |
| Perfusion (88 to 93) | 3 | 3 | | | 2 kept |
| Unison (94 to 96) | 3 | 0 | | | 1 kept |
| Diaphane (97 to 100) | 0 | 4 | | | 1 mended, 1 kept |
| **All** | **52** | **46** | **1** | **1** | **5 mended, 10 kept** |

Two sentences planned as cuts were recast, since what they held is the
working's own: Salt & Void's item 2, recast with item 3, and Tide
Basin's item 28. Tide Basin's item 37 is the
design's one exception: its paragraph is kept and reworded as what
appeared to the observer, and still lacks an occasion. Item 38 is the
spelling of a name.

Three entries hold a section fewer: Salt & Void and Athanor hold no Field
notes, and Tide Basin holds no Reflections, as the design foresaw; the
others keep every section.

## What the hand found beyond the list

The design lets the hand mend a sentence that plainly fails a clause and
that the audit missed, and each patch names what it mended so. Most of
these sentences were brought out by a recast beside them, or by the
outside reviewer. Salt & Void, Datum Zero, Tide Basin, Athanor,
Diaphane, and Unison hold none.

- **Panthera:** the two sentences of the synthesis that called vitality
  and economy mechanisms are reworded, since the sentences beside them
  now say what the working names; the first marks its reading of Zos as
  the working's.
- **Meniscus:** the synthesis's two sentences that called its parts
  mechanics now say what it names first and second, recorded under items
  42 to 44; the synthesis's sentence on Calcination, which took the
  earlier working's effect as done, is recast; the last sentence of the
  Field notes' second paragraph, a cause put generally, is cut.
- **Nadir:** the Function's second paragraph ended on another working's
  act, and now ends on topology.
- **Cupel:** of the two sentences after the recast of item 67, which the
  recast left unanchored, the first is told as the Wheel's reading and
  the second as what Separation names.
- **Thermal:** the first sentence of the Field notes' first paragraph,
  which the cut of items 84 and 85 left announcing a resolution it no
  longer gave, is cut with them.
- **Perfusion:** the synthesis's first sentence is marked as the Wheel's
  reading; a trailing doctrine put generally is cut from the Field notes'
  first paragraph.

## Facts of form

Each Morphology was read against its face's code before its entry was
passed, and each fact the code contradicted was brought to it. Colors
baked into an image were read from the image's pixels. Cupel's and
Thermal's Morphologies held in every fact, and Unison's in every fact but
one word of its motion; the others changed in one to five places, and
Perfusion's, Thermal's, and Unison's Reflections changed besides. The weightiest:

- **Meniscus.** The plate is opaque across the whole dial, so the
  iridescent layer the text described beneath the basin never shows; the
  basin is a flat recess of the plate's slate. Whether the face should
  change is the operator's.
- **Tide Basin, Athanor, and Nadir.** Color stops the text gave stand
  nowhere in the images: the slate disc's dark end, the three chambers'
  gradients, and the sluice's terracotta. Each is given as the image shows
  it.
- **Perfusion.** A Reflection's claim that every animated element of the
  earlier faces travels along a single unreturning vector is cut, since
  several turn, breathe, or reverse in place; the Minute Orbital is a
  lens-shaped shuttle, and the beads are larger and brighter along each
  outward flank, fullest midway, and smaller and dimmer along each
  returning flank.
- **Thermal and Unison.** Thermal's ground is a smooth gradient, and both
  entries' Reflections now say so or no longer call it flat.

**Tide Basin's citation** was read in the book itself by the hand:
chapter 18, "Out of Body," printed pp. 162 to 168, holds the exercise as
the note gives it, with p. 167 for the diffusion of vision and p. 168
for the phase of adoration. The phrase "diffused and scattered" stands on
printed p. 217, in chapter 22, set against attention expanded to the
entire field of vision. The note gave p. 280 and called the passage a
warning; both are corrected, and the phrase is quoted word for word. The
outside reviewer could not hold this check, and it rests on the hand
until the operator's proofread.

## The glossary and the reference's examples

- **Taken out,** since a cut removed their one use on the site: Psychic
  censor (Datum Zero), a term of the site's own with no reading; and,
  each with its reading, Cap height (Meniscus), Fourier transform
  (Cupel), Cloisonné (Athanor), and Amplitude modulation (Unison).
- **Changed:** in Kinetic Watch-Mounted Launch, the sentence on Datum
  Zero loses the words of its cut Reflections.
- **The voice reference's examples:** the failing examples under Field
  notes clauses A (Salt & Void), C (Perfusion), and D (Athanor) keep their
  places and say that they were mended in this re-pass; clause 11's
  made-up example names Cupel's Field notes; and the glossary's passing
  example names Madhya, whose definition holds the same quoted words, in
  place of Psychic censor.

No other definition that names an entry was made untrue: each was read
against its entry as the patch left it.

## Limits

- The pass is the hand's judgment, read by one outside reviewer per
  patch; the operator's proofread of the whole site is the last reading.
- A failing sentence that both the audit and the hand missed stays until
  a later reading. Each patch's description names the sentences that
  the reviewer raised outside the list and the hand left as they were.
- A cut removes what was published; a feed reader, a search engine, or an
  archive may keep the earlier text.
