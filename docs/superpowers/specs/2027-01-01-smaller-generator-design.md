# The site's generator, written again and smaller

Date: 2027-01-01
Slug: smaller-generator
Home: escapewheel.org
Status: Revised on 2027-01-01 after a critique by gpt-6.2-sol (build after
changes). Read at `99e9e747`.

## Intent

One person writes texts and faces and publishes them. Readers, and the agents,
feeds, and search that read for them, rely on two things: a mistake does not go
public, and an address once given holds. `tools/site` does this in 20,258 lines
of source and 23,911 lines of tests. The next agent to change it copies what it
finds, so the code should show how little the job needs.

A reader notices nothing of this change.

## Where the lines are

| Part | Lines at `99e9e747` | If only cut | Estimated | Written again |
| --- | ---: | ---: | ---: | ---: |
| Pages, twins, feeds, search, indexes (`render`, `insight_page`, `door`) | 7,583 | 6,700 | 3,700 | 5,286 |
| Sources and their rules (`source`, `check`, `destination`, `glossary`, `insight`, `study`, `library`, `redirects`) | 7,091 | 6,200 | 4,000 | 3,961 |
| The voice's check (`voice`), which goes in a later merge | 621 | 0 | 0 | 867 |
| Markdown and HTML | 790 | 740 | 560 | 796 |
| A face as served | 1,057 | 150 | 120 | 120 |
| Publishing (`publish`, `git`, `radicle`), and the addresses kept | 734 | 735 | 650 | 822 |
| The rendering's checks (`assets`, `output`, `links`) | 858 | 760 | 520 | 404 |
| Preview, song, package, dial, commands | 1,517 | 1,400 | 1,050 | 1,371 |
| **Source** | **20,251** | **16,685** | **10,600** | **13,627** |
| **Tests** | **23,891** | **17,000** | **8,000** | **3,873** |

A line is a line of a `.rs` file under `tools/site`, comments and blanks
included, and a module's own tests are counted with the tests. The middle columns
are estimates, not targets, and the last is measured. The made-up site's
rendering, kept as text in `tools/test/expected/`, adds 3,537 lines to the tests.
The voice's check is larger for now: the walk over what it reads, which stood in
`check`, stands in a file of its own that goes with it.

**Verdict: written again, in place, one part at a time.** Cutting alone leaves
the three causes of the size standing:

1. Every page is described twice, once as HTML and once as Markdown, in two
   functions far apart, and each says the order of the page for itself.
2. What the program knows about a page is found again after the page is
   written. Search text is scraped out of the HTML by rules that undo the
   HTML's own parts. The lists of twins, of the sitemap, of the statistics, and
   of `llms.txt` are each written out by hand beside the pages.
3. The sources the site always has (its door, library, stations) are optional
   throughout, mostly so that small test sites can lack them.

A new program beside the old one would have to be kept true to every change
made while entries go on landing, in two programs at once. Writing each part
again inside the present crate keeps one, and each merge is compared with the
one before it, byte for byte.

## The form

```text
site/    settings, entries, wheel, glossary, philosophy, insights, studies, library, redirects
pages/   home, wheel, domain, station, entry, philosophy, glossary, tags, library, research, rest
piece    a part of a page, written once for the browser, the twin, and search
frame    the page around it; feeds, sitemap, search, llms.txt
output   the checks of a finished rendering
publish  git, radicle, the push, the addresses kept
served   dial   preview   song   package
```

**The site is read once.** `check::Checked` already holds most of the sources;
it grows to hold the settings and the copy that the renderer and the publish
now read again. One function reads a TOML file into its type. A rule stands in
the module of the type it holds. What can truly be absent stays optional: a
draft's face, a dedication, the first sequence's archive, The First Turn's
offer, and the inquiries. The commands that need one source (`seal`, `sources`)
read that one.

**A page is a value.** Each file of `pages/` turns the site into `Page` values:
address, title, description, card, text, the terms it links, the day it changed,
and what it is listed in. The renderer writes them once all are made. Search,
the sitemap, the statistics page, the glossary's locators, and which links lead
to a twin are read off that list by plain iteration. An address that is no page
of the site's own keeps its explicit entry: an old address, a feed, a path the
host serves.

**A page says each thing once.** A `Piece` is one part of a page: its HTML, its
Markdown, and what search reads of it.

```rust
let song = piece::song(...);            // one function, both editions
let facts = piece::facts(...);          // takes its glossary links here
let sections = piece::sections(...);
html(&[art, &song, &lyrics, &statement, &sections, &facts])
twin(&[&facts, &statement, &song, &lyrics, &sections])
```

The page, the twin, the feed, and search do not say one thing in one order, and
this keeps each as it is. The pieces are made in the order in which they take
their glossary links, which is not always the order they stand in: an entry's
facts claim a term before its sections and stand after them. Each edition then
sets the pieces in its own order, and the two orders stand side by side in one
function. A figure has HTML alone, a line for readers of Markdown alone has
Markdown alone, and a navigation has nothing for search. Search takes each
piece's words as the piece is made, where now it scrapes them out of the page.
The feed links terms afresh, so it makes its own pieces with the same functions.

HTML stays in Rust, as raw strings with inline arguments and one `escape`. A
template engine was weighed. It would part the markup from the twin that says
the same, and give up the exact comparison.

## What goes, and what is held otherwise

- **The voice's check goes**, from `site check` and from `site publish`, by the
  liaison's decision of 24 December 2026. ADR 0025 is amended. The reference
  stays the craft's, read by people and agents. Its file changes later, once the
  circle now opening has closed.
- **A quotation has its source beside it.** The one sentence written into the
  program goes, and every quotation is held instead. Read as Markdown, a
  quotation is a block quote, or eight or more words in double quotation marks.
  In the pages' copy, the stations' texts, the inquiries, and an entry's
  sections it must have a source attached to it: a link or a note's mark in the
  quotation's own paragraph, a place in parentheses that follows its closing
  mark and holds a number, as `(PraU 3.5)`, or, for a block quote alone, either
  of these in the paragraph that leads into it or the one that follows. Two
  spans are the Wheel's own words and are passed over, each found where the
  reader of its source already finds it: an entry's opening statement of intent,
  and the first line of a wish. A glossary term already answers to its own
  sources. The check finds a source that is missing. Whether a link beside a
  quotation is its source, whether the source says what is quoted, and a shorter
  quotation, remain with the reading that `docs/new-entry.md` and the inquiry's
  routine already ask for.
- **A font is cut once, to one range of letters.** The render now works out
  every string a face can show, in 850 lines that read the Watch Face Format's
  expressions, shape each string, and drop the other outlines. Each font is
  instead cut to every letter of ASCII, the signs a time or a date is set with,
  and every letter the face's own files write, in both cases, with every way the
  font has of drawing them. A face that writes a letter by its number keeps its
  font whole. `skera`, of Google's Fontations, does the cutting, and the face module's test still draws each face as served beside its kept
  one, pixel for pixel. Together the faces then serve 0.7 MB of fonts, where
  they now serve 1.0 MB and keep 3.3 MB, and the heaviest font falls from 183 KB
  to 79 KB. This changes the bytes a font is served as, and the Mayor agreed to
  it on 1 January 2027, on three conditions: the faces look the same, no letter a
  text may use goes missing unnoticed, and a slow reader waits no longer than
  now. An image is recompressed and its pixels compared, as now.
- **The cards are drawn by the commit.** `site publish` draws them with the
  driver of the working folder. It will run the driver of the commit it
  exported, with the working folder's installed packages linked in beside it:
  they are installed from the lockfile, and the publish already refuses a folder
  whose tracked files differ from the commit. A test gives the folder and the
  commit different drivers.
- **Checks that stay as strict as they are:** personal data, private matter,
  licenses, what the Library may hold, what no page may show, the seals of the
  glossary, the song served before its entry, the publish from canonical `main`
  alone, and the output's links, anchors, cards, and weight.
- **The order and wording of problems is not kept**, except where a document
  quotes them. The commands, their arguments, their exit statuses, and the
  answers that `docs/new-entry.md` and the craft's tools read are kept.

## An address once given holds

An editor can rename a heading, or delete a kept line, and take away a published
address while `site check` passes. Is a guard worth its upkeep? In the last 60
publishes no page's address vanished and no feed item changed its identity, but
6 took bookmarks away for good, each time unseen:

| Published | Bookmarks lost |
|---|---|
| 14 December | 5 on the Philosophy's pages, headings of essays rewritten |
| 16 December | `#crafting` on every entry, and two glossary terms; then `#cognitive-instructions` on every entry |
| 18 December | 6 glossary terms of the watch's own machinery |
| 28 December | the glossary's `#verbless` |
| 30 December | 8 on Banishing's page, its former harmonics and sections |

So it happens about once in ten publishes. None of these should lead somewhere
again. Each named text that was cut or written anew, no heading now says what it
said, and its page still opens at the top.

**Settled: `site publish` compares with the publication it replaces.** That is
the parent of the new commit on `pages`, so nothing that reaches the seed while
a publish runs is missed. Each page address of that publication is followed
through its redirects to the page it ends on, and so is the same address in the
new rendering. Before pushing, the publish refuses where

- an address of a page, a twin, or a feed leads to nothing,
- the page an address used to end on has an `id` that the page it now ends on
  lacks, where the redirects on the way carry a bookmark along. The header and the footer are the site's frame, not its text, and are
  left out. A twin is held as an address alone: it is served as plain text,
  where a browser follows no bookmark,
- a feed item's `id` is no longer in that feed.

Following both sides covers a page that moved and a former address pointed
somewhere new, since the redirect carries a bookmark along. The refusal names
each one and the ways on: keep the address, by the station's `{#address}` line
or `site/redirects.toml`, or list it in that file as a `[[withdrawn]]` with its
`reason` and its `address`: `/wheel/x/` for a page, `/wheel/x/#y` for a
bookmark, the item's `id` for a feed's item. Cards and assets are left out:
their names are their bytes, and publishing carries assets by its own rule.

`bin/check` runs the same comparison with `rad/pages`, as the checkout last
fetched it, and names what it finds without failing, since a
branch older than the last publication lacks what came after it. So an editor is
told before the merge and a reader is safe at the publish.

It costs some 90 lines. What it leaves is an address whose meaning changes while
its name stays: a list of what each address once meant would be upkeep for every
edit.

## How nothing is lost

**To a reader.** Three trees are rendered by the program as it was and as it is,
from the same sources, and compared file by file, with the cards drawn where a
merge touches them: the site; the made-up Wheel of `tools/test/chord`, with an
open offer and inquiries; and the site with its first sequence archived, a
paused offer, and inquiries. Every merge leaves all three the same, byte for
byte, but for the fonts in the merge that changes them. Any other difference
wanted goes to the Mayor first.

**To a check.** Equal pages do not show that a check still refuses. So each part
is written again with its present tests left standing and passing, and only then
are its tests gathered, in the same patch: each refusal becomes a row in a
table, an edit to one made-up site and the problem it must draw. The patch lists
the refusals before and after, and one that goes is named with its reason. The
commands' exit statuses and answers are rows too.

These tests stay whatever else goes: the render reads the commit, a diverged
`pages` is refused, an unconfirmed push can be run again, old assets are carried
and not recorded, the Morphology shows nowhere, a twin holds every section its
page shows, a feed item does not change when another face is published, a
checkout link stands on its own page alone, a library text without a sound
record is refused, an inquiry's evidence follows no link out of its folder, and
a song not served stops the publish.

## The merges

Each leaves `main` fit to publish and passes `bin/check`. The first changes what
`site check` answers, so it waits until the circle now opening has closed, and
the others go ahead of it.

1. The voice's check goes and the quotation rule comes, with ADR 0025.
2. The commit draws its own cards.
3. An address once given holds.
4. Each font cut once, to one range of letters.
5. The pages, as pieces and page values; every list read off them; the sources,
   each rule beside its type; the output's checks; and the preview. These were
   planned as five merges and are one, since each part reads the others' types.

Tests shrink with the part they test. `docs/site.md` is brought true in each.

Until the circle now opening has closed, nothing under `craft/` changes, nor
`tools/song-map/README.md`.

## Non-goals

- A change to what a page says or how it looks.
- Another language, a framework, or a static-site generator.
- The checks of `craft/bin/check` and the watch-face tools.
