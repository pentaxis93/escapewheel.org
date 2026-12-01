# The glossary pass: design

Slug: glossary-pass
Home: escapewheel.org (`rad:z3qzBQqJpzAQnQ1NRfUXxUT7eXNb6`).

Status: written on 2026-11-30 from a brainstorm in which the liaison sat as
the operator's envoy, and revised the same day to the outside review
(Gemini Neon), whose findings the liaison verified against the files and
disposed; awaiting the liaison's approval.

## Intent

escapewheel.org is written in exact terms: a tradition's own word for a
thing, a watchmaker's, a physiologist's. Its glossary defines those terms,
and the render links the first use of each on every page to its definition,
which leads on to a source in the term's own lineage. A reader who meets
*iddhipāda* in an entry is two steps from the passage of *The Wings to
Awakening* that sets the four out.

That chain holds only where the glossary has the term, in the form the
entry writes. The entries published most recently lean on terms it lacks:
the first sentence of Unison's entry, "Unison is Vyāna Vāyu," links
nothing.

The glossary pass is the work that keeps the chain whole. For each entry
it finds the terms of art the entry uses, gives each a definition that
says what a source in its lineage says, has a second reader check the
definition against that source, and confirms from the rendered site what
now links. It runs as a step of its own in the routine that carries an
entry to the site, and once over what is already published. This document
settles what a candidate is, what a source is, how a definition is
checked, what the glossary's file and the site's check gain to hold those
rules, and how the once-over runs.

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
   links back to it. The definitions are therefore not the operator's to
   change at will, and the glossary file's header, which says they are,
   is brought into line.
4. **Every term of art is a candidate, of four kinds (2026-11-30):** a
   tradition's own words; the site's own coinages; horology; and science,
   physiology, and grammar. The site's design writes in "the exact term,
   glossed and linked" and never talks down to its reader. One guard goes
   with it: a word that is also common English takes only its technical
   phrase as a form, "baton hands" and not "baton", so that it cannot link
   where it is not the term. The render's rule of the first use in each
   section bounds how densely a passage links.
   *Corrected 2026-12-01, by the operator:* the rule of the first use in
   each section was the design's, not their decision. Their decision of
   2026-12-01 is that a term links at its first use on each page and not
   again, and that each definition in the glossary keeps its own first-use
   links; the reason is their own account of the cross-linking discipline.
   That rule bounds how densely a page links.
   *Refined 2026-12-01, by the operator:* a fold, as the Morphology's
   "Horological Transmutation", keeps its own first-use links as a
   definition does, and a use in it counts for no first use outside it, so
   a term may link twice on a page. The reason is theirs: the rule is there
   so that a reader meets the link where they first meet the term, and a
   reader who never opens a fold never meets what is inside it.
5. **An entry goes up with no preview: the operator's sealing is their
   word to publish, and a fix found afterward is a quick revision
   (2026-11-27).** The pass adds no gate to that word.
6. **The site's English is American, in an erudite register, with
   scholarly transliteration and its marks (2026-11-27).**
7. **A crafting circle writes only in `sigil-workings`, and what is
   private stays private** (the crafting-circle design, 2026-11-30).

The liaison answered the brainstorm's other questions as envoy, and
disposed the outside review's findings. Where an answer rests on one of
these decisions, this document gives it with its reason in place. Where
an answer rests on none, it is gathered under
[Answered from silence](#answered-from-silence).

## What the site holds today

The design rests on what the reading of the ten entries, the glossary, and
the render found, and on what the outside review found and the liaison
verified.

**A sentence can stay bare for two reasons.** "Unison is Vyāna Vāyu" links
nothing because Vyāna is the entry's own working, which an entry never
links, and because `Vāyu` with a capital is not among the forms of the
vāyus' term, which are lowercase: a form matches case and all. A missing
form leaves a word as bare as a missing term does, so the pass attends to
both. A use of a term the page has already linked above is bare by rule,
and is not a candidate.

**A working's own lineage term leads to no source.** A working's name
links to its place on its domain's page, which gives one line and no
source. The glossary defines a working's family (the vāyus, the nīvaraṇa,
the bala) and names the members inside that definition. So the term an
entry leans on most, the one in its first sentence, is the one the site's
rules leave unlinked.

**Most definitions cite nothing, and some cite what cannot be read.** Of
the glossary's 75 definitions, 23 link to a source. Of the other 52, about
38 are the site's own coinages, which have no outside source, and about 15
are a lineage's or a discipline's words with no linked source, Banishing,
Solve, Paramparā, Silsila, and Widdershins among them. Several of the 23
links lead to a landing page or to a text that can only be borrowed, and
not to the passage: the vāyus' leads to a download page, Spanda's to a
hub of teachings, the Brahmavihāras' to a book's index, and Spare's to an
item the Internet Archive lends.

**Some sources are another tradition's, and some sentences are the
site's own, unmarked.** The three veils of Hermetic Qabalah are sourced to
a page on the Jewish Kabbalah's *Ein Sof*. Chora's definition ends on
Spare's Kia as its likeness, which is the site's statement and no part of
the source on Plato.

**Some present forms are common English.** `solve`, `transmutation`,
`Transmute`, `cleared`, `charged`, `braids`, `domain`, `apex`, `working`,
`prayer`, and `Launch` each link wherever the bare word stands.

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
| `site/glossary-readings.md` | The second reader's verdicts on each sealed definition. |
| `tools/site` | Reads the glossary's new fields, proves them in `site check`, and prints a term's seal and the sources by lineage. |
| `tools/glossary-links.sh` | Lists the term links on the rendered site, and those a change makes or unmakes. |
| `docs/new-entry.md` | Calls the skill at one step, and carries its report in the closing mail. |

The parts meet at narrow places. The skill writes only the glossary's
file and its readings. The check reads those two files and refuses what
breaks a rule. The helper reads renderings and nothing of the render's
inside. The routine calls the skill and carries what it reports.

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

One of the site's own coinages says so. The site's own tools, as wff_web
and the Escape Wheel, are of this shape:

```toml
[[term]]
name = "Carrier seal"
forms = ["carrier seal", "Carrier Seal"]
definition = "The seal at the center of a dial that carries the working's compressed statement."
own = true
```

A term of a lineage or a discipline names its lineage, records each
source its definition rests on, and carries a seal. This example is the
seal's fixed test vector; its definition is cut short and its place is
set for the vector alone, and the once-over gives the term its true ones:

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

- `lineage` is the tradition or the discipline, from
  [a closed list](#the-lineages).
- `cite` says what is cited, as a reader would cite it.
- `url` is the address at which the source can be opened: the passage's
  own page, or a text that can be fetched whole. Every source has one
  (see [A source the reader can open](#a-source-the-reader-can-open)).
- `at` is the place in the source that the definition rests on. It is
  where the second reader looks. Two sources may share an address and
  differ in their place.
- `rung` is the source's rung on [the ladder](#the-ladder-of-sources): 1
  or 2.

A term that gives a lineage's account and also the site's own use of the
word, as the prayer wheel's does, takes the second shape. Its definition
keeps the two apart: the lineage's account in sentences its sources
support, and the site's own use in sentences that say so in the site's
voice ("Here the term names…").

### The lineages

`lineage` is one of a closed list, which the check holds, so that a
misspelling cannot make a lineage of its own.

- **The traditions,** as the entries' tags name them at the tradition's
  level: `alchemy`, `buddhism`, `chaos-magic`, `daoism`, `hermeticism`,
  `kabbalah`, `kashmir-shaivism`, `spare`, `stoicism`, `sufism`, `tantra`,
  `yoga`.
- **The disciplines:** `computing`, `grammar`, `horology`, `philosophy`,
  `physics`, `physiology`.

A person takes their tradition: Austin Osman Spare's term is `spare`. A
patch whose term needs a lineage the list lacks adds it to the list in
the same patch, so the list is closed against error and open to growth.

## What `site check` proves

Beyond what it proves today:

- **Shape.** A term has `own = true`, or a `lineage` from the list and at
  least one source, and never both.
- **A source is whole.** It has what it cites, an address, its place, and
  a rung of 1 or 2.
- **Normal form.** Every name, form, and definition is in Unicode's NFC,
  so that a marked letter is one character wherever it is written and a
  form cannot fail to match for its encoding.
- **The page and the file show the same sources.** The links of a
  definition are read by the site's own Markdown parser, the one that
  renders it. A link to one of the site's own pages is root-relative, as
  `/method/`, and is free. Every other link is https, and the set of
  those addresses is the set of the sources' addresses, each compared
  with its scheme and host in lowercase. A reader of the page sees each
  source the file claims, and the file claims each source the page shows.
- **The seal.** A sourced term's `sealed` is the seal of its text, and
  `site/glossary-readings.md` holds a reading under that term's name and
  that seal. A term of the site's own has no seal.

Where the plan finds it cheap, the check also holds every letter of a
name, a form, and a definition to those the site's fonts set.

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
computed so:

1. Take the term's `name`, `definition`, and `lineage`, and then, for
   each source in the file's order, its `cite`, `url`, `at`, and `rung`,
   the rung as one digit.
2. Take each as the text TOML decodes, not as the file's bytes, with
   every line ending made a line feed.
3. End every field, the last included, with the unit separator (U+001F),
   and join them.
4. The seal is the first twelve hex digits, in lowercase, of the SHA-256
   of that text in UTF-8.

The example term above, Tonos, seals as `92e4626f94fa`, and the tool's
tests hold that.

The session writes a term's seal into the file once the second reader has
passed its definition and the reading is in the readings' file. After
that, any change to the definition, the lineage, or a source breaks the
seal, and the check refuses the file until the term is read again.

The forms are left out of the seal. A form changes where a term links and
not what the term says, and the link helper guards that; adding a form
asks no second reading.

A term of the site's own takes no seal. No source's name stands over it:
the method and the Wheel's own files are its authority, and the site's
own copy stays plain to edit.

No change to a sealed definition is exempt, a corrected typo included. A
small change is one short reading, and an exemption for small changes is
the door the seal exists to close. The skill says so.

**The seal's limit.** It is a tripwire and no proof. A session can print
a seal, write it, and write a reading it never made. What the seal stops
is the likely failure, an edit made in passing by a session that never
met the skill: the check names the term, says that it was changed after
its reading, and names the skill. It does not print the seal that would
pass. The reading's quoted words, described below, raise the cost of a
false seal from running a command to inventing a source's text.

## The readings

`site/glossary-readings.md` holds, for each sealed term, the reading under
which its present seal was written: a heading that gives the term's name
and the seal, and under it the second reader's verdict on each sentence
of the definition, with the words it quotes from the source. When a term
is read again, its reading is replaced; the repository's history keeps
the earlier one. The file records the evidence beside the claim it
supports, and it is what a later reader, or the outside reviewer, checks
a definition against without repeating the search.

## The commands and the link helper

- `site seal <name>` prints the seal of the named term as the file now
  has it. It fails for a name the glossary lacks and for a term of the
  site's own.
- `site sources` lists every source the file cites, by lineage: the
  source, its rung, and the terms that rest on it. `site sources
  <lineage>` lists one lineage's. The file is the one record of sources,
  and this is how a session asks it what a lineage's terms already rest
  on, so that no second list is kept.

`tools/glossary-links.sh` has two modes.

- **`list [<page>]`** renders the working tree and prints every term link
  on it, or those of one page, as `/entries/9-unison/`. The skill's first
  step uses it to see what an entry links now.
- **`diff`** renders the working tree and what it is compared with, and
  prints each term link made or unmade. It compares with the commit at
  `HEAD` unless told otherwise: `--against <commit>` names another
  commit, `--published` the published site, which the repository holds
  as its `pages` branch, and `--rendering <dir>` a rendering already
  made.

The helper's contract:

- **A term link** is an `a` element of class `term`. That is every link
  the render makes from a form or a name, so the list shows a glossary
  term's links, a working's, and an entry's alike, and shows where a new
  form has taken a link from a name.
- **A line** holds four things, separated by tabs: the page's path; the
  section, which is the last `id` that precedes the link on the page, a
  section's on an entry's page and a term's on the glossary's; the words
  linked; and the address they lead to. In `diff`, a line opens with `+`
  for a link made and `-` for a link unmade.
- **The renderings** are made as the preview's are, with no cards, since
  a card holds no link.
- **It exits** 0 when it has listed, or compared and found no link
  changed; 1 when links differ; and 2 when it cannot run: a render
  refused, a commit not found, or `--published` asked where the `pages`
  branch cannot be had from the repository's seed. It never compares
  with something other than what was asked.

The helper serves two ends. A new form links wherever it matches, in the
copy, a telling, or another definition as well as in an entry, and the
helper's list is where a link on the wrong word shows before it is
published. The same list shows that an entry's own terms now link.

## The ladder of sources

A source stands on one of two rungs, whatever its lineage or discipline:

1. **The primary account.** For a tradition: its primary text in a
   recognized translation, or a genuine living lineage's or teacher's own
   account, where one exists. For a discipline: its primary standard, as
   a standards body's or a maker's own documentation. An author's own
   published writing is a primary text for the author's own concepts,
   whatever its medium, as Gordon White's Rune Soup is for his.
2. **A recognized scholarly reference,** as the Stanford Encyclopedia of
   Philosophy and Nyanatiloka's *Buddhist Dictionary*.

The first rung is preferred. This is the site's design carried through:
it already prefers a lineage's own page, then a recognized scholarly
reference. The operator's third decision closes the gap it left, a term
with no source going up unlinked.

**A term is sourced in its own tradition.** A source from one tradition
does not stand for another's term: not the Jewish Kabbalah for a term of
Hermetic Qabalah, not a yogic text for a Pāli term, not Jung for the
alchemy of the laboratories. A source is also named for what it is:
Sivananda's account of the vāyus is twentieth-century Vedānta, and a
definition that rests on it does not present it as classical
Sāṃkhya-Yoga.

**What is no rung.** A wiki that anyone may edit or that names no author,
and an anonymous general encyclopedia; a commercial or promotional page;
a blog with no standing in the lineage; anything machine-written. A named
institution or standards body stands: the Fondation de la Haute
Horlogerie, ISO, the Oxford English Dictionary, the National Center for
Biotechnology Information, Android Developers. Wikipedia may lead a
session to a source and is never cited.

### A source the reader can open

A definition is sealed only on a source the second reader can open at the
place given: a link that leads to the passage's own page, or a text that
can be fetched whole. A landing page, a book's index, a download page
that is not the text, and an item that can only be borrowed are not such
a source. A term whose only source cannot be opened is not sealed, and is
reported as a gap. A print locus may still be named in a definition's
prose where an opened source itself reports it, as the Internet
Encyclopedia of Philosophy reports Galen's passage on Chrysippus.

A term of a lineage or a discipline for which no rung is found is not
written. It is reported as a gap, the liaison brings it to the operator,
and until then the word reads bare, as it does today.

### The skill's notes on sources

`skills/glossary-pass/references/sources.md` holds what the glossary's
file cannot: what is no rung, and the standing of a source that was
judged and is not cited, whether it was refused, with the reason, or
found good and not yet used. It lists no cited source, since a second
list would drift from the file. It is seeded from the outside review's
table of sources to prefer and to refuse, by lineage. Each entry there is
a lead for a session to verify, and no authority by itself: a source
stands on a rung only when a session has opened it and found the term.

## The skill's steps

The steps serve one entry. The once-over runs the same steps over all
that is published.

1. **Gather.** Read every section of the entry, and list what it links
   now with the link helper. A candidate is a term of art that the entry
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
   it has come to hold the lineage. Then search. Take the highest rung,
   in the term's own tradition, that names the term and can be opened at
   the passage. Record what it cites, its address, the place, and the
   rung. Where none is found, the term is a gap.

5. **Write the definition.** Keep the glossary's form. For a word of
   another language: the language and the literal sense, then the
   tradition, then what the thing is, with the source woven into the
   sentence and linked. One to four sentences; a family's definition,
   which gives each member a line, runs as long as its members need. The
   definition says only what its source says. Where the site uses a term
   in its own way, a sentence of its own says so in the site's voice, so
   that a reader, and the second reader, can tell the lineage's account
   from the site's; a likeness the site draws between two traditions is
   such a sentence. A term of the site's own is written from the method
   page, the Wheel's files, and the entries' use. The register is the
   site's: American, erudite, in the scholarly transliteration, with
   marks the site's fonts can set.

6. **Have it read.** [The second reader](#the-second-reader) checks each
   definition. Only when a sourced definition passes is its reading
   written into the readings' file and its seal into the glossary's.

7. **Read the links.** Run the link helper's `diff` and read every line:
   each link made or unmade, on every page of the site. A link made where
   the word is not the term narrows the form, by the guard. Each
   candidate of the table now links, or the table says why not: it stands
   in a heading or a block quote, it is the entry's own working, its term
   is still to come, or its form is withheld (see
   [The report and its gaps](#the-report-and-its-gaps)).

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
vāyus' forms, with "Vāyu".

The render matches the glossary's forms and the Wheel's names from one
list, the longest first. So in every entry the full lineage name, "Vyāna
Vāyu," leads whole to the family's term and its source, in the working's
own entry too, and the bare name, "Vyāna," leads to the working's place
on the Wheel from every entry but its own. No rule of the render changes.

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
returns, for each sentence of the definition, one of three verdicts:

- the source says this, with a short run of the source's own words,
  quoted exactly from the passage it read, as proof of the reading;
- this is the site's own statement, and the prose marks it so;
- the source does not support this.

A sentence that is not marked as the site's own and that the source does
not support is refused, whatever its kind: a likeness, an etymology, a
bridge to another tradition. It is cut, marked as the site's own, or
sourced again, and the definition is read again.

The reader also says whether each address opened at the passage, whether
the passage names the term, whether the source is of the term's own
tradition, and whether it stands on the rung claimed. A term of the
site's own is checked against the method page, the Wheel's files, and the
entries.

A passed reading is written into `site/glossary-readings.md` under the
term's name and seal.

### The report and its gaps

The report goes into the patch's description and into the routine's
closing mail to the liaison:

- each term added, with its lineage, source, and rung;
- each form added to an existing term;
- each family's definition changed;
- each term still to follow;
- the gaps.

A gap is one of five things: a term with no rung found; a term whose only
source cannot be opened at the passage; a mark the site's fonts cannot
set; a word the entry uses in a sense its source does not give; a
candidate the session could not classify. The liaison brings the gaps to
the operator.

**A word used against its source is left bare.** The pass does not link
an entry's word to a definition that contradicts the entry's use of it,
and it bends neither to the other: the definition says what the source
says, and the entry's prose is not the pass's to change. The render links
a form wherever it stands, so the form that would link that use is
withheld, and the report says which entries that leaves bare. Where the
operator rules that the use is the site's own and intended, the
definition gains a sentence in the site's voice that says so, and the
form links.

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

The step stays on its entry. It gathers nothing from the site's other
pages.

## The once-over

### Two patches

The check's new rules, switched on, refuse the glossary as it stands,
since none of its 75 terms carries the new fields. The work therefore
lands in two patches.

1. **The tool and the skill.** The tool reads the new fields as optional:
   a term that carries any of them is held to every rule, and a term that
   carries none passes as it does today. With it come `site seal`,
   `site sources`, the link helper, the skill, and `docs/site.md`'s
   account of them. It publishes nothing a reader sees, and it can be
   reviewed as code.
2. **The once-over.** The glossary's file with every term in its shape,
   the readings, the rule that every term has a shape switched on, the
   routine's step in `docs/new-entry.md`, and the glossary file's new
   header. It goes up as one publication, so that the consistency the
   operator asked for holds where a reader meets it: no entry links its
   lineage's words while another does not.

The skill is built in the first patch, and the once-over is its first
use. An entry that arrives between the two is carried by the routine as
it stands today, and the once-over gathers it.

### In order

1. **Gather** into one table the candidates of every published entry, and
   of the pages that frame them: the home page, the method page, and the
   Wheel's domains, with their tellings, lines, and seeds. One table of
   every page's use of a term is where one set of forms is made to serve
   them all.
2. **Give every present term its shape.** The site's own coinages and
   tools take `own = true`. Each of the 23 definitions that already links
   a source is brought to a source that can be opened at the passage, in
   its own tradition, and is read by the second reader and sealed as a
   new term is; one that does not pass is mended. Each of the 15 or so
   that names a lineage and links nothing is sourced.
3. **Audit every present form under the guard,** as a new form is
   tested: search the site for the bare word, read each use, and narrow
   the form to its technical phrase where any use is not the term.
4. **Give each family's members their lines:** the vāyus and the solve's
   operations, which are named today and not defined, and the five
   sheaths, as a new family.
5. **Research by lineage and by discipline,** one researcher holding one
   tradition's sources for all of its terms, each definition passing a
   fresh reader.
6. **Read the link helper's whole list** against the published site.
7. **Bring the liaison the short list of present terms with no rung
   found.** No present term is removed by default. The operator rules on
   each: a source, `own = true`, or removal. The patch waits for that
   ruling.
8. **Send the list to an outside reviewer,** a model of another maker:
   every term with its forms, definition, sources, places, and rungs, and
   the readings. The operator's standing practice gives a key piece of
   work another provider's review, because two models seldom share one
   error. The reviewer is asked four things of each term: whether the
   definition is accurate to the tradition it names; whether each source
   stands on the rung claimed and in that tradition; whether any form
   collides with a common word or another term; and which sources it
   could open and which it could not. Each finding is mended, and the
   term read and sealed again, or answered with its reason. The plan
   settles the route with the Mayor, and prefers one the city reaches
   itself, so that the review costs the operator nothing by hand.
9. **Open the patch, merge, and publish once.** Then send the liaison the
   list for the operator: each term added, with its lineage, source, and
   rung and the pages it now links on; each form added, narrowed, or
   withheld; each present definition changed, and how; the outside
   review's findings and what was done with each; and the gaps.

## The pages that change

In the first patch:

- **`docs/site.md`:** a section on the glossary, which from then on is
  the reference for it: the two shapes of a term, the lineages, what the
  check proves, the seal, the readings, the commands, the helper, and
  the skill.
- **The site's design,**
  [2026-11-25-sigil-library-design.md](2026-11-25-sigil-library-design.md):
  one line, at its passage on the glossary, that `docs/site.md` now
  governs the glossary. The design is otherwise left as it was written.
- **New:** `skills/glossary-pass/`, with `SKILL.md` and
  `references/sources.md`; `tools/glossary-links.sh`; and the tool's code
  with its tests.

In the second:

- **`site/glossary.toml`:** every term in its shape, and its header. The
  header no longer calls the definitions the operator's to change. It
  says that a definition rests on its source, gives the fields, and names
  the skill.
- **`site/glossary-readings.md`:** new, with a reading for every sealed
  term.
- **`docs/new-entry.md`:** the new step, with the later sections
  renumbered and the references to them corrected; the pass's report in
  the closing mail; and a line under what holds for every entry.
- **`docs/site.md`:** its section on the glossary, where it said that a
  term may carry no shape.

## How it is proven

- Each new rule of the check has a made-up glossary that breaks it, as
  the site's design asks of every rule. The seal has its fixed vector,
  the term Tonos above.
- The link helper is tested on small renderings, in both modes and at
  each exit.
- The skill is proven by the once-over. The once-over is done when all of
  these hold:
  - `site check` and `bin/check` pass, with every term in its shape;
  - "Unison is Vyāna Vāyu" links whole to the vāyus' term, whose
    definition gives Vyāna its own line and its source;
  - for each entry and each framing page, every candidate in the table
    links, or the table says why not;
  - every line of the helper's list has been read, and no word links
    where it is not the term;
  - every sourced term is sealed after a fresh reading, on a source
    opened at the passage, and its reading is in the readings' file;
  - the operator has ruled on each present term with no rung found;
  - each finding of the outside review is mended or answered.
- One look is taken at the result as a reader meets it: the review pack's
  stills of the entry with the most new links, wide and narrow. The
  operator decided that the rule of the first use on each page bounds the
  density (2026-12-01), so the look changes nothing by itself. If a passage
  no longer reads as text, that goes to the liaison.

## Non-goals

- The Reflections section, which the operator decided separately on
  2026-11-30.
- Any entry's prose. The pass adds terms and forms, and changes no word
  of an entry.
- The render's rules of linking, and the look of the glossary's page.
- `sigil-craft` and `sigil-workings`.
- The tags.
- A recurring outside review, as one for each Quarter. Until a model of
  another maker runs in the city, each such review costs the operator's
  hands; it belongs to the city's multi-model review when that comes.

## The parts a plan should have

For the first patch:

1. **The tool.** The glossary's new fields, read as optional and held to
   every rule where a term carries any; the closed list of lineages; the
   seal and its vector; the readings' file and the rule that ties a seal
   to a reading; `site seal` and `site sources`; each rule with its
   made-up glossary; and a render to a directory with no cards, for the
   helper.
2. **The link helper,** by its contract, with its tests.
3. **The skill,** with `references/sources.md` seeded from the outside
   review's table.
4. **`docs/site.md`'s section,** and the one line in the site's design.

For the second:

5. **The once-over,** by its nine steps, with the rule that every term
   has a shape switched on in the commit at which the file satisfies it,
   so that every commit passes `bin/check`.
6. **The routine's step** in `docs/new-entry.md`, and the glossary
   file's header.

## Answered from silence

Answers the liaison gave as envoy, or choices the design made, that no
decision, standing decision, or principle of the operator's covers.

- **A family's definition gives each member its own line,** and runs as
  long as that needs. A reader sent from "Vyāna Vāyu" to a list that only
  names Vyāna has not been given its definition, and the operator praised
  terms "carefully defined".
- **What is no rung.** A wiki that anyone may edit or that names no
  author, and an anonymous general encyclopedia, are refused even where
  they are accurate; a named institution or standards body stands; and
  Wikipedia may find a lead and is never cited. "Recognized" and
  "authoritative" in the site's design point to a named author or
  institution standing behind the account.
- **The ladder has two rungs for every lineage and discipline,** and a
  term is sourced in its own tradition. The operator decided that a
  definition's authority is its source in its lineage; that a discipline
  has a primary standard as a tradition has a primary text, and that one
  tradition's source does not stand for another's term, are the outside
  review's refinements, which the liaison took.
- **A source must open at the passage, and the reading quotes it.** A
  landing page, an index, or a borrowed item seals nothing, and a term
  whose only source cannot be opened is a gap.
- **The outside review reaches a body of content, and only the
  once-over's.** The operator's practice gives designs and handovers
  another provider's review; this extends it to the once-over's list of
  terms. It is kept off the entry-by-entry pass, so that no entry depends
  on a second harness being up.
- **A word an entry uses in a sense its source does not give is left
  bare and reported.** It is not linked to a definition that contradicts
  it, and neither the entry nor the definition is bent to the other.
  Where the operator rules the use intended, it is marked in the site's
  voice and linked.
- **The once-over gathers from the entries and the pages that frame
  them:** the home page, the method page, and the Wheel's domains. The
  step for a new entry stays on its entry. A term of art that stands
  only in a definition or the colophon is not gathered, though any new
  form links there too.
- **The 23 definitions that already link a source are read again, and
  may change,** and every present form is audited under the guard, so
  some words that link today may link no longer. Each such change is
  named in the list the operator receives.
- **No present term is removed by default.** A present definition for
  which no rung is found goes to the operator on a short list, and the
  once-over's patch waits for their ruling on each: a source,
  `own = true`, or removal.
- **Two patches, and one publication.** The tool and the skill land
  first and change nothing a reader sees; the once-over lands second and
  goes up whole.
- **What the seal covers.** It leaves out a term's forms; a term of the
  site's own takes none; and no change to a sealed definition is exempt,
  a typo included.
- **The seal is tied to a reading in the repository.** The check asks
  that each sealed term have a reading under its name and seal in
  `site/glossary-readings.md`. The outside review asked for the readings
  in a file; that the check ties the seal to one is the design's own
  addition.
- **The lineages are a closed list.** It is the tags' tradition-level
  values with six disciplines. `philosophy` and `physics` are the
  design's additions to the four disciplines the liaison named, for
  Plato's and Agamben's terms and for the entries' terms of electricity,
  flow, and sound.
- **The skill is not imported as a pack of the city's.** The Mayor
  confirms that the city can import a folder of a rig's own repository,
  pinned to a commit that moves by a city patch. A pinned copy could lag
  the checkout's own, and the skill must change in one patch with the
  check it relies on. This is a choice of how the work is done, and the
  hand's.
