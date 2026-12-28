# The Wheel's own studies have a place on the site: design

Date: 2026-12-28

Slug: `research-section`

Home: escapewheel.org

Status: derived in the city on 2026-12-28 from the feature's public brief and
the Mayor's charge of that day, on Claude Opus 5.6 (`claude-opus-5-6`), with
the operator not in the session. Reviewed the same day by a model of another
family, and revised to [that review](#the-outside-review).
Approved by the liaison on 2026-12-28 at
`720f3abc767354c73740799e54dab25ee74b049f`.

Sources: escapewheel.org at `7d2e5eac`, whose pages show insights. The design
was first written against `ba879dff`. A claim these sources do not establish is
marked unverified.

## Intent

The Escape Wheel has begun research of its own and has no place for it. The
Library holds other people's source texts. An insight is a short finding that
rests on the Wheel's castings. A historical study is neither. The first is the
study behind the move of alchemy's pass to George Ripley's twelve gates. More
are expected.

When this is done, a reader can meet a study, see what it rests on and what it
could not settle, and see what the Wheel decided because of it. Most of these
readers are on a phone. The next person the design serves is whoever publishes
the following study, who brings words and nothing else.

**The smallest change that does this** is one file of words for each study, a
page drawn from it, one page that lists them, and a link each way between a
study and its pass. The site already draws pages, lists, and links of this kind
for the Library. The design is that change and no more. What it costs to keep is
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
   change:** where it stands, its neighbors, and the way up and down. The links
   follow the subject's own structure, in the site's spare voice, with no
   apparatus laid over it. Reason: moving through the pages is how a reader
   learns how the Wheel is arranged.
4. **2026-12-19. Less is better than more internal machinery,** held as a
   principle and weighed by its reason. Reason: it is expensive to maintain,
   since everything built must be kept working for its whole life. With it
   stands the decision of 2026-12-23 that inelegant code is not tolerated and
   waste that is found is cut. Reason: agents take the code they see as their
   reference, and spread it.
5. **2026-12-21. What is built for people works on a phone first.** That it is
   designed at a phone's width, then widened, and reviewed there is a reading of
   those words that the liaison shares. This design's own reason to hold to it
   is that most of the site's readers are on a phone.
6. **2026-12-26. An approval of the site's wording or look that the operator
   gives on a card in the Escape Wheel project counts for the city,** without
   being asked again. It covers wording and look alone. The project quotes the
   answer, the liaison checks the change against what the operator read before
   it is carried, and the operator is told when it is live. Reason: they have
   already decided once, and a wrong change to the site can be put back.
7. **2026-12-27. A design that can be derived whole is made without a sitting,
   and its list of choices shows what was decided.** A design goes to a sitting
   where the brief already shows a point that would trade away part of what the
   operator asked for, settle what to trust, or settle how something will feel
   to use. Where such a point appears midway, that one question goes to them
   with its background. Reason: their time is scarce, and is for the designs
   where their thinking changes the result.

### Settled by the liaison, open to the operator's correction

1. **2026-12-25, in the brief. A study may set several old lists side by side as
   its evidence,** and that is no table under
   [ADR 0045](../../adr/0045-a-correspondence-table-enters-by-admission-after-its-back-test.md).
   Reason: that decision guards the site's graph against a third party's
   overlay, a comparison inside a study binds nothing in the graph, and the
   decision itself counts tabular matter carried in a text as text. A design
   that bound such a list to the graph would bring the reason back, and it would
   be the operator's to admit.
2. **2026-12-27, on the decision of that day.** A question is the operator's also
   where its answer would define who the project is, and where it is in doubt
   whether a question is theirs, it goes to them.
3. **2026-12-28, on a question of this design. A study may quote a short passage
   of a text that the Library may not hold,** as the brief says. Reason: the rule
   in `AGENTS.md` came in with the Library's rules and guards the shelf, a
   sentence quoted as evidence with its author and place keeps no text, and the
   site already publishes one. What must hold with it is in
   [Publishing a study](#publishing-a-study-and-changing-one).

### Decided by the operator in this session

None. The section's name is with them ([For the operator](#for-the-operator)).

### Proposed by this design

1. A study is one file: its text, and beside it only what the site needs to
   list, date, and place it.
2. The section is named **Studies**, at `/studies/`. *Superseded on 2026-12-28,
   here and wherever this design gives the name or the address: the operator
   named it **Research**, at `/research/`, since it now serves colleagues too,
   with studies, results on the method, and open tests
   ([ADR 0050](../../adr/0050-the-wheel-s-own-research-is-published-as-studies-beside-the-library.md)).*
3. A study names its passes, and the pass's section links back.
4. Studies stay out of the site's graph, and this change lets no station's
   account cite one.
5. A text enters the repository only after the operator has approved it.

## Design

### A study is one file

`site/studies/<name>.toml` holds a study whole. Its name is lower-case letters,
digits, and hyphens, and gives its address, `/studies/<name>/`. This example is
made up:

```toml
title = "Where the lamp list comes from"
passes = ["/wheel/hub/#pass-1-the-body"]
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
| `title` | The study's name |
| `passes` | The address of each pass it is about, on its domain's page. Empty where it is about none |
| `published` | The day it went up |
| `corrected` | Optional: the day its words last changed, the key an entry has for the same |
| `text` | The study, in Markdown, as the operator approved it. Its headings begin at level 2 and may give an address, as a library text's do |

Who made it, its sources, what could not be verified, and the decision it led to
are the writer's to say, in the text, where each serves the argument. The
program does not ask for them. It could see that something was written and not
whether it says anything. The second reader looks for each one
([Publishing a study](#publishing-a-study-and-changing-one)).

The text takes what the site's Markdown takes: no raw HTML, no image, and no
table. A link to a page of the site or to a passage of the Library that is not
there fails the render, as any broken link does, so a study cites the Library
with nothing built for it.

### The page

A study's page has its title, one line of facts, its text, and the path at the
foot. The line of facts gives the day it was published, the day it was corrected
where it has been, and a link to each of its passes. The path leads to the
studies before and after it in the list, and to the list. Nothing is folded
([ADR 0016](../../adr/0016-an-entry-proceeds-from-what-can-be-checked-to-what-was-observed-and-nothing-on-the-site-is-folded.md)).
The page has a Markdown twin that says the same, and takes the Library pages'
styles.

The text's first paragraph stands for the study in the list and in a search
result, so a study opens with what it found.

**Lists side by side.** The first study is written for the Markdown the site
has: each old list under its own heading, or the places in order with what each
source has there. If the approved text cannot be read well at a phone's width in
that form, or loses evidence by it, that one point comes back through the
liaison, with the case in hand.

**No term is linked by the program.** A station's primer has the links it was
approved with and no others
([ADR 0049](../../adr/0049-a-station-s-page-is-its-primer-and-a-harmonic-s-address-is-its-name.md)),
since a term's word in an old text need not mean the Wheel's term. A study
stands on the same reason. Its writer links a term where the study means it.

### Its place in the site

- **The list,** `/studies/`, holds every study, the newest first: its title as
  a link, its first paragraph, and its day. Over the list stands one line, which
  is also the page's description: "The Wheel's own research: what each study
  found, what it rests on, and what it could not verify. The Library holds the
  source texts of others."
- **The footer** names Studies in its Learn group, directly after Library. The
  Library has its place there and not in the header, and the header keeps its
  four pages.
- **A pass** links to each study about it, one line to a study, directly under
  its link to its source texts: "Study: *the title*". Its stations and its
  insights stay as they are.
- **A study** links to its passes in its line of facts, and up to the list.
- **The other lists of pages,** search, Statistics, `llms.txt`, and the sitemap,
  name the list and each study as they name other pages. The sitemap gives a
  study's day, the corrected one where there is one. Search holds a study's
  words, as it holds those of the site's own pages.
- **Without script,** the search page says that the Wheel and the glossary lead
  to every page. A study about no pass is reached from neither, so the line
  names Studies too where there are any.

A site with no study shows none of this, so the pages can be built and merged
before the first text is ready.

### What holds a study to its rules

`site check` refuses a file that is not of the form above, a blank title or
text, a text with no opening paragraph, a date with a time,
and an address in `passes` that is no pass of the Wheel. The
voice reads the title and the text, and passes over what stands in quotation
marks or a block quote, as it does everywhere.

### Publishing a study, and changing one

`docs/site.md` gains one section, Studies, with the form above and this
routine:

1. **The writer** puts the file in a local checkout, uncommitted, and reads the
   page in the preview at a phone's width, coming to it from the footer and from
   its pass.
2. **A second reader,** who did not write it, checks it from the working tree
   before any commit, as an import to the Library is checked:
   - It says who made it, people and models, what it rests on, what could not be
     verified, and the decision it led to where there is one.
   - Each quotation, with its edition, translation, and place, is as its source
     has it.
   - A link to the Library stands only where the Library holds the edition and
     translation cited, the rule a station's account already follows
     ([ADR 0044](../../adr/0044-the-wheel-keeps-a-library-of-its-source-texts.md)).
     Of any other text the study names the edition and the place.
   - A passage of a text that the Library may not hold is no longer than the
     argument needs, stands as a quotation, names its author, work, and place,
     and never stands in for the text itself. Where the reader doubts it, the
     study gives the place and says in its own words what stands there.
   - Nothing of the private workshop, its research, or a private field note is
     in it.
3. **The operator approves the text.** The liaison keeps the approval, and
   compares the file with what the operator read before the first public commit.
4. **One commit adds the file.** Its message gives the day of the approval,
   which points to the liaison's record and does not stand for it.
5. **Whoever carries the change** merges it, publishes from the canonical `main`
   as `docs/site.md` gives, and looks at the live page. The liaison tells the
   operator that it is live.

**A change of a study's words** goes the same way, and sets `corrected`. So does
a change of the edition or passage that a citation leads to, since it changes
what the reader is asked to trust. An address mended so that it leads to the
same passage of the same source is upkeep: it needs no approval and sets no day.
The text is corrected where it stands, since the site keeps nothing that is no
longer true
([ADR 0014](../../adr/0014-the-site-keeps-nothing-that-is-no-longer-true.md)),
and Git keeps what it said before. An entry is corrected under the warrant of an
approved change
([ADR 0036](../../adr/0036-published-entries-are-revised-under-change-warrant.md)).
That record speaks of entries, and this design does not carry it to studies,
since the brief lets no study's text be public before the operator has approved
it.

## Tests

With two made-up studies about one made-up pass, one of them corrected, and a
third about none:

- A study's page and its twin have the same title, days, passes, and text. The
  corrected one shows both days at an unchanged address, and the sitemap has the
  later.
- The pass links to its two studies, before its stations and insights, and each
  study links to the pass. A link from a study to a passage of a made-up library
  text opens on it. Each of these holds in the page and in its twin.
- The list has the newest first. The footer marks it as the current page. Search,
  Statistics, `llms.txt`, and the sitemap have the list and the studies.
- A file is refused that lacks a key, that leaves the title blank, or that names
  no pass of the Wheel.
- A site with no study has no page, no list, and no link to one.
- In the browser, at 390 px, a reader goes from the footer to the list, to a
  study, to its pass, and back, and each page fits the screen.

No test holds the words of a real study, and the made-up sites that the tests
build from the repository's `site/` leave its studies out.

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
> *The operator's decision,* 2026-12-25 (06:35Z): this research gets a public
> home on the site, beside the Library, since it had none.
>
> *What the brief of that day requires.* A study shows its date, who made it, its
> sources, what could not be verified, and the decision it led to where there is
> one. A pass and its studies lead to each other. A further study takes words
> alone. No study is public before the operator has approved its text.
>
> *The liaison's answers,* open to the operator's correction. A study may set
> several old lists side by side (2026-12-25). That is no table under
> [ADR 0045](../../adr/0045-a-correspondence-table-enters-by-admission-after-its-back-test.md),
> since it binds nothing in the site's graph. A study may quote a short passage
> of a text that the Library may not hold, with its author, work, and place
> (2026-12-28), since a sentence quoted as evidence keeps no text.
>
> *The design's choices,* approved with its specification. A study is one file
> under `site/studies/`: its text, its title, its days, and its passes. A second
> reader, and no program, checks that the text says what the brief requires. The
> text is approved before it is committed, since what is committed is public. A
> study is no part of the site's graph.
>
> *Consequences.* The program cannot tell whether a study states its limits or
> whether its text was approved, so both rest on the routine in `docs/site.md`.
> Whether a station's account may cite a study was not needed and is not decided
> here. It is the operator's.

The other documents that change with it:

- `docs/site.md` gains the section above, and its lists of what the footer holds
  and of what the voice reads name studies.
- `README.md` names `site/studies/` in its layout and among the content under
  CC BY 4.0, and its index of decisions takes the new record. What a study quotes
  from another's work stays its author's, as the README already says.
- `AGENTS.md` says what its rule on a text's words is for, after the sentence
  that gives it: "The rule keeps a text that the Library may not hold from
  entering the repository by another way. A short passage quoted as evidence, no
  longer than its argument needs and credited with its author, work, and place,
  is not such a text."

The Library's rules do not change.

## The parts, in order

All in escapewheel.org.

1. **The pages and their place,** with the tests, the record, and the documents.
   With no study in the tree, nothing a reader sees changes. It is looked at in
   the preview, at a phone's width, with a made-up study.
2. **The first study.** It waits on part 1, on the operator's approval of its
   text, and on the section's name, since an address once published stays. It is
   words alone, which is also the trial of that condition. At the commit read,
   the Library holds Ruland's lexicon and not yet Ripley's *Compound of
   Alchymy*. The study links each passage that the Library holds on the day it
   goes up, in the edition it cites, and names the edition and the place of the
   others.

The first study's text was not there for this design. Two things are still to be
tried on it: whether its lists read well at a phone's width with no table, and
whether its length asks for more than headings.

## Completion

The brief's seven points hold on the live site, shown with one study whose text
the operator has approved:

1. A reader on a phone finds Studies in the footer, and the list's first line
   tells it apart from the Library.
2. The pass links to its study, and the study to its pass.
3. The study shows its day, who made it, its sources, what could not be
   verified, and the decision it led to.
4. Its links to the Library's texts open on the passage.
5. The study shows its day. That a corrected one shows the later day too, a test
   proves on a made-up study.
6. The commit that adds the study holds the study's file alone.
7. The liaison's record holds the operator's approval, and the liaison has
   compared the file with the text they read.

## The outside review

By `gpt-6.2-sol`, as the run's own record shows, on 2026-12-28. It read this
spec at `833f6950` with its parent `10d27571`, and escapewheel.org's `main` at
`7d2e5eac`. It ran no build and did not have the first study's text. Its verdict
was approvable after revision, with two findings blocking and ten that should be
fixed.

| | Finding | Resolution |
| --- | --- | --- |
| 1 | Four Markdown keys, a required summary, fixed headings, and a fixed order turn an editorial judgment into a form | Taken. A study is one text, with its title, days, and passes. The second reader looks for the rest |
| 2 | That no table or image is needed is not shown before the first study is seen | Taken. The site's Markdown is the start, and a real loss comes back through the liaison |
| 3 | Insights are already on `main`, and a study is defined too narrowly | Taken. The wait is gone, and a study is no longer defined by where its sources lie |
| 4 | The twins need to be registered and tested, and a pass needs an address of its own in its domain's twin | Taken, but for the address. A twin's link to a pass opens the domain's twin, where the pass stands as a heading with no address, as every pass does there today. An address for this one use would cost more than it gives |
| 5 | Readers and lists of the site's pages are missing | Taken as the plan's floor ([Left to the plan](#left-to-the-plan)), but for the colophon and the footer's license line. Both name the main works and not every kind of page, and the colophon's list of pages does not name the Library either |
| 6 | Days are promised where no list shows any, and no test corrects a study | Taken |
| 7 | Conditions of three recorded decisions are dropped, and the drafted ADR mixes the operator's decision with the design's choices | Taken |
| 8 | Blocking. Whether the quotation rule may be relaxed is the operator's, and an edition may differ from the Library's | Taken another way. The liaison has answered that the brief's allowance stands, open to the operator's correction, so nothing they asked for is traded away. The check of edition, translation, and place is taken |
| 9 | Leaving station citations out reads as a rule, ADR 0036 is not met, and a changed citation can change the evidence | Taken |
| 10 | Choices are missing from the list below, and no test follows a reader's way on a phone | Taken. The promise of byte-for-byte equality is dropped |
| 11 | Blocking. A day in a commit is treated as proof of approval, two rules on uncommitted text disagree, and nobody owns the last comparison or the live check | Taken |
| 12 | The Library section names a private record, reports on the collection, and rests on passages a reader cannot check | Taken in part. The section's form and the record's place are the city's rule for every spec. The report on the collection is dropped |

## Answered from silence

Each is this design's, open to correction. The first five are what a reader
meets most.

1. **A study opens with what it found,** since its first paragraph stands for it
   in the list and in search. A separate summary would be shorter there, and
   would be one more text to approve and keep true.
2. **The words the program sets:** "Study:" before a title at a pass, the line
   over the list, and the words beside the days.
3. **Who made a study, its sources, its limits, and its decision stand in its
   text, with no heading that the program sets.** Keys for them would refuse a
   file that left one out, and would show them in the same place on every study.
   The cost is that a missing one is found by a reader alone.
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
7. **This change lets no station's account cite a study.** The design does not
   need it, and the project recommends that accounts keep citing the source
   texts. Whether one ever may stays the operator's.
8. **A study is about passes, or about none.** It names no station. A study of
   one station would name that station's pass, and link to the station in its
   text.
9. **The list is one list, the newest first,** and the studies before and after
   a study are its neighbors there. A list under each pass would show the
   Wheel's order, and with one study it is a heading over one line.
10. **No list is shown while there is no study.** An empty one would announce
    the section early, and lead nowhere.
11. **The pages are released before the first study, as a change of their own.**
    One release would show the pages with their first real text, and would hold
    the code until the text is approved.
12. **The name and the address are one word.** An address apart from the name
    could be fixed now, and would leave a word in the address bar that the site
    does not use.
13. **The days and the passes stand in one line under the title,** and who made
    the study does not, since that is in its text.
14. **No term is linked by the program.** The reason is a primer's, which no
    decision carries to a study. The cost is that the glossary does not list a
    study among the pages that use a term.
15. **The day shown is the day of publication,** with the day of the last
    correction beside it. The day the research was done is for the text to say.
16. **A corrected study shows when it changed and not what changed.** Git holds
    that. The other choice, a list of changes on the page, tells more and must
    be written each time (library record, 3).
17. **A change of a study's words, or of the evidence it cites, needs the
    operator's approval,** as its first text does. The warrant that carries a
    change to an entry would spare their time, and would let words go up that
    they have not read.
18. **The commit's message gives the day of the approval,** and the liaison's
    record holds the approval. A key in the file would say the day closer to the
    text, and no program could tell whether it is true.
19. **The colophon and the footer's license line do not name studies.** The
    README does. Naming them would tell a reader sooner that a study may be
    shared, and would change the site's public wording on its license.
20. **Studies are not in the feed, and a shared study shows the site's own
    card.** The feed holds the entries alone, and a library text has the same
    card. A reader who follows the feed is not told of a new study.

## Non-goals

- A table of correspondences, or anything that binds a study's list to the
  site's graph.
- Tables or images in the site's Markdown.
- Studies in the feed, on a card of their own, or on the home page.
- A study under a station, a lens, or a tag.
- A list of what changed in a study.
- A record of which studies cite a library text.
- Any change to the Library, its shelves, or its rules.

## Constraints

- Nothing of the private workshop, its research, or any private field note
  enters a study, a commit, or a patch.
- No text of a study is in a commit, a patch, or a bead before the operator has
  approved it.
- The Library's rules (ADRs 0044 and 0045) do not change.

## Library

The need: how a published record is made to state who made it, what it rests on,
and what it does not establish, so that a reader meets its limits. The record
holds the passages read: `pentaxis93-library:
citations/escapewheel.org/2026-12-28-research-section-design.md`.

- The same few questions, asked of every record, bring out its maker, its
  sources, and its limits (library record, 1 and 2). The second reader's list
  asks them. The site's program does not, since it cannot judge an answer.
- Limits are said plainly where the reader is, and a record of changes is kept
  (library record, 3). The page follows the first. It departs from the second:
  it gives the day of the last correction, and Git keeps the rest.
- What was found is told apart from what is inferred (library record, 4). The
  second reader looks for what could not be verified for this reason.

The record lists no correction to the catalog.

## For the operator

**The section's name,** which the public reads. The proposal is **Studies**.
Each page is one study, so the word names what a reader opens, and it stands
clear of Library beside it. *Research* is wider and says more plainly whose work
it is, but it names an activity and gives no word for a single page. *Inquiries*
sounds closer to the Wheel's own voice, and in a footer it reads as a way to
write to us. The name also gives the address, `/studies/`, so it is needed
before the first study is published. Nothing else waits on it.

The liaison's answer on short quotations, above, is open to their correction.

## Unverified repository claims (for the plan)

- That 0050 is still the next free number when the record is written.

## Mid-session asks

- The first study's text, which waits for the operator's approval.

## Left to the plan

- The names inside the program, and where in it the module stands.
- Which of the Library's styles the pages take, and whether the phone's width
  shows a need for one more. The block that holds a library text's words is the
  one search leaves out, so a study's words do not stand in it.
- The wording of the line of facts, held to the voice reference.
- What reads or lists the site's pages, as a floor: the addresses that a hosted
  path may not take (`WRITTEN_FIRST` in `tools/site/src/check.rs`), with the test
  that holds it to a rendering, the pages that have twins, the footer, the search
  page's line without script, Statistics, `llms.txt`, and the sitemap in
  `render.rs`, and the made-up sites of `tools/site/tests/common/mod.rs` and
  `tools/test/chord-site.sh`, which copy `site/`.
