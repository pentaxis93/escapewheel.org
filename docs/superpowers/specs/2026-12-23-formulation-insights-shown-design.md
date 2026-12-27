# What a formulation finds out reaches the reader: design

Date: 2026-12-23, revised 2026-12-24 and 2026-12-27

Slug: `formulation-insights-shown`

Home: escapewheel.org

Status: approved by the liaison on 2026-12-23, and the wording of its specimen
by the operator the same day. Made smaller on 2026-12-24, after a reading that
asked of each piece whether it deserves to exist, by the decisions in
[section 1](#made-smaller-on-2026-12-24), which the liaison answered as the
approver. What a reader of the site meets is the same as was approved.

## Intent

A working of the Wheel is formulated in a session of the operator and the
agents. Formulating shows things no single working holds: how the faces cast
at one station answer each other, or what the stations of one pass have in
common. Since 17 December 2026 a formulation's raw insights are kept beside
its working in the private workshop, and no reader of the site sees any of
them.

This change gives an insight a public form and a place. A reader on the page
of a station, or at a pass, meets what the workings there have found out, sees
what each insight rests on, and can tell an untested one from one that a later
casting has borne out. The page stays clear as insights accumulate, and stays
true as new castings bear an insight out or go against it.

## 1. Decided

### By the operator

1. **2026-12-23, 15:18Z. A reader meets an insight on the page of the station
   or pass it belongs to.** Chosen over a page of its own for each insight,
   linked from everything it touches, and over no showing at all, with
   insights feeding only entries, claims, and essays. As the choice was put:
   the page grows as its workings teach more, and each insight says whether it
   is still a guess or has held up in wear. The cost taken with it is longer
   pages that need care to stay clear.
2. **2026-12-17, 12:05Z. A circle's closing keeps a formulation's raw insights
   beside the working, with the voices that took part.** The reason, as the
   closing skill gives it: each station keeps what its formulations find while
   the thread is still available. The cadence named then for distilling them:
   a station, after its harmonics are made. By the liaison's decision of
   2026-12-20, a formulation that closed with no lock keeps its insights under
   `research/` instead.
3. **2026-12-05, 17:10Z
   ([ADR 0013](../../adr/0013-a-face-of-the-wheel-is-a-sibling-at-its-station-or-has-no-station-yet.md)).**
   Each face keeps its own entry, nothing is put back into an earlier
   casting's entry, and no page gathers a station's analysis. The reasons were
   that siblings share an archetype and little else on their pages, and that
   one page for a station would tend to make the first casting the root.
   Decision 1 sets insights on the station's page all the same; section 4
   drafts the narrow exception that records it.
4. **2026-12-23. The specimen's wording is approved, with one cut:** a
   sentence that told a conclusion's possible second explanation. The reason:
   it only restates what every disciplined scientist already understands. So
   no insight's text carries general caution (section 2.5).

Two standing decisions bind the text as well: the site keeps nothing that is
no longer true
([ADR 0014](../../adr/0014-the-site-keeps-nothing-that-is-no-longer-true.md)),
and a first-person observation of a wear changes only to match the raw record
or at the operator's word
([ADR 0036](../../adr/0036-published-entries-are-revised-under-change-warrant.md)).

### By the liaison, as the approver, on 2026-12-23

An insight may conclude what no single entry says. Its evidence is held to the
entries, and its conclusion is the Wheel's own, marked by its standing and its
test. The liaison also answered six questions that are the operator's, each as
the design recommended and each open to the operator's correction
([section 7](#7-for-the-operator)).

### Made smaller on 2026-12-24

The Mayor's decisions. The reason for all of them: what a reader of a station
or a pass never meets costs more to build and keep than to go without. The
liaison accepted the change of the record, the guidance on numbers, the end of
the check for numbers of the Map, and the carry-over's patches, each open to
the operator's correction.

| Decided | It replaces |
| --- | --- |
| A record holds its present state, and Git holds its history, as elsewhere on the site | A list of dated events in the record, from which the standing was worked out |
| No check looks for the numbers of stations, passes, and workings in a text. The second reader does | A detector in `site check` |
| The home follows from `about` alone. A later insight that cannot be placed without the key brings it back | A key, `scope`, that moved a home outward, which no approved insight uses and every check and page would have carried |
| The number of insights to a home is guidance in the routine | A bound that failed `site check` |
| Nothing is written for the new Map before the Map moves | A second fixture, and code kept ready in the plan |
| The insights kept so far come over in one or two patches, and a station with no capture gets none | A patch and a publish for each station |

The liaison kept one piece that the Mayor would have cut, the list of words a
record shares with a private file, in a smaller form. The reason: the private
files hold the operator's and the models' own words, what is published cannot
be called back, and copied words are what a machine finds surely and a reader
can miss. It advises the second reader and decides nothing.

The liaison also said what must stay true. A rewording ends what bore the old
words out, so that a record shows from which casting its present words date.
An insight that did not hold stays as its one reporting sentence. And every
insight carried over is read by the second reader beside its private source
before it is published.

The rest follows from the Mayor's decisions or was named by the same reading: an `id` that
stands twice on a page is refused by the render, for every page, where
`site check` would have had to foresee each page's anchors; and a library
citation needs no wiring, since the site no longer collects who cites a text,
and the render refuses a broken link to one.

### By the liaison, as the approver, on 2026-12-27

1. **An insight's texts are plain prose, with emphasis and links and nothing
   else,** in the one form [section 2.2](#the-form-of-its-texts) gives. The
   reason: the evidence is at most 120 words of our own prose, so the page and
   its twin need to agree only on the forms such prose uses. The loss accepted
   with it: evidence set out casting by casting takes a sentence or a short
   paragraph for each, and never a list. A real insight that cannot be told
   plainly without a list is the reason to open this again.
2. **A new insight may change the addresses of the search index's two files
   where `llms.txt` and the search page name them,** and nothing else in
   either. The files are named by their bytes
   ([ADR 0021](../../adr/0021-a-page-names-its-assets-by-their-bytes-and-publishing-keeps-earlier-sets.md)),
   and the index holds each page's text. The reason: the lists of pages are
   held still so that no insight enters one, which this keeps, and an insight
   left out of search would hide from a reader what this change is made to
   show.

## 2. Design

### 2.1 An insight is not a claim, and not a lens

| | A claim | An insight |
| --- | --- | --- |
| Evidence | names no other destination | names the castings it rests on, and often several stations |
| Lifecycle | has no identifier | is addressed by an id, and its standing changes as castings test it |
| Placement | at most 280 characters, composed into cards and descriptions | a statement and a short body, shown in a page's body |

A lens is a shelf that asserts nothing, and an insight asserts. So an insight
is a record of a third kind, and nothing changes in what a claim or a lens
means.

### 2.2 The record

One insight is one file, `site/insights/<id>.toml`. The id is lower-case words
joined by hyphens, with no digit, since a number of the Map can move. It is
the insight's anchor on its page and in the page's Markdown twin.

This example is made up, as every example here is:

```toml
about = ["alder", "birch"]
raised = "brine"
on = 2027-01-10
statement = "The faces of Alder and Birch keep one horizon line between them."
text = """
Ember sets its horizon a third of the way up the dial, and Brine sets it at
the same height. Neither working's account names the other.
"""
rests = ["ember", "brine"]
test = "A third face at either station that sets its horizon elsewhere would go against it."
borne_out = [{ by = "lantern", how = "making" }]
```

| Key | What it holds |
| --- | --- |
| `about` | The stations it is about, each by its key (section 2.3) |
| `raised` | The casting at whose formulation it was raised |
| `on` | The day it entered the site, which orders the insights of a home |
| `statement` | The conclusion, as one plain sentence of at most 160 characters |
| `text` | The evidence: one or more paragraphs of prose, at most 120 words in all |
| `rests` | The castings the present words rest on |
| `test` | What a later casting would have to show to go against it: one paragraph of at most 40 words |
| `reworded_after` | Optional: the casting its words were last changed after |
| `borne_out` | Optional: each casting that has borne the present words out, with `how`, its `making` or its `wear` |
| `not_held` | Only where it did not hold (below) |

A casting is named by its face's directory under `faces/`.

A **rewording** puts new words in place of the old, names the casting in
`reworded_after`, and takes `borne_out` out: what bore the old words out has
not borne out the new. So the present words date from the casting in
`reworded_after`, or from `raised` where there is none.

An insight that **did not hold** keeps `about`, `raised`, and `on`. Everything
else leaves, and one table takes its place:

```toml
[not_held]
text = "A shared horizon line between Alder and Birch was proposed; Lantern sets its horizon elsewhere."
against = { by = "lantern", how = "making" }
```

`text` is one paragraph of at most 60 words that says what was proposed and
what went against it. `against` is optional, since a correction of an entry
can also take away what an insight rested on.

Its keys name stations and castings, and hold no path and no number, so none of
them changes when a station or an entry moves to another address (ADR 0034). A
text may link to a page by its path, and such a link is mended when the page
moves, as any link of the site is. A record is a file of its own, and not a
table under a station, since an insight about several stations has no one
station to stand under.

#### The form of its texts

`text`, `test`, and the `text` of a `not_held` are prose in paragraphs, with
emphasis and with links written as `[words](address)`. The evidence may have
several paragraphs, and each of the other two has one.

- **The address** is a page of the site or an outside source, and either may
  have a fragment. A page of the site is given by its path from the root, which
  ends in `/` before any fragment, as `/method/` or `/glossary/#a-term`. An
  outside source is given by its whole `https` address.
- **The words** of a link may hold emphasis and may break over a line.

Everything else is refused: a heading, a list, a quotation, code, HTML, and a
link in any other form, such as one by a reference, a bare address in angle
brackets, or a path that does not start at the root.

### 2.3 A station's key

The key is the station's `anchor`, or else its name as an anchor, which is the
value its `slug` will hold when the Map moves. It is looked up across every
domain, and one that two stations answer to is refused. One function reads the
stations, their passes, and their pages from the Map's files, so that the Map
can move under it.

### 2.4 The home is derived

Each insight is shown in full in one place, the smallest unit of the Map that
holds every station in `about`:

| `about` holds | Home | Where on the page |
| --- | --- | --- |
| one station | the station's page | after Workings, before the path |
| stations of one pass | the pass's section on its domain's page | after the pass's stations |
| stations of one domain, in no one pass | the domain's page | directly before the passes and their index |
| stations of several domains | the Wheel's page, `/wheel/` | last, after the map and the faces apart |

A pass is a named `group` of the Map, the apex among them. A station under no
named group has no pass, and the next unit above it is its domain. An insight
about a wider unit names that unit's stations in `about`. A station has a page
only where it has an account and a number, and an insight whose home is a
station with no page is refused.

**Told once, pointed to elsewhere.** Where an insight's home is not a
station's page, each station in `about` that has a page shows one line for it:
the statement, as a link to the insight at its home, and its standing in one
word. One that did not hold gets no such line.

**When the Map moves,** a home moves with its stations, and links inside the
site with it. A link from outside to the old page's fragment lands on that
page without its fragment, which the design accepts.

An insight about one working alone has no record. The working's entry holds
it.

### 2.5 What the reader sees

The section's heading is **Insights**, and a page with none shows no section.
Where an insight stands there or is pointed to, one fixed line follows the
heading, the same on every page: "The statements below are the Wheel's own,
drawn at the making of the workings named. Each gives what it rests on and
what would test it."

Each insight that stands is set in full, and nothing is folded (ADR 0016):

1. its statement, as a heading under its anchor;
2. its text;
3. **Rests on**, each casting a link to its entry;
4. its standing, one line the tool writes;
5. **What would test it**, the record's `test`.

The standing is worked out and typed nowhere. `not_held` makes an insight one
that did not hold. Otherwise `borne_out` makes it held, and without it the
insight is untested. The lines, for the example at each stage:

- **Untested.** Raised at the making of Brine. No later casting is recorded as
  testing it.
- **Held.** Raised at the making of Brine. Borne out by Lantern.
- After a rewording: Raised at the making of Brine and reworded after Lantern.

A casting that bore it out in its wear is told as "in the wear of Lantern",
the name a link to the Field notes of its entry. The untested line speaks of
what is recorded, since the site cannot know that nothing made since bears on
the insight. No count of confirmations is turned into a grade: the reader sees
which castings bore it out, by name.

An insight that did not hold is asserted nowhere. Its sentence stands after
the insights that hold their place, under **Raised and not held**, with the
casting it was raised at and, where a wear went against it, a link to those
Field notes. That is a true line about the Wheel's course (ADR 0014), and it
saves the next formulation from raising the same thing unaware.

Within a home the order is by `on`, and then by id. No line ranks one face of
a station above another, or roots one in another (ADR 0013).

### 2.6 What holds a record to its rules

**`site check` refuses:**

- a key it does not know, a missing one, or one that does not belong to the
  record's standing;
- a text over its length, or not of [the form](#the-form-of-its-texts) section
  2.2 gives, with a message that names what stands there and what may;
- a station or a home that section 2.3 or 2.4 refuses;
- a face that owns no published entry. A face's entry is published in the
  change that lists it, so no name reaches the site before its entry;
- a casting named as bearing the insight out that is in `rests`, that raised
  it, that it was reworded after, that is named twice, or that was cast at the
  same station before the casting that raised it or the one it was reworded
  after. The order of castings at one station is the one the Map's `faces`
  gives. The order of two at different stations is the second reader's;
- a `wear` of a face whose entry has no Field notes.

**The render refuses**, for every page of the site, an `id` that two elements
of the page have, beside the broken links and fragments it refuses today.

**The voice** reads the statement, the text, the test, a `not_held`'s text,
and the tool's own two fixed lines, in both `site check` and `site publish`.
**The glossary** links a term in an insight as it does in any text of the
page, and counts it.

**A second reader holds the rest** (section 2.7):

- **The evidence can be checked.** Each thing a record says of a casting can
  be found in that casting's published entry, in the entry's terms and no
  further. An insight waits where a casting it rests on is not published.
- **The conclusion is the Wheel's own.** It may go beyond any one entry, and
  its standing and its test are the guard against claiming too much. The text
  adds no sentence of general caution. What says something particular about
  the evidence stays.
- **No one's wording crosses.** No sentence is a quotation or a close
  rewording of one in a private file, and no voice is named.
- **Structure, not effect.** An insight speaks of how faces, stations, and
  passes stand to each other in what was made. It claims no cause, no effect
  on a wearer, and no benefit. It never restates what a wear showed.
- **No number of the Map** in a text, since those move.
- **Nothing of an entry's Morphology or Cognitive instructions** (ADR 0031).
- **The voice reference holds**, with a tradition's claim attributed to its
  place in the source and a crossing of traditions declared.

### 2.7 The insights pass

The routine is a new page, `docs/insights.md`. A hand runs it for one casting,
under a charge of its own to read the private insight files on this host. It
is not the hand that carries the entry, which reads only a working's `entry/`.

**When.** The notice that an entry is live names the pass as due, and the city
opens it as any piece of work. A correction of a published entry, or a pass of
one against the voice, reads again each record that names its face, and
rewords or sets it aside in the same change. A move of the Map runs
`site check` and has the records whose home moved read again.

**What it reads.** The captures of every working at the casting's station; in
`research/`, each raw insight with no ledger line; any capture whose ledger
has a line that waits; every record that stands; and the published entries.
Nothing else of a working's folder.

**The steps.**

1. *List* every raw insight of the captures read that has no ledger line, and
   those that wait.
2. *Sort* each: a reader's; one that waits, for a casting to be published or
   for room at its home; one for the craft, which goes to the liaison as a
   note; one its entry holds; one that stays private. For each record that
   stands, ask whether the new casting bears it out, calls for new words, or
   goes against it.
3. *Write* each reader's insight fresh, its evidence from the published
   entries. The raw insight says where to look. One that cannot be told plainly
   in the form of section 2.2 waits, and the liaison is told, since that is the
   reason to open the form again.
4. *Check* with `site check`, the glossary pass, and a render that no other
   device is served. Then `site crossing` lists each run of eight or more
   words that a record shares with a private file.
5. *Second reader.* A model of another family reads the records beside the
   private files and the entries, on this host, against section 2.6, and
   against any claim attached to the same destinations. The list shows it
   where to look first, and decides nothing: a run that a published entry also
   holds is no fault, and a close rewording shares no run. It also reads that a
   reworded record names no casting that bore out the old words. Its run
   changes no file.
6. *Approve, patch, and publish.* The liaison approves the text, and the
   operator sees the result live and corrects it.
7. *Write the ledger*, once the patch has merged. Beside each capture read,
   `formulation-insights.carried` has one line for each raw insight, by its
   place in the file counted from the top: `shown` with the record's id,
   `waits`, `craft`, `entry`, or `private`. New captures are added after the
   old, so a place never changes. A line written after the merge never tells
   of work that did not land. An insight left with no line is sorted again, by
   a pass that reads the records and finds it there.
8. *Report* to the liaison what was shown, what changed standing, what waits,
   and what went to the craft.

**Who says an insight held.** A `making` needs a casting formulated after the
present words, which the private record shows, whose published entry shows what
the `test` asks about, and which could have gone against the statement and did
not. A `wear` is recorded only at the operator's word, since what was observed
is the operator's (ADR 0036). `not_held` needs the same evidence, or the
finding of a correction's re-reading.

**How many.** A page stays clear first by the sorting, which leaves most raw
insights off the site. As guidance, a station's page holds six insights that
stand, each wider home four, and each home three that did not hold. A new one
beyond that joins another that says the same thing, or waits, and the liaison
is told that the home is full. Nothing leaves because it is old, except the
oldest line not held where a fourth comes, and an untested insight never makes
room for a held one.

### 2.8 Beside a claim

No key links an insight and a claim. So that no sentence is told twice, the
second reader of a pass compares each record with the claims at the same
destinations, and the claims' rules in `docs/site.md` say where that
comparison is made.

### 2.9 The specimen and the carry-over

The specimen is one station's page, written out from the real insights. Its
wording is approved. It is written from private files, so it stays on this
host. Its records go in first, as the routine's trial, and then those of the
other stations.

## 3. Tests

- **The standing:** untested, held, and did not hold.
- **The home:** a made-up Wheel with two domains, a named pass, an apex, a
  station under no named group, and a station with no page; each home, and each
  refusal of sections 2.3 and 2.4.
- **Each refusal of section 2.6**, one failing record each, in a table, and
  each form of Markdown that section 2.2 shuts out among them.
- **The page:** each kind of home in HTML and in the twin, with each insight
  under its id, a glossary term linked and counted, and a broken library link
  refused.
- **What does not move:** with records present that use no glossary term, every
  page that shows no insight stays byte for byte, and so do the sitemap, the
  feed, and Statistics.
  `llms.txt` and the search page are the same byte for byte once the addresses
  of the search index's two files are set aside in them
  ([section 1](#by-the-liaison-as-the-approver-on-2026-12-27)).
- **The list of shared words:** a run of eight words is listed through a change
  of case, markup, and punctuation, and one of seven is not.

No test holds the words of a real insight.

## 4. The records

**A new ADR:**

> **An insight of the Wheel's workings is a record of its own, shown where its
> stations stand.**
>
> *Context.* Formulating a working shows things that no one working holds: how
> its face stands to the station's other faces, to the other stations of its
> pass, and to the Wheel. They are kept raw and private at a circle's closing.
>
> *Decision.* The operator decided on 2026-12-23 (15:18Z) that a reader meets
> an insight on the page of the station or pass it belongs to, over a page for
> each insight and over no showing at all, taking longer pages as the cost. An
> insight is a file under `site/insights/`, apart from a claim and a lens. It
> names the stations it is about and the published castings it rests on. Its
> home is derived: the smallest unit of the Map that holds every station it is
> about. Its standing, untested, held, or did not hold, is derived from the
> castings the record names. The record holds the present state, and Git holds
> its history. One that did not hold is no longer asserted, and stays as a
> sentence that reports the result. What the text says of a casting can be
> checked in that casting's entry, and what it concludes is the Wheel's own,
> marked by its standing and its test. A second reader reads it beside the
> private sources before it is published.
>
> *Consequences.* A station's page carries statements about the station as a
> whole. A record survives a move of the Map, since its keys hold no path and no
> number, and an outside link to its old place lands on that page without its
> fragment. The site gains a routine that follows each published entry and
> each correction of one.

**An amendment to that ADR**, dated 2026-12-27, gives the form of an insight's
texts with its reason, as section 1 decides it.

**An amendment to ADR 0013**, dated 2026-12-23 and set beside that of
2026-12-05, which is kept whole. By the operator's decision of 15:18Z, an
insight of a station's workings stands on the station's page. This is one
exception. Each face keeps its own entry, the Field notes stand in the entry
of the face worn, and nothing is put back into an earlier entry. The reason
given in 2026-12-05 stays as a rule of the insights: none ranks one face of a
station above another, or makes one the root of the rest.

**The documents.** `docs/site.md` gains a section on the record, the form of its
texts, its home, its standing, and its checks. Its sentence that no source says
how one face of a station stands to another becomes: no source ranks one face of
a station above another, or roots one in another, and an insight may say what
each face holds beside its siblings. `docs/insights.md` is new. `docs/new-entry.md` names the
pass in its live notice and in its two routines of correction.

## 5. The parts, in order

All are in escapewheel.org.

1. **The record and its checks**, with the ADR. With no record in the tree,
   the site is unchanged.
2. **The page.** Waits on part 1.
3. **The reference and the routine**, with the list of shared words. Waits on
   part 2, whose behavior it describes.
4. **The capture's form.** The closing skill asks each raw insight for what it
   is about, what it rests on, what would test it, and whether the formulation
   bore out, sharpened, or went against an insight already shown. Waits on
   nothing. The routine reads older, thinner captures as they are, and takes a
   missing field as not recorded.
5. **The carry-over**, in one or two patches, the specimen's records first.
   Waits on part 3.

## 6. Completion

- A reader on the live page of the specimen's station meets its insights, each
  with what it rests on, its standing, and what would test it.
- Every raw insight kept so far has a ledger line.
- `docs/insights.md` is the routine, and the entry routine names it.

The first pass that follows a newly published casting confirms the change and
does not gate it.

## 7. For the operator

The liaison answered these on 2026-12-23 as the design recommended. The
operator may correct any of them, and only the part named changes.

1. **Where a pass's insights are met.** In the pass's section on its domain's
   page. The other choice, a page for each pass, gives room to grow at the
   cost of a new family of pages.
2. **Who says an insight held or did not.** A hand by the rule of section 2.7,
   checked by a second reader, and the operator's word for a wear. The cost: a
   making can reach the site before the operator has seen it. The other
   choice, the operator's word for each, makes every pass wait on their time.
3. **Who reads the text before it is published.** The operator approved the
   specimen, which sets the form. After it, the second reader and the liaison.
   The other choice is the operator's approval of every insight's wording.
4. **Whether a voice that took part is named.** No, since the page would then
   say who said a thing, which the rule of fresh text is there to avoid.
5. **How an insight that did not hold stays.** As one reporting sentence, up
   to about three to a home. The other choice is that it leaves the page,
   where a reader cannot see that it was tried.
6. **How far the trial goes.** Every insight kept so far is sorted and the
   reader's ones shown. The other choice is the specimen's station alone, and
   the rest as their next castings come.

## Non-goals

- A page for one insight, or a page listing all insights.
- A page for a pass.
- Insights in the feed, on the Statistics page, on a card, or in a
  description.
- A line on an entry's page listing the insights that rest on it.
- Any change to a station's account, to the essays, or to the home page.
- Automating the start of a pass.
- A typed link between an insight and a claim.

## 8. Constraints

- Nothing of a private file's text enters a commit of this repository, a bead,
  a shared machine, or a mail other than to the liaison and the Mayor.
- No face's name reaches a public source before its entry is published.
- The entry routine still reads only a working's `entry/`.
- No new store, service, or standing session.
- A patch that changes `craft/` is merged outside the circle's hours.

## Library

The need: how a public record should carry a statement's standing as evidence
arrives, how a derived text is kept apart from its private source, and how a
long reference page stays clear without folding. The record holds the passages
read: `pentaxis93-library:
citations/escapewheel.org/2026-12-23-formulation-insights-shown-design.md`.

- A reader is given a few plain standings, each defined by its evidence
  (library record, 1, 2, 3, and 11). Section 2.5 follows this.
- A statement of state is corrected by stating it again, where a chain of
  compensating events is prone to error (library record, 7). A record's whole
  state now follows this. The passages that favor a history of events inside
  the record (4 and 7) are departed from: Git keeps that history here, and no
  page shows it.
- The source is kept unaltered, and the derived text is distilled once and
  then maintained by hand (library record, 1, 2, 4, and 5). Section 2.7.
- A derived text is checked claim by claim against what it was given (library
  record, 10). The second reader does so.
- A heading tells the gist, and only what will be maintained is written
  (library record, 8 and 9). The statement is the heading.
- The passages on a refuted item favor a history on a page of its own (library
  record, 1 and 2). The operator chose against a page for each insight, so a
  line not held stays on its home.

The library held nothing adequate on grading evidence, on retracting a
published finding, or on how long a page may run, so the numbers of section
2.7 are the design's own. The record lists one correction to the catalogue.

## The reviews

- **2026-12-23, gpt-6.2-sol**, of the first form: approvable after revision.
  All fourteen findings were taken. Those that still shape the design: the
  page's readers that must not move (section 3), the order of castings read
  from the Map and never from a publication day, an insight that did not hold
  no longer asserted, corrections and moves of the Map as triggers, and
  evidence held to the published entries.
- **2026-12-23, the liaison**, of the revision: approved, with the mend that
  an insight may conclude.
- **2026-12-24, gemini-4-neon-high**, of this design and its plan at
  `80e076b1`, on one question: whether each piece deserves to exist, and at
  its size. Its cuts are those of section 1, by the Mayor's decisions and the
  liaison's answer.
