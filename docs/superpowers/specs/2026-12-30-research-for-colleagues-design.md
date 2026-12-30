# Research serves fellow researchers: design

Date: 2026-12-30

Slug: `research-for-colleagues`

Home: escapewheel.org

Status: derived in the city on 2026-12-30 from the feature's public brief and
the Mayor's charge of that day, on Claude Opus 5.6 (`claude-opus-5-6`), with
the operator not in the session. Not yet reviewed.

Sources: escapewheel.org at `d9e7c646`. A claim these sources do not establish
is marked unverified.

This design changes three choices of
[the Research section's design](2026-12-28-research-section-design.md): that
its pages are few, that they are in no feed, and that each is one file of words.
Everything else in that design stands. A page of the section is called a *piece*
here, since the word a reader sees is
[with the operator](#for-the-operator).

## Intent

The site's section Research, at `/research/`, was designed for a few historical
studies a year. It is now the one home for writing addressed to fellow
researchers: studies, results on the method, and open tests that others can
join. No piece is published yet.

A colleague reads differently from a visitor. They want to hear of the next
piece without coming back to look. They check a claim by its exact place in a
source, by the table of answers behind it, and by running the work again. When a
piece they have cited is corrected, they need to know what changed. And they are
likely to arrive at the page on the method or at the colophon, neither of which
leads to Research today. When this is done, each of these is met, and publishing
a piece still takes only what its writer brings.

**The smallest change that does this** is a feed drawn from the pieces already
loaded, a folder of files beside a piece's text, a list of corrections in place
of one day, three forms of Markdown that the site's parser already knows, and
one link in each of two pages. The design is that change. It adds no script, no
store, and no step that runs by itself. What it costs to keep is one more
function that writes a feed, one check of a folder, and their tests. It lives as
long as the section does.

**What this grounding takes for granted.** A colleague who follows Research need
not want each new watch face, and the reverse. A piece is still one page of prose
with evidence in it. A table in a piece is small enough to be argued from, and a
larger one is offered as a file. Pieces come at most about weekly.

## Decided and proposed

### Decided by the operator before this session

1. **2026-12-28
   ([ADR 0050](../../adr/0050-the-wheel-s-own-research-is-published-as-studies-beside-the-library.md)).
   One section, called Research, at `/research/`, is the home for the writing
   addressed to fellow researchers, with no separate blog.** Reason: the section
   now serves colleagues too, with studies, results on the method, and open
   tests.
2. **2026-12-15
   ([ADR 0027](../../adr/0027-best-practice-navigation-in-the-header-and-footer-is-the-top-priority.md)).
   Navigation is a critical capability of the whole site,** and a change that
   adds pages gives them their place in the same change. Reason: moving through
   the pages is how a reader learns how the Wheel is arranged.
3. **2026-12-06
   ([ADR 0021](../../adr/0021-a-page-names-its-assets-by-their-bytes-and-publishing-keeps-earlier-sets.md)).
   A page and the assets it was built with arrive together.** The record gives
   what prompted it: a new page had arrived with an old stylesheet, which broke
   it.
4. **2026-12-02
   ([ADR 0009](../../adr/0009-agents-are-first-class-visitors-and-the-site-serves-them-at-full-depth.md)).
   Every page of text has a Markdown twin that holds the same.** Reason: agents
   read the site, and it serves every reader fully.
5. **2026-12-02
   ([ADR 0014](../../adr/0014-the-site-keeps-nothing-that-is-no-longer-true.md)).
   The site keeps nothing that is no longer true.** Reason: it confuses, and it
   serves no purpose to propagate something that was never correct.
6. **2026-12-20. A mistake in the Wheel's work is told publicly,** so that it can
   be learned from. Reason: honesty is one of the work's most important assets.
7. **2026-12-21. What is built for people works on a phone first.** The reading
   that it is designed at a phone's width, then widened, is one the liaison
   shares.
8. **2026-12-19. Less is better than more internal machinery,** held as a
   principle and weighed by its reason. Reason: everything built must be kept
   working for its whole life.
9. **2026-12-10. A field's convention is the default,** and a departure from it
   gives its reason. Reason: conventions usually carry good reasons.

### Settled by the liaison, open to the operator's correction

All of 2026-12-28.

1. **A piece's files are published under the same approval as its text.** Reason:
   a table of raw answers can carry something private more easily than prose
   does.
2. **An open test is a page that says what to do, and the site receives
   nothing.** Whoever takes part writes to the contact address that the colophon
   gives. No stranger's words or results go on the site without a decision of
   the operator's. The liaison carried this as the project's reading, with no
   further reason.
3. **A piece's own table of its answers is no table under
   [ADR 0045](../../adr/0045-a-correspondence-table-enters-by-admission-after-its-back-test.md).**
   Reason: that record is about a third party's table of correspondences that
   would be bound to the site's graph.
4. **The need for a table of yes and no answers, a drawn diagram, and notes that
   give exact places** is the project's, for two of the three pieces it plans.
   Reason: the scholars they are written for check a claim by those.

### Decided by the operator in this session

None.

### Proposed by this design

1. Research has a feed of its own, at `/research/feed.xml`, and `/feed.xml` stays
   as it is.
2. A piece's files stand in a folder beside its text, and each one is reached
   from the text.
3. A piece lists its corrections, each with its day and what it changed.
4. A piece's Markdown takes tables, pictures, and notes.
5. The page on the method and the colophon each link Research in their own
   words, from the day a first piece is up.
6. The list of the pieces stays one page, the newest first.

## Design

### A feed of its own

`/research/feed.xml` is an Atom feed of the pieces, the newest first. An item
holds:

- the piece's title, and its address as both link and `<id>`, with its twin as
  the other link, as an entry's item has;
- `<published>`, the day it went up, and `<updated>`, the day of its last
  correction or else the day it went up, each at midnight UTC;
- its first paragraph as the summary;
- its content whole: its corrections, then its text, with every address within
  the site made whole, a picture's included.

A correction therefore brings the piece back to a follower as changed, and says
at its head what the change was.

**Why not `/feed.xml`.** A reader who wants both can follow two feeds, and most
feed readers show them as one list. A reader who wants one cannot split a feed
that holds both (library record, 1). The welcome also promises the present feed
for "new watch faces and songs", and its items follow rules made for castings,
such as an instant counted from the number in the Thread. So `/feed.xml` does
not change by a byte.

**Where a reader finds it.** The list, `/research/`, says so in one line under
its description: "Follow new research by [its own feed](/research/feed.xml)."
The list and each piece name it in their head, before the site's feed, so that
a feed reader given either address finds it. `llms.txt` names it in its Research
group. The footer's Feed link stays the site's own, on these pages too. A site
with no piece has no such feed and no link to one.

### A piece's files

A piece `site/studies/<name>.toml` may have a folder beside it,
`site/studies/<name>/`. The folder holds two kinds of file:

| File | What it is | Where it is served | How the text reaches it |
| --- | --- | --- | --- |
| `.csv`, `.json`, `.txt`, in UTF-8 | A file offered to a colleague | `/research/<name>/<file>`, with the bytes that were committed | A link: `[the table of answers](/research/<name>/answers.csv)` |
| `.png` | A picture the page shows | `/assets/research/<name>/<file>` | A picture: `![What it shows.](/assets/research/<name>/lattice.png)` |

A file's name is lower-case letters, digits, and hyphens before its ending.

**Why an offered file keeps a plain address.** A colleague cites it and a program
fetches it, so its address must hold when a correction changes its bytes. A
picture is part of its page. It goes under `/assets/`, where its served name
carries its hash, so a page never arrives with an older picture (ADR 0021). A
figure of a library text is written, placed, and served in this way already.

**Why these kinds.** What is committed is public for good. A text file can be
read whole by the second reader before that happens, and it opens on any machine
without a program of its own. A spreadsheet, an archive, or a PDF can hold what
nobody saw. A CSV is the usual form for a table, and JSON for what is no table.

`site check` refuses:

- a file in the folder that its piece's text neither links nor shows, and a
  folder with no piece;
- any other kind of file, a folder within the folder, and a symbolic link;
- a picture that is not one whole PNG with nothing else inside it, as it refuses
  a library figure that is not.

The first of these guards what cannot be undone: a file left in the folder by
mistake would be published with nobody reading it. The library holds its own
folder to the same rule, and the two share the code that does it.

The text says what a file holds: what a row is, what each column asks, and how
the answers were made. The page draws no separate list of files, since a link
where the claim stands tells a colleague what the file is for.

### Corrections

`corrected` in a piece's file gives way to a list:

```toml
corrections = [
  { day = 2027-02-01, changed = "The second list had two names in the wrong order. The finding stands." },
]
```

It is left out until there is a correction. Each one is added after those before
it, and none is taken out. The page shows them under the line of facts, one line
to each, in that order:

> Published 2027-01-05 · About Pass 1 · The body
>
> Corrected 2027-02-01: The second list had two names in the wrong order. The
> finding stands.

The line of facts then no longer gives a corrected day of its own. The twin and
the feed's item show the same lines. The sitemap takes the last day.

**Why a list and not the last correction alone.** A colleague who read the piece
in January and comes back in April needs every change since. A dated list of
errata is also the convention of the field. The text itself is still corrected
where it stands (ADR 0014): the note says what was changed, which stays true.

A day is a date alone, not before the piece went up, and not before the
correction above it. `changed` is one plain line and is not blank, and the voice
reads it. A change to an offered file or to a picture is a correction like any
other. What needs no correction today, such as an address mended to lead to the
same passage, still needs none.

### A table, a picture, and a note

A piece's text takes three forms more than the site's other Markdown. The
library's texts and the site's copy take none of them by this change, since
[docs/library.md](../../library.md#the-library-step) keeps a text's tabular matter
out of rows and columns, for a reason that does not reach a piece's own table.

**A table** is written with pipes. On a phone, a table of yes and no answers is
readable when each question is a letter over its column and the questions are
written out above the table, as the page on the method already does. The routine
asks for that. A table that is still wider than the screen scrolls within its own
box, so the page never moves sideways and no answer is out of reach. A table too
large to be argued from is offered as a file, with the rows that carry the
argument in the text.

**A picture** is a PNG from the piece's folder, on a ground of its own color, so
that it reads in the dark theme too. It takes the width of the text at most, and
is drawn so that its words can be read at a phone's width. Its description says
what it shows, for a reader who has only the twin or a voice. `site check`
refuses a picture with no description.

**A note** is written as Markdown writes a footnote, `[^1]` at the claim and
`[^1]: …` at the end of the text, under a heading of its own. The mark leads to
the note. The browser's own way back returns the reader to the claim. A note
gives the edition and the exact place, and links the passage where the Library
holds it.

The first paragraph still stands for the piece in the list, in search, in
`llms.txt`, and in the feed. A note's mark in it is left out there.

### The way to Research

Two sentences of the site's copy change. Both land once the first piece is on
`main`, since a link to a section with nothing in it fails the render.

- **The page on the method,** at the end of "What is exact and what is chosen",
  directly after it says what has not been tested, gains: "Results on the
  method, and tests that others can join, are published in
  [Research](/research/)." There a reader who doubts the method has just been
  told where its evidence ends.
- **The colophon's** sentence on the license names it: "The faces, the entries,
  the [research](/research/) with its files, and the craft are anyone's to use,
  share, and adapt under Creative Commons Attribution 4.0 International." The
  README already puts `site/studies/` under that license, and a colleague who
  takes a table needs to be told so on the site.

The alternative was for the program to write both only where there is a piece.
It would bring the links up with the first piece by itself, and leave two
conditions in the code that are never false again.

### More pieces than a few

The list stays one page with every piece on it, the newest first, each with its
title, first paragraph, and day. A piece a week makes about fifty paragraphs in a
year, which a reader can scan and search can narrow. There is no paging, no tag,
and no field for what kind of piece it is: a title and a first paragraph say
that.

Publishing a piece takes its text, its files where it has any, and the routine.
Nothing in the program names a piece or counts them.

### The routine

`docs/site.md` changes under Research. Its table of keys and its account of what
a text takes follow the sections above, and the routine gains:

- **The writer** looks at each table and picture at a phone's width, and follows
  each note.
- **The second reader** reads each file whole, before any commit. It holds what
  the text says it holds, nothing private, nothing of the private workshop, and
  no more of another's text than a piece may quote. A picture shows nothing else.
  A note's place is as its source has it.
- **An open test** says what to do, what would count for and against, and that
  results go to the contact address in the colophon.
- **The operator** approves the text with its files. The liaison compares both
  with what they read.
- **One commit** adds the text and its files, and nothing else.

## Tests

On the made-up pieces that the tests already have. One of them gains a folder
with a table and a picture, a table of ten questions, two notes, one of them in
its first paragraph, and two corrections.

- The feed holds the pieces, the newest first. The corrected one bears the day of
  its last correction and opens with both, its links and its picture lead to
  whole addresses, and its `<id>` is its address. `/feed.xml` is the same bytes
  with pieces and without them.
- The list and each piece name the feed, and `llms.txt` does. A site with no
  piece has no feed of theirs and no link to one.
- An offered file is served with the bytes that were committed, and the page and
  the twin link it. A picture is served under its hash.
- `site check` refuses each thing named under [A piece's files](#a-pieces-files),
  a correction before the piece's day or out of order, one with no words, and a
  picture with no description.
- Page and twin show both corrections, in order. The sitemap has the later day.
- The list, search, `llms.txt`, and the feed's summary hold the first paragraph
  without its note's mark.
- A library text with a table or a note reads as it did before.
- In the browser, at 390 px, the page with the table, the picture, and the notes
  does not move sideways, each of the ten columns can be reached, and a note's
  mark leads to its note.

No test holds the words of a real piece, and none pins the wording of the
site's copy.

## The records

[ADR 0050](../../adr/0050-the-wheel-s-own-research-is-published-as-studies-beside-the-library.md)
is amended, and its line in the README's index with it:

> Amended 2026-12-30 by
> [this design](../superpowers/specs/2026-12-30-research-for-colleagues-design.md),
> on the operator's decision of 28 December that the section serves fellow
> researchers. It replaces three choices of the first specification. Pieces have
> a feed of their own, since a colleague may want them and not each new face, and
> a feed that held both could not be split by its reader. A piece may have files
> beside it, of kinds a second reader can read whole before they are public, and
> each is reached from its text. A piece lists its corrections, each with its day
> and what it changed, so that a reader who has cited it can tell what is
> different. By the liaison's reading, open to the operator's correction, a
> piece's files are published under the same approval as its text.

The other documents that change with it: `docs/site.md`, as above, with the feed
beside the site's own; and `README.md`, whose layout says that `site/studies/`
holds each piece and its files.

## The parts, in order

All in escapewheel.org.

1. **The feed, the files, the corrections, and the three forms,** with their
   tests, the record, and the documents. It waits on nothing. With no piece in
   the tree, nothing a reader sees changes. It is looked at in the preview, at a
   phone's width, on the made-up pieces.
2. **The two sentences of copy.** They wait on part 1 and on the first piece
   being on `main`. Whoever publishes the first piece is not asked for them: they
   are a change of their own, so that the first piece is still one commit of
   words and files. The tests' made-up sites that hold no piece drop the two
   links, as they drop the colophon's link to the Library.

The first piece is research-section's and does not wait for this design. A piece
that needs a table, a picture, a note, or a file waits for part 1. If one is
published before part 1 with a `corrected` day, part 1 gives that correction its
words, which are approved as any words of a piece are.

## Completion

On the live site, with one piece whose text the operator has approved:

1. A feed reader given `/research/` finds the feed and shows the piece.
2. The page on the method and the colophon each lead to Research.
3. A piece that needs a file, a table, a picture, or a note has been published
   with it by words and files alone. Until one is, the tests show it on made-up
   pieces, and the feature does not wait for it.
4. The tests show on a made-up piece what a corrected one looks like.
5. `/feed.xml` is unchanged by all of this.

## Answered from silence

All by the designer, on 2026-12-30.

1. **A feed of its own** and not a place in `/feed.xml`. Not taken: one feed for
   everything, which would give one address to follow and need no second
   function; and a third feed that joins both, which a feed reader does by
   itself.
2. **An item carries the whole piece,** as the site's feed carries a whole entry.
   Not taken: the first paragraph alone, which would bring readers to the page.
3. **An item's instant is midnight UTC.** Two pieces of one day bear one instant,
   and a second correction on one day does not bring the piece back again.
4. **The footer's Feed link stays the site's own** on Research's pages. Not
   taken: a link that changes with the page, which would make one word in one
   place lead to two things.
5. **Files stand in a folder beside the text,** and the text stays where it is.
   Not taken: a folder for each piece with the text inside it, as the Library
   has, which would be one form for all but would make a folder for each piece of
   words alone.
6. **The kinds are CSV, JSON, plain text, and PNG.** Not taken: any kind the
   second reader accepts, which would never need this list to grow, and SVG for a
   diagram, which would be sharper but can carry a script on the site's own
   address.
7. **An offered file keeps its address when it is corrected.** Not taken: a
   hashed name, by which a colleague could tell which version they hold. The
   correction's day tells them.
8. **Every correction is kept.** Not taken: the last alone.
9. **No way back from a note** but the browser's own. Not taken: an arrow after
   each note, which is a common convention. It would take code to place, and the
   way back is one gesture on a phone.
10. **The folder and the code keep the name `studies`,** and `docs/site.md` says
    once that every kind of piece is kept there. Not taken: renaming both, which
    would touch every file of the section for a name no reader sees.
11. **The two sentences of copy wait for the first piece.** Not taken: written by
    the program where there is a piece.
12. **The colophon's license sentence names the research.** It states a license
    the README already gives.
13. **No mark for the kind of piece.** Not taken: a field and a label, by which a
    reader could find the open tests alone.

## Non-goals

- A way for anyone to send something in through the site.
- Whether a station's account may cite a piece, which stays the operator's.
- A form for citing a piece, a DOI, or an archive elsewhere.
- Comments, a mailing list, or a count of a feed's followers.
- A program offered as a file. The project's lattice program is not offered
  before the factory's Rust version of it exists.
- Tables, pictures, or notes in the site's other copy.

## Constraints

- No piece, and no file of one, is committed before the operator has approved it.
- With no piece in the tree, the site a reader sees is the same as before.
- `/feed.xml`, its items, their ids, and their instants do not change.
- The Library's rules and its texts do not change.
- Page and twin say the same.
- The tests' made-up sites hold no piece of the repository's, so a real piece
  never breaks a test.

## Library

Need: whether a site with two bodies of work for two audiences should carry them
in one web feed or two, a trade-off that decides where Research is followed. The
library was read. The record holds the one passage cited, and the terms searched
for the other questions, on which it held nothing adequate. Record:
`pentaxis93-library: citations/escapewheel.org/2026-12-30-research-for-colleagues-design.md`.
It lists no correction to the catalogue.

## For the operator

**What a single page of Research is called.** It is a word the public reads, and
it says what this writing claims to be. A reader meets it in two places: before a
piece's title at a pass, now "Study: *the title*", and in the line over the list,
now "The Wheel's own research: what each study found, what it rests on, and what
it could not verify. The Library holds the source texts of others."

1. **No word of its own** (recommended). At a pass, "Research: *the title*". Over
   the list, "The Wheel's own research: what was found, what it rests on, and what
   is still open. The Library holds the source texts of others." Each page calls
   itself what it is. It is true of all three kinds and need not be chosen again.
   It leaves no short name for a page.
2. **Paper.** The word fellow researchers use. It suggests a review by a journal,
   which these pages have not had.
3. **Study,** as it stands. Nothing changes. An open test is not a study.
4. **Inquiry.** One word that fits all three, and an unusual one.

It was put to the operator through the liaison on 2026-12-30. By the Mayor's
charge the rest of the design does not wait for it. Until it is answered both
lines stay as they are. The answer changes those two lines and nothing else, in
part 1 if it comes in time and as a small change of its own if not.

## Unverified repository claims (for the plan)

- That the live host serves a `.csv` as text a browser and a program can take.
  The preview's list of types has no entry for one, and gains it. Look at the
  first offered file on the live site.
- That what the host counts leaves out a feed and an offered file, or shows them
  on the Statistics page in a way that does no harm.
- That a table's cells keep a space between them in the search text.
- That a table of ten one-letter columns with a name before them fits a 390 px
  screen without scrolling. The design holds either way.

## Mid-session asks

None

## Left to the plan

- How the feed shares its code with the site's own, such as the step that makes
  an address whole.
- How the library's accounting of a folder and its check of a PNG are shared.
- How the reading of Markdown is told which forms a text takes.
- The styles of a table's box, a picture, a note, and a correction's line.
- Which of the tests' made-up pieces carries what.
