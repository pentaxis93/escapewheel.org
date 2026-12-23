# What a formulation finds out reaches the reader: design

Date: 2026-12-23
Slug: formulation-insights-shown
Home: escapewheel.org

Status: derived alone, on the pinch route, with no one in the chair, from the
liaison's brief of 2026-12-23 (15:22Z), on Fable 5.2 (`claude-fable-5-2`).
Reviewed once on 2026-12-23 by gpt-6.2-sol, as its run's record shows, and
revised to that review's triage by the designer. The liaison read that
revision on 2026-12-23, asked for one mend before approval, and answered the
operator's six questions as the approver; the revision at `71d1a9cb` made the
mend. Approved by the liaison on 2026-12-23 at `71d1a9cb`. That is the
commit as the liaison read it; the branch was then carried onto a newer
`main` with its content unchanged, which gave its commits new ids. The
operator read the specimen on 2026-12-23 and approved its wording with one
cut, which this revision carries into sections 3.2 and 3.6 at the liaison's
word, the approval standing. The gate on publication is met for the
specimen's insights.

Sources: escapewheel.org at `4743db22`, read whole where the brief names a
file; the raw insights and research notes of `sigil-workings` at `d64814cb`,
read whole and private; the live page of one station, read on 2026-12-23. A
claim about a repository that these sources do not establish is marked
`[unverified]` beside it and gathered in section 13.

## 1. Intent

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

## 2. Decided and proposed

### Decided by the operator before this session

1. **2026-12-23, 15:18Z. A reader meets an insight on the page of the station
   or pass it belongs to.** The other choices put were a page of its own for
   each insight, linked from everything it touches, and no showing at all,
   with insights feeding only entries, claims, and essays. As the choice was
   put: the page grows as its workings teach more, and each insight says
   whether it is still a guess or has held up in wear. The cost taken with it
   is longer pages that need care to stay clear.
2. **2026-12-17, 12:05Z. A circle's closing keeps a formulation's raw
   insights beside the working, with the voices that took part.** The brief
   gives the decision in those terms. The craft's closing skill applies it to
   a formulation that reached its lock, and gives the operator's reason: each
   station keeps what its formulations find while the thread is still
   available. How the insights are distilled and where they land was left to
   a design after metadata-emergence, since the landings depend on its
   schema. The cadence named then: a station, after its harmonics are made.
   By the liaison's decision of 2026-12-20, a formulation that closed with no
   lock keeps its insights under `research/` instead.
3. **2026-12-05, 17:10Z
   ([ADR 0013](../../adr/0013-a-face-of-the-wheel-is-a-sibling-at-its-station-or-has-no-station-yet.md)).**
   Each face keeps its own entry, and the Field notes are the station's in
   meaning and not in where they are kept: an observation made while wearing
   any face of a station is an observation of the station, and stands in the
   entry of the face worn. Nothing is put back into an earlier casting's
   entry, and no page gathers a station's analysis. The operator took the
   liaison's advice, whose reasons were that siblings share an archetype and
   little else on their pages, and that one page for a station would tend to
   make the first casting the root. Decision 1 now sets insights on the
   station's page; section 5 drafts the narrow exception that records it.
4. **2026-12-02, 16:34Z
   ([ADR 0014](../../adr/0014-the-site-keeps-nothing-that-is-no-longer-true.md)).**
   The site keeps no note or line that is no longer true, even one that was
   true when it was written. The operator's reason: it confuses, and it
   serves no purpose to propagate something that was never correct.
5. **2026-12-16
   ([ADR 0036](../../adr/0036-published-entries-are-revised-under-change-warrant.md)).**
   The operator replaced ADR 0014's per-entry gate and its freeze on
   observations with editing under a change's warrant and one guard. An
   approved change carries its warrant to revise published sections, and a
   second reader compares each revision with the prior text and the voice. A
   first-person observation of a wear changes only to match the raw record or
   at the operator's word. The reason given: the gate held up routine
   alignment and could leave published claims stale when the Map moved.
6. **The settled designs this one builds beside**, each approved and none
   built at the commit read: metadata-emergence
   ([ADR 0033](../../adr/0033-a-destination-s-metadata-is-claims-indexed-by-the-wheel-s-own-lenses.md))
   and wheel-architecture (ADRs 0034, 0035, and 0036).

### Decided by the operator in this session

None. The design was derived with no one in the chair.

### Observed by the operator, and what the design found

The brief gives three observations of the operator's as things to test.

- *An insight is a kind of thing of its own: it is about something, rests on
  castings, and changes as later castings bear it out or refute it.* The
  design finds it so, for the reasons of section 3.1.
- *An insight comes before a claim.* It holds in the design as an order of
  work and not as a typed link (section 3.9).
- *Distilling scattered sources into one clean text is a discipline.* The
  routine of section 3.7 gives that discipline its steps: take every source
  whole, separate what is a reader's from what is not, and write the reader's
  text fresh.

### Proposed by this design

1. An insight is a record of its own, one file under `site/insights/`, apart
   from a claim and from a lens.
2. A record names the stations it is about and the published castings it
   rests on. Its home on the site is derived from them, never typed, so it
   holds on today's map and on wheel-architecture's.
3. Its standing is one of three, **untested**, **held**, and **did not
   hold**, derived by the tool from the events in the record. No hand types a
   status.
4. An insight that did not hold leaves as an assertion and stays as one
   sentence that reports the result.
5. Each home has one bound that `site check` holds. A full home takes no new
   insight until two are joined or the bound is moved.
6. The reader's text is written fresh by a hand, after publication. What it
   says of a casting can be checked in that casting's published entry; what
   it concludes across castings is the Wheel's own and is marked by its
   standing and its test. A second reader of another model family reads it
   beside the private files before it is published.
7. The insights already kept are carried over first, as the change's trial
   and its proof on the live site.

## 3. Design

### 3.1 An insight is not a claim, and not a lens

metadata-emergence already lets the Wheel assert something of its own: a
claim whose stance is `extends`. An insight is not kept apart for whose
statement it is. It is kept apart for three things a claim cannot carry.

| | A claim | An insight |
| --- | --- | --- |
| Evidence | names no other destination | names the castings it rests on, and often several stations |
| Lifecycle | has no history and no identifier | is addressed by an id, and gains events as castings test it |
| Placement | at most 280 characters, composed into cards, descriptions, and `llms.txt` | a statement and a short body, shown in a page's body |

A lens is a shelf that asserts nothing, and an insight asserts. So the record
is a third thing. It carries no stance and no lens. This design changes
nothing in what a claim or a lens means.

### 3.2 The record

One insight is one file, `site/insights/<id>.toml`. The id is the file's stem:
lower-case words joined by hyphens, with no number of a station, a pass, or a
working in it, since those can move (ADRs 0034 and 0036). It is the insight's
anchor on its home page, in the page and in its Markdown twin.

The example below is made up, as every example in this document is. Its
stations and faces do not exist.

```toml
about = ["alder", "birch"]
statement = "The faces of Alder and Birch keep one horizon line between them."
text = """
Ember sets its horizon a third of the way up the dial, and Brine sets it at
the same height. Neither working's account names the other.
"""
rests = ["ember", "brine"]
test = "A third face at either station that sets its horizon elsewhere would go against it."

[[event]]
kind = "raised"
at = "brine"
on = 2027-01-10

[[event]]
kind = "bore-out"
by = "lantern"
how = "making"
on = 2027-02-02
```

The keys:

- `about`: one or more subjects, each by its key (section 3.3). Today every
  subject is a station. Required.
- `scope`: optional, one of `pass`, `domain`, or `wheel`. It widens the home
  beyond what `about` gives, and never narrows it. It serves an insight that
  speaks of a whole pass while its evidence so far stands at one station.
- `statement`: one sentence, at most 160 characters, in plain text: the
  conclusion. It is the insight's heading on the page while the insight
  stands.
- `text`: Markdown, at most 120 words: the evidence, casting by casting, with
  anything particular the evidence itself shows that qualifies the
  conclusion.
- `rests`: the castings the current wording rests on, each by its face's
  directory under `faces/`.
- `test`: one sentence, at most 40 words: the site's own proposal of what a
  later casting would have to show to go against the insight.
- `[[event]]`: the insight's history. The order of the events in the file is
  the order of the history. Each has a `kind`, and `on`, the day the event
  entered the site. `on` informs a reader of the source and orders nothing:
  a record carried over from older files may gain several events on one day,
  and the site reads no order from a face's published day.

The four kinds of event:

| `kind` | Keys | Meaning |
| --- | --- | --- |
| `raised` | `at` | The casting at whose formulation the insight was raised. Exactly one, first. |
| `bore-out` | `by`, `how` | A casting formulated after the current wording bore it out, in its `making` or in its `wear`. |
| `reworded` | `after` | The statement or text was changed after the casting named. The same change replaces the words, and the old words leave. |
| `set-aside` | `text`; `by` and `how` together, or neither | The insight did not hold. `text`, at most 60 words, is a sentence that stands alone and reports the result. Last, and final. |

A record names a face only by its directory and a station only by its key. It
holds no path and no number, so nothing in it changes when wheel-architecture
moves stations to `/wheel/stations/<slug>/` and entries to `/entries/<face>/`.
Links are made by the tool from the record's names at render.

One file for each insight, and not a table under a station in
`site/wheel/*.toml`, for two reasons. An insight about several stations has no
one station to stand under. And both designs in flight rewrite the Wheel's
files; a directory of its own keeps this change clear of both.

### 3.3 A station's key, on both maps

On wheel-architecture's map a station has one globally unique `slug`, which
defaults to `source::anchor(name)`. Today a station has `Station::anchor()`,
its own `anchor` or else `source::anchor(name)`. `site check` holds those
anchors unique on one domain's page, not across the Wheel. Every station is
written out in the Hub today, and one name there is borne by two stations, the
later with an anchor of its own.

The record uses the value the slug will hold. One function in the site tool
resolves a key to a station. Today it matches `Station::anchor()` across every
domain, and `site check` refuses a key that two stations answer to. When
wheel-architecture lands, that function reads `slug`.

**Kinds to come.** The Wheel's kinds of thing will grow, and an insight may
one day be about something that is neither a station nor a pass: the castings
of one harmonic across a pass, say. Today `scope` carries such an insight to
its pass, and that serves. A later kind needs no new form of record. A bare
key in `about` is a station, and a later kind stands beside it as
`<kind>:<key>`. The resolver gains one case for the kind, which answers the
one question the rest of the design asks of a subject: which stations it
spans. The home rule, the lines on a station's page, the checks, and the
events then work unchanged. Whatever kinds of station the map comes to hold
are stations here, and stand in `about` as any other.

### 3.4 The home is derived

Each insight is shown in full in one place, the smallest unit of the Map that
holds every station in `about`:

| `about` holds | Home | Where on the page |
| --- | --- | --- |
| one station | the station's page | after Workings, before the path |
| stations of one pass | the pass's section on its domain's page | after the pass's stations |
| stations of several passes of one domain | the domain's page | after its telling, before its passes |
| stations of several domains | the Wheel's page, `/wheel/` | after the map `[unverified]` |

`scope` moves the home outward to the pass, the domain, or the Wheel.

**What a pass is.** Today it is a run of `[[set]]` tables under one `group`
name, the apex among them, as `Part::groups()` gathers them. A station under
no named group has no pass, and the next unit above it is its domain. On
wheel-architecture's map a pass is a `[[pass]]`, the apex's among them, and
`Part::groups()` is gone; the home rule then reads the pass from the new
structure. The rule is one function with the map behind it, so each map gives
it its own passes.

**A home needs a page.** A station has a page only where it has both an
account and a number in the sequence: `destination::station_path` gives a
path to no other. `site check` refuses an insight whose home is a station
with no page. A domain's page and the Wheel's page always exist.

**Told once, pointed to elsewhere.** Where an insight's home is not a
station's page, each station in `about` that has a page shows one line for it:
the statement, as a link to the insight at its home, and its standing in one
word. A station in `about` with no page shows nothing.

**When the map moves.** The home is computed, so an insight follows its
stations. Two stations of one pass today may stand in two passes on the new
map; the insight's home then becomes the domain's page, and its anchor moves
with it. Links inside the site are made by the tool and move too. A link from
outside to the old page's fragment lands on that page without its fragment;
the design accepts that, since an insight has no address of its own by the
operator's decision. The change that moves the map runs `site check`, which
recomputes every home and every bound. A home that the move has put over its
bound fails the check, and that change's own hand settles it by section 3.8
and has its second reader read the insights it touched. Section 15 carries
this to wheel-architecture's plan.

An insight about one working alone has no record. The working's entry already
holds it, in its own sections.

### 3.5 What the reader sees

The section's heading is **Insights**. Under it stands one fixed line of the
site's copy, the same on every page, which says what follows: statements that
are the Wheel's own, drawn at the making of the workings named, each with what
it rests on and what would test it. Its wording is approved with the specimen
(section 3.10). A page with no insight shows no section.

Each insight that stands is set in full, and nothing is folded
([ADR 0016](../../adr/0016-an-entry-proceeds-from-what-can-be-checked-to-what-was-observed-and-nothing-on-the-site-is-folded.md)):

1. its statement, as a heading under its anchor;
2. its text;
3. **Rests on**, the castings in `rests`, each a link to its entry;
4. its standing, one line the tool writes from the events;
5. **What would test it**, the record's `test`.

The standing lines are the tool's, so every page says the same thing the same
way. With the made-up record above, at each stage:

- **Untested.** Raised at the making of Brine. No later casting is recorded
  as testing it.
- **Held.** Raised at the making of Brine. Borne out by Lantern.
- After a rewording: Raised at the making of Brine and reworded after
  Lantern.

A `bore-out` in the wear links the face's name to the Field notes of its
entry, as "Borne out in the wear of Lantern."

The standing is derived, by one rule:

- a `set-aside` event makes it **did not hold**;
- otherwise a `bore-out` event that follows the last `raised` or `reworded`
  event makes it **held**;
- otherwise it is **untested**.

Only the events that follow the last rewording are counted and shown as
bearing the insight out. The words a casting bore out before a rewording are
no longer the words on the page.

The untested line speaks of what is recorded, not of what exists. The site
cannot know that nothing made since bears on an insight; it knows that no test
has been recorded.

The standing words follow the voice: "the untested is called untested, and a
nil result is recorded as one" (clause 7), and degree is plain (clause 12). No
count of confirmations is turned into a grade. The reader sees which castings
bore an insight out, by name, and judges from that.

**An insight that did not hold** is no longer asserted anywhere. Its
`statement`, `text`, `rests`, and `test` leave the record in the change that
sets it aside. What stays is the `set-aside` event's sentence, shown after the
standing insights under a small heading, **Raised and not held**, with the
casting it was raised at. The sentence reports: it says what was proposed and
what went against it, as in "A shared horizon line between Alder and Birch
was proposed at the making of Brine; Lantern sets its horizon elsewhere."
That is a true line about the Wheel's own course, which is what ADR 0014 asks
of a page, and it follows the voice's clause 7. It also saves the next
formulation from raising the same thing unaware.

Order within a home: the insights that stand, in the order they entered the
site, then the lines not held. That order is the record's and no rank of
faces: no line of the section says one face of a station stands above
another, or that a later one answers an earlier (ADR 0013).

### 3.6 What a record may say, and what the build must wire

These hold for `statement`, `text`, `test`, and a `set-aside` event's `text`.

**Held by `site check`:**

- Every face named in `rests`, `at`, `by`, or `after` is published: it is
  listed in a station's `faces` or in `site/wheel/apart.toml`. A face joins
  either only in the change that publishes its entry, so no face's name
  reaches the site before its entry. A published face with no station may be
  evidence; it cannot be in `about`, which names stations.
- A `bore-out` names a face that is neither in `rests` nor the face of the
  `raised` event, and no face bears one wording out twice. Where the face
  stands at the same station as the raising face, it stands after it in the
  station's `faces`, the one record of casting order the site has.
- An event with `how = "wear"` names a face whose entry has Field notes.
- No text holds `№`, a pass's numeral, or a working's `#` number.
- The lengths of section 3.2, the shape and order of the events, and the
  bound of section 3.8.
- `test` is present while the insight stands. After a `set-aside`,
  `statement`, `text`, `rests`, and `test` are absent.
- The id collides with no other anchor of its home page.

**What the build wires, beyond the record's own reader.** The review found
these readers in the live tree; the plan takes the list as a floor.

- `check::texts()` feeds the voice's check in both `site check` and `site
  publish`. The four texts join it.
- The texts are Markdown that can cite the library and use glossary terms.
  They pass through the same rendering, the same collection of library
  citations, and the same first-use and backlink state of the glossary as
  every other body text, so a term linked in an insight is counted as an
  entry's is. The glossary pass's searches for a term's forms take in
  `site/insights/`.
- The Markdown twin of each page carries the section with explicit anchors.
  The check of the built output verifies a fragment in HTML and only a path
  for a twin's link, so the anchors of both forms are tested as rendered.
- Search indexes the rendered HTML, so it takes in the section with its page.
  `llms.txt` lists links and descriptions, so an insight reaches a reader of
  it through the twins and not through the file itself.
- The body of a page changes and its route does not, so the sitemap's
  addresses, the rows of Statistics, the navigation, and the Atom feed, which
  carries entries, are unchanged. The tests of section 4 hold that.
- A domain's twin is also what the craft reads to orient a formulation. An
  insight at a pass or a domain therefore reaches the next circle. That is
  wanted, and the plan confirms the craft's reading still fits the page.

**Held by reading**, in section 3.7's second reader:

- **The evidence can be checked.** Each thing a record says of a casting
  can be found in that casting's published entry, and the `text` says it in
  the entry's terms and no further.
- **The conclusion is the Wheel's own.** An insight is what no single entry
  says, so what it concludes across castings may go beyond any of them. It
  reads as a conclusion, and its standing and its test stand beside it: they,
  and not the removal of the conclusion, are the guard against claiming too
  much. The `text` adds no sentence of general caution, such as that a
  second explanation is possible: the standing and the test carry that work.
  What says something particular about the evidence stays, as that an earlier
  entry already names what a later one centers. An insight waits only where a
  casting it rests on is not published.
- **No one's wording crosses.** The private files hold the words of the
  operator and of the models. No sentence of a record is a quotation or a
  close rewording of a sentence in them. No voice is named: an insight is the
  Wheel's own, and the page says so once.
- **Topology, not effect.** An insight speaks of the Wheel's structure: how
  faces, stations, and passes stand to each other in what was made. It claims
  no cause, no effect on a wearer, and no benefit (clauses 4 and 10).
- **A field note stays in its frame.** An insight never restates what a wear
  showed. A wear that bears on it is a link to the entry's Field notes, made
  by a `wear` event (clause 11).
- **Nothing of the Morphology or the Cognitive instructions**
  ([ADR 0031](../../adr/0031-an-entry-s-morphology-stays-in-its-source-and-no-surface-shows-it.md)),
  the same bar a claim meets.
- **A tradition's claim is attributed, with its place in the source, and a
  crossing is declared** (clauses 5, 8, and 9).
- **No rank among siblings** (ADR 0013).
- **Every term of art is in the glossary**, by the glossary pass.

Some raw insights are not a reader's at all, and are not carried: a finding
about how to formulate or how to run a circle, which is the craft's, and goes
to the liaison as a note; an insight about one working alone, which its entry
holds; a reading of a tradition's text, which is the account's and the
entries'; and anything that stands only on private practice.

### 3.7 The insights pass

The routine is a new page, `docs/insights.md`, beside `docs/new-entry.md`. A
hand runs it. No session stands waiting for it, and it keeps no store beyond
files in the two repositories.

**It is not the entry hand's.** The entry routine reads only a working's
`entry/`, by a sparse intake, and that rule stands untouched. The insights
pass is a different session, started after the entry is live, with its own
charge to read the private insight files on this host.

**When.** Three things call for it.

- *An entry goes live.* `docs/new-entry.md` step 9 gains one sentence: the
  live notice to the liaison names the insights pass as due for the casting.
  The city opens the pass as it opens any change. This keeps the cadence the
  operator named on 17 December, a station after its harmonics are made, and
  applies it at each harmonic.
- *A published entry is corrected or passed again against the voice.* Those
  two routines of `docs/new-entry.md` gain a step: find every record that
  names the entry's face, re-read each against the corrected entry, and
  reword or set aside what no longer rests on it, in the same change and
  under its warrant (ADR 0036).
- *The map moves.* Section 3.4.

**What it reads.** On this host, outside every public repository: the
insight captures of every working at the casting's station; any capture whose
ledger (below) shows an insight waiting, wherever it stands, the captures
under `research/` among them; and every record in `site/insights/` that
stands, since a new casting may test an insight homed anywhere. It reads the
published entries on the site. It reads nothing else of a working's folder.

**The steps.**

1. *Reconcile.* Compare each ledger read with `site/insights/` on `main`. A
   line that names an id with no record and no open patch is work that did
   not land, and is done again.
2. *Take all.* List every raw insight of the captures read. A file can hold
   several captures, so an insight is named by file, capture, and ordinal.
3. *Separate.* Sort each: a reader's insight; one that waits, because a
   casting it rests on is not published; a finding for the craft; one its
   entry already holds; one that stays private. For each standing record, ask whether the new casting bears
   it out, calls for rewording, or goes against it.
4. *Write whole.* Write each reader's insight as a record, its evidence from
   the published entries and its conclusion as the Wheel's own, and each
   event on an existing record. Check the home's bound
   (section 3.8).
5. *Check.* Run `site check` and the glossary pass. Run the overlap script,
   `tools/check-insight-crossing.sh`, on this host: it lowers case, strips
   markup and punctuation, and lists each run of eight or more words that a
   record shares with a private file and that no published entry also holds.
   It advises the second reader and decides nothing: a word run cannot see a
   close rewording, which only reading finds.
6. *Second reader.* A model of another family reads the records beside the
   private files and the entries, on this host, against section 3.6, and
   against any claim attached to the same destinations (section 3.9). Its run
   changes no file.
7. *Write the ledger.* Beside each capture read, in `sigil-workings`, write
   or amend `formulation-insights.carried`: one line for each raw insight,
   by capture and ordinal, giving `shown` and the record's id, or `waits`,
   `craft`, `entry`, or `private`. Push it before the public patch merges.
   When records are joined, both lines name the record that remains; when a
   record leaves, its lines say `retired`. This is the pass's only write
   there, and it names no new store: it is a file beside the record it
   describes, as `field-notes.closed` is.
8. *Approve, patch, publish.* By section 12's answer on who reads the text
   before it is published. Then a patch, merged and published as any change
   to the site.
9. *Report.* Mail the liaison what was shown, what changed standing, what
   waits, and what went to the craft, naming raw insights by file, capture,
   and ordinal only.

An insight that waits is tried again at every later pass, since every pass
reads every ledger's waiting lines.

**Who says an insight held.** The pass records an event by a rule. Section 12
puts the choice to the operator.

- A `making` event needs a casting that was formulated after the current
  wording, which the hand establishes from the private record and the second
  reader checks, and whose published entry shows what the record's `test`
  named.
- A `wear` event is recorded only at the operator's word, given in the later
  casting's insights or to the liaison. Whether a wear bore something out is
  a judgment about what was observed, and ADR 0036 keeps first-person
  observations of a wear in the operator's hands.
- A `set-aside` event needs the same evidence as the event it mirrors, or
  the finding of a correction's re-reading, and a sentence a reader can check
  against a published entry.

### 3.8 The bound

A page stays clear first by the sorting of section 3.7, which leaves most raw
insights off the site, and then by one bound for each home that `site check`
holds.

| Home | Standing insights | Lines not held |
| --- | --- | --- |
| a station's page | 6 | 3 |
| a pass's section | 4 | 3 |
| a domain's page, above its passes | 4 | 3 |
| the Wheel's page | 4 | 3 |

- A `set-aside` is never refused. When it makes a fourth line not held, the
  oldest such line leaves in the same change. Git keeps it.
- A new insight that would pass the bound of standing insights is settled by
  joining two that say one thing into one record, with a `reworded` event,
  or else it waits, marked `waits` in the ledger, and the report tells the
  liaison the home is full. Moving a bound is then an editorial decision,
  made with the full page in view.
- Nothing leaves because it is old, and an untested insight is never dropped
  to make room for a held one. The reader is owed the guesses as well.
- No insight is written into a station's account by this routine. The
  accounts are the stations' readings, which the brief keeps out of this
  change.

The numbers are a first setting. No home is expected to meet them in the
carry-over.

### 3.9 Beside metadata-emergence

An insight and a claim are different records with different routes, and no
key links them, since a claim holds no identifier. The order between them is
an order of work: an insight that has held is part of what a destination's
page says, and a claim is drafted from a destination's text by
metadata-emergence's own steps.

So that nothing is told twice, a claim stands on a card and in a description,
and an insight in a page's body, and one check guards against the same
sentence in both. It belongs to the insights routine in either order of
arrival. Where claims are already attached, the second reader of a pass
compares each record with them. Where claims arrive later, the next pass at
that destination makes the comparison, and whichever of the two changes is
built second adds one line to the other routine's checklist that points to
this one. metadata-emergence's check step, which reads a card for repetition
within the card, is not changed, and neither design waits for the other.

### 3.10 The specimen and the carry-over

The brief asks for one station's page written out in full from the real
insights. It is written from private files, so it is not in this repository:
it stays on this host until its wording is approved, and the mail that asks
for approval names its place. It shows every part of section 3.5 as a reader
would meet it, with notes that account for each raw insight it was written
from.

The carry-over is the change's trial. After the build, the first insights
pass runs for the specimen's station from the approved wording, and then once
for each other station with a published casting. An insight that rests on a
casting not yet published waits, as the routine says.

## 4. Tests

- **The standing rule.** Unit tests over made-up event lists: untested, held,
  held then reworded (untested again), set aside with and without a face;
  several events entered on one day, ordered by the file.
- **The home rule.** A fixture Wheel with two domains, a named pass, an apex,
  and a station under no named group; records about one station, two stations
  of a pass, two passes, and two domains; `scope` widening, and a `scope`
  that would narrow, refused; a station in `about` with no page, which shows
  no line; a home with no page, refused. The fixture is in today's `[[set]]`
  form, and the same cases are written in `[[pass]]` form as the fixture that
  wheel-architecture's build must pass.
- **Each refusal of section 3.6**, one failing fixture each.
- **The page.** A station's page, a pass's section, a domain's page, and the
  Wheel's page with records, in HTML and in the twin: each insight under its
  id in both, its links resolved, a glossary term counted, a library citation
  collected. A page with no record is byte for byte what it was.
- **What does not move.** With records present, the sitemap's addresses, the
  Statistics rows, the navigation, and the feed are what they were. The
  browser suite's tests of station routes pass.
- **The overlap script.** A record that copies nine words of a fixture
  private file is listed; the same run is not listed when a fixture entry
  holds it too.

No test holds the words of a real insight. Fixtures are made up, and tests of
a page assert its structure and links. The standing lines are the tool's own
strings and are tested as such.

## 5. The records

**A new ADR**, numbered by the plan (0045 is the last at the commit read),
drafted here:

> **An insight of the Wheel's workings is a record of its own, shown where
> its stations stand.**
>
> *Context.* Formulating a working shows things that no one working holds.
> They are kept raw and private at a circle's closing. The operator decided
> on 2026-12-23 (15:18Z) that a reader meets an insight on the page of the
> station or pass it belongs to, over a page for each insight and over no
> showing at all, taking longer pages as the cost.
>
> *Decision.* An insight is a file under `site/insights/`, apart from a claim
> and a lens. It names the stations it is about and the published castings it
> rests on; its home is derived from them. Its standing, untested, held, or
> did not hold, is derived from its events. One that did not hold is no
> longer asserted and stays as a sentence that reports the result. Each home
> has a bound. The reader's text is written after publication: what it says
> of a casting can be checked in that casting's entry, and what it concludes
> is the Wheel's own, marked by its standing and its test. A second reader
> reads it beside the private sources before it is published.
>
> *Consequences.* A station's page now carries statements about the station
> as a whole. A record survives a change of the map, since it holds no number
> and no path. The site gains a routine that follows each published entry and
> each correction of one.

**An amendment to ADR 0013**, dated 2026-12-23, set beside its amendment of
2026-12-05, which is kept whole. It is a narrow exception: by the operator's
decision of 15:18Z, an insight of a station's workings stands on the
station's page. Everything else of the 2026-12-05 amendment holds as written:
each face keeps its own entry, the Field notes are the station's in meaning
and stand in the entry of the face worn, and nothing is put back into an
earlier entry. The reason the liaison gave then is kept as a rule of the
section: no insight ranks one face of a station above another or makes one
the root of the rest.

**`docs/site.md`** gains a section on the insight record, its checks, and its
places on a page. Its section on a station's faces says today that no source
says how one face of a station stands to another. That sentence is about the
`faces` list and its order, and it is reworded in the same change: no source
ranks one face of a station above another or roots one in another, and an
insight may say what each face holds beside its siblings.

**`docs/insights.md`** is new. **`docs/new-entry.md`** gains the sentence of
step 9 and the step in its two routines of correction.
**`craft/skills/circle-closing/SKILL.md`** is amended as section 6 says.

## 6. The parts, in order

All parts are in escapewheel.org.

1. **The record and its checks.** The reader of `site/insights/`, the key
   resolver, the home and standing rules, and the refusals. Waits on nothing.
   With no record in the tree, the site is unchanged.
2. **The page.** The section on the four kinds of page, with the twins and
   the wiring of section 3.6. Waits on part 1.
3. **The routine.** `docs/insights.md`, the overlap script, the changes to
   `docs/new-entry.md` and `docs/site.md`, and the two ADR records. Waits on
   part 1 for its names.
4. **The capture's form.** The closing skill's section on formulation
   insights names the fields a pass needs of each raw insight: what it is
   about, what it rests on by casting, what would test it, and whether this
   formulation bore out, sharpened, or went against an insight already shown,
   by its id. The form reaches a session today by a request attached to it
   and not by the craft's text. A patch of its own, merged outside the
   circle's hours. Waits on nothing; the routine reads older, thinner
   captures as they are.
5. **The carry-over.** The specimen's station first, from the approved
   wording, then each other station with a published casting, each as one
   patch and one publish. Waits on parts 1 to 3 and on the specimen's
   approval. Its one write in `sigil-workings` is the ledger.

Neither metadata-emergence nor wheel-architecture is waited for.
wheel-architecture meets this change at the key resolver, the home rule's
reading of a pass, and the check at its cutover. metadata-emergence meets it
in one line of a checklist.

## 7. Completion

- A reader on the live page of the specimen's station meets its insights,
  each with what it rests on, its standing, and what would test it.
- Every station with a published casting has had its pass, and every raw
  insight kept so far is accounted for in a ledger line.
- `site check` holds the rules of section 3.6 and fails each fixture of
  section 4.
- `docs/insights.md` is the routine, the entry routine's live notice names
  it, and the two routines of correction carry their step.
- The first pass that follows a newly published casting is recorded in its
  report to the liaison as the routine's first run in the ordinary course.
  That run confirms the change and does not gate it, since it waits on a
  sealing.

## The outside review

One round, on 2026-12-23, by gpt-6.2-sol at high effort, as the run's record
shows, through the city's review route, read-only. It read this document at
the head that preceded this revision, against the base `4743db22`, with the
live repository, the brief, and the private sources, which it was told to
read and not to quote. Its verdict: approvable after revision. The designer
checked each finding against the live files before deciding it. The liaison
approves the triage with the spec.

1. *Renderer and reader inventory wrong or unverified* (should-fix).
   **Taken.** Sections 3.3, 3.4, and 3.6 now state what the files show: a
   station's page needs an account and a number, anchors are checked on one
   domain's page, search reads the rendered HTML, and `llms.txt` lists links.
2. *Other consumers not wired: citations, glossary state, twin anchors, the
   output check* (blocking). **Taken.** Section 3.6 lists them, and section 4
   tests both forms as rendered.
3. *Route and layout readers unrecorded* (should-fix). **Taken.** Section
   3.6 records them and section 4 tests that they do not move.
4. *The decisions' record* (blocking). **Taken.** Section 2 gives the 17
   December decision with the condition the craft applies, ADR 0013's
   amendment with its attribution, and ADR 0014 with ADR 0036's replacement;
   section 5's amendment is a narrow exception.
5. *The distinction from a claim misstated; the reverse check assumed*
   (should-fix). **Taken.** Sections 3.1 and 3.9.
6. *Home and migration unspecified* (blocking). **Taken.** Section 3.4, and
   the fixtures of section 4.
7. *Publication dates used as history; `set-aside` underspecified; the
   untested line overclaims* (blocking). **Taken.** Sections 3.2, 3.5, and
   3.6.
8. *A refuted assertion still shown as a heading; corrections and map
   changes not triggers; faces with no station unaddressed* (blocking).
   **Taken.** Sections 3.5, 3.6, and 3.7.
9. *The private routine not repeatable* (blocking). **Taken.** Section 3.7:
   the boundary with the entry hand, identifiers by capture, the ledger
   written first and reconciled, the waiting lines retried, and the research
   captures read.
10. *The budget's order cannot always be met, and taking an insight into an
    account changes a reading the brief reserves; the overlap script
    overtrusted* (should-fix). **Taken.** Section 3.8 is one bound with a
    rule that always admits a result; the script advises.
11. *The derivation's record incomplete* (should-fix). **Taken.** Sections
    8 and 12; section 11 is completed with the library's record.
12. *Private inventory and the specimen's provenance in public text*
    (blocking). **Taken.** The counts and the account of what the specimen
    selected are gone, and section 10 names mail. The commits that held them
    never left this host: the branch was rewritten to one commit before it
    was pushed.
13. *The specimen claims more than its public evidence shows*, and
14. *two passages of it stand too close to private wording, and its
    accounting is incomplete* (both blocking, on the private specimen).
    **Taken.** The specimen was rewritten from the published entries and its
    accounting redone by capture. Section 3.6's first two rules of reading
    were sharpened by these findings. After the approver's mend the specimen
    was rewritten again and read by a second reader of another family beside
    the private files, as the routine of section 3.7 would have it; what that
    reading found is mended in the specimen before the operator reads it.

## The approver's reading

The liaison read the revision that followed the review, on 2026-12-23, and
asked for one mend before approval, with no second review of the whole.

- *An insight may conclude.* The revision held a text to what the published
  entries show, and made an insight wait where no entry states its ground.
  An insight is what no single entry says, so under that rule a page could
  only set its entries side by side. Section 3.6 now holds the evidence to
  the entries and lets the conclusion be the Wheel's own, marked by its
  standing and its test. The review's finding 13 stands
  as it was meant: a conclusion must not read as a fact.
- *A later kind of subject.* Section 3.3 says how one would stand in `about`
  without a new form of record.
- *The six questions* of section 12 are answered by the liaison as the
  approver, each as the design recommended, and open to the operator's
  correction.
- The specimen is rewritten to the mend and read by a second reader beside
  the private files before the operator reads it.

The operator then read the specimen, on 2026-12-23, and approved its wording
with one cut: a sentence that told a conclusion's possible second
explanation. Their reason: it only restates what every disciplined scientist
already understands. The revision the liaison approved had asked for such a
sentence wherever a conclusion has a known weakness; at the operator's word,
carried by the liaison, that rule is taken out of sections 3.2 and 3.6, and
the standing and the test carry its work. With that change the spec stays
approved and the gate on publication is met for the specimen's insights.

## 8. Answered from silence

Each answer is the designer's, made alone. Those marked **(operator's)** are
questions the operator would have answered. The liaison, as the approver,
answered all six on 2026-12-23 as the design recommended, and they stay open
to the operator's correction; section 12 puts them first.

1. **(operator's)** *Where a pass's insights are met.* In the pass's section
   on its domain's page, with no page for a pass.
2. **(operator's)** *Who says an insight held or did not.* A hand, by the
   rule of section 3.7, checked by a second reader, for an event in a
   casting's making; the operator's word for an event in a wear.
3. **(operator's)** *Who reads the reader's text before it is published.* The
   operator approves the specimen, which sets the form and the fixed lines.
   After it, the second reader and the liaison's approval carry each pass,
   and the operator sees the result live and corrects it.
4. **(operator's)** *Whether a voice that took part is named on the site.*
   No.
5. **(operator's)** *How an insight that did not hold stays.* As one
   reporting sentence, no longer asserted, up to three to a home.
6. **(operator's)** *How far the trial goes.* Every insight kept so far is
   sorted and the reader's ones shown, the specimen's station first.
7. *Where an insight across passes stands.* On its domain's page, or the
   Wheel's page across domains, with a line on each station's page.
8. *The record is a file of its own under `site/insights/`.*
9. *The home is derived from the stations named, and `scope` may widen it.*
10. *Three standings, derived from events in the file's order; a rewording
    starts the count again.*
11. *The section's heading, its labels, and the tool's standing lines.*
12. *The lengths and the bounds, and that a full home makes a new insight
    wait.*
13. *A published face with no station may be evidence and cannot be a
    subject.*
14. *The pass follows each published entry and each correction, and reads
    every standing record.*
15. *The ledger beside each capture, written before the public patch.*
16. *The overlap script advises, at eight words, and ignores what a
    published entry also holds.*
17. *Craft findings go to the liaison as notes and are not shown.*
18. *The check against a claim is the insights routine's in both orders.*
19. *The capture's form is written into the closing skill.*
20. *The research captures are read by the same routine.*
21. *Insights enter no feed, card, description, or Statistics row.*

## 9. Non-goals

- A page for one insight, or a page listing all insights.
- A page for a pass, unless section 12's first question is answered that
  way.
- Insights in the Atom feed, on the Statistics page, on a card, or in a
  description.
- A line on an entry's page listing the insights that rest on it.
- Any change to a station's account, to the essays, or to the home page.
- Automating the start of a pass in the city's sweep.
- A typed link between an insight and a claim, or any change to what a claim
  or a lens means.

## 10. Constraints

- Nothing of a private file's text enters a commit of this repository, a
  bead, a shared machine, or a mail other than to the liaison and the Mayor.
  The specimen stays on this host until its wording is approved.
- No face's name reaches a public source before its entry is published.
- The entry routine's rule that only a working's `entry/` is read holds.
- The design holds on today's map and on wheel-architecture's, and hardcodes
  no station number, pass number, or working number.
- No new store, service, or standing session.
- ADR 0013's siblings, ADR 0014's rule as ADR 0036 now applies it, ADR
  0016's rule against folding, ADR 0031's rule on the Morphology, and the
  voice's clauses all hold for an insight's text.
- A patch that changes `craft/` is merged outside the circle's hours.

## 11. Library

The need: how a public record should carry a statement's standing and its
history as evidence arrives, how a derived text is kept apart from its private
source, and how a long reference page stays clear without folding, to settle
the record's form and the bound.

The library was read, and the record holds the passages cited:
`pentaxis93-library:
citations/escapewheel.org/2026-12-23-formulation-insights-shown-design.md`.

Where the design's own judgment rests on a passage:

- A reader is given a few plain standings, each defined by its evidence, and
  the kind of a raw insight is kept apart from the state of its record
  (library record, 1, 2, 3, and 11). The three standings of section 3.5
  follow this; the raw files' four kinds stay private.
- A record keeps its history as events inside it, and its present state is
  computed from them. At this scale that needs no store of its own (library
  record, 4 and 7). Sections 3.2 and 3.5.
- A statement of state is corrected by stating it again, where a chain of
  compensating events is prone to error (library record, 7). So a rewording
  replaces the words and records one event, and the old words leave.
- The source is kept unaltered, and the derived text is distilled once into
  a record that is then maintained by hand, never regenerated from its source
  (library record, 1, 2, 4, and 5). Section 3.7.
- A derived text is checked claim by claim against what it was given
  (library record, 10). The second reader of section 3.7 checks each thing
  said of a casting against its entry.
- A heading tells the gist, a list has a deliberate order, and only what will
  be maintained is written (library record, 8 and 9). The statement is the
  heading, the order of section 3.5 is stated, and section 3.8 bounds a home.
- A reader of an older record takes a missing field as not recorded (library
  record, 6). The routine reads older, thinner captures as they are.

One judgment departs from the reading. The passages on a refuted or retired
item favor a history kept on a page of its own (library record, 1 and 2). The
operator chose against a page for each insight, so a line not held stays on
its home.

The library held nothing adequate on grading evidence, on the practice of
retracting a published finding, or on how long a page may run; the record
lists the terms searched. The numbers of section 3.8 are therefore the
design's own first setting. The record lists one correction to the
catalogue.

## 12. For the operator

Six questions were the operator's and were answered without them. Each is
given with its options and costs. The liaison, as the approver, answered each
on 2026-12-23 as the design recommended; the answers are the approver's, and
the operator may correct any of them. The design holds whichever is chosen;
only the parts named change.

1. **Where a pass's insights are met.**
   - *In the pass's section on its domain's page* (the design's answer). No
     new addresses. Cost: the Hub's page, already the longest, grows by up to
     four short items and three lines for each pass.
   - *On a page for each pass.* Room to grow, and a clean address. Cost: a new
     family of pages with a stable name for each pass, and its place in the
     navigation, the footer, the sitemap, the search, Statistics, and the
     twins, and one more thing for wheel-architecture's cutover to carry.
2. **Who says an insight held or did not.**
   - *A hand by rule, a second reader, and the operator's word for a wear*
     (the design's answer). Cost: an event in a making can reach the site
     before the operator has seen it.
   - *The operator's word for every event.* Cost: each casting's pass waits
     on their time.
3. **Who reads the reader's text before it is published.**
   - *The operator approves the specimen; after it, a second reader and the
     liaison* (the design's answer). Cost: a statement of the Wheel's own
     about its structure can be live before the operator reads it.
   - *The operator approves every insight's wording.* Cost: every pass waits
     on their reading.
4. **Whether a voice that took part is named.** The design names none. The
   other choice is a line naming the models of a formulation. Cost of naming:
   the page then says who said a thing, which the rule of fresh text is built
   to avoid.
5. **How an insight that did not hold stays.**
   - *As one reporting sentence, up to three to a home* (the design's
     answer). Cost: a page carries lines about what is not so.
   - *It leaves the page, and Git keeps it.* Cost: a reader cannot see that a
     thing was tried, and a later formulation may raise it again.
6. **How far the trial goes.**
   - *Every insight kept so far is sorted, and the reader's ones shown*
     (the design's answer). Cost: several passes of a hand, a second reader,
     and an approval each.
   - *The specimen's station alone, and the rest as their next castings come.*
     Cost: what the other stations have found waits, some of it for long.

One settled thing the design meets and does not reopen: ADR 0013's clause
that no page gathers a station's analysis. The decision of 23 December makes
an exception to it, and section 5 drafts the amendment that says so.

## 13. Unverified repository claims (for the plan)

- That the Wheel's page has a place after the map where a section can stand
  in both its HTML and its twin.

## 14. Mid-session asks

None.

## 15. Left to the plan

- The ADR's number, and the README's index row.
- The Rust types, the names of functions, and the stylesheet's classes.
- Whether the key resolver lands before or after wheel-architecture's `slug`.
  If before, wheel-architecture's plan gains three items: `site/insights/` is
  a reader of a station's key; the home rule reads a pass from `[[pass]]`;
  and its cutover runs the check of section 3.4 and settles what it finds.
- The one line in whichever routine is built second, section 3.9.
- How the city opens a pass from the live notice.
- The exact text of `docs/insights.md` and of the closing skill's amended
  section.
- The fixed line's place in `site/copy/` or in the tool.
