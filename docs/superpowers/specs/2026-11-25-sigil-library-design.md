# sigil-library: escapewheel.org, a horological grimoire

Slug: sigil-library
Home: escapewheel.org (`rad:z3qzBQqJpzAQnQ1NRfUXxUT7eXNb6`), a Radicle
repository.

## Purpose

escapewheel.org is a horological grimoire: the Wheel's sigil library, and
the notes of its workings. "A horological grimoire" is the operator's phrase
and the site's short description wherever one is declared: `site.toml`'s
`description` gives it to the home page's description, the feed's subtitle,
and the line that opens `llms.txt`; the frame sets it beside the site's
name, and the cards print it. It is
a static site on WeForge Pages, built from this repository, with a look of
its own made as a small design system that lives in the repository. Each
working of the Wheel has an entry, and each entry draws the working's face
live in the browser from the Watch Face Format (WFF) code the repository
keeps. The same repository keeps the Escape Wheel, the operator's own prayer
wheel, whose prayers are those faces' code.

The site is the sigil library: each working and its face are kept here once
published, and there is no second archive.

## What these documents hold

The repository's documents and the site record the Wheel's topology: its
domains (the Hub and the four Quarters), their passes, the workings and their
order, and what each face holds, which is its form, its code, and its prayer.
They record nothing of the practice's ceremony, which is the operator's own
and is written down nowhere here. The site shows the sigils, their symbology,
and the power of their forms.

Two further rules bind every public text. No working's statement of intent
appears outside its own entry. And only the Wheel's workings are here: a
personal face outside the Wheel never enters the repository or the site.

## Terms

- **The operator** owns the Wheel, its faces and the site.
- **The liaison** is the session that speaks for the operator in WeForge's
  city, and drafts for them.
- **The Wheel** is the operator's sequence of workings. Each working holds
  one archetype and takes the form of a watch face. (The operator's
  decisions of 2026-12-01, in
  Chords on the Wheel (`docs/superpowers/specs/2026-12-01-wheel-chords-design.md` at commit `fe313b54bcf9`), supersede this:
  the Wheel is a sequence of stations, and a station holds one archetype
  and one or more faces, arranged in the order they were cast and sounding
  together as one chord, with no root and no rank among them. Their reason:
  a station's faces are harmonics of its one archetype, and the order of
  casting is part of how the working is woven. By the same day's decision
  on the words, a working is the whole act of one face, and a place of the
  Wheel is a station, so that one thing has one name.)
- **A domain** is one of the Wheel's five divisions: the Hub, at the
  center, and Quarters I to IV round it, which are East, South, West, and
  North, travelled clockwise. The Wheel is a mandala of these five, by the
  operator's decision of 28 November 2026, and "arc" and "Pantheon" name
  nothing in it. In the source and the program a
  domain is a **part**, as `site/wheel/<n>-<part>`: the first part is the
  center, and the parts after it stand round it.
- **An anchor seed** is a figure or form that stands in a Quarter before its
  passes are worked out. A seed is not a working, and carries no number.
- **An entry** is one working's page on the site, numbered in the Wheel's
  order from #0. (By the operator's decisions of 2026-12-01 on the chord
  and on the words, in
  Chords on the Wheel (`docs/superpowers/specs/2026-12-01-wheel-chords-design.md` at commit `fe313b54bcf9`), an entry is one
  face's page, and its number is its station's, so two faces of one
  station share it. This supersedes the rule above where a station holds
  more than one face.)
- **A kept face** is a face in the form face-code sets
  ([docs/face-code.md](../../face-code.md)): `faces/<face>/package.apk`,
  `face/`, `manifest.toml`, and `evidence/`.
- **The Escape Wheel** is the operator's wheel in Prayer Wheel's format
  (`rad:z3V6mdzcLjXgLXF8PJ9e7HXZFkLJw`, its README's section "What a wheel
  is"), kept in this repository.
- **Babbie** is the city's build host, on the operator's tailnet.
- **Pages** is WeForge Pages, which serves a repository's canonical `pages`
  branch as a static site (weforge-commons ADRs 0009 and 0010, and the Pages
  guide on weforge.build).

## The principles the design rests on

- **A working's identity is its code.** The face's WFF XML is what is kept,
  what the site draws, and what is turned in the Escape Wheel. The code is
  the native face, so no still image stands in for one anywhere on the
  site. A face must be drawn well on every surface and need not be drawn
  identically across them: where the code is the same, small differences in
  drawing do not matter.
- **Entries are numbered in the Wheel's order from zero.** Salt & Void is
  #0, the zero point of the Wheel's own architecture, and Panthera is #1.
- **An entry is published on the operator's word.** Nothing goes up by
  default or by program: the operator's sitting for an entry's face is
  their word to publish it (see [Drafting an entry](#drafting-an-entry)). A kept face's code may be public in the repository
  before its entry is published; the site serves a face's tree only once it
  has an entry.
- **The site does not explain itself.** It begins with the concepts the
  Wheel rests on, builds up to the Wheel's architecture, and then breaks it
  down: each domain opens to its workings, and each working to its entry. A
  reader is led through the concepts to the architecture, not told how the
  site works.
- **The site teaches the method, and does not advertise it,** so that others
  can forge workings of their own. The method is a first-class page: it is
  in the sitemap, in every page's footer beside the domains, among the
  glossary's locators, and linked wherever the copy names it. It is not in
  the top navigation, and no page calls the reader to it.
- **The register is erudite and exact.** The site is written for
  practitioners and scholars. It uses the exact term, glossed and linked,
  and never breaks a precise idea into careful plain words, which would talk
  down to the reader the site is for. Its English is American, with the
  serial comma, as the operator decided on 27 November 2026: British
  spelling had entered the design in its review before publication, without
  their word.
- **Names are the traditions' own terms, glossed and linked.** A Quarter's
  seed bears its tradition's name for it, as Upekkhā and Sarasvatī do, and
  the Hub's strands are headed by their traditions' terms. One thing has one name: what a working is set into is
  the vessel, the Hub's own term and alchemy's, in the copy, the lines, the
  glossary, and the entries alike.
- **Transliteration is the scholarly one,** with its marks (iddhipāda,
  suññatā, taḥliya), wherever the site's fonts can set them, and never in an
  original script. The Latin subsets compose a macron, a dot below, a tilde,
  and an acute from their combining marks; a word that needs any other mark
  keeps its plain form (`design/fonts/README.md`). Chinese stays in pinyin
  without tone marks, as its scholarship writes it.
- **Each domain is shown as far as it is elaborated.** Nothing developed is
  trimmed, a domain's page grows as the domain does, and the site states no count
  of workings or of entries, anywhere: not a total, and not a tag's.
- **The look comes from the Wheel's own design language:** horological
  geometry, the escape wheel turning steady tension into separate pulses,
  the Glance Test (a face reads at a glance as ordinary horological design),
  and the lab-notes framing.
- **The look is a small design system in the repository, which is its source
  of truth.** It depends on no outside design tool. A good design system
  makes every interface built on it better, so the tokens and their compiler
  stay separable from the site.
- **The Escape Wheel is public, in this repository.** Its prayers are
  published workings. Prayer Wheel's README advises keeping a wheel private;
  that advice is for a private practitioner's wheel and does not bind this
  one.
- **A face the operator made in Pujie's app is the operator's own** and
  clear to publish. Pujie is named on one page of the site, the Installation
  page, in plain words and as fact: whose app built and signed the packages,
  and whose public library holds the faces. The operator decided so on
  2026-12-01, since that library is the one route by which a stranger gets a
  face today, and the page is of no use without the name. Pujie is named
  nowhere else on the site, and nowhere with a logo or mark, since Pujie's
  terms reserve its trademarks. Where another page links Pujie's library,
  as an entry does, the address shows where the link leads.
  - Amended by the operator's decision of 2026-12-19 (14:30Z): the colophon
    names the app too, as Pujie Watch Faces linked to <https://pujie.io>,
    where it speaks of the face-building skill and its style atlas. The
    reason, theirs: a reader should meet the real name of the app the faces
    and the atlas are made for, and be able to go to it. The name stands on
    those two pages alone, and no logo or mark of Pujie stands anywhere.
    [ADR 0040](../../adr/0040-pujie-is-named-on-the-installation-page-and-the-colophon-and-its-marks-nowhere.md)
    records it.
  - Superseded by the operator's decision of 2026-12-19 (14:58Z): the site
    may name Pujie, or Pujie Watch Faces, in plain text wherever it helps
    the reader, and no clause on a logo or mark is kept. The limit to two
    pages in the amendment above was the record's, not the operator's.
    The reason, theirs: the rule that Pujie is named nowhere else was wider
    than its one stated reason, Pujie's reserved trademarks, and a reader
    should meet the real name of the app the faces and the atlas are made
    for wherever it bears on what they are reading.
    [ADR 0041](../../adr/0041-pujie-may-be-named-wherever-it-helps-the-reader.md)
    records it.
- **Two acts are the operator's own.** One is registering the repository
  with WeForge, which commits them publicly. The other is setting the
  domain's DNS records at its registrar.

## Repository layout

```text
README.md                    what escapewheel.org is, the layout, the commands
.gitattributes               * -text: no tool rewrites the bytes of a face or a prayer
.weforge/                    config.toml and pages.toml, once the repository is public
faces/<face>/                a kept face: package.apk, face/, manifest.toml, evidence/
wheel/                       the Escape Wheel, a wheel in Prayer Wheel's format
  manifest                   one line per prayer: hash, two spaces, the face's name
  <sha256>.xml               each prayer: the bytes of its face's watchface.xml
  .gitattributes             * -text, as Prayer Wheel's README asks, at the wheel's top
  docs/README.md             what this wheel is (Prayer Wheel ignores directories)
entries/<n>-<face>/          one directory per published entry, as entries/0-salt-and-void/
  entry.toml                 the fixed facts
  <section>.md               one file per section the entry holds
design/                      the design system, apart from the site
  tokens.json                design tokens in the W3C Design Tokens format
  tokens.dark.json           the colors of the dark theme
  contrast.json              the ink-on-ground pairs the contrast check reads
  components/*.css           the components, built on the tokens alone
  fonts/                     the self-hosted fonts and their licenses
  mark.svg, mark-small.svg   the site's mark, and its small drawing
  favicon.ico, apple-touch-icon.png   the small drawing as images, 32 and 180 px
  specimen/                  the specimen page's template
site/                        the site's settings, template, copy, and face module
  site.toml                  the origin, the repository's address and where its files' bytes are served, the description
  templates/page.html        the one page template
  copy/                      the home page's door and copy, the method's, the colophon's, and the Installation page's
  tags.toml                  the words of the tags shown otherwise than written
  wheel/<n>-<part>.toml      a part of the architecture: its name, station, theme, seeds, and workings
  wheel/<n>-<part>.md        that part's telling, where it has one
  wheel/layers.toml          the layers every Quarter is worked out in
  glossary.toml              the technical glossary
  face.js                    the module that draws a face
tools/tokens/                Rust: tokens.json to CSS; knows nothing of the site
tools/site/                  Rust: check, render, preview, publish
tools/frames/                the pinned Chromium's drivers: cards, the review pack, the tests
proof/, vendor/wff_web/      face-code's proof page, and the pinned renderer the site uses
docs/site.md                 the routes: an entry, the preview, publishing, going public
```

The layout carries these rules:

- **On `main`, an entry's directory exists only once the entry is
  published.** An entry is drafted on a branch and a patch, and merges once
  the operator's sitting has given their word (see
  [Drafting an entry](#drafting-an-entry)).
- **The site serves a face's tree only when that face has an entry.**
  `package.apk` and `evidence/` are never copied to the site; an entry and
  the Installation page link a face's package where the forge serves its
  bytes from the repository.
  (Since 2026-12-20 the repository keeps no package and nothing links one;
  [ADR 0043](../../adr/0043-the-faces-packages-are-not-published.md).)
- **A prayer's file is its face's `watchface.xml`, byte for byte,** named by
  its SHA-256 with the extension `.xml`, as Prayer Wheel's `add` names a
  copy. The manifest lists the prayers in the Wheel's order, and each
  prayer's name is the face's name, as `Salt & Void`.
- **`design/` and `tools/tokens/` depend on nothing in `site/`.**
- **`site/wheel/` is the one home of the Wheel's topology.** The site
  renders its domains from it, the home page's figure included, and the
  colophon links to it in the repository. Filling a domain with a pass or a
  working is a change there, and none to the renderer or the stylesheet;
  [docs/site.md](../../site.md#the-wheels-domains) says what else follows
  such a change.
- **A part's `.toml`** holds `label` (as `The Hub` or `Quarter I`), `name`,
  and `theme`, each one plain line; it may hold `element` and `hour`, plain
  lines that are its station (as `Air` and `Dawn`); its anchor seeds in
  `[[seed]]` tables, in order, each a `name` and, where it has one, a `line`
  (one plain line); and its workings in `[[set]]` tables, in order. A seed
  holds no `seq`. A part's `.md` is its telling, and a part may have none,
  as a Quarter not yet worked out has none. A set
  may hold `group` (a heading over it and the sets after it, until the next
  group), `text` (Markdown, set after the group's heading), `heading` (its
  own), `sign` (what a card names under a working's name, its lineage and
  operation, with `{}` for the working's name, as `Solve · {}`; see [The
  social preview](#the-sites-pages)), and its `[[set.working]]` tables. A
  working holds `name` and `seq`, and may hold `line` (one plain line),
  `face`, and `anchor` (its anchor
  on the domain's page, in place of its name's, where two workings of one page
  bear one name: the Hub's fifth pass has a Viriya, at `#viriya-bala`, as
  its second has, at `#viriya`). How much a part tells is
  the copy's choice, not the schema's: a working may simply have no line.
- **A working's `seq` is its number in the Wheel's canonical sequence,**
  from 0. The sequence is settled in the operator's own record, and these
  sources carry it: the site follows the numbers and derives no order of
  its own, and where the two disagree the record is right and the sources
  are corrected. The numbers run through the parts in their order, and
  through each part's groups in theirs. A group's workings are numbered in
  the order listed, except in a pass of two strands, which share the
  pass's numbers between them. An entry's `number` is its working's `seq`.
- **A working names its face, by the face's directory name,** whether or not
  the face's code is kept. The working shows that face and links to its
  entry only once the entry is published; until then it shows its name and
  line alone. (Superseded on 2026-12-01 by
  Chords on the Wheel (`docs/superpowers/specs/2026-12-01-wheel-chords-design.md` at commit `fe313b54bcf9`), which follows
  from the operator's decisions of that day that a station holds its faces
  as a chord: a station lists its faces in `faces`, first cast first, and a
  face joins the list in the change that publishes its entry. `site check`
  holds the lists and the entries one to one, so that a name with no entry,
  or a name misspelled, stops the check instead of showing nothing in
  silence.)
- **A pass of two strands** is a group of exactly two sets, each under its
  own `heading`. Its first set is its clearing strand and its second its
  charging strand, and the page marks them so (see
  [The ledger](#the-ledger)). The sources carry that as their order, and
  the workings' `seq` carry the pass's sequence: a pass may open on either
  strand and close on either, and either strand may be the longer.
- **`site/wheel/layers.toml`** holds the layers every Quarter is worked out
  in, from gross to subtle, which are the same in all the Quarters and so
  are written once: `title` (the heading over them), `text` (Markdown, set
  under the heading), `pending` (one plain line, shown while a Quarter has
  no pass), and the `[[layer]]` tables, each a `name` and a `line`. Every
  part round the center shows them on its page. A Wheel with no such file
  shows none.
- **The glossary** holds `[[term]]` tables, each with `name`, `forms` (the
  exact forms that link to it), and `definition` (Markdown). A term's anchor
  is its name in lowercase, with each run of other characters a hyphen. An
  anchor drops a transliteration's marks, so `Suññatā` stands at `#sunnata`,
  and the glossary orders a marked letter as its plain one. Since
  glossary-pass, [docs/site.md](../../site.md#the-glossary) governs the
  glossary.
- **The repository root's `.gitattributes` holds `* -text`.** Git then never
  rewrites line endings in a face's XML or a prayer, since such a change
  would change its hash and so its identity.

## The look: a small design system

The idea is a watchmaker's lab notebook. The page is still and exact, as a
dial is. Only the faces move, and the site's own small motions advance in
beats, as an escape wheel releases a spring's tension one tooth at a time.
`design/README.md` says how a token or a component is changed.

### Tokens

`design/tokens.json` uses the W3C Design Tokens Community Group format, a
standard format, not a tool's. Its groups:

- **Color.** There are two complete themes, chosen by the viewer's setting.
  The dark theme's colors are in `design/tokens.dark.json`, which overrides
  only tokens of `tokens.json`.
  - Light: a warm paper ground (`#F4F1EA`), graphite ink (`#1C1D1F`) and a
    fine hairline gray.
  - Dark: a near-black ground (`#0E0F11`) with paper-tinted ink.
  - One accent, in both: heat-blued steel, the color of a watch's blued
    hands and screws (`#2C4F86` light, `#7FA3D9` dark). It marks links and
    active states only.
  - The dial well is true black (`#000000`) in both themes, as the watch's
    screen is. A face's own colors never enter the site's palette, so the
    system fits every face.
- **Type.** Two open-license (SIL OFL) families, self-hosted as subset WOFF2
  files, each from its pinned upstream release with its hash and license
  recorded beside it, so the site never loads a font from elsewhere:
  - Source Serif 4 for the journal's text;
  - IBM Plex Mono for data, numbers, dates, and labels.

  Labels are set in small tracked capitals, as dial printing is, and figures
  are tabular.
- **Space.** A 4 px base on a modular scale, and one text measure of 66
  characters.
- **Geometry.** The dial's own numbers: 60 minute divisions with every fifth
  heavier, and 12 hour stations. The rule, the dial well, and the mark are
  drawn from them.
- **Tempo.** The beat. A movement at 21,600 vibrations an hour makes 6 beats
  a second, so one beat is 167 ms. The site's few transitions step at the
  beat (CSS `steps()`) instead of easing, and reduced motion removes them.

`tools/tokens` compiles the files to CSS custom properties: the base tokens
under `:root`, and the dark theme under `@media (prefers-color-scheme: dark)`.
The ink-on-ground pairs the contrast check reads are declared in
`design/contrast.json`, so `tools/tokens` stays generic.

### Components

`design/components/` holds these, each built on the tokens alone:

- **the page frame:** the mark and "escapewheel.org · a horological grimoire",
  the navigation, and the footer, whose last line reads "Notes from the
  escapement" beside the feed's sign, an inline drawing in the footer's ink.
  On 2026-12-14 the operator withdrew the request to keep the line
  ([ADR 0027](../../adr/0027-best-practice-navigation-in-the-header-and-footer-is-the-top-priority.md)).
  Below 720 px the name stands beside the mark with "a horological grimoire"
  on a line of its own under it, and the navigation takes the next row. The
  link past the head, which a keyboard meets first, shows at the page's top
  edge when it has the focus, above the mark and clear of it;
- **the minute-track rule:** a fine-tick divider;
- **the dial well:** a black round dial with a thin bezel ring, the face's
  canvas inside, a minute track round a large well, and beneath it the
  control of the face's two forms, Active and Ambient, whose keys are 28 px
  tall, and 40 px under a coarse pointer (Superseded on 1 December 2026 by
  the operator's decision that the home page's face is clearly larger than
  then, and smaller than on its own entry page, and that the whole site
  reads larger, since at 100% zoom it looked small, the header and the links
  most of all; the sizes are those of
  bridges-structure (`docs/superpowers/specs/2026-12-02-bridges-structure-design.md` at commit `f012467843f1`, section `#the-look`). A
  key is now 2.5 times its label tall, and 40 px at least under a coarse
  pointer);
- **the entry head:** the working's place in the Wheel, the number in mono
  (`№ 0`), the name in serif, the working's line, and the day published
  small;
- **the section:** a mono label over serif text, the label a heading with a
  quiet link to itself, and a block quote set as a statement;
- **the data list:** the hash and the code's links, in mono. A label that
  leads to a page, as an entry's Installation does, is marked as lightly
  as a term. The Installation page sets one list for every package and
  one for each face, under the face's number and name;
- **the two marks:** a breath's mark, a small bead, open for a clearing and
  closed for a charging, which is the Braid's alone; and an anchor seed's
  mark, a lozenge, which is no breath's. One mark has one meaning;
- **the opening's figure:** the three ideas the Wheel rests on and what
  comes of them, with one rule beside them and the breath's two marks on
  either side of it;
- **the dial:** the Wheel's domains as one figure, with a key to its marks;
- **the map row:** a domain's label, station, name, and theme, with what it
  holds named: its anchor seeds, each under its lozenge, and the small live
  faces of its published entries, each under its group where the domain has
  groups, a pass of two strands as a ledger, and the first place after the
  last face marked as coming soon;
- **the working list:** a part's workings in order, each a name and its
  line, with a small live face where its entry is published;
- **the ledger:** a pass of two strands in two columns, a row to each turn,
  each working under its breath's mark;
- **the seeds and the layers:** a Quarter's anchor seeds, each under its
  lozenge with its line, and the layers it is worked out in, counted;
- **the glossary's terms and the term link:** a term in running text is
  marked lightly, so a passage full of terms still reads as text.

### The mark

The mark is a fifteen-tooth club-tooth escape wheel, drawn in SVG. It is the
site's sign, and the focal point of the home card, the social preview of
the pages that are not an entry's ([The social preview](#the-sites-pages)). A
small solid drawing of it serves at 32 px and under: the page's head and the
browser's tab.

The small drawing is also kept as two images, in the light theme's ink on its
ground: `design/favicon.ico`, 32 px, for a browser that reads no SVG icon,
and `design/apple-touch-icon.png`, 180 px, for a home screen. They are design
assets, committed: `tools/frames/icons.mjs` draws them from
`design/mark-small.svg` and the tokens' two colors in the pinned Chromium,
and `bin/check` draws them again and compares them byte for byte, so the
images kept are always the small mark's. `site render` copies them to
`/favicon.ico` and `/apple-touch-icon.png`, and every page's head names the
`.ico`, the SVG, and the home screen's icon.

### The specimen

`design/specimen/` renders every token and every component, in both themes,
at phone and desktop widths. Its dial wells show Salt & Void and Panthera
side by side, each drawn live from its kept code, so the system is judged
against its outlier and against a plainer face at once: Salt & Void keeps a
visible central seal and six radial glyphs, while the workings after it read
as ordinary horological design. Panthera is drawn with the neutral sample
data its manifest names, and labeled "drawn for the design check, not yet
compared", since its drawing has not been compared with the watch.
`site preview` serves the specimen, and `site render` leaves it out of what
is published.

## The site's pages

The site is one path, read in order: the concepts, the Wheel's architecture,
each domain, each working's entry, and at the end, the method.

- **`/`:** the home page. Under its title stands the door (see
  [The door](#the-door)): one plain sentence on what the Wheel is, beside
  the newest entry's face, and where a reader goes next. The opening follows.
  (Superseded by the operator's door text of 3 December 2026, 14:26Z:
  three paragraphs and three routes. Behind it stands the wish of 13:44Z
  for more of a copywriter's cadence on the first page, provided the
  anthropological tone holds; the later design
  gives the text.)
  Its first line is the operator's: "Three ancient
  ideas. One escape wheel." (The same decision supersedes this first
  line's place: it now opens the door, and the text beneath opens on the
  three ideas.) It opens with the three concepts the Wheel rests
  on (Chora, Zoe, and the Braid), the Wheel that comes of them, and the
  Wheel's order: a mandala of five domains, the Hub at the center and the
  four Quarters round it. The three and the Wheel stand as one figure (see
  [The opening](#the-opening)). Its last paragraph says that the map shows
  the whole architecture while only part of it is elaborated and few faces
  exist, that more are on their way, and that the feed, linked there, is the
  way to follow it; it names no cadence and asks for no address. Then, under
  a heading that counts the domains from the sources, as "The five domains",
  the dial (see [The dial](#the-dial)), and under it the map: the Hub and
  the four Quarters in order, each row linked to its domain's page by its
  label and name, with its station, its theme, and what it holds. A domain
  in groups, as the Hub in its passes, sets each group as a row of its own,
  its name linked to the group on the domain's page. A pass of two strands
  is set as a ledger, as its page sets it (see [The ledger](#the-ledger)):
  its strands' headings, each under its breath's mark, and, once it has a
  face, every working of it in the sequence, so that every face stands under
  its pass and the reader sees two traditions braided in one pass. A made
  working shows its face, its name, and its entry's number and name; one not
  made yet, its name alone, quiet, leading to its place on the domain's
  page. A pass with no face yet keeps its row, its name over its strands'
  headings, since the map shows the whole architecture. A group of one list
  with a face sets its faces on a grid, each over its entry's number and
  name. A domain in one list names the workings whose faces are not shown,
  and its faces follow. A domain's anchor seeds are named under it, each
  under its lozenge, each leading to its place on the domain's page. A
  domain with no published entry still has its row and its link. Where the
  faces that exist end, the first place after the last of them, the next
  working of an open pass or else the next group or domain, says "Coming
  soon", once, so that a reader sees at a glance that the Wheel is still
  unfolding. The page's twin says in a line where the Wheel stands, and
  lists a domain's seeds and its groups, each group with its entries under
  it, an open pass each working with its strand, and the same mark.
- **`/wheel/<part>/`:** one page for each domain: `/wheel/hub/`, and
  `/wheel/east/`, `/wheel/south/`, `/wheel/west/`, and `/wheel/north/`. Its
  head gives its label and station, its name, and its theme. Then its
  telling, where it has one; its anchor seeds, each under its lozenge, with
  its line where it has one; for a domain round the center, the layers it is
  worked out in, under their heading and text, counted from gross to subtle,
  with the line that says its passes are still to be worked out while it has
  none; and its workings, grouped as the domain groups them, as the Hub's
  passes: a group's workings in their listed order, and a pass of two
  strands as a ledger, in its own sequence (see
  [The ledger](#the-ledger)). A working shows its name, and its line where
  it has one. A working with a published entry also shows its face, drawn
  live, its number, and its entry's name; the face and the name both lead to
  the entry. Each group, each working, and each seed has an anchor of its
  own. The foot row names the domain before and after by its label; the
  last domain's leads on to the method.
- **`/method/`:** the method on one page: the rule every working keeps, and
  the two operations that make the sigil, symbolic reduction and horological
  transmutation.
- **`/glossary/`:** the technical glossary, which is the entries'
  vocabulary: each term, in alphabetical order, with its definition and its
  locators, each under an anchor of its own. The locators are the pages the
  term occurs on, set small with no label. Wherever possible a definition
  links to an authoritative page of a real, living lineage. Such a link
  leads to a page that names the term, or to a page on the person's own
  work, and that page is a lineage's own or a recognized scholarly
  reference; where no such page is found the term has no link.
- **`/entries/<n>-<face>/`:** an entry (see [An entry](#an-entry)). Its head
  links up to its domain, its group, and its working's place there.
- **`/tags/<facet>/<value>/`**, **`/tags/<facet>/`**, and **`/tags/`:** a
  page for each tag in use, as `/tags/condition/rumination/`, with its
  facet's name over its value and its entries in the Wheel's order, each as
  a working stands on its part's page, with its face, its working's name and
  line, and its own name; a page for each facet in use, as
  `/tags/condition/`, which says in a line what the facet is and sets its
  values in one flowing list, which wraps as a long facet needs; and the
  tags' index, which sets each facet in use under its name, in the facets'
  order, with the same line and list. No page counts a tag's entries. A
  closed facet's values stand in the facet's own order, and any other's in
  alphabetical order. A tag's page leads up to its facet's,
  and a facet's to the index. With no tag on any entry there is none of
  these pages, and nothing links to them.
- **`/search/`:** search across the site, in the reader's browser (see
  [Search](#search)).
- **`/colophon/`:** how a face is kept as its code and drawn by wff_web at
  its pinned commit; the Escape Wheel and how its prayers are named by hash;
  that the Wheel borrows from traditions it does not belong to, with the
  craft's rule that a working's statement keeps to its tradition's own terms
  and that a crossing into another's scheme is named where it is made;
  the site's one notice that the faces are not medical devices;
  the type and its licenses; the repository's address, a link to
  `site/wheel/` there, the Wheel's topology in the source, and a link to
  the Installation page.
- **`/install/`:** the Installation page: how a face reaches a watch of
  one's own, by the public library, and each face's package as its record,
  with what every package declares, what each face's code reads, and each
  package's hash. Its design is
  [2026-12-01-install-page-design.md](2026-12-01-install-page-design.md).
- **`/feed.xml`:** an Atom feed of the entries, titled with the site's name
  and subtitled with its description, the newest first, each with
  its sections in full, since even a fragment may be of use and the feed
  links back to the site. An entry's categories are its domain and its tags, each tag as written
  (`condition:rumination`) under a label to read (`Condition: rumination`), which gives the value as the site shows it. Each entry's `<updated>`, and the feed's own, come
  from `published`, never from the time of the build. (On 2026-12-01
  Chords on the Wheel (`docs/superpowers/specs/2026-12-01-wheel-chords-design.md` at commit `fe313b54bcf9`) set "the newest
  first" by publication's order: the published day, then the station's
  number, then casting order. It supersedes the order by number, which was
  the same while the newest entry always had the highest number; once the
  operator decided that a station holds its faces as a chord, a later
  casting at an earlier station is newer than a higher number. An item's
  instant is its own day and its station's number, so no item already
  syndicated moves.)
  (On 2 December 2026
  A station's siblings, and a face with no station yet (`docs/superpowers/specs/2026-12-02-station-faces-design.md` at commit `fe313b54bcf9`) set publication's order as the published day, then the
  number, then the Wheel's order, where a face with no station takes the
  number it was cast at and comes after the faces that have one. By the
  operator's decision of that day that the site keeps nothing that is no
  longer true, an item follows its own entry: its `<published>` never
  moves, and its `<updated>` moves to the day its entry is corrected.)
  (On 3 December 2026 the design of that day and [ADR
  0016](../../adr/0016-an-entry-proceeds-from-what-can-be-checked-to-what-was-observed-and-nothing-on-the-site-is-folded.md)
  read the feed's rule so, beside the words of 2026-12-01 that an item's
  content stays as it went out: an item's `<id>`, `<published>`, and
  `<updated>` never change with the order, and its content follows its entry,
  since the feed is rendered from the entries as they stand, so the order of 3
  December 2026 changes an item's content once and moves none.)
- **`/sitemap.xml`** and **`/404.html`:** every page's address in the path's
  order, the tags' index, each facet's page and its tags' pages after the entries, and a page for an address that is not kept, leading back to the
  map. Pages serves `/404.html`, with status 404, for any address the site
  does not hold, and needs no configuration to do so (see
  [A missing address](#a-missing-address)); every address in the page is
  given from the site's root, so it serves at any depth.
- **`/robots.txt`:** every crawler is admitted to the whole site and shown
  the sitemap's address. A page that is not to be listed, as the search page
  and `/404.html`, says so in its own head, which a crawler must be let in
  to read.
- **The Markdown twins:** beside the `index.html` of the home page, each
  domain, the method, the glossary, the colophon, the Installation page, each
  entry, each tag's page, each facet's page, and the tags' index, an `index.md`,
  named in the page's head as its `text/markdown` alternate, so that an
  agent reads the site as text. A twin holds the page's text from the same
  sources: the copy and sections as written, and the facts the page shows
  (an entry's number, name, day published, place in the Wheel, tags by facet, code,
  prayer, and package; a domain's station, seeds, layers, and workings with their lines). It holds no control and no
  site navigation beyond the path's next and previous links.
  A link to a page that has a twin goes to that twin; a link to a face's
  code, the repository, or another site stays as it is. An entry's twin is
  that entry in another form, so its statement of intent is in it, as on the
  page. Terms are not linked to the glossary in a twin. A domain's twin lists
  a pass of two strands as one list in the page's sequence, each working with its
  strand's heading after its name, as
  `- № 2 **Calcination** (Clearing, by solve): …`. Each working's line opens
  with its number in the Wheel's sequence, so that an agent reads the next
  open place and its neighbors without counting.
- **`/llms.txt`:** the site for agents, in the llms.txt form: a title, one
  line, then the twins in the path's order: the home page, the domains, the
  method, then the entries in number order, then the glossary, the
  colophon, the Installation page, the tags' index where there are tags, the
  feed, and the search index.

The main navigation names the Wheel (the home page), the glossary, the
colophon, and search. The footer names the domains, each by its label, and the method and, on its last line,
the feed under a small feed sign. Every page's head also names the feed as
its Atom alternate, so a feed reader finds it from any address.

**The door.** A stranger who lands on the home page learns before scrolling
that the Wheel is a sequence of watch faces for Wear OS, sees one of them,
and sees where to go next. The door's words are `site/copy/door.md`: a
sentence, then a line of links, to the first entry and to the Installation
page. The page sets them under its title and before the opening, which they
leave as it is, beside the newest entry's face, drawn small, as the map
draws it, and leading to its entry. The newest entry is the one published on
the latest day, and of several published that day the highest numbered, as
the feed dates them; so the face follows the Wheel as entries go up, with
no hand at each. (The operator's decision, 2026-12-01: the face beside the
door is always the most recent working. It supersedes this design's first
entry's face, which was a pointer's link alone, as a face on the map is
beside its name, with the copy's link to the first entry the one a keyboard
and a screen reader met.) (On 2026-12-01
Chords on the Wheel (`docs/superpowers/specs/2026-12-01-wheel-chords-design.md` at commit `fe313b54bcf9`) carried the tie
one step on, by publication's order, since two faces of one station share
a number: of several published on one day, the highest station, then the
later casting. The operator's decision above stands, and the door shows
one face.) (The operator's decision, 2026-12-02 at 03:31Z: the line of links
reads "The first entry · Approaches", and its second link leads to the page
that gathers the ways to have a face, at `/approaches/`, where this design's
"The first entry · Installation" had it lead to the Installation page. It
supersedes that second link; the first is kept above, and the Installation
page stays linked from the colophon and from Approaches. The operator gave no
reason of their own; they took the name as the liaison put it, with this
reason: Approaches stands in the site's register beside Glossary, Colophon,
Method, and Installation; it names the ways of approaching a face; and it
implies no maker. The
bridges design (`docs/superpowers/specs/2026-12-02-bridges-structure-design.md` at commit `f012467843f1`) records it.) Nothing beside the face names its entry, so the
face is a link a keyboard and a screen reader meet too, named for its entry.
The copy's link to the first entry leads where the Wheel begins, and
`site check` refuses a door whose copy holds none. The sentence's terms are
linked, the line of links is set as a face's caption is on the map, and the
twin opens with the same words. The door says what the Wheel is and nothing
of how a face is worn. The home card's words stay the home copy's first
line. A site with no `door.md`, or with no word in it, has no door, and one
with no entry shows the words alone.

(Superseded by the operator's decisions of 3 December 2026: the text of
14:26Z replaces the one-sentence door with three paragraphs and the line
"The first entry · The method · Approaches", adding the page that explains
a working. Behind it stands the wish of 13:44Z for more of a copywriter's
cadence on the first page, provided the anthropological tone holds.
The 13:44Z decision also supersedes the linking of terms in the door: it
shows the live face, says what the Wheel is, and gives the routes in, so
its only links are those routes. A term first links in the text beneath.
The home card keeps its words, now read from the door's first paragraph.
The later design gives the
text and the text beneath it.)

(Superseded on 1 December 2026 by the operator's decision that the home
page's face is clearly larger than then, and smaller than on its own entry
page, and that the whole site reads larger, since at 100% zoom it looked
small, the header and the links most of all; the sizes are those of
bridges-structure (`docs/superpowers/specs/2026-12-02-bridges-structure-design.md` at commit `f012467843f1`, section `#the-look`). The
door's face, drawn here small as the map draws it, is drawn there at half
the dial, 213 px.)

**The opening.** The home copy's first line stands alone, and then its
three ideas and what comes of them stand as one figure: Chora and Zoe, the
two the Wheel rests on; the Braid, which is their alternation and no third
thing beside them; and the paragraph on the Wheel, which comes of the
three. A gutter beside them draws that relation in a pass's own grammar, the
ledger's. One rule runs down the gutter, as between a pass's two columns.
Chora's paragraph stands beside an open mark on one side of the rule, as a
clearing is marked and as the receptacle is open, and Zoe's beside a closed
mark on the other, as a charging is marked. Beside the Braid's paragraph the
two marks take turns down the rule, each on its side, so that the Braid is
shown as the two in alternation, by position, on a phone as on a wide
screen. Beside the Wheel's paragraph the rule runs into the small mark, the
escape wheel. Nothing in the figure crosses, and the page draws no stroke in
it but the mark's own: the rule and the marks are the stylesheet's, in the
design system's inks, and hold no word, so the twin and the search index
keep the copy as written. The figure draws nothing that crosses on purpose.
Two threads that cross need the page to draw each crossing and the
stylesheet the straight runs between, and those are two drawings, which a
browser may ink apart, as the operator's phone did.

(The operator's door text of 3 December 2026, 14:26Z, supersedes the
opening's first line standing alone: "Three ancient ideas. One escape
wheel." opens the door, and the home copy opens on Chora, Zoe, and the
Braid. The reason is the wish of 13:44Z for more of a copywriter's cadence
on the first page, provided the anthropological tone holds. The figure's
three ideas and what comes of them stand; they are now the copy's first
four paragraphs, the first three opening in bold and no later paragraph
doing so. The later design
gives the new opening.)

The figure is found in `site/copy/home.md` by its form, so the copy stays
Markdown text: after the first paragraph, three paragraphs that each open
with the idea's name in bold, as `**Chora** is…`, then the paragraph on what
comes of them. `site check` refuses a home copy that names ideas so in any
other form, and a copy with no such paragraph is set plainly, with no
figure.

(The same decision supersedes "after the first paragraph" in this form:
the three ideas are the first three paragraphs, followed by the paragraph
on what comes of them.)

**The dial.** The home page shows the Wheel's domains as one figure, a
dial. A compass with north at the top is also a dial of twenty-four hours
with midnight at the top: dawn falls at the right, noon at the bottom, and
dusk at the left. The Quarters' own correspondences put East, South, West,
and North there, in the order they are travelled, clockwise, so the mandala
and the dial are one drawing. North stays at the top, by the operator's
decision of 28 November 2026, since the compass and the dial agree.

- The center is the first part, the Hub. Its workings are its inner track,
  as a minute track is: a tick to each, in the Wheel's order, a gap between
  two passes; a tick is heavier and longer where the working is made, which
  is to say has its entry.
- The parts after the first share the outer ring, each a span of it, in
  order, the first centered on three o'clock. Each is named inside the ring
  by its label, its name, and its station. While it has no pass, each of its
  anchor seeds is a lozenge on its span. Once it has passes it takes a track of its
  own, ticks grouped by pass as the Hub's are, in place of the lozenges, so
  that filling a Quarter is a change of the sources and none of the figure.
- The course is one line: round the inner track, out to the ring, round the
  ring, and back in to where it began. Both tracks therefore break at one
  seam, where the ring's last domain ends and its first begins, and two
  dashed curves cross between them there: one out, from the inner track's
  end to the ring's start, and one in, from the ring's end to the inner
  track's start. A line that goes twice round a center crosses itself once,
  and it crosses there. Each bound between two domains of the ring carries a
  head that points clockwise; no head leads from the last domain into the
  first, since the last does not pass into the first: it returns to the
  center. The two curves are strokes of the one drawing, inked by the one
  rule as every line of it is, so they cannot part from the tracks they
  join; that is what a crossing in the opening or in a pass could not
  promise.
- One hand, in the accent, stands on the last working made, in the center's
  track or a Quarter's. That is where the Wheel stands.
- Under the figure, or beside it on a wide screen, a key names the marks the
  figure holds and no other: the tick of a made working, the tick of one
  still to come, the lozenge, and the hand, with where the Wheel stands
  given as the entry's link and its place's.
- (Later, by the operator's decision of 2026-12-01, 18:29Z, in
  Chords on the Wheel (`docs/superpowers/specs/2026-12-01-wheel-chords-design.md` at commit `fe313b54bcf9`): the dial marks
  a chord. A station is one tick, made once it holds a face, however many
  it holds; a station that holds more than one published face has a small
  mark of its own beside its tick, placed radially so that the ticks keep
  their spacing; and the key gains "A station holding a chord" while the
  figure holds that mark. Their reason: the dial is the only figure of the
  whole Wheel, and it is where a reader sees at a glance where the Wheel
  has been returned to. The hand stands at the frontier, the
  highest-numbered station that holds a face, which a return does not
  move, and the key's line on where the Wheel stands names that station
  and each of its faces. This supersedes the marks and the key above,
  whose words for the ticks now read "A station with a face" and "A
  station still to come".)

The figure is one inline SVG in one system of coordinates, so it scales as
a piece. It holds no color of its own: every stroke and fill is a class
that the stylesheet inks from the tokens, so the dark theme and a browser
that forces its own colors both hold. It draws no face. Each domain's name
on it is a link to its page, with its words as text, which a keyboard and a
screen reader reach; its other marks are kept from a screen reader, which
the map under it serves. Every label on it reads at a phone's width: the
smallest is set at 10 px where the figure is 352 px wide, and the browser
tests fail where a label falls under 9.5 px at a phone's width, leaves the
figure, or stands on another.

The figure is drawn by `tools/site/src/dial.rs`, which knows nothing of the
sources: the renderer hands it each domain's page, label, name, and
station, its passes' workings as made or not, and how many seeds it has.
The stylesheet, `design/components/70-wheel.css`, inks its classes, and a
change to one is a change to the other: `rim` and `ring`, the two tracks'
lines; `tick`, and `tick made`; `seed`; `bound` and `head`, a bound between
two domains and an arrow's head; `handoff`, the two crossing curves; `hand`
and `pivot`; `hit`, the unseen area of a link; and `dial-label`,
`dial-name`, and `dial-station`, a domain's three lines. A domain of the
ring is named in a box 92 units wide and 66 tall, which four domains leave
room for; a ring of more is drawn, each domain keeping a span that runs
forward, but nothing proves that its labels stand clear.

**The ledger.** From its apex on, the Hub's page shows the Braid by
position and adds no word about it. A pass of two strands is one list of
its workings in their sequence, which is the markup's order. Its first
strand is its clearing and its second its charging. Each strand's heading
stands first, under its breath's mark, open for the clearing and closed for
the charging, and each working carries its strand's mark.

On a wide screen the list is set in two columns, the clearing strand's on
the left and the charging strand's on the right, with a rule between them.
Each working takes its strand's column. A row is therefore a turn of the
braid, and the rows read across, as text is read, are the Wheel's sequence:
a working stands in the row of the one before it where it stands to that
one's right, and else in the row below. Where one strand ends its column
ends, and the other runs on alone. A working is placed by its strand and its
place in the sequence, and by nothing else: a pass that has more clearings
than chargings closes on a clearing, the next then opens on a charging, and
the first column of its first row stands empty beside it. A narrow screen
keeps the two columns, so that the two strands are seen there as two groups,
at a glance: a working is stacked in its column, its face above its mark and
name, and a face stands whole. Nothing is indented, and nothing is drawn
across the columns.

Every working has one form, in either column and at every width: its
breath's mark, its face where it is made, then its name, its line, and its
entry. A pass with a face keeps the faces' column for all its workings, so
that every name of a column stands on one line. The apex is a pass of one
turn, Banishing under Clearing and Strength under Charging, so every pass
of the Hub has the one form.

The sequence is the Wheel's canonical one: the workings stand in the order
of their `seq`, whatever order their strands list them in, and whether or
not they are made. A new entry therefore changes nothing of the order. A
working shows a number only once it has an entry, and the number is the
entry's, which is its `seq`. The site states no count of the workings.

On a domain's page each strand's heading is a heading; on the map, under
the group's name, it is a line. Each working carries its
strand's heading as text that is not shown, so that a screen reader hears
the workings in order, each with its strand. That text is left out of the
search index. Any part with a group of exactly two headed sets is set the
same way. A working arrived at by its anchor is marked by its name and its
breath's mark, in the accent.

A pass shows the Braid by position, and not as a drawn braid of two threads
crossing between workings set either side of them, for what the operator
found in such a drawing (28 November 2026): on a wide screen nothing lined
up, the names stood apart from their faces, the apex and the first pass
were in two formats, and the drawing was brittle on a phone. The Braid
remains an idea of the site, in the opening and the glossary.

A small face on the map or a domain's page is a link to its entry for a
pointer. Its entry's name beside it is the same link, and is the one a
keyboard and a screen reader meet.

**The foot row.** A domain's page, the method, and an entry end with a row that
names the neighbors with arrows, and between them the page's place, as
`← Panthera   The Hub · Pass 1   Meniscus →`. A domain goes by its label
alone, as `← The Hub   The Wheel   Quarter II →`. The row's two sides are
equal columns and the place takes its own width, so the place stands at the
row's center whatever stands beside it; below 720 px the three stand one
under another. It carries no words of time: every working is in the Wheel
at all times.

**The glossary's links.** On every page, an entry's, a domain's, or one of
the copy's, the first use of a term on the page links to the term's anchor
on `/glossary/`, and no later use on that page does; in the glossary each
definition links on its own, at the first use of each term within it. (The
operator's decision, 2026-12-01, by their account of the cross-linking
discipline; it supersedes this design's first rule, the first use in each
section, telling, line, or definition.) A fold on a page, as the
Morphology's "Horological Transmutation", links as a definition does: at
the first use of each term within it, and counting for no first use outside
it, so a term may link twice on a page. (The operator's decision,
2026-12-01, which keeps the rule of the first use on each page for the
page's open prose: a term links where a reader first meets it, and a reader
who never opens a fold never meets what is inside it.)
(Superseded on 3 December 2026 by the design of 3 December 2026 and [ADR
0016](../../adr/0016-an-entry-proceeds-from-what-can-be-checked-to-what-was-observed-and-nothing-on-the-site-is-folded.md):
nothing on the site is folded, so no fold counts apart and a term links at its
first use on a page.)
A term is matched
by the exact forms the glossary lists for it, case and all, as whole words,
the longest form first. A term is never linked inside a link, a heading, code, or a block
quote, so a statement of intent stays bare; nor within its own definition.
Linking adds markup and changes no word. A section's own label links to its
term where the glossary defines one, as Morphology, and the page has not
linked it above; the headings of a pass's strands, a seed's line, and the
layers' lines and text are linked by the same rule.

The site sets no cookies, runs no analytics, and loads nothing from another
host. Every page names its address under the apex, `https://escapewheel.org/`,
as canonical.

**The social preview.** When a link is shared, the receiving app shows a
stored image, since it runs no scripts, with the page's shared title and
description under it. The cards follow the operator's guidelines for share
cards (27 November 2026, kept beside the operator's review of the cards,
outside the repository): a single high-contrast focal point that stops the
scroll; 6 to 10 words that add to the title and description rather than
repeat them; a headline of 56 to 72 px and nothing under 28 px; two weights
at most; everything at least 60 px from every edge; a frame of 1 to 2 px;
a brand sign in a fixed corner, known by its mark; under 300 KB, which the
check of the output holds; and alt text. Their test is the guidelines' own:
shrunk to about two inches wide, the main words read and the mark is known.

Every card is one template, 1200 × 630 px, on the dark theme's ground and in
its colors, read from the site's own stylesheet, with a 2 px frame of
`color.hairline` at its edge. A dial well with the site's minute track
stands centered at the top, the focal point, with the words centered under
it, in Source Serif 4 at 600 and IBM Plex Mono at 500. Many apps, WhatsApp
among them, show a card as a square cut from its middle: the dial and the
words stand within that middle 630 px.

- **an entry:** its face, drawn from its code at 10:09:15 UTC on the entry's
  `published` date with the sample data its manifest names, in the dial;
  under it the entry's name, and under that its sign, a shibboleth of the
  working's tradition or operation, its public lineage and never its
  cipher, in tracked capitals that keep a transliteration's marks: SOLVE ·
  CALCINATION, APĀNA VĀYU. The sign is its set's `sign` in `site/wheel/`,
  with the working's name for `{}`, so that every working of a set takes
  one form and none is a special case; where the set has none, the
  tradition its heading names after "by", or else the entry's first
  lineage, then the working's name. It is written once with
  the Wheel's topology, so a new entry needs nothing added. In its corner,
  top left and wholly outside the middle square, the site's sign: the
  small mark at 96 px over "escapewheel" and ".org" on two lines at 36 px,
  the most that keeps it outside. It is known by its mark, which at the
  guidelines' 32 to 44 px would be a speck at two inches wide.
- **every other page** (the home page, the domains, the method, the glossary,
  and the colophon): the home card, the mark in the dial, which holds the
  frame alone, over the first paragraph of the home page's copy ("Three
  ancient ideas. One escape wheel."), and under that "escapewheel.org" on
  one line, centered.

(The operator's door text of 3 December 2026, 14:26Z, supersedes the source
of the home card's words: the same words now come from the door's first
paragraph. It follows the wish of 13:44Z for more of a copywriter's cadence
on the first page, provided the anthropological tone holds; the home
copy's first line has moved to the door.)

No card carries an entry's statement of intent, whole or in part, and no
alt text does. A feed is a glance medium, the state in which a sigil fires,
and the statement in plain text beside the glyph would let the conscious
mind intercept it; the formulation belongs behind the click, on the entry.
This is the operator's decision of 27 November 2026.

A card is rendered at build time and used only as the preview, never on a
page, so each new entry's card follows from the entry with no step of its
own.

**The shared title and description.** No shared title leans on the site's
own numbering or names (a number, a Quarter, a pass).

- The home page's shared title is its title, "escapewheel.org · a
  horological grimoire", which keeps the operator's phrase. Its
  description is `summary` in `site/site.toml`, which tells a stranger what
  is inside without repeating the title; `description` there stays the
  site's line for the feed and `llms.txt`.
- An entry's shared title is its name, what it is, in the operator's words
  "a horological sigil", and what it is for, the first state among its
  tags: "Cupel, a horological sigil for discernment". Its page keeps its
  own title, with its number and working, for the site's own reader.
- An entry's description is its working's own line, as the page gives it
  under its title: "Discriminating clean signal from residual noise and
  stagnation." The operator chose it on 27 November 2026 as a little
  teasing and mystical, the site's spirit, over a description built to
  stand wholly apart from the site. A working with no line has the site's
  `summary` as its description.
- Each card's alt text says what it shows, the face and its name only:
  "The watch face Cupel on a dark ground, over its name".

**Links to the repository.** The site links into the repository through
WeForge's Explorer, the browsable view of a Radicle repository:

- the repository: `https://weforge.build/nodes/seed.weforge.build/rad:z3qzBQqJpzAQnQ1NRfUXxUT7eXNb6`
  (weforge's `docs/registry.md` gives the form `<explorer>/nodes/<public host>/<rid>`);
- a file or directory on the default branch: that address followed by
  `/tree/<path>`, for `faces/<face>/`, `wheel/<sha256>.xml`, and `site/wheel/`.

The Explorer is a single-page app that answers 200 for any path, so no check
fetches these links; their form is confirmed in a browser.

### Search

The site is searched in the reader's browser, from an index the site
program writes itself. Nothing is asked of another host, and nothing typed
leaves the browser. A site of this size needs no search engine: the index is
one small file.

- **The index** is `/assets/search.json`: one record for each page (the home
  page, each domain, the method, the colophon, the Installation page, and each
  entry) and one for each term of the glossary, under the term's own anchor. A record holds its
  path, its title and its text: the words of the page's body as rendered,
  without markup, navigation, the control of a face's forms, the data
  list, or the Installation page's blocks of faces. The text leaves out what the record holds apart or what every page
  of its kind shares: the page's title, an entry's number, the day it was
  published, the labels over its sections, and its tags. An entry's record
  holds its tags apart, each as its facet's label, its value as shown, and
  its value as written, in the facets' order. The tags' pages (the index, a
  facet's page, and a tag's own) have no record: a tag is found through the
  entries that carry it. The records stand in the order the pages are
  written, so the same commit gives the same bytes.
- **The page** is `/search/`: a field that the page's title labels, a status
  line, and the results. `site/search.js`, served as `/assets/search.js`,
  reads the index and answers as the reader types. Every word asked must be
  in a record's title, text, or tags; letters match whatever their case and
  without a transliteration's marks, so `sunnata` finds Suññatā. A record
  with a tag that holds a word stands above one whose title holds it, and
  that above one whose text alone does: a reader who searches for a
  condition, as `rumination`, finds first the entries that meet it. A tag is
  matched by its value as shown (`mental noise`, `Spare`) or as written
  (`mental-noise`, `spare`). A result is the record's title, linked; the
  tags found, each under its facet's label, as `Condition: rumination`; and
  the passage round the first word found, with the words marked. The address carries what was asked, as
  `/search/?q=clearing`, so a search can be linked. The field and the status
  line keep their places, and the results only grow below them. Without
  script the page says that search runs by script, and points to the Wheel
  and the glossary. Where the entries carry tags, the page names the tags'
  index.
- The page is in the main navigation. It has no twin, is not in the
  sitemap, and asks search engines not to list it. `/llms.txt` names the
  index, which an agent can read whole.

## The copy: the operator's to change

All the site's words are the operator's to change, in the source, without
code:

- `site/copy/door.md`: the home page's door, a sentence and a line of
  links (see [The door](#the-door));
- `site/copy/home.md`: the concepts and the Wheel's order, its three ideas
  each a paragraph that opens with the idea's name in bold, which sets them
  as the opening's figure (see [The opening](#the-opening));
- `site/wheel/`: each domain's telling, its seeds' and workings' lines, and the layers;
- `site/copy/method.md`: the method;
- `site/copy/colophon.md`: the colophon;
- `site/copy/install.md`: the Installation page's copy, above the lists the
  render computes;
- `site/glossary.toml`: the glossary's terms, their forms, and definitions.

The copy is drafted for the operator in the site's register and is theirs to
read before it goes up. The rules on the copy ([What these documents
hold](#what-these-documents-hold) and the principles above) are kept by
review, the liaison's and then the operator's. `site check` proves only what
a program can: that the copy is Markdown text alone, with no raw HTML and no
images, and that a page's copy does not set the page's own title.

## An entry

### Its source

`entries/<n>-<face>/` holds the following.

`entry.toml` holds the fixed facts, and nothing else:

```toml
number = 0
name = "Salt & Void"
face = "salt-and-void"      # its directory under faces/
published = 2026-11-26      # the day the entry is published
tags = ["direction:clearing"]  # optional: each a facet and a value
library = "https://…"       # optional: the face's page in its public library
```

These fields are the whole schema: four that every entry has, and `tags`
and `library`, which an entry may leave out. `library` is set once the face is
published in its public library, and is an `https` address. The link reads
"In the public library", on the entry and on the Installation page: an
entry does not name the library, and the address shows where it leads. `published` is a date alone, and an entry
carries one date.

(Superseded on 2026-12-20 as to `library`, by the operator's decision of
that day (11:33Z): no entry carries a link to its face's page in Pujie's
library, and `site check` refuses the key. Their reason: one route for the
whole set, a search of the library in Pujie's app for pentaxis93 or a
face's name, takes the place of an address per face that only their own
hand can capture; the repository stays each face's one home, and the app is
better placed than the site to let a visitor choose and install.
[ADR 0042](../../adr/0042-the-faces-are-found-in-pujie-s-library-by-one-search.md) records it.)

(Superseded on 2026-12-02 as to the closed list of fields and of files, by
the bridges design (`docs/superpowers/specs/2026-12-02-bridges-structure-design.md` at commit `f012467843f1`) and
[ADR 0011](../../adr/0011-a-song-s-audio-is-kept-outside-the-repository-and-named-by-its-bytes.md),
by the operator's decision of 02:58Z that a song's audio is kept outside the
repository and served from WeForge's own server: an entry may hold a `[song]`
table in `entry.toml`, with a `title`, an optional `credit`, and the audio
file's `sha256` and `bytes`, and a `song.md` of its lyrics beside it. The
decision's reason, as the operator was given it: a year of daily songs is
small for WeForge's own disk; WeForge Pages' limit is a setting for each site
and not a lack of storage; and another provider would add an account, a bill,
and another host. ADR 0011 holds the whole. The other fields and files
stand.)

**Tags.** A tag names something a reader may come looking for, such as a
failure mode in her own life, so that she is led straight to the entries
that bear on it. The tags come from the operator's canonical vocabulary,
kept in the operator's own record, by the rule below.
A tag is a facet and a value, written `facet:value`, as
`condition:rumination`. The facets are a closed set of six, shown in this
order:

- `direction`: the way the face works, `clearing` (emptying, grounding,
  dissolving, eliminating) or `charging` (igniting, receiving, energizing,
  circulating). A tagged entry has exactly one. A direction is the face's
  own, and a strand is the braid's placement of a working: a working in a
  pass's charging strand may have an entry whose direction is clearing.

  *Superseded on 2026-12-05 (17:35Z), by the operator's decision recorded
  in [ADR 0017](../../adr/0017-whether-a-working-clears-or-charges-is-said-once-by-the-strand-it-stands-in.md):
  the facet is removed, and whether a working clears or charges is said by
  its strand alone, in `site/wheel/`, from which an entry's place derives
  it. Their reason: a hand-typed tag beside the Wheel's structure can only
  agree with it or be wrong, and it was wrong. The facets are five.*
- `condition`: what the face meets, the condition its working is set
  against, by association in its tradition or in the Wheel's reading of it,
  as `mental-noise`.
- `state`: what the face cultivates, the quality arrived at, as `vacuity`.
- `lineage`: the tradition or taxonomy the face is anchored in, as `spare`.
- `element`: `void`, `earth`, `water`, `fire`, or `air`.
- `body`: the body system or somatic locus the face's working is
  associated with, in its tradition or in the Wheel's reading of it, as
  `nervous-system`.

Condition and body are associations, not claims of effect, by the
operator's decision of 2026-12-01: the tags page's note for each says a
face's working is associated with its value, in its tradition or in the
Wheel's reading of it, since the site's one notice that the faces are not
medical devices stands in the colophon, and the facets keep their names.
The Wheel's reading is named because the body is not the tradition's own
ground for every working: the solve's operations are read in the body by
the Wheel, not by alchemy.

A value is lowercase words joined by hyphens: lowercase letters and digits,
at most 40 characters. A page shows it with its hyphens as spaces, as
`mental noise`, under its facet's label (Direction, Condition, State, Lineage,
Element, Body), so that a reader can tell a condition from a state. The same
value under two facets is two tags. A tag's page is
`/tags/<facet>/<value>/`. An entry lists no tag twice, and two tags that
would share a page are refused as one tag written two ways.

**Tagging is routine.** A face's tags follow the vocabulary and its ranges
by rule, and the operator is asked only about a real conflict or a special
case. This is the operator's decision of 27 November 2026, and replaces the
earlier rule that a facet's count was their judgment; they gave no reason.
An entry carries, of each facet:

- `direction`: exactly one, `clearing` or `charging` (removed on
  2026-12-05, by ADR 0017);
- `condition`: three to five;
- `state`: two to four;
- `lineage`: one to three, at the level of the tradition, as `alchemy` or
  `yoga`;
- `element`: one or two, of `void`, `earth`, `water`, `fire`, and `air`;
- `body`: one to three.

A tag of the vocabulary is reused before a new one is coined, and no tag names
a private health condition. `site check` holds the direction to exactly one;
the other ranges are kept by review. (Since 2026-12-05, by ADR 0017, there
is no direction, and `site check` refuses a tag under `direction` or
`strand`; every range is kept by review.)

**A tag's words as shown.** A value is written plainly, since it is also an
address, but the site's own words keep a transliteration's marks and a
name's capital. `site/tags.toml` is the table that joins the
two: each line gives one word of a value as written and the form the site
shows, as

```toml
[shown]
spare = "Spare"
vayus = "vāyus"
```

so that `lineage:spare` is shown as `Spare`, and a value such as
`five-vayus` as `five vāyus`. A line may also give a whole value its form,
as `non-attachment = "non-attachment"`, where the hyphen is the value's own
and not a space between words. The form is shown wherever a
tag is: on its entry, on its own page and in that page's title, on its
facet's page and the tags' index, in the twins, in the feed's labels, and in
search results. The tag as written is unchanged in `entry.toml`, in its
address and in the feed's `term`. A word the table does not hold is shown as
written. The table holds only what the tags use: `site check` refuses a word
that no tag in use holds, a key that is not one plain word, and a form that
is empty or is the word itself.

Beside it goes **one Markdown file for each section the entry holds**, from
a closed list. Each kind has a fixed place, order, and label:

1. `function.md`: function and role;
2. `synthesis.md`: the operational synthesis;
3. `formulation.md`: the formulation, in which a block quote is set as the
   statement of intent;
4. `crafting.md`: the morphology, the face's form;
5. `reflections.md`: reflections;
6. `field-notes.md`: field notes.

An entry holds only the sections the operator chooses to publish. A file
that is present is a section on the page. A missing file is a section the
entry does not hold, and the page shows no gap and no placeholder for it.
Nothing is published by default. `site check` refuses any other file name.

Each section is written for the site: what the working is, its effects
and the power of its form, with the face's technical facts kept as facts.
The statement of intent alone is verbatim, since it is the sigil's source
and the dial encodes its letters. The labels name what the sections hold:
Morphology holds the face's form, and the glossary defines it.

The Markdown is CommonMark with no raw HTML and no images. A section can
only be text, so nothing in an entry can stand in for its face.

### Its page

1. **The entry head:** its place in the Wheel (domain, group, working), each
   linked; the number; the name; the working's line; and the day published,
   small. It does not list the sections: their headings name them.
2. **The dial well, large,** with the face drawn live and the control of
   its two forms beneath. The well carries no caption: the rendering stands
   without explanation.
3. **The data list:**
   - the face's code: its `watchface.xml`, served beside the page, and its
     directory in the repository;
   - its prayer: the hash, linked to its file in the Escape Wheel;
   - under the label Installation, which links the face's place on the
     Installation page: the way to put the face on one's own watch, its
     page in Pujie's public library, where the entry names one; and its
     package, `faces/<face>/package.apk`, linked where the forge serves
     its bytes and said to be kept as the record.
     (Since 2026-12-20 the entry names no page in the library, by the
     operator's decision of that day; [ADR 0042](../../adr/0042-the-faces-are-found-in-pujie-s-library-by-one-search.md).)
     (Since 2026-12-20 the entry offers no package either: the line leads
     to the face's place on the Installation page alone, and the
     repository keeps no package, by the operator's decision of 17:05Z
     that day; [ADR 0043](../../adr/0043-the-faces-packages-are-not-published.md).)

   The code's link carries the face's lineage. How the faces are drawn, and
   by which commit of wff_web, is the colophon's to say.
4. **The share action,** under the data list: one button and no row of
   services. Where the device has a share sheet (the Web Share API) it is
   named Share and hands the sheet the page's canonical address and title.
   Where the device has none but can copy, it is named Copy link, and after
   copying a quiet word says so for a few seconds. Where the device can do
   neither, or without script, it is hidden; its line keeps its height, so
   nothing moves when it shows. `site/share.js`, served as
   `/assets/share.js`, does this, and nothing is sent to any share service.
5. **Its tags,** where it has any, at the head of its body: a quiet list
   with one row to a facet, in the facets' order, each row its facet's label
   and then its values in the order the entry lists them, each linked to
   the tag's page. On a wide screen the list stands under the entry head,
   beside the face; on a narrow one it follows the face and its data.
6. **The sections,** in their fixed order, each under a heading that is its
   own anchor, named by the section's file as `#crafting`, with a quiet link
   to itself, so a section can be linked. In the Morphology, the list under
   "Horological Transmutation" is folded, closed, under one quiet line that
   names its items by their leads, as "Palette and material · Kinetic
   choreography"; the "Symbolic Reduction" stays open, and nothing is moved
   or raised. (The operator's decision, 2026-12-01: prose comes closer on a
   phone, the record stays whole on the page, and no field note becomes
   testimony.) (Superseded on 2026-12-02, in the sections' one order and in
   "nothing is moved or raised" as they bear on the order, by
   the bridges design (`docs/superpowers/specs/2026-12-02-bridges-structure-design.md` at commit `f012467843f1`) and
   [ADR 0010](../../adr/0010-an-entry-leads-with-the-experience-and-folds-its-provenance.md),
   by the operator's decision that an entry leads with the experience: the
   site is dense and hard to enter because it leads with mechanism, and the
   bridges are built by its architecture, never by simplifying its language.
   The page sets the Field notes and then the Function and role, open, and
   then one closed disclosure, Provenance, holding the Operational
   synthesis, the Formulation, the Morphology, and the Reflections, with the
   Formulation's opening block quote also set in the head. What stands: each
   section's heading and anchor, the fold in the Morphology, closed, with the
   "Symbolic Reduction" open, and the reason of 2026-12-01, that no field note
   becomes testimony.)
   (Superseded on 3 December 2026, as to the fold and the disclosure of
   2026-12-02, by the design of 3 December 2026 and [ADR
   0016](../../adr/0016-an-entry-proceeds-from-what-can-be-checked-to-what-was-observed-and-nothing-on-the-site-is-folded.md),
   by the operator's decisions that an entry proceeds from what can be checked
   to what was only observed (14:12Z) and that no section of the site is
   folded (14:12Z, reasons at 14:21Z). The page returns to this design's
   order, the order of the files, with every section open, the Song after
   Function and role, and no Provenance, no fold in the Morphology, and no
   script to open one. The operator's reason: with the Field notes at the top
   and the technical sections compressed, an entry reads softer and more
   subjective than before, and the folds were easy to miss altogether. What
   stands: each section's heading and anchor, and the reason of 2026-12-01's
   last clause, that no field note becomes testimony.)
7. **The foot row:** the previous and the next entry by name, and the
   entry's place between them.

On a wide screen the face stands beside the text.

### Drafting an entry

An entry is drafted as any content site's is:

1. A session writes the entry's files on a branch, from the working's Site
   entry and Tags in the operator's own record, and opens a patch. Nothing
   the operator would withhold is drafted. The entry's prayer joins the
   Escape Wheel in the same change.
2. The patch merges and `site publish` runs. The operator's sitting is
   their word to publish, and there is no preview: a fix found afterward is
   a quick revision. This is the operator's decision of 27 November 2026,
   and replaces, for entries, the earlier rule that they saw the rendered
   entry first; the preview was needed while the site's form, content, and
   style were unsettled, and these are now established. Nothing goes up
   before its working's 24-hour wear has closed.

[docs/site.md](../../site.md) gives the route, and
[docs/new-entry.md](../../new-entry.md) the routine step by step.

## Drawing a face on the site

One module, `site/face.js`, draws a face wherever one appears. Its rules are
the same on an entry, on the home page's map, on a domain's page, and on the
specimen:

- The face is drawn by the pinned wff_web from its tree, which the site
  serves beside the pages. It runs on the viewer's own clock and time zone.
- The canvas is the dial's shown size in device pixels, so the face is sharp
  on every screen, and it follows the dial when the window changes.
- A data source a browser lacks (heart rate, steps, battery) reads the
  neutral sample data the face's manifest names. The colophon says so.
- A face that is off-screen stops drawing.
- While any face of the page is still loading, a face that is drawn holds
  still but for a step each second, and all move freely once each is drawn
  or has given up its turn. A
  face in motion takes the processor the others need to load: with one face
  moving at the head of the home page, the measure's phone
  (`tools/frames/measure-faces.mjs`) drew the last of eleven wells after
  40 s, and with that face stepping, after 19 s, as before the door.
- A face's tree is fetched once, however many wells of a page draw it, as
  the home page's door and its map both draw the newest entry's.
- Under reduced motion, a face draws the current instant once a minute and
  does not animate.
- Without script, or when drawing fails, the dial well stands as an empty
  instrument, with no caption. There is no still fallback.
- The faces load in the order a reader meets them: those on or near the
  screen first, two at a time, so that they do not share the connection
  with faces far below, then the rest down the page, a face the reader
  scrolls toward going next. A face's own files load together. A face
  whose files stall gives up its turn after a while and goes on loading,
  so that it holds back no other.

Pausing a face that is off-screen, and drawing one instant under reduced
motion, are choices about drawing; neither is a stored image.

**The two forms.** A face has an active form, which answers the wearer, and
an ambient form, the reduced one a watch shows at rest. A control under the
wells of an entry and the specimen, not under the small wells of the map or
a domain's page, names both, Active and Ambient, as two buttons in one group,
and shows which is chosen. A face starts active. Choosing a form sets
wff_web's ambient mode and redraws at once, under reduced motion too. The
control answers the keyboard, and without script it is hidden.

**What the site serves of a face.** Only what drawing it needs: its XML, its
images and fonts, and its strings, and those lighter than they are kept,
drawing the same. Each image is recompressed without loss. Each font the
face carries keeps the outlines of only the glyphs its texts can set,
found by shaping every string each text can show; every glyph keeps its
number, its metrics, its kerning and its substitutions, and the render
stops if any string would come out otherwise, or if a text's strings
cannot all be known. The kept face under `faces/` is never changed. A
face's tree as served is about 150 to 500 KB and wff_web's bundle
129 KB, so the site stays far below Pages' limit of 128 MiB.

## The site program

### tools/tokens

A library and a command. It reads `design/tokens.json`, the subset of the
Design Tokens format the system uses, and writes the tokens' CSS. It knows
nothing of the site.

### tools/site

A small Rust program of the repository's own, as WeForge writes its programs
(weforge-commons ADR 0014). An entry is plain data, so anything that can
write files can draft one. It has four commands.

**`site check`** validates the source tree before anything renders. It
proves that:

- an entry's fields, and its section files, come from the closed lists: a
  field the schema does not have, or a file that is not a section, is
  refused;
- an entry's directory name is its `number` and `face`, as
  `0-salt-and-void`, and no two entries share a number (superseded on
  2026-12-01 by Chords on the Wheel (`docs/superpowers/specs/2026-12-01-wheel-chords-design.md` at commit `fe313b54bcf9`),
  by the operator's decision that a station holds its faces as a chord:
  two entries share a number only by being faces of one station, and the
  check holds the stations' numbers unique instead);
- `published` is a date alone;
- an entry's tags are each a facet and a value: the facet one of the six,
  the value lowercase words joined by hyphens, a direction's and an
  element's from their closed sets, none listed twice, exactly one
  direction on a tagged entry, and no two tags across the entries sharing a page
  (since 2026-12-05, by ADR 0017, the facets are five, with no direction, and
  a tag under `direction` or `strand` is refused);
- each key of `site/tags.toml` is one word of a tag's value in use, with a
  form to show that is not the word itself, or a whole value in use;
- an entry's `library`, where it has one, is an `https` URL, and so is the
  settings' `raw`, which ends in no slash (since 2026-12-20 an entry's
  `library` is refused, by the operator's decision of that day;
  [ADR 0042](../../adr/0042-the-faces-are-found-in-pujie-s-library-by-one-search.md));
- each face that has an entry is one the Installation page can state truly:
  its package holds no code, declares no permission, holds only a face's
  files and bears Pujie's name in its certificates, and its code reads only
  what the page has a word for and holds only elements the render knows
  (the rules are in the
  [Installation page's design](2026-12-01-install-page-design.md#what-site-check-proves));
- the entry's face directory exists, the entry's name is the one its face's
  manifest gives, and the face's tree is faithful to its package, as
  `face-unpack check` proves;
- each published face's prayer is in the wheel, byte for byte that face's
  `watchface.xml`, and the wheel holds no prayer without an entry and no
  `.xml` file the manifest does not list;
- the manifest lists the prayers in entry order, each under its entry's
  name;
- the manifest keeps Prayer Wheel's rules:
  - one prayer to a line, in the form hash, two spaces, name;
  - no blank lines, and no hash or name twice;
  - no name that is empty, begins or ends with a space, or holds a control
    character;
  - line feeds alone;
- the parts of `site/wheel/` are pairs of a `.toml` and a `.md` named
  `<n>-<part>`, numbered from 0 with no gap, with their fields from closed
  lists and their Markdown text alone;
- no face is named by two workings, a working names a face by its plain
  name, and every entry's face is named by exactly one working, so every
  entry has its place in the Wheel; no two parts share a name in the site's
  paths, no two anchors on a part's page are the same, and a working's
  own `anchor` is in an anchor's plain form, as `viriya-bala`;
- every working has a `seq`, and no two share one; the numbers run from 0
  to the last with no gap, through the parts in their order and each part's
  groups in theirs; a group's workings are numbered in the order listed,
  and a pass of two strands holds the numbers of its place between its
  strands; and an entry's `number` is the `seq` of the working that names
  its face;
- a part's `element` and `hour` are plain lines; each of its seeds has a
  plain name, a plain line where it has one, an anchor that is no other's on
  its page, and no `seq`; and the layers' title, pending line, lines, and
  text are plain and hold what a page can hold;
- the glossary's terms, anchors, and forms are each unique, every term has a
  form, and every definition is Markdown text alone;
- the copy is Markdown text alone, and holds neither a level-1 heading nor
  its page's own title, which the page sets; the home copy names its
  ideas only in the opening figure's form; and the door's copy holds no
  heading, and links to the first entry where there is one.

An entry whose face's code is not kept passes the check, with no face and no
prayer. Its page shows an empty dial well and says the code is not kept,
with no picture in the face's place. `site render` for publishing refuses
it, since a face's code is its identity; only the preview renders it.

Zero entries and an empty wheel are valid, for the tests and for an empty
build.

**The check of the rendered output** runs at the end of `site render`. It
proves that every internal link resolves, in the pages, the twins, and
`llms.txt`; that every link with a fragment to a page of the site finds its
anchor there; that nothing is fetched from another host (links out are
allowed); that every page has one title and its card; that a twin links
to a page's twin where the page has one; and that `robots.txt` names the
sitemap, at an address the site holds, and keeps no crawler out of any
address.

**The search index** is written by `site render` as it writes the pages (see
[Search](#search)).

**`site render --out DIR`** is deterministic: the same commit gives the same
bytes. It refuses to write into a directory holding files it did not make.
It copies only the trees of faces that have entries, and leaves out the
specimen. It makes the social preview cards with `tools/frames/cards.mjs` in
the pinned Chromium, so render needs that browser, as face-code's measures
do: `/card-<hash>.png`, the home card, and
`/entries/<n>-<face>/card-<hash>.png` for every entry, since an entry is
rendered for publishing only once its face is kept. A card's `<hash>` is the
first 12 hex digits of the SHA-256 of its bytes, so a changed card has a new
address.
The check of the output refuses a page whose card does not exist.

**`site preview`** renders the working tree, with the specimen and any
drafted entry, and serves it (see [The preview](#the-preview)). It never
draws cards; only `site render` runs `cards.mjs`. For an address the render
does not hold it serves the rendered `/404.html` with status 404, as Pages
does.

**`site publish`** needs a clean checkout at the seed's canonical `main`. It
renders that commit from the commit's own files, commits the rendering to
`pages` as `Publish main at <commit>`, pushes it, and confirms that the seed
serves it. It refuses anything else. `pages` holds only the served files,
the cards among them, and is never merged into `main`.

### The review stills

`tools/frames/pack.mjs` runs in the pinned Chromium. It shoots every page of
a rendered site, and the specimen when the preview rendered it, at 390 px
and 1280 px wide, in both themes, into a folder outside the repository, for
a reader who cannot open the preview. The faces in those stills are for
review and are never site content.

## The preview

The operator judges a live, moving face, which no still can stand in for, so
a draft is shown through a preview that Babbie serves. `site preview`
listens on two addresses, on port 8460 unless `--port` says otherwise:

- **Babbie's tailnet address**, found with `tailscale ip`. The operator
  opens it in a browser on a device of theirs on the tailnet.
- **127.0.0.1**, so that `ssh -L` from one of the operator's own computers
  reaches it when the tailnet route does not.

It never listens on `0.0.0.0` or on a public interface, and it refuses an
address that is neither loopback nor the tailnet's, so nothing about it is
reachable from the internet. It keeps one address across renders, and
renders again when a page is asked for and a source has changed. It runs in
the foreground for one review and stops with it. It is not a standing
service, since the tailnet also holds the city's servers.

## Testing

- **tools/tokens:** the compiler runs on made-up token files. A contrast
  check proves that every ink-on-ground pair declared in `design/` meets its
  WCAG minimum in both themes, so a token change that breaks contrast fails
  `bin/check`.
- **site check:** each rule has a made-up entry, wheel, part, or glossary
  that breaks it. Zero entries with an empty wheel passes.
- **site render:** two renders of one commit on one machine are
  byte-identical, cards and feed included. The check of the rendered output
  runs on it.
- **The face module:** run in the pinned Chromium against wff_web's own
  fixtures, as face-code's proof tests are. It draws; its canvas follows
  the dial's size; it stops when scrolled off-screen; it holds one instant
  under reduced motion; faces near the screen load before one far below,
  and a face's files load together; while one face is still loading, a face
  already drawn takes no animation frame and steps with the clock, and
  moves freely once the other is drawn or has given up its turn; a face in
  two wells is fetched once;
  every face as served draws as its kept
  face does, pixel for pixel, on days that set every weekday; the control
  of its two forms shows which is chosen, changes the form by pointer and
  by keyboard, and redraws at once; and a face that cannot be drawn leaves
  its well empty. No rendered page scrolls sideways at a phone's width.
- **The frame:** in the browser, on the rendered site, at a phone's width
  the name stands beside the mark and what the site is stands whole on a
  line of its own, with its leading; under a coarse pointer the keys of the
  forms' control are 40 px tall; the focused link past the head stands clear
  of the mark; and the foot row's place stands at the row's center on an
  entry, the method, and every domain. The render tests prove the icons the head
  names, byte for byte the design system's, and `bin/check` proves those are
  what `icons.mjs` draws.
- **Installation and share:** the render tests prove the package's link and,
  with a made-up address, the library's, on the entry and on the
  Installation page, with that page's lists and its twin; a `library` that
  is not an `https` URL is refused. In the browser, on the rendered site, the share action
  copies the page's canonical address and says so where there is no share
  sheet, hands a share sheet the address and title where there is one, and
  is hidden without script.
- **Search:** the render tests prove the index's records, their order, and
  their text, with no title, date, or section label in it and no record for a
  page of the tags. In the browser, on the rendered site, a word finds the page
  that holds it, a plainly typed word finds its transliteration, every word
  asked must be present, the address carries the query, the field does not
  move when results arrive, and no request leaves the site.
- **The door:** the render tests prove that it stands under the title and
  before the opening, with the newest entry's face and no other, leading to
  its entry and named for it; that its copy stands as written, its term linked and its own
  link kept; that the twin opens with it, its link led to the entry's twin;
  that the card keeps the home copy's first line; that the glossary counts
  its use of a term; and that a site with no door's copy, or with no word
  in it, has no door. The check refuses a door with a heading, and one
  whose copy does not link to the first entry.
- **The opening:** the render tests prove the figure's order (the first
  line, the two ideas each beside its mark, their alternation as the two
  marks by turns, the mark and what comes of them, then the rest), that the
  page draws no stroke in it but the mark's own, one link to a term across
  the whole copy, and a copy with no ideas set plainly; the check refuses
  ideas in any other form.
- **The dial:** the dial's own tests prove a tick for each working and a
  lozenge for each seed, the two crossings at the seam with no head from
  the last domain into the first, a Quarter with passes taking ticks in
  place of its lozenges with the hand reaching it, and each domain a link
  with its name as text. The render tests prove the figure as the sources
  give it, that it holds no color of its own, and that its key names where
  the Wheel stands. The browser tests prove that every label of it reads at
  a phone's width, inside the figure and clear of the others, and that the
  keyboard reaches a domain on it.
- **The ledger:** the render tests prove a pass's workings in the order of
  their numbers, whatever a rule of alternation would give, each under its
  strand's mark and class, on the map and on its page. The browser tests
  prove the layout: on a wide screen, at 100% and at 150%, and on a phone,
  each strand is one column with every name of it on one line, the workings
  read across stand in their order, and a clearing and the charging after it
  share a row; a pass that opens on its second strand keeps its first column
  empty beside it; and on a phone a working's face stands whole in its
  column, above its name.
- **The path:** the render tests prove the home page's map, each face under
  its group and a group with none keeping its row, a pass of two strands
  with a face set as a ledger, every working of it shown, and one
  "Coming soon" at the first place after the last face, a domain's page
  with a published working's face and link, a Quarter's page with its
  station, seeds, and layers, a Quarter with a pass set as the Hub's are on
  its page, on the map, and in the twins, with a track of its own on the
  dial, the entry's link up to its domain,
  the method in every footer and the sitemap and absent from the top
  navigation, a twin beside every page, and `llms.txt` listing them.
- **The glossary:** a term's first use on a page links to its anchor, a
  second use on the page does not, in the same section or another, a
  definition and a fold each link their own first uses, a use in a block
  quote or a link does not, and the words are unchanged.
  (A fold is superseded on 3 December 2026 by the design of 3 December 2026 and [ADR
  0016](../../adr/0016-an-entry-proceeds-from-what-can-be-checked-to-what-was-observed-and-nothing-on-the-site-is-folded.md):
  nothing is folded, and a definition alone links its own first uses besides
  the page.)
- **Tags:** made-up tags prove the mechanism: each rule on a tag has a tag
  that breaks it; an entry shows its tags by facet; a tag's page lists its
  entries, a facet's page its values, and the index the facets, none with a
  count; a word of the table is shown in its form on every page, twin, feed
  label, and search record that shows the tag, while its address keeps the
  word as written, and each rule on the table has a table that breaks it; a
  search for a tag lists its entries first; and with no tag anywhere, no tag page is
  written and nothing links to one.
- **A face named but not published:** a working that names a face with no
  entry has no face drawn, no tree served, no twin, and no line in `llms.txt`
  or the feed. (Superseded on 2026-12-01 by
  Chords on the Wheel (`docs/superpowers/specs/2026-12-01-wheel-chords-design.md` at commit `fe313b54bcf9`): a station lists
  a face only in the change that publishes its entry, and `site check`
  refuses a listed face with no entry, so the lists and the entries agree
  one to one and the test is one of `site check`'s refusals.)
- **`bin/check`:** runs fmt, clippy, every test, the contrast check,
  `site check`, the icons drawn again and compared, two renders compared
  byte for byte, and the browser tests.

The last proof is the operator's eye on the preview, live.

## Going public

The public escapewheel.org is a fresh root: a new Radicle repository whose
history begins with one commit, the clean tree of `main`, under a new RID.
The present repository keeps its whole history private on Babbie as the
archive, and is never made public; its branches, patches, and proposals stay
in it. Every place in the tree that names the repository for its public
role names the new RID, and the archive's RID is named nowhere in it. The
names of the operator's computers are fine to publish. The watch's time
zone is not published: no manifest records it.

### The check before going public

The check covers everything the new repository publishes: its one commit's
tree and message, its identity document, and its refs, which are `main`
alone. It holds face-code's rule, that nothing of a personal face outside
the Wheel's workings is anywhere in it, and the documents' rule, that they
record the Wheel's topology and nothing of the practice's ceremony.

### Visibility

The new repository is made with `rad init --private`, checked, and then
made public with `rad id update --visibility public`, at the operator's
word.

### Registration and the declaration

1. **Registration with WeForge** follows going public, at the operator's
   word: a session runs `weforge init` on Babbie, the new repository's
   delegate. Pages serves only a repository that is public and registered
   with the WeForge seed, and `weforge init` refuses a private one.
2. **The canonical rule for `refs/heads/pages`** is set in the repository's
   identity, so the seed serves the branch.
3. **On `main`:** `.weforge/config.toml` names the seed, and
   `.weforge/pages.toml` holds `enabled = true` and `label = "escapewheel"`.
   The repository is named escapewheel.org after its domain, with no
   prefix, and its Pages label is `escapewheel`; the rule is weforge-commons
   ADR 0035's.
4. **`site publish`.** The site is served at its derived address and at
   `https://escapewheel.weforge.page/`, and Pages' status document for the
   repository confirms each name.

### A missing address

Pages is git-pages, and for an address a site does not hold git-pages
serves the file `404.html` at the site's root, with status 404; where a site
has no such file it answers a bare `not found`. Nothing declares this: no
line in `.weforge/pages.toml`, and no `_redirects` or `_headers` file.
`site render` writes `/404.html`, so `site publish` puts it at the root of
`pages`, and deploy has nothing more to do. The page links back to the map,
is kept out of search results, and gives each of its addresses from the
site's root, since it is served at any depth.

## The domain

The domain's records, which name the public repository: in the fresh root every
RID here is the new repository's (see [Going public](#going-public)):

| Name | Type | Value |
|---|---|---|
| `_git-pages-repository.escapewheel.org` | TXT | `https://seed.weforge.build/z3qzBQqJpzAQnQ1NRfUXxUT7eXNb6.git` |
| `escapewheel.org` | A | `65.109.66.251` |
| `escapewheel.org` | AAAA | `2a01:4f9:5a:434a::10` |
| `www.escapewheel.org` | CNAME | `pages.weforge.build.` |
| `_git-pages-repository.www.escapewheel.org` | TXT | `https://seed.weforge.build/z3qzBQqJpzAQnQ1NRfUXxUT7eXNb6.git` |

The TXT value is the RID without `rad:`, its letters in their case.

The operator sets the records at the registrar. A name is declared in
`pages.toml` only once its records resolve, as `domains = ["escapewheel.org"]`,
since a domain declared before its record exists waits about an hour on
resolvers' cached absence. www is added to `domains` once its own records
resolve. Pages has no redirects, so www serves the same site, and every page
names the apex as canonical.

## Outside this design

- Prayer Wheel's installer, and turning the Escape Wheel on a machine.
- A general design-system method for WeForge, for which the tokens and their
  compiler are kept separable.
- face-code's route, unpacker, and comparison, which
  [docs/face-code.md](../../face-code.md) covers.
- A GitHub mirror. weforge-commons ADR 0036 lists WeForge's live
  repositories, and adding one is the operator's decision.

## Limits

- **wff_web's drawing is compared with the watch face by face.** A face may
  need a kept patch, as face-code provides, before its entry is published.
- **Faces with live data** draw sample readings. That is a known kind of
  difference, and the colophon states it.
- **Chromium's headless shell refuses `@font-face` sources,** so the cards
  and the review stills are drawn in Chromium's full build.
- **Pages serves www without a redirect.** The apex is the site's one
  canonical address.
