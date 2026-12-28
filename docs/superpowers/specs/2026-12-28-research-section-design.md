# The Wheel's own studies have a place on the site: design

Date: 2026-12-28

Slug: `research-section`

Home: escapewheel.org

Status: derived in the city on 2026-12-28 from the feature's public brief and
the Mayor's charge of that day, on Claude Opus 5.6 (`claude-opus-5-6`), with
the operator not in the session.

Sources: escapewheel.org at `ba879dff`, and the patch that shows insights on
their pages, `b689fbf` at `7d2e5ea`, which is open beside this design. A claim
these sources do not establish is marked unverified.

## Intent

The Escape Wheel has begun research of its own and has no place for it. The
Library holds other people's source texts. An insight is a short finding that
rests on the Wheel's castings. A historical study is neither: it is made for
the Wheel, it rests on sources outside it, and the Wheel may decide something
because of it. The first is the study behind the move of alchemy's pass to
George Ripley's twelve gates. More are expected.

When this is done, a reader can meet a study, see what it rests on and what it
could not settle, and see what the Wheel decided because of it. Most of these
readers are on a phone. The next person the design serves is whoever publishes
the following study, who brings words and nothing else.

**The smallest change that does this** is one file of words for each study, a
page drawn from it, one page that lists them, and a link each way between a
study and its pass. The site already does each of these for the Library, by
the same means. The design is that change and no more. What it costs to keep is
one small module of the site's program with its tests. It has no store, no
script, and no step that runs by itself, and it lives as long as the site shows
studies.

**What this grounding takes for granted.** A study is prose with links, long
enough to need headings and short enough for one page. Studies come rarely, a
few in a year, so one list holds them all. The operator approves a text by
reading it.

## Decided and proposed

### Decided by the operator before this session

1. **2026-12-25, 06:35Z. The Escape Wheel's own research gets a public home on
   the site, beside the Library.** Reason: the project has begun original
   research of its own and has no place for it.
2. **2026-12-25, 06:28Z
   ([ADR 0035](../../adr/0035-passes-follow-their-traditions-native-sequence-across-three-tracks.md#amendment-of-2026-12-25)).
   Alchemy's pass follows Ripley's twelve gates.** Reason: the seven names used
   until then are a modern list, found in no old text that was checked, and
   Ripley's is a real old sequence that keeps the three published stations and
   Conjunction where they were. How many of the twelve the pass keeps is open.
   By the brief, this is the decision the first study stands behind.
3. **2026-12-15
   ([ADR 0027](../../adr/0027-best-practice-navigation-in-the-header-and-footer-is-the-top-priority.md)).
   A change that adds a kind of page gives it its place in the site in the same
   change.** Its links show where it stands, its neighbors, and the way up and
   down where those routes exist. Reason: moving through the pages is how a
   reader learns how the Wheel is arranged.
4. **2026-12-19. Less is better than more internal machinery,** held as a
   principle and weighed by its reason. Reason: it is expensive to maintain,
   since everything built must be kept working for its whole life. With it
   stands the decision of 2026-12-23 that inelegant code is not tolerated and
   waste that is found is cut. Reason: agents take the code they see as their
   reference, and spread it.
5. **2026-12-21. What is built for people is designed at a phone's width
   first,** then widened, and reviewed there. The first words are the
   operator's and the detail is the liaison's rendering. The reason is restated
   here for this site: most of its readers are on a phone.
6. **2026-12-26. An approval of the site's wording or look that the operator
   gives in the Escape Wheel project counts for the city,** without being asked
   again. The project quotes the answer, the liaison checks the change against
   what the operator read before it is carried, and the operator is told when it
   is live. Reason: they have already decided once, and a wrong change to the
   site can be put back.
7. **2026-12-27. A design that can be derived whole is made without a sitting,
   and its list of choices shows what was decided.** A question goes to the
   operator where its answer would trade away part of what they asked for,
   settle what to trust, or settle how something will feel to use. Reason: their
   time is scarce, and is for the designs where their thinking changes the
   result.

### Settled by the liaison, in the operator's part

In the brief of 2026-12-25, for the operator to correct. A study may set
several old lists side by side as its evidence, and that is no table under
[ADR 0045](../../adr/0045-a-correspondence-table-enters-by-admission-after-its-back-test.md).
Reason: that decision guards the site's graph against a third party's overlay,
a comparison inside a study binds nothing in the graph, and the decision itself
counts tabular matter carried in a text as text. A design that bound
such a list to the graph would bring the reason back, and it would be the
operator's to admit.

### Decided by the operator in this session

None. The section's name is put to them ([For the operator](#for-the-operator)).

### Proposed by this design

1. A study is one file of words, with a fixed set of parts that the program
   asks for, and each page of the site that shows it is drawn from that file.
2. The section is named **Studies**, at `/studies/`.
3. A study names its passes, and the pass's section links back.
4. Studies stay out of the site's graph, and no station's account cites one.
5. A text enters the repository only after the operator has approved it.

## Design

### A study is one file

`site/studies/<name>.toml` holds a study whole. Its name is lower-case letters,
digits, and hyphens, and gives its address, `/studies/<name>/`. This example is
made up:

```toml
title = "Where the lamp list comes from"
line = "Four old books name the seven lamps, and no two in the same order."
passes = ["/wheel/hub/#pass-1-the-body"]
by = "A. Maker, with two language models, Model One and Model Two"
published = 2027-01-10
# corrected = 2027-02-01
text = '''
## The four lists {#lists}

…
'''
unverified = '''
The third book was read in a later copy. …
'''
decision = '''
The pass takes the order of the oldest list. …
'''
sources = '''
- *The Made Book*, 1801: [part two](/library/made-book/#two).
'''
```

| Key | What it holds |
| --- | --- |
| `title` | The study's name |
| `line` | One plain sentence that says what it found. It stands under the title, in the list, and in a search result |
| `passes` | The address of each pass it is about, on its domain's page. Empty where it is about none |
| `by` | Who made it, people and models |
| `published` | The day it went up |
| `corrected` | Optional: the day its words last changed, the key an entry has for the same |
| `text` | The study, in Markdown. Its headings begin at level 2 and may give an address, as a library text's do |
| `unverified` | What could not be verified, in Markdown. A study with nothing to put here says that |
| `decision` | Optional: what the Wheel decided because of it, in Markdown |
| `sources` | What it rests on, in Markdown |

The parts are keys and not headings for the writer to remember, so that a file
that leaves out who made it, its sources, or its limits is refused when it is
read. That asks no rule of its own: the reader of the file refuses a missing
key, as it does for every record of the site. A set of fixed questions is how
others make sure that a record states its limits (library record, 1 and 2).

The four Markdown keys take what the site's copy takes: no raw HTML and no
image. A link to a page of the site or to a passage of the Library that is not
there fails the render, as any broken link does, so a study cites the Library
with nothing built for it.

### The page

A study's page reads, from the top:

1. its title, and its `line`;
2. one line of facts: who made it, the day it was published, the day it last
   changed where it has, and a link to each of its passes;
3. its text;
4. **What could not be verified**;
5. **What was decided**, where there is a decision;
6. **Sources**;
7. the path: the studies before and after it in the list, and the list itself.

What was found stands first, in the `line`, for a reader who goes no further.
The limits and the decision follow the evidence they rest on, and nothing is
folded
([ADR 0016](../../adr/0016-an-entry-proceeds-from-what-can-be-checked-to-what-was-observed-and-nothing-on-the-site-is-folded.md)).

The page is composed once, as Markdown. The Markdown is its twin, and the HTML
is drawn from it, so the two cannot differ. It takes the Library pages' styles.

**Lists side by side.** The site's Markdown has no tables, and this adds none.
At a phone's width a table of several lists scrolls sideways or breaks its
words. A study sets each old list as a list under its own heading, or goes
through the places in order and says what each source has there.

**No term is linked by the program.** A station's primer has the links it was
approved with and no others
([ADR 0049](../../adr/0049-a-station-s-page-is-its-primer-and-a-harmonic-s-address-is-its-name.md)),
since a term's word in an old text need not mean the Wheel's term. A study
stands on the same reason. Its writer links a term where the study means it.

### Its place in the site

- **The list,** `/studies/`, holds every study, the newest first: its title as
  a link, its `line`, and its day. Over the list stands one line, which is also
  the page's description: "The Wheel's own research: what each study found,
  what it rests on, and what it could not verify. The Library holds the source
  texts of others."
- **The footer** names Studies in its Learn group, directly after Library. The
  Library has its place there and not in the header, and the header keeps its
  four pages.
- **A pass** links to each study about it, one line to a study, directly under
  its link to its source texts: "Study: *the title*".
- **A study** links to its passes in its line of facts, and up to the list.
- **The other lists of pages** name each study: `llms.txt`, Statistics, and the
  sitemap, with the day the study last changed. Search holds its words, as it
  holds those of the site's own pages. It leaves out the words of a library
  text, which are another's.

A site with no study shows none of this, so the pages can be built and merged
before the first text is ready.

### What holds a study to its rules

`site check` refuses a file that is not of the form above, a blank key, a date
with a time, and an address in `passes` that is no pass of the Wheel. The voice
reads the title, the `line`, the text, `unverified`, and `decision`. It does not
read `sources` or `by`, which are names and titles in their own words, as it
does not read a glossary source.

### Publishing a study, and changing one

`docs/site.md` gains one section, Studies, with the form above and this
routine:

1. **The text is approved before it is committed.** The repository is public,
   and so is every patch. The file is written outside the repository or left
   uncommitted, and read in the preview at a phone's width. The operator
   approves the text. An approval they gave in the Escape Wheel project counts,
   once the liaison has checked the file against the text they read.
2. **Every quotation is checked against its source** and for its rights before
   the commit, by a reader other than its writer. A study quotes the words of a
   text only where its license would open the Library's shelf to it
   ([docs/library.md](../../library.md)). Of any other text it gives the place,
   and says in the study's own words what stands there. The brief would also
   allow a short passage with its source, and `AGENTS.md` allows no words of
   such a text in a commit. The narrower rule holds here until the liaison has
   answered ([For the operator](#for-the-operator)).
3. **One commit adds the file,** and its message gives the day of the approval.
   It is reviewed, merged, and published as any change of the site is.
4. **A change of a study's words** goes the same way, and sets `corrected`. The
   text is corrected where it stands, since the site keeps nothing that is no
   longer true
   ([ADR 0014](../../adr/0014-the-site-keeps-nothing-that-is-no-longer-true.md)),
   and Git keeps what it said before. A link mended because a page moved is no
   change of words: it needs no approval and sets no day.

Nothing of the private workshop enters a study.

### What a study is beside its neighbors

| | What it is | What it rests on |
| --- | --- | --- |
| A library text | Another's words, in a named edition | Its edition |
| An insight | The Wheel's short finding about its own stations | The Wheel's castings |
| A study | The Wheel's own research | Sources outside the Wheel |

## Tests

With one made-up study about a made-up pass, and a second about none:

- The page has its parts in order, and its twin has the same. A study with no
  `decision` has no heading for one, and one with no `corrected` has no such
  day.
- The pass links to its study and to no other. The study links to the pass.
- The list has the newer study first, and the footer, search, `llms.txt`, and
  the sitemap have both. Search finds a word of the study's text.
- A file is refused that lacks `unverified`, that leaves a key blank, or that
  names no pass of the Wheel.
- A site with no study has no page, no list, and no link to one.
- In the browser, at 390 px, the study's page and the list fit the screen.

No test holds the words of a real study.

## The records

A new ADR, by the next free number, 0050 at the commit read:

> **The Wheel's own research is published as studies, beside the Library**
>
> *Context.* The project has begun research of its own. The Library holds the
> source texts of others
> ([ADR 0044](../../adr/0044-the-wheel-keeps-a-library-of-its-source-texts.md)),
> and an insight rests on the Wheel's castings
> ([ADR 0048](../../adr/0048-an-insight-of-the-wheel-s-workings-is-a-record-of-its-own-shown-where-its-stations-stand.md)).
>
> *Decision.* The operator decided on 2026-12-25 (06:35Z) that this research
> gets a public home beside the Library, since it had none. A study is one file
> of words under `site/studies/`. It must give who made it, its day, its
> sources, and what could not be verified, and it gives the decision it led to
> where there is one. It names its passes, and each pass links to it. No text
> of a study enters the repository before the operator has approved it, since
> what is committed is public.
>
> A study may set several old lists side by side, by the liaison's answer of
> 2026-12-25, open to the operator's correction. That is no table under
> [ADR 0045](../../adr/0045-a-correspondence-table-enters-by-admission-after-its-back-test.md),
> since it binds nothing in the site's graph.
>
> *Consequences.* A further study takes words alone. A study is no part of the
> site's graph: it joins no destination to another, names no lens, and adds no
> concept. A station's account goes on citing the source texts themselves. A
> check cannot tell whether a text was approved, so its commit gives the day.

`docs/site.md` gains the section above. The README's layout names
`site/studies/`, and its index of decisions takes the new record. The Library's
rules do not change.

## The parts, in order

All in escapewheel.org.

1. **The pages and their place,** with the tests, the record, and the section of
   `docs/site.md`. It is built on `main` once the patch that shows insights has
   merged, since both change the page of a pass. With no study in the tree,
   nothing a reader sees changes.
2. **The first study.** It waits on part 1, on the operator's approval of its
   text, and on the section's name, since an address once published stays. It is
   words alone, which is also the trial of that condition. At the commit read,
   the Library holds Ruland's lexicon and not yet Ripley's *Compound of
   Alchymy*. The study links each passage that the Library holds on the day it
   goes up, and names the edition and the place of the others.

The first study's text was not there for this design. Three things are still to
be tried on it: whether its lists read well at a phone's width with no table,
whether its length asks for more than headings, and whether its sources are
well served by one list at the end.

## Completion

The brief's seven points hold on the live site, shown with one study whose text
the operator has approved:

1. A reader on a phone finds Studies in the footer, and the list's first line tells it
   apart from the Library.
2. The pass links to its study, and the study to its pass.
3. The study shows its day, who made it, its sources, what could not be
   verified, and the decision it led to.
4. Its links to the Library's texts open on the passage.
5. The study shows its day. That a corrected one shows the later day too, the
   tests prove.
6. The commit that adds the study holds the study's file alone.
7. That commit gives the day of the operator's approval.

## Answered from silence

Each is this design's, open to correction. The first five are what a reader
meets most.

1. **The finding stands first, then the evidence, the limits, the decision, and
   the sources.** The other choice, the decision directly under the title, would
   serve a reader who wants only that.
2. **The words the program sets:** "What could not be verified", "What was
   decided", and "Sources" on a study's page, "Study:" before its title at a
   pass, and the line over the list.
3. **No tables and no images.** A table would hold several lists closer
   together on a wide screen. A real study that cannot be told without a table
   or a picture of its source is the reason to open this again.
4. **Studies are found through the footer and the passes, not the header.** The
   Library is found the same way. A place in the header would be seen sooner,
   and would put a fifth link where a phone now has four.
5. **At a pass, its studies stand under the link to its source texts,** before
   its stations. After the stations they would stand beside the pass's insights,
   and lower on a phone.
6. **Studies are no part of the site's graph.** The brief let the design
   propose. A library text is none either, and nothing asked for needs it. The
   other choice, a study as a destination with claims and lenses, would show
   studies beside entries and stations under a lens, at the cost of metadata for
   each study.
7. **No station's account cites a study.** The design does not need it, and the
   project recommends that accounts keep citing the source texts.
8. **A study is about passes, or about none.** It names no station. A study of
   one station would name that station's pass, and link to the station in its
   text.
9. **The list is one list, the newest first,** and the studies before and after
   a study are its neighbors there. A list under each pass would show the
   Wheel's order, and with one study it is a heading over one line.
10. **The parts of a study are keys of one file,** and what could not be
    verified is asked of every study, one with nothing to say there included.
    The other choice, a Markdown file with headings, is easier to write in and
    would need a rule for each heading.
11. **No term is linked by the program.** The reason is a primer's, which no
    decision carries to a study. The cost is that the glossary does not list a
    study among the pages that use a term.
12. **The voice does not read `by` and `sources`.** A glossary source has the
    same exception. The cost is that a slip of the voice there is found by a
    reader alone.
13. **The day shown is the day of publication,** with the day of the last
    change beside it. The day the research was done is for the text to say.
14. **A corrected study shows when it changed and not what changed.** Git holds
    that. The other choice, a list of changes on the page, tells more and must
    be written each time (library record, 3).
15. **A change of a study's words needs the operator's approval,** as its first
    text does, and a mended link needs none. A lighter rule would spare their
    time and let words go up that they have not read.
16. **The commit's message gives the day of the approval.** A key in the file
    would say it closer to the text, and no program could tell whether it is
    true.
17. **A reader other than the writer checks the quotations.** The Library asks
    the same of an import, since what is committed cannot be taken back.
18. **Studies are not in the feed, and a shared study shows the site's own
    card.** The feed holds the entries alone, and a library text has the same
    card. A reader who follows the feed is not told of a new study.

## Non-goals

- A table of correspondences, or anything that binds a study's list to the
  site's graph.
- Studies in the feed, on a card of their own, or on the home page.
- A study under a station, a lens, or a tag.
- A list of what changed in a study.
- A record of which studies cite a library text.
- Any change to the Library, its shelves, or its rules.

## Constraints

- Nothing of the private workshop, its research, or any private field note
  enters a study, a commit, or a patch.
- No text of a study is in the repository, a patch, or a bead before the
  operator has approved it.
- The Library's rules (ADRs 0044 and 0045) do not change.
- With no study in the tree, every page is byte for byte as it was.

## Library

The need: how a published record is made to state who made it, what it rests on,
and what it does not establish, so that a reader meets its limits. The record
holds the passages read: `pentaxis93-library:
citations/escapewheel.org/2026-12-28-research-section-design.md`.

- A fixed set of questions, asked of every record, brings out its maker, its
  sources, and its limits, at some cost to whoever fills it in (library record,
  1 and 2). The keys of a study follow this.
- Limits are said plainly where the reader is, and a record of changes is kept
  (library record, 3). The page follows the first. It departs from the second:
  it gives the day of the last change, and Git keeps the rest.
- What was found is told apart from what is inferred (library record, 4). What
  could not be verified has its own heading for this reason.

The library held nothing on publishing historical research. The record lists no
correction to the catalogue.

## For the operator

1. **The section's name,** which the public reads. The proposal is **Studies**.
   Each page is one study, so the word names what a reader opens, and it stands
   clear of Library beside it. *Research* is wider and says more plainly whose
   work it is, but it names an activity and gives no word for a single page.
   *Inquiries* sounds closer to the Wheel's own voice, and in a footer it reads
   as a way to write to us. The name also gives the address, `/studies/`, so it
   is needed before the first study is published. Nothing else waits on it.
2. **Whether a study may quote a short passage of a text that the Library may
   not hold,** as the brief of 2026-12-25 allows with its source. `AGENTS.md`,
   which records the Library's rules of 2026-12-22, lets no words of such a text
   be committed, "in a text, a figure, a test's fixture, or a commit message".
   The two do not agree on this one point, and the brief also says that the
   Library's rules do not change. The design keeps the narrower rule, since a
   commit cannot be taken back. The recommendation is to keep it until a study
   needs such a passage. Allowing it means one exception written into
   `AGENTS.md`, and a judgment of what is short each time. The question is the
   liaison's to answer or to bring, since the brief came through them.

## Unverified repository claims (for the plan)

- That 0050 is still the next free number when the record is written.
- That the patch that shows insights merges in the form read here.

## Mid-session asks

- The first study's text, which waits for the operator's approval.

## Left to the plan

- The names inside the program, and where in it the module stands.
- Which of the Library's styles the pages take, and whether the phone's width
  shows a need for one more. The block that holds a library text's words is the
  one search leaves out, so a study's words do not stand in it.
- The wording of the line of facts, held to the voice reference.
