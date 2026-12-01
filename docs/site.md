# The site: drafting, preview and publishing

escapewheel.org is rendered from this repository by `tools/site`, and served
by WeForge Pages from the repository's `pages` branch. This page gives the
routes a person or a session follows. The design is
[docs/superpowers/specs/2026-11-25-sigil-library-design.md](superpowers/specs/2026-11-25-sigil-library-design.md).

## An entry

An entry is `entries/<number>-<face>/`, for a face kept under `faces/<face>/`:

- `entry.toml` holds the fixed facts:

  ```toml
  number = 1                 # its working's seq in site/wheel/
  name = "Panthera"          # the face's name, as its manifest gives it
  face = "panthera"
  published = 2026-11-30     # the day the entry goes up
  tags = ["direction:charging", "condition:bracing"]  # optional: the operator's tags
  library = "https://…"      # optional: the face's page in its public library
  ```

  A tag is a facet and a value, `facet:value`. The facets are six:
  `direction` (how the face works, `clearing` or `charging`, exactly one on
  a tagged entry),
  `condition` (what the face meets), `state` (what it cultivates), `lineage`
  (the tradition or taxonomy it is anchored in), `element` (`void`, `earth`,
  `water`, `fire` or `air`) and `body` (the body system or somatic locus). A
  value is lowercase words joined by hyphens, as `mental-noise`, and a page
  shows it as `mental noise` under its facet's label. Each tag in use has a
  page, `/tags/<facet>/<value>/`, listing its entries, and search lists a
  tag's entries first. The tags come from the operator's canonical
  vocabulary, by the routine rule and ranges of the design's
  [tags](superpowers/specs/2026-11-25-sigil-library-design.md): the operator
  is asked only about a real conflict or a special case. An entry with none
  has none.

  A word of a value that the site shows otherwise than it is written has a
  line in `site/tags.toml`, under `[shown]`: the word as written and the
  form shown, as `spare = "Spare"` or `vayus = "vāyus"`. The tag keeps the
  word as written in `entry.toml` and in its address; every page, twin, feed
  label and search result shows the form. The line is added with the first
  tag that holds the word and removed with the last: `site check` refuses a
  word no tag in use holds. A whole value whose hyphen is its own takes a
  line of its own, as `non-attachment = "non-attachment"`, so that it is not
  shown as two words.
  `library` is added once the face is published in its public library; the
  entry and [the Installation page](#the-installation-page) then link to it.

- one Markdown file for each section the entry holds, from this list, which
  is also the order on the page: `function.md`, `synthesis.md`,
  `formulation.md` (a block quote there is set as the statement of intent),
  `crafting.md`, `reflections.md`, `field-notes.md`. An entry holds only the
  sections the operator chooses to publish: a section it does not hold has
  no file, and the page leaves no gap. The Markdown is text alone: no raw
  HTML and no images.

  A section writes no link to the site's own pages: the render makes them,
  so that every entry links alike and its words stay
the draft's. In each
  section, the first use of a glossary term's form links to the term, the
  first use of a working's name, as `site/wheel/` writes it, to the
  working's place on its domain's page, and the first use of an entry's
  name to the entry. A name matches whole and as written, case and
  diacritics and all, so a draft names a working as the Wheel does
  (`Samāna`, `Prāṇa`) and a face by its name (`Athanor`). An entry links
  neither its own working nor itself, a name two workings bear links to
  neither, and a name that is also a term's form links to the term.

`entry.toml` has those fields and no other, and `site check` refuses a
field or a file outside these lists.

An entry's `number` is its working's number in the Wheel's canonical
sequence: the `seq` of the working in `site/wheel/` that names its face.
Every working carries its `seq`; the Wheel's sequence is settled here, in
`site/wheel/`, at the operator's word, and a domain's page orders a pass of
two strands by those numbers alone.
`site check` refuses a working with no `seq`, a number used twice or left
out, and an entry whose number is not its working's.

A working stands on its domain's page under its name's anchor, as
`#sunnata`. Where two workings of one page bear one name, the later carries
an `anchor`
of its own in the source: the Hub's fifth pass has a Viriya, at
`#viriya-bala`, as its second has, at `#viriya`. `site check` refuses two
anchors alike on a page.

Its prayer joins the Escape Wheel in the same change:

```sh
h=$(sha256sum faces/panthera/face/watchface.xml | cut -d' ' -f1)
cp faces/panthera/face/watchface.xml "wheel/$h.xml"
printf '%s  %s\n' "$h" "Panthera" >> wheel/manifest
```

The manifest lists the prayers in the Wheel's order, one per entry, under
the entry's name. `target/bin/site check` proves all of this.

## The Wheel's domains

The Wheel is five domains: the Hub at the center, and the Quarters East,
South, West, and North round it. Each is one file,
`site/wheel/<n>-<name>.toml`, numbered from 0 with no gap; the first is the
center. The home page's dial, its map, and each domain's page,
`/wheel/<name>/`, are drawn from these files, so filling a domain needs no
change to the renderer or the stylesheet.

- **A Quarter not yet worked out** holds its `label`, `name`, `element`,
  `hour`, and `theme`, and its anchor seeds, each a `[[seed]]` with a `name`
  and, where it has one, a `line`. A seed carries no `seq`. Its page shows
  those and the layers of `site/wheel/layers.toml`, which every Quarter
  shares, with the layers' `pending` line, and the dial shows a lozenge for
  each seed.
- **A Quarter that is reached** gains its passes as the Hub has them. A pass
  is two `[[set]]` tables under one `group`, each with a `heading`: the
  first is its clearing strand and the second its charging strand.

  ```toml
  [[set]]
  group = "Pass 1 · The breath"
  text = "The pass's own line, in Markdown."
  heading = "Clearing, by its tradition's term"
  sign = "Lineage · {}"       # optional: what a card names under a working

  [[set.working]]
  name = "A clearing"
  seq = 58
  line = "One plain line on what it holds."

  [[set]]
  group = "Pass 1 · The breath"
  heading = "Charging, by its tradition's term"

  [[set.working]]
  name = "A charging"
  seq = 59
  ```

  Exactly two sets, each headed, make a ledger. A group of any other shape
  is set as plain lists, and `site check` then holds its workings to the
  order listed, which a pass's numbers, shared between its strands by
  turns, seldom keep: a pass that lacks a heading is most often refused for
  its numbers, and otherwise set as lists. A pass's two strands share its numbers by their turns,
  and the numbers go on from the last working before the pass. A working
  gains `face` with its entry ([new-entry.md](new-entry.md)).

  The Quarter's page then shows each pass as a ledger, and drops the
  `pending` line. The map shows the pass as a row under the Quarter. The
  dial shows a tick for each of the Quarter's workings in place of its
  lozenges, and the hand reaches it once one of them is made. Its seeds stay
  on its page and the map until they are taken out of its file.
- **A telling** is `site/wheel/<n>-<name>.md`. A part may have none.

`target/bin/site check` proves these files. Three things outside them
follow a change to them, and nothing checks these:

- A working added before the Wheel's last shifts the `seq` of every working
  after it, and with it the `number`, and so the directory and address, of
  every later entry, since an entry's number is its working's.
- A domain added or taken away changes what the home copy says,
  `site/copy/home.md`, which names the five domains and the four Quarters
  in words.
- The layers' `title` in `layers.toml` states how many there are.

The design gives the forms:
[The dial](superpowers/specs/2026-11-25-sigil-library-design.md#the-dial)
and [The ledger](superpowers/specs/2026-11-25-sigil-library-design.md#the-ledger).

## The Installation page

`/install/` tells a reader how a face reaches a watch of their own: by the
public library of Pujie, whose app the faces are made in. The page names
Pujie, as the maker of that app, the keeper of the library and the signer of
the packages, and it is the one page of the site that does. It also keeps
each face's package as the record, linked where the forge serves the file's
bytes, with its SHA-256. Its design, with the operator's decisions behind
it, is
[docs/superpowers/specs/2026-12-01-install-page-design.md](superpowers/specs/2026-12-01-install-page-design.md).

The page has three parts. Its copy is `site/copy/install.md`, the
operator's to change, and holds no number and no name of a data source.
Under it the render computes two lists from the packages and the faces'
code, in `tools/site/src/package.rs`:

- **Every package:** what the listed packages require of a watch and their
  format, read from each package's manifest, and that a package holds no
  code, declares no permission, and is signed by Pujie. A line that two
  packages declare differently leaves this list and stands with each face.
- **The faces:** each entry whose face is kept, in number order, with what
  its code reads, its page in the public library or "Not linked yet", its
  package, and the package's hash.

`target/bin/site check` refuses a face the page could not state truly, and
its message names what to change:

- **A data source with no word.** What a face reads is said in a family's
  word: the clock, then heart rate, steps, battery and the rest, as
  `FAMILIES` in `package.rs` lists them. A face whose code names a source
  in no family is refused. Add the family and its word there, a word true
  of every source the family holds, and bring the design's table into line.
- **An element the page cannot vouch for.** Some elements read the watch
  with no source named: a `Gyro` reads its tilt, and a complication slot
  shows what another app supplies. `package.rs` lists the elements that
  read nothing but the clock, and those whose reading has a word. A face
  that holds an element in neither list is refused. Read what the element
  does in Android's reference for the format, then add it to the list it
  belongs in. Where the page has no word for what it reads, as with a
  complication, the page's design changes before the face is published.
- **A package that is not a face alone:** one whose manifest holds an
  element Android does not allow a Watch Face Push package, that does not
  declare `hasCode="false"`, that holds a file other than a face's XML,
  images and fonts, or whose certificates bear another name than Pujie's.
  Nothing here is fixed in the site: the package is not one the page
  describes, and the question goes to the operator.

A package's link is the settings' `raw` and its path, as
`<raw>/faces/panthera/package.apk`. `raw` is where the forge serves a file
of the canonical head as its bytes, written with no slash at its end. Nothing checks that the forge still
answers there, so after a change to the forge's addresses, or to `raw`,
fetch one package from the live page and compare its hash:

```sh
curl -s https://seed.weforge.build/raw/rad:z3qzBQqJpzAQnQ1NRfUXxUT7eXNb6/head/faces/panthera/package.apk | sha256sum
```

The page gives no steps for putting a package on a watch by hand. They are
added only once the operator has tested them on a watch that never held
the face.

## Drafting an entry

An entry is drafted as any content site's is:

1. A session writes the entry's files on a branch, from `entry/` and
   `working.toml` in the working's folder in `sigil-workings`, and opens a
   patch. Nothing the operator would withhold is drafted.
2. The patch merges, and `target/bin/site publish` runs. The operator's
   sitting, which copies the entry's face off the watch, is their word to
   publish; there is no preview, and a fix found afterward is a quick
   revision.

An entry goes up only after its working's 24-hour wear has closed, once its
face is kept and its entry is finished in its working's folder.
[new-entry.md](new-entry.md)
gives the routine step by step, from the liaison's mail to the published
page.

## The preview

```sh
(cd tools/frames && corepack pnpm install --frozen-lockfile)
sh tools/build-tool.sh site
target/bin/site preview                # or --port <n>; the default is 8460
```

It renders the working tree with the specimen (`/design/`) and any drafted
entry into `target/preview/`, and serves it on Babbie's tailnet address and
on 127.0.0.1, never on a public interface. It renders again when a page is
asked for and a source has changed. It draws no cards, so no card is
served there; for an address it does not hold it serves the rendered
`/404.html` with status 404, as the published host does. It runs only while a review is under way:
stop it with Ctrl-C when the review ends.

- **From a device on the tailnet:** open `http://<Babbie's tailnet address>:8460/`.
- **Over ssh, when the tailnet route does not answer:**
  `ssh -L 8460:127.0.0.1:8460 <Babbie>`, then open `http://127.0.0.1:8460/`.

The review pack, for a reader who cannot open the preview, is shot from the
preview's render into a folder outside the repository:

```sh
node tools/frames/pack.mjs target/preview <folder outside the repository>
```

## How soon the faces draw

The faces are the heaviest part of a page: each is drawn from its tree, its
XML, images and fonts, which the page fetches before the face appears.
`tools/frames/measure-faces.mjs` measures, for each face on a page, the time
until it is drawn, as the median of several loads with nothing cached:

```sh
node tools/frames/measure-faces.mjs https://escapewheel.org/ phone   # or wide; a third argument sets the loads
```

`phone` is a 390 px phone on a slow 4G connection with a quarter of the
host's processor; `wide` is a 1280 px window on the network as it is.
Measure the live site, or the preview's address, before and after a change
to how faces load or what they ship, on both profiles. The face module's
rules, the order the faces load in among them, are in the design's
[Drawing a face on the site](superpowers/specs/2026-11-25-sigil-library-design.md#drawing-a-face-on-the-site).

## What a face is served as

The render serves each face lighter than it is kept, drawing the same:
`faces/` is never changed, only the copy under the rendered `faces/`.
Each PNG is recompressed without loss, and served so only where it is
smaller and decodes to the same pixels. Each font the face carries keeps
the outlines of only the glyphs its texts can set: the render finds every
string each text can show, every value of each data source in its
template, shapes it with HarfBuzz's rules whole, a word at a time and a
letter at a time, and keeps those glyphs' outlines, every glyph keeping
its number and metrics; then it shapes every string again in the font as
served and stops unless each comes out the same. A text whose strings it
cannot know stops it too ([new-entry.md](new-entry.md#7-check-look-and-patch)
lists them). `tools/site/src/served.rs` holds the rules, and the face
module's test draws every served face beside its kept one, pixel for
pixel. For the home page's seven faces this serves 1.8 MB where 2.9 MB is
kept.

## Publishing

From a clean checkout of the seed's canonical `main`:

```sh
(cd tools/frames && corepack pnpm install --frozen-lockfile)
sh tools/build-tool.sh site
target/bin/site publish
```

It renders that commit, draws the cards, commits the rendering to
`pages` as `Publish main at <commit>`, pushes it, and confirms that the seed
serves it. It refuses anything else. Pages polls every five minutes.

The cards are `/card-<hash>.png`, the home card, the mark over the home
copy's first paragraph and the site's name, and
`/entries/<n>-<face>/card-<hash>.png` for every entry, its face over its name
and its sign, the working's lineage and operation, which a set of
`site/wheel/` may write as `sign`; each new entry's card follows from the
entry with no step of its own. The spec gives their design under
[The site's pages](superpowers/specs/2026-11-25-sigil-library-design.md#the-sites-pages).
`site render --out <dir>` draws the same ones, and both refuse a page whose
card does not exist.

A card's `<hash>` is the first 12 hex digits of the SHA-256 of its own
bytes, so a card that changes takes a new address while its page keeps its
own. An app that keeps a shared page's image by the image's address, as
WhatsApp does, then fetches the changed card instead of showing the old one.
The card's former address is no longer served.

**A missing address.** WeForge Pages serves the file `404.html` at the
root of `pages`, with status 404, for any address the site does not hold.
The render writes that file, so publishing needs no step for it and
`.weforge/pages.toml` no line: nothing is configured.

**The icons.** `design/favicon.ico` and `design/apple-touch-icon.png` are
the small mark as images, committed, and the render copies them to the
site's root. When `design/mark-small.svg` or the ink or ground of
`design/tokens.json` changes, draw them again and commit them:

```sh
node tools/frames/icons.mjs
```

`bin/check` fails while the images kept are not what that draws.

## Going public, once

The repository goes public as it is, at the operator's word:

1. The check before going public: every branch, tag, patch revision, comment
   and design document holds nothing of a personal face outside the Wheel's
   workings.
2. `rad id update --visibility public`, which keeps the RID and the history.
3. The operator registers the repository with WeForge (`weforge init`), at
   their word.
4. The identity gains the canonical rule for `refs/heads/pages`, and `main`
   gains `.weforge/config.toml` and `.weforge/pages.toml`.
5. The first `target/bin/site publish`.
6. The operator sets the domain's records at its registrar, and once they
   resolve, `pages.toml` declares the domain.

The deploy part of the plan,
[docs/superpowers/plans/2026-11-25-sigil-library.md](superpowers/plans/2026-11-25-sigil-library.md),
gives each step's commands.
