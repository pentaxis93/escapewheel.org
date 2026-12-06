# Evidence: an entry leads with its art, and its text opens with the lyrics (art-first)

## Summary

By the operator's decision of 5 December 2026 (17:48Z), recorded in
[ADR 0018](../adr/0018-an-entry-leads-with-its-art-and-its-text-opens-with-the-lyrics.md),
an entry opens with the face and the song together, as the two crafted
works, and its text opens with the song's lyrics before the six sections in
their present order. Their reason: the songs are strong enough that a page
should lead with what was crafted, the watch face and the music. On one
column the whole head stands first and the art follows it, by their
decision of 18:43Z the same day. The design is
[2026-12-05-art-first-design.md](../superpowers/specs/2026-12-05-art-first-design.md),
reckoned in a brainstorm with the liaison in the chair for the operator and
approved by the liaison as their envoy at 19:12Z, after an outside review;
the plan is [2026-12-05-art-first.md](../superpowers/plans/2026-12-05-art-first.md).

## What changed

- **The page.** An entry's page holds, in its source and on one column, the
  head, the art, and the text. The art is the dial and, under it, the
  song's block: a region named Song, headed by the song's title at `#song`,
  with the browser's own audio control, named by the title, and the
  credit. The text opens with the Lyrics section at `#lyrics`, then the
  facts as one block (the chord, the face's data, the tags, the Share key)
  under a heading, Facts, that no page shows, then the six sections. The
  chord's label on an entry is no longer a heading. One layout serves
  every entry: an entry without a song has its dial alone in the art, and
  its text opens with its facts.
- **The stylesheet.** On a wide screen the art's column is held in view
  while the text scrolls, and a link to `#song` there leaves the page where
  it opens. The data and the tags take one label column. A large well in
  an entry's art keeps the room of its forms' control while the control is
  hidden, so that the song does not move when the face is drawn. On one
  column the song's block is centered under the dial, 460 px wide at most.
- **The twin and the feed** set, after the statement, the Song, then the
  Lyrics under a heading of their own, then the six sections. The twin
  keeps the facts as one list in its head. A feed item's id and dates do
  not change.
- **`site check`** refuses a `song.md` that renders no words, since a song
  without words has none.
- **The specimen** shows the art, the lyrics, and the facts in an entry's
  order. The browser tests' made-up Wheel gives its song a credit and its
  entry tags.
- **The documents.** `docs/site.md`, `design/README.md`, and
  `site/voice.md`'s description of an entry's order (by the design's exact
  text; no rule of voice changes). ADR 0018 is written, ADR 0016 is
  superseded in part, and the README indexes both.

## Reviews

- **The design** was reviewed before its approval by Gemini 4 Neon (High)
  through agy 1.5.20, read-only: fourteen findings, twelve taken whole,
  one in part, one not taken. The design's section "The outside review"
  gives each, and the liaison checked the triage against the review whole.
- **The build** was reviewed by Codex (codex-cli 0.167.0, gpt-6-astra,
  reasoning effort high, read-only) against the design and the plan: no
  blocking finding and six others.
  1. The song's own `#`, pressed on a page already scrolled where the
     art's column is held, moves the page. Measured in a browser at 1280 by
     800 px: from 1200 px down the page moves to about 746 px, and the
     song's heading stays in view at 555 px. Taken in part: the design
     gives it as a limit, since mending it would take a script, and a
     browser test holds the heading in view.
  2. The combined order was not held on one entry. Taken: one test holds
     an entry with a song, a chord, tags, and all six sections in its whole
     order, with Prayer linked once, and the search text holding none of
     the facts.
  3. Lyrics that render no words, as a reference definition alone, passed
     the check. Taken.
  4. The twin of an entry without a song was not held byte for byte.
     Taken, in a unit test.
  5. The specimen did not set its parts in an entry's order. Taken.
  6. "Catalogue" and a missing serial comma. Taken.
- **The patch** carries an accepting review of the revision merged, which
  summarizes the review and its fixes.

## Checks

- `bin/check` passes on the merged head, and at the three intermediate
  code commits formatting, lints, and every unit test pass.
- The repository's own site was rendered at the change's base and with
  its code: all twelve twins, the feed, and the search index were byte for
  byte the same, since no entry then held a song.
- The browser tests hold, on the made-up Wheel with a song and a chord:
  the audio playing from the art at 1280 and 360 px; the art's column
  whole in a 760 px window as far into the text as it is held (32 to
  711 px); a link to `#song` leaving the page not scrolled at 1280 by
  800 px; each anchor arriving with its heading in view, `#song` and
  `#lyrics` among them, with script on and off and fonts late; the song's
  heading not moving when the forms' control shows (668 px before and
  after; with the rule undone in a trial it moved from 603 to 668 px); one
  label column and nothing sideways at 1280, 390, and 360 px; and one
  column's order at 390 px.

## Delivery

- Patch `209a805f9c4b313041d39e662adec0557235119f`, merged on 2026-12-05 by
  fast-forward of `main` from `56fb194` to `80b4567`.
- Published as `pages` `0503f64a71a24d8be4dffb81dc8fad6b40908521`
  ("Publish main at 80b4567"); the live site served it about a minute
  later.

## Checked live

On https://escapewheel.org, at 1280 by 800 px and at 390 px. The entries
without a song were checked on 2026-12-05 at 21:2xZ, and the first entry
with a song on 2026-12-06 at 16:4xZ:

- **Panthera** (`/entries/1-panthera/`), an entry without a song: the head,
  the art (the dial alone, drawn), the facts, the sections, in that order
  at both widths; the text opens with the facts; the headings are the name,
  Facts, and the six; `#facts` and `#function` arrive in view; the twin's
  and the feed item's headings are the six sections in their order;
  nothing folded and nothing sideways.
- **Unison** (`/entries/9-unison/`), the face with no station: the same,
  with its note in the head.
- **Isobar** (`/entries/0-isobar/`), the first entry with a song, After the
  Squall, and the second face at station 0, which made the site's first
  chord. It was published from `main` at `ce671f7` as `pages` `ac934ea`.
  At 1280 px the art's column holds the dial and, under it, the song's
  block, and the text beside it opens with the lyrics, then the facts,
  then the sections. The facts open with the chord, Salt & Void and
  Isobar. The song plays from the art. `#song` leaves the page where it
  opens, and `#lyrics`, `#facts`, and `#function` each arrive with the
  heading in view. At 390 px the head, the art, the song, the lyrics, the
  facts, and the sections stand in that order. Nothing is folded, the
  face is drawn, and the page does not scroll sideways at either width.
  The twin's and the feed item's headings are Song, Lyrics, and then the
  five sections the entry has, in their order.
