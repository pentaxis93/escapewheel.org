# 18. An entry leads with its art, and its text opens with the lyrics

Date: 2026-12-05

## Status

Accepted, amended 2026-12-06, 2026-12-07, 2026-12-08, 2026-12-12, 2026-12-15, and 2026-12-16.

Amended 2026-12-06: the song and data stand beside the prose.

Amended 2026-12-07: the left column uses the page's dividers and headings,
and a wordless vocalise is published as the lyric.

Amended 2026-12-08: the head names the station above the face, and the
Formulation omits the statement already set under the art, where search
now reads it.

Amended 2026-12-12 under the
[design for cognitive instructions](../superpowers/specs/2026-12-12-cognitive-instructions-design.md).
The operator made the instructions part of each casting, open to whoever
takes up the working. The liaison placed them with the art so the reader
meets the parts together. This supersedes the statement's place
immediately after the lyrics on the page and the account's place
immediately after them in the twin and feed.

Where the set stands, it follows any song and lyrics, before the
statement on the page and after it in the twin and feed. Its heading
and one line of introduction distinguish the quoted work from the
site's voice and leave the choice to the reader. Ordinary body type
and paragraph spacing let the words read as prose alongside the
statement's capitals.

Recorded on 2026-12-05 from the art-first design
([2026-12-05-art-first-design.md](../superpowers/specs/2026-12-05-art-first-design.md)),
which gives the operator's decisions with their times and reasons, what the
liaison answered as their envoy, and what was answered from silence.

Supersedes [ADR 0016](0016-an-entry-proceeds-from-what-can-be-checked-to-what-was-observed-and-nothing-on-the-site-is-folded.md)
in part: as to the Song's place after Function and role, its clause that
the Song's lyrics stand open under it, and its sentence that `SECTIONS`
alone sets the order of the page, the twin, and the feed. What stands of
ADR 0016 is below.

Amended 2026-12-16 by [ADR 0031](0031-an-entry-s-morphology-stays-in-its-source-and-no-surface-shows-it.md): the text's sections after the lyrics are
Function and role, Operational synthesis, Formulation, Reflections, and Field
notes. The Morphology stays in the source and no surface shows it.

Amended 2026-12-16 by
[ADR 0032](0032-cognitive-instructions-are-removed-from-published-pages.md),
which supersedes the part of this decision that places the instructions on the page.

## Context

A working's crafted works are two: its watch face and its song. The operator
decided on 5 December 2026 that the song and the face are both the sigil,
which the voice reference also records. The page did not
show them so. It set the face beside the text, with the face's data under
it, and it set the song as one section among the others, after Function and
role, so that a reader met the song a screen or more into the prose.

The first entry with a song was to be published on 6 December 2026.

## Decision

The operator's decisions of 5 December 2026, each with its reason.

- **The art leads (17:48Z).** An entry opens with the face and the song
  together, as the two crafted works. Reason: the songs are strong enough
  that a page should lead with what was crafted, the watch face and the
  music.
- **The text opens with the lyrics (17:52Z),** then the sections in their
  present order: Function and role, Operational synthesis, Formulation,
  Morphology, Reflections, and Field notes. Of that order the operator
  said: "the original sequence is the good sequence".
- **After the lyrics, the order still runs from what can be checked to what
  was observed (17:52Z),** as ADR 0016 has it, and nothing is folded.
- **Where the entry is one column, the whole head stands first, then the
  art (18:43Z).** Reason: that the art leads never meant that it replaces
  the header; the head is the page's header and comes first, and the art
  follows it.

From these the liaison, as the operator's envoy, answered from the record:

- **The song stands with the face.** Its title, its audio, and its credit
  stand directly under the dial, and the lyrics alone open the text. Only
  this sets the two works together on a wide screen and on a phone.
- **The entry's facts stand after the lyrics and before Function and
  role:** the chord, the face's data, the tags, and the Share key. The
  lyrics open the text, so the tags may not; and the face's data, its code,
  its prayer's hash, and its package, is the most checkable thing an entry
  holds, so the facts lead the order that runs from what can be checked.
- **The chord stands with the facts, and not with the art.** The art is
  this entry's two works. A chord's other faces are the works of other
  entries, and what the chord says is a fact of the station.
- **One layout serves every entry.** An entry without a song is the same
  page with one work.

The design gives what was answered from silence, among it the names of the
song's two places and the heading over the facts.

## What stands of ADR 0016

- The six sections' order, from what can be checked to what was only
  observed, with what each rests on.
- Nothing on the site is folded. No page renders a `<details>` element.
- What ADR 0016 kept of
  [ADR 0010](0010-an-entry-leads-with-the-experience-and-folds-its-provenance.md):
  the statement in the head, which links no term and is left out of the
  search text; that nothing is removed; that links and search reach every
  section; and that the twin and the feed take the page's order whole.
  The amendments of 2026-12-06 and 2026-12-08 supersede its placement in
  the head and its exclusion from search, respectively; the earlier
  account is kept here as history.
- The decision of 25 November 2026 that each section is its own anchor,
  named by its file, stands for the six sections. Its reason is that a
  section can be linked. The song's two places are named by what each is,
  `#song` and `#lyrics`, though the lyrics' file is `song.md`; each can be
  linked, and each name says what it leads to.

## Consequences

An entry's page holds, in its source, the head, then the art, then the
text. That is the order on one column and the order a keyboard, a screen
reader, and the search text follow. On a wide screen the art stands in a
column to the left of the head and the text, and is held in view while the
text scrolls, in a window 760 px high or higher.

The art holds the dial and, under it, the song's block: a region named
Song, headed by the song's title at `#song`, with the browser's own audio
control and the credit. `#song` is kept from the section it named, and
still leads to the song. Where the art's column is held in view, the song
is on the first screen, and a link to `#song` leaves the page where it
opens. Under the dial, the forms' control keeps its room while it is
hidden, so that the song does not move when the face is drawn.

The text opens with the Lyrics section, at `#lyrics`, where the song has
words. A song without words has `#song` and no `#lyrics`, and `site check`
refuses a `song.md` that holds no words.

The facts are one block: the chord, the face's data, the tags, and the
key, the two lists in one label column. The block opens with a heading,
Facts, that no page shows, and the chord's label on an entry's page is no
longer a heading, so that a reader who moves by headings finds the lists
under neither the Lyrics nor the chord.

An entry without a song has its dial alone in the art, and its text opens
with its facts. On a wide screen its data and its key move from under the
dial to the text's column.

The twin and the feed set, after the statement, the Song, then the Lyrics
under a heading of their own, then the six sections. Their Song is headed
by the word, with the title under it. The twin keeps the entry's facts as
one list in its head, and the feed carries none. A feed item's `<id>`,
`<published>`, and `<updated>` do not change; the content of an item with
a song does.

`SECTIONS` orders the six sections. The song and the lyrics stand before
them on the page, in the twin, and in the feed; each renderer says so
plainly, and one test holds the three to one order. An entry's search
record follows the page with nothing written for it, and holds the song's
title, its credit, and its lyrics; the facts' words are not in it, as they
were not.

The voice reference describes the page's order in its section on an entry.
That description is made true again, and no rule of voice changes.

## Amendment: the song and data stand beside the prose

On 2026-12-06 the operator decided to rearrange the wide entry's columns:
the left holds the place, number, and title; the face and its forms'
control; the song's title, audio, description, and lyrics; the statement;
the facts in their existing order through Share; and the published date.
The right holds the standfirst, Function and role, and the remaining
sections in their existing order through the path. Reason: to keep the
focus on the song and to keep the two sides as near in balance as is
natural. The lyrics have an accessible heading but no visible heading.
An entry without a song simply omits the song's parts.

This supersedes this record's earlier placement of the head, statement,
date, lyrics, and facts, its rule that the art stays in view, and its
consequences describing the lyrics or facts as the text's opening. The
first decision above is kept as history. The six prose sections' order,
open content, anchors, twin, feed, search contents, and one layout for all
entries continue to stand. The blocks keep their existing content and
links; this amendment changes their placement alone.

The implementation takes the narrow-screen reading order as its source:
the title, face, song and lyrics, statement, standfirst and prose, facts,
date, and path. A face without a station keeps its note with its standfirst
before the sections. On a wide screen the columns scroll normally, and
the path ends the right column after the taller side. The
[design](../superpowers/specs/2026-12-06-entry-columns-design.md) specifies
the change, and the [plan](../superpowers/plans/2026-12-06-entry-columns.md)
gives its implementation and checks. The site's existing prose is kept
unchanged by the operator's instruction for this rearrangement.

## Amendment: the left column uses the page's dividers and headings

On 2026-12-07 at 00:00Z the operator decided that the lower left column
uses the page's existing thin dividers and small capitalized headings.
Reason: the left column now reads well, and its lower half should use the
format the page already has, instead of devices of its own.

This supersedes the paired rules around the statement under the art, the
hidden Facts heading, and the chord's paragraph label described above.
The earlier decisions remain here as history. The placement and reading
order of the 2026-12-06 amendment, the words of every block, and Share
remain unchanged.

The statement opens with the prose sections' hairline and an `h2.label`,
Statement of intent, at `#statement-of-intent`; its quotation stays in
capitals, with no borders of its own. The chord opens with the same rule
and an `h2.label`, Chord, at `#chord`. Another ruled section, Metadata at
`#metadata`, heads the data and tags, which retain their shared label
column; Share follows them as before. The published date has a hairline
above it. The three headings carry the sections' usual self-links.
Metadata gives the lists their own place in the heading outline, so they
do not fall under Chord. A missing statement, chord, or metadata block
has no wrapper, heading, or rule; the date's rule stands once even when
all three are absent. An entry without a song keeps the same format.

The twin and feed follow the new statement label with a Statement of
intent heading, without moving the statement or changing its words.
Neither has a Facts heading to rename. The twin keeps its compact head
list, including place and date; the feed continues to omit that list.
Neither gains a Metadata section. The Formulation's quotations keep their
paired rules, and the search index still omits section labels and the
statement under the art. The amendment of 2026-12-08 supersedes that
exclusion of the statement; the section labels remain outside search.

The [design](../superpowers/specs/2026-12-07-entry-format-design.md) and
[plan](../superpowers/plans/2026-12-07-entry-format.md) specify the markup,
styles, and checks.

## Amendment: a wordless vocalise is published as the lyric

On 2026-12-07 at 04:52Z the operator decided that a wordless song made
under the mark publishes its vocalise as its lyric: the open-vowel lines
as sent, line by line and stanza by stanza. Reason: wordless songs remain,
and every song carries the whole wish; the rule rests on lines that
listening cannot establish. The accepted cost is a page showing vowels.

This supersedes this record's rule that a song without words has no
`#lyrics` and that the check refuses lyrics with no words. The earlier
rule is kept above as history. `song.md` remains optional, so earlier
wordless songs keep their existing form. A file that renders no verse is
still refused; vowel lines render as verse. A supplied vocalise has the
same Lyrics section, twin, feed content, and search text as a lyric of
words. The lyric links no glossary term and passes unread by the prose
voice check. The song's Parametric encoding states its rule as made and
names any departure of the recording; other facts of sound still rest on
the recording. The page's placement and order remain those of the earlier
amendments.

The [design](../superpowers/specs/2026-12-07-letter-wheel-site-design.md)
records this beside the new method's Engine name and links.

## Amendment: the head names the station, and the statement is said once

On 2026-12-08 the operator decided that an entry's head shows the station's
number and name above the face's name, and that Formulation no longer
repeats the Statement of intent. Reason: the left column already presents
the statement cleanly, so repeating it in Formulation is redundant. The
number's place follows the decision of the same day in
[ADR 0008](0008-a-station-of-the-wheel-holds-its-faces-as-a-chord.md): the
earlier layout made the number read as the face's rather than the station's.

The head opens with the place breadcrumb, linking the domain and pass
and ending at the strand as plain text. Where there is no braid, it ends
at the pass, or at the domain. The next line, `.station-id`, sets
`№ <n> · <Station>`, with
the station's name linked to its anchor on the domain's page; the face's
name alone is the `h1`. This supersedes the separate number line and the
station's repetition in the breadcrumb. The strand still precedes the
station, as
[ADR 0017](0017-whether-a-working-clears-or-charges-is-said-once-by-the-strand-it-stands-in.md)
requires. The twin opens with `# <Face>` and keeps `№ <n> <Station>` in its
place line, after the strand. A face with no station has no station line;
its breadcrumb still leads to `Station not yet known`.

Amended 2026-12-15 under
[ADR 0027](0027-best-practice-navigation-in-the-header-and-footer-is-the-top-priority.md).
The station name and the upward step at the foot of a working lead to
the station's page in both editions, so a reader can move directly
between a working and its station. This supersedes the earlier ledger
destination for stations with pages. The ledger route serves a station
without an account.

The opening quote stays in `formulation.md`, the statement's one source.
The HTML page, twin, and feed extract it for Statement of intent and set
Formulation from the commentary after it. A later quote stays in the
commentary, with its usual paired rules. A Formulation holding only the
opening quote produces no Formulation section, heading, or anchor; the
statement still stands. Every published Formulation holds commentary, so
every published `#formulation` anchor stays.

This supersedes the repetition of the opening statement in Formulation
and the earlier exclusion of the statement under the art from search.
That exclusion depended on Formulation already holding its words. Search
now reads the statement once from under the art, in the page's reading
order. The station line and section labels stay outside the search text.
The statement still links no term. The earlier decisions are kept above
as history; the placement and format below the face's name remain those
of the December 6 and 7 amendments.

The [design](../superpowers/specs/2026-12-08-wheel-page-design.md) specifies
the head and Formulation, and the
[plan](../superpowers/plans/2026-12-08-wheel-page.md) gives their checks.
