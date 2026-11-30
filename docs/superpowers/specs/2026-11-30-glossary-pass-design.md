# The glossary pass: design

Slug: glossary-pass
Home: escapewheel.org (`rad:z3qzBQqJpzAQnQ1NRfUXxUT7eXNb6`).

Status: written on 2026-11-30 from a brainstorm in which the liaison sat as
the operator's envoy; awaiting the outside review and the liaison's
approval.

## What this is

escapewheel.org is written in exact terms: a tradition's own word for a
thing, a watchmaker's, a physiologist's. Its glossary defines those terms,
and the render links the first use of each, in every section of every page,
to its definition, which leads on to a source in the term's own lineage. A
reader who meets *iddhipāda* in an entry is two steps from the passage of
*The Wings to Awakening* that sets the four out.

That chain holds only where the glossary has the term, in the form the
entry writes. The entries published most recently lean on terms it lacks:
the first sentence of Unison's entry, "Unison is Vyāna Vāyu," links
nothing.

The glossary pass is the work that keeps the chain whole. For each entry
it finds the terms of art the entry uses, gives each a definition that
says what a source in its lineage says, has a second reader check the
definition against that source, and confirms from the rendered site what
now links. It runs as a step of its own in the routine that carries an
entry to the site, and once over the ten entries already published. This
document settles what a candidate is, what a source is, how a definition
is checked, what the glossary's file and the site's check gain to hold
those rules, and how the once-over runs.

## The operator's decisions

Each is the operator's. The reasons are theirs unless marked.

1. **The glossary and its cross-links are among the site's greatest
   values, and the aim is consistency across every entry (2026-11-30).**
   The linking multiplies the site's value, and in the newer entries it
   is inconsistent.
2. **Linking is its own skill and its own step, run after each entry is
   written, and run once over No 0 to No 9 (2026-11-30).** The step
   scrutinizes the entry for terms that should link, does the lineage
   research where it is needed, and writes the glossary's term, so that
   the term links across the site and back to its lineage. A home of its
   own brings the quality up consistently.
3. **A definition's authority is its source in its lineage, not the
   operator (2026-11-30).** A definition is sourced in its own lineage and
   links back to it, as the five vāyus' links to Sivananda. The
   definitions are therefore not the operator's to change at will, and
   the glossary file's header, which says they are, is brought into line.
4. **Every term of art is a candidate, of four kinds (2026-11-30):** a
   tradition's own words; the site's own coinages; horology; and science,
   physiology, and grammar. The site's design writes in "the exact term,
   glossed and linked" and never talks down to its reader. One guard goes
   with it: a word that is also common English takes only its technical
   phrase as a form, "baton hands" and not "baton", so that it cannot link
   where it is not the term. The render's rule of the first use in each
   section bounds how densely a passage links.
5. **An entry goes up with no preview: the operator's sealing is their
   word to publish, and a fix found afterward is a quick revision
   (2026-11-27).** The pass adds no gate to that word.
6. **The site's English is American, in an erudite register, with
   scholarly transliteration and its marks (2026-11-27).**
7. **A crafting circle writes only in `sigil-workings`, and what is
   private stays private** (the crafting-circle design, 2026-11-30).

The liaison answered the brainstorm's other questions as envoy. Where an
answer rests on one of these decisions, this document gives it with its
reason in place. Where an answer rests on none, it is gathered under
[Answered from silence](#answered-from-silence).

## What the entries and the glossary hold today

The design rests on four things found in reading the ten entries, the
glossary, and the render.

**A sentence can stay bare for two reasons.** "Unison is Vyāna Vāyu" links
nothing because Vyāna is the entry's own working, which an entry never
links, and because `Vāyu` with a capital is not among the forms of the
vāyus' term, which are lowercase: a form matches case and all. A missing
form leaves a word as bare as a missing term does, so the pass attends to
both.

**A working's own lineage term leads to no source.** A working's name
links to its place on its domain's page, which gives one line and no
source. The glossary defines a working's family (the vāyus, the nīvaraṇa,
the bala) and names the members inside that definition. So the term an
entry leans on most, the one in its first sentence, is the one the site's
rules leave unlinked.

**Most definitions cite nothing.** Of the glossary's 75 definitions, 23
link to a source. Of the other 52, about 38 are the site's own coinages,
which have no outside source, and about 15 are a lineage's or a
discipline's words with no linked source, Banishing, Solve, Paramparā,
Silsila, and Widdershins among them.

**The check proves shape and nothing of a source.** `site check` holds the
glossary's names, anchors, and forms unique, gives every term a form, and
holds a definition to plain Markdown.

The operator's reference library, which a design may consult, holds books
on software and its practice and none on the traditions, horology, or
physiology. It gives no source today.

## The parts

The pass touches this repository alone. Nothing changes in `sigil-craft`
or `sigil-workings`: a circle goes on writing a term in its usual form, as
the Site Entry Standard asks, and the pass does the rest downstream. The
whole step runs in the entry routine, for four reasons: a definition's
authority is its source and not the draft's intent, so the circle's
knowledge of what it meant is not needed; the step is a skill of its own,
run after the entry is written; a circle may not write in this
repository, where the glossary is; and a circle's context holds private
notes, which research bound for a public page should not sit beside.

| Part | Its one job |
| --- | --- |
| `skills/glossary-pass/` | The procedure: finding candidates, choosing forms, the ladder of sources, writing a definition, the second reader's brief, and the report. |
| `site/glossary.toml` | The one home of every term, and the one record of every source cited. |
| `tools/site` | Reads the glossary's new fields, proves them in `site check`, and prints a term's seal and the sources by lineage. |
| `tools/glossary-links.sh` | Lists every term link a change makes or unmakes, against the published site. |
| `docs/new-entry.md` | Calls the skill at one step, and carries its report in the closing mail. |

The parts meet at narrow places. The skill writes only the glossary's
file. The check reads that file and refuses what breaks a rule. The
helper reads two renderings and nothing of the render's inside. The
routine calls the skill and carries what it reports.

The skill is kept in this repository, beside the glossary, the render, and
the routine it must agree with, so that a rule of linking and the skill
that relies on it change in one patch. The operator decided that the pass
is a skill of its own so that it has a home of its own; a pack of the
city's would offer one repository's glossary to every session in every
rig. A session comes to the skill by the routine's page, which names it
at its step, and by the check, whose refusal of a changed definition
names it.

## A term in the glossary's file

A term keeps `name`, `forms`, and `definition`, and takes one of two
shapes.

One of the site's own coinages says so:

```toml
[[term]]
name = "Carrier seal"
forms = ["carrier seal", "Carrier Seal"]
definition = "The seal at the center of a dial that carries the working's compressed statement."
own = true
```

A term of a lineage or a discipline names its lineage, records each
source its definition rests on, and carries a seal. In this example the
definition, the place, and the seal's digits stand for the real ones:

```toml
[[term]]
name = "Vāyus"
forms = ["five vāyus", "vāyus", "vāyu", "Vāyu", "Vyāna Vāyu"]
definition = "…"
lineage = "yoga"
sealed = "3f9a1c2b7d04"

[[term.source]]
cite = "Swami Sivananda, The Science of Pranayama (Divine Life Society)"
url = "https://www.dlshq.org/download/the-science-of-pranayama/"
at = "the chapter and heading the definition rests on"
rung = 1
```

- `lineage` is the tradition or the discipline, as one lowercase word or
  hyphenated phrase. It is the tradition-level word the entries' tags
  already use where one fits (`yoga`, `alchemy`, `buddhism`, `stoicism`),
  and a discipline's plain name otherwise (`horology`, `physiology`,
  `grammar`).
- `cite` says what is cited, as a reader would cite it.
- `url` is the source's address. A print source with no page has none.
- `at` is the place in the source that the definition rests on. It is
  where the second reader looks.
- `rung` is the source's rung on [the ladder](#the-ladder-of-sources): 1,
  2, or 3.

A term that gives a lineage's account and also the site's own use of the
word, as the prayer wheel's does, takes the second shape. Its definition
marks the site's own sentences in its own voice ("Here the term
names…"), and the sources stand for the rest.

## What `site check` proves

Beyond what it proves today:

- A term has `own = true`, or a `lineage` and at least one source, and
  never both.
- A source has what it cites, its place, and a rung of 1 to 3. Its
  address, where it has one, is https.
- Every source's address is linked in the definition, and every link in a
  definition to another site is a source's address. A reader of the page
  sees each source the file claims, and the file claims each source the
  page shows. A link to one of the site's own pages, as to the method, is
  free.
- A sourced term's `sealed` is the seal of its text. A term of the site's
  own has no seal.

`site render` and `site publish` already run the check before anything is
rendered, so a glossary that breaks a rule cannot be published.

## The seal

Two rules govern what goes up: no term of a lineage or a discipline
without a source, and no definition before a second reader has checked it
against that source. The history of this repository is public, so a wrong
account of a tradition, published under its source's name, cannot be
revised away. The build therefore holds both rules, and not a session's
memory of a skill. The operator's preference, stated in the
crafting-circle design, points the same way: a rule is made structure or
cut.

The fields above hold the first rule. The seal holds the second. It is
the first twelve hex digits of the SHA-256 of the term's name,
definition, and lineage, and then of each source in the file's order,
its `cite`, `url`, `at`, and `rung`. Each field is ended by the unit
separator (U+001F); a source's missing address counts as empty, and its
rung is written as a digit. The session writes a term's
seal into the file once the second reader has passed its definition.
After that, any change to the definition or its sources breaks the seal,
and the check refuses the file until the term is read again.

The forms are left out of the seal. A form changes where a term links and
not what the term says, and the link helper guards that; adding a form
asks no second reading.

A term of the site's own takes no seal. No source's name stands over it:
the method and the Wheel's own files are its authority, and the site's
own copy stays plain to edit.

**The seal's limit.** It is a tripwire and no proof. A session can print
a seal and write it with no reading done. What the seal stops is the
likely failure, an edit made in passing by a session that never met the
skill: the check names the term, says that it was changed after its
reading, and names the skill. It does not print the seal that would
pass.

## The commands and the link helper

- `site seal <name>` prints the seal of the named term as the file now
  has it. It fails for a name the glossary lacks and for a term of the
  site's own.
- `site sources` lists every source the file cites, by lineage: the
  source, its rung, and the terms that rest on it. `site sources
  <lineage>` lists one lineage's. The file is the one record of sources,
  and this is how a session asks it what a lineage's terms already rest
  on.
- `tools/glossary-links.sh` renders the working tree and compares it with
  the published site, which the repository holds as its `pages` branch;
  another rendering can be named in that branch's place. It prints each
  term link made or unmade: the page, the section of an entry it stands
  in, the words linked, and where they lead. It reads only rendered
  pages.

The helper serves two ends. A new form links wherever it matches, in the
copy, a telling, or another definition as well as in an entry, and the
helper's list is where a link on the wrong word shows before it is
published. The same list shows that an entry's own terms now link.

## The ladder of sources

A source is a rung of a ladder, taken in this order of preference:

1. **The lineage's own account:** its primary text in a recognized
   translation, or a living lineage's or recognized teacher's own page,
   as Sivananda's for the vāyus and Bhikkhu Sujato's translation for the
   bala.
2. **A recognized scholarly reference,** as the Stanford Encyclopedia of
   Philosophy and Nyanatiloka's *Buddhist Dictionary*.
3. **For horology, science, physiology, and grammar, the discipline's
   own standard reference.**

This is the site's design carried through. The design already prefers a
lineage's own page, then a recognized scholarly reference. The operator's
third decision closes the gap it left, a term with no source going up
unlinked, and their fourth brings in the third rung.

A commercial or promotional page, a blog with no standing in the lineage,
and anything machine-written are no rung. Neither is an encyclopedia of
anonymous authorship, however accurate.

A term of a lineage or a discipline for which no rung is found is not
written. It is reported as a gap, the liaison brings it to the operator,
and until then the word reads bare, as it does today.

`skills/glossary-pass/references/sources.md` holds what the glossary's
file cannot: what is no rung, and the standing of a source that was
judged and is not cited, whether it was refused, with the reason, or
found good and not yet used. It lists no cited source, since a second
list would drift from the file.

## The skill's steps

The steps serve one entry. The once-over runs the same steps over ten
entries at a time.

1. **Gather.** Read every section of the entry, and run the link helper
   to see what links now. A candidate is a term of art that the entry
   uses and the render leaves bare: a word or phrase with an exact sense
   in a tradition, in horology, in a science or in grammar, or in the
   site's own method. Each goes into a table with its lineage, the forms
   exactly as the entry writes them, and the sections that use it. Not
   candidates: a working's bare name and a face's name, which the Wheel
   links; the words of a statement of intent, which stays bare; a proper
   name that is no term, as a typeface's.

2. **Sort.** Each candidate is one of three cases:
   - an existing term lacks the form written, and the form is added;
   - it is a member of a family, and the member's full lineage name
     becomes a form of the family's term (see
     [A family and its members](#a-family-and-its-members));
   - it is a new term.

3. **Choose the forms.** A form is what an entry writes, case, marks, and
   hyphen and all, with the plain form where an entry may write it so.
   The operator's guard applies: a word that is also common English takes
   only its technical phrase. The test is made on the site and not in the
   head. Search the site's sources for the bare word, read each place it
   stands, and keep the bare form only where every use is the term. No
   form is a working's bare name, since the term would then take that
   name's links from the Wheel.

4. **Find the source.** Ask the file what the lineage's terms already
   rest on, with `site sources`. Read `references/sources.md` for what
   was judged before. Look in the operator's reference library, in case
   it has come to hold the lineage. Then search. Take the highest rung
   that names the term, and record what it cites, its address, the place,
   and the rung. Where no rung is found, the term is a gap.

5. **Write the definition.** Keep the glossary's form. For a word of
   another language: the language and the literal sense, then the
   tradition, then what the thing is, with the source woven into the
   sentence and linked. One to four sentences. The definition says only
   what its source says. Where the site uses a term in its own way, the
   sentence says so in its own voice, so that a reader, and the second
   reader, can tell the lineage's account from the site's. A term of the
   site's own is written from the method page, the Wheel's files, and the
   entries' use. The register is the site's: American, erudite, in the
   scholarly transliteration, with marks the site's fonts can set.

6. **Have it read.** [The second reader](#the-second-reader) checks each
   definition. Only when a sourced definition passes is its seal written.

7. **Read the links.** Run the link helper and read every line: each
   link made or unmade, on every page of the site. A link made where the
   word is not the term narrows the form, by the guard. Each candidate of
   the table now links, or the table says why not: it stands in a heading
   or a block quote, it is the entry's own working, or its term is still
   to come.

8. **Patch what is read.** Only a term that is sealed, or the site's own
   and read, goes into the file. A term still unread stays out and
   follows as a quick revision.

9. **Report.** See [The report and its gaps](#the-report-and-its-gaps).

A later change to a definition, whoever makes it, runs steps 4 to 9 for
that term. The seal is what sends them here.

### A family and its members

When an entry names its own working by its lineage term, the reader lands
on the family's term. Each member's full lineage name is a form of the
family's term: "Vyāna Vāyu," "Samāna Vāyu," and "Udāna Vāyu" join the
vāyus' forms, with "Vāyu". The render takes the longest form first, so
the whole phrase links to the vāyus' definition and its source, in the
working's own entry too. A working's bare name still leads to its place
on the Wheel from every other entry, and no rule of the render changes.

This is the glossary's present pattern, held across every entry, and it
lets the family's definition carry the source once. Its condition is that
the family's definition gives each member a line of its own, enough for a
reader who arrived from one member's name to learn what that member is.
The vāyus' definition today names the five and defines none.

A member that needs more than its family's line can hold takes a term of
its own, case by case.

### The second reader

The session that wrote a definition never passes it. The context that
misread a source is the one that would confirm the reading, and that is
the failure the check exists to catch.

A session or subagent with a fresh context is started for the reading. For
each term it is given only the name, the definition, and the sources as
the file records them. It opens each source at the place given and
returns, sentence by sentence, one of three verdicts:

- the source says this;
- this is the site's own statement, and the prose marks it so;
- the source does not support this.

It also says whether each link answers, whether the page names the term,
and whether the source stands on the rung claimed. A sentence the source
does not support is cut or sourced again, and the definition is read
again. A term of the site's own is checked against the method page, the
Wheel's files, and the entries.

The verdicts go into the patch's description. The file records no date
and no reader.

### The report and its gaps

The report goes into the patch's description and into the routine's
closing mail to the liaison:

- each term added, with its lineage, source, and rung;
- each form added to an existing term;
- each family's definition changed;
- each term still to follow;
- the gaps.

A gap is one of four things: a term with no rung found; a mark the site's
fonts cannot set; a word the entry uses in a sense its source does not
give; a candidate the session could not classify. The liaison brings the
gaps to the operator.

For the third kind the pass mends nothing. The definition says what the
source says, the entry's prose is not the pass's to change, and the
difference is carried back to the operator and the craft's skills.

## A new entry: the routine's step

`docs/new-entry.md` gains one step, after the facts of form are checked
against the face's code, since that check may still rewrite a sentence,
and before the checks and the look. The step says: run the skill on this
entry. The gathering and the research may begin as soon as the draft is
taken from the working's folder, in the wait for the sealing.

The sealing is the operator's word to publish, and the pass adds no gate
to it. An entry goes up at the sealing with every term that is read by
then. A term still unread follows as a quick revision, and the routine's
closing mail names it. No definition goes up before its reading, since a
wrong account under a source's name cannot be revised out of a public
history. For a while such an entry reads with that word bare.

## The once-over

**One patch.** The check's new rules refuse the glossary as it stands,
since none of its 75 terms carries the new fields. So the tool, the
skill, the pages, and the once-over's glossary land together. On the
branch the tool and the skill are built first, the once-over is run with
them as their first use, and one patch carries all of it to one
publication. One pass serves the operator's aim of consistency: a single
table of every entry's use of a term is where one set of forms is made to
serve all ten.

In order:

1. **Gather** the candidates of No 0 to No 9 into one table. An entry
   that the present routine publishes before the patch is opened is
   gathered too.
2. **Give every present term its shape.** The site's own coinages take
   `own = true`. Each of the 23 definitions that already links a source
   has that source recorded with its place, and is read by the second
   reader and sealed as a new term is. Each of the 15 or so that names a
   lineage and link nothing is sourced. One for which no rung is found
   comes to the liaison before the patch is opened.
3. **Give each family's members their lines:** the vāyus and the solve's
   operations, which are named today and not defined, and the five
   sheaths, as a new family.
4. **Research by lineage and by discipline,** one researcher holding one
   tradition's sources for all of its terms, each definition passing a
   fresh reader.
5. **Read the link helper's whole list** against the published site.
6. **Send the list to an outside reviewer,** a model of another maker:
   every term with its forms, definition, sources, places, and rungs. The
   operator's standing practice gives a key piece of work another
   provider's review, because two models seldom share one error. Each
   finding is mended, and the term read and sealed again, or answered
   with its reason. The plan settles the route with the Mayor, and
   prefers one the city reaches itself, so that the review costs the
   operator nothing by hand.
7. **Open the patch, merge, and publish once.** Then send the liaison the
   list for the operator: each term added, with its lineage, source, and
   rung and the entries it now links in; each form added; each present
   definition changed, and how; the outside review's findings and what
   was done with each; and the gaps.

## The pages that change

- **`site/glossary.toml`:** its header. It no longer calls the
  definitions the operator's to change. It says that a definition rests
  on its source, gives the fields, and names the skill.
- **`docs/site.md`:** a section on the glossary: the two shapes of a
  term, what the check proves, the commands, the helper, and the skill.
- **`docs/new-entry.md`:** the new step, with the later sections
  renumbered and the references to them corrected; the pass's report in
  the closing mail; and a line under what holds for every entry.
- **The site's design,**
  [2026-11-25-sigil-library-design.md](2026-11-25-sigil-library-design.md),
  which the site's pages cite as their reference: its passages on the
  glossary's fields, on a definition's source, where the ladder replaces
  "where no such page is found the term has no link," and on what the
  check proves.
- **New:** `skills/glossary-pass/`, with `SKILL.md` and
  `references/sources.md`; `tools/glossary-links.sh`; and the tool's code
  with its tests.

## How it is proven

- Each new rule of the check has a made-up glossary that breaks it, as
  the site's design asks of every rule. The seal has a fixed example.
- The link helper is tested on two small renderings.
- The skill is proven by the once-over. The once-over is done when all of
  these hold:
  - `site check` and `bin/check` pass;
  - "Unison is Vyāna Vāyu" links whole to the vāyus' term, whose
    definition gives Vyāna its own line and its source;
  - for each of the ten entries, every candidate in the table links, or
    the table says why not;
  - every line of the helper's list has been read, and no word links
    where it is not the term;
  - every sourced term is sealed after a fresh reading;
  - each finding of the outside review is mended or answered.
- One look is taken at the result as a reader meets it: the review pack's
  stills of the entry with the most new links, wide and narrow. The
  operator decided that the rule of first use bounds the density, so the
  look changes nothing by itself. If a passage no longer reads as text,
  that goes to the liaison.

## Out of scope

- The Reflections section, which the operator decided separately on
  2026-11-30.
- Any entry's prose. The pass adds terms and forms, and changes no word
  of an entry.
- The render's rules of linking, and the look of the glossary's page.
- `sigil-craft` and `sigil-workings`.
- The tags.

## The parts a plan should have

1. **The tool.** The glossary's new fields, read and at first optional;
   the seal; `site seal` and `site sources`; the check's rules, each with
   its made-up glossary. The rules that require the fields are switched
   on in the commit at which the glossary's file satisfies them, so that
   every commit on the branch passes `bin/check`.
2. **The link helper,** with its test.
3. **The skill,** with `references/sources.md`.
4. **The pages:** the glossary's header, `docs/site.md`,
   `docs/new-entry.md`, and the site's design.
5. **The once-over,** by the seven steps above, the gaps going to the
   liaison before the patch is opened.

## Answered from silence

Answers the liaison gave as envoy, or choices the design made, that no
decision, standing decision, or principle of the operator's covers.

- **A family's definition gives each member its own line.** A reader sent
  from "Vyāna Vāyu" to a list that only names Vyāna has not been given
  its definition, and the operator praised terms "carefully defined".
- **An encyclopedia of anonymous authorship is no rung,** Wikipedia and
  its like, even where it is accurate. "Recognized" and "authoritative"
  in the site's design point to a named author or institution standing
  behind the account.
- **The outside review reaches a body of content, and only the
  once-over's.** The operator's practice gives designs and handovers
  another provider's review; this extends it to the once-over's list of
  terms. It is kept off the entry-by-entry pass, so that no entry depends
  on a second harness being up.
- **A word used in a sense its source does not give is reported, and
  nothing is mended.** Neither the entry nor the definition is bent to
  the other. The entries' prose is outside this change, and a
  definition's authority is its source.
- **The pass gathers from the entries alone.** A term of art that stands
  only in the copy, a telling, or a definition, and in no entry, is not
  gathered, though any new form links there too.
- **The 23 definitions that already link a source are read again, and
  may change.** Every sourced definition on the site, old and new, then
  has passed the same reading. Each change to a published definition is
  named in the list the operator receives.
- **A present definition for which no rung is found leaves the
  glossary.** The check refuses a lineage's term with no source, so it
  cannot stay as it is. It comes to the liaison before the patch is
  opened. If the operator has not ruled by then, it leaves with the
  patch, its word reads bare on the site, and the list names it.
- **What the seal covers.** The seal leaves out a term's forms, and a
  term of the site's own takes none, for the reasons given under
  [The seal](#the-seal).
- **The skill is not imported as a pack of the city's.** The Mayor
  confirms that the city can import a folder of a rig's own repository,
  pinned to a commit that moves by a city patch. A pinned copy could lag
  the checkout's own, and the skill must change in one patch with the
  check it relies on. This is a choice of how the work is done, and the
  hand's.
