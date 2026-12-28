---
name: glossary-pass
description: Use when an entry of escapewheel.org has been written and its facts of form checked, when the once-over runs over what is published, when a claim that takes from a tradition is written or changed on any destination, or when site check refuses a glossary term changed after its reading, to find the terms of art, source each in its own lineage, write their claims and lenses, have them read, seal them, and confirm what now links.
---

# The glossary pass

The site is written in exact terms: a tradition's own word for a thing, a
watchmaker's, a physiologist's. Its glossary defines them, and the render
links the first use of each on every page to its definition, which leads on
to a source in the term's own lineage. The glossary pass keeps that chain
whole. For an entry it finds the terms of art the entry uses and the render
leaves bare, gives each a definition that says what a source in its lineage
says, has a second reader check the definition against that source, and
confirms from the rendered site what now links. It also writes what a
tradition says that a destination can take up, as claims on its terms and as
the lenses those claims share, and it has each destination claim that takes
from a tradition read before that claim is published.

Two rules govern what goes up: no term of a lineage or a discipline without a
source, and no definition, claim, or lens before a second reader has checked
it against its source. escapewheel.org's history is public, so a wrong
account of a tradition, published under its source's name, cannot be revised
away. The build holds the shape and the seals (`target/bin/site check`
refuses a term that breaks them), and this skill is the work that satisfies
them.

The steps serve one entry. The once-over runs the same steps over all that is
published. [Where the step runs](#where-the-step-runs) says how each reaches
them.

The craft keeps this skill, its one copy, at
`craft/glossary/glossary-pass/SKILL.md` in escapewheel.org, and a session
reads it from that repository's checkout. The pass works on that checkout.
Every path and command below is that repository's, run from its root,
save `sources.md`, which is this skill's own.

## The decision it rests on

A glossary definition of a term of a lineage or a discipline rests on a
source in that term's own lineage, and links to it. The definition says only
what its source says; a sentence of the site's own says so in the site's
voice. A definition is not changed at will, by the operator or by a session:
a change to it rests on its source again. A coinage of the site's own has no
outside source, and says that it is the site's own.

The operator decided this on 2026-11-30, when the glossary pass was designed:
a definition's authority is its source in its lineage, not the operator.
Reason (theirs): a definition's authority is its source, and the glossary's
value rests on it. The same day they decided that the glossary and its
cross-links are among the site's greatest values, since the linking
multiplies the site's value. escapewheel.org recorded the decision as its
ADR 0007 until 2026-12-08; the decision is now recorded here, with the
procedure, in this repository. Its history keeps the earlier record.

## What a candidate is

A candidate is a term of art that the entry uses and the render leaves bare
at every use on the page (a use after the page's first link of a term is bare
by rule): a word or phrase with an exact sense in a tradition, in
horology, in a science or in grammar, or in the site's own method. A term
of a lineage listed in `site/glossary.ignore` reads bare. Keep the remaining
candidates in a table with their lineage, the forms exactly as the entry
writes them, and the sections that use them. Mark a lineage as unknown when
it still needs to be established.

Not candidates:

- a working's bare name and a face's name, which the Wheel links;
- the words of a statement of intent, which stays bare;
- a proper name that is no term, as a typeface's;
- any word of the Morphology, `crafting.md`, which the entry keeps in its
  source and no page shows (the operator's decision of 2026-12-16), so the
  glossary has no use of it to link.

Both reductions supply candidates where the Method page and the shown
sections name them: the counts of Spare Direct and the letter wheel's
clauses, positions, and stated rules. Their method names are the site's
own terms; `Spare Direct, letter wheel` is one full name, not a use of
Spare Direct followed by another term. A bare `mark` is withheld because
it also names ordinary marks and the site's logo; the Method page defines
the reduction's mark in context. The whole page has one first-use count.

## The two shapes of a term

A term keeps `name`, `forms`, and `definition` in `site/glossary.toml`, and
takes one of two shapes.

One of the site's own coinages says so. The site's own tools, as wff_web and
the Escape Wheel, are of this shape. It takes no seal: no source's name stands
over it, the method and the Wheel's own files are its authority, and the
site's own copy stays plain to edit.

```toml
[[term]]
name = "Carrier seal"
forms = ["carrier seal", "Carrier Seal"]
definition = "The seal at the center of a dial that carries the working's compressed statement."
own = true
```

A term of a lineage or a discipline names its lineage, records each source its
definition rests on, and carries a seal. This example is the seal's fixed test
vector; its definition is cut short and its place is set for the vector alone,
and the once-over gives the term its true ones:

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

- `lineage` is the tradition or the discipline, from the closed list below.
- `cite` says what is cited, as a reader would cite it.
- `url` is the address at which the source can be opened: the passage's own
  page, or a text that can be fetched whole. Every source has one (see
  [A source the reader can open](#a-source-the-reader-can-open)).
- `at` is the place in the source that the definition rests on. It is where
  the second reader looks. Two sources may share an address and differ in
  their place.
- `rung` is the source's rung on [the ladder](#the-ladder-of-sources): 1 or 2.
- `sealed` is the term's seal, written once its reading has passed (step 6).

A term that gives a lineage's account and also the site's own use of the word,
as the prayer wheel's does, takes the second shape. Its definition keeps the
two apart: the lineage's account in sentences its sources support, and the
site's own use in sentences that say so in the site's voice ("Here the term
names…").

### The lineages

`lineage` is one of a closed list, which the check holds, so that a
misspelling cannot make a lineage of its own.

- **The traditions:** `alchemy`, `ayurveda`, `buddhism`, `chaos-magic`,
  `daoism`, `hermetic-qabalah`, `hermeticism`, `kabbalah`,
  `kashmir-shaivism`, `spare`, `stoicism`, `sufism`, `tantra`, `thelema`,
  `vedanta`, `yoga`.
- **The disciplines:** `astronomy`, `computing`, `grammar`, `horology`,
  `mathematics`, `music`, `philosophy`, `physics`, `physiology`, `prosody`.

A person takes their tradition: Austin Osman Spare's term is `spare`. A patch
whose term needs a lineage the list lacks adds it to the list in the same
patch, so the list is closed against error and open to growth.

Where the lineages stand: the list is the check's, and `docs/site.md` is the
reference for the glossary's file. What each lineage's terms already rest on
is not written anywhere else. Ask the file, with `target/bin/site sources`
(all of its sources, by lineage) or `target/bin/site sources <lineage>`.

## Claims and lenses

A term may carry claims that destinations can take up, each with the lenses
its source's passage states, and `site/lenses.toml` holds the lenses.
`docs/site.md` gives both shapes, under "A term" and "The lenses".

A statement of a tradition that more than one destination could take up has
its first home here: it is written on a sealed term before any destination
takes it. A session adds a lens when a claim of a sealed term states it and
the second reader passes its line, in the same patch as that claim. The
operator sees every addition in the lens report (`target/bin/site lenses`)
and rules on a contested one.

## The ladder of sources

A source stands on one of two rungs, whatever its lineage or discipline:

1. **The primary account.** For a tradition: its primary text in a recognized
   translation, or a genuine living lineage's or teacher's own account, where
   one exists. For a discipline: its primary standard, as a standards body's
   or a maker's own documentation. An author's own published writing is a
   primary text for the author's own concepts, whatever its medium, as Gordon
   White's Rune Soup is for his.
2. **A recognized scholarly reference,** as the Stanford Encyclopedia of
   Philosophy and Nyanatiloka's *Buddhist Dictionary*.

The first rung is preferred.

**A term is sourced in its own tradition.** A source from one tradition does
not stand for another's term: not the Jewish Kabbalah for a term of Hermetic
Qabalah, not a yogic text for a Pāli term, not Jung for the alchemy of the
laboratories. A source is also named for what it is: Sivananda's account of
the vāyus is twentieth-century Vedānta, and a definition that rests on it does
not present it as classical Sāṃkhya-Yoga.

**What is no rung.** A wiki that anyone may edit or that names no author, and
an anonymous general encyclopedia; a commercial or promotional page; a blog
with no standing in the lineage; anything machine-written. A named institution
or standards body stands: the Fondation de la Haute Horlogerie, ISO, the
Oxford English Dictionary, the National Center for Biotechnology Information,
Android Developers. Wikipedia may lead a session to a source and is never
cited.

### A source the reader can open

A definition is sealed only on a source the second reader can open at the
place given: a link that leads to the passage's own page, or a text that can
be fetched whole. A landing page, a book's index, a download page that is not
the text, and an item that can only be borrowed are not such a source. A term
whose only source cannot be opened is not sealed, and is reported as a gap. A
print locus may still be named in a definition's prose where an opened source
itself reports it, as the Internet Encyclopedia of Philosophy reports Galen's
passage on Chrysippus.

A term of a lineage or a discipline for which no rung is found is not written.
It is reported as a gap, the liaison brings it to the operator, and until then
the word reads bare.

`sources.md`, beside this file, holds what the glossary's file cannot: what
is no rung, and the standing of sources judged and not cited. Its entries are
leads to verify, and no authority by itself: a source stands on a rung only when a
session has opened it and found the term.

### The Wheel's shelves

`site/copy/library.md` lists the shelves of escapewheel.org's library, and
each text held has its record in `library/texts/<text>/text.toml` and its
checked words in `text.md` beside it. A held passage that names the term, from
the term's own tradition, is read first. Its edition and place go into the
source's `cite` and `at`, and the source meets the same tests as any other: an
`https` address at which [the reader can open](#a-source-the-reader-can-open)
that edition at the passage, its lineage, and its rung.

A shelf may name a work and hold none of its words, or a text may hold less
than the term needs, as its `held` says. The edition that the shelf or the
record names then guides the search to a source the reader can open. While a
shelf is being prepared, formulation, casting, and the pass go on with the
sources at hand.

## The steps

1. **Gather.** Read every section the entry's page shows, and list what it links now
   with the link helper: `sh tools/glossary-links.sh list <page>`, the page
   as `/entries/unison/`. Read `site/glossary.ignore` and make the table
   of [candidates](#what-a-candidate-is). Set beside it what the entry's
   claims ask of the glossary: the statements its `takes` claims rest on, and
   the candidates its placement names, each a `concept`, a `lens`, or a
   `split`.

2. **Sort.** Each candidate is one of three cases:
   - an existing term lacks the form written, and the form is added;
   - it is a member of a family, and the member's full lineage name becomes a
     form of the family's term (see
     [A family and its members](#a-family-and-its-members));
   - it is a new term.

3. **Choose the forms.** A form is what an entry writes, case, marks, and
   hyphen and all, with the plain form where an entry may write it so. The
   operator's guard applies: a word that is also common English takes only its
   technical phrase. The test is made on the site and not in the head. Search
   `entries/`, `site/copy/`, `site/insights/`, and `site/wheel/` for the bare
   word, read each place it stands, and keep the bare form only where every use
   is the term.
   No form is a working's bare name, since the term would then take that
   name's links from the Wheel.

4. **Find the source.** Ask the file what the lineage's terms already rest on:
   `target/bin/site sources <lineage>`. Read `sources.md` for what
   was judged before. Look on [the Wheel's shelves](#the-wheels-shelves), and
   in the operator's reference library, in case it has come to hold the
   lineage. Then search. Take the highest rung, in the term's own tradition,
   that names the term and can be opened at the passage. Record what it
   cites, its address, the place, and the rung. Where none is found, the term
   is a gap.

5. **Write the definition.** Keep the glossary's form. For a word of another
   language: the language and the literal sense, then the tradition, then what
   the thing is, with the source woven into the sentence and linked. One to
   four sentences; a family's definition, which gives each member a line, runs
   as long as its members need. The definition says only what its source says.
   Where the site uses a term in its own way, a sentence of its own says so in
   the site's voice, so that a reader, and the second reader, can tell the
   lineage's account from the site's; a likeness the site draws between two
   traditions is such a sentence. A term of the site's own is written from the
   method page, the Wheel's files, and the entries' use. The register is the
   site's: American, erudite, in the scholarly transliteration, with marks the
   site's fonts can set. Then write the term's
   [claims](#claims-and-lenses), one for each statement of its sources that a
   destination takes up, and add to `site/lenses.toml` a lens that a claim
   states and the file lacks.

6. **Have it read.** [The second reader](#the-second-reader) checks each
   definition, claim, and lens. Only when a sourced term passes is its reading
   written into `site/glossary-readings.md` and its seal into the glossary's.
   Print the seal with `target/bin/site seal <name>`; it fails for a name the
   glossary lacks, for a term of the site's own, and for a claim on a lens
   the lenses' file lacks. Then have the destinations'
   [`takes` claims](#the-takes-claims) read.

7. **Read the links.** Run `sh tools/glossary-links.sh diff` and read every
   line: each link made or unmade, on every page of the site. A link made
   where the word is not the term narrows the form, by the guard. Each
   candidate of the table now links, or the table says why not: it stands in a
   heading or a block quote, it is the entry's own working, its term is still
   to come, or its form is withheld (see
   [The report and its gaps](#the-report-and-its-gaps)).

8. **Patch what is read.** Only a term that is sealed, or the site's own and
   read, goes into the file, with its claims and their lenses; a `takes` claim
   goes to its destination once it has passed its reading. What is still unread
   stays out and follows as a quick revision.

9. **Report.** See [The report and its gaps](#the-report-and-its-gaps).

### The link helper

`tools/glossary-links.sh` has two modes. `list [<page>]` renders the working
tree and prints every term link on it, or those of one page. `diff` renders
the working tree and what it is compared with, and prints each term link made
or unmade; it compares with the commit at `HEAD` unless told otherwise:
`--against <commit>` names another commit, `--published` the published site,
and `--rendering <dir>` a rendering already made.

A line holds four things, separated by tabs: the page's path; the section; the
words linked; and the address they lead to. In `diff`, a line opens with `+`
for a link made and `-` for a link unmade. A term link is every link the
render makes from a form or a name, so the list shows a glossary term's links,
a working's, and an entry's alike, and shows where a new form has taken a link
from a name.

It exits 0 when it has listed, or compared and found no link changed; 1 when
links differ; and 2 when it cannot run: a render refused, a commit not found,
or `--published` asked where the `pages` branch cannot be had from the
repository's seed. Read the lines it prints, and take no meaning from the exit
status alone.

## A family and its members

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

A member that needs more than its family's line can hold, or a claim of its
own, takes a term of its own, case by case: a split, with the member's own
source, reading, and seal. The member's forms move to the new term, since a
form belongs to one term, and the family's term keeps its name and its
anchor. A term added to ground a lens goes through the same source, reading,
and seal checks. The patch for either names every page on which a link's
target changes, from `sh tools/glossary-links.sh diff` against the prior
rendering.

## No change to a sealed definition is exempt

A later change to a definition, whoever makes it, runs steps 4 to 9 for that
term. The seal is what sends them here. A corrected typo is no exemption: a
small change is one short reading, and an exemption for small changes is the
door the seal exists to close. The seal covers the term's name, definition,
lineage, sources, and claims with their lenses (`docs/site.md` gives the
bytes). The forms are left out, since a form changes where a term links and
not what the term says, and the link helper guards that. Adding a form asks
no second reading.

So a claim added or changed, or a lens's `line` changed, sends each term that
carries it to be read again. Where that is all that changed, the reading
gives fresh verdicts on the term's claims and their lenses, and carries the
definition's verdicts forward while the definition and its sources are
identical.

When `site check` refuses a term as changed after its reading, it names the
term and sends you here. It does not print the seal that would pass.

The seal is a tripwire and no proof. A session can print a seal, write it, and
write a reading it never made. Do not. The reading's quoted words are there to
make a false seal cost more than a command.

## The second reader

The session that wrote a definition never passes it. The context that misread
a source is the one that would confirm the reading, and that is the failure
the check exists to catch.

Start a session or subagent with a fresh context for the reading. For each
term give it only the name, the definition, the claims with each lens they
name and that lens's kind and line, and the sources as the file records them,
with this brief, as written:

```text
You are the second reader of a glossary term for escapewheel.org.
You did not write it. For the term below you have its name, its
definition, its claims with each claim's lenses (each lens with its
kind and its one-line meaning), and its sources as the glossary records
them: what each cites, its address, the place in it, and its rung.

Open each source at its address and find the place given. Then, for
each sentence of the definition and of each claim, return one verdict.
A claim of a term with a lineage states only what the term's sources
say, so its sentences are SUPPORTED or UNSUPPORTED, never OWN:
- SUPPORTED: the source says this. Quote a short run of the source's
  own words, exactly, from the passage you read.
- OWN: this is the site's own statement, and the prose marks it so
  ("Here the term names…").
- UNSUPPORTED: the source does not say this. Say what it says instead,
  if anything.

Then answer, for each source: did the address open at the passage?
Does the passage name the term? Is the source of the term's own
tradition (not another tradition's account of it)? Does it stand on
the rung claimed (1: the primary account; 2: a recognized scholarly
reference)? A wiki anyone may edit, an anonymous encyclopedia, a
commercial page, a blog with no standing, or anything machine-written
stands on no rung.

For each lens on each claim, answer two questions. Does the passage
state what the lens's line names? Quote the words that do. Is the line
literal: does it name a concrete act, a bodily seat, or a concrete
figure or object that a reader can point at in the passage?

Pass the term only if every sentence of the definition is SUPPORTED or
OWN, every sentence of a claim is SUPPORTED, every lens is stated and
literal, and every source opened at its passage, names the
term, is of its tradition, and stands on its rung. Where only claims or
lenses are put to you, give verdicts on those.
```

A sentence that is not marked as the site's own and that the source does not
support is refused, whatever its kind: a likeness, an etymology, a bridge to
another tradition. It is cut, marked as the site's own, or sourced again, and
the definition is read again. A term of the site's own is checked against the
method page, the Wheel's files, and the entries.

A lens the reader refuses, or one that the session and its reader disagree
on, is contested: its claim goes up without it, and the report names it for
the liaison to bring to the operator.

A passed reading is written into `site/glossary-readings.md` under the term's
name and seal. When a term is read again, its reading there is replaced; the
history of escapewheel.org keeps the earlier one.

### The reading's form

`site/glossary-readings.md` holds, under each heading:

```markdown
## <name> (<seal>)

Read on <date> by <a fresh session or subagent, and its model>.

- <source 1's cite>, at <place>: opened at the passage; names the
  term; of its tradition; rung <n>.

1. "<the definition's first sentence>": supported. "<the source's
   words>"
2. "<the second sentence>": the site's own, marked so.

Claim 1, "<the claim's text>": supported. "<the source's words>"
- `<lens id>`: stated, and literal. "<the source's words>"
```

### The `takes` claims

A destination's claim with `stance = "takes"` is what reaches the pages, and
it has no seal, so it is read before its patch: an entry's here, at the
sealing, and a station's, a domain's, or an essay's in the pass that writes
it. A change to a published one's `text` or `terms` reads it again. Give a
fresh reader each claim's text, the definitions and sealed claims of the
terms it names, and its own source where it gives one, with the passage of a
print source where the session can open it, and this brief, as written:

```text
You are the second reader of claims for escapewheel.org. You did not
write them. Each claim below says that a page takes something from a
tradition or a cited text. For each you have its text, the definitions
and sealed claims of the terms it names, and its own source where it
gives one.

For each sentence of each claim, return one verdict:
- SUPPORTED: the definitions, the sealed claims, or the cited source say
  this. Quote the words that do, exactly; for a source in print, name
  its place and quote nothing from it.
- UNSUPPORTED: they do not say this, or you have not seen what would.
  Say what they say instead, if anything.

Pass a claim only if every sentence is SUPPORTED.
```

A sentence refused is cut, or sourced again, or moved to an `extends` claim
with `own = true`, which says that the Wheel asserts it; a changed claim is
read again. The verdicts stay with the pass's report; the
readings' file holds the glossary's terms. The report is public, so it gives
a print source by its cite and place, and the passage stays with the
session that read it.

## The report and its gaps

The report goes into the patch's description and into the routine's closing
mail to the liaison:

- each term added, with its lineage, source, and rung;
- each form added to an existing term;
- each family's definition changed;
- each claim added or changed, and each lens newly grounded, with its block of
  `target/bin/site lenses <id>`;
- the pages on which a link's target changes, where a term was split or added
  to ground a lens;
- each `takes` claim, with its verdict;
- each term or claim still to follow;
- for a term of a tradition, each shelf, work, or passage that
  [the library](#the-wheels-shelves) lacked;
- the gaps.

A gap is one of six things: a term with no rung found; a term whose only
source cannot be opened at the passage; a mark the site's fonts cannot set; a
word the entry uses in a sense its source does not give; a candidate the
session could not classify; a lens that no source yet states, or that is
contested. The liaison brings the gaps to the operator. A destination's
candidate that waits is also queued once in `site/concept-gaps.toml`, with
its `kind` and the destination's public path: an entry's by the entry
routine that runs this pass, and any other destination's by the pass.

**A word used against its source is left bare.** The pass does not link an
entry's word to a definition that contradicts the entry's use of it, and it
bends neither to the other: the definition says what the source says, and the
entry's prose is not the pass's to change. The render links a form wherever it
stands, so the form that would link that use is withheld, and the report says
which entries that leaves bare. Where the operator rules that the use is the
site's own and intended, the definition gains a sentence in the site's voice
that says so, and the form links.

## Where the step runs

The step is `docs/new-entry.md`'s step 7, "The glossary pass": after the
facts of form are checked against the face's code, since that check may still
rewrite a sentence, and before the checks and the look, run this skill on the
entry. The once-over runs the same steps over what is already published.

The gathering and the research may begin as soon as the draft is taken from the
working's folder, in the wait for the sealing. The sealing is the operator's
word to publish, and the pass adds no gate to it. An entry goes up at the
sealing with every term that is read by then. A term still unread follows as a
quick revision, and the routine's closing mail names it. No definition goes up
before its reading, since a wrong account under a source's name cannot be
revised out of a public history. For a while such an entry reads with that word
bare.

The step stays on its entry. It gathers nothing from the site's other pages.
A pass that writes claims on a station, a domain, or an essay runs the same
reading over them before its patch.
