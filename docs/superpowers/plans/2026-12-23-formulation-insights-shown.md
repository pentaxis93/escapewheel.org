# What a formulation finds out reaches the reader: implementation plan

Date: 2026-12-23, written again 2026-12-24

Slug: `formulation-insights-shown`

**Spec:** `docs/superpowers/specs/2026-12-23-formulation-insights-shown-design.md`

A section named below is one of the spec's, which gives every rule. The plan
adds what the tasks must agree on and how each is proved. It holds no finished
code, but for one stylesheet, one page's form, and one passage of a skill,
whose exact form is the point.

**Goal:** a reader on the page of a station, or at a pass, meets what
formulating the workings there has shown, sees what each insight rests on, and
can tell an untested one from one a later casting has borne out.

**Architecture:** one TOML file under `site/insights/` for each insight. The
site tool reads it in `insight.rs`, works out its home and its standing, holds
it to its rules in `site check`, and `insight_page.rs` tells it on the page of
its home, in HTML and in the Markdown twin. A routine carries insights from
the private captures to the records.

## Order and proof

| Part | Waits for | Lands as |
| --- | --- | --- |
| 1. The record and its checks | nothing | one patch |
| 2. The page | part 1 merged | one patch |
| 3. The reference and the routine | part 2 merged | one patch, outside the circle's hours |
| 4. The capture's form | nothing | one patch, outside the circle's hours |
| 5. The carry-over | part 3 merged | two patches, each published |

`bin/check` runs once for each patch, on the head that is merged. A task's own
check is the small one it names. Parts 1 to 4 show a reader nothing new, so
the site need not be published before part 5.

## What holds for every task

- **`main` is as it was at `80e076b1`.** Read the code named before changing
  it, since later work may have moved it.
- **The rules of the repository's `AGENTS.md`** bind each patch: a commit's
  subject is one imperative sentence with no prefix, and no commit or patch
  carries an attribution line, a store's identifier, or anything private.
- **Every station, face, and insight in a test is made up.**
- **A commit to each task**, with its tests.
- **The Map is about to move.** The change of the slug `wheel-architecture`
  gives stations a `slug`, passes a table of their own, and pages addresses
  without numbers. Neither change waits for the other, and nothing here is
  written for the new Map. One function of `insight.rs`, `stands`, reads the
  Map's files, so whichever change lands second mends that function and the
  places in `render.rs` where a page takes its section. No record changes.

## Library

The need was how to build on a model that another change is about to replace,
at the least rework for either. The record holds the two passages that the one
function above rests on (library record, 1 and 2):
`pentaxis93-library: citations/escapewheel.org/2026-12-23-formulation-insights-shown.md`.
The spec's own reading answers the rest. The record lists no corrections.

### Part 1: escapewheel.org, The record and its checks

The site tool reads an insight's record, works out its standing and its home,
and refuses what sections 2.2 to 2.4 and 2.6 refuse. The decision is recorded
in the same patch. No record is in the tree and no page shows one yet, so the
site's pages are unchanged. The next part puts insights on their pages, and
the one after it writes the reference in `docs/site.md`.

**Waits on:** nothing

**Requirements**

1. A page on which two elements have one `id` fails the render.
2. A record of section 2.2's form is read, and its standing is worked out from
   it by section 2.5's rule.
3. Each insight has the home sections 2.3 and 2.4 give it, and a record that
   can have none is refused.
4. `site check` refuses a record for each fault that section 2.6 gives to it.
5. The voice reads an insight's words and the tool's two fixed lines.
6. The decision is recorded as section 4 drafts it.

#### Task 1.1: Refuse an id that stands twice on a page

**Covers:** 1

Spec: `docs/superpowers/specs/2026-12-23-formulation-insights-shown-design.md`,
section 2.6. A section named below is one of the spec's.

Files: `tools/site/src/output.rs`, with its unit tests.

An insight's id becomes an anchor among anchors that other parts of a page
already make. `check_with_offers` reads every tag of every rendered page, so
it is the place that sees them all: name the page and the id where a page
gives one `id` to two elements. The pages of today's site and of the tests'
made-up ones hold none.

Verify: `cargo test -p site --lib output` passes, with a page that repeats an
id refused and one id on two pages allowed.

#### Task 1.2: Read a record and work out its standing

**Covers:** 2

Spec: `docs/superpowers/specs/2026-12-23-formulation-insights-shown-design.md`,
sections 2.2 and 2.5. A section named below is one of the spec's.

Files: new `tools/site/src/insight.rs`, with its unit tests;
`tools/site/src/lib.rs`.

`Record` is section 2.2's file, read by Serde. An unknown key is refused.
`borne_out` is a list of castings, each `by` and `how`, and `not_held`'s
`against` is one of the same type, so `by` and `how` come together or not at
all. `statement`, `text`, `rests`, and `test` are optional in the type, since a
record that did not hold has none of them. `Standing` is `Untested`, `Held`,
or `NotHeld`.

`load(root)` reads every file of `site/insights/` through `source::listing`,
which gives nothing for a tree without the folder. It returns the records by
id and the problems of the files it cannot read. A file is
`<id>.toml`, its id lower-case words joined by hyphens, with no digit.

Verify: `cargo test -p site --lib insight` passes, with each standing, an
unknown key, and a name of each wrong form.

#### Task 1.3: Give each insight the home its stations have

**Covers:** 3

Spec: `docs/superpowers/specs/2026-12-23-formulation-insights-shown-design.md`,
sections 2.3 and 2.4. A section named below is one of the spec's.

Files: `tools/site/src/insight.rs`, `tools/site/src/check.rs`; new
`tools/site/tests/insights.rs`.

Later tasks and part 2 use these names: `Home`, one of `Station(key)`,
`Pass { domain, pass }`, `Domain(slug)`, and `Wheel`, each by its name in
paths; `Insight`, with its `id`, `record`, `home`, and the address of its
home's `page`; `Insights`, all of them by `on` and then by id; and
`check::Checked`'s new field `insights`. `insight::check` takes what `load`
gave and the parts, and `check::check` calls it once the parts and the
entries are read.

`stands` gives each station's key (`Station::anchor()`), its part, its pass's
anchor where its group has a name, and its page (`destination::station_path`).
Nothing else in the file reads the Map's layout. `Part::groups()` gathers the
passes.

A record with no home is refused and left out of `Insights`. The refusals: an
`about` that is empty, or names a station twice, or one that no station or two
stations answer to; and a home that is a station with no page.

The tests' made-up Wheel serves every later task: a hub with an apex of two
stations and a pass of two, one of which has no account; a second domain of
two stations in no group; and faces at each kind of station, three of them at
one, the last of which has Field notes. `common::parts` and
`common::unkept_entry` build it.

Verify: `cargo test -p site --test insights` passes, with each row of section
2.4's table and each refusal above.

#### Task 1.4: Hold a record to its form

**Covers:** 4

Spec: `docs/superpowers/specs/2026-12-23-formulation-insights-shown-design.md`,
sections 2.2 and 2.6. A section named below is one of the spec's.

Files: `tools/site/src/insight.rs`, `tools/site/tests/insights.rs`.

A record that stands has a statement, a text, at least one casting in `rests`,
and a test. One that did not hold has none of these, and no `reworded_after`
and no `borne_out`. `on` is a date alone, by `check::date`.

`destination::validate` holds the statement to plain text of 160 characters.
The other texts hold between one word and 120, 40, or 60, counted by white
space, and are Markdown the site renders (`markdown::render`), which refuses
HTML. Task 2.1 holds them to the rest of the form section 2.2 gives, beside the
page that rests on it.

Verify: `cargo test -p site --test insights` passes, with one table of records
that each break one rule and are refused for it alone, and a sound record that
links to an outside source.

#### Task 1.5: Hold an insight to the castings that can bear it out

**Covers:** 4

Spec: `docs/superpowers/specs/2026-12-23-formulation-insights-shown-design.md`,
section 2.6. A section named below is one of the spec's.

Files: `tools/site/src/insight.rs`, `tools/site/src/check.rs`,
`tools/site/tests/insights.rs`.

Every face a record names, in `rests`, `raised`, `reworded_after`,
`borne_out`, and `against`, is the own face of a published entry
(`Entry::face()`, which a song that answers a face does not have). `rests`
names none twice.

A casting in `borne_out` is refused where it is in `rests`, is `raised` or
`reworded_after`, stands there twice, or was cast before `raised` or
`reworded_after` at the same station. `source::wheel_order`, which
`check::check` already holds, gives a face's station and its place in the
order of casting. The faces apart share one number there and no station, so
their order says nothing here.

A `how` of `wear`, in either place, needs an entry whose shown sections hold
Field notes.

Verify: `cargo test -p site --test insights` passes, with one table of each
refusal, and a reworded record that rests on a casting it was reworded after
and is borne out by a later one, which passes.

#### Task 1.6: Let the voice read an insight's words

**Covers:** 5

Spec: `docs/superpowers/specs/2026-12-23-formulation-insights-shown-design.md`,
sections 2.5 and 2.6. A section named below is one of the spec's.

Files: `tools/site/src/check.rs`, `tools/site/src/insight.rs`,
`tools/site/tests/insights.rs`.

`check::texts()` feeds the voice in `site check` and `site publish`. It gains
each record's statement, as plain text, and its text, its test, and its
`not_held`'s text, as Markdown, each named by its file and key. It gains the
two lines the tool sets on a page, which `insight.rs` holds as constants for
part 2:

- `LEAD`: "The statements below are the Wheel's own, drawn at the making of
  the workings named. Each gives what it rests on and what would test it."
- `BEYOND`: "Insights that reach beyond this station, each told where it
  stands:"

Verify: `cargo test -p site --test insights` passes, with a word the made-up
voice refuses found in each of the four texts, and both lines among those
read.

#### Task 1.7: Record where an insight is shown

**Covers:** 6

Spec: `docs/superpowers/specs/2026-12-23-formulation-insights-shown-design.md`,
section 4. A section named below is one of the spec's.

Files: a new record in `docs/adr/`;
`docs/adr/0013-a-face-of-the-wheel-is-a-sibling-at-its-station-or-has-no-station-yet.md`;
`README.md`.

Write the ADR and the amendment to ADR 0013 from section 4's drafts, dated
2026-12-23. The last record on `main` is 0047: take the next number free on
`main` and on every open patch, and look again before the merge. The record
stands without a link to the spec, which leaves the tree when the change is
done, or to the routine, which part 3 writes.

ADR 0013's Status already names 2026-12-23, for another amendment of that day.
Add this one beside it, and keep every earlier one whole. In the README's
index, add the new row and give ADR 0013's row the date where it lacks it.

Verify: `sh tools/test/test-adr-index.sh` ends `all ok`. Read the exception
against the amendment of 2026-12-05: it changes only where an insight stands.

### Part 2: escapewheel.org, The page

A station's page, a pass's section, a domain's page, and the Wheel's page tell
the insights whose home they are, in HTML and in the twin (sections 2.4 and
2.5). A page with none is byte for byte what it was, but for the stylesheet's
address and, in `llms.txt` and on the search page, those of the search index's
two files. An insight's texts are held to the one form that the page and the
twin tell alike (section 2.2).

**Waits on:** Part 1 merged

**Requirements**

1. Each insight is told once, at its home, in both forms, and pointed to from
   each other station it is about that has a page.
2. A page that shows no insight, and every list of pages, is unchanged, but
   for the addresses of the search index's two files in `llms.txt` and on the
   search page.
3. The section is set by the design system, and its specimen shows it.
4. `site check` refuses an insight's text that is not of section 2.2's form.

#### Task 2.1: Tell each insight on the page of its home

**Covers:** 1, 2, 4

Spec: `docs/superpowers/specs/2026-12-23-formulation-insights-shown-design.md`,
sections 1, 2.2, 2.4, and 2.5. A section named below is one of the spec's.

Files: new `tools/site/src/insight_page.rs`; `tools/site/src/insight.rs`,
`tools/site/src/check.rs`, `tools/site/src/render.rs`,
`tools/site/src/lib.rs`; `tools/site/tests/insights.rs`.

**The check of the texts becomes narrower.** Today `prose`, in `insight.rs`,
holds `text`, `test`, and a `not_held`'s text to their length in words, and
otherwise allows any Markdown the site renders that has no heading, any link
that begins with `/`, `https://`, or `http://`, and, in a `test` and a
`not_held`'s text, anything without a blank line. The lengths stay. The rest
becomes section 2.2's form:

- What the parser finds in a text is on a short list: paragraphs, words,
  emphasis, the breaks between a paragraph's lines, and links. Anything else is
  refused, a forced break with it.
- The paragraphs are counted: one in a `test` and in a `not_held`'s text.
- A link's source is exactly `[words](address)`, with the address as the parser
  gives it between the brackets. This one comparison shuts out every other form
  of link. The address is then one of section 2.2's two kinds, and an address
  on the site's own origin is refused, since a page of the site is given by its
  path. The origin is that of the settings `check::check` reads.
- A definition, `[label]: address`, is refused by a look of its own, since the
  parser takes it out of a text without an event.

A message names the file and the key, what stands there, and what may. No
record is in the tree yet. One row of the tests' sound records links to an
`http://` address, and becomes a refusal.

**The section.** One writer makes it for the page and for its twin, so that the
two cannot come to say different things. For a home with nothing to show it
gives nothing. `check::Checked` has the insights, each with its `home` and its
home's `page`. In `Home`, a station is named by its slug and a pass by its
anchor, and on today's Map every station stands in a pass. The section stands
where section 2.4's table says: in `station_page`, which writes both forms; in
`part_page` and `twin::part`, for a domain and for each pass; and in the
Wheel's page and its twin. A station whose text is a primer lists its workings
in that text, and the site's own list of Workings may be short or absent. The
section follows the text and that list, where there is one, and precedes the
path. This is the section of a station that has one insight that stands, one
that it points to, and one that did not hold:

```html
<section class="insights">
<h2>Insights</h2>
<p>The statements below are the Wheel&#39;s own, …</p>
<h3 id="one-line">A made-up statement.</h3>
<p>Its evidence.</p>
<p>Rests on: <a href="/entries/brine/">Brine</a>.</p>
<p><strong>Held.</strong> Raised at the making of Brine. Borne out by <a href="/entries/moss/">Moss</a> and in the wear of <a href="/entries/lantern/#field-notes">Lantern</a>.</p>
<p>What would test it: A face that differs would go against it.</p>
<p>Insights that reach beyond this station, each told where it stands:</p>
<ul>
<li><a href="/wheel/hub/#one-pair">A wider statement.</a> Untested.</li>
</ul>
<h3>Raised and not held</h3>
<ul>
<li id="one-lost"><p>It was proposed.</p>
<p>Raised at the making of Ember. Gone against in the wear of <a href="/entries/lantern/#field-notes">Lantern</a>.</p>
</li>
</ul>
</section>
```

The twin says the same in Markdown, with `<a id="one-line"></a>` on a line of
its own over the insight's heading, and a line not held as one list item that
opens with its anchor. Inside a pass the headings are one level lower. The
fixed line stands only over an insight that stands or is pointed to.

What must hold:

- The page and the twin tell the same prose and the same links. The form above
  is what makes it so: the twin carries a text as it is written, and `to_twins`
  leads its links, so the writer needs no reading of Markdown of its own.
- The texts go through the page's own `Links`, so that a glossary term's first
  use and its backlink count as an entry's do. This holds on a primer's page
  too, where the primer's own text gets no such link.
- A statement is plain text. The twin escapes it as `station_md` escapes a
  station's name, so cut that loop out as a function both use. A `#` that ends
  a heading in Markdown closes it, and is escaped too.
- The domain's own section stands directly before the passes' index.

What must not break: a page that shows no insight, and the rest of a page that
shows one, stay byte for byte, in both forms. So `to_twins`, `output.rs`, and
the way every other text reaches its twin stay as they are. Two exceptions
follow from what an insight is. A glossary term in one adds its backlink to the
glossary's page, and, where the insight is the page's first use of the term,
takes the link that a later text on that page had. And the search index holds
each page's text, so the addresses of its two files, the index and the script
that reads it, change where `llms.txt` and the search page name them, and
nothing else in either does (section 1).

A fence that a station's, a pass's, or a domain's own text leaves open is
outside this task: none of those texts holds one, and it would take in the
page's own Workings with no insight there.

Verify: `cargo test -p site --test insights` passes, with:

- in the table of records refused for one fault alone, one row for each thing
  caught in its own way: a form that is not on the list, a second paragraph, a
  link that is not exactly `[words](address)`, a definition nothing uses, a
  site address without its last `/`, one on the site's own origin, and one to
  `http://`;
- a sound record told the same in both forms, whose evidence has several
  paragraphs, a link to an outside source, and a link to a page of the site
  with a fragment, its words with emphasis and broken over a line; and the same
  link to the site in a line not held. In the twin each leads to the page's
  twin;
- the station's section above whole in both forms, the place of the section at
  each other kind of home in both, each standing line of section 2.5, and a
  station with no page;
- a term linked, and its backlink read in the term's own entry in the
  glossary, since the foot of every page links the domains;
- a broken `/library/` link in an insight failing the render.

On `common::chords`' Wheel, a render without records and one with records that
use no glossary term are compared file by file. Only the pages that show an
insight differ, with the index, its script, and the list of assets.
`sitemap.xml`, `feed.xml`, and the Statistics page are among the files compared
as they are. `llms.txt` and the search page are compared exactly, once the two
addresses are set aside in them, and those addresses are set aside in no other
page. Share renders between these tests, since each takes seconds. `cargo test
-p site --test render` still passes.

#### Task 2.2: Set the section in the design

**Covers:** 3

Spec: `docs/superpowers/specs/2026-12-23-formulation-insights-shown-design.md`,
section 2.5. A section named below is one of the spec's.

Files: new `design/components/71-insights.css`;
`design/specimen/specimen.html`; `design/README.md`.

```css
/* The insights of a page: what formulating the workings has shown of the
   Wheel's structure, at the text's measure. The headings step down with the
   place the section stands in, and a statement arrived at by its link shows
   which it is. */
.insights { max-width: calc(var(--measure-text) * 1ch); margin-top: var(--space-12); }
.pass > .insights { margin-top: var(--space-8); }
.insights p { margin: 0 0 var(--space-4); text-wrap: pretty; }
.insights :is(h2, h3, h4) { margin: 0 0 var(--space-3); scroll-margin-top: var(--space-6); text-wrap: balance; }
.insights h2 { font: var(--font-weight-bold) var(--type-part)/1.2 var(--font-text); }
.insights h3 { font: var(--font-weight-bold) var(--type-lead)/1.3 var(--font-text); }
.insights h4 { font: var(--font-weight-bold) var(--type-body)/1.4 var(--font-text); }
.insights > :is(h3, h4):not(:first-child) { margin-top: var(--space-8); }
.insights ul { margin: 0; padding-left: var(--space-6); }
.insights li { margin-bottom: var(--space-3); scroll-margin-top: var(--space-6); }
.insights li p { margin-bottom: var(--space-1); }
.insights :is(h3, h4, li):target { color: var(--color-accent); }
```

The specimen gains a section with a statement that is held, one told
elsewhere, and one that did not hold, in task 2.1's form. The component's
sentence joins the others in the row for `components/` of `design/README.md`.

Verify: render the preview and look at `/design/` in both themes, wide and at
390 px. The headings step down, and nothing overflows.

### Part 3: escapewheel.org, The reference and the routine

`docs/site.md` says what a record is and what the tool does with it.
`docs/insights.md` is the routine of section 2.7, and the entry routine calls
for it. The routine's one tool comes with it. The part changes a file under
`craft/`, so it merges outside the circle's
hours, which the Mayor keeps.

**Waits on:** Part 2 merged

**Requirements**

1. `docs/site.md` tells a writer of a record every rule the tool holds, and
   nothing the tool does not do.
2. A hand that never saw the spec can run the pass from `docs/insights.md`.
3. The entry routine and the glossary pass reach the insights.

#### Task 3.1: List the words a record shares with a private file

**Covers:** 2

Spec: `docs/superpowers/specs/2026-12-23-formulation-insights-shown-design.md`,
section 2.7. A section named below is one of the spec's.

Files: `tools/site/src/insight.rs`, with its unit tests;
`tools/site/src/main.rs`; `docs/site.md`, where the tool's commands are listed.

`target/bin/site crossing <record> <private file>...` prints each run of eight
or more words that the record's file shares with a private file, with the
private file's path. Published words cannot be called back, and this finds
copied ones that a reader can miss. It advises that reader and decides
nothing, so it succeeds whether or not it lists a run, and fails only where it
cannot read a file.

Read each file with the Markdown parser the tool already has, the record's file
whole, with no reading of its keys. Compare the words of the text, code, and
HTML it gives, as it gives them, in lower case and without punctuation. A
link's words count, and only what the parser reports apart from them as its
destination or title does not. HTML is not read further. Runs that overlap are
printed as one where both files have them as one. About 40 lines do it, tests
apart, with no new dependency.

The output holds a private file's words. The command writes no file, and its
help says that what it prints stays on the host.

Verify: `cargo test -p site --lib insight` passes, on made-up words: a run of
eight through another case, emphasis, and a link, a run of seven that is not
listed, and a file that cannot be read.

#### Task 3.2: Write the reference

**Covers:** 1

Spec: `docs/superpowers/specs/2026-12-23-formulation-insights-shown-design.md`,
sections 2.2 to 2.6 and 4. A section named below is one of the spec's.

Files: `docs/site.md`, `README.md`.

After the section on a station's faces, add `### The insights`, in about 55
lines: one commented TOML example, as **Claims** has it, the table that did
not hold, the standing, the homes, and what `site check` and the render
refuse. Reword the sentence that no source says how one face of a station
stands to another, as section 4 gives it. Under **Claims**, after "A claim
names no other destination", add that a claim and an insight do not say one
sentence twice, and that the insights pass makes the comparison. In the
README, the row for `site/` names `site/insights/`.

Verify: read each limit and refusal the section states against `insight.rs`
and `output.rs`, and follow each link.

#### Task 3.3: Write the routine

**Covers:** 2, 3

Spec: `docs/superpowers/specs/2026-12-23-formulation-insights-shown-design.md`,
sections 2.6 to 2.8. A section named below is one of the spec's.

Files: new `docs/insights.md`; `docs/new-entry.md`; `README.md`;
`craft/glossary/glossary-pass/SKILL.md`.

`docs/insights.md` is section 2.7 as steps a hand runs, in about 160 lines. It
points to `docs/site.md` for the record and does not repeat it. Beyond the
spec it gives:

- **The intake.** A sparse clone of `sigil-workings`, made as
  [`docs/new-entry.md`](../../new-entry.md) makes its own, in a private
  scratch directory outside every repository, of `formulation-insights.*` in
  each working's folder and of `research/`, and nothing else. The list of the
  folders' names shows which are the station's.
- **What stays private.** A raw insight is named, in a mail to the liaison or
  the Mayor, by its file and its place in it. A record's wording is private
  until the second reader has passed it, so it is rendered to the scratch
  directory and never by `site preview`, which serves other devices. What
  `site crossing` prints stays there too.
- **The second reader's questions**, about eight, from section 2.6's list,
  section 2.8, and what bore out a reworded record, with the voice reference
  named once. The reader is given what `site crossing` listed, for each record
  written or changed, against every private file the pass read.
- **A small example of a ledger.** The ledgers are pushed after the merge and
  outside the circle's hours, since a circle pushes to the same branch.
- **After a change to an entry**, and **when the Map moves**, as section 2.7
  has them, with the search that finds the records naming a face.

In `docs/new-entry.md`, the live notice of step 9 names the pass as due for
the casting; the two routines for a published entry, its correction and its
pass against the voice, read again the insights that rest on it; and the rule
that the entry alone is edited lets that change edit those records. The
README names the routine beside the entry's. The glossary pass's search for a
bare word takes in `site/insights/`.

Verify: `python3 craft/bin/check` passes. Read the routine as a hand that has
only the page: each step can be done from it, and each link lands.

### Part 4: escapewheel.org, The capture's form

A circle's closing gives each raw insight what a pass needs of it. The next
circle's capture is the better for it, so this waits for no other part. It
merges outside the circle's hours.

**Waits on:** nothing

**Requirements**

1. Each raw insight closes with what it is about, what it rests on, what would
   test it, and what it did to an insight already shown.

#### Task 4.1: Have a circle's closing give what a pass needs

**Covers:** 1

Spec: `docs/superpowers/specs/2026-12-23-formulation-insights-shown-design.md`,
section 5. A section named below is one of the spec's.

Files: `craft/skills/circle-closing/SKILL.md`; `craft/docs/workflows.md`.

Under **Formulation insights**, after the sentence that ends "the reasoning
that brought it out.":

```markdown
Close each insight with four lines, which the city reads when it carries a
reader's insights to the site:

- **About:** the station or stations it speaks of, or the pass, by name.
- **Rests on:** each casting it draws on, by its face.
- **Would test it:** what a later casting would have to show to go against
  it.
- **Already shown:** where this formulation bore out, sharpened, or went
  against an insight the site shows, which of the three it did, and that
  insight's id, which is its anchor on its page.

Take each from the thread, and write `not said` where the thread leaves one
open.
```

The paragraph then goes on as it does today. A formulation that closed with no
lock writes its capture by the same section, so the lines reach it too. In
`craft/docs/workflows.md`, **The closing** says that each insight closes with
the four lines the city's insights pass reads.

Verify: `python3 craft/bin/check` passes. Read the section as a closing circle
would: each line can be answered from the thread, or with `not said`.

### Part 5: escapewheel.org, The carry-over

The insights kept so far reach the site by the routine, in two patches, each
published. It is a hand's work on the host that holds the private repository,
and is not slung: its records come from private files, and everything the
routine keeps private stays out of the patches, the commits, and the beads.

**Waits on:** Part 3 merged

**Requirements**

1. The approved specimen's insights are live in their approved words.
2. Every raw insight kept so far has a ledger line, and each that is a
   reader's, and rests on published castings alone, is live.

#### Task 5.1: Carry over the specimen's insights

**Covers:** 1

Spec: `docs/superpowers/specs/2026-12-23-formulation-insights-shown-design.md`,
sections 2.7 and 2.9. A section named below is one of the spec's.

The charge names the specimen's place on this host. Each insight it sets out
in full, at its station and at its pass, becomes a record under the id its
accounting gives, in the specimen's words. Two things differ by form: a link
to the glossary takes the page's address and not the twin's, and a test opens
with a capital.

Read each sentence about a casting against that casting's entry as it stands,
since most entries' Field notes were written again after the approval. A
sentence an entry no longer bears out goes to the liaison before it changes.
Where the glossary marks a word the text does not mean as a term, ask the
liaison too, since the wording is approved. Then the routine from its check
on. This run is the routine's trial: mend `docs/insights.md` in the same patch
where it was wrong or unclear.

Verify: `target/bin/site check` passes. The live station's page, its pass's
section, each station that points to them, and their twins say what the
specimen says. The ledgers hold its accounting.

#### Task 5.2: Carry over the other stations' insights

**Covers:** 2

Spec: `docs/superpowers/specs/2026-12-23-formulation-insights-shown-design.md`,
section 2.7. A section named below is one of the spec's.

Run the routine once for every other capture and for `research/`, together:
the stations of one pass share a home, and are sorted best side by side. A
station with no capture has nothing to carry. The second reader reads every
record beside its private source before the patch is published. Read the stations' faces from
`site/wheel/0-hub.toml` on the day.

Verify: `target/bin/site check` passes. Every raw insight in every capture has
a ledger line. The live pages show each new insight at its home, and the
report has gone to the liaison.

## When the change is complete

Section 6 says what must be true. The first pass after a newly published
casting reports to the liaison as the routine's first run in the ordinary
course.

## The reviews

- **2026-12-23, gpt-6.2-sol**, of the plan's first form, which held finished
  code. What it found in the rules is in the spec and the tasks above: a
  casting the present words were written after cannot bear them out, a `#`
  that ends a heading in a twin, and a wear that went against an insight
  linked to its Field notes.
- **2026-12-24, gemini-4-neon-high**, at `80e076b1`, on whether each piece
  deserves to exist. The plan is written again to it, by the Mayor's
  decisions and the liaison's answer in section 1 of the spec.
