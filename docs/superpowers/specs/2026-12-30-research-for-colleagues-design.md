# Research serves fellow researchers: design

Date: 2026-12-30

Slug: `research-for-colleagues`

Home: escapewheel.org

Status: derived in the city on 2026-12-30 from the feature's public brief and
the Mayor's charge of that day, on Claude Opus 5.6 (`claude-opus-5-6`), with
the operator not in the session. Reviewed the same day by a model of another
family, and revised to [that review](#the-outside-review). Then revised to the
liaison's two corrections of that day, on a file the text does not name and on
the sentence for the page on the method. Approved by the
liaison on 2026-12-30 at `8d7d31672fb19c463350a41080b807f431f4855f`.

Sources: escapewheel.org at `d9e7c646`. A claim these sources do not establish
is marked unverified.

This design replaces these choices of
[the Research section's design](2026-12-28-research-section-design.md): that
its pages are few; that they are in no feed; that each is one file of words; that
its text takes no image and no table; and that a corrected page shows a day
alone. Everything else in that design stands. A page of the section is called a *piece*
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
loaded, files beside a piece that its text links, a list of corrections in place
of one day, three forms of Markdown that the site's parser already knows, and
one link in each of two pages. The design is that change. It adds no script, no
store, and no step that runs by itself. What it costs to keep is one short
function that writes a feed, one check that a piece's folder holds the files its
text names and no other, and their tests. It lives as long as the section does.

**What this grounding takes for granted.** A colleague who follows Research need
not want each new watch face, and the reverse. A piece is still one page of prose
with evidence in it. A table in a piece is small enough to be argued from, and a
larger one is offered as a file.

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
   adds a kind of page gives it its place in the same change. Reason: moving
   through the pages is how a reader learns how the Wheel is arranged. Research
   is not a new kind of page, and the ways to it are asked for by the brief.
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
10. **2026-12-23. Inelegant code is not tolerated,** and an elegance gate stands
    at the design and at the review. Reason: agents take the code they see as
    their reference, and waste enters at both places.
11. **2026-12-18
    ([ADR 0039](../../adr/0039-the-code-is-under-mit-the-content-under-cc-by-4-0-and-a-face-is-content.md)).
    The content is under CC BY 4.0,** which grants the maker's own rights alone.
    On 2026-12-19 the operator had the site say so to its readers. Reason: the
    content is every visitor's to use, and nowhere on the site was that said.
12. **2026-12-03
    ([ADR 0016](../../adr/0016-an-entry-proceeds-from-what-can-be-checked-to-what-was-observed-and-nothing-on-the-site-is-folded.md)).
    Nothing on the site is folded.** Reason: folds were easy to miss, and content
    is edited until it is fit to show.
13. **2026-11-19. No test freezes approved text.** Reason: an approval is not a
    lock, and such a test guards nothing that a review does not.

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
2. A piece's files stand in a folder beside its text. What the text links or
   shows is published, and `site check` refuses anything else in the folder
   before it can be committed.
3. A piece lists its corrections, each with its day and what it changed.
4. A piece's Markdown takes tables, pictures, and notes.
5. The page on the method and the colophon each link Research in their own
   words, in the same publication as the first piece.
6. The list of the pieces stays one page, the newest first.

## Design

### A feed of its own

`/research/feed.xml` is an Atom feed of the pieces, the newest first. It tells a
colleague that there is something to read and leads them to it. The piece itself,
with its tables, pictures, and notes, is read on its page.

| Of the feed | |
| --- | --- |
| `<title>`, `<subtitle>` | "Research · escapewheel.org", and the line that stands over the list |
| `<id>`, and the link to its page | The list's whole address |
| The link to itself | `https://escapewheel.org/research/feed.xml` |
| `<author>` | escapewheel.org, as the site's feed has it |
| `<updated>` | The latest instant of any item |

| Of an item | |
| --- | --- |
| `<title>` | The piece's title |
| `<id>`, and the link | The piece's whole address, which never changes. A second link leads to its twin |
| `<published>` | The day it went up, at midnight UTC |
| `<updated>` | The same, until there is a correction. Then the day of the last one, with the number of corrections so far counted as seconds from midnight, so that a second correction on one day moves it too |
| `<summary>` | The piece's first paragraph |

The order follows the day each went up, and a correction does not move it.

**Why not `/feed.xml`.** The two addresses can be followed apart, by a reader who
wants one, and together, by a reader who wants both. Feeds can be combined by
whoever reads them (library record, 1). A single feed would leave the first
reader no choice. The welcome also promises the present feed for "new watch faces
and songs", its items follow rules made for castings, and the program that puts
songs on YouTube reads it. So `/feed.xml` does not change by a byte.

**Where a reader finds it.** The list, `/research/`, says so in one line under
its description: "Follow new research by [its own feed](/research/feed.xml)." Its
twin says the same. The list and each piece name it in their head, before the
site's feed, so that a feed reader given either address finds it. `llms.txt`
names it in its Research group. The footer's Feed link stays the site's own, on
these pages too. A site with no piece has no such feed and no link to one.

### A piece's files

A piece `site/studies/<name>.toml` may have a folder beside it,
`site/studies/<name>/`. Its text reaches a file there in one of two ways:

| File | What it is | In the text |
| --- | --- | --- |
| `.csv`, `.json`, `.txt`, in UTF-8 | A file offered to a colleague | A link: `[the table of answers](/assets/research/<name>/answers.csv)` |
| `.png` | A picture the page shows | A picture: `![What it shows.](/assets/research/<name>/lattice.png)` |

A file's name is lower-case letters, digits, and hyphens before its ending.

**What is published is what the text names, and the folder holds nothing else.**
The program reads the links and pictures of the text and publishes those files.
`site check` refuses every other file in `site/studies/`. A file the site does not
serve would still be public for good once it was committed, and a table of raw
answers can carry something private more easily than prose does. So the refusal
comes before the commit and does not depend on someone noticing: the check reads
what is on the disk, committed or not, hidden files among it, and
[the routine](#the-routine) has it run before anything is committed. The Library's
folder is guarded in the same way, by a walk that this one can share. What the
check cannot tell is whether a file that the text does name holds something
private. The second reader reads for that.

**A page and its evidence arrive together.** Both kinds are served under
`/assets/`, where a file's address carries the hash of its bytes
([ADR 0021](../../adr/0021-a-page-names-its-assets-by-their-bytes-and-publishing-keeps-earlier-sets.md)),
as a figure of a library text is. A cached page therefore never leads to a later
table than the one it argues from. The lasting address is the piece's own: a
colleague cites that, and finds there the files as they now stand. The hash in a
file's name tells them which version they hold. After a correction the file's
earlier address lasts one more day, and its earlier bytes stay in the
repository's public history.

**An offered file is served as it was committed.** The step that writes hashed
addresses into the site's text files reads `.json` and `.txt` today, and would
change or refuse a file that happens to hold such an address. It leaves a piece's
files alone.

**Why these kinds.** What is committed is public for good. A text file can be
read whole before that happens, and it opens on any machine. A spreadsheet, an
archive, or a PDF can hold what nobody saw. CSV is the usual form for a table.

`site check` refuses, in `site/studies/`, whatever is neither a piece's own
`.toml` nor a file that its text names: a file beside those, a hidden one, one in
a folder below, one in a folder that no piece has, and a symbolic link, wherever
it leads.

It refuses, in a piece's text:

- an address under `/assets/research/` that is not a file of that piece's own
  folder, of a kind and a name given above, or that is reached by a symbolic
  link;
- a picture from anywhere else, and one with no description;
- an offered file that is not UTF-8;
- a picture that is not one whole PNG with nothing else inside it, by the check
  that a library figure has.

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
it, and none is taken out. The page shows them under the line of facts, one
paragraph to each, in that order:

> Published 2027-01-05 · About Pass 1 · The body
>
> Corrected 2027-02-01: The second list had two names in the wrong order. The
> finding stands.

The line of facts then no longer gives a corrected day of its own. The twin shows
the same. The sitemap takes the last day.

**Why a list and not the last correction alone.** A colleague who read the piece
in January and comes back in April needs every change since. A dated list of
errata is also the convention of the field. The text itself is still corrected
where it stands (ADR 0014): the note says what was changed, which stays true.

`changed` is one paragraph of Markdown, read by the same rules as the text, so
that the page and the twin say the same. It is not blank, and the voice reads it.
A day is a date alone, not before the piece went up, and not before the
correction above it.

**What is a correction.** A change of the piece's words; of the edition or
passage that a citation leads to, even where no word changes, since it changes
what the reader is asked to trust; and a file or picture replaced or taken out.
An address mended so that it leads to the same passage of the same source is
none, as before.

### A table, a picture, and a note

A piece's text takes three forms more than the site's other Markdown. One reading
of it serves everything that is made from it: the page, the first paragraph, the
files it names, and what is checked. The library's texts and the site's copy take
none of the three by this change, since
[docs/library.md](../../library.md#the-library-step) keeps a text's tabular matter
out of rows and columns, for a reason that does not reach a piece's own table.

**A table** is written with pipes. One that is wider than the screen scrolls
within its own box, by touch and by keyboard, so the page never moves sideways
and no answer is out of reach. Its first column stays in view meanwhile, and so a
reader can always tell whose answer they are looking at. That each column can be
matched with its question on a phone is the writer's to see to and the second
reader's to try. The page on the method does it with a letter over each column
and the questions above. A table too large to be argued from is offered as a
file, with the rows that carry the argument in the text.

**A picture** takes the width of the text at most. What it needs to say can be
read at a phone's width and in both themes. Its description says what it shows,
for a reader who has only the twin or a voice.

**A note** is written as Markdown writes a footnote, `[^1]` at the claim and
`[^1]: …` at the end of the text, under a heading of its own. The mark leads to
the note, and the browser's own way back returns the reader to the claim, which a
test tries. A note gives the edition and the exact place, and links the passage
where the Library holds it.

**The first paragraph** still stands for the piece in the list, in its page's
description, in search, in `llms.txt`, and in the feed. A note's mark in it is
left out there.

**Search** holds the words of tables and notes with the rest of the text. It
leaves out the notes' marks and, as it does today, a picture's description.

**The voice** reads the words of a cell and of a note, each as a block of its
own, so that a quotation left open in one cell does not hide the next.

### The way to Research

Two sentences of the site's copy change.

- **The page on the method,** at the end of "What is exact and what is chosen",
  after it says what has not been tested, gains a paragraph: "The Wheel's own
  [research](/research/) is published with what it rests on and what could not
  be verified." There a reader who doubts the method has just been told where its
  evidence ends. The sentence is true from the day it goes up, whatever the first
  piece is about, since the routine asks both things of every piece. It promises
  no result on the method and no open test, of which there may be none that day.
- **The colophon's** sentence on the license names it: "The faces, the entries,
  the [research](/research/) with its files, and the craft are anyone's to use,
  share, and adapt under Creative Commons Attribution 4.0 International." It
  grants nothing new. The README already puts `site/studies/` under that license,
  and a colleague who takes a table needs to be told so on the site. The
  colophon's next paragraph, by which a quotation from another's work is its
  author's, holds for a piece and its files too.

**Both go up with the first piece.** They are a commit of their own in the change
that carries it, published in the same `site publish`, so that Research is never
public without them and the piece's own commit still holds the piece alone. They
cannot go before it, since a link to a section with nothing in it fails the
render.

The alternative was for the program to write both only where there is a piece. It
would leave two conditions in the code that are never false again.

### More pieces than a few

The list stays one page with every piece on it, the newest first, each with its
title, first paragraph, and day. It is the simplest form that serves the pieces
now in view, search narrows it, and it can be changed when a reader cannot find
their way in it. There is no paging, no tag, and no field for what kind of piece
it is: a title and a first paragraph say that.

Publishing a piece takes its text, its files where it has any, and the routine.
Nothing in the program names a piece or counts them.

### The routine

`docs/site.md` changes under Research. Its table of keys and its account of what
a text takes follow the sections above, and the routine gains:

- **The writer** looks at each table and picture at a phone's width, in both
  themes, and follows each note and back.
- **The second reader** reads the whole of what is to be committed, each file
  with it, before any commit. A file holds what the text says it holds, nothing
  private, nothing of the private workshop, and no more of another's text than a
  piece may quote. A picture shows nothing else. A note's place is as its source
  has it.
- **An open test** says what to do, what would count for and against, and that
  results go to the contact address in the colophon. What a stranger sends goes
  into no piece without a decision of the operator's.
- **The operator** approves the text with its files. The liaison compares the
  final text, files, and corrections with what they read, before the first
  public commit.
- **Whoever commits** first runs `target/bin/site check` on the working tree,
  after the last change to the text or its folder, and commits only when it
  passes. A change after that means running it again.
- **One commit** adds the text and its files, and nothing else.
- **Whoever publishes** opens each offered file on the live page, compares its
  bytes with the committed ones, and sees that the browser takes it for what it
  is. With the first piece they also open the feed.

A correction goes the same way.

## Tests

On the made-up pieces that the tests already have. One of them gains a folder
with an offered table and a picture, a table of ten questions wide enough to
scroll, two notes, one of them in its first paragraph, and two corrections of one
day.

- The feed is well formed, with its own title, address, and link to itself. It
  holds the pieces, the newest first, each with its address as its `<id>`. Each
  of the two corrections moved `<updated>`. `/feed.xml` is the same bytes with
  pieces and without them.
- The list, its twin, each piece, and `llms.txt` name the feed. A site with no
  piece has no feed of theirs and no link to one.
- An offered file is served with the bytes that were committed, one of them a
  `.txt` that holds an address under `/assets/`. The page and the twin lead to it
  and to the picture by their hashed addresses.
- `site check` refuses a file that the text does not name, in each of the places
  given under [A piece's files](#a-pieces-files), in a tree where nothing is
  committed. It passes the same tree once that file is gone.
- It refuses each other thing named under [A piece's files](#a-pieces-files),
  a correction before the piece's day or out of order, and one with no words.
- Page and twin show both corrections, in order. The sitemap has the later day.
- The list, the page's description, `llms.txt`, and the feed's summary hold the
  first paragraph without its note's mark. Search finds a word of a later cell
  and a word of a note, and holds no mark.
- A library text with pipes or a caret in it reads as it did before.
- In the browser, at 390 px, the page with the table, the picture, and the notes
  does not move sideways. The last column can be reached by touch and by
  keyboard, with the first still in view. A note's mark leads to its note, and
  the way back brings the claim into view again.
- With the first piece's change: the page on the method and the colophon, and
  their twins, lead to Research.

No test holds the words of a real piece, and none pins the wording of the site's
copy. The tests that now look for "Study" and for the line over the list look for
the links they stand beside instead.

## The records

[ADR 0050](../../adr/0050-the-wheel-s-own-research-is-published-as-studies-beside-the-library.md)
is amended, and its line in the README's index with it:

> Amended 2026-12-30 by
> [this design](../superpowers/specs/2026-12-30-research-for-colleagues-design.md),
> which carries out the operator's decision of 28 December that the section
> serves fellow researchers. What follows are the design's choices. They replace
> those of the first specification that a study is in no feed, is one file of
> words with no image and no table, and shows only the day it was corrected.
> Pieces have a feed of their own, so that a reader can follow them or the faces
> or both. A piece may have files beside it, of kinds that can be read whole
> before they are public. The site publishes those that its text names, under
> addresses that carry their hash, so that a page and its evidence arrive
> together. `site check` refuses any other file there, and the routine runs it
> before the commit, since what is committed is public whether or not the site
> serves it. A piece lists its corrections, each with its day and what it changed,
> so that a reader who has cited it can tell what is different. By the liaison's
> reading, open to the operator's correction, a piece's files are published under
> the same approval as its text.

The other documents that change with it: `docs/site.md`, as above, with the feed
beside the site's own; and `README.md`, whose layout says that `site/studies/`
holds each piece and its files.

## The parts, in order

All in escapewheel.org.

1. **The feed, the files, the corrections, and the three forms,** with their
   tests, the record, and the documents. It waits on nothing. With no piece in
   the tree, nothing a reader sees changes. It is looked at in the preview, at a
   phone's width, on the made-up pieces. It is done when it is merged.
2. **The two sentences of copy,** with the test sites that need it dropping the
   two links, as they drop the colophon's link to the Library. They are a commit
   in the change that carries the first piece, and whoever publishes that piece
   carries them and looks at both links on the live site. It is done when they are
   live.

The first piece is research-section's and does not wait for this design. A piece
that needs a table, a picture, a note, or a file waits for part 1. If one is
published before part 1 is merged, part 1 carries the two sentences, and gives
any correction that piece has had its words, which are approved as any words of a
piece are.

## Completion

On the live site, with one piece whose text the operator has approved:

1. A feed reader given `/research/` finds the feed and shows the piece.
2. The page on the method and the colophon each lead to Research.
3. `/feed.xml` is unchanged by all of this.

That a piece can carry a file, a table, a picture, and a note, and what a
corrected one looks like, the tests show on made-up pieces, and the feature does
not wait for a real one that has them.

## The outside review

By `gpt-6.2-sol`, as the run's own record shows, on 2026-12-30. It read this spec
at `b4a1fd48` and escapewheel.org at `d9e7c646`, and the checkout that serves the
site at `44f838f0`. It ran no build. It could not open the city's own records and
checked the decisions against the brief and the public records. Its verdict was
approvable after revision, with three findings blocking, nine that should be
fixed, and one minor.

| | Finding | Resolution |
| --- | --- | --- |
| 1 | An offered file at a plain address can part from the page that cites it, and the asset step can change its bytes | Taken. Files are served under their hash, and that step leaves them alone |
| 2 | The two links would come after the first piece, with nobody to carry them | Taken. They are published with it, by whoever publishes it |
| 3 | The Library section names a private store, and the feed's reason leans on the record for more than it says | The second half is taken. The first is declined: `AGENTS.md` lets a private repository be named with a file's path, the rule on work-store identifiers is about the ids of work items, and the published plans here name such a record in the same form |
| 4 | The feed's own fields are open, and two corrections of one day bear one instant | Taken |
| 5 | A whole piece in the feed needs link handling that does not exist | Taken. An item has the first paragraph and the links |
| 6 | A piece's text has more readers than the design names | Taken, with one reading for all, and what search and the voice take is stated |
| 7 | The phone test proves less than the brief asks | Taken. A row keeps its name in view, a keyboard reaches each column, and the way back from a note is tried |
| 8 | Share the PNG check, and publish only what the text names, with no walk of the folder | Taken for the PNG check and for what is published. The folder is walked all the same, by the liaison's correction ([Answered from silence](#answered-from-silence), 8) |
| 9 | A changed citation, a file taken out, and the liaison's comparison are left implicit, and a correction's characters can mean two things | Taken. `changed` is Markdown in both, by which its characters mean the same |
| 10 | Readers among the tests and fixtures are missing | Taken as the plan's floor ([Left to the plan](#left-to-the-plan)) |
| 11 | Decisions are recorded with a wider scope or with reasons that were not given, and some are missing | Taken for the scope of the decision on navigation and for the missing ones. Declined for the reasons given with the decisions on mistakes, on convention, and on raw answers: each stands in the decision's own record, which the review could not open |
| 12 | A weekly rate, a lettered table, a picture's ground, and a wide ban on programs are assumptions | Taken. All four are gone |
| 13 | What the host counts can be settled from its source, and the file types need an owner | Taken |

## Answered from silence

All by the designer, on 2026-12-30, but for 8 and what 14 says of the first
sentence, which are the liaison's of the same day. Those marked † came with the
triage of the review.

1. **A feed of its own** and not a place in `/feed.xml`. Not taken: one feed for
   everything, which would give one address to follow and need no second
   function; and a third feed that joins both.
2. **An item carries the first paragraph,** and not the whole piece.† Not taken:
   the whole, which the site's feed gives for an entry, and by which a colleague
   could read a piece without leaving their feed reader.
3. **An item's instant is midnight UTC,** with its corrections counted in
   seconds.† Two pieces of one day bear one instant.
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
7. **An offered file's address changes with its bytes.**† Not taken: a plain
   address that lasts, which a colleague's program could go on fetching, but which
   a cached page could follow to a later table than its own.
8. **A file that the text does not name is refused before the commit.** The
   liaison's, by its own judgment. Reason: what is committed is public for good,
   and by the standing decision of 2026-12-23 a guard against private data
   getting out, or against what cannot be undone, stays strict whatever it costs.
   Not taken: leaving it to the second reader's eye, as the review advised and
   the design first had it, which would save one check but rests on someone
   noticing.
9. **Every correction is kept.** Not taken: the last alone.
10. **No way back from a note** but the browser's own. Not taken: an arrow after
    each note, which is a common convention. It would take code to place, and the
    way back is one gesture on a phone.
11. **The first column of a wide table stays in view.**† Not taken: a table that
    scrolls whole, which would part an answer from its row.
12. **Search leaves out a picture's description.**† It does so for every page
    today.
13. **The folder and the code keep the name `studies`,** and `docs/site.md` says
    once that every kind of piece is kept there. Not taken: renaming both, which
    would touch every file of the section for a name no reader sees.
14. **The two sentences of copy are published with the first piece,**† and their
    words are the design's. Not taken: written by the program where there is a
    piece. That the sentence on the page on the method must be true whatever the
    first piece is, is the liaison's. Not taken for it: naming results on the
    method and open tests, which would tell a reader who doubts it more, but
    might not be true that day.
15. **The colophon's license sentence names the research.** It states a license
    the README already gives.
16. **No mark for the kind of piece.** Not taken: a field and a label, by which a
    reader could find the open tests alone.
17. **One list with no paging.** Not taken: a page for each year.

## Non-goals

- A way for anyone to send something in through the site.
- Whether a station's account may cite a piece, which stays the operator's.
- A form for citing a piece, a DOI, or an archive elsewhere.
- Comments, a mailing list, or a count of a feed's followers.
- Tables, pictures, or notes in the site's other copy.

## Constraints

- No piece, and no file of one, is committed before the operator has approved it,
  and no file that its piece does not name is committed at all.
- With no piece in the tree, the site a reader sees is the same as before.
- `/feed.xml`, its items, their ids, and their instants do not change.
- The Library's rules and its texts do not change.
- Page and twin say the same.
- The project's lattice program is not offered as a file before the factory's
  Rust version of it exists.
- The tests' made-up sites hold no piece of the repository's, so a real piece
  never breaks a test.

## Library

Need: whether a site with two bodies of work for two audiences should carry them
in one web feed or two, a trade-off that decides where Research is followed. The
library was read. The record holds the one passage cited, that feeds can be
combined. The judgment between one feed and two is the design's. The record also
gives the terms searched for the design's other questions, by which nothing that
bears on them was found. Record:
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

- That the live host serves a `.csv` as a type that a browser and a program can
  take. Whoever publishes the first offered file looks. The preview's list of
  types and the browser tests' server have no entry for one, and gain it, and the
  latter one for `.txt`.
- That a feed reader finds the feed from the head of `/research/`. Whoever
  publishes the first piece looks.

## Mid-session asks

None

## Left to the plan

- How the site's feed and this one share what they have in common, if anything.
- How the reading of Markdown is told which forms a text takes, and how the voice
  takes a cell and a note.
- The styles of a table's box, a picture, a note, and a correction. The library's
  rule for a picture holds under `.reading`, which search leaves out, so a piece
  cannot stand in that box.
- Which of the tests' made-up pieces carries what. Their readers, as a floor:
  `tools/site/tests/studies.rs`, whose corrected piece and site with no study
  both change; `tools/site/tests/common/mod.rs` and `tools/test/chord-site.sh`,
  which make the sites and adapt the copy of the two pages; the journey in
  `tools/frames/test-site.mjs`; and the list of what a published site holds at
  its top in `tools/site/tests/publish.rs`, which does not change.
- Nothing for Statistics: the host counts pages, their twins, songs, and four
  named files, and none of these is one.
