# Home page cards

Slug: home-page-cards

Home: escapewheel.org

Date: 2026-12-15

Status: Approved design. Builds on the destination metadata schema
(`2026-12-15-destination-metadata-schema-design.md`) and its decision record,
[ADR 0029](../../adr/0029-every-destination-carries-multi-resolution-metadata-in-toml.md).

## Intent

Make the home page's card rows a set of clear doors into the Escape Wheel
rather than a sparse index of short labels. Visitors arrive with different
interests (music, horology, contemplative practice, mathematics, the Wheel's
architecture), and each card on `/` gives them enough concrete substance to
recognize why a destination is worth opening before they open it. A card
invites; it does not index. The structure says where a door leads; the card
shows something worth going through it for.

This design is the destination metadata schema's first consumer. It defines
how a card projects a destination's authored descriptions, carried facts, and
computed relationships; extends `site/copy/door.md`'s row syntax to every
destination kind and to mixed-kind rows; sets display rules that hold while
the metadata is populated incrementally; and keeps the Markdown twin at
parity.

## Dependency

This change builds on the projection that destination-metadata-schema
builds. Its plan may proceed now; its build begins once that change's
projection has merged. It binds to the schema's contract, not to type or
module names. Two existing facts this consumer needs are not named in the
schema's list of carried facts and are settled with that change's builder
now: a domain's `element` and `hour` (or the existing computed
`PartFacts::aspect()`), and a strand position within its braid from which a
station's clearing or charging follows. Live dials keep the existing
kept-face lookup rather than entering the destination record.

## Non-goals

- Amending the destination metadata schema beyond the two carried facts
  above. Where the build finds another need, it raises it as a proposed
  amendment with its reason.
- Changing the opening. It shows the latest entry in Atom publication order,
  with its date, its `line`, and one-tap Play when that entry has a song; the
  next three entries with songs form the earlier row. A silent newest entry
  still opens the page (`the_door_can_lead_with_a_silent_face_and_one_earlier_song`
  stays).
- Changing what `door.md` says or which rows it curates. Under ADR 0019, as
  amended on 2026-12-07, changes to what `door.md` says go to the operator.
  The mechanics below work with today's `door.md` unchanged; curation that
  uses the new row kinds is put to the operator once the new cards are live.
- Populating `summary`, `concepts`, `images`, or `[song].style`. That
  proceeds in separate voice-held passes; every card degrades cleanly through
  the schema's fallbacks meanwhile.
- Changing search. `text_of()` and `site/search.js` behave as today. The
  existing assertion that reads card text from the serialized index
  (`tools/site/tests/render.rs`, "Strength The poised strength of a living
  body.") is rewritten to test the intended searchable content, not the old
  card formatting.
- Showing a tradition, or a display name for a glossary lineage. No card
  needs one (see Kickers).
- Changing share cards, entry pages (ADR 0018), Wheel pages, or header and
  footer navigation (ADR 0027).
- Folding or clipping card content (ADR 0016).

## Standing decisions honored

- **ADR 0019 and the 2026-12-14 home page design:** the opening, the feed
  link below it and at the foot, the earlier row, the curated rows, and "Take
  one along" keep their places. The December 7 amendment keeps what the maker
  says the operator's; the December 14 amendment lets destinations supply
  their own descriptions.
- **ADR 0004:** every face on `/` is drawn live from its code.
- **ADR 0008, as amended 2026-12-08, and ADR 0013:** a station's faces stand
  together with equal standing in casting order; a stationed working's
  number is attached to its station's name (`№ 1 Strength`); a working apart
  from the Wheel shows no number, station, domain, or strand.
- **ADR 0009:** every slot an HTML card renders is emitted into `/index.md`
  from the same projection.
- **ADR 0017:** clearing or charging comes from the strand's position in its
  braid, never from typing and never from sequence-number parity (stations
  7, 8, and 9 are all charging).
- **Voice (`craft/voice/voice.md`):** destination text keeps the voice of its
  source. The maker's permission to address the visitor applies to the
  welcome's own prose, not to a summary a card displays; a summary claims no
  effect and is not promotion. Glossary terms stay unlinked throughout the
  welcome. The assembled cards get a voice reading as well as the automated
  check, which detects only some classes of violation.

## Card anatomy

Every card in a curated row is one shared card: a title, an optional
structural locator (the kicker), an open introduction, and whatever concrete
evidence the destination offers. A working may also carry a dial and a
player.

1. **Kicker:** quiet tracked uppercase mono, locating the destination in the
   Wheel's structure.
2. **Title:** an `<h3>` holding the card's one accessible link to the
   destination. A linked dial stays a pointer target outside the keyboard
   order and the accessibility tree, as `small_linked()` does today, so each
   card offers keyboard and screen-reader users one destination link; any
   player stays independently operable.
3. **Body:** the destination's `summary`, with the schema's fallback, set open
   in body serif. A domain card adds its `theme`.
4. **Footing:** beneath a hairline rule, quiet mono evidence of what waits
   inside.

Alignment between cards, dial sizes in mixed rows, and equal heights are the
builder's, settled from the specimens: a row whose cards differ greatly in
content should not be padded into emptiness to make their feet line up.

### Display rules

- **Summary:** whole, never truncated.
- **Touchstones:** on every card that has them, working cards with songs
  included. At most three, as plain middot-separated text, never links.
  `images` lead in authored order; remaining slots fill from `concepts` in
  authored order, skipping a concept whose canonical name matches the card's
  title (ignoring case and diacritics). With neither, the line and its rule
  are omitted.
- **Station faces:** every published face, in casting order, as `<n> face(s)
  · Name, Name`. No cutoff: naming only the first few would rank siblings
  that stand equal. With no published face, the line is omitted.
- **Domain seeds:** all of them, joined by middots.
- **Absence:** a card omits every absent optional line cleanly and never
  leaves an empty rule, empty paragraph, dangling middot, or placeholder.

## Kickers

**Station cards:** `№ <seq>`, then, where the station stands in a braid, its
strand's heading as authored in `site/wheel/` ("Banishing" shows
"Clearing"; Samāna "Charging, by the five vāyus"; Epochē "Clearing, by the
Stoics' calm"). The heading is the site's established, true account of the
strand, claims no tradition, and needs no new vocabulary. A station outside a
braid shows its number alone, even where its set has a heading.

**Working cards:**

| Working | Kicker |
| --- | --- |
| Stationed in a braid | `№ <seq> <Station>`, with the breath mark |
| Stationed outside a braid | `№ <seq> <Station>` |
| Apart from the Wheel | none |

The breath mark is decorative and `aria-hidden`, so the fact it shows
(clearing or charging) is given in words too, in both editions, or the mark
is omitted. Two stations share a name (Viriya, № 13 and № 35); the number
keeps them apart.

**Domain cards:** `label` and the domain's aspect where present (`The Hub ·
Spirit`, `Quarter III · Water · Dusk`).

**Philosophy cards:** a concept page shows `<Parent title> · <pos> of
<total>`, counted among the parent's child Philosophy pages in manuscript
order, excluding the parent (*Meeting the integers* is `Magic as technique ·
2 of 6`). A top-level essay shows `Essay`, or `Essay · <k> pages` when it has
child pages. This count is of child pages and has nothing to do with glossary
`concepts`.

## Cards by kind

Text in the illustrations is illustration only, not copy to publish.

- **Working cards** (the earlier row and any curated `working` row): live
  dial; kicker; title; body `summary` (falling back to `line`); touchstones;
  then, when a song is present, its title with ` · <style>` when `style`
  exists, and `<audio controls preload="none">` at the card's foot. Interval
  shows why touchstones belong on a card with a song: its pitch pins and
  interval bars are a door for a visitor who came for mathematics or
  horology.
- **Station cards** (only stations with pages): kicker; title linking to
  `/wheel/stations/<seq>/`; body `summary` (falling back to `caption`, then
  `line`); touchstones, then the faces line.
- **Domain cards** (`quarter` and `domain` rows): kicker; title; `theme` in
  quiet italic; body `summary` (falling back to `line`), omitted where it
  would only repeat `theme`; footing the seeds, then touchstones where
  authored; a domain with no seeds shows its station and published-face
  counts instead.
- **Philosophy cards:** kicker; title linking to `/philosophy/<id>/`; body
  `summary` (falling back to `line`); touchstones.

> `● № 7 · CHARGING, BY THE FIVE VĀYUS`
> **Samāna**
> …summary…
> `Navel hearth · Jaṭharāgni`
> `3 faces · Athanor, Tincture, Tryst`

## Row directives in `site/copy/door.md`

Rows stay single lines between blank lines after the second `---` rule:
`{{cards: <row-kind> <token> [<token> …]}}`.

| Row kind | Token | Notes |
| --- | --- | --- |
| `station` | `<seq>` | Existing. Refuses a station without a page. |
| `quarter` | `<slug>` | Existing. Refuses the Hub. |
| `domain` | `<slug>` | New. Admits the Hub and the Quarters. |
| `philosophy` | `<id>` | Existing. Top-level and concept IDs. |
| `working` | `<slug>` | New. Full working cards. |
| `mix` | `<kind>:<id>` | New. Any kind above; `quarter:` still refuses the Hub. |

In a `mix` row each card keeps its own kind's anatomy, and its kicker names
its kind where the kicker does not already make it plain. Every `<audio>` on
`/`, in any row, joins `site/songs.js`'s mutual pause (today it selects only
`.latest audio, .workings audio`), and `songs.js` is emitted whenever any
card renders `<audio>`, not only when the earlier row is nonempty.

Checking and rendering recognize the same directives by the same rules (today
`door_blocks()`, `check_door_cards()`, and `door_directory()` scan
separately and do not enforce the blank lines). A directive embedded in a
paragraph, or not on its own line, is refused. Duplicates are compared by
resolved destination within a row (`mix quarter:east domain:east` is one
destination twice). A curated working may coincide with the automatic
earlier row, and the renderer does not alter the operator's selection to
avoid it. Card checks do not depend on reading Philosophy first, as today's
check does.

## Layout (`design/components/60-home.css`)

- Card rows: three columns on wide screens, one at 720 px and below; a
  two-card row uses two columns.
- Quarter cards: a 2×2 grid above 720 px, matching `/wheel/`'s quarters, one
  column below, so a summary, theme, and seeds have a readable measure.
- Working cards on phones keep today's compact layout.
- Live faces: when the number of live wells on `/` or their loading changes,
  measure by the site's existing procedure (`docs/site.md`,
  `tools/frames/measure-faces.mjs`, `phone` and `wide`).

## Markdown twin

`/index.md` emits each card's slots (kicker in words, linked title, summary
with fallback, touchstones, faces or seeds, and on working cards the song
title, style, and MP3 link), omitting absent lines cleanly.

## Validation

1. Row directives as above: placement, known kinds, at least one token,
   resolution, refusals, duplicates by resolved identity, one recognizer for
   check and render. Cases include a mixed row with a slash-bearing
   Philosophy ID and a Quarter given both ways.
2. Fixtures both empty and populated: with every optional field and
   relationship absent, no empty rule, paragraph, or separator in either
   edition; with metadata present, one destination's change updates its
   card in both editions while the opening keeps its compact `line`. Existing
   tests that assume a card's old shape (the station link followed by a
   caption, a Quarter aspect alone in `<em>`, every displayed working using
   `line`, four Quarter columns at 1280 px) are updated to the new intent,
   not deleted.
3. No nested or glossary links inside touchstones; glossary locators
   unchanged; one accessible link per card.
4. Audio: mutual pause across every player on `/`, including a curated
   player outside the earlier row and a page whose earlier row is absent;
   Play reachable at 360 px and 390 px and on tablet, in both themes;
   contrast pairs checked against `design/contrast.json`. Long strand
   headings and long touchstones are among the cases.
5. Specimens of each card kind and a mixed row in
   `design/specimen/specimen.html`, with realistic populated text.
6. **An editorial reading.** Read the rendered welcome with today's selection
   and fallback text, then a populated specimen including a mixed row. For
   each visitor interest named in the Intent, say what that visitor can
   recognize before following a link. Record in the change's account any
   invitation that still depends on population or curation, for the
   operator's curation pass.

## Outputs

1. The card renderer, the single row recognizer and its checks, the
   `songs.js` selector and emission, and `60-home.css`.
2. `design/specimen/specimen.html`, `design/README.md`, and
   `docs/site.md#the-home-page-and-its-door` updated.
3. `bin/check` clean; measurements where live wells changed; the editorial
   reading in the change's account.

No new decision record is needed while the design stays within the accepted
decisions above. If the build makes a decision outside them, it is recorded
as ADR 0001 requires.

## Amended 2026-12-16: the card's body and touchstones come from claims

[ADR 0033](../../adr/0033-a-destination-s-metadata-is-claims-indexed-by-the-wheel-s-own-lenses.md) and the
emergent destination metadata design (`docs/superpowers/specs/2026-12-16-metadata-emergence-design.md` at commit `f012467843f1`, section `#composing-a-card`)
change what a card is filled from, on the operator's decision of that day to
pay the cost of changing this contract now, to build the right long-term
emergent structure. The change lands with that design's build, and the text
above is kept.

A card's body is the destination's compact phrase followed by its lead
claim, or the compact phrase alone. Its touchstones, up to three, are the
texts of its `figures` claims and then the names of its concepts, passing
over a name that matches its title. No authored summary or list of images
fills a card, since a destination no longer holds one. The rest of the
card's anatomy stands.
