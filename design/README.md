# The design system

The look of escapewheel.org is a watchmaker's lab notebook: a paper ground and
graphite ink, a near-black dark theme, blued steel as the one accent, and
true black behind every dial. This directory holds that look as a small
design system that any site can use. Nothing here reads the site's files,
and `tools/tokens`, which compiles it, knows nothing of any site.
[The spec's section on the look](../docs/superpowers/specs/2026-11-25-sigil-library-design.md#the-look-a-small-design-system)
gives the reasons behind each value.

| Path | What it holds |
|---|---|
| `tokens.json` | Every token in the W3C Design Tokens format: color, type, space, the dial's geometry (the dial itself, `geometry.face-small`, the size of a small face, and `geometry.figure`, the widest of the Five Domains figure, among it), and the beat |
| `tokens.dark.json` | The colors that change when the viewer prefers dark; it overrides only tokens of `tokens.json` |
| `contrast.json` | The ink-on-ground pairs the components use, each with its WCAG 2.x minimum, and, where it holds in one theme alone, that theme's name |
| `fonts/` | The self-hosted fonts, with their licenses and hashes ([fonts/README.md](fonts/README.md)) |
| `components/` | The components' CSS, built on the tokens' custom properties alone. `89-alone.css` is the face alone: a page of one dial on true black, with one quiet line under it (the face's name, the forms' control, a Full screen key) that full-screen hides. The specimen shows it. `73-apart.css` is the faces with no station: a section under the directory of the zones, with its heading, and for each face its sentence and its small face over its name. The specimen shows it. `70-wheel.css` holds the Wheel's pages: the directory of the five zones on `/wheel/`, the Hub's row over the four Quarters, and the one cell of a station on a domain's page, whether it holds no face, one, or a chord, each face named under its dial, in one column below 721 px, with Coming soon on a station not yet made. The specimen shows the directory and the cell |
| `mark.svg` | The mark, a fifteen-tooth escape wheel drawn in `currentColor` |
| `mark-small.svg` | The mark's small drawing, a solid wheel for 32px and under: the page's head and the browser's tab. It carries the ink of both themes itself, since a tab's icon reads no stylesheet: `color.ink` from `tokens.json` and `tokens.dark.json`, copied as hex, so a change to either token is made here too |
| `favicon.ico`, `apple-touch-icon.png` | The small drawing as images, 32px and 180px, in the light theme's ink on its ground: the tab's icon for a browser that reads no SVG, and a home screen's. `node tools/frames/icons.mjs` draws them from `mark-small.svg` and `color.ink` and `color.ground` of `tokens.json`, in the pinned Chromium; they are committed, and drawn again when the small drawing or either color changes |

## Changing a token

Edit `tokens.json`, or `tokens.dark.json` for a dark color, then build the
compiler, compile, and check, from the repository's root:

```sh
sh tools/build-tool.sh tokens
target/bin/tokens css design/tokens.json --dark design/tokens.dark.json --out target/tokens.css
target/bin/tokens check design/tokens.json --dark design/tokens.dark.json --pairs design/contrast.json
```

`css` writes the base tokens under `:root` and the dark theme under
`@media (prefers-color-scheme: dark)`, and again under the class `.theme-dark`,
so that a page can take the dark theme by its class whatever the reader's
setting; without `--out` it prints the CSS.
An alias such as `{color.ink}` becomes `var(--color-ink)`, so the dark theme's
value reaches every token that aliases it. `check` exits 0 when every pair
meets its minimum and 1, naming each pair that falls short, when one does not.
A pair holds in both themes unless it names one, as `"theme": "dark"`, in
which case it is read in that theme alone, for an ink that only a page of that
theme uses; a pair that names a theme the check was not given is refused.

## Adding a component

A component is one file in `components/`. The files are read in name order
after the tokens' CSS, so the number that opens each name sets its place:
`00-base.css` comes first, with the fonts and the page's ground. A component
takes every color from the tokens' custom properties, and its type and space
from them wherever the scale has the size. A few one-off sizes, such as the
40px least height of a key in the forms' control under a coarse pointer, are
written in the component itself; a key's height otherwise follows its label's
size. The sizes that change below 720px, the type scale,
`geometry.face-small`, and `geometry.face-least`, stand in `00-base.css`, in
its block for that width; the least face is held at 64px there, since a chord of two
must stand in one row of a phone's 390px.
When a component sets a new ink on a new ground, add that pair to
`contrast.json`, so the check holds it
to its minimum.

`00-base.css` loads the fonts from `/assets/fonts/`, so a site that uses the
system serves `fonts/` at that path.

The colophon's dedication is set apart from its text by
`components/62-dedication.css`, centered and italic, with balanced line breaks;
the specimen shows it above a paragraph of text.

## A block of lines

A paragraph with a backslash at the end of each line but the last uses
CommonMark's hard breaks. The five domains essay under Philosophy sets it as `<p class="lines">`,
each line in a `<span class="line">`, with `<br>` between them. The breaks
keep the lines separate without a stylesheet, and the Markdown twin keeps
the copy as written.

`components/25-lines.css` sets each span as a block. Its padding and
negative text indent let each line start at the block's left edge and a
long line turn under itself, indented by `space.6`. The component hides the
`<br>` elements. The specimen shows three lines, one long enough to turn
at a phone's width.

## Welcome cards

`components/60-home.css` sets the welcome’s card rows in three columns,
with two for a pair or the Quarters. At 720 px and below, the cards sit
in one column, and a working’s dial sits beside its text with the player
beneath. Each card’s heading is its destination link. A live dial also
takes a pointer to the working. The native player has its own controls.

The preview specimen shows each destination kind and a mixed row.
The examples show a long station locator, a complete list of siblings,
a domain’s seeds, a Philosophy page’s place in its series, and a working
with a dial, touchstones, and a sample song label. Each example uses the
same components as the welcome. The site reference explains the row
syntax and the evidence the cards draw from each destination.
[The home page and its door](../docs/site.md#the-home-page-and-its-door)

## An entry's head

The entry's components are shown in `specimen/specimen.html`, which only
`site preview` serves. The head sets the working's statement, a block quote
with the class `statement`, between two fine rules in the Formulation's
manner, standing after the standfirst and before the day published. It takes
its color and type from the tokens and needs no script.

The head once had a companion, Provenance, a closed `<details>` that held
four of an entry's sections. It was the operator's decision of 2026-12-02,
and the decision of 2026-12-03, that nothing on the site is folded
([ADR 0016](../docs/adr/0016-an-entry-proceeds-from-what-can-be-checked-to-what-was-observed-and-nothing-on-the-site-is-folded.md)),
supersedes it: the disclosure is removed, and the specimen shows no
`<details>` element.

## An entry's art, its lyrics, and its facts

An entry leads with its art
([ADR 0018](../docs/adr/0018-an-entry-leads-with-its-art-and-its-text-opens-with-the-lyrics.md)).
The art's container, `.entry-face`, holds the dial in its large well and,
where the entry has a song, the song's block under it, and nothing else.
`components/42-song.css` sets the block, a `<section class="song">`: the
song's title as its heading, `<h2 class="song-title">`, set as the standfirst
is, with the quiet `#` after it in the label's own type; the browser's own
`<audio controls>`, as wide as the block; and the credit in
`<p class="song-credit">`, in the note's type and quiet. The block is as wide
as the art's column, `--entry-art`, and no wider, and stands centered under
the dial where the entry is one column, so that nothing scrolls sideways on
a phone. On a wide screen the column is held in view while the text
scrolls, and there the heading's scroll margin is the window's height, so
that a link to the song leaves the page where it opens.
`components/30-well.css` keeps the room of the forms' control in an entry's
art while the control is hidden, so that the song does not move when the
face is drawn.

The entry's text opens with the Lyrics section, a `<section class="section">`
as the six are, whose verse stands open in a `<div class="lyrics">`, one
stanza to a paragraph with its lines kept. After it stand the facts,
`<section class="facts">`, which `components/40-entry.css` sets as one grid
under a fine rule: the chord, the face's data list, the tags, and the Share
key. The data list and the tags are two lists and take the grid's one label
column, so that their values begin at one edge; the colophon's and the
Installation page's data lists are not in such a grid and stand as they
did. The facts open with a heading, `<h2 class="facts-label">`, which names
the block for a reader who moves by headings and is set out of sight, as a
strand's words are. Where an entry has no lyrics the facts open the text,
with no rule.

The operator's decision of 2026-12-06, recorded in
[ADR 0018](../docs/adr/0018-an-entry-leads-with-its-art-and-its-text-opens-with-the-lyrics.md),
supersedes the placement and scrolling behavior above: the left column
holds the head, face, song, lyrics, statement, facts, and date, and the right
holds the standfirst and prose. Reason: to keep the focus on the song and
to keep the sides as near in balance as is natural. The lyrics' heading
is hidden, and both columns scroll normally.

The operator's decision of 2026-12-07 at 00:00Z supersedes the facts'
separate rule and hidden heading, and the paired rules around the statement
under the art. Reason: the left column now reads well, and its lower half
should use the format the page already has, instead of devices of its own.
The statement, chord, metadata, and date use `.section` hairlines. The
first three have anchored `h2.label` headings: Statement of intent, Chord,
and Metadata. The statement remains in capitals without its own borders;
the Formulation's quotations retain theirs. Metadata holds a `<div
class="facts">` grid for the data, tags, and unchanged Share key, with the
lists' shared label column. Optional blocks bring no empty divider or
heading. The earlier rules above are kept as history.

The [December 12 amendment to ADR 0018](../docs/adr/0018-an-entry-leads-with-its-art-and-its-text-opens-with-the-lyrics.md)
places Cognitive instructions in the left column after any song and
lyrics, before the Statement of intent, at both widths. The ruled
heading links to `#cognitive-instructions`. The introduction and any
quiet Written line stand above the quotation. Without a set the
whole section drops out.

The specimen keeps the statement in Entry head. Its art example shows
the fixture's title without audio, the lyrics, the instructions, and
the facts. The statement and Formulation keep the dial's capitals.
The instructions in `blockquote.instructions` keep the body's serif,
case, and paragraph spacing so the two kinds of quotation read
differently even on a phone.

The song was one section after Function and role, with its lyrics in a
closed `<details>` and each of the Morphology's two lists in a fold of
its own. The decision of 2026-12-03, that nothing on the site is folded, superseded the folds, and the decision of 2026-12-05
the section's place.

The Morphology of an entry with a song holds two lists, the Horological
Transmutation's and the Sonic Transmutation's, open beside the list under the
Symbolic Reduction, set alike, and the specimen shows both. None of this needs a script, and it takes its color and
type from the tokens.
