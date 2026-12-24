# The Wheel's library of source texts, and its general reference

Date: 2026-12-22

Slug: source-library

Home: escapewheel.org

Status: Derived alone on 2026-12-22, with no one in the chair, from the
Mayor's charge of 2026-12-22 (19:32Z) and the change's brief with its
comments, on Claude Fable 5.2 (`claude-fable-5-2`). The liaison takes the
operator's part and approves. Revised on 2026-12-22 to the liaison's
answers of that day (19:51Z) to the six questions that are the
operator's. Reviewed on 2026-12-22 by Gemini 4 Neon
(`gemini-4-neon-high`, as the run's record shows) and revised to the
triage of its fourteen findings, all taken. Approved by the liaison, in
the operator's part, on 2026-12-22 (20:12Z), at `5710396f` with three
changes, which the revision that carries this line makes and which the
approval holds for: the back test and the gate's own parts are built
when the operator names the first table; no formulation or casting waits
for a shelf; and one line left to the plan is removed.

On 2026-12-23 a smaller form took the place of the files, the report, and the
readers' pages this design gives
([ADR 0044](../../adr/0044-the-wheel-keeps-a-library-of-its-source-texts.md#a-smaller-form)).
[docs/site.md](../../site.md#the-library) is the reference for what is built.
The license rule, the reading of a text against its source, and the gate for
a table stand.

Sources: escapewheel.org at `1d925c80`, its published branch `pages` at
`949c5d07` for the site's weight, and the three first shelves kept
outside the repository on the maintainer's host, as the change's record
gives them, read on 2026-12-22. A claim about the repository, the host, or a
tool that those sources do not establish is marked `[unverified]`.

## In brief

The Wheel's stations rest on texts, and today the site sends its reader to
other people's copies of them. This design gives the site a library of its
own.

- **A shelf for each pass and one for the Apex,** each holding the texts
  that unit's stations rest on and the texts the glossary cites for them.
  A **general reference** stands beside them, tied to no pass.
- **A text is kept once,** in `library/texts/<text>/`, as a record of its
  edition, its source, and its license, and a reading text in Markdown that
  has been read against its source. It has a page, `/library/<text>/`,
  designed first for a phone, on which every division the work's own
  reference system names is an address. A station's account then cites the
  passage on the site itself, where the shelf holds the edition and
  translation it cites.
- **A text is published only in an edition that is in the public domain
  or under an open license that allows commercial use and changes.** Its
  record states the finding, and `site check` refuses kept words without
  one. Anything else is recorded by locator and none of its words are
  kept. E.J. Gold's material stays in its private home.
- **No table of correspondences is in the tree.** A candidate is prepared
  outside the repository. `site back-test` reads it against the tree and
  prints what it would join, and writes nothing. The report waits for the
  operator with no deadline. A table enters by one patch that carries the
  operator's admission, and `site check` refuses a table without one.
- **This change admits nothing** and prepares no real table. It builds
  the library. The back test and the gate are designed here and built
  when the operator names the first table, and until then `site check`
  refuses any file where a table would stand.

## The choices that are the operator's

No one was in the chair. Six questions would have been put to the
operator. The designer mailed them to the liaison on 2026-12-22 with a
recommendation for each, and the liaison answered them the same day
(19:51Z), in the operator's part, for the operator to correct. At the
approval (20:12Z) the liaison added a seventh. The design is built so
that a different answer changes one rule and not the form.
[The liaison's answers](#answered-by-the-liaison-in-the-operators-part)
gives each in full.

1. A book that is itself a table of correspondences, such as *Liber 777*,
   comes in only by admission. It is not readable on the site before.
2. In this change, an admitted table is bound to glossary terms alone, and
   never to a station, a pass, a Quarter, a tag, or a lens.
3. The shelf takes the public domain, CC0, CC BY, and CC BY-SA, each text
   under its own license and marked with it. A license that forbids
   commercial use or changes keeps a text off the shelf. Public domain
   means out of copyright both in the United States and under life plus 70
   years.
4. OCR is published only as far as it has been corrected against its page
   images. A transcription with no scan to check it against is held, and
   its page says that it is unverified.
5. A station's account cites the shelf's copy only where the shelf holds
   the edition and translation the account cites.
6. No real table is prepared as a candidate until the operator names one.
7. The back test and the gate's own parts are built when the operator
   names the first table, and not before. The first table named waits
   for them to be built.

## Intent

escapewheel.org is driven by its references. A station's account names the
passage it draws on, a glossary term rests on a recorded source, and the
voice reference holds that everything rests on something. The texts
themselves are elsewhere: a private upload of a transcription, an OCR file
of a whole scanned volume, a third party's web copy. Two of those copies
are not what they are cited as. The transcription of *The Book of
Pleasure* that the Strength station opens carries a typist's note inside
Spare's text at the passage cited, and the glossary's copy of *Liber O* is
a modern e-text with an editor's insertions. Both were found when the
first shelves were assembled.

The library serves two readers.

- **The site's reader** follows a citation to the passage itself, in a
  named edition, read against its source, with its license stated, on a
  page that reads well on a phone. The page then leads on to the scan.
- **The work.** At the start of a pass, the crafting circle's formulation
  reads the pass's tradition in its own texts. Today the craft has it read
  them from what the model knows. With a shelf, it reads them from the
  shelf.

The library is of the traditions that shaped the operator, each taken as
seriously as the others. It holds what the stations rest on and what the
glossary cites. A tradition's whole canon is not its aim.

The general reference holds integrative material and tables of
correspondences. A table is there to identify correspondences, and never
to set one tradition at the Wheel's center. A table is also the one thing
in this design that can change what the Wheel is, since it lays
relationships over the site's graph. So the design's second half is a
test and a gate: what a table would do is shown before it does anything,
and it does nothing until the operator says so.

## Decided and proposed

### Decided by the operator before this session

Each is given as the change's brief and its comments record it.

- **2026-12-19 (23:37Z): the Wheel gets a library of source texts, in two
  parts.** Pass by pass: at the start of each pass, a small library step
  imports the canonical texts that pass's tradition gives its stations, in
  that lineage's own canon. Over time this becomes a library of the
  traditions that shaped the operator, all taken equally seriously. It
  holds what the pass's stations rest on, plus what the glossary already
  cites; a tradition's whole canon is not the aim. And a general
  reference, tied to no pass: integrative material and tables of
  correspondences, there to identify correspondences, not to put any
  tradition at the Wheel's center. Reason: the site is reference-driven,
  and its stations rest on these texts; a library of them, taken equally
  seriously, serves the reader and the work.
- **The same decision's three limits.** A table of correspondences is an
  overlay of relationships on the site's graph and can change that graph
  profoundly as it evolves, so tables come in slowly, one at a time, each
  back-tested first. A text goes onto the public shelf only in an edition
  whose license allows it, each license checked at import, and a text with
  only a copyrighted translation is cited by locator and never published.
  E.J. Gold's material has a private home, which holds places and short
  passages and never a book's bytes, and the general reference does not
  move it into public.
- **2026-12-19 (23:40Z): a correspondence table enters the site's graph
  only when the operator admits it,** one table at a time, after its back
  test. The back test shows what the table would change in the site's
  graph. Its report waits in the queue for the operator with no deadline,
  and only that table waits; the pass shelves and the rest of the library
  keep moving. Reason: whether an overlay spoils the Wheel is a judgment
  of magical validity, the operator's test for the Wheel.
- **2026-12-20 (00:06Z): the Apex gets a shelf of its own,** treated as a
  unit like a pass. It holds what its two stations, Banishing and
  Strength, rest on, beginning with what they cite. Reason: under
  [ADR 0035](../../adr/0035-passes-follow-their-traditions-native-sequence-across-three-tracks.md)
  the Apex is a unit of the Hub in its own right, with the same standing
  as a pass, so the rule of one shelf per pass reaches it.
- **2026-12-20 (00:08Z): the Apex shelf also carries the classic texts of
  yin and yang,** beginning with chapter 42 of the *Daodejing* in Legge's
  translation and Zhou Dunyi's *Explanation of the Taiji Diagram*, in a
  public-domain or openly licensed edition, by the shelf's license rule.
  Reason: the work on the Apex draws on the yin-yang, so its sources
  should be at hand.
- **2026-12-22 (19:31Z): this design opens now, with the liaison in the
  operator's part.** The operator is brought only the questions that are
  truly theirs, and corrects the design afterwards. Reason: design needs
  hardly any check run, so it can go while the check runs limit the rest
  of the work. The cost was put and accepted: the operator shapes it after
  the fact and not live. The reason is restated here as its technical
  consequence, as public text carries it.
- **Standing decisions the charge names:** that the city's designs are
  derived in one pass (2026-12-21, in force until 2026-12-25 14:00Z), and
  that what stands is reused before a mechanism is added (2026-12-19).
  This design read them in the charge and not at their own records.
- **The site's licenses.** The content is under CC BY 4.0 and the code
  under MIT, and a part others made keeps its maker's license
  ([ADR 0039](../../adr/0039-the-code-is-under-mit-the-content-under-cc-by-4-0-and-a-face-is-content.md)).

Two answers that are not the operator's also stand as ground:

- **The liaison's, 2026-12-20:** *Liber O* stays on the Apex shelf whole,
  its plates and its pointer to *Liber 777* included. The rule against
  tables rests on a table being an overlay of relationships on the site's
  graph, and a source text held whole overlays nothing. Nothing is
  extracted from its plates or columns into any table, and *777* stays
  untaken.
- **The Mayor's, 2026-12-19:** the design inherits the first shelves'
  findings on licenses and on what was not verified.

### Decided by the operator in this session

None. No one was in the chair.

### Answered by the liaison, in the operator's part

The liaison answered six questions on 2026-12-22 (19:51Z), under the
operator's decision of that day (19:31Z). They are the liaison's answers
and not the operator's, and the operator corrects them afterwards. Each
is recorded as put and as answered. At the approval (20:12Z) the liaison
corrected the reason of the sixth and decided a seventh, and both are
recorded where they belong. Nothing else has changed since.

**1. A book that is itself a table.**

- Question put: may a book that is itself a table of correspondences
  (*Liber 777*) stand on the general reference as a text to read before it
  is admitted?
- Options, as put: (a) No. Such a work comes in only by admission, after
  its back test; an admission may be of the table to read with nothing
  bound to the glossary. (b) Yes. The printed book is a text like *Liber
  O*; only binding it to the site's graph waits.
- Recommended: (a).
- Answer: (a).
- Reason, the liaison's: the charge names *777* among the tables of the
  general reference, and says tables come in one at a time, each after its
  back test. The liaison's answer of 2026-12-20 is no ground for this,
  since it was about *Liber O*. It settles the neighboring case: a work
  that contains tables but is not one is held whole, with nothing
  extracted from its tables. The operator can admit a table as a text to
  read, with nothing bound, and the report then says that nothing in the
  graph changes.

**2. What a table may be bound to.**

- Question put: what may an admitted table be bound to?
- Options, as put: (a) Glossary terms only: a cell is bound to the term
  that names the same item, and the table's row then sets those terms side
  by side, under the table's name. A station, a pass, a Quarter, a tag or
  a lens is never bound. (b) The Wheel's own places as well.
- Recommended: (a).
- Answer: (a), as this change's scope and not as a rule for good.
- Reason, the liaison's: the charge wants tables there to identify
  correspondences, and not to put any tradition at the Wheel's center. A
  later table that needs more is a new question for the operator. The
  approved metadata design lets destinations' claims name glossary terms,
  so a table bound to a term touches every destination whose claims take
  that term, and the back test has to show the operator that reach too.

**3. Which licenses open the public shelf.**

- Question put: which licenses open the public shelf?
- Options, as put: (a) Public domain or CC0 only, and public domain means
  out of copyright both in the United States and under life plus 70 years.
  Everything else is cited by locator. (b) Also CC BY and CC BY-SA texts,
  kept under their own license as the fonts are.
- Recommended: (a).
- Answer: neither as put, and (b) is the nearer. A CC BY or CC BY-SA text
  may stand on the shelf, under its own license and marked with it. A text
  whose license forbids commercial use or changes stays by locator. The
  reading of public domain in (a) holds.
- Reason, the liaison's: the operator's words are an edition "whose
  licence allows it" and "a public-domain or openly licensed edition".
  Public domain or CC0 only was the first shelves' working rule, and it is
  narrower than that. The README's License section already keeps parts
  made by others under their own licenses. The site's content is offered
  for commercial use and for changes, so a text that forbids either stays
  off.

**4. How good a text must be to be published.**

- Question put: how good must a text be to be published?
- Options, as put: (a) OCR is published only as far as it has been
  corrected against its page images; a typed transcription with no scan to
  check it against (Ruland's *Lexicon* in Waite's translation, the site's
  most cited source) is held, and its page says it is unverified. (b) As
  (a), but Ruland also stays by locator until a scan of the printing is
  found. (c) Unchecked OCR is published under a label.
- Recommended: (a).
- Answer: (a). Ruland's page says that the text is a private
  transcription, that no scan of the printing was found, and that it is
  unverified.
- Reason, the liaison's: a reader has to be able to trust what a page says
  of its text. An honest label does that for a transcription nobody can
  check, where OCR with its page images at hand can simply be corrected.

**5. Whether a station's account cites the shelf's copy.**

- Question put: does a station's account cite the shelf's copy?
- Options, as put: (a) Yes: at a pass's library step, the citation links
  in its stations' accounts are pointed at the library's page for the
  passage, which gives the edition and the scan. Glossary sources stay as
  they are, under their seals. (b) No: station links stay external, and
  the library's page lists what cites it.
- Recommended: (a).
- Answer: (a), with one condition. A link moves to the shelf only where
  the shelf holds the edition and translation the account cites.
- Reason, the liaison's: otherwise the citation would say one thing and
  open another. The case is live: the Apāna and Samāna stations cite the
  *Praśna Upaniṣad* in another edition than the shelf's, and Apāna's
  account rests on that edition's commentary. Changing which translation a
  station rests on is a change to its account, and not a step of the
  library's.

**6. The first real candidate table.**

- Question put: is a real table prepared as a candidate by this change?
- Options, as put: (a) This change builds the back test and proves it on a
  made-up fixture; no real table is prepared until the operator names one,
  through the liaison. (b) *Liber 777* is prepared as the first candidate
  within this change.
- Recommended: (a).
- Answer: (a).
- Reason, the liaison's: the charge for this design is to build the back
  test and its gate and admit nothing, and which table comes first is the
  operator's to say.
- Corrected by the liaison at the approval (20:12Z): the charge is to
  design the back test and its gate, and not to build them. The seventh
  answer supersedes the part of option (a) that has this change build
  the back test. That no real table is prepared until the operator names
  one stands.

**7. When the back test and the gate are built.** The liaison decided
this at the approval, on 2026-12-22 (20:12Z). It was not put as a
question.

- Choice: the back test (part 5) and the gate in the tree (part 6) are
  built when the operator names the first table, and not before. The
  change is done without them, at parts 1 to 4. The design of both parts
  stands as written, approved, and ready.
- Reason, the liaison's: until a table is named, the two parts protect
  nothing, and the operator's principle of 2026-12-19 on the site's own
  machinery counts what a program costs to keep for its whole life. The
  gate stays shut meanwhile, because part 1 refuses any file under
  `library/tables/`.
- Cost, as the liaison put it: the first table named waits for those two
  parts to be built.

### Proposed by this design

1. A text is kept once, apart from any shelf, and a shelf lists the texts
   it holds. One text can serve several units.
2. The library keeps a text's reading text and the record of its source.
   The fetched bytes are named by their SHA-256 and are not committed.
3. The reading text is a copy that has been read against its source, as a
   glossary definition is read against its source. Nothing reaches a
   library page unread.
4. A passage is addressed by the work's own reference system, never by a
   line number or an offset, and an address once published stays.
5. A text has one page. A work too long for one page is held as the
   divisions the stations and the glossary rest on.
6. Citations lead to the shelf: station accounts by ordinary links, where
   the shelf holds the edition and translation cited, and the glossary's
   sealed sources by a computed link that changes no seal.
7. A table's candidate lives outside the tree, so the tree holds admitted
   tables alone and the gate is the patch that adds one.
8. A table overlays the graph through glossary terms alone, as attributed
   correspondences that change nothing the graph already holds.
9. An admission is tied to the bytes it admitted, as a seal is to a
   definition.

## Design

### The graph, and what the library is not

By the site's graph this design means what
[ADR 0029](../../adr/0029-every-destination-carries-multi-resolution-metadata-in-toml.md)
and
[ADR 0033](../../adr/0033-a-destination-s-metadata-is-claims-indexed-by-the-wheel-s-own-lenses.md)
mean: the destinations (workings, stations, domains, essays), the glossary's
terms with their lineages and sources, and the claims and lenses that join
them, computed from the checked tree and stored nowhere. Git's TOML is its
one authority.

A text on a shelf is no part of that graph. It joins no destination to
another, names no lens, and adds no concept. A citation from a station's
account to a passage is a link in prose, as a citation to an outside copy
is today. The whole of the library but its tables can therefore move
without the operator's gate, as the decision of 2026-12-19 (23:40Z) says.

### What a shelf is

`library/shelves.toml` lists the shelves, in the order the Library's page
shows them.

```toml
[[shelf]]
id = "apex"
unit = "apex"
line = "What Banishing and Strength rest on, and the classic texts of yin and yang."

[[shelf.text]]
text = "liber-o"
line = "The banishing rituals, and the rule that banishing opens every ceremony."

[[shelf]]
id = "alchemy"
unit = "pass"
domain = "hub"
pass = "Pass 2 · Alchemy"
line = "…"

[[shelf]]
id = "reference"
unit = "reference"
line = "…"
```

- `id` is the shelf's address, `/library/shelves/<id>/`: lowercase words
  joined by hyphens, by the rule a tag's value keeps. It holds no number,
  for the reason
  [ADR 0034](../../adr/0034-the-map-and-the-thread-are-separate.md) gives
  for a station's address: a pass's number can move, and an address should
  not.
- `unit` is `apex`, `pass`, or `reference`. A `pass` shelf names its
  `domain`, by the domain's slug, and its `pass`, by the pass's name as
  the domain's file writes it. No other unit takes those two keys.
- `line` is one plain line on what the shelf holds.
- `[[shelf.text]]` names a text by its directory, in the order the shelf
  shows it, with a `line` on what the text gives this unit. The line is
  the shelf's, since one text gives different units different things.

A shelf's shown name is computed: The Apex, the pass's name, or General
reference.

A shelf is in the file from its first text, and `site check` refuses a
shelf that lists none. The general reference is therefore added by the
change that brings its first text or its first admitted table, and the
first three imports create three shelves and not a fourth.

**One text, several shelves.** The Apex shelf carries the *Daodejing* by
the operator's decision, and the pass that takes Daoism will rest on the
same translation. The text is kept once and listed twice.

**The pass's name is the join.** The tree at `1d925c80` still holds the Hub
as braided `[[set]]` tables, whose first pass joins alchemy's solve
stations to the five vāyus. The approved wheel-architecture design replaces
them with single-tradition `[[pass]]` tables and has not landed. A shelf
names a pass by its name in whichever form the tree holds, and `site
check` refuses a shelf whose pass no domain holds. The shelves for the
vāyus and for alchemy are two from the start, named for ADR 0035's two
passes. Until the cutover both name the live first pass, so the check
does not yet refuse two shelves on one pass. Whichever of the two changes
lands second edits the two `pass` values and adds that refusal.

### What a text is

A text is one work in one edition, in `library/texts/<text>/`. The
directory's name is the text's address, `/library/<text>/`, by the same
rule as a shelf's `id`. The names `shelves` and `tables` are refused,
since they are the library's own routes, and so is a name that begins
`shelves-` or `tables-`: the Statistics page gives each page a row named
by its path with the slashes made hyphens, and refuses two pages with one
row (`statistics_row_id` in `tools/site/src/render.rs`).

A text is **held** or **cited by locator**. A held text has its words in
the directory. A text cited by locator has a record and no words.

```toml
# library/texts/liber-o/text.toml
title = "Liber O vel Manus et Sagittae"
author = "Aleister Crowley"
# translator = "…"                 optional
edition = "The Equinox I:2 (London, 1909), pp. 11–30, its first printing"

[source]
url = "https://keepsilence.org/the-equinox/"

[[source.file]]
from = "https://keepsilence.org/the-equinox/1.2/liber-o_low.pdf"
fetched = 2026-12-20
sha256 = "48d6df9b…"
bytes = 3423219
# what = "…"                       optional: one line, where a source has several files

[[cited_as]]
url = "https://keepsilence.org/the-equinox/1.2/liber-o_low.pdf"

[[cited_as]]
url = "https://archive.org/stream/Equinoxs/Eq1v2_djvu.txt"
cite = "Liber O"                    # optional: see below

[license]
status = "public-domain"            # public-domain | cc0 | cc-by | cc-by-sa | not-open
basis = "First published in London in 1909. Crowley died in 1947."
checked = 2026-12-20
# version, url, credit             on cc-by and cc-by-sa alone
# until = 2027-01-01               optional, on not-open alone

[text]                              # a held text alone
file = "text.md"
sha256 = "…"
checked = "page-images"             # page-images | keyed-transcription | unverified
extent = "whole"
omitted = "The scan's last page, which is its publisher's and not the work's."

[[passage]]
at = "iv-4"
cite = "IV.4"
line = "Banishing opens every ceremony."
stations = ["hub#banishing"]
```

**The record of the source** says where the bytes came from, when, and
what they were: the page a reader opens (`url`), and a `[[source.file]]`
for each file fetched, with its address (`from`), the day, and its
SHA-256 and size as fetched, before anything was decoded or converted. A
source is often several files, as the first shelves' are: a scan and its
OCR text, or a transcription and the notice that licenses it. Each has
its own table, and `what` says which is which. A held text has at least
one. A text cited by locator has one only where a copy was fetched and
read, and has a `url` only where there is a page to open; a printed book
is identified by its `edition`. The bytes themselves are not
committed. A face's package is named the same way by its manifest and not
kept ([ADR 0043](../../adr/0043-the-faces-packages-are-not-published.md)),
and a song's audio by its entry
([ADR 0011](../../adr/0011-a-song-s-audio-is-kept-outside-the-repository-and-named-by-its-bytes.md)).
Three reasons apply here. A fetched volume holds far more than the shelf
does. A scan carries pages that are not the work and must not be
published, such as a scanner's page of thanks that names its donors, or a
lending library's stamps. And the three first shelves' fetched files come
to about 22 MB, most of it two scans. The raw layer stays unaltered and
identified, with its record beside it (library record, 6 and 7). A second
fetch of a source is a new source with its own hash, and never overwrites
the record of the first.

`[[cited_as]]` names an address at which the site already cites a copy
of this text in this edition and translation. Its `url` is an address or
the beginning of one. Where one address serves several works, as one file
of a whole number of *The Equinox* does, the entry also gives `cite`:
words that the `cite` of a recorded source must contain for the entry to
match it. [Citations lead to the shelf](#citations-lead-to-the-shelf)
gives its use.

**The license** is the finding made at import. `status` is one of a closed
list, which is the program's as the lineages' list is: `public-domain`,
`cc0`, `cc-by`, `cc-by-sa`, and `not-open`. `basis` gives the facts the
finding rests on in a sentence or two: the year and place of first
publication and the year each author and translator died, or where and by
whom the license is granted. `checked` is the day the finding was made.

The rule, by the liaison's third answer:

- A text is `public-domain` when it is out of copyright both in the United
  States and under a term of the author's life plus 70 years. Longer terms
  elsewhere are not tracked, and the Library's page says so.
- A text is `cc0` when its publisher has released the transcription under
  CC0 and the work it transcribes is in the public domain by the rule
  above. The first shelves found the Text Creation Partnership's files so
  `[unverified]`.
- A text is `cc-by` or `cc-by-sa` when its rights holder grants that
  license. Its record then also gives the license's `version`, the `url`
  of its deed, and the `credit` the license asks for. The text stays under
  that license on the shelf, the corrections made to it included, and its
  page names the license and gives the credit.
- Every other text is `not-open`, and is cited by locator: a text in
  copyright with no open license, one whose license forbids commercial use
  or changes (NC or ND), and one whose license could not be established.
  `until`, where it is known, is the first day on which the rule would
  let the text be held.

A license outside the list is added to it by a change that gives its
reason, so the list is closed against error and open to growth, as the
lineages' is.

**The reading text** is `text.md`: the words the shelf holds, in Markdown.
The record's `[text]` says what it is.

- `checked` says what the words were read against. `page-images`: the scan
  of the printing named in `edition`. `keyed-transcription`: a scholarly
  transcription keyed from the printing, such as the Text Creation
  Partnership's, held as it stands. `unverified`: a transcription made by
  others with no scan found to read it against. The page states which,
  since what is not known is said (voice reference, clause 7).
- OCR is never held as it comes. Text recognized by a machine is held
  only for the extent that a session has corrected against the page
  images, and the record then says `page-images`.
- `extent` is `whole`, or one line naming what is held, as `48e–53c`.
- `omitted`, where there is anything to say, is one line on what of the
  source the shelf leaves out and why.
- `note`, required where `checked` is `unverified`, is one line on what
  the copy is and why it could not be read against its printing. The page
  shows it beside the status, as Ruland's page says that the text is a
  private transcription and that no scan of the printing was found.
- `sha256` is the hash of `text.md` as it stands. `site check` refuses a
  text whose file does not match. It is a tripwire, as a term's seal is:
  it stops an edit made in passing, and proves nothing about a session
  that changes both.

The reading text is not rebuilt from the fetched bytes by a program. A
pipeline's advice is to keep hand corrections as inputs and regenerate the
output (library record, 7 and 8). This design departs from it knowingly:
correcting a page against its image is a reading, not a transformation,
and the site already keeps what a reading passed, under a hash, for every
glossary definition. The record says what the text was read against, and
the patch's review reads it again.

**One page.** A text is one file and one page, of at most 256 KiB of
Markdown. A work that fits is held whole where its shelf's unit rests on
the work itself, as *Liber O* is. A longer work, or a volume that only
contains the work, is held by extent: the divisions the stations and the
glossary rest on, each whole, with the neighbors its sense needs. A
dictionary is held as the entries cited. The page says what it holds and
leads to the source for the rest. The extent grows by later imports as
stations come to rest on more of the work.

**Figures.** A work's figure that words cannot carry, such as the Diagram
in the *Taijitu shuo* or the plates of *Liber O*, is cut from its page
image and kept beside the text, with a `[[figure]]` table giving its
`file`, its `sha256`, its `alt`, and a `caption`. A line of `text.md`
holding `{{figure: <file>}}` alone places it, as the door's copy places a
row of cards. A figure is under the same license finding as its text. The
render writes a figure under `/assets/library/<text>/`, since it is the
files under `/assets/` that the render names by their bytes
(`tools/site/src/assets.rs`).

**Tabular matter inside a text** stays as the printing has it: as words in
their order where it reads so, and as a figure of the page where it does
not. Nothing is drawn out of it into rows and columns, by the liaison's
answer of 2026-12-20.

### A passage's address

Every division that the work's own reference system names is a heading in
`text.md` with an explicit id: a chapter and its numbered section, a verse,
a Stephanus page, a dictionary's headword, a gate of a poem.

```markdown
## IV {#iv}

### 4 {#iv-4}

The banishing rituals should be used at the commencement of any ceremony
whatever.
```

- The headings begin at level 2 and skip no level. The page sets its own
  title as its one level-1 heading, which the render holds every page to
  (`tools/site/src/output.rs`), so `site check` refuses a level-1 heading
  in `text.md`, as it refuses one in a page's copy.
- An id is lowercase letters, digits, and single hyphens, unique in the
  file. It follows the reference a reader would cite, so IV.4 is `iv-4`,
  3.5 is `3-5`, and a headword is its own words.
- The passage's address is `/library/<text>/#<id>`.
- The renderer's Markdown parser runs with no extensions
  (`Options::empty()` in `tools/site/src/markdown.rs`), and the Philosophy
  manuscript's `{#id}` is read by the site's own code. How the reading
  text's ids are parsed is the plan's.
- The text holds no raw HTML and no link. The words are the author's and
  the translator's, and the site links nothing inside them, as it links
  nothing inside a song's lyrics.
- Verse is set as a block of lines, by the hard-break rule the Philosophy
  page's lines already use.
- An edition's own notes that the shelf holds stand after the division
  they annotate, under a heading of their own.

A line number or an offset is no address. The first shelves located
passages by line number in a fetched file, which served one working and
breaks at the first correction. An assigned identifier is given once and
never renumbered or given to other words (library record, 9 and 12).

**An address once published stays.** The site's own citations can move in
the patch that moves an anchor, because one check holds both sides.
Links from outside cannot be followed, so an anchor is not withdrawn
(library record, 11). Where a division must go, its id is listed in the
record's `retired`, and `site check` refuses it as an anchor, so it is
never reused. An address does not prove that the words under it are
unchanged (library record, 9 and 10). The file's hash is what a change to
the words must pass.

**A `[[passage]]`** marks a place the Wheel rests on.

- `at` is an anchor of the text, and `to`, where the passage runs on, the
  anchor it ends at.
- `cite` is the reference as a reader would cite it.
- `line` is one plain line on what the passage gives.
- `stations`, where given, names the stations the passage bears on, each
  as `<domain>#<anchor>`: the domain as a shelf names it, and the
  station's anchor on that domain's page. An anchor alone would not do,
  since `site check` holds a station's anchor unique on its page and not
  across the Wheel. It may name a station whose account does not cite the
  passage. The list serves `site library --station` and nothing else: it
  feeds no page's list of what rests on a text, and it is no part of the
  site's graph.

On a text cited by locator, a passage has `cite` and `line`, an optional
https `url`, and no `at`.

### The license gate

The decision is that each license is checked at import, and that a text
with only a copyrighted translation is cited by locator and never
published. The design gives that a form the check can hold.

- A text has `text.md`, or a figure, only where its `status` is one of
  the four the shelf takes. `site check` refuses any other file in the
  directory of a text that is `not-open`.
- Every text has a `basis` of at least a sentence and a `checked` day, and
  a text under `cc-by` or `cc-by-sa` its `version`, `url`, and `credit`.
- The library step ([below](#the-library-step)) makes the finding before
  it fetches anything to keep, and its patch's review is asked to verify
  each finding against the facts the `basis` names. What is committed
  cannot be taken back, so the finding is read twice before it is.

The check cannot tell whether a finding is true. It holds that no words
are kept without one.

**A text cited by locator** has a record where the shelf has something to
say that a citation does not: a text its unit rests on centrally, such as
Spare's *Book of Pleasure* for the Apex, with its places and the day its
term ends. Any other source of that kind that the glossary cites is
already recorded there, with its place, and `site sources` prints it. The
library keeps no second list of those.

**E.J. Gold's material** is in copyright under no open license, so the
rule above already keeps its words off the shelf. The general reference gains a record for a work
of his only when a station's account or a glossary term cites it, as the
shelf takes what the stations rest on and what the glossary cites. A
citation in an entry makes none. That record is cited by locator and holds a title, an
edition, and places. It holds nothing of the private reference's kept
text. The private reference is untouched by this design.

### The library step

A shelf is filled by a routine, kept in `docs/library.md` as the entry
routine is kept in `docs/new-entry.md`. It is session work with ordinary
tools and builds no importing program. The shelves' own scripts are not
brought into the repository.

It runs at the start of a pass, before the pass's first formulation, and
again whenever a station of the pass comes to rest on a passage the shelf
lacks. No formulation and no casting waits for a shelf. Where a pass's
shelf is not ready, the circle works as it does today, and the shelf
serves from the day it lands. Starting it is the Mayor's, as the city's coordinator, and this
design names that as a seam.

1. **List what the unit rests on:** the citations in its stations'
   accounts and its pass's text, and the sources of the glossary terms
   those accounts link (`site sources`).
2. **Find the edition** for each, preferring the printing the site already
   cites. Scope is the decision's: what the stations rest on and what the
   glossary cites, never the tradition's canon. A work that is itself a
   table of correspondences is not imported: it goes to
   [the gate](#the-gate).
3. **Make the license finding** and write it. A text that fails the rule
   is recorded by locator where it is central to the unit, and otherwise
   left to the glossary's record.
4. **Fetch, and record the bytes** as fetched.
5. **Prepare the reading text** for the extent the unit rests on, give
   each division its address, and read it against the page images, or
   record what it could be read against.
6. **Write the record,** its passages, and the shelf's lines.
7. **Point the citations at the shelf,** where the shelf holds the
   edition and translation an account cites
   ([below](#citations-lead-to-the-shelf)).
8. **Check, look at the page at a phone's width, and patch.** The review's
   brief names the license findings and the reading text as what to
   verify.

The three first shelves are the first imports, each by this routine and
not by copying their files:
[How the form fits the first shelves](#how-the-form-fits-the-first-shelves).

### Citations lead to the shelf

**A station's account.** Where the shelf holds a passage in the edition
and translation the account cites, the library step changes the account's
link from the outside copy to `/library/<text>/#<id>`. The words of the
account stay. Where the shelf holds another edition or translation, the
link stays as it is, since the citation would otherwise say one thing and
open another: the Apāna and Samāna stations cite the *Praśna Upaniṣad* in
an edition in copyright, and the shelf's translation is Müller's. The
shelf's passage can still name such a station in its `stations`.
Changing which translation a station rests on is a change to its account,
and no step of the library's.

Where a link does move, a reader is then one step from the passage and
two from the scan, since the text's page gives its source. The change
also ends the dependence on a copy that another hand can alter. An
account already links within the site, as to the glossary, and the render
already refuses a rendering in which a link within the site finds no page
or no anchor (`tools/site/src/output.rs`), and carries such a link into
the Markdown twin as a link to the other page's twin (`to_twins` in
`tools/site/src/render.rs`). A link to the library needs no new check
there. `site check` adds one of its own, so that a wrong address is
caught before a render: a link in the site's sources to `/library/` names
a text and an anchor that exist.

**A recorded source.** A glossary term's `url` is part of its seal, the
glossary's file is the one record of its sources, and a definition's own
links stand inside the sealed definition. This design changes none of
them. The glossary's page renders a term's definition and, under it, a
quiet line of the pages that use the term. Where a `[[term.source]]` of
the term matches a text's `[[cited_as]]`, the page adds one more line in
the same manner, In the library, linking the text's page; the glossary's
twin carries the same line, linking the text's twin. No term is edited, no seal breaks, and no reading is owed.

A `[[cited_as]]` entry matches an address that begins with its `url`.
An entry with a `cite` matches only a recorded source, which has a `cite`
of its own to compare, and never a link in prose. `site check` refuses
two texts whose entries match one source. The case is live: the glossary
cites one file of *The Equinox* I:2 for *Liber O* and, in the same term,
for another work of that number, which the shelf does not hold.

**What rests on a text** is computed and shown at the foot of its page,
by two routes: a link to the text's page in the site's sources, and an
address in them that a `[[cited_as]]` entry matches. The sources read are
the stations' accounts and the passes' text, the glossary's recorded
sources, the Quarters' seeds, the pages of copy, and the entries' prose.
Nothing authored lists them, so nothing can drift. A Quarter's seed keeps
its source as it is, since a seed's source is held to an https address,
and is listed by the second route. No entry is edited by this change, and
an entry is listed by whichever route its prose already takes.

A claim's one-off `source`, in the approved metadata-emergence design,
keeps its own shape. Letting a claim rest on a library passage by
reference is not designed here.

### The reader's pages

Three kinds of page, each with its Markdown twin, its sitemap address, and
its line in `llms.txt`
([ADR 0009](../../adr/0009-agents-are-first-class-visitors-and-the-site-serves-them-at-full-depth.md)).
While the library holds no shelf, none of them exists and no page links
to one.

Each is designed at 320 px first, in one column, and reads without a
script.

**`/library/`, the Library.** Its title and two sentences on what it
holds. Then the shelves in the file's order: for each, its name as a link
to its page, its line, and the number of texts. The general reference,
once it exists, comes last. One closing paragraph says how the texts stand in law: each
is in the public domain or under the open license its page names, the
public domain being read for the United States and for life plus 70
years; the texts are their authors' and translators', not the Wheel's,
and CC BY 4.0 covers the site's own words around them.

**`/library/shelves/<id>/`, a shelf.** A breadcrumb to the Library. The
shelf's name and line. A link to its pass, or to the Apex, on the
domain's page. Then its texts in order, each one block in one column:

- the title, as the link to the text;
- the author, the translator, and the edition's year, on one line;
- the shelf's line for it;
- one of `Public domain`, `CC0`, its license's name, or `Cited by
  locator`, and, where the text is held by extent or unverified, that
  word beside it.

**`/library/<text>/`, a text.** In reading order on a phone:

1. A breadcrumb: Library, then the first shelf that lists the text.
2. The title, as the page's one `h1`, and under it the author, the
   translator, and the edition.
3. One status line: the license, what the words were read against, and
   the extent, as "Public domain. Read against the page images of the 1909
   printing. Whole." A text under a license gives its name as a link to
   the deed, and its credit.
4. Where the record marks passages: a short list, On the Wheel, of each
   passage's reference and line, linking to its anchor. Each row is a
   target large enough for a thumb.
5. The text. The body is at the site's reading size and no wider than its
   measure. A numbered division's heading is set as a quiet label before
   its words, and the larger divisions as headings. The division a link
   lands on is marked by the stylesheet's `:target` alone. A figure
   scales to the column and carries its caption.
6. The edition, under its own heading: the source's page as a link, the
   file fetched and the day, its SHA-256, the license's basis, what is
   omitted, and every shelf that lists the text.
7. Rests here: the stations, terms, seeds, entries, and pages that cite
   the text.
8. The foot row: previous and next on the shelf, and up to the shelf.

A text cited by locator has the same page without the fifth block. Its
status line says that it is cited by locator and why and, where `until`
is known, until when. Its passages give their references and lead out to the cited
address.

At 721 px and wider the text keeps one column at the reading measure.
Nothing is folded, at any width
([ADR 0016](../../adr/0016-an-entry-proceeds-from-what-can-be-checked-to-what-was-observed-and-nothing-on-the-site-is-folded.md)).

**The pages' place in the site**
([ADR 0027](../../adr/0027-best-practice-navigation-in-the-header-and-footer-is-the-top-priority.md)).
The footer's Learn group gains Library after the Glossary. On a domain's
page, a pass that has a shelf links to it beside the pass's name, and the
Apex likewise; a shelf's page links back to the pass's anchor there,
which is `source::anchor` of the pass's name, as the Wheel's page already
links a pass. A station's account reaches the shelf by its citation.
The Colophon's list of the site's pages gains the Library, and its copy,
which gives the terms and the exceptions that every page's footer points
to, gains the library's texts among the parts that keep their own
standing (`site/copy/colophon.md`). The library's pages are counted on
the Statistics page as other pages of text are. `library` joins the
names the render writes at the top of its output (`WRITTEN_FIRST` in
`tools/site/src/check.rs`), which a test holds to every rendering.

**Search** holds one record for each text: its title, author, translator,
shelf names, and its passages' references and lines. It does not hold the
body. The index is fetched whole by the browser, and the library's words
would in time outweigh everything else in it. An agent reads a text whole
from its twin.

**The text's twin** is the head as a list, then `text.md` as written,
with each figure's line made a Markdown image that carries its `alt` and,
under it, its caption. A twin shows no token of the site's own.

**Voice.** `site check` reads the site's own lines for the voice: a
shelf's `line`, a shelf's line for a text, and a passage's `line`. It does
not read the reading text, a `cite`, a `title`, an `edition`, or a
`basis`, which are a source's own words or a record's facts, as a glossary
source's `cite` and `at` pass unread.

**Links.** No library page takes an automatic term link. The reading text
is its author's, and the site's lines there are captions.

**The component** is one new stylesheet in `design/components/`, built on
the tokens alone, and the specimen shows a text's page.

**Weight.** `site render` already refuses a site above 112 MiB and names
its heaviest files, and the published site stands at 14.3 MiB. The
library adds no second guard. The first three shelves, held by extent,
are taken to add a few megabytes at most `[unverified]`. `site library`
reports the library's rendered weight so that its growth is seen before
the guard is met.

### The report

`site library [<shelf>]` prints the library, beside `site sources`:
each shelf, its unit, and its texts, and for each text its status, what
it was read against, its extent, its `until`, and its passages with the
stations each names. `site library --station <domain>#<anchor>` prints the
passages that bear on one station, with their addresses. It is how the circle
gathers a station's passages, how a pass's library step sees what its
shelf already holds, and how a text whose term has ended is found. It
reads and never writes.

### How the form fits the first shelves

The three first shelves (the Apex's, the alchemy texts for Dissolution, and
the vāyu texts) were made in haste for three workings, outside the
repository. They are the specimens this form was fitted to.

| What the shelves hold | What becomes of it |
| --- | --- |
| A `SOURCE.toml` for each text: title, author, translator, edition, source, the files fetched, the day, the license finding, a hash for each file | `text.toml`, with a `[[source.file]]` for each file fetched, and the license finding split into a status the check reads and a basis a person reads |
| `text.txt`: a whole fetched volume, mostly uncorrected OCR | Not held. The extent the unit rests on is corrected against the page images and held as `text.md` |
| A Text Creation Partnership file, with its XML | The source, named by its hash. The reading text is `keyed-transcription` |
| A typed transcription with no scan found (Ruland's *Lexicon* in Waite's translation) | Held as the entries cited, `unverified`, which its page says |
| A scan's PDF | The source, named by its hash. Figures are cut from it. A page that is not the work is never held |
| A folder with a record and no text (Spare's two books) | A text cited by locator, `not-open`, with `until = 2027-01-01` |
| The hash of a copy that was read and not taken | A `[[source.file]]`, on a text cited by locator |
| Locators by line number of `text.txt` | Anchors by the work's own references, and `[[passage]]` tables |
| A file of passages gathered for one station's working | `site library --station <domain>#<anchor>` |
| The manifest's lists of what was left out | Not kept as prose, which would go stale. A central text the shelf cannot hold has a record, and the glossary's file holds the rest. A text the first shelves left out for a share-alike license can now be held |
| The manifest's list of what was not verified | `[text]`'s `checked` and `omitted`, on the page |
| The yin-yang texts, which no station cites | Texts on the Apex shelf, each with the shelf's line, by the operator's decision |

### A table of correspondences

A table is a third party's tabulation that sets items of several
traditions in rows, as *Liber 777* sets a Hebrew letter beside a planet, a
plant, and a god. A work that is itself such a tabulation is a table for
this design, and comes in only by the gate below. A text that carries
tabular matter in passing, as *Liber O* does, is a text.

#### What a table would be in the graph

**It is bound to glossary terms, and to nothing else.** A binding says
that one cell of the table names the same item that one glossary term
names. A table's row then sets its bound terms side by side. Each pair of
bound terms in one row is a **correspondence**: the two terms, the table,
the row, and the two columns.

- A binding never names a station, a pass, a domain, a tag, or a lens.
  Binding the Wheel's own places to a table's rows would lay that table's
  scheme over the Wheel's structure, which is to set its tradition at the
  center. A table reaches a destination only through a term the
  destination already holds.
- A binding never names a term the site marks as its own. Nothing outside
  the site stands behind such a term, so a table cannot be speaking of it.
- A cell that names nothing the glossary holds stays unbound, and stays
  the table's own words.
- A binding is an identity claim and the Wheel's own, so it is never made
  from two strings being alike (library record, 15). A second reader reads
  each against the term's sealed sources.

**It changes nothing the graph holds.** A correspondence is a new kind of
join, labeled with its table (library record, 14). It adds no term, no
claim, no lens, and no link in any page's prose. No destination's
concepts, lineages, or lenses change. The site's own identifiers are the
reference the table is mapped to, and neither they nor any earlier table
is rewritten (library record, 16). The assertion stays the table's, as a
tradition's claim stays the tradition's (voice reference, clause 5).

**No page of the Wheel shows a correspondence by this change.** An
admitted table has its own page in the general reference, and `site
tables` prints its correspondences. A view that sets a correspondence on a
station's page or a term's definition is a later design, and each admitted
table is back-tested against that view before it shows anything.

**An admission may bind nothing.** A table admitted with no binding is
there to read and joins nothing (library record, 14). Its back test's
report says that nothing in the graph changes.

**This is this change's scope, and no rule for good.** A later table that
needs to be bound to more than terms is a new question for the operator.

#### A candidate

A candidate is a directory outside the repository:

```toml
# table.toml: the record, as a text's, and the columns held
title = "…"
author = "…"
edition = "…"
[source]    # as a text's
[license]   # as a text's, by the same rule

[[column]]
id = "…"
heading = "…"       # as printed
```

```toml
# rows.toml: the cells, each in the table's own words
[[row]]
key = "…"           # as printed
[row.cells]
"<column id>" = "…"
```

```toml
# bindings.toml: the Wheel's own file
[[binding]]
row = "…"
column = "…"
term = "…"          # a canonical name from site/glossary.toml
```

A candidate holds the columns it proposes and no others, so a table can be
put to the operator a few columns at a time. Its cells are transcribed
from a printing the license rule lets the shelf hold, and read against
its page images, by the rule for a text. A dataset someone else made from the printing can help
the transcription and is not what the candidate rests on. The bindings are
kept apart from the cells, since the cells are the table's and the
bindings are the Wheel's (library record, 14).

#### The back test

`site back-test <candidate>` reads the working tree and the candidate and
prints a report. It writes nothing in the tree. It builds the graph's
projection twice from one base, without the candidate and with it, and
the tree's own projection stays the authority (library record, 1). The
two are meant to differ, so nothing is compared for equality. The report
is the difference, and reading it is the test.

It refuses, before any report, a candidate that is malformed; whose
license status is not one the public shelf takes; that binds a cell twice;
or whose binding names a term the glossary lacks, a term of the site's
own, or a cell the rows lack. These are settled before the run and are
the program's to decide (library record, 2 and 4).

The report is Markdown, with a summary a phone shows without scrolling
far, and then these sections:

1. **What was read.** The table and its edition, the SHA-256 of each of
   the candidate's three files, the tree's commit, and whether the tree
   was clean, and which of the graph's inputs the tree held (below). The
   same inputs give the same bytes: the report holds no clock and no path
   of the host (library record, 2).
2. **Reach.** Rows, columns, and cells; cells bound and unbound; the terms
   bound, by lineage, against the glossary's count for each lineage.
3. **Correspondences.** Each one, by row, in the table's own words: the
   two terms, their lineages, and whether it stays within one lineage or
   crosses between two. A crossing is named where it is made (voice
   reference, clause 9).
4. **What each would join.** For each correspondence, the destinations and
   pages that hold one term and those that hold the other, as the tree
   gives them (below). A table touches every destination that takes a
   term it binds, and this section is where the operator sees that reach.
   Pairs that the graph does not join today are listed apart from those
   it does.
5. **Ambiguity.** A term bound from two rows; two cells of one row bound
   to one term; a row with one bound term, which joins nothing.
6. **Against what stands.** A correspondence that an admitted table
   already makes. A difference from an admitted table: the candidate sets
   a term beside a term of some lineage, and the admitted table sets it
   beside another term of that lineage. And, once destinations hold
   claims, a correspondence between a term and one that some destination
   sets aside. Differences are listed and not judged or resolved
   (library record, 16). A table's columns carry no kind for the program
   to compare, so the lineage, which every sourced term has, is the
   measure.
7. **The center.** Before and after: for each lineage, how many
   correspondences touch its terms, and the terms that most
   correspondences pass through. A table that makes one tradition's terms
   the hub of most joins shows here.
8. **What would change on the site.** The pages that would differ if the
   table were admitted as it stands. By this design that is the table's
   own page, the general reference's shelf, and the lists that name them,
   and the report says so in a sentence, with the statement that every
   later view of the graph would read these joins.
9. **What nothing here shows.** The report shows what a table would
   connect. Whether the connections are sound is not something a run can
   show (library record, 2), and the report says so.

**What the back test reads of the graph** is whatever the tree holds on
the day, through the program's own reading of it, and never a form this
design assumes.

- At `1d925c80`: a destination's authored `concepts`, a set's
  `operation`, and the pages that use a term, as the glossary's page
  already computes them for its line of uses.
- Once the wheel-architecture design lands: a pass's operations in place
  of a set's.
- Once the metadata-emergence design lands: a destination's computed
  concepts, lineages, and lenses, and its claims' stances. Until a
  destination holds a claim, section 6 has no line on what is set aside,
  and says so.

So the back test waits on neither design. Whichever lands after it moves
the back test's reading with the rest of the program's.

#### The gate

1. A candidate is prepared on the operator's word, which names the table,
   and one candidate is under test at a time.
2. Its license is found, its cells read against the page images, and its
   bindings read by a second reader.
3. The back test runs against `main`. The report and the candidate's
   hashes go to the liaison for the operator's queue, with no deadline.
   Only that table waits.
4. The operator admits it, refuses it, or asks for a narrower candidate.
   The decision, its date, and its reason are recorded in
   `docs/library.md`, in a register of the tables put to the operator, the
   refused ones included.
5. On an admission, the back test runs again against `main` as it then
   stands. Where its correspondences or what they join differ from the
   report the operator saw, the difference goes back to the operator
   before anything is merged (library record, 3).
6. One patch adds `library/tables/<id>/`: the candidate's three files,
   byte for byte as the report read them, the report as `back-test.md`,
   and the admission as a file of its own.

```toml
# admission.toml
date = 2027-01-15
tree = "<the commit the report read>"
table = "<SHA-256 of table.toml>"
rows = "<SHA-256 of rows.toml>"
bindings = "<SHA-256 of bindings.toml>"
report = "<SHA-256 of back-test.md>"
joins = 12          # the destination pairs its correspondences joined
```

The admission stands apart from the three files so that the hashes the
report printed are the hashes of the files in the tree, the table's
record of its source and license included.

**`site check` holds the gate in the tree.**

- A table with no `admission.toml` is refused.
- `table`, `rows`, and `bindings` are the hashes of the three files as
  they stand, and `report` the hash of the report beside them. A changed
  cell, binding, or record is refused until the table is tested and
  admitted again, as a changed definition is refused until it is read
  again (library record, 4).
- A binding is held to the rules the back test holds.
- A notice, never an error, says when the destination pairs a table's
  correspondences join are no longer the number its admission recorded.
  The graph grows, and a table's reach grows with it unseen. The notice
  gives both numbers, so that whoever reads it can ask for a fresh back
  test.

The limit is the seal's: a session can write an admission the operator
never gave. What the check stops is a table added or altered in passing.
The record of the decision in `docs/library.md`, with its date and
reason, is what a reader checks an admission against.

A second limit is stated beside it. No check can tell that a work brought
in as a text is itself a table of correspondences. The library step's
routine says that such a work is not imported, and names the gate; the
review of an import's patch is asked whether any text in it is one. A
table read as a text binds nothing, so the graph is closed to it either
way, and what the routine and the review keep is the first answer of the
liaison's: that such a work is not on the site before its admission.

Until the part that reads `library/tables/` is built, `site check` refuses
any file there, as it refuses a file it does not know anywhere in the
library. The gate is closed before it is built.

**An admitted table's page,** `/library/tables/<id>/`, is designed at a
phone's width as the texts are. It gives the record, the admission's date,
and the table by row: each row a block with its key, and under it each
column's heading and cell as a list. A wide table is never set as a grid
that scrolls sideways. A bound cell links its glossary term.

`site tables [<id>]` prints each admitted table's correspondences and what
each joins today, and `site tables --term <name>` prints what the admitted
tables set beside one term. It is how the circle identifies a
correspondence.

## Tests

- **The check's cases,** each on a fixture: a shelf whose pass no domain
  holds; a shelf that lists a text the library lacks; a text on no shelf;
  a shelf with no text; a text named `shelves` or `tables`, or beginning
  `shelves-` or `tables-`; a key the tables do not know; words
  kept under `not-open`; a held text with no `basis`; a text under
  `cc-by` with no `credit`; a `text.md`
  that does not match its hash, is over the bound, holds raw HTML or a
  link, holds a level-1 heading or skips a level, or repeats an id; a
  held text with no `[[source.file]]`; two texts whose `[[cited_as]]`
  match one source; a retired id used as an anchor; a passage whose
  `at` or `stations` does not resolve; a link in the site's sources to a
  library address that does not exist; a file the library does not know;
  any file under `library/tables/`, until part 6 is built.
- **The render,** on a fixture library: the three kinds of page and their
  twins; the Library's line in the footer and in `llms.txt`; the sitemap;
  a text's search record, with no body in it; a pass's link to its shelf;
  a figure in the page and in the twin; the line In the library under a
  glossary term whose recorded source a `[[cited_as]]` matches, on the
  page and in the twin, with the term's seal unchanged, and no such line
  for a second work at the same address; Rests here, by both routes, with
  a seed and an entry in it; the Colophon's list; and the Statistics
  rows. A site with no shelf renders no library page and no link to one.
  The footer's unit test, which holds the Learn group to a fixed list
  (`footer_maps_every_standalone_page_in_groups_by_what_a_reader_is_after`
  in `tools/site/src/render.rs`), is changed with the footer and holds
  both cases. The test that holds `WRITTEN_FIRST` to a rendering's top
  level passes with `library` in it.
- **In the browser,** in the site's own browser tests
  (`tools/frames/test-site.mjs`): `library` joins the directories whose
  every page the tests walk at 390 px, which are `wheel`, `entries`, and
  `philosophy` today; and at 320 px, where the tests check named pages, a
  text's page, a shelf's page, and the Library's page each show no
  sideways scroll, and a link to an anchor lands on its division.
The three that follow are the tests of parts 5 and 6, and are written
when those parts are built.

- **The back test:** the same tree and candidate give the same bytes; the
  tree is unchanged after a run, by `git status`; each refusal; each
  section, on a fixture candidate with a crossing, an ambiguity, and a
  disagreement with a fixture's admitted table.
- **The overlay changes nothing:** with and without a fixture's admitted
  table, every destination's concepts, lineages, and lenses are the same,
  and a rendering differs only in the library's own pages and the lists
  that name them. This last is a comparison of the files of two
  renderings and no unit test. No helper compares two renderings whole
  today: `tools/glossary-links.sh diff` renders two trees and compares
  their term links alone, and shows the way.
- **The admission:** a table with none is refused; a changed cell, a
  changed binding, a changed record, and a changed report are each
  refused; the notice fires when the joined pairs differ from the number
  recorded.

For every part, `bin/check` and `python3 craft/bin/check` pass.

No test may freeze a source's words: a fixture's text is made up, and no
test asserts a sentence of a kept text. No test freezes the site's own
lines, the wording of a status line, or a report's prose beyond its
section headings and its counts.

## The records

- **A new ADR:** the Wheel keeps a library of its source texts, a shelf
  for each pass and for the Apex, and a general reference. It records the
  operator's decisions of 2026-12-19 and 2026-12-20 with their reasons,
  that a text is kept once and held only as read, the license rule as
  the liaison answered it, and that a passage is addressed by its work's
  own references.
- **A new ADR:** a table of correspondences enters the site's graph only
  by the operator's admission after its back test. It records the decision
  of 2026-12-19 (23:40Z) with its reason, what a table is bound to, and
  that an admission is tied to the bytes admitted.
- Their numbers are the next free when the build opens. This design read
  0043 as the highest in the tree; whether a change in flight has taken a
  later number is `[unverified]`.
- **ADR 0039,** by a dated amendment: a library text and its figures keep
  their own standing, in the public domain or under the license the
  text's record names, as a part others made, and CC BY 4.0 covers the
  records and the site's lines.
- **The README:** the License section's first rule gains the library's
  texts; the layout table gains `library/`; the commands gain `site
  library`, and `site back-test` and `site tables` when parts 5 and 6
  are built; the index of decisions gains the two records.
- **`site/copy/colophon.md`,** the site's own statement of its terms and
  exceptions: the library's texts and figures join the parts that keep
  their own standing. It changes with the first shelf to land, so that
  it says nothing of a library the site does not yet have.
- **`docs/site.md`** gains a section, The library, as the reference for
  the files, the pages, and the checks.
- **`docs/library.md`,** new: the library step, the gate for a table, and
  the register of the tables put to the operator.
- **`AGENTS.md`,** under Kept and pinned bytes: a library text changes
  only by the library step, and a table only by an admission. Under
  Everything committed is public: a source's pages that are not the work
  are never committed.

## The parts, in order

All parts are in escapewheel.org. Each is a patch, or for part 3 three
patches, built by a hand that the Mayor starts and merged by the Mayor.
Each leaves `bin/check` passing, and each is done when it is merged and
what is named as its proof holds.

Parts 1 to 4 are this change. Parts 5 and 6 are designed and approved
here, and are built when the operator names the first table, by the
liaison's seventh answer. Until then part 1's refusal of any file under
`library/tables/` keeps the gate shut.

1. **The records and the schema.** The two ADRs, the amendment to ADR
   0039, the README, `docs/site.md`, `docs/library.md`, `AGENTS.md`, and
   in `tools/site` the library's files, their checks, the refusal of any
   file under `library/tables/`, and `site library`. No data and no page.
   It waits on nothing. Proof: the check's cases pass on fixtures, and
   the site renders as before.
2. **The pages.** The three kinds of page with their twins, the lists,
   search, the footer, the Colophon's list, a pass's link, the line In
   the library on the glossary, Rests here, the component, and the
   specimen. It waits on part 1. Proof: the render's and the browser's
   tests pass on a fixture library, and the site, which has no shelf
   yet, renders as before.
3. **The first three shelves.** Three imports by the library step, each a
   patch of its own: the Apex, the alchemy texts, and the vāyu texts,
   with their stations' citations pointed at them wherever the shelf
   holds the edition and translation cited. The first of the three to
   land also changes the Colophon's copy. Each waits on parts 1 and 2,
   and none on another. Spare's two books stay cited by locator until a
   scan of each first printing is found, whatever the date. Proof, for
   each: its review has verified the license findings and read the
   reading texts against their sources, and its pages were looked at on
   a phone's width.
4. **The craft.** The formulation's first step reads the pass's shelf
   before it reads from memory, and marks what the shelf lacks as a gap
   (`craft/skills/archetypal-correspondences/SKILL.md`). The glossary
   pass's step that finds a source looks on the shelves first
   (`craft/glossary/glossary-pass/SKILL.md`, step 4). The circle's map
   changes wherever a skill's reading does. Both skills say that no
   formulation and no casting waits for a shelf: where a pass has none
   ready, each step is as it is today. The part changes `craft/`,
   so the Mayor merges it outside the crafting circle's hours. The
   circle reads the shelves from its checkout of this repository, which
   its opening brings to `main`
   (`craft/skills/circle-opening/SKILL.md`). It waits on part 1, and is
   of use from part 3. Proof: `python3 craft/bin/check` passes.
5. **The back test,** when the operator names the first table. The
   candidate's form, `site back-test`, and its report, proved on a
   fixture. It waits on part 1. Proof: the back
   test's cases pass, and a run leaves the tree unchanged.
6. **The gate in the tree,** with part 5. `library/tables/`, the
   admission and its check, the table's page, and `site tables`, proved
   on a fixture. It waits on parts 2 and 5. No table is added by it: the
   first table follows by the gate's own steps. Proof: the admission's
   cases pass, and the tree holds no table.

Outside the repository, and named here as a seam: the Mayor starts the
library step at the start of each pass, and the liaison carries a back
test's report to the operator and the operator's word back.

## Completion

The change is done when parts 1 to 4 are merged; the Library, its first
three shelves, and their texts are published on escapewheel.org; the
stations of those three units cite their shelves wherever the shelf holds
the edition and translation an account cites; the formulation reads a
shelf where one is ready; and `site check` refuses any file under
`library/tables/`. No table has been admitted, and none is in the tree.
Parts 5 and 6 are no part of this completion.

## Coordination with changes in flight

- **wheel-architecture** (approved, not built). A shelf names its pass by
  name, so its cutover edits the `pass` of each shelf it renames, as it
  edits other readers of a pass's name. Whichever change lands second
  makes the edit, and adds the refusal of two shelves on one pass. A
  passage's `stations` name a station by its domain and its anchor,
  which that design keeps as the slug's default. Station accounts that it rewrites keep their
  library links.
- **metadata-emergence** (approved, not built) and metadata-population.
  This design adds nothing to a claim, a lens, or a term's seal. The back
  test reads the graph as the tree holds it on the day:
  [What the back test reads of the graph](#the-back-test).
- **notes-edits** works on the Field notes. This design touches no entry.

## The outside review

One round, on 2026-12-22, by a model of another family: Gemini 4 Neon,
run read-only through the Antigravity CLI from this checkout. The run's
own record shows `gemini-4-neon-high` as the model of every one of its
forty turns. Its report is headed "Reviewed by Gemini (Antigravity)".

It read the spec as first committed, which is `9c92cde0` on this branch
since the branch was moved onto `main`, before the liaison's answers were
applied, and the live repository in this checkout, the first shelves,
and the private record of the library's readings in general terms. Its
verdict was approvable after revision. It ran no build and no test.

The designer checked each finding against the live files before deciding
it. All fourteen are taken. Where a finding offered more than one fix,
the entry says which the design took.

1. **Blocking. The glossary's page renders no list of sources, so a link
   "after that source" has nowhere to stand, and one address is cited for
   two works.** Confirmed in `glossary_page` and the glossary's twin, and
   in the glossary's file, where one term cites one file of *The Equinox*
   for *Liber O* and for another work. Taken, by the first of the two
   fixes offered: the link is a line under the term, on the page and in
   the twin, and no link inside a definition is rewritten. A
   `[[cited_as]]` entry may also name words of a source's `cite`.
2. **Blocking. One `[source]` cannot hold a source of several files, and
   the keys of a locator record with nothing fetched are not stated.**
   Confirmed in the first shelves' records. Taken: a `[[source.file]]`
   for each file, and what a text cited by locator may leave out.
3. **Blocking. The back test names fields of two designs that have not
   landed, and "columns of one kind" has no field behind it.** Confirmed
   in `tools/site/src/source.rs`. Taken: the design now says what the
   back test reads in each state of the tree, and, of the two fixes
   offered for the second half, measures a difference between tables by
   lineage and adds no field.
4. **Blocking. `library` is missing from the names the render may write
   at its top level, and a text's name can collide with a shelf's on the
   Statistics page.** Confirmed in `WRITTEN_FIRST` and
   `statistics_row_id`. Taken: the name is added, the colliding names are
   refused, and the pages are counted.
5. **Blocking. The public domain and CC0 alone is narrower than the
   operator's words, and a text under an open license would be called "in
   copyright".** Taken, and already settled when the report came: the
   liaison's third answer admits CC BY and CC BY-SA, and the status of a
   text the shelf cannot hold is `not-open`, with its reason in `basis`.
6. **Should fix. The Colophon, which every page's footer names as the
   place for the terms and exceptions, is not changed.** Confirmed in
   `site/copy/colophon.md` and the page template. Taken: its copy and its
   list of pages are among the records and the parts.
7. **Should fix. An admission written into `table.toml` changes the file
   whose hash the report printed; the refusal of `library/tables/` before
   part 6 is in no part; and nothing stops a table being imported as a
   text.** Taken: the admission is a file of its own, part 1 lists the
   refusal, and the second limit is stated with what keeps it.
8. **Should fix. Readers missed: entries and the Quarters' seeds already
   cite texts of the first shelves; the footer's unit test holds a fixed
   list; the browser tests walk named directories; and the glossary
   pass's step that finds a source is not changed.** Each confirmed.
   Taken: Rests here reads seeds and entries and edits neither, the two
   tests are named, and part 4 changes the glossary pass's step. The
   report also showed that the circle's opening brings its checkout of
   this repository to `main`, which settles a claim this design had
   marked unverified.
9. **Should fix. A station's anchor is unique on its page and not across
   the Wheel, and a passage's `stations` is an authored join that needs
   its boundary said.** Confirmed in `tools/site/src/check.rs`. Taken: a
   station is named by domain and anchor, and the list serves the report
   alone.
10. **Should fix. The twin would show the figure's token, `text.md` could
    hold a level-1 heading, the example skips a heading level, and a
    figure's address is left open though only `/assets/` is named by
    bytes.** Each confirmed. Taken.
11. **Should fix. Three gathered claims had no mark in the body, the
    published site's weight had no source, and the link helper does not
    compare renderings.** Confirmed. Taken: the claims the reviewer and
    the designer have since read are stated as read, three stay marked
    and gathered, the published branch is among the sources, and the
    test's description is corrected.
12. **Should fix. Whether an empty general reference exists, whether an
    entry's citation of E.J. Gold makes a record, and each part's proof
    and owner are not said.** Taken: a shelf exists from its first text,
    an entry's citation makes no record, and each part names its proof
    and who merges it.
13. **Should fix. The record of the 2026-12-19 decision drops the bound
    on the private home, the 2026-12-22 reason is not marked as restated,
    and five choices are missing from Answered from silence.** Confirmed
    against the change's record. Taken.
14. **Minor. A British spelling.** Taken.

What the review could not read: the standing decisions at their own
records, the mail between the Mayor and the liaison, the private
repositories, and changes in flight other than `main`. The claim about
the next free ADR number stays unverified for that reason.

## Answered from silence

The operator reads this section. Every choice in its table rests on no
decision, and each is open to their correction.

**Not from silence: the six questions that are the operator's.** They
were answered by the liaison, in the operator's part, and are recorded
with their reasons under
[Answered by the liaison](#answered-by-the-liaison-in-the-operators-part).
They are named here so that the operator reads them beside the rest: a
book that is itself a table comes in only by admission; a table is bound
to glossary terms alone, in this change; the shelf takes the public
domain, CC0, CC BY, and CC BY-SA; OCR is published only as corrected, and
Ruland's page says it is unverified; a station's link moves to the shelf
only where the shelf holds the edition and translation cited; and no real
table is prepared until the operator names one. A seventh was decided by
the liaison at the approval: the back test and the gate's own parts are
built when the operator names the first table.

**The design's own.** Each is a how, answered by this design.

| Choice | Reason |
| --- | --- |
| The library is `library/`, with one file of shelves and a directory for each text. | A text serves several units, so it cannot live under one shelf. |
| A shelf's address is a name with no number, under `/library/shelves/`, and a text's is `/library/<text>/`. | A pass's number can move. A citation is the address most often written, so it is the shortest. |
| The fetched bytes are named by hash and not committed. | A volume holds more than the shelf does, a scan carries pages that must not be published, and no clone should carry scans. |
| The reading text is kept under its hash and is not regenerated by a program. | It is a reading, and the glossary keeps a reading the same way. |
| A text is one page of at most 256 KiB, and a longer work is held by extent. | One text, one address. The bound is a judgment with no measurement behind it yet. |
| A passage's address follows the work's own references, and a published anchor is retired and never reused. | A line number breaks at the first correction. |
| A text cited by locator has a record only where it is central to its unit. | The glossary's file is already the one record of what its terms cite. |
| A record for a work of E.J. Gold's is added only when a page cites it, and holds a title, an edition, and places. | The shelf takes what the site cites, and the private reference stays where it is. |
| Search holds a text's record and not its body. | The index is fetched whole by the browser. |
| No library page takes an automatic term link, and the reading text is not read for the voice. | The words are their author's. |
| The feed carries nothing of the library. | The feed is the workings'. |
| The library step is a routine for a session and builds no importing program. | Each source needs its own handling, and what stands is reused before a mechanism is added. |
| A candidate lives outside the tree. | The tree then holds admitted tables alone, and the gate is one patch. |
| A candidate's cells are transcribed from a printing the license rule lets the shelf hold. | It is the rule for a text, and a dataset's own license need not then be settled. |
| The statuses are named `public-domain`, `cc0`, `cc-by`, `cc-by-sa`, and `not-open`, in a closed list that a change with its reason can extend. | The liaison's answer names what the shelf takes. A closed list catches a mistyped or unexamined license, as the lineages' list does. |
| A text under CC BY or CC BY-SA records its license's version, the deed's address, and the credit, and its page and Markdown twin show them. | The license asks for attribution, and the README's rule for parts others made is to keep each under its own license and say so. |
| The corrections made to a share-alike text stay under its license. | Share-alike asks it, and the page then says one thing of the whole text. |
| An unverified text carries a `note` that its page shows. | The liaison's fourth answer asks that Ruland's page say what the copy is. A field keeps the sentence beside the status it explains. |
| Whether an account cites the shelf's edition and translation is read from the account's own citation, and where that is in doubt the link stays. | The liaison's condition exists so that a citation opens what it names. Staying is the answer that cannot mislead. |
| A passage may name a station whose account does not cite it, as `<domain>#<anchor>`, and that list serves `site library --station` alone. | The circle gathers a station's passages before an account cites them. Kept out of every page's lists, it adds no authored join to the site. |
| Rests here reads the stations' accounts, the passes' text, the glossary's recorded sources, the Quarters' seeds, the copy, and the entries' prose, and nothing is edited to be listed. | A reader of a text is shown everything on the site that cites it. Seeds keep their https sources, and entries are another hand's. |
| A recorded source is matched to a text by `[[cited_as]]`, an address and, where one address serves several works, words of the source's `cite`. The glossary shows the match as a line under the term. | The glossary's page renders a term's definition and no list of sources, and the definition is sealed, so the link cannot stand inside either. |
| The names `shelves` and `tables`, and names beginning `shelves-` or `tables-`, are refused for a text. | They are the library's own routes, and the Statistics page would give two pages one row. |
| A source's files are recorded one table each, and a text cited by locator may record none. | The first shelves' sources are often two files, and a printed book has none. |
| A shelf is in the file from its first text, so the general reference is added when it first holds something. | A page that lists nothing tells its reader nothing. |
| A work of E.J. Gold's gains a locator record only when a station or a glossary term cites it, and a citation in an entry makes none. | The shelf's scope is what the stations rest on and what the glossary cites. |
| The reports are `site library`, with `--station`, and `site tables`, with `--term`, each read-only. | `site sources` and `site lenses` are the reports that stand, and these follow their form. |
| A back test's report holds no clock and no path, so the same inputs give the same bytes. | The operator may read it weeks later, and a second run must be able to show that nothing moved. |
| A difference between two tables is measured by lineage: one term set beside two different terms of one lineage. It is listed and not judged. | A table's columns carry no kind the program could compare, and every sourced term has a lineage. |
| The admission is a file of its own beside the table's three files. | The hashes the operator's report printed are then the hashes of the files in the tree. |
| A figure is written under `/assets/library/<text>/`, and a text's twin carries it as a Markdown image. | The render names by their bytes the files under `/assets/`, and a twin shows no token of the site's own. |
| The library's pages are counted on the Statistics page. | They are pages of text, and no reason sets them apart. |
| The Colophon's copy changes with the first shelf to land, and its list of pages with the pages. | Its copy is prose and cannot be conditional, and it should say nothing of a library the site does not have. |
| A binding is the same item or it is nothing. | A "related" binding would be a second, weaker kind of join for the operator to judge. |
| An admission records the hashes of what was admitted, and a changed table is refused until admitted again. | It is the seal's form, already in use. |
| A notice gives a table's joined pairs against the number admitted. | A table's reach grows with the graph. A notice steers and does not gate. |
| The tables put to the operator are registered in `docs/library.md`. | A refusal is a decision too, and needs its date and reason kept. |
| No page of the Wheel shows a correspondence. | A view is a design of its own, with a back test against it. |
| The spelling is "license" in every key and line. | The repository's text is American English. The first shelves wrote "licence". |

## Non-goals

- Admitting a table, or preparing a real one as a candidate.
- A view of correspondences on a station's, a term's, or a working's
  page.
- Any change to the glossary's source model, a term, or a seal.
- A claim that rests on a library passage by reference.
- A tradition's whole canon, a dictionary, or a commentary beyond the
  passage a station rests on.
- A list on a shelf of everything its unit cites that the shelf cannot
  hold.
- A program that fetches, converts, or recognizes text.
- A durable store on the host for the fetched bytes.
- Translating anything, or publishing a text in its original language
  beside its translation.
- Any entry, any Field note, and the Wheel's own files but for a
  station's citation links. Which edition or translation a station rests
  on is not changed.

## Constraints

- No table of correspondences is in the tree before the operator admits
  it.
- No words of a text the license rule keeps off the shelf are committed,
  in a text, a figure, a test fixture, or a commit message.
- Nothing of the private reference to E.J. Gold's lineage is committed
  beyond a title, an edition, and a place that a page of the site cites.
- No page of a source that is not the work is committed.
- Every seal in the glossary stands.
- Every URL, the feed and its instants, first-use accounting, and the
  share cards are unchanged.
- The published site stays under its weight's guard.
- `craft/` changes outside the crafting circle's hours.

## Library

The need: how a candidate dataset is tested against a system of record
before a person admits it, how imported bytes and the text made from them
are kept and identified, what address a passage takes that survives
correction, and how a third party's table is joined to a graph without
adopting its model.

Citations. The reference library was read on 2026-12-22, and the record
holds sixteen passages:
`pentaxis93-library: citations/escapewheel.org/2026-12-22-source-library-design.md`.
The design's judgments that rest on a passage say so by its number. The
library held nothing on addressing a passage within a document, and
nothing on aligning two vocabularies, so the rule that a passage follows
its work's own references, and the rule that a binding is the same item
or nothing, are the design's own. The record lists four corrections to
the catalog.

## For the operator

Nothing put to the operator is open, since no one was in the chair. The
six questions that are theirs were answered by the liaison, and are at
the head of this document and, in full, under
[Answered by the liaison](#answered-by-the-liaison-in-the-operators-part).
Two of them the liaison answered otherwise than the design recommended:
the shelf also takes CC BY and CC BY-SA texts, and a station's link moves
only where the shelf holds the edition and translation cited. A seventh
the liaison decided at the approval: the back test and the gate's own
parts are built when the operator names the first table, which then
waits for them.

One question is left for the operator by the liaison's second answer, and
nothing waits on it: whether a later table may be bound to more than
glossary terms. It arises only when a table needs it.

No settled thing is believed wrong. Two findings of the first shelves
bear on what the site cites today and are already with the liaison: the
cited transcription of *The Book of Pleasure* carries a typist's note at
the Strength station's passage, and the glossary's copy of *Liber O* is a
modern e-text.

## Unverified repository claims (for the plan)

- That 0043 is the highest ADR number taken, with no later number claimed
  by a change in flight.
- That the Text Creation Partnership's files on the first shelves are
  under CC0, and that no scan of the 1893 printing of Ruland's *Lexicon*
  can be had. Both are the first shelves' findings, inherited and not
  made again.
- That the first three shelves' texts, held by extent as designed, add a
  few megabytes at most to the rendering. No rendering was made.

## Mid-session asks

None.

## Left to the plan

- How the reading text's ids are parsed, and the exact keys of a
  `[[figure]]`.
- Where the library's pages stand in the sitemap and in `llms.txt`.
- How the Library is named beside the Colophon's present line for the
  Installation page, whose link reads "The public library, and what each
  face reads".
- The order of the work inside each part, and whether part 2's computed
  link on the glossary lands with the pages or after them.
- For each station of the first three units, whether its account cites
  the edition and translation the shelf holds, read from the account. The
  Udāna station cites a page whose English is Müller's in another
  compilation, and the plan reads which of the two its citation names.
- How the back test obtains the pages whose prose links a term: from a
  rendering it makes outside the tree, or from one it is given.
- The extents of the first three shelves' texts, which each import
  settles by the scope rule.
- The words of `docs/library.md`, of the two ADRs, and of the craft's
  change.
- Line endings and attributes for the library's files in
  `.gitattributes`.
