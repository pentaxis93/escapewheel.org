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
| `components/` | The components' CSS, built on the tokens' custom properties alone. `89-alone.css` is the face alone: a page of one dial on true black, with one quiet line under it (the face's name, the forms' control, a Full screen key) that full-screen hides. The specimen shows it. `73-apart.css` is the faces with no station: a section under the map, with its heading, and for each face its sentence and its small face over its name. The specimen shows it |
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
CommonMark's hard breaks. The home page sets it as `<p class="lines">`,
each line in a `<span class="line">`, with `<br>` between them. The breaks
keep the lines separate without a stylesheet, and the Markdown twin keeps
the copy as written.

`components/25-lines.css` sets each span as a block. Its padding and
negative text indent let each line start at the block's left edge and a
long line turn under itself, indented by `space.6`. The component hides the
`<br>` elements. The specimen shows three lines, one long enough to turn
at a phone's width.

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

## An entry's song

An entry that has a song sets one more component, `components/42-song.css`,
which the specimen shows beside the Morphology's lists. The Song's section is
a `<section class="section song">` that stands after the Function and role:
the song's title in `<p class="song-title">`, set as the standfirst is, as the
lead; the browser's own `<audio controls>` at the measure's width and no wider,
so that nothing scrolls sideways on a phone; the credit in
`<p class="song-credit">`, set in the note's type and quiet; and the lyrics
open in a `<div class="lyrics">`, one stanza to a paragraph with its lines
kept. The specimen shows the section with the fixture's title and no audio
file. The lyrics were set in a closed `<details>`, and each of the Morphology's two
lists in a fold of its own; the decision of 2026-12-03, that nothing on the
site is folded, supersedes both.

The Morphology of an entry with a song holds two lists, the Horological
Transmutation's and the Sonic Transmutation's, open beside the list under the
Symbolic Reduction, set alike, and the specimen shows both. None of this needs a script, and it takes its color and
type from the tokens.
