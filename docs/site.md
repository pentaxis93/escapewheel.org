# The site: drafting, preview and publishing

escapewheel.org is rendered from this repository by `tools/site`, and served
by WeForge Pages from the repository's `pages` branch. This page gives the
routes a person or a session follows. The design is
[docs/superpowers/specs/2026-11-25-sigil-library-design.md](superpowers/specs/2026-11-25-sigil-library-design.md).

## The home page and its door

The home page opens with the welcome in `site/copy/door.md`. Its heading
is the page's title. The operator chose this arrangement on December 14,
2026, superseding the song links chosen on December 13. Visitors can hear a
working before leaving the page, and the publication date tells a returning
visitor when the working appeared.

Two Markdown rules, each a line of three hyphens between blank lines,
place the workings. The first sets the latest entry beside the greeting
or below it on a phone. The second adds a row of up to three earlier
entries with songs. Both use the Atom feed's publication order. A day
without an entry leaves the last date in view. The opening uses the
latest working's compact `line` from `entry.toml`, even when that working
has no song. When it has one, the opening names it and invites a tap
on Play. Any player on the welcome pauses the others when it starts.
The Markdown twin gives the same opening and links to the MP3.
A link to the Atom feed follows the opening, and another closes the page.

After the second rule, put each card row on a line of its own between
blank lines. `{{cards: station 1 6 7}}` selects three stations in that
order. A mixed row can pair a working with its station and a Philosophy
page using `{{cards: mix working:6-interval station:6 philosophy:magic-as-technique/meeting-the-integers}}`.

| Row kind | Token | Destinations |
| --- | --- | --- |
| `station` | Station number | Stations with their own page |
| `quarter` | Domain slug | The four Quarters |
| `domain` | Domain slug | The Hub and the Quarters |
| `working` | Entry slug | A working, including one apart from the Wheel |
| `philosophy` | Manuscript ID | Essays and their child pages, with the slash in a child's ID |
| `mix` | `kind:id` | Each item uses one of the five kinds above |

`site check` resolves every token to a destination and reports invalid
rows by source line. A destination can appear across rows, including the
earlier songs. Within a row, spellings such as `quarter:east` and
`domain:east` identify the same destination and count as a duplicate.

The earlier songs and the curated rows use the same cards. Each card
gives the destination's title, link, and body: its compact phrase and then
its lead claim where it has one, composed as
[Destination metadata](#destination-metadata) gives. A domain shows its
theme once, leaving out a compact phrase that only repeats it, and gives
its seeds, or its station and published-face counts when it has none.
Stations name all their published faces in casting order. The card adds up
to three touchstones, as plain text joined by middots: the texts of its
`figures` claims in authored order, then the names of its concepts, passing
over a name the card already says, as a word or words of its title or of a
domain's seed. With neither, the card leaves
that line out. A working with a song names it and adds its style when
supplied. Each card keeps its available evidence
in both editions, with live dials and native players in HTML and MP3
links in Markdown. The list under “Take one along” carries the ways
to listen, install, or open a face on another screen.

The door carries the links written into its copy. The home card and
the home page's search record take the title from the heading, or from
the first paragraph if the welcome opens without a heading.

Superseded on 7 December 2026: the welcome is the operator's own text,
used as written, by their decision of 6 December 2026 (16:40Z): it is their
own words for the first thing a visitor reads, revised until settled, and
a word of it changes only to fit the site's form, such as a link's address. It addresses its
reader, so it stood outside the voice reference, and `site check` did not
read it for the voice.

The operator's decision of 7 December 2026 (00:26Z) supersedes that hold.
The welcome is reviewed, held to the voice reference, read by its check,
and open to improvement. It is the door: it speaks to its visitor, and
there the maker speaks for themselves. A change to what it says goes to the
operator, since it speaks as them; its wording is improved like any text.
Reason: the earlier hold kept a false line, insulting to readers, on the
page after their objection; their thinking is to be carried, not their
words held fixed. The earlier record's reason, that these were their own
words, was not given by the operator.

Superseded as to the text on 7 December 2026 (03:21Z): the text that
stands is still the operator's revision of 6 December 2026
(21:10Z), now held as above. The three ways in keep their links, laid on
the words that name them. Its paragraph on Clarke is three paragraphs of
their later decision (21:26Z), which say that magic was always a psychological
technique, with nothing to believe in and no power claimed, before
"technical manual" leads to the Philosophy page again. Reason (theirs):
the welcome had to make that turn of its idea plain before it points the
reader there. The link lands on the section where the page takes the
thought up.

The operator's decision of 7 December 2026 (03:21Z) sets a new text in
that one's place. It says first what the Escape Wheel is, and then gives
its reasons in order, each paragraph answering the question the one
before it leaves: the guard the mind keeps against the ideas most worth
living by, the sideways approach by which an idea gets past that guard,
and magic as an ordinary technique, where Clarke's law is quoted and read
in reverse before "technical manual" leads to the Philosophy page. It then
names the Wheel's layout, with a link to the Wheel's page, and closes on
the three ways in, which keep their links and their words. The operator
approved a draft together with a list of its weak points, and the text
that stands is that draft with those points corrected in one pass,
published without a further look of theirs. Reason (theirs): the draft
was good, and good together with that list, so what remained was the
correction.

By a second decision of the same time, the welcome names no source for
the defense mechanism of the human biological machine, and speaks of it
as the maker's own understanding. Reason (theirs): naming the source is
not necessary there. The decision settles this text only. It is no rule
against naming a source, the voice reference does not change for it, and
it answers a reading of that reference against the sentence, at the place
where the maker speaks for themselves.

On 13 December 2026 (16:29Z), the draft previewed on 12 December was
chosen for publication as seen. It led with a link to the waltz on
Calx and listed seven songs from Isobar to Interval, with three ways
into the collection at the end. It supersedes the welcome of 7 December
(03:21Z), including the choice of how to describe the guard in that text.
The review rule of 7 December (00:26Z) stands. The
[render test](../tools/site/tests/render.rs) checks the song order against
the full site's Atom feed.

`site check` holds the door to one level-1 heading, the one that opens it,
and to a link to `/wheel/`. A door that opens on no heading of its own is
set under the site's name, and a site with no door's copy has a home page
of its name and a link to the Wheel's page. The home page's Markdown twin
keeps the door's words and points links to other pages at their Markdown
twins, preserving section anchors.

That the door leads to the Wheel's page, where the faces are browsed, is
the operator's decision of 6 December 2026 (17:14Z): "Explore the grimoire"
promises browsing, and the map is where the faces are browsed. It
supersedes the rule that the door's copy links the first entry, the
operator's decision of 1 December 2026. The welcome takes the place of the
door's three paragraphs and its line of three routes, "The first entry ·
The method · Approaches", the operator's decision of 3 December 2026
(13:44Z), that the door shows the live face, says what the Wheel is, and
gives the routes in. The live face stays. It also takes the place of the
text that stood beneath the door, Chora, Zoe, and the Braid and the five
domains, which is now the Philosophy page's.

## The Wheel's page

`/wheel/`, titled The Wheel, is the map of the five domains. It holds, in
order, its head, the dial of the five domains with its key, a directory of
the five zones, the links to Stations and the Thread, and the section of
the faces with no station. The directory
sets the Hub in a row of its own, and under it the four Quarters in the
Wheel's order, two across on a wide screen and one column below 721 px.
Each zone's heading is one link to its page, holding its kicker (its label
and aspect), its name, and an arrow; under it stand its theme and, in the
zone that holds it, one line, "Latest working", that links the working cast
last, its station, and its pass; then, while its sources still list them,
its anchor seeds. Where the working cast last has no station, the line opens
"Latest working at a station" and names the last that has one, and the dial's
key names the working itself. The page sets no pass, station, or face of any
zone: each is on its domain's page. The home pageeach is on its domain's page. The home page
held the map under its door until the operator's decision of 6 December
2026 (17:14Z) gave it a page of its own: it deserves one, and the welcome's
link then has a clean place to point to. The operator's decision of
8 December 2026 narrowed that page to the map of the domains, and moved the
passes and stations to the pages of their domains, since the page as it
stood was far too complicated
([ADR 0019](adr/0019-the-home-page-is-the-operator-s-welcome-and-the-wheel-and-its-ideas-have-pages-of-their-own.md)).
It stands at the head of the domains' pages, `/wheel/<name>/`, and the
Stations index and the Thread. The header marks The Wheel as current on the
Wheel's pages, including the entry of each face with a station. The footer
marks Stations and The Thread as the current page, each on its own. The entry of a face with no
station marks no item.
The Markdown twin gives the domain directory, the links to Stations and
the Thread, and the faces with no station.

`/wheel/thread/` is the Thread: every published working in the order it was
cast, each as `#<k> <Face>` with its station, or the heading of the faces
with none, and its published day. It lists published entries alone, so a
number left out is a working still being worn.

## The Philosophy page

On December 13, 2026, the operator chose an index and separate essays
because the long page was difficult to read through. This supersedes the
single page described below. The [design](superpowers/specs/2026-12-13-philosophy-pages-design.md)
and [ADR 0019](adr/0019-the-home-page-is-the-operator-s-welcome-and-the-wheel-and-its-ideas-have-pages-of-their-own.md)
record the change.

`site/copy/philosophy.md` holds the pages in reading order. Text before
the first level-1 title appears above the index at `/philosophy/`. A page
starts with `# Title {#id}`, then a blank line and its body. The
companion `site/copy/philosophy.toml` holds a table for each essay ID,
including a required plain `line` used as its subtitle. `site check`
requires the essay and table IDs to match exactly. The title is
free to change while the explicit ID keeps the address
`/philosophy/<id>/`. An ID of the form `parent/concept` gives a concept a
page under an earlier one. Level-2 and level-3 headings name sections
within one page.

Each page links to the index and its neighbors. It has its own search
record, sitemap URL, Markdown twin, and line in `llms.txt`. A glossary
term links on its first use in each essay and the glossary links back
to that essay. The first essay keeps its opening figure. The five
domains share the dial and key on `/wheel/`, followed by the eight lines.

On December 14, 2026, the operator combined the reading of Clarke and
the account of one mind with Magic as technique to keep the argument
together. Later that day they divided it into concept pages so each
idea can have its own card. The
[bookmark design](superpowers/specs/2026-12-14-philosophy-bookmarks-design.md)
records the earlier choice and its successor. Magic as technique keeps
its opening at `/philosophy/magic-as-technique/`, the address the welcome
uses in both editions. Its six former sections follow in order. The
opening and the index give each concept a visible link at its former
fragment. In a browser with scripting enabled, a moved fragment on
either page leads straight to its concept. The Markdown twins give
the corresponding links at those anchors.

The former Clarke, Engineering, and One mind pages redirect to the
opening, the sigil example, and the concept of one mind. Their
Markdown twins give the same links. The former addresses stay out of
search, the sitemap, and `llms.txt`.

### The single page before December 13, 2026

`/philosophy/` sets `site/copy/philosophy.md` under its title, Philosophy.
Its copy opens on the essay that opened the home page until 6 December
2026: three paragraphs, each beginning with an idea's name in bold: Chora,
Zoe, and the Braid. They and the paragraph after them, on what comes of
them, stand as one figure. `site check` holds this shape: the ideas are the
first three paragraphs, a paragraph follows them, and no later paragraph
opens in bold. A copy with no paragraph opening in bold is set plainly,
with no figure. The essay, up to the copy's first heading, is set in the
lead's type, as the home page set it. The rest, the discussion of magic as
technique, is set as a page of copy is, and its terms are linked at their
first use on the page.

The operator decided on 6 December 2026 (16:40Z) that the essay moves here
unchanged, since that is exactly what belongs here, and that the page also
holds a detailed discussion of magic, since the welcome's "technical
manual" then sent the reader here for the argument. The essay's closing
paragraph, on the architecture that "stands below" and the feed that
follows it, did not move: nothing stands below it here, and every page's
foot links the feed. The page is reached from the welcome, from a row in
the colophon's list, and from the sitemap, `llms.txt`, and search; it is
not in the navigation.

Each heading after the essay has an id made of its words, in lower case,
with each run of other characters made one hyphen, so that a link can land
on its section. The welcome's "practical magic" leads to
`#magic-as-technique`. That section takes up the reading of Clarke's
law from the welcome of 6 December 2026, with
the maker's account of magic as a psychological technology that gives no
power, the operator's decision of 6 December 2026 (21:26Z). Reason
(theirs): the welcome names a mechanism, and the page as approved said the
practice rests on none; set as the maker's account, the two pages agree,
and the link lands where its thought goes on. The site still claims no
effect for any face.

A paragraph whose lines end in a backslash, CommonMark's hard break, is
set as a block of lines. Each line starts at the block's left edge; a line
too long for the measure turns under itself, indented. The essay's five
domains are set this way, in eight lines. The
[design system](../design/README.md#a-block-of-lines) gives the markup and
the component that sets it. The page's Markdown twin carries its copy as
written, with the backslashes kept.

## An entry

The Wheel is a sequence of stations. A station is one place in it, with its
archetype under its tradition's name and its number, as № 6 Vyāna, and it
holds the watch faces cast there: one, or after a return to the station,
several. Each face is a working of its own, the whole act from its
formulation to its publication, and is kept under `faces/<face>/`. Its
entry is its page on the site, `/entries/<face>/`, kept in `entries/<face>/`.

Two numbers stand beside a working, and they are two things. `№ <n>` is its
station's place on the **Map**, the order of the stations, counted from 0
through `site/wheel/`; it moves when the Map does. `#<k>` is the working's
own number in the **Thread**, the order of casting, counted from 1; it is
given once and never changes, and a face with no station has one as every
working does. An address carries neither, so that nothing the Map does moves
a page. This is the operator's decision of 16 December 2026, recorded in
[ADR 0034](adr/0034-the-map-and-the-thread-are-separate.md). It supersedes
the entry's number and address of
[ADR 0005](adr/0005-entries-are-numbered-in-the-wheel-s-order-from-zero.md),
by which an entry bore its station's number, kept here as history. Reason:
the structure is what the engineering builds on, and an address or a
working's name must hold as the Map moves.
[Former addresses](#former-addresses) gives how the old ones still lead here.

A station that holds more than one face holds a chord: its faces, taken
together in the order they were cast, with no root and no rank among them.
[The Wheel's domains](#the-wheels-domains) gives how a station lists its
faces. A working may also be a song cast later for a face
that is closed, with no face of its own;
[A working that answers a face](#a-working-that-answers-a-face) gives what
differs for it.

An entry's head opens with its place breadcrumb, linking the domain and
pass.
Below it, `.station-id` sets `№ <n> · <Station>`, with the station's name linking to
its station page, or to its domain ledger anchor where it has no account,
and `.working-id` sets the working's `#<k>`. The face's name alone is the
`h1`. The layout is the operator's decision of 2026-12-08,
recorded in
[ADR 0018](adr/0018-an-entry-leads-with-its-art-and-its-text-opens-with-the-lyrics.md).
It supersedes the separate number line and the station's name at the end
of the breadcrumb, kept here as history. Reason: the earlier layout made
the number read as the face's rather than the station's. The link to the
station page
follows the navigation decision of 2026-12-15 in
[ADR 0027](adr/0027-best-practice-navigation-in-the-header-and-footer-is-the-top-priority.md).
The twin opens with `# <Face>`, gives the working's `#<k>` on a line of its
own, and gives the station in its place line, linked to the station twin
where it has one. A face with
no station has no station line, and its breadcrumb leads to
`/wheel/#station-not-yet-known`.

An entry holds:

- `entry.toml`, the fixed facts:

  ```toml
  thread = 2                 # its number in the Thread, given once
  name = "Panthera"          # the face's name, as its manifest gives it
  line = "The strength of a tiger in midstride."
  face = "panthera"          # or `answers`, for a working that answers a face
  published = 2026-11-30     # the day the entry goes up
  tags = ["condition:bracing", "state:vitality"]  # optional: the operator's tags
  corrected = 2026-12-03     # optional: the day it was last corrected or passed again
  ```

  `line` describes this particular working in one short phrase of plain
  text. The operator chose it on December 14, 2026, so a card can
  introduce the working even to someone who has never heard its song.

  `corrected` is set when a published entry's text or tags are corrected,
  or when the entry is passed again against the voice, to the day the
  change goes live, by
  [Correcting a published entry](new-entry.md#correcting-a-published-entry)
  or
  [Passing a published entry again against the voice](new-entry.md#passing-a-published-entry-again-against-the-voice);
  an entry neither corrected nor passed again has none. No page shows it. The feed reads it
  for the item's `<updated>`, and the sitemap for the entry's `<lastmod>`
  ([The two orders](#the-two-orders)). `site check` refuses one that is not
  a day alone or is earlier than `published`.

  A tag is a facet and a value, `facet:value`. The facets are five:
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

  No tag says which force a working works by, and no station states one.
  `site check` refuses a tag under `direction`, `strand`, or `track`. The
  operator's decision of 2026-12-05 (17:35Z), recorded in
  [ADR 0017](adr/0017-whether-a-working-clears-or-charges-is-said-once-by-the-strand-it-stands-in.md),
  ended the `direction` facet: a hand-typed tag beside the Wheel's structure
  could only agree with it or be wrong, and Nadir's `direction:clearing` was
  wrong. The station then said a working's force, by its strand and later
  its track, until the operator's decision of 2026-12-25 took the tracks off
  the stations
  ([ADR 0035](adr/0035-passes-follow-their-traditions-native-sequence-across-three-tracks.md#amendment-of-2026-12-26)).
  Reason: the operator doubts that the assignment holds.

  A word of a value that the site shows otherwise than it is written has a
  line in `site/tags.toml`, under `[shown]`: the word as written and the
  form shown, as `spare = "Spare"` or `vayus = "vāyus"`. The tag keeps the
  word as written in `entry.toml` and in its address; every page, twin, feed
  label and search result shows the form. The line is added with the first
  tag that holds the word and removed with the last: `site check` refuses a
  word no tag in use holds. A whole value whose hyphen is its own takes a
  line of its own, as `non-attachment = "non-attachment"`, so that it is not
  shown as two words.
  An entry links no page of its face in Pujie's library, and `site check`
  refuses a `library` key: the face's place in the repository is its one
  link, and the Installation page gives the search that finds every face in
  Pujie's app. This is the operator's decision of 2026-12-20 (11:33Z),
  superseding the per-face `library` address of the sigil-library design
  ([ADR 0042](adr/0042-the-faces-are-found-in-pujie-s-library-by-one-search.md)).

- one Markdown file for each section the entry holds, from this list, in
  this order: `function.md`, `synthesis.md`, `formulation.md` (a
  block quote that opens it is the working's statement, set under the art
  as Statement of intent), `crafting.md`, `reflections.md`, `field-notes.md`.
  An entry holds only the sections the operator chooses to publish: a
  section it does not hold has no file, and the page leaves no gap.
  `crafting.md`, the Morphology, is held in the source alone, and no
  surface shows it
  ([The Morphology stays in the source](#the-morphology-stays-in-the-source)).
  The Markdown of a section the page shows is text alone:
  no raw HTML and no images.

  The page leads with its art. In its source, and on one column, an entry's
  page holds the head, then the art, then the text. The art is the face,
  drawn live, and under it the song where the entry has one
  ([A song](#a-song)). The text opens with the lyrics where the entry gives
  them; then come the entry's facts, as one block: the chord where its
  station holds one, the face's data, the tags, and the Share key; then the
  sections in the order of the list above, from what can be checked to what
  was only observed, each open under its heading and anchor: Function and
  role, Operational synthesis, Formulation, Reflections, and Field notes.
  The Morphology stood between the Formulation and the Reflections until
  the operator's decision of 2026-12-16, which takes it off every surface
  ([The Morphology stays in the source](#the-morphology-stays-in-the-source)). On a wide screen the art stands in a column of its own, to the
  left, and is held in view while the text scrolls; the head and the text
  stand beside it. Every entry has this one layout: an entry without a song
  has its face alone in the art, and its text opens with its facts.

  This is the operator's decision of 2026-12-05 (17:48Z, with its principles
  agreed at 17:52Z), recorded in
  [ADR 0018](adr/0018-an-entry-leads-with-its-art-and-its-text-opens-with-the-lyrics.md):
  the songs are strong enough that a page should lead with what was crafted,
  the watch face and the music. On one column the whole head stands first and
  the art follows it, by their decision of the same day (18:43Z): that the
  art leads never meant that it replaces the page's header. The facts stand
  after the lyrics because the order after the lyrics still runs from what
  can be checked, and the face's data, its code and its prayer's hash, is
  the most checkable thing an entry holds. The data's last line leads to the
  face's place on the Installation page; no package is offered
  ([ADR 0043](adr/0043-the-faces-packages-are-not-published.md)).

  The facts carry a heading, Facts, that no page shows. It names the block
  for a reader who moves by headings, so that the two lists stand under
  neither the Lyrics nor the chord, whose label on an entry's page is a label
  and no heading. The face's data and the tags are two lists with one label
  column.

  The operator's decision of 2026-12-06 supersedes the placements above:
  the wide page's left column holds the head, face, song and lyrics,
  statement, facts through Share, and published date; the right holds the
  standfirst and six prose sections, ending with the path. Reason: to keep
  the focus on the song and to keep the sides as near in balance as is
  natural. Neither column stays in view while the other scrolls. On one
  column the reading order is the head, face, song and lyrics, statement,
  standfirst and prose, facts, date, and path. The lyrics keep their heading
  and anchor, but the heading is out of sight. The earlier account above
  is kept as history; [ADR 0018](adr/0018-an-entry-leads-with-its-art-and-its-text-opens-with-the-lyrics.md)
  records the amendment.

  On 2026-12-07 at 00:00Z the operator superseded the hidden Facts heading
  and the chord's paragraph label with the page's ordinary ruled sections
  and small capitalized `h2.label` headings. Reason: the left column now
  reads well, and its lower half should use the format the page already
  has, instead of devices of its own. Chord at `#chord` has its own heading;
  Metadata at `#metadata` heads the face's data and tags, whose label column
  stays shared. Share follows unchanged. A hairline precedes the published
  date. The new headings have the sections' self-links. Missing content
  has no section, heading, or divider, and the remaining dividers stand
  singly. The 2026-12-06 placement and reading order remain in force.

  The order of the six sections is the operator's decision of 2026-12-03
  (14:12Z), recorded in
  [ADR 0016](adr/0016-an-entry-proceeds-from-what-can-be-checked-to-what-was-observed-and-nothing-on-the-site-is-folded.md):
  a field study is ordered so, the object identified and placed, described,
  and compared with its neighbors, and the observer's own account last, as the
  most qualified layer of the record, and the order is the one most fitting to
  an anthropologist and to the stance. It supersedes the operator's decision of 2026-12-02, that an
  entry leads with the experience. Under it the page set, after the face and
  its data, the chord and the tags, and then the sections, with the Song
  after Function and role; the decision of 2026-12-05 supersedes those
  places and keeps the six sections' order. `SECTIONS` in
  `tools/site/src/source.rs` sets the order of the six, so a section is
  placed and named by its file. It was said here that `SECTIONS` alone sets
  the order of the page, the twin, and the feed, which was loose as to the
  Song: the song and its lyrics stand before the six on all three, each
  renderer says so plainly, and a test holds the three to one order.

  The statement was first set in the head: where `formulation.md` opened
  with a block quote, the head set it, verbatim and whole, between two fine
  rules, after the station's line and before the day published. A later
  block quote was never taken, and with no `formulation.md`, or one that
  opened otherwise, the head had none. It linked no term, was left out of
  search, and was set once more in the Formulation. This is the earlier
  account, kept as history beside the amendments below.

  The decision of 2026-12-06 moves that first statement under the lyrics,
  as recorded above. The operator's decision of 2026-12-07 at 00:00Z
  supersedes its paired rules there, for the same reason as the other
  left-column changes: one `.section` hairline and the heading Statement
  of intent at `#statement-of-intent` now precede the quotation, which
  stays in capitals. The heading is an `h2.label` with the sections'
  self-link. With no opening quotation there is no statement section or
  divider. At that amendment the extraction of the quote, its words, its
  exclusion from search, and its place in the Formulation remained as
  before; the decision of 2026-12-08 below supersedes the last two. The
  twin and feed also name it Statement of intent,
  keeping their existing order. Neither has a Facts heading to rename:
  the twin keeps its compact head list, including place and date, and the
  feed omits the list. Neither gains a Metadata heading.

  On 2026-12-08 the operator decided that Formulation is set without its
  opening statement. Reason: the left column already presents the
  Statement of intent cleanly, so repeating it in Formulation is redundant.
  This supersedes the repetition described above on the HTML page, in the
  twin, and in the feed. `formulation.md` keeps the opening quote as the
  statement's one source; all three renderers set Formulation from the
  commentary after it. A later quote stays in the commentary, with its
  usual paired rules. With no opening quote, the Formulation is set whole;
  with only an opening quote, the statement is set and no Formulation
  section, heading, or anchor is emitted. Every published Formulation has
  commentary, so every published `#formulation` anchor stays.

  The statement's earlier exclusion from search depended on Formulation
  holding its words. The same change supersedes that exclusion: search
  now reads the statement once, from under the art, in the page's reading
  order. The statement still links no term, and the station line and
  section labels remain outside the search text.
  [ADR 0018](adr/0018-an-entry-leads-with-its-art-and-its-text-opens-with-the-lyrics.md)
  records the amendment and keeps the earlier decisions beside it.

  Nothing is folded. No page of the site renders a `<details>` element: every
  section stands open, in full, as a page of a book holds all of its text.
  This is the operator's decision of 2026-12-03 (14:12Z, reasons at 14:21Z):
  the folds were easy to miss altogether, a grimoire and an anthropological
  field report can be complex and detailed, so the site may be as complex and
  detailed as it has to be, and content is edited until it is fit to show,
  never folded away. It supersedes two decisions, the operator's of
  2026-12-02, that four of the sections stand under one closed disclosure,
  Provenance, and the operator's of 2026-12-01, that the list under the
  Morphology's item "Horological Transmutation" is folded; the last clause of
  the reason of the second, that no field note becomes testimony, stands. A
  list that reads badly on a small screen is mended by editing it.

  The Morphology's lists stood open: under "Symbolic Reduction", under
  "Horological Transmutation", and, for an entry with a song, under "Sonic
  Transmutation" ([The song's making](#the-songs-making) gives it), and
  `site check` and the unit tests held the two groups' names. The
  operator's decision of 2026-12-16 takes the Morphology off every surface,
  and the rule and its check go with it
  ([The Morphology stays in the source](#the-morphology-stays-in-the-source)).

  A link to a section, as `/entries/unison/#formulation`, arrives by the
  browser alone. `site/unfold.js`, the script that opened a closed disclosure
  for a link, was the operator's decision of 2026-12-02, and the decision of
  2026-12-03 supersedes it: the script is removed with the disclosures.

  The twin and the feed give the statement as a block quote, then
  the Song and Lyrics where present. The
  remaining sections follow in the order of the list, each under its
  heading. The twin sets the entry's facts as one list in its head, before
  the statement, as it has since it was first written, and the feed carries
  none: under the lyrics, a list with no heading of its own would read, to an
  agent, as part of the song. That the Song stands after Function and role
  is superseded by the decision of 2026-12-05. The line that named the
  sections of the closed disclosure, the
  operator's decision of 2026-12-02, is removed from both, by the decision of
  2026-12-03. A feed item's content opens with the chord's line where it has
  one. An item's `id` and `published` stay fixed. Its content and
  `updated` follow its entry ([The two orders](#the-two-orders)).
  Search is one record for the entry. It holds the song's title and
  credit, its lyrics, the Statement of intent, and the rendered prose
  sections in the page's order. The statement enters
  once from under the art, and Formulation contributes its commentary. The earlier rule,
  that the head's statement was left out because Formulation held it, is
  superseded by the decision of 2026-12-08 above. The station line, section
  labels, and facts remain outside the search text.

  A section writes no link to the site's own pages: the render makes them,
  so that every entry links alike and its words stay the draft's. On the
  entry's page, the first use of a glossary term's form links to the term,
  the first use of a station's name, as `site/wheel/` writes it, to the
  station's place on its domain's page, and the first use of an entry's name
  to the entry, so that a face's notes that name another face link to it; a
  later use, in the same section or another, does not. With nothing folded
  there is no region to count apart, so each links at its first use on the
  page. The lyrics take no automatic links. A term there still gets its first link in the prose.
  The facts stand before the sections, so a term that the chord's label
  or the data list links is not linked again in a section. The operator's rule of 2026-12-01 and 2026-12-02,
  that the open page,
  the closed disclosure, and each fold within it count on their own, so that
  a use in one is no first use for another, is superseded by the decision of
  2026-12-03. A name matches whole and as written, case and diacritics and
  all, so a draft names a station as the Wheel does (`Samāna`, `Prāṇa`) and a
  face by its name (`Athanor`). Automatic links in the prose skip the
  entry and its own station, and names shared by two stations. A name
  that is also a term's form links to the term.

- `song.md`, optionally where the entry has a song: its words or wordless
  vocalise, as Markdown text. It stands beside a `[song]` table in `entry.toml`, and
  [A song](#a-song) gives both.

`entry.toml` holds the fields above, the fields for workings under
[Destination metadata](#destination-metadata), and the `[song]` table of
[A song](#a-song). `site check` refuses a field or a file outside those lists.

An entry's `thread` is its working's number in the Thread, which the circle
gives when the working is first cast, whatever is published before it. An
entry's folder bears its face's name, or its own name where the working
answers a face, and `site check` refuses a folder that does not, a `thread`
below 1, and two entries of one `thread`. A number that no entry holds is a
notice, since a working is cast before it is published, and some are never
published.

A working at a station is named `№ <n> <Station> · #<k> <Face>`, as
`№ 1 Strength · #14 Marrow`, whether its station holds one face or a chord,
and a working with no station `#<k> <Face>`, as `#10 Unison`. The form holds
on tag pages, Installation, Approaches, entry titles and their search
titles, full-screen page titles and headings, feed titles, and `llms.txt`,
in HTML and text. Where a page already names the station, as a tag's row, a
domain's ledger, or a station's page does, the station keeps its `№ <n>` and
each face stands beside its own `#<k>`. In the Thread, `#<k> <Face>` leads.
Prose names a working by its name alone. This is the operator's decision of
2026-12-16
([ADR 0034](adr/0034-the-map-and-the-thread-are-separate.md)). It supersedes
the name `№ <n> <Station> · <Face>` and a face with no station named alone,
the operator's decision of 2026-12-08, recorded in
[ADR 0008](adr/0008-a-station-of-the-wheel-holds-its-faces-as-a-chord.md),
which itself superseded `№ <n> <Face>`; its reason, that the number must not
read as the face's when it is the station's, holds, and is why the two
numbers have two signs. The station's layout, one cell for every station on
a domain's page, is described below.

A station's number is written nowhere: it is the station's place in the
files of `site/wheel/`, read in their order, each file's passes and each
pass's stations as they stand. The Map's sequence is settled there, at the
operator's word.

A station stands on its domain's page under its slug, its name in lower case
without its diacritics, as `#sunnata`, and its page has the same slug in its
address. Where two stations of the Wheel bear one name, the later carries a
`slug` of its own in the source: the Hub's sixth pass has a Viriya, at
`viriya-bala`, as its third has, at `viriya`. `site check` refuses a slug
that two stations share, on whatever pages they stand.

Its prayer joins the Escape Wheel in the same change:

```sh
h=$(sha256sum faces/panthera/face/watchface.xml | cut -d' ' -f1)
cp faces/panthera/face/watchface.xml "wheel/$h.xml"
printf '%s  %s\n' "$h" "Panthera" >> wheel/manifest
```

The manifest lists the prayers in [the Wheel's order](#the-two-orders), one
per face, under the face's name: by the station's number, and at one
station in the order its faces were cast. A chord's prayers so stand on
adjacent lines and turn on consecutive beats, each the bytes of its own
face; nothing else in the manifest marks the chord. The append above serves
a face at a new station, the last; a face cast at a station that already
holds one takes its line after that station's earlier faces, placed by
hand, since Prayer Wheel's `add` appends and its README gives the edit by
hand as the way to order a manifest. The prayers of the faces with no
station stand last, after every station's, in the order `apart.toml` lists
them, so a face published at a station takes its line before theirs, also
by hand. Every later prayer's number, its
line's position, then moves by one, which nothing reads but Prayer Wheel's
own log.
`target/bin/site check` proves all of this.

### The Morphology stays in the source

An entry's Morphology, its `crafting.md`, is kept in the source and shown
on no surface: not on the entry's page, in its Markdown twin, in the feed,
or in search, which reads the page. This is the operator's decision of
2026-12-16 (11:12Z), with their reason: the section is very long and adds
nothing for the reader, and it draws the eye from what matters on each page.

The file stays the record of the working's making, as the circle
(the session in which the maker and the agents work together) writes
it: the Engine, the Symbolic Reduction, the Horological Transmutation, and,
for an entry with a song, the Sonic Transmutation joined into it from
`song-crafting.md`. The craft reads the earlier makings there, in the
circle's checkout of this repository at
`.agents/escapewheel.org/entries/<face>/crafting.md`, where it read them
from the published entries before. Whether the circle keeps writing a
Morphology is not part of this decision.

`source::RECORD` names the section, and `Entry::shown` gives every other
section an entry holds, which the page, the twin and the feed render in
the order of the list above. The page holds no `#crafting` anchor. The rules
that held the published section go with it: the Engine's link to the Method
page and its check, the Sonic Transmutation that a song's entry had to hold,
the voice's check, and the check that the Markdown is text alone. A
`crafting.md` is still a file an entry may hold.

It supersedes the published half of the operator's decisions of 2026-12-02
(05:39Z), that the record shows the face's and the song's makings side by
side ([The song's making](#the-songs-making)), and of 2026-12-03, that the
Morphology's lists stand open on the page; and the rewrite of every
published Morphology to be short and pithy, which the
[wheel-page design](superpowers/specs/2026-12-08-wheel-page-design.md) set
on 2026-12-08. The record half of the decision of 2026-12-02 stands: later
songs read the earlier songs' sound, now from `crafting.md`.
[ADR 0031](adr/0031-an-entry-s-morphology-stays-in-its-source-and-no-surface-shows-it.md)
records the decision.

### A face's own page

Each entry whose face is kept has a page at `/faces/<face>/`, the address
under which the face's tree is already served; the render writes its
`index.html` beside the tree, and no other file of the tree changes. The
page holds the face and almost nothing else: the face alone and live, drawn
by `face.js` as it is on every page, on the dial's black to the window's
edges, as large as the window allows: the lesser of its width and its
height less the line's (`min(100vw, 100dvh - var(--line))`, where `--line`
is the line's height), and the lesser of its width and its whole height in
full-screen (`min(100vw, 100dvh)`), with no
bezel, no minute track, no header, no footer, and no frame. Under the dial
stands one quiet line in the site's mono: `№ <n> <Station> · <Face>`, or
the face's name alone where it has no station, as a link to its entry and
the page's one `<h1>`; the control of its two forms;
and a Full screen key, which `site/alone.js` shows only where the browser
has full-screen, and which asks the browser for it. In full-screen the line
is not shown, by the stylesheet alone (`design/components/89-alone.css`),
and leaving full-screen brings it back. The script also asks the browser to
keep the screen awake while the page is shown, and asks again each time it
is shown again, since a browser drops the hold when the page is hidden;
where the browser cannot hold the screen, nothing is said and nothing else
changes. A tablet left standing would otherwise go dark in a minute.

The page holds no text of its own, so its head points to where the text is.
Its title is `№ <n> <Station> · <Face> · escapewheel.org`, or
`<Face> · escapewheel.org` for a face with no station, by the numbering
decision of 2026-12-08 above. This supersedes the line and title's earlier
`№ <n> <Face>` form, kept here as history. Its description is
`<Name>, alone and live, drawn from its code.`; it names its entry as
canonical and the entry's Markdown twin as its text alternate; its `og:*`
and `twitter:card` are the entry's, its share card the entry's card; and
`<meta name="robots" content="noindex">` asks search engines not to list
it. It is in neither the sitemap nor the search index and has no twin, since
a view that holds none of the site's text has none to give an agent.

The entry's data list carries the page as a row, `Full screen`, whose value
links `escapewheel.org/faces/<face>/`, the origin shown as typed without its
scheme; the entry's twin carries the same row.

### A song

An entry may carry a song. An entry without one is the same page with one
work: its face stands alone in the art. (It was said here that an entry
without a song is as it always was, when the song was a section added to an
unchanged page; the one layout of 2026-12-05 supersedes that.) A song is an
MP3 kept outside this repository and named by its own bytes
([ADR 0011](adr/0011-a-song-s-audio-is-kept-outside-the-repository-and-named-by-its-bytes.md)),
so the entry holds its title, its credit, and the file's hash and size, and
the site derives where the file is served.

**The format.** `entry.toml` holds a `[song]` table, and `song.md` beside it
holds its words or wordless vocalise, where supplied:

```toml
[song]
title = "…"        # the song's title, as shown
credit = "…"       # optional: the credit line, one line of text
sha256 = "…"       # the SHA-256 of the audio file, 64 lowercase hex digits
bytes = 5812345    # the audio file's size
```

A wordless song made under the mark has a `song.md`: its open-vowel lines
as sent, line by line and stanza by stanza. This is the operator's decision
of 2026-12-07 at 04:52Z. Reason: wordless songs remain, and every song
carries the whole wish; the rule rests on lines that listening cannot
establish. The accepted cost is a page of vowels. This supersedes the rule
that a wordless song has no lyric file. Earlier wordless songs keep none,
and `song.md` remains optional. A `song.md` with no `[song]` is refused.
The lyrics are Markdown text: a blank line ends a stanza, and each line of a stanza is kept as written, with no break of its own to add.

**The address.** `site/site.toml` holds `audio`, a path under the site's own
origin, as `audio = "/audio"`. A song is served at the audio path, its
`sha256`, and `.mp3`, as `/audio/<sha256>.mp3`; the address is derived and
never written in an entry. The path begins with one `/`, does not end in one,
holds no `..`, `?`, `#`, or `:`, and begins with no directory or file the
render writes at the top of the site (`/feed.xml` and `/index.html` among
them), and the render writes nothing under it. WeForge's own server places,
serves, and backs up the files; those are weforge-infra's and not this
repository's. A file at an address never changes, so a corrected song is a new
address.

The same settings file names the host-served [statistics files](#statistics)
with `counts = "/counts"`.

**The page.** The song stands in two places, by the operator's decision of
2026-12-05
([ADR 0018](adr/0018-an-entry-leads-with-its-art-and-its-text-opens-with-the-lyrics.md)).
Its block stands in the entry's art, under the dial: a region named Song,
headed by the song's title under the anchor `#song`, with an
`<audio controls preload="none">` that fetches nothing until it is played
and is named by the title, and the credit set as a note where the entry
gives one. Its lyrics, where supplied, open the entry's text: a section,
Lyrics, under the anchor `#lyrics`, open, in a
`<div class="lyrics">`. The lyrics link no term, since verse is not prose,
and neither do the title and the credit; all three are in the entry's search
text. A song without `song.md` has `#song` and no `#lyrics`; vowel lines
create the same Lyrics section as words.

Under the credit stands "Next song" with the title of the next song in the
Wheel's order, a link to where it plays. It passes over the faces that have
no song. The last song has none after it, and a face with no station
neither has the link nor is led to by it. A visitor who starts with the
first song can so hear the songs of the stationed faces in order, which the
path at the page's foot, from face to face, does not give. It is
navigation, so it is in neither the search text nor the feed; the twin
gives it after the audio's link.

A link to `#song` arrives where the song plays. Where the art's column is
held in view, the song is already on the first screen, and the link leaves
the page where it opens. Under the dial the forms' control keeps its room
while it is hidden, so that the song does not move when the face is drawn
and the control shows.

The song was one section, Song, after Function and role and before
Operational synthesis, under the anchor `#song`, holding the title, the
audio, the credit, and the lyrics, by the design of 2026-12-02 and the
decision of 2026-12-03; the decision of 2026-12-05 supersedes its place and
keeps its anchor, which still leads to the song. The lyrics were
set in a closed disclosure, labeled Lyrics, and before the closed disclosure
that held the sections after it, by the design of 2026-12-02; the operator's
decision of 2026-12-03, that nothing on the site is folded, supersedes both.

After the statement, the twin carries `## Song`, the title, the credit, and
the link "The audio, as MP3" (a draft of the words, the operator's to change
on the live site), and then `## Lyrics` and the lyrics, open, before the
sections; the feed's item carries the same, with the audio control at its
whole address and an enclosure of type `audio/mpeg` and the file's size. In
both, the Song's heading is the word, with the title under it, where the
page's block is headed by the title itself: a reader of Markdown or of a
feed has no dial above the title to say what it is the title of.

#### The song's making

An entry with a song holds, in its Morphology, three groups: the Symbolic
Reduction, which the face and the song share; the Horological
Transmutation, the face's making; and the Sonic Transmutation, the song's.
This is the operator's decision of 2026-12-02 (05:39Z), with their reason:
the face and the song are two renderings of one sigil, from one reduction,
so the record shows both makings side by side, and later songs read the
earlier songs' sound from the published entries. The reason named them two
sigils when it was given; the operator's decision of 2026-12-06 names the
face and the song one sigil, rendered as each, since both point to the same
idea, and the reason is given here in its words. The group is a top-level
item of the Morphology's list named "Sonic Transmutation", with a list under
it, beside "Horological Transmutation"; its place among the three is the
text's.

On the page the list under each of the two Transmutations stands open, under
its group's name, as the list under the Symbolic Reduction does, and the
search text keeps the words of all three. The lists were each set in a fold of
their own, closed, under one line that named its items, the Horological
Transmutation's since 2026-12-01 and the Sonic Transmutation's by the design
of 2026-12-02; the operator's decision of 2026-12-03, that nothing on the
site is folded, supersedes both. The twin and the feed carry them as the page
does. An entry without a song holds neither the song's block nor a Sonic
Transmutation.

The operator's decision of 2026-12-16 takes the Morphology off every
surface ([The Morphology stays in the source](#the-morphology-stays-in-the-source)).
It supersedes the published half of the decisions of 2026-12-02 and
2026-12-03 above: the three groups stand side by side in `crafting.md`
still, and the circle still writes the song's group there, but no page,
twin, feed or search shows them. The record half stands: the craft reads
the earlier songs' sound from `crafting.md` in its checkout of this
repository, in place of the published entries.

#### What `site check` and the commands prove

`target/bin/site check` refuses:

- a `[song]` with an empty title, a title or credit of more than one line, a
  hash that is not 64 lowercase hex digits, or a size of 0 or above 20 MiB;
- a `song.md` with no `[song]`, and a `song.md` that renders no verse,
  whether words or vowel lines; blank files and invisible Markdown fail;
- an audio file anywhere under `entries/`, by its extension (`.mp3`, `.m4a`,
  `.aac`, `.ogg`, `.oga`, `.opus`, `.flac`, `.wav`, `.aif`, `.aiff`) or by
  an MP3 or ID3 start; and
- an audio setting that is not a path of the form above.

It refused an entry with a `[song]` whose Morphology did not hold a Sonic
Transmutation with its list, once, and an entry with no `[song]` whose
Morphology held one, so that every published song said how it was made.
The rule held the page, and the operator's decision of 2026-12-16, that no
surface shows the Morphology, removes it
([The Morphology stays in the source](#the-morphology-stays-in-the-source)).

Before a file is placed, `target/bin/site song <file>` reads an MP3 that is
in no repository, by the rule the host holds at its own door, so that a file
the site passes is one the host takes. It refuses a file larger than 20 MiB
(20,971,520 bytes: eight minutes at an MP3's highest rate, 320 kbit/s, is
about 18.3 MiB); a file that carries an ID3 tag or an APE tag, naming the
tag and how it is stripped
(`ffmpeg -i <in> -map_metadata -1 -id3v2_version 0 -write_id3v1 0 -c:a copy <out>`);
and any file that is not a bare MP3, which is MPEG audio Layer III frames
from its first byte to its last and nothing else, each frame's header read
and its length followed to where the next begins. A file it accepts, it
describes in three lines, the first two for `entry.toml` and the third for
the placing:

```text
sha256 = "<64 hex digits>"
bytes = <n>
place it at /audio/<sha256>.mp3, under the site's origin
```

`target/bin/site song --served <entry>` fetches the entry's song from the
live site and compares its hash and size with the entry's, saying which
differs, for the day the file is placed. Both forms exit 1 with a reason
when they refuse.

A song is placed first and its entry published after. `site publish` asks
the live site, for each entry with a song, one `HEAD` of its address, and
refuses to publish unless each answers 200 with a `Content-Length` equal to
the entry's `bytes`; where no entry has a song it asks nothing.

### A working that answers a face

A song cast later for a closed face is a working of its own, as
[ADR 0047](adr/0047-a-song-may-answer-a-closed-face-as-a-working-of-its-own.md)
decides. Its entry is `entries/<name>/`: the song's title as a directory
(lowercase, "&" written "and", the letters' marks dropped, and each other
run of characters that are not letters or digits one hyphen). An address
holds the letters `a` to `z`, digits, and hyphens alone, so a title that
gives another letter is refused. Its `entry.toml` holds `answers`, the face's directory under `faces/`, in place
of `face`, and a `thread` of its own:

```toml
thread = 40                  # its own number in the Thread
name = "…"                   # the song's title
line = "…"
answers = "salt-and-void"
published = 2026-12-26
tags = ["…"]                 # the answered entry's
[song]
title = "…"
sha256 = "…"
bytes = 5812345
```

Beside it stand `song.md`, `crafting.md`, and `field-notes.md`, and no other
section: its statement of intent is the answered entry's. `site check`
refuses one that breaks these, that lacks its `[song]`, whose name is a
face's, or whose face has no entry, has a song of its own, or is answered
already, and one cast or published before the entry it answers.

Its page is the song, then a section, Answers, with the answered face small
and linked, then the lyrics, that face's statement, the Field notes, the
tags, and Share. It is listed wherever a working is, at its face's place and
pictured by that face, and on a domain's page, a station's page, and the
apart section it stands under the face. The Thread gives it a row of its own,
by its number, with its face's station, and the dial's hand points at that
station while it is the latest working cast at one. It is in no count of
faces, chord, casting order, manifest, or page about a face's code, and on
neither the walk of previous and next nor the walk of songs; its own "Next
song" is the one its face's place gives. The answered entry's page, twin, and
feed item are the same byte for byte as without it, and its name links no
word of the site's prose.

## The Wheel's domains

The Wheel is five domains: the Hub at the center, and the Quarters East,
South, West, and North round it. Each is one file,
`site/wheel/<n>-<name>.toml`, numbered from 0 with no gap; the first is the
center. The Wheel's page's dial and its directory of the zones, and each
domain's page, `/wheel/<name>/`, are drawn from these files, so filling a domain needs no
change to the renderer or the stylesheet.

- **A Quarter not yet worked out** holds its `label`, `name`, `element`,
  `hour`, and `theme`, and its anchor seeds, each a `[[seed]]` with a `name`
  and, where it has one, a `line`. A seed has no number. Its page shows
  those and the layers of `site/wheel/layers.toml`, which every Quarter
  shares, with the layers' `pending` line, and the dial shows a lozenge for
  each seed.
- **A Quarter that is reached** gains its passes as the Hub has them. A pass
  is one `[[pass]]` table, and its stations follow it, each a
  `[[pass.station]]`, in the sequence their tradition gives them.

  ```toml
  [[pass]]
  name = "Pass 1 · The breath"
  tradition = "The tradition the pass follows"   # optional
  text = "The pass's own line, in Markdown."     # optional
  sign = "Lineage · {}"       # optional: what a card names under a station

  [[pass.station]]
  name = "A first station"
  line = "One plain line on what it holds."
  faces = ["first-cast", "cast-on-return"]   # its faces, first cast first

  [[pass.station]]
  name = "A second"
  ```

  The Hub's first pass is the apex, `apex = true`. It opens with a pair,
  Banishing and Strength, and stations may follow the pair. The operator
  decided this on 2026-12-23: an integration of a group of stations is a
  station of its own, and the first closes this pair. Reason: each group of
  stations is a complete small working, and such a station gathers what is
  already there. It supersedes an apex of two stations and no more. The
  numbers of the stations follow from where they stand, so a station added or
  moved moves the numbers after it, and nothing else.

  A station takes its pass's `sign` where it gives none of its own. One that
  is not of the pass's lineage gives its own, and `sign = "{}"` names the
  station alone, with no lineage.

  The Quarter's page then shows each pass as a ledger, and drops the
  `pending` line. The directory on the Wheel's page shows nothing of the
  pass: it stays on the Quarter's page alone. The dial shows a tick for
  each of the Quarter's stations in place of its lozenges. Its seeds stay on
  its page and the directory until they are taken out of its file.
- **A telling** is `site/wheel/<n>-<name>.md`. A part may have none.

A pass is shown as a ledger: one list of its stations in the Map's order,
the apex as any other. Until the operator's decision of 2026-12-25 a ledger
had a column to each of three tracks
([ADR 0035](adr/0035-passes-follow-their-traditions-native-sequence-across-three-tracks.md#amendment-of-2026-12-26)).
The dial's form is in the design,
[The dial](superpowers/specs/2026-11-25-sigil-library-design.md#the-dial).

### Station pages and card data

When the Wheel has station pages, its own page and the footer lead to
Stations at `/wheel/stations/`.
The index reserves `/wheel/stations/` among the Wheel's routes and lists
station pages by number in the Wheel's sequence. Each
station page links to the index and to its neighbors in that sequence,
including across passes and domains. Each previous or next link appears
when there is a neighboring page in that direction.

A station's slug gives its card ID and its address
`/wheel/stations/<slug>/`. Its `caption` is the short description used on
its cards, in its search result, and on a page with a short account. Its `line` still describes the station in the
domain ledger and on the pages of its workings. Its `text` is the page's
own: a [primer](#a-stations-primer), or a short account in Markdown set under
the caption. The station page links back to the station's
anchor on its domain page. The domain keeps that anchor and links the
station name to its page.
The browser title and search result include the number so stations
with the same name can be told apart. The page heading and card keep
the name from the record, and the caption gives it context.
Each station's published workings are linked in casting order, and a
working links back to its station. Both editions follow these routes.
A record without a `caption` uses its `line` for the station page and card.
A record without an account has its place in the domain ledger. The
station path follows the pages that exist, and a working at a station
without an account keeps its ledger link.

A Quarter's file keeps its card `line` alongside its `theme`. Its
telling in `site/wheel/<n>-<name>.md` holds the fuller account. The anchor
seeds keep their places on the Quarter page and their own anchors.
Each uses `source = { cite = "Passage", url = "https://…" }` to link a
public source beside its line. Station and Quarter copy links the
glossary where it takes up a term and cites the passage it draws on.

#### A station's primer

A `text` that opens with the station's name as a level-1 heading is a primer,
and the page is that text
([ADR 0049](adr/0049-a-station-s-page-is-its-primer-and-a-harmonic-s-address-is-its-name.md)).
The operator locks it, so it goes whole and unchanged into the `text` of the
station's table in `site/wheel/<n>-<domain>.toml`, between `'''` lines, in
place of the short account. The station keeps its `line` and `caption`, and one
that has neither needs one of them, since its cards show it. No other source and
no code changes. Its form:

```markdown
# <the station's name>

*№ <its number> · <its place>*

**<what the station does, in a sentence>**

## <n> · <a harmonic's name>

> <the harmonic's wish, on one line>

<the passage, with a link to its source>

## Workings

- [#<k> <Face>](/entries/<face>/)

## Sources
```

- The title is the text's first line and the station's `name` letter for
  letter. The title and the line of place are one line each, with a blank line
  after. The page leads the line of place to the station's place on its domain's
  page, and `site check` refuses a number that is not the station's.
- A harmonic's address is its name without the number, as
  `/wheel/stations/banishing/#a-fortified-circle`, so its heading is written
  with the number, a space, `·`, a space, and the name. Every other section has
  the address of its heading. The twin gives each above its heading. `site
  check` refuses an address that would open with a number or hold more than
  plain letters, and `site render` refuses two alike on the page.
- A working at the station that the text does not link by its address
  `/entries/<face>/`, or whose answering song it does not, follows the text in a
  list of the site's own.
- The page adds no glossary link to it, so a primer writes each link it is to
  have, as `[baseline vacuity](/glossary/#baseline-vacuity)`.

If a check refuses a word of a locked text, the text stays as it is and the
refusal goes to the operator.

### Destination metadata

The welcome, page descriptions, and `llms.txt` read from the same
checked destination records. A working uses its face, a station
its slug, a domain its slug, and a Philosophy essay its manuscript
ID. The welcome's `quarter` rows select the four Quarters.

| Destination | File | Compact phrase |
| --- | --- | --- |
| Working | `entries/<face>/entry.toml` | `line` |
| Station with an account | Its station table in `site/wheel/` | `caption`, or `line` if absent |
| Hub or Quarter | Its domain's TOML in `site/wheel/` | `line`, or `theme` if absent |
| Philosophy essay | Its ID table in `site/copy/philosophy.toml` | Required `line` |

The compact phrase says what the destination is in a few words. What the
destination states beyond it is held as **claims**, each with its stance and
what it rests on
([ADR 0033](adr/0033-a-destination-s-metadata-is-claims-indexed-by-the-wheel-s-own-lenses.md)).
A destination with no claim is valid, and shows its compact phrase alone.

#### Claims

| Destination | Claim table | Its source table |
| --- | --- | --- |
| Working | `[[claim]]` | `[claim.source]` |
| Station | `[[pass.station.claim]]`, under its station | `[pass.station.claim.source]` |
| Hub or Quarter | `[[claim]]` | `[claim.source]` |
| Philosophy essay | `[["<id>".claim]]`, the ID quoted where it holds a slash | `["<id>".claim.source]` |

```toml
[[claim]]
stance = "takes"           # takes | extends | sets-aside | figures
text = "…"                 # one line of plain text, at most 280 characters
terms = ["Pācaka pitta"]   # optional: canonical names from site/glossary.toml
lenses = ["parting"]       # optional: ids from site/lenses.toml

[claim.source]             # optional: a one-off citation
cite = "…"
at = "…"
url = "https://…"          # optional; left out for a work in print alone
```

A claim takes these keys, `own`, `form`, and no other. `own` and `form` are
`true` or absent. A claim's stance says how the destination stands to what
the claim states, and sets what the claim rests on:

| Stance | What it states | What it rests on |
| --- | --- | --- |
| `takes` | What a tradition or a cited text says, which the destination rests on | At least one term, or a source. It takes no `own`, and names no term the site marks as its own |
| `extends` | The Wheel's own assertion: a term or a source carried past its tradition, a crossing between two traditions, or a term of the Wheel's own developed | `own = true`, with any terms and source it names |
| `sets-aside` | A term or a comparison the destination refuses or distinguishes itself from | A term, a source, or `own = true`, one or more of them |
| `figures` | A concrete touchstone, as a noun phrase: a mechanism of the dial, a figure of the song, a scene | No term, and exactly one of `form = true` (a working's alone, borne out by the face's code or the song's recording), `own = true`, or a source |

A `takes` claim stays under the glossary's guard. Each lens on it is a lens
of a sealed `[[term.claim]]` of a term it names, so a `takes` claim that
rests on a source alone carries none. Its text says only what the
definitions and sealed claims of its terms say, and what its own source says
where it gives one. What the Wheel adds is a separate `extends` claim. The
[glossary pass](#the-glossary-pass) reads every `takes` claim before its
patch: a claim has no seal, so a `takes` claim not yet read stays out of the
file, and a change to a published one's `text` or `terms` has it read again.
A claim of another stance may carry any lens the file holds, since it says
that it is the Wheel's own or a touchstone. A claim inherits no lens from
its terms: it lists its own.

A claim rests on the face, the recording, text that the destination's own
page shows, a cited text, a sealed term, or the Wheel's own word, marked
`own`. Three kinds of material stay out of every claim, quoted or
paraphrased: an entry's `crafting.md`
([ADR 0031](adr/0031-an-entry-s-morphology-stays-in-its-source-and-no-surface-shows-it.md)),
the former practice text kept in the repository's history
([ADR 0032](adr/0032-cognitive-instructions-are-removed-from-published-pages.md)),
and `field-notes.md`. A fact of form is checked against the code or the
recording, and the claim's wording is its own.

The drafting rules:

- **A tradition's statement has its first home on a term.** A statement that
  more than one destination could take up is written on a sealed `[[term]]`
  before any destination takes it. A claim's own source is for a one-off
  passage or a print citation that the destination's shown prose already
  cites.
- **The shared method is named where it is developed.** A term of the method
  or of the Wheel's own structure is named only where the destination
  develops it in particular.
- **A substantive claim reads alone.** It is one complete declarative
  sentence that can follow the compact phrase. It names the thing in plain
  words first and the tradition's term after. It opens with what it is
  about, since its stance is a field. It repeats nothing the card shows
  already, and it holds no word that points to another claim, since a claim
  can be set alone.
- **The first substantive claim is the lead.** `takes`, `extends`, and
  `sets-aside` claims are substantive.
- A claim names no other destination. A claim and an
  [insight](#the-insights) do not say one sentence twice: the second reader of
  the insights pass compares each record with the claims at the same
  destinations. No two claims of one destination have the same stance and text,
  and no claim names a lens or a term twice.

#### What is computed

Nothing computed is stored. Each check and render reads it from the claims:

- **Concepts** are the distinct terms that the `takes` and `extends` claims
  name, in the order the claims first use them.
- **Lineages** are the source lineages of those terms, in glossary order. A
  `sets-aside` claim adds neither a concept nor a lineage. Where a working
  has concepts and every term its claims name resolves, a difference
  between their lineages and its `lineage:` tags appears as a notice.
- **Lenses** are the distinct lenses of the `takes`, `extends`, and
  `figures` claims. A lens on a `sets-aside` claim joins the destination to
  nothing.

The description of a station, a domain, or an essay, the body of every card,
and every listing in `llms.txt` are the compact phrase followed by the lead
claim, or the compact phrase alone. The two are joined by one space, with a
full stop supplied where the compact phrase closes on no full stop,
question mark, or quotation mark. A working's page description uses its
station's introduction or, for a face with no station, the `line` from its
`apart.toml` record. Page subtitles use compact phrases, and the station
ledger keeps its own `line`. A claim makes no glossary link. A station
without an account has its claims checked while its page and index entry
are absent; it is no destination, so it stands in no report or notice.

#### Operations, gaps, and notices

A pass can name its tradition's `operations`, a list of canonical glossary
names, as the pass of alchemy names Solve and Coagula. `site check` refuses a
name the glossary lacks, and any on the apex, and reports a notice for each
other pass that names none and for each operation that has no lineage.

`site/concept-gaps.toml`, which is optional, keeps what a drafter needed
and could not yet reference. Each `[[gap]]` has a `kind`, the exact `path`
of the destination it was needed for, and a plain `candidate`:

| `kind` | What is missing |
| --- | --- |
| `concept` | A term the glossary lacks |
| `lens` | A lens no sealed source yet states |
| `split` | A member of a family that needs a term of its own |

A valid gap is a notice until a glossary pass writes what it asks for and
the destination's claim takes it up. `site check` also
reports, without refusing, a lens that fewer than two destinations carry, a
lens that more than a quarter of the destinations with claims carry once
twenty have claims, and a claim's source that stands on two
or more destinations. `target/bin/site lenses [<id>]`
([The commands](#the-commands)) prints what each lens joins.

`site check` checks all supplied metadata, including records absent from the
welcome. Text is plain NFC on one nonempty line. A claim's `text` holds at
most 280 characters. A song's optional `style` holds at most 48 characters
and describes the finished recording.

A new working's `line` and claims are made in its crafting, by the
[craft's placement reference](../craft/skills/archetypal-invocation/references/placement.md).
The [entry routine](new-entry.md#5-write-the-entry) carries them and gives
the glossary step.

### A station's faces

A station's `faces` lists the faces cast there by their directories under
`faces/`, first cast first; a station that holds none has no `faces`. A
face joins the list in the change that publishes its entry, and never
before ([new-entry.md](new-entry.md) gives the step), so no face's name
reaches these public sources while it is still being worn. A face cast at
a return goes after the faces of the station's earlier castings. The list
is the one record of the order of a station's faces, and it follows their
numbers in the Thread: `site check` refuses a list that does not. A face's
published day need not follow its casting.
No source ranks one face of a station above another, or roots one in
another, and an [insight](#the-insights) may say what each face holds beside
its siblings.

A face belongs at a station when to wear it is to wear the station: it
holds the station's one archetype. All the faces of a station pass that
test, which is why they are siblings, none ranks above another, and any one
stands for all.

Each face keeps its own entry, and its Field notes with it. The notes are
the station's in meaning: what is observed while wearing any face of a
station is observed of the station, and it stands in the entry of the
face worn when it was observed. Nothing is put back into an earlier
casting's entry, and an entry without Field notes is no gap where a
sibling holds them. This is the operator's decision of 5 December 2026,
recorded in
[ADR 0013](adr/0013-a-face-of-the-wheel-is-a-sibling-at-its-station-or-has-no-station-yet.md).

`site check` holds every face entry's face to exactly one naming, by a station
or by `apart.toml` ([A face with no station](#a-face-with-no-station)). It
refuses a named face with no entry in `entries/`, a face entry whose face
neither names, and a face named twice: by one station, by two, by a
station and `apart.toml`, or twice in `apart.toml`.

Wherever a station stands, its faces stand together, in casting order and
at one size: as one cell, the same for a station that holds no face, one, or
a chord, on its domain's page, in a pass's ledger, under the station's
anchor. The cell's head holds the station's number, whether or not it holds
a face, and its name; then the station's line,
and under it each face, in casting order, as its dial linked for a pointer
over the face's own `#<k>` and name, which is the link a keyboard meets. A station with no face
yet is named in quiet ink. No station is marked as the next: "Coming soon",
which the first station after the last with a face carried, is removed by the
operator's decision of 2026-12-16
([ADR 0034](adr/0034-the-map-and-the-thread-are-separate.md)), since the
Map is no frontier. On the entry of each face of a chord, the chord stands as
the chord, at the head of the entry's facts, where the page's own face is
the one face that is no link. (The chord stood under the face's data until
the decision of 2026-12-05, which sets it first among the facts, so that
the two lists after it share one label column.) A station with one face is
shown as before chords
existed. The dial draws one tick for a station, made once it holds a
face, and beside the tick of a station that holds a chord, a small mark
of its own, which the key names while the figure holds one.
[ADR 0008](adr/0008-a-station-of-the-wheel-holds-its-faces-as-a-chord.md)
records the decision.

### The insights

An insight tells how faces, stations, or passes stand to each other, which no
one working shows. Each is one record, `site/insights/<id>.toml`
([ADR 0048](adr/0048-an-insight-of-the-wheel-s-workings-is-a-record-of-its-own-shown-where-its-stations-stand.md)),
whose id, lowercase words of `a` to `z` joined by hyphens, is its anchor. The id
has no digit, since a number of the Map can move. This made-up one names
stations by the slug that [An entry](#an-entry) gives:

```toml
about = ["alder", "birch"]  # the stations it is about, each by its slug
raised = "brine"            # the casting whose formulation raised it, by its face's directory under faces/
on = 2027-01-10             # the day it entered the site, with no time
statement = "The faces of Alder and Birch keep one horizon line between them."
text = "Ember and Brine set their horizons at one height, and neither says so."  # the evidence
rests = ["ember", "brine"]  # the castings the present words rest on
test = "A third face at either station that sets its horizon elsewhere would go against it."
borne_out = [{ by = "lantern", how = "making" }]  # optional: castings that have borne these words out; how: making or wear
# reworded_after = "moth"   # optional: the casting its words were last changed after

# One that did not hold has only about, raised, on, and this table. Its text says what was
# proposed and what went against it, the making too where one did. The render names the raising
# casting, and for a wear adds a sentence linking the Field notes of the casting that went against it.
# [not_held]
# text = "A shared horizon line between Alder and Birch was proposed; Kiln sets its horizon elsewhere."
# against = { by = "kiln", how = "making" }  # optional: the casting that went against it
```

New words take `reworded_after` and drop `borne_out`. The **standing** is never
typed: `not_held` means it did not hold, a casting in `borne_out` that it is
held, and otherwise it is untested. Its **home** follows from `about`:

| `about` holds | Home, and where on its page |
| --- | --- |
| one station | the station's page, after Workings |
| stations of one pass | the domain's page, after that pass's stations |
| stations of several passes of one domain | the domain's page, before the passes and their index |
| stations of several domains | `/wheel/`, last |

An insight about a whole pass or domain names every station of it in `about`,
so that each station's page points to it. A station's page also links each
insight about it that stands and is told elsewhere. A home orders by `on`, then
id, with those that did not hold last, under **Raised and not held**.
`site check` refuses:

- a file there not so named, an unknown, missing, or surplus key (an empty
  `borne_out` is never surplus), and an `on` with a time;
- a `statement` that is not one line of plain NFC text, 1 to 160 characters,
  with no control character and no space at either end;
- a `text`, `test`, or `not_held.text` with no words or over 120, 40, or 60
  (runs between white space in the source, so a lone mark counts), a second
  paragraph in either of the last two, and in any of the three, anything but
  paragraphs, emphasis, and `[words](address)` links, the words holding a letter
  or a digit, the address a path from the site's root ending in `/` before any
  fragment, with no query, or another site's `https` address;
- a break of [the voice](#the-voice) in those four fields, or in the tool's
  fixed lines under the Insights heading and over a station's pointers;
- an `about` or `rests` that is empty or names one twice, a slug no station
  has, and a single station with no page;
- a casting that is no published entry's face, and a `wear` of a face whose
  entry has no Field notes;
- in `borne_out`, a casting named twice, also in `rests`, `raised`, or
  `reworded_after`, or cast, by the order of a station's `faces`, before the
  `raised` or `reworded_after` casting at the same station.

The render refuses a broken link or fragment within the site (outside the paths
where the host serves audio and counts), a repeated `id` on a page, and an
offer's checkout off that offer's page and twin. It tries no outside address. The
glossary links and counts terms in `text`, `test`, and `not_held.text` as in
any page text, and none in a statement.

### A face with no station

A face of the Wheel is at a station, or it is of the Wheel with no station
yet: it was made as part of the Wheel, and where it stands in the Wheel is
not known. There is no third state, and no face is superseded, set back, or
kept as an earlier version of another. Unison is the first such face.
[ADR 0013](adr/0013-a-face-of-the-wheel-is-a-sibling-at-its-station-or-has-no-station-yet.md)
records the decision.

`site/wheel/apart.toml` lists the faces with no station, beside the
domains' files, and stays one of the Wheel's sources:

```toml
heading = "Station not yet known"

[[face]]
face = "unison"
cast_at = "vyana"
line = "The five sheaths ringing as one bell."
text = "Unison was cast for Vyāna and proved to work something other than its station. …"
note = "Cast on 29 November 2026 for Vyāna (then № 9). … Its station in the Wheel is not yet known."
```

- `heading` heads the section under the directory of the zones, and is the place the entry of
  such a face links up to.
- `face` is the face's directory under `faces/`, as in a station's list.
- `cast_at` is the slug of the station it was cast for. It is a record, and
  no page reads it as the face's place.
- `line` stands where a station's line would: as the entry's standfirst and
  the description a shared link shows. Its earlier place in the head is
  superseded by the entry placement of 2026-12-06 recorded above.
- `text` is the face's sentence in that section.
- `note` is the dated note after the standfirst, before the prose sections.
  Its earlier place directly under the head is superseded by the same
  decision of 2026-12-06.

The heading and the three texts are copy, in Markdown, and the operator's to
change. `text` and `note` take the Markdown and the links a pass's own text
takes, by the page's one rule of first use, and `line` is set as a
station's line is. A Wheel with no such face has no such file, or one with
no `[[face]]`, and then no page shows the section. `site check` holds that
`cast_at` is the slug of a station, and that
the file has a `heading` and each face a `line`, a `text`, and a `note`,
each of at least one word, whenever it lists a face.

The site states three things of such a face and nothing more: that it is of
the Wheel, where it was cast, and that its station is not yet known. It has
what every face has: its name, its number in the Thread, statement, code,
release, prayer, published
day, entry, and tags. It has no station's number, no domain, and no pass,
takes no beat of the Braid, and no source says how it stands to
any other face. The state has no name, on the site or in the glossary,
since a name would say more than is known.

On the Wheel's page it stands under the directory of the zones, after the
last domain and outside the heading that counts the domains, in a section
with an anchor of its own: the heading, and then each face's sentence and
its face, drawn live at the size of a station's small faces over its `#<k>`
and name, leading to its entry. The dial draws nothing for it, since any mark on the figure is a
position. The station it was cast at shows only its own faces and says
nothing of it. Its entry's head links up to the section by its heading
and shows the face's `#<k>` and name; the face's `line` and `note`
stand before the prose sections as described above. Its foot row leads
back to the Wheel and names no previous or next; and its title and card name
it `#<k> <Face>`. Everything else on the entry is as on any. The door, where it shows
such a face, names it with no station. A tag's page, the Installation page, the
Approaches page, `llms.txt`, and the sitemap set it after the faces with
stations; the Wheel's page's twin gives the section after
the domains, and the entry's twin gives the heading and the note. Its feed
item is titled `#<k> <Face>`, and its categories hold no domain.

A face with no station may later be found to belong at a station, which may
be one the Wheel has not yet reached. That is a change of its own, designed
when it comes, and under it the face's address and its number in the Thread
stay, since neither holds a station.

### The two orders

The site sets faces in two orders, and each serves its own pages. A third,
the Thread, orders its own page alone, `/wheel/thread/`.

- **The Wheel's order** is the station's number, then casting order, and
  after every face that has a station, the faces with none, in the order
  `apart.toml` lists them. It orders every ledger, a domain's
  page, a tag's page, the Installation page, the Approaches page, the
  twins, `llms.txt`, the sitemap, and the Escape Wheel's manifest. It is
  never sorted by name or by day.
- **The path of previous and next** runs through the faces that have
  stations alone, in the Wheel's order. A face with no station is off it:
  its entry names no previous or next, and no entry names it as either.
- A working that answers a face takes that face's place in every listing,
  after the face, and stands off the path as
  [A working that answers a face](#a-working-that-answers-a-face) gives.
- **Publication's order** is the published day, then the number in the
  Thread. It orders the
  feed, the newest first, and picks the door's face, the newest published,
  which may be a face with no station.

The dial's key and the Wheel's page name the latest working: the published
working cast last, by its number in the Thread, whatever its station and
its published day. The dial's hand points at the station of the last cast
that has one, since a face with no station has no place on the figure. This
is the operator's decision of 2026-12-16
([ADR 0034](adr/0034-the-map-and-the-thread-are-separate.md)). It supersedes
the frontier, the highest-numbered station that holds a face, at which the
hand, the key's line, and "Coming soon" stood. Reason: once a return to an
earlier station is an ordinary casting, the last cast is what a reader can
follow, and the highest station says nothing of it.

A feed item follows its own entry, and nothing else moves it. Its `id` and
its `<published>` never change: `<published>` is the face's published day
with the entry's `thread` counted as seconds from midnight, or, for an entry
that has a [former address](#former-addresses), the station's number in it. Its content is its
entry's sections as they stand. `published` supplies the sitemap's
`<lastmod>` and the day of the item's `<updated>`, made into an instant
the same way. A later `corrected` date supplies both instead. Nothing
published after an item moves it. The feed's own `<updated>` is the latest
instant any item bears. Two items may bear one
instant, as two entries that once shared a number, published or corrected on
one day, do;
the feed's order never reads `<updated>`, and the instant's form is not
changed to part them, since any other form would move the instants already
syndicated. A second correction on the day of the first does not move
`<updated>` again.

A face published at a station that already held one opens its item with a
line naming its chord. A change of arrangement, as a new order of an
entry's sections, is not a correction and moves no `<updated>`.
Adding claims or a song style to a published entry keeps its feed item and
its dates. Correct a false claim by the
[entry correction routine](new-entry.md#correcting-a-published-entry).

### What follows a change here

`target/bin/site check` proves these files. Some effects of a change reach
beyond that check.

- A station added before the Wheel's last moves the `№ <n>` of every station
  after it, wherever a page shows one. No address, folder, or `#<k>` moves.
  Prose that states a station's number has to be read again, which is why an
  entry's prose states none
  ([ADR 0036](adr/0036-published-entries-are-revised-under-change-warrant.md)).
- A station whose name changes changes its slug, and so its page's address.
  Give it its former slug as its `slug` to keep the address.
- A domain added or taken away changes what the Philosophy page's copy
  says, `site/copy/philosophy.md`, which names the five domains and the
  four Quarters in words.
- The layers' `title` in `layers.toml` states how many there are.
- A page whose address changes begins its counts again under the new
  address. The server keys the counts by page address. The pages that moved
  at the cutover are the exception: Statistics adds each one's counts under
  its former address to its own.

### Former addresses

Until the Map and the Thread were parted, an entry's address held its
station's number and its face, as `/entries/9-unison/`, a station's page was
at its number, as `/wheel/stations/9/`, and a pass of the Hub was at the id
its name then gave. `site/redirects.toml` lists each with what it leads to:
an `[[entry]]` by its directory, with the `legacy_seq` its feed item keeps and
the `card` it was last shared with there, a `[[station]]` by its slug, and a
`[[fragment]]`, an old id on a domain's page, by the id of the pass that took
its place.

At each former address the render writes a page that leads on to the present
one: by a small script, `site/redirect.js`, which keeps the bookmark the
address was opened with, and without scripts by the page's own refresh. It
names the present page as its canonical address, asks not to be indexed, and
stands in no search record, sitemap, or list. Its Markdown twin is a link to
the present twin. An old id stays on its domain's page, beside the pass that
took its place, and the id of a page's old row in Statistics stays in its row.
An entry's present share card is also served under the old card's name, so
that a page shared before the cutover keeps its picture.

An entry's feed item keeps its former address as its `<id>`, so that a feed
reader that already showed it does not show it again, and links the present
one. An entry first published since the cutover has its present address as
its `<id>`.

The list is closed: a page published since has an address that nothing in the
Map moves. `site check` refuses a line that leads to no published page, an
address listed twice or held by a page, a card not named by its bytes, a former
id its page still has, and one that leads to anything but a pass.

## The colophon

`/colophon/` opens, under its title, with the dedication in
`site/copy/dedication.md`, set apart from the copy in `site/copy/colophon.md`
as a book's dedication stands on a page of its own. The dedication is one
paragraph that links nothing, including glossary terms, and stands on no
other page. Its component, `design/components/62-dedication.css`, sets it
centered and italic, with space above and below and balanced line breaks;
the specimen shows it. The colophon's Markdown twin carries the dedication
first, under its title, followed by a blank line and the copy. A site with
no dedication file, or with an empty one, has none. `site check` holds a
dedication to one paragraph with no heading, link, or raw HTML.

On 17 December 2026 (16:34Z), the operator revoked the decision of
3 December 2026 (14:40Z) that made the dedication the site's only homage
to E.J. Gold. The earlier decision fit the site when made. The site has
grown since then, and Gold's teaching bears directly on it.

The site treats his teaching as it treats every other lineage. It quotes
his own writings word for word, cites the source passage, and declares
the Wheel's borrowing under the voice's clauses on
[traditions](../craft/voice/voice.md#5-what-a-tradition-says-is-the-traditions),
[sources](../craft/voice/voice.md#8-everything-rests-on-something), and
[borrowing](../craft/voice/voice.md#9-borrowing-is-declared).

**Historical record of 3 December 2026**

> The operator's decision of 3 December 2026 (14:34Z) is that the homage to
> E.J. Gold is one line of gratitude, in the manner of a book's dedication,
> neither specific nor detailed: nothing on the Wheel comes specifically or
> directly from him; what is his is its spirit. At 14:40Z, the operator
> decided that the dedication stands alone, superseding the homage in four
> places of 2 December 2026: no correspondences with his teaching, no line on
> the home page, and no glossary entry for him. The rest of the colophon
> stands as it is. The line and its place are those the operator approved
> on 3 December 2026.

On 12 December 2026 (07:51Z), the operator approved the removal of the
colophon's whole sentence on other hosts, cookies, and analytics. Its last
clause stops being true when the server begins counting requests.
The [statistics design](superpowers/specs/2026-12-12-wheel-statistics-design.md)
calls for the Statistics page to say what is counted.

## Consent and privacy banners

On 3 December 2026 (03:32Z), the operator decided that the site never
shows a consent or privacy banner because it should not put off the
people who come to it. The
[bridges design](superpowers/specs/2026-12-02-bridges-structure-design.md#the-operators-decisions)
records the decision.

## The Installation page

`/install/` tells a reader how a face reaches a watch of their own: by the
public library of Pujie, whose app the faces are made in, where a search in
that app for pentaxis93, the faces' maker there, leads to the profile that
lists every face, and a search for a face's name finds that face. No face is
linked there one by one
([ADR 0042](adr/0042-the-faces-are-found-in-pujie-s-library-by-one-search.md)). The page names
Pujie, as the maker of that app, the keeper of the library, and the signer of
the packages. The colophon names the app as well, as Pujie Watch Faces,
where it speaks of the style atlas, and any page may name it where that
helps the reader
([ADR 0041](adr/0041-pujie-may-be-named-wherever-it-helps-the-reader.md)). It offers no
package: the packages are Pujie's, built by its app and signed with its key,
and since 2026-12-20 neither the site nor the repository keeps one
([ADR 0043](adr/0043-the-faces-packages-are-not-published.md)). Its design, with the
operator's decisions behind it, is
[docs/superpowers/specs/2026-12-01-install-page-design.md](superpowers/specs/2026-12-01-install-page-design.md).

The page has three parts. Its copy is `site/copy/install.md`, the
operator's to change, and holds no number and no name of a data source.
Under it the render computes two lists from the faces' manifests and code,
in `tools/site/src/package.rs`:

- **Every package:** what the listed packages require of a watch and their
  format, and that a package holds no code, declares no permission, and is
  signed by Pujie. `face-unpack` read these from each package when it kept
  the face, refused a package of which any is untrue, and wrote the level,
  the format and the signer into the face's manifest, where the page reads
  them ([face-code.md](face-code.md#the-kept-face)). A line that two
  packages declare differently leaves this list and stands with each face.
- **The faces:** each entry whose face is kept, in number order, with what
  its code reads.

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
- **A record the page cannot state:** a manifest whose signer is not
  Pujie, or whose level or format is missing. `face-unpack` writes neither
  of a package that is not a face alone: one whose manifest holds an
  element Android does not allow a Watch Face Push package, that does not
  declare `hasCode="false"`, that holds a file other than a face's XML,
  images and fonts, or whose certificates bear another name than Pujie's.
  Nothing here is fixed in the site: the package is not one the page
  describes, and the question goes to the operator.
- **A package in a face's folder.** The repository keeps none, so
  `face-unpack check`, which `site check` runs on every kept face, names
  one there as extra.

The page gives no steps for putting a package on a watch by hand.

## The Approaches page

`/approaches/` gathers the ways to have a face of the Wheel: on any screen,
as a prayer wheel, and on a watch. The welcome's third way in, "Open a
face full-screen", leads to it. It was the page the door's line of links
led to, beside the first entry and the method: "The first entry · The
method · Approaches". Approaches joined that line by the operator's
decision of 03:31Z on 2 December 2026, which the site's design of
25 November records beside the door's first line; the method joined it
with the door's text of 3 December 2026 (14:26Z), so the routes include the
page that explains a working. The operator's welcome of 6 December 2026
took the line's place.

The page has two parts. Its copy is `site/copy/approaches.md`, the
operator's to change: the faces' own addresses, the prayer wheel, and the
route to a watch, which links the Installation page. Under it the render
computes the list of faces, in `tools/site/src/render.rs`: each entry whose
face is kept, in the Wheel's order, headed as the Installation page heads it
and linked to the face's own address, `/faces/<face>/`. A new entry joins the
list with no other change.

`target/bin/site check` guards the copy's one quotation, the sentence of Lama
Zopa Rinpoche on prayer wheels, word for word against the sentence read at its
source on 2 December 2026. A change to the quotation changes `QUOTATION` in
`tools/site/src/check.rs` with it, after reading the source again. The
quotation's link and Prayer Wheel's link are not checked by the site: after
`site publish`, open both on the live page and see that they answer.

The page is listed as a page of text is: it has a twin at
`/approaches/index.md`, a line in `llms.txt` and in the sitemap after
Installation's, a record in the search index, and a row in the colophon's list
and its twin.

The [navigation goal](adr/0027-best-practice-navigation-in-the-header-and-footer-is-the-top-priority.md)
governs the links within pages and in the header and footer. The current
header links to The Wheel, Glossary, Statistics, and Search. The footer maps
the site from every page that has one, in five groups named by what a reader
is after: Wheel (the Wheel, Stations, and the domains), Learn (Philosophy,
The method, Glossary, and, where the site has them, the Library and
[Research](#research)), Use (Approaches and Installation), Explore
(Search, and Tags when the tags index is present), and Site (Colophon,
Statistics, [The First Turn's page](#the-first-turns-page) where the site has
it, and Source, which leads to the site's repository on WeForge). Under the map,
the footer's last line holds the license, which links to the colophon for
its terms, and the Feed link. The footer carries no count and no line of the
site's own: what it holds is the project's to judge by convention (the
operator's decision of 2026-12-19, recorded in ADR 0027). The
welcome and the pages' own links give readers more specific routes.

## Statistics

`/statistics/` explains what the server counts and shows rotations and
witnesses for the site and for each page. The render writes the page list
and each row's `id`. The home row is `page-home`. Other rows start with
`page-`, followed by the page path without its outer slashes and with its
inner slashes replaced by hyphens. The list follows sitemap order, with
counted pages outside the sitemap at the end. Old Philosophy addresses
that redirect to essays are left out of the generated list. If the
counts file contains an address outside the list, the script adds a row
labeled with that address.

`site/statistics.js` fills the tables from the public JSON. A page and its
Markdown twin contribute to the same row. For an entry with a kept face,
the row also includes the face's own address.

The host serves `pages.json`, `site.json`, and `index.md` under the
`counts` path in `site/site.toml`, normally `/counts`. The site render
leaves that path to the host. The Statistics twin and the page link to the
hosted data, including its Markdown rendition. The
[statistics design](superpowers/specs/2026-12-12-wheel-statistics-design.md#the-contract)
sets the routes, data shape, and caching.

The browser tests serve a shared fixture from `tools/frames/fixtures/counts/`.
weforge-infra holds the same three files at
`os/guest/pages/statistics/tests/fixture/`. The digest lists live in
`tools/site/tests/counts_fixture.rs` here and
`os/guest/pages/statistics/tests/count.rs` there. Change both copies and
both digest lists together when the contract's example changes.

The public counts begin at zero on one UTC day after country collection
is verified. The Statistics page is published once the counts have begun.
[ADR 0028](adr/0028-the-site-s-statistics-are-drawn-from-its-own-server-s-requests-and-identify-no-visitor.md)
records the decision and its reason.

## Guided Practice

The optional `[course]` table in `site/site.toml` names the course's separate
HTTPS origin and its highest prepared lesson row. The site reserves `course`
for the course origin and links to the neutral rows from Statistics and its
twin. See [the course counts procedure](course-counts.md) for anchors and
activation order.

The site renders `/practice/` and its Markdown twin when `site/copy/practice.md`
and `[practice]` are present, with a matching link in Approaches. The offer
lists sign-in and help and carries checkout links when both destinations and
the reviewed terms are configured. The course service, database, and private
lessons are independent of this render. The [course procedure](course.md)
covers opening, pausing, and withdrawing the offer.

## The First Turn's page

`/first-turn/` offers the kit that [starter-kit.md](starter-kit.md) releases.
The operator chose on 17 December 2026 that a visitor exploring the site finds
it: Approaches links it, as do the colophon, the footer's Site group on every
page but the home page, `/llms.txt`, Search, the sitemap, and Statistics. The
home page and the header carry no link to it.

The site has the page when both of these are present:

- `site/copy/first-turn.md`, the page's copy, held as other pages' copy is,
  which places the purchase link and words it.
- `[first_turn]` in `site/site.toml`:

  ```toml
  [first_turn]
  title = "The First Turn"
  description = "..."  # for a search result, a shared link, and /llms.txt
  checkout = "https://..."  # the merchant's checkout link; left out to pause
  ```

The copy writes its purchase link as `[words](/first-turn/checkout)`, and the
render puts `checkout` there, with no referrer, so the address is set in one
place. Otherwise the copy links only within the site, by path, or to a
`mailto:` address. The output check holds each offer's checkout, by its host
and path, to that offer's own page and twin.

**Activation** is one change: the copy, the settings, and Approaches, whose
listener's paragraph then links `/first-turn/` in place of the merchant's
link. **Pause** buying by leaving out `checkout`: the purchase link reads as
its words. A checkout session already open can still take payment
([what the sandbox showed](starter-kit.md#what-the-sandbox-showed)).
**Withdraw** the page by removing its copy, its `[first_turn]` table, and the
link in Approaches together. [starter-kit.md](starter-kit.md) gives the check
of the live checkout.

## The method page and the Engine link

The operator's decision of 2026-12-16 takes the Morphology, which holds
the Engine item, off every surface
([The Morphology stays in the source](#the-morphology-stays-in-the-source)).
The Method page keeps its sections and anchors. The Engine's link, the
check of its name against the Method page, `tools/site/src/method.rs`, and
the glossary's Engine and Morphology terms go with the section; the page
no longer says that an entry records its reduction, its Engine or its
rule. What follows records the link as it stood.

The page's rows of letters and numbers turn under themselves where they
are wider than the text. The page holds each letter to its number, and the
dot after it, by no-break spaces, so that no pair is split; the twin keeps
the plain spaces of the copy.

`site/copy/method.md` gives the shared rule and the two operations once,
describes the face and song as renderings of the same mark, then gives
each method its own section. The stable headings and anchors
are Spare Direct at `/method/#spare-direct` and The letter wheel at
`/method/#the-letter-wheel`. Station pages are to link into Finding the
harmonics, at `/method/#finding-the-harmonics` and at its headings from
What a harmonic is on, so a change to one of those headings moves an
address they hold. The renderer gives the copy's level-2 and
level-3 headings the same anchors from their words as Philosophy's. Its
Markdown twin keeps those headings. Copy may hold
external `https` and `http` source links: the Markdown check permits these,
`mailto`, and site links, while refusing unsafe schemes, raw HTML, and
images. The lineage is sourced on this page, with its quotations linked.

The operator decided on 2026-12-07 at 04:52Z that entries under the mark
name `Spare Direct, letter wheel`, with the wording proposed for them and
open to their later correction. Earlier entries keep `Spare Direct`.
Reason: the engine distinguishes the transformations. Their intent is that
each method has its own section and the Engine item leads to it.
[ADR 0022](adr/0022-each-method-has-a-section-and-an-entrys-engine-links-to-it.md)
records this published form.

In the Morphology's top-level `Engine:` item, the site links the method's
plain name, matching `Spare Direct, letter wheel` before `Spare Direct`.
The latter also covers the earliest entry's `Spare Direct on a verbless
archetype`. Only the method's name takes the link; the draft's words,
punctuation, qualifiers, and launch stay as written. `tools/site/src/method.rs`
is the single mapping used by the render and check. An Engine item whose
name is unknown, already linked, or not plain text is refused, as is one
whose method has no corresponding level-2 heading on the Method page.
An absent Engine item remains outside this check; no new arithmetic check
of either Symbolic Reduction is imposed.

The generated method link takes precedence over glossary linking at that
name alone. It is an ordinary link, not a glossary use: it neither nests
another link nor consumes the glossary's first use. A later prose use can
therefore link once to the short glossary definition. The Engine label,
launch, and surrounding terms follow the usual glossary rule. The twin
carries the generated Markdown link and rewrites its destination to
`/method/index.md#…`; the feed takes the same linked HTML and makes the
address absolute. Search continues to read the entry's source text.

Under the letter wheel, Symbolic Reduction gives the statement, then the
two clauses with their kept letters and positions. It gives no core
payload, full unique set, or consonant and vowel counts. Each
Transmutation's Parametric encoding states its own rule, reading and
carrier, enough to work again from the mark, including the origin,
direction, scale, and treatment of the formula. Each takes every wish
position in order and carries the formula whole, in a stated part, or by
its count. A song's rule is given as made and names any departure of the
recording. Other facts of sound still rest on the recording. Earlier
entries keep their counts and their prose.

## The glossary

The site's own terms Spare Direct and Letter wheel each give a short definition
and link to their section of the Method page. The latter's forms include
`Spare Direct, letter wheel`, `letter wheel`, and `Letter wheel`; longest
matching keeps the full name from linking its Spare Direct prefix. There
is no form `mark` or `the mark`: those phrases also name the site's logo.
The method defines the reduction's mark in context. The lineage's rose
and planetary tables are sourced on the Method page, with no new lineage
term in the glossary.

`site/glossary.toml` is the one home of every term the glossary defines, and
the one record of every source its definitions rest on. The render links the
first use of a term's form on each page to the term's definition, and no
later use on that page; each definition in the glossary links the terms it
uses on its own, at the first use of each within it. This is the operator's
decision of 2026-12-01, by their account of the cross-linking discipline,
and it supersedes the rule of the first use in each section. A page has no
fold, so it counts no region apart: a term links at its first use on the
page. The operator's decision of 2026-12-01, that a fold links its terms as a
definition does, within it and counting for no first use outside it, and
the extension of it to a closed disclosure and its folds of 2026-12-02, are
superseded by the decision of 2026-12-03 that nothing on the site is folded
([An entry](#an-entry) gives the page). A definition of a
lineage or a discipline links on to its sources. A reader of an entry is so
two steps from the passage that sets a term out: the exact term, glossed and
linked, and then its source. This section is the reference that governs the
file, and [the glossary pass](#the-glossary-pass) is the procedure that
writes to it.

The [glossary ignore](../site/glossary.ignore) lists lineages whose terms read
bare. Each entry is one exact `lineage` key. Surrounding whitespace, blank
lines, and lines beginning with `#` after trimming are ignored. The glossary
pass reads the list as it gathers candidates. The site check reports unknown
keys and definitions of listed lineages. The operator’s decision to keep
the site’s other fields accessible through the glossary is recorded in
[ADR 0038](adr/0038-the-glossary-excludes-lineages-by-an-ignore-list.md).

The glossary links back to the pages that use each term. Where no page
links a term, its definition and any sources stand alone, including
terms whose only use is in an entry's kept Morphology.

### A term

A term keeps `name`, `forms` (the exact forms that link to it, case and marks
and all) and `definition` (Markdown, text alone), and takes one of two
shapes. A term's anchor is its name in lowercase, with each run of other
characters a hyphen and a transliteration's marks dropped, so `Suññatā`
stands at `#sunnata`.

- **A coinage of the site's own** (the Escape Wheel's words, wff_web's) says
  so, and carries nothing else:

  ```toml
  [[term]]
  name = "Carrier seal"
  forms = ["carrier seal", "Carrier Seal"]
  definition = "The seal at the center of a dial that carries the working's compressed statement."
  own = true
  ```

- **A term of a lineage or a discipline** names its lineage, records each
  source its definition rests on, and carries a seal:

  ```toml
  [[term]]
  name = "Tonos"
  forms = ["tonos"]
  definition = "Greek, 'tension': in Stoic physics, the tensile movement of *pneuma* ([Internet Encyclopedia of Philosophy, \"Stoic Philosophy of Mind\"](https://iep.utm.edu/stoicmind/))."
  lineage = "stoicism"
  sealed = "92e4626f94fa"

  [[term.source]]
  cite = "Internet Encyclopedia of Philosophy, \"Stoic Philosophy of Mind\""
  url = "https://iep.utm.edu/stoicmind/"
  at = "2. The Stoic Theory of the Soul"
  rung = 2
  ```

  (This is the seal's fixed test vector; its definition is cut short and its
  place is set for the vector alone.)

The fields a term may carry beyond the three it keeps are these:

- `own` is `true` on a term of the site's own, and absent on any other.
- `lineage` is the tradition or the discipline, one of
  [the lineages](#the-lineages).
- `sealed` is the term's seal, twelve hex digits (see [The seal](#the-seal)).
- `[[term.source]]` is one table for each source, with `cite` (what is cited,
  as a reader would cite it), `url` (the https address at which it can be
  opened: the passage's own page, or a text that can be fetched whole), `at`
  (the place in the source that the definition rests on, where the second
  reader looks) and `rung` (1, the primary account, or 2, a recognized
  scholarly reference).
- `[[term.claim]]`, which a term may carry, is one statement that
  destinations can take up: `text` (one line of plain text, at most 280
  characters, in the glossary's voice) and, optionally, `lenses` (the `id`s
  of the [lenses](#the-lenses) that the source's passage states, none twice).
  A sourced term's claim says only what the term's recorded sources say,
  attributed, as a definition does. A term of the site's own may carry claims
  too, which are the site's statements; they name no lens.

A term that gives a lineage's account and also the site's own use of the word
takes the second shape.

### The lineages

`lineage` is one of a closed list, so that a misspelling cannot make a
lineage of its own. The list is `LINEAGES` in `tools/site/src/glossary.rs`,
and it is the code's, not this page's:

- the traditions: `alchemy`, `ayurveda`, `buddhism`, `chaos-magic`,
  `daoism`, `hermetic-qabalah`, `hermeticism`, `kabbalah`,
  `kashmir-shaivism`, `spare`, `stoicism`, `sufism`, `tantra`, `thelema`,
  `vedanta` and `yoga`; and
- the disciplines: `astronomy`, `computing`, `grammar`, `horology`,
  `mathematics`, `music`, `philosophy`, `physics`, `physiology` and
  `prosody`.

A person takes their tradition: Austin Osman Spare's term is `spare`. A patch
whose term needs a lineage the list lacks adds it to `LINEAGES` in the same
patch, so that the list is closed against error and open to growth.
`target/bin/site sources` says what each lineage's terms already rest on.

### What `site check` proves

`target/bin/site check` holds every term's name, anchor and forms unique,
gives every term a form, holds each definition to plain Markdown, and holds
each name, form and definition in Unicode's NFC. Of a term that carries any of
`own`, `lineage`, `sealed` or a source, it holds also that:

- the term has `own = true`, or a `lineage` from the list and at least one
  source, and never both;
- every source is whole: it has a `cite`, an https `url`, an `at`, and a
  `rung` of 1 or 2;
- the page and the file show the same sources: the https links of a
  definition, read by the site's own Markdown parser, are the sources'
  addresses (each compared with its scheme and host in lowercase), a link to
  one of the site's own pages is root-relative (as `/method/`) and free, and
  any other link is refused; and
- a sourced term is sealed, its `sealed` is the seal of its text as it now
  stands, and `site/glossary-readings.md` holds a reading under that name and
  that seal.

Every term has a shape: a term that carries none of these, neither
`own = true` nor a lineage, is refused. The once-over gave every term its
shape, and the rule holds from the commit at which the file first satisfied
it.
`site render` and `site publish` run the check before anything is rendered,
so a glossary that breaks a rule cannot be published.

### The seal

A term of a lineage or a discipline carries its sources, which the fields
hold, and a seal, which records that its text is the text its reading
passed. It is computed so:

1. Take the term's `name`, `definition` and `lineage`, and then, for each
   source in the file's order, its `cite`, `url`, `at` and `rung`, the rung as
   one digit. After the last source take, for each claim in the file's order,
   its `text`, the number of its lenses, and then each lens, sorted by `id`
   in byte order, as its `id` and its `line` from `site/lenses.toml`.
2. Take each as the text TOML decodes, not as the file's bytes, with every
   line ending made a line feed.
3. End every field, the last included, with the unit separator (U+001F), and
   join them.
4. The seal is the first twelve hex digits, in lowercase, of the SHA-256 of
   that text in UTF-8.

It covers the name, the definition, the lineage, each source's four
fields, and each claim with its lenses, so a change to a lens's `line` sends
every term that carries it to be read again. A term with no claim adds
nothing to the fields. What it leaves out is the forms, since a form changes where a term
links and not what the term says (the link helper guards that, and adding a
form asks no second reading), and a term of the site's own, which takes no
seal. Any change to a sealed definition, a corrected typo included, breaks
the seal, and the check then names the term, says that it was changed after
its reading, and names the glossary pass; it does not print the seal that
would pass.

Its limit is that it is a tripwire and no proof. A session can print a seal,
write it, and write a reading it never made. What the seal stops is an edit
made in passing by a session that never ran the glossary pass; the quoted
words of a reading raise the cost of a false seal from running a command to
inventing a source's text.

### The readings

`site/glossary-readings.md` holds, for each sealed term, the reading under
which its present seal was written. Each reading is a level-2 heading, the
term's name and its seal in parentheses, as `## Tonos (92e4626f94fa)`, and
under it the second reader's verdict on each sentence of the definition and on
each claim and its lenses, with the words it quotes from the source. The file is absent until a term is
sealed. When a term is read again its reading is replaced, and the
repository's history keeps the earlier one. `site check` refuses a heading
that answers no sealed term as it now stands.

### The lenses

A lens is an index key that claims share, so that two traditions' accounts of
one act, seat, or figure can be read side by side, each in its own words.
`site/lenses.toml` holds them apart from the glossary, so that an everyday
word gains no entry on `/glossary/` and links no word of any page
([ADR 0033](adr/0033-a-destination-s-metadata-is-claims-indexed-by-the-wheel-s-own-lenses.md)).

```toml
[[lens]]
id = "parting"
kind = "operation"
line = "Separating a composite into distinct portions, or keeping one portion apart from what is left over."
own = true
```

- `id`: lowercase words joined by single hyphens, at most 40 characters,
  unique in the file.
- `kind`: `operation` (a concrete act a source states), `locus` (a bodily
  seat), or `motif` (a concrete figure or object). Each is literal: a reader
  can point at what the word names in the source's passage. An abstraction
  such as harmony or transformation is no lens.
- `line`: one line of plain text that says what the lens names.
- `own`: `true`, since the lens is the Wheel's own apparatus.

Every lens is carried by at least one claim of a sealed term, and its `id`
and `line` are part of that term's seal. So a lens arrives in the same patch
as the sealed claim that grounds it, by [the glossary
pass](#the-glossary-pass), when a source states it and a second reader finds
its line literal. A lens that no source yet states goes to the gap queue.

### The commands

`site seal`, `site sources`, `site lenses`, and `site links` run from the repository's root,
and exit 0 when done, 1 when the glossary, or the name or page asked for, is
at fault, and 2 when they cannot run, a malformed command included, which
prints the usage. The helper runs from anywhere in the repository, and has
its own exits, given beside each of its two modes.

- `target/bin/site seal <name>` prints the seal of the term as the file now
  has it. It exits 1, with a message, for a name the glossary lacks, for a term
  of the site's own, for a term with no lineage, and for a claim on a lens
  that `site/lenses.toml` lacks.
- `target/bin/site sources [<lineage>]` lists every source the file cites, by
  lineage: the source, its rung, and each term that rests on it, with its
  place. With a lineage it lists that lineage's alone, and it exits 1 for a
  name not on the list. The file is the one record of sources, so no second
  list is kept.
- `target/bin/site lenses [<id>]` checks the site and then prints, for each
  lens in the order of its `id`, its kind and line, each term claim on it
  with its term, and each destination claim on it with the destination, the
  stance, and the text. With an `id` it prints that lens alone, and it exits 1
  for an `id` the file lacks. It writes nothing, and its report is no page.
- `target/bin/site links <rendering> [<page>]` prints the term links of a
  rendering made with `site render --preview --out <dir>` (a rendering with
  no cards, since a card holds no link), or of one page of it, as
  `/entries/unison/`. A line holds four things, separated by tabs: the
  page's path; the section, which is the last `id` before the link; the words
  linked; and the address they lead to. It exits 1 for a rendering it cannot
  read and for a page that is not in it.
- `target/bin/site crossing <record> <private file>...` serves the insights
  and not the glossary. It prints each run of eight or more words that the
  record's file shares with a private file, after that file's path, comparing
  the words of each file's text, code, and HTML without case or punctuation.
  It advises a reader and decides nothing, so it exits 0 whether or not it
  lists a run, and 2 where it cannot read a file. It writes no file. What it
  prints holds a private file's words and stays on the host.
- `sh tools/glossary-links.sh list [<page>]` renders the working tree as the
  preview does and prints its term links, or those of one page. It exits 0
  when it has listed, and 2 when it cannot run: a render refused, or a page
  the rendering lacks.
- `sh tools/glossary-links.sh diff [--against <commit> | --published |
  --rendering <dir>]` prints each term link made or unmade, a line opening
  with `+` for one made and `-` for one unmade. It compares with the commit at
  `HEAD` unless told otherwise: `--against` names another commit,
  `--published` the published site (the `pages` branch, fetched from the
  repository's seed) and `--rendering` a rendering already made. It exits 0
  when it has listed, or compared and found no link changed; 1 when links
  differ; and 2 when it cannot run: a render refused, a commit not found, or
  `--published` asked where the `pages` branch cannot be had. Read the lines it
  prints, and take no meaning from the exit status alone.

A term link is an `a` element of class `term`, which is every link the render
makes from a form or a name, so the lists show a glossary term's links, a
station's and an entry's alike.

### The glossary pass

The glossary pass is the procedure that writes to the file and to
`site/lenses.toml`, and that reads a destination's `takes` claims against
their terms. The craft keeps it in this repository, at `craft/glossary/glossary-pass/SKILL.md`, with the
files it draws on beside it
([ADR 0025](adr/0025-the-craft-is-kept-in-this-repository-and-a-commit-is-checked-by-the-rules-it-holds.md)).
A change to a term, new or old, runs it, whether for an entry newly
written, for a pass over what is published, or because `site check` refuses
a term changed after its reading.

## The library

[docs/library.md](library.md) gives the routine that fills a shelf
([ADR 0044](adr/0044-the-wheel-keeps-a-library-of-its-source-texts.md)).

| Path | What it holds |
| --- | --- |
| `site/copy/library.md` | The Library's page, `/library/`: each shelf a heading, with its texts under it. |
| `library/texts/<text>/text.toml` | A text's record. |
| `library/texts/<text>/text.md` | Its words, at `/library/<text>/`. |
| `library/texts/<text>/<figure>.png` | A figure its words place. |

`site check` refuses every other file in `library/`, a symbolic link anywhere
in it, and a figure whose bytes are not one whole PNG with nothing after its
end and no text, date, place, or other note inside it. A scan or an OCR file therefore cannot enter with a text. It cannot tell
whether a license finding is true, or what a figure shows: the import's
[review](library.md#the-library-step) reads both. A table of correspondences
has no place here until its [gate](library.md#the-gate-for-a-table) is built.

A record takes these keys and no other:

```toml
title = "…"
author = "…"
# translator = "…"
edition = "The printing, stated whole"
source = "https://…"           # the page where a reader finds the edition
held = "What of it is held, and what it was read against."
license = "public-domain"      # or cc0, cc-by-4.0, cc-by-sa-4.0
# credit = "…"                 # on cc-by-4.0 and cc-by-sa-4.0, and required there
basis = "The facts the license finding rests on."
checked = 2026-12-20           # the day of the finding
# cited_as = ["https://…"]     # the glossary's own addresses for this edition
# Each fetched file's address, day, SHA-256, and size stand in comments.
```

`text.md` is Markdown with no raw HTML. A cited heading ends in its id, as
`## IV.4 {#iv-4}`, and headings begin at level 2. A figure names the PNG
beside `text.md` by its site address, as
`![What it shows.](/assets/library/<text>/diagram.png)`. Text directories
and PNG stems use lowercase ASCII letters and digits joined by hyphens.
The search and voice checks leave the source's words out.

In `site/copy/library.md` a shelf is a heading with an id. A pass's shelf, or
the Apex's, takes the anchor of its own heading on the domain's page, as
`## Pass 1 · The body {#pass-1-the-body}`, and that heading then leads to the
shelf. Every text held is linked under a shelf, and `site check` refuses one
that is not. A text's page leads up to the first shelf that links it, and to
the texts before and after it in the shelves' order. Under a glossary term
whose recorded source is in a text's `cited_as` stands a link to that text.

A link to a text or a passage that is not there fails the render, as any
broken link of the site does.

## Research

The Wheel's own research is published as studies at `/research/`, beside the
Library
([ADR 0050](adr/0050-the-wheel-s-own-research-is-published-as-studies-beside-the-library.md)).
`site/studies/<name>.toml` holds a study whole, and its name, of lowercase
letters, digits, and hyphens, gives its address, `/research/<name>/`. This one
is made up:

```toml
title = "Where the lamp list comes from"
passes = ["/wheel/hub/#pass-1-the-vayus"]
published = 2027-01-10
# corrected = 2027-02-01
text = '''
Four old books name the seven lamps, and no two in the same order. …

## The four lists {#lists}

…
'''
```

| Key | What it holds |
| --- | --- |
| `title` | The study's name. |
| `passes` | The address of each pass it is about, on its domain's page. Empty where it is about none. |
| `published` | The day it went up. |
| `corrected` | Optional: the day its words last changed, the key an entry has for the same. |
| `text` | The study, in Markdown, as the operator approved it. Its first paragraph stands for it in the list and in a search result, so it opens with what it found. Its headings begin at level 2 and may give an address, as a library text's do. |

The text takes what the site's Markdown takes: no raw HTML, no image, and no
table. Who made the study, what it rests on, what could not be verified, and
the decision it led to are said in the text, where each serves the argument.
No term is linked for the writer, who links one where the study means it, and
links each passage that the Library holds. A link to the site begins with
`/`, which the render holds to a page that is there. `site check` refuses a file that is
not of this form, or that names no pass of the Wheel, and the voice's check
reads its title and text. A link to a page or a passage that is not there
fails the render.

### Publishing a study

What is committed is public, so a study's text enters the repository only
after the operator has approved it.

1. The writer puts the file in a local checkout, uncommitted, and reads the
   page in [the preview](#the-preview) at a phone's width, coming to it from
   the footer and from its pass.
2. A second reader, who did not write it, checks it from the working tree
   before any commit, as an import to the Library is checked:
   - It says who made it, people and models, what it rests on, what could not
     be verified, and the decision it led to where there is one.
   - Each quotation, with its edition, translation, and place, is as its
     source has it.
   - A link to the Library stands only where the Library holds the edition and
     translation cited, the rule a station's account follows
     ([ADR 0044](adr/0044-the-wheel-keeps-a-library-of-its-source-texts.md)).
     Of any other text the study names the edition and the place.
   - A passage of a text that the Library may not hold is no longer than the
     argument needs, stands as a quotation, names its author, work, and place,
     and never stands in for the text itself. Where the reader doubts it, the
     study gives the place and says in its own words what stands there.
   - Nothing of the private workshop, its research, or a private field note is
     in it.
3. The operator approves the text. The liaison keeps the approval, and
   compares the file with what the operator read before the first public
   commit.
4. One commit adds the file. Its message gives the day of the approval, which
   points to the liaison's record and does not stand for it.
5. Whoever carries the change merges it, [publishes](#publishing) from the
   canonical `main`, and looks at the live page. The liaison tells the
   operator that it is live.

A change of a study's words goes the same way, and sets `corrected`. So does a
change of the edition or passage that a citation leads to, since it changes
what the reader is asked to trust. An address mended so that it leads to the
same passage of the same source needs no approval and sets no day. The text is
corrected where it stands
([ADR 0014](adr/0014-the-site-keeps-nothing-that-is-no-longer-true.md)), and
Git keeps what it said before.

## The voice

The site's text is held to a voice reference, with a companion of model
passages. The craft keeps both in this repository, at
`craft/voice/voice.md` and `craft/voice/voice-passages.md`
([ADR 0025](adr/0025-the-craft-is-kept-in-this-repository-and-a-commit-is-checked-by-the-rules-it-holds.md)
records the operator's decision of 9 December 2026 and its reason). The
site serves neither. Beside them is the skill for editing the site's prose
with its author, `craft/voice/edit-escapewheel-prose/`
([craft/README.md](../craft/README.md#editing-the-sites-prose)).

`site check` reads the voice's rules and cases from the tree it checks. It
reads `craft/voice/voice.md`, its fenced `rules` block and its fenced
`cases` block, and `craft/voice/voice-passages.md`, the companion, whose
labeled passages it holds to the same rules. Where either file cannot be
read, `site check` reports one problem and fails. `site publish` checks the
commit it publishes the same way, by the reference that commit holds, so
every publish is checked and its commit names the rules that checked it.
`site render` and `site preview` do not read the voice. Nothing outside
the repository is read for it.

`site check` reads every text a page shows, where it is written: the pages'
copy, including the operator's welcome at the door
([The home page and its door](#the-home-page-and-its-door)), the Wheel's
tellings, its domains' text and groups, its layers, the faces set apart, the
site's description and summary, the facets' notes in the program, the
glossary's definitions, each lens's line, each claim of a term or a
destination, each gap's candidate, each study's title and text, and each
entry's section files but its Morphology, which no page shows. Of an entry's song it reads the credit,
the style, and the title. A title is the song's own words, so only the rules
that name it hold there: clauses 1 to 3 give way in it, by the liaison's
decision of 2026-12-23, which the reference records with its reason. A
glossary source's `cite` and `at` are the source's own words and are not
read by this check.

The check reads a link's label, never its address, and neither code nor a
block quote. It passes over words in double or single quotation marks.
A single mark opens a quotation only where no letter or digit precedes
it, and closes one only where none follows it. A possessive outside a
quotation opens none; inside a single quotation a plural possessive
closes it, so a quotation holding one is set in double marks. A quotation
left open runs to its block's end.

A problem names the place, the word, and the clause:

```text
<place>: "<word>" breaks clause <n> of the voice reference
```

A problem in the reference or its companion is named against "the voice
reference" or "the voice reference's companion". The check is a tripwire,
not a judgment of tone: a reading holds the rest.

The render does not serve the reference or its companion, and `llms.txt`
does not list them.

## Drafting an entry

An entry is drafted as any content site's is:

1. A session writes the entry's files on a branch, from `entry/` and
   `working.toml` in the working's folder in `sigil-workings`, and opens a
   patch. Nothing the operator would withhold is drafted.
2. The patch merges, and `target/bin/site publish` runs. The operator's
   sitting, which copies the entry's face off the watch, is their word to
   publish. The session checks the rendered entry before opening the
   patch. A fix found after publication is a quick revision.

An entry goes up only after its working's 24-hour wear has closed, once its
face is kept and its entry is finished in its working's folder.
[new-entry.md](new-entry.md)
gives the routine step by step, from the mail of the liaison (the
agent session that speaks for the operator) to the published page.

## The preview

```sh
(cd tools/frames && corepack pnpm install --frozen-lockfile)
sh tools/build-tool.sh site
target/bin/site preview                # or --port <n>; the default is 8460
```

A draft's song is heard before it is placed: `site preview --audio <dir>`
serves `<dir>/<name>.mp3` at the audio path, as `audio/mpeg`. The folder
holds the MP3s outside the repository; a name with a `/`, a `\`, or `..`, a
name that is not `.mp3`, a file the folder lacks, and every address when no
folder is given take the site's own 404.

It renders the working tree with the specimen (`/design/`) and any drafted
entry into `target/preview/`, and serves it on the tailnet address of
Babbie, the maintainer's main computer, and on 127.0.0.1, never on a
public interface. It renders again when a page is asked for and a source
has changed. It draws no cards, so no card is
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
string each text can show, every value each parameter of its template
can take from the data sources it reads, shapes it with HarfBuzz's rules whole, a word at a time and a
letter at a time, and keeps those glyphs' outlines, every glyph keeping
its number and metrics; then it shapes every string again in the font as
served and stops unless each comes out the same. A text whose strings it
cannot know stops it too ([new-entry.md](new-entry.md#8-check-look-and-patch)
lists them). `tools/site/src/served.rs` holds the rules, and the face
module's test draws every served face beside its kept one, pixel for
pixel. For the seven faces the home page held, when the map stood on it,
this serves 1.8 MB where 2.9 MB is kept.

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

The cards are `/card-<hash>.png`, the home card, the mark over the door's
heading, or its first paragraph where it opens on none (the site's
description where the site has no door), and the site's name, and
`/entries/<face>/card-<hash>.png` for every entry, its face over its name
and its sign, the station's tradition and name, which a pass or a station of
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

**The assets.** Every file under `/assets/` takes a filename with the
first 12 lowercase hex digits of its own SHA-256 before its extension, as
`/assets/site-<hash>.css`. Fonts are hashed before the stylesheet, and a
module before a script that imports it; each user's hash is taken after
its references are rewritten. The stylesheet, scripts, fonts, marks, and
search index follow this rule. Every emitted text file follows their
addresses, including preloads, stylesheet URLs, module imports, the
full-screen pages, `404.html`, twins, and `llms.txt`. Missing dependencies,
a dependency cycle, an address that does not resolve, or a filename that
does not match its bytes stops the render. The local proof driver also
serves its script and renderer at content addresses; the proof page is
not a published route.

The operator requested this on 2026-12-06 because new HTML had arrived with
an old stylesheet and broken an entry's layout. The host serves HTML and
assets alike with `max-age=60, stale-while-revalidate=3600`; the repository
sets no headers, and query strings do not distinguish the host's files.
[ADR 0021](adr/0021-a-page-names-its-assets-by-their-bytes-and-publishing-keeps-earlier-sets.md)
records the decision and its reason.

A cached page may name the assets of an earlier rendering. Publishing
keeps the immediately previous rendering's current set, however old, and
the set of every earlier first-parent `pages` commit whose immediate
successor's committer timestamp is at or after 24 hours before publishing
began. This includes a page published long ago but replaced recently,
and every page between several quick publishes. A day exceeds the host's
3,660-second cache lifetime and five-minute polling interval.

Each rendering's `.site-assets.json` records only its own current set.
Publishing reads those maps from the branch's history and carries the
files' exact blobs; a carried file never enters a later current set merely
by being copied. Once a set expires, files no current or retained set
needs are omitted from the next tree. Git history is kept. A local render
or preview carries nothing. At the first publish under this rule, selected
commits with no map supply their fixed `/assets/` paths for the same
window, so cached HTML keeps its links through the handoff. Already-cached
unversioned files cannot be bound to their pages retroactively.

The root `/favicon.ico` and `/apple-touch-icon.png` keep their browser
discovery addresses. `/assets/mark-small.svg` keeps a fixed copy for
outside links; pages name its hashed copy. Cards and hosted audio keep
their existing content-address schemes, and the kept faces keep their
paths and resource maps. No fixed stylesheet, script, or font is used by
new pages.

**The proof of songs.** After it renders, and before it commits anything,
`site publish` asks the live site for each entry's song, as [what `site
check` and the commands prove](#what-site-check-and-the-commands-prove)
gives, and refuses to publish while one is not served as its entry says.

**The weight.** `site render`, not as a preview, refuses a site whose files
come to more than 112 MiB, naming its five heaviest files. WeForge Pages
refuses a site above 128 MiB, and the guard meets that limit at home, with a
message, in place of a failed publish. Publishing weighs the combined
tree again after carrying earlier assets, so those files count toward the
same ceiling. A song's audio is served apart from
the rendering and is not counted.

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
`docs/superpowers/plans/2026-11-25-sigil-library.md` in this repository's history
at commit `fe313b54bcf9`,
gives each step's commands.
