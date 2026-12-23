# Working Placement Implementation Plan

> **For agentic workers:** Use superpowers:executing-plans for the tasks
> in order, or superpowers:subagent-driven-development for the readings
> a task gives a fresh context. Steps use checkbox (`- [ ]`) syntax. Read
> this plan on escapewheel.org's `main` with the approved design. A task
> brief can travel alone, so the paragraphs under each step carry its
> instructions.

**Goal:** Make the placing of each working part of its crafting, so that
a working reaches the site with its line, summary, concepts, and images
already made by the circle.

**Architecture:** One new reference of `archetypal-invocation` holds the
rule. The formulation finds the placement's ground from a reading of the
graph and writes it to the working's private notes. The build's act
completes the placement at gathering and saves `entry/placement.toml`,
which the intake already carries. The entry routine carries the file into
`entry.toml`, checks it, and makes the placement only where a draft holds
none. The site's program does not change.

**Tech Stack:** Markdown for the craft and the documents, and TOML for
the placement's file. The change writes no program. Under
[ADR 0002](../../adr/0002-machinery-built-for-escapewheel-org-is-written-in-rust.md)
and weforge-commons ADR 0014 (`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`,
`docs/adr/0014-weforge-writes-its-programs-in-rust.md`), a program would
be Rust, and the circle builds nothing in its checkout. So the circle
reads the site's TOML sources whole with `tail`, and the glossary's
single-line keys with `grep`: standard tools glued in shell, with no
logic of their own. The existing `target/bin/site` checks every file
the trial writes. The trial runs on the city's Gemini harness, `agy`.

---

Slug: `working-placement`

Home: escapewheel.org

Date: 2026-12-16

**Spec:** `docs/superpowers/specs/2026-12-16-working-placement-design.md`

## Order and time

The [design](../specs/2026-12-16-working-placement-design.md) approved on
December 16 governs both parts. Each part lands outside the circle's
hours, which run from 05:30 UTC until the liaison's mail that the day's
circle has closed. The Mayor keeps the hours and confirms the close.

| Stage | Part | Start and finish |
| --- | --- | --- |
| 1 | 1, sigil-workings | A hand works privately in a scratch clone and merges outside the circle's hours. |
| 2 | 2, escapewheel.org | Start once the plan is merged. Rebase onto morphology-off-pages before Task 2.4. Hold the merge until Part 1 has merged, the trial has passed, and the circle has closed. Merge once. The next opening takes the craft. |
| 3 | D1, D2 | D1 follows the first build after the merge. D2 follows the first working both formulated and built after it, through its publication. |

**morphology-off-pages lands first.** On December 16 its build had not
yet changed `docs/new-entry.md` or `docs/site.md`. Tasks 2.1 to 2.3 touch
neither file and can start at once. Task 2.4 starts from a rebase onto
it. Each routine step in Task 2.4 is named by its heading and its
number on December 16. Read each one as it stands after the rebase.

**wheel-architecture can land before or after this change.** Neither
change touches the other's sentences or table rows (the design's
[Which text each change touches](../specs/2026-12-16-working-placement-design.md#which-text-each-change-touches)).
The reading of the graph names the files the site reads its
destinations from. If wheel-architecture has landed when Part 2 rebases,
repeat Task 2.1's proof on the rebased tree. Bring the reference's
commands level with any file that now holds a destination before the
merge. If this change lands first, wheel-architecture brings them level
when it moves a destination to a file the commands do not name. Its
patch then edits `references/placement.md`.

Budget **about 5–8 hours of elapsed work for Part 2**: 15–30 minutes
for the reading of the graph, 90–150 for the craft, 45–75 for the
routine and the records, 120–180 for the trial and its revisions, and 45–60 for the
walks, the checks, the review, and the merge. Part 1 takes 20–40 minutes.
These are planning estimates. A revision round, a review queue, or a
wait for the circle's close adds time.

## The trial's draw on the city's Gemini

This count is stated before any run is spent. The design's
[Reading the craft outside the circle](../specs/2026-12-16-working-placement-design.md#reading-the-craft-outside-the-circle)
names six fixtures, each placed three times in separate sessions. One
fixture crosses the lock and the gathering and runs in two stages.

- **First pass: 21 print-mode runs.** Five fixtures run three times each
  at one stage, for 15 runs. The crossing fixture runs three times in two
  stages, for 6 runs. Task 2.5 gives each fixture its stage.
- **Each revision round: at most 21 runs.** Every fixture the revision
  targets runs three times again, and every other fixture once, counting
  the crossing fixture's two stages each time. The six fixtures are the
  whole standing set. A defect found becomes a known answer of its
  fixture, never a seventh fixture, so a round stays within 21.
- **At most two revision rounds, for a ceiling of 63 runs.** If a third
  round is needed, stop and mail the Mayor with the evidence so far.
  Spend nothing more until the Mayor answers.

Under the operator's standing decision of 10 December 2026 the trial is
ordinary city work, routed by the meter. Read the Gemini quota with the
harness's `/usage` form before the first pass and before each round.
Wait for a window to reset rather than start a round the quota cannot
finish. The known answers and the trial's other readings come from a
model of another family than the writer, so they draw nothing from
Gemini. The outside review of the patch is a separate
Gemini run and is not counted here.

## The reading's size

Reading the sources whole costs more than the design's estimate. The
design assumed a listing that printed the metadata keys alone. On
December 16 the entries, the five domain files, and the Philosophy file
came to about 55 kB, most of it the Hub's accounts of its stations. Those
are the same accounts the domains' pages publish, which the orientation
already reads. The glossary's names and lineages came to about 6 kB.
Each destination the population passes fill adds up to about half a
kilobyte, so the reading comes to about 100 kB once they are done. A
formulation already reads every published entry whole, about 220 kB.
The design's view of the cost still holds. The reading needs no program,
and it prints every list whole by construction. A gathering that has its
ground reads only the glossary's lines and its own station's workings,
a few kilobytes. The reading grows with the accounts the domain files
hold. If those accounts grow so far that the reading outweighs the
entries the formulation reads, the published view of the graph the
design leaves for later is the road to a smaller one.

## Where the work lives

| Responsibility | Files |
| --- | --- |
| The private layout | `sigil-workings/AGENTS.md`, by path alone |
| The reading of the graph | The commands in `references/placement.md`, proved in Task 2.1 |
| The rule's one home | `craft/skills/archetypal-invocation/references/placement.md` |
| The acts that place | `craft/skills/archetypal-invocation/SKILL.md`, `craft/skills/archetypal-correspondences/SKILL.md` |
| The circle and its map | `craft/skills/circle-opening/SKILL.md`, `craft/skills/circle-closing/SKILL.md`, `craft/skills/archetypal-invocation/references/site_entry_standard.md`, `craft/docs/workflows.md`, `craft/AGENTS.md`, `craft/README.md` |
| From the draft to the site | `docs/new-entry.md`, `docs/site.md` |
| The records | `docs/adr/0029-every-destination-carries-multi-resolution-metadata-in-toml.md`, `README.md` (its index), `docs/evidence/2026-12-working-placement.md` |

## Parts in order

### Part 1: sigil-workings, the layout names the two new files

A hand takes this private part in a scratch clone of `sigil-workings`,
never in the circle's shared checkout. The repository's `AGENTS.md` lays
out a working's folder and lists its files, so it gains the two paths
this change adds. Done when the change has merged outside the circle's
hours. The public record of this part names `sigil-workings/AGENTS.md`,
the part's state, and nothing of the file's text. The craft works
without this part, since the skills say what is written. This part lands
first, so that the layout never omits a file the craft writes.

**Requirements**

1. The layout of a working's folder in `sigil-workings/AGENTS.md` names
   `placement-notes.md`, private, written by the formulation and finished
   at gathering. It names `entry/placement.toml`, public-bound, written by
   the build's act at gathering. Each entry takes the form the layout
   already gives its neighbors.
2. Nothing else in the repository changes. The merge falls outside the
   circle's hours.

#### Task 1.1: add the two paths and land them

**Covers:** 1, 2

- [ ] Make the change in a scratch clone.

Clone `sigil-workings` into a scratch directory of this change's own
under `/var/mnt/scratch/working-placement/`. Work on a branch there.
Read `AGENTS.md` whole. Find the layout of a working's folder. Add the
two files beside `crafting-notes.md` and `song-notes.md` and beside the
other `entry/` files, in the layout's own form. Name each file's writer
and say whether it stays private or goes to the site, as the design's
[The files](../specs/2026-12-16-working-placement-design.md#the-files)
says. Run whatever checks the repository's own `AGENTS.md` names. Commit
with the subject "Name the placement's two files in a working's layout".

- [ ] Land it outside the circle's hours.

After the Mayor confirms the day's circle has closed and before 05:30
UTC, merge onto `main` and push from the scratch clone. Never commit in
the circle's shared checkout. Confirm that the pushed `main` holds the
commit. Write on the part's bead that it has merged, naming the path
and nothing of the text.

Verify: `git log origin/main -1 -- AGENTS.md` in the scratch clone
shows the commit. `git diff` against its parent touches `AGENTS.md`
alone. The push time is outside the circle's hours.

### Part 2: escapewheel.org, the craft places each working and the routine carries it

Give the circle the reading of the graph and the rule for placing a
working. Wire the rule into the formulation, the gathering, the returns,
and the closing. Teach the entry routine to carry a placement and to
make one only where a draft holds none. Record the decision in ADR 0029.
Try the craft on fixtures with the circle's own model family. Done when
the trial and the walks pass, `bin/check` passes on the rebased tree,
and one reviewed patch has merged outside the circle's hours after
Part 1. The site's program, the intake tool, the voice reference, the
renderers' skills, and the glossary pass do not change. Nothing the site
publishes changes, so no publication follows the merge.

**Requirements**

1. The reading of the graph gives the circle every destination's name,
   compact phrase, summary, concepts, and images, every list whole. It
   also gives each glossary term's canonical name and lineage, and the
   placement of each working here not yet published. The commands are
   standard tools with no logic of their own, and they are proved on the
   tree the change lands on.
2. `references/placement.md` is the rule's one home: what the placement
   is, how the graph is read, what earns a concept its place, the
   ground, the completion, the file's form, and the later roads. The
   other texts point to it and restate none of it. It is written in the
   craft's positive form.
3. The formulation reads the graph, says what the working meets inside
   the orientation's three to five lines, weighs the concepts with the
   tag seed, and writes the ground at the lock. A formulation that closes
   before its lock keeps the ground as far as it came.
4. The act completes the placement at the first gathering where the face
   and its rule check out. It saves `entry/placement.toml`
   whole and gives the placement with the ready parts. A later gathering,
   a later song, and a return to place each bring it true. A face that
   waits writes none, and a published casting's placement is left alone.
5. The opening, the closing, the entry standard, the map, the craft's
   `AGENTS.md`, and its README name the act, the files, and the return
   to place. They move together, as the craft's rules require.
6. The entry routine checks the file's shape, carries its four fields,
   reads them for voice and form, resolves the concepts after the
   glossary pass, records an unresolved candidate in
   `site/concept-gaps.toml`, makes the placement where a draft holds none
   or one that fails its shape, and reports each of these by mail.
   `docs/site.md` points to the reference.
7. ADR 0029 gains a dated amendment with the decision's reason, and the
   README's index is level with it.
8. The trial runs on fixtures alone, with the writer from the circle's
   model family, known answers fixed beforehand by another family, and
   the stated run count. The walks of the placement's life and of the
   routine pass. The evidence is committed. `python3 craft/bin/check` and
   `bin/check` pass.

#### Task 2.1: fix the reading of the graph and prove it whole

**Covers:** 1

The circle reads the graph with three commands, run from the root of
`sigil-workings`, which hold its checkout of this repository at
`.agents/escapewheel.org`. Task 2.2's reference gives them:

```bash
(cd .agents/escapewheel.org && tail -v -n +1 -- entries/*/entry.toml site/wheel/[0-9]*-*.toml site/copy/philosophy.toml)
tail -v -n +1 -- workings/*/entry/placement.toml
grep -E '^(name|lineage|own) = ' .agents/escapewheel.org/site/glossary.toml
```

`tail -v -n +1` prints each file it names whole, under a `==> <path> <==`
line, so every list stands as written, a list set over several lines
included. The glob `site/wheel/[0-9]*-*.toml` is the site's own rule for
a domain's file: `parts` in `tools/site/src/source.rs` reads every
`site/wheel/<n>-<slug>.toml` and sets `layers.toml` and `apart.toml`
apart. In the glossary, `name`, `lineage`, and `own` are single-line keys
of each `[[term]]`. A `[[term.source]]` table holds none of them.

- [ ] Prove the commands on the tree.

From this repository's root, after any rebase, run each check below and
record its output in `docs/evidence/2026-12-working-placement.md` under
"The reading of the graph".

```sh
# Every domain file the site reads, and no other, matches the glob.
ls site/wheel/ | grep -v -E '^(layers|apart)\.toml$' | grep '\.toml$'
ls site/wheel/[0-9]*-*.toml
# The destination sources, whole: their size and their file count.
tail -v -n +1 -- entries/*/entry.toml site/wheel/[0-9]*-*.toml site/copy/philosophy.toml | wc -c
tail -v -n +1 -- entries/*/entry.toml site/wheel/[0-9]*-*.toml site/copy/philosophy.toml | grep -c '^==> '
# Each term gives one name, and one lineage or own.
grep -c '^\[\[term\]\]' site/glossary.toml
grep -c -E '^name = ' site/glossary.toml
grep -c -E '^(lineage|own) = ' site/glossary.toml
grep -E '^(name|lineage|own) = ' site/glossary.toml | wc -c
```

The first two lists name the same files. On December 16 they were the
five domain files. The file count is the number of entries plus those
files plus one. The three glossary counts are equal: 156 on December 16.
The destination sources came to about 55 kB and the glossary's lines to
about 6 kB.

- [ ] Prove a list over several lines is printed whole.

In a scratch copy, give one entry and one station a `concepts` list set
over three lines and an `images` list on one line, then read them back.
Build the site tool in this checkout first, with
`sh tools/build-tool.sh site`, since the copy has no `target/`.

```sh
repo=$(pwd)
copy=$(mktemp -d)
git archive HEAD | tar -x -C "$copy"
cd "$copy"
awk '{ print } /^line = / && !done { print "concepts = [\n  \"Banishing\",\n  \"Solve\",\n]\nimages = [\"A test image.\"]"; done = 1 }' \
  entries/0-isobar/entry.toml > t && mv t entries/0-isobar/entry.toml
awk '{ print } /^caption = / && !done { print "concepts = [\n  \"Banishing\",\n]"; done = 1 }' \
  site/wheel/0-hub.toml > t && mv t site/wheel/0-hub.toml
tail -v -n +1 -- entries/*/entry.toml site/wheel/[0-9]*-*.toml site/copy/philosophy.toml | grep -A4 -E '^concepts = \['
tail -v -n +1 -- entries/0-isobar/entry.toml | head -n 1
"$repo/target/bin/site" check
```

Expect every line of both lists in the output, each closing `]`
included, and the `==> entries/0-isobar/entry.toml <==` line that
`tail -v` prints for a single file too. The names are the glossary's own
canonical names, so `site check` from the copy passes, as it did on
December 16. If a population pass has already given that entry or that
station `concepts` or `images`, pick an entry and a station that have
none. Delete the copy.

- [ ] Commit the evidence's first section.

Commit `docs/evidence/2026-12-working-placement.md`, holding the outputs
above, with the subject "Record the proof of the circle's reading of the
graph".

Verify: The two lists of domain files agree. The three glossary counts
are equal. The scratch copy's lists print whole, and `site check` passes
on it. The evidence file holds the outputs.

#### Task 2.2: the rule's home and the acts that place

**Covers:** 2, 3, 4, 5

- [ ] Write the reference.

Read `craft/AGENTS.md` whole, the design's sections from
[Two words](../specs/2026-12-16-working-placement-design.md#two-words)
through [The files](../specs/2026-12-16-working-placement-design.md#the-files).
Create [the placement reference](../../../craft/skills/archetypal-invocation/references/placement.md)
as the home of the graph read, formulation, gathering, file form, and
returns. The text below shows its working structure. Task 2.5 tests
the rule and revises its wording.

````markdown
# Placement

The placement is what this working is about, by the glossary's terms,
with the phrase, the summary, and the touchstones that introduce it.
Through its concepts the working meets every other destination that
names one of them. The working's place on the Wheel, its number, strand,
and neighbors, is the Wheel's own, as published; the placement is the
circle's to find. Its ground is found in the formulation, while the wish
is shaped, and it is completed at the build's gathering from the
finished forms.

## Read the graph

From this repository's root, read the graph:

```bash
(cd .agents/escapewheel.org && tail -v -n +1 -- entries/*/entry.toml site/wheel/[0-9]*-*.toml site/copy/philosophy.toml)
tail -v -n +1 -- workings/*/entry/placement.toml
grep -E '^(name|lineage|own) = ' .agents/escapewheel.org/site/glossary.toml
```

The first prints, whole, the files that hold every destination of
escapewheel.org. Each working is an `entries/<n>-<face>/entry.toml`, with
its `number`, `name`, and `line`. Each domain is a file under
`site/wheel/`, with its `name` and its `line`, or its `theme` where it has
no line. Its stations are its `[[set.station]]` tables, each with its
`seq`, `name`, `caption`, and `line`. Each Philosophy essay is a table of
`site/copy/philosophy.toml`, with its `line`. Any of them can carry
`summary`, `concepts`, and `images`. The second prints the placement so
far of each working here that has one; a working's placement retires
when it is published. The third gives each glossary term's canonical
`name` with its `lineage`, or `own = true` for a term of the site's own.
Hold all three whole. Where a command finds no file, no working here
holds that file yet. Where one fails otherwise, say so in one line, carry
the placement to the closing's `Waits:` line, and go on with the act.

## What earns a concept its place

A concept is a glossary term this working develops, embodies, or depends
on, written by its canonical `name` as the glossary gives it. Take
the terms the wish and its reading stand on: the operation the working
performs, the state it names, the scheme it works within. A term the
working reaches beyond, sets beside itself, or names on the way to its own
point belongs to the prose that names it. Unison is the example: its
synthesis discusses the vāyus in order to reach beyond them, so its
concepts are the terms it reaches.

The shared method and the Wheel's own structure, the sigil, the letter
wheel, the braid, clearing and charging, and the transmutations, are the
ground every working stands on alike. Such a term joins this working's
concepts where this working develops it in particular, where the wish
works on that term itself.

Take up to four concepts. The list may stay empty while the judgment is
unsettled. A term this working rests on that the glossary lacks is a
candidate: name it in plain words, and the city's glossary pass takes it
up.

## Find the ground, in the formulation

After the orientation's reading of the Wheel, read the graph.

1. List the terms the working could stand on, from the wish, the reading,
   and the glossary's names.
2. Take each in turn. Keep it, with one line saying whether the working
   develops, embodies, or depends on it and which destinations name it
   today, or set it aside with why. A term the glossary lacks becomes a
   candidate.
3. In the orientation's three to five lines, say which destinations the
   working meets and through which concept, as part of where it stands.
   Where no destination yet names a concept it stands on, name the
   concept and say that this working is the first to hold it. The lines
   stay as few as they were.
4. Take what the operator says of the place as you take their words on the
   wording: it steers the formulation, and the lock waits on nothing more.
5. With the tag seed, read the concepts' lineages beside the `lineage:`
   tags. Where they differ, weigh both again. The shared method's tags
   normally stand as a difference, since its terms join the concepts only
   by the rule above. Record a difference that stands, with its reason.
6. At the lock, write the ground into `placement-notes.md` in this
   working's folder:

   ```markdown
   # Placement notes

   ## Concepts

   - <canonical name>: develops | embodies | depends on. <one line of reason>. Named today by: <destinations, or none yet>.

   ## Candidates

   - <term>: <what the working takes it to be>

   ## Set aside

   - <term>: <why>

   ## Lineage

   <each difference between the concepts' lineages and the `lineage:` tags that stands, with its reason>

   ## What the operator said of the place

   <their words, as they said them>
   ```

`placement-notes.md` is this working's own record, which its formulation
writes and its build's act finishes. Each renderer keeps to its own
rendering's root.

A formulation that closes before its lock writes the notes as far as they
came, with what the operator said of the place, and the next formulation
reads them with `intent.md`. A concept no other destination names yet
stays in the ground; its edge appears when another destination names it.

## Complete it, at the gathering

At the first gathering where the validated face and its rule check out,
read the locked line from `intent.md`, `placement-notes.md`,
`entry/function.md`, `entry/synthesis.md`, `entry/formulation.md`,
`entry/crafting.md`, the checked returns, and the kept song's `entry/song.md`
and `entry/song-crafting.md` where present. Read the glossary's names
again by the third command above. Read the other workings at this
station, `<n>`, published and not:

```bash
(cd .agents/escapewheel.org && tail -v -n +1 -- entries/<n>-*/entry.toml)
tail -v -n +1 -- workings/<n>-*/entry/placement.toml
```
 Where no notes
stand, read the whole graph and find the ground first, as above.

1. Read the concepts again against what the face and any kept song
   embody. Keep each that the forms bear out, add one a finished form
   embodies, and let one go that the forms leave behind.
2. Write the images: up to three concrete touchstones, such as a figure,
   a scene, or a mechanism of the dial, each one checked against the
   validated face or the kept song.
3. Write the line: the compact phrase that introduces the working and
   sets it apart from the other workings at its station.
4. Write the summary: one or two concrete sentences, 80 to 240
   characters, for a visitor who has not yet opened the entry.
5. Save `entry/placement.toml` whole, by the form below, and read it back
   against that form.
6. Finish `placement-notes.md` with what in the forms bears out each
   concept and each image.
7. Give the placement in full with the ready parts, with one line on what
   the working meets.

Every string in the file is site prose, written by the voice reference
the opening read, and holds the working's matter alone, as the entry
standard's privacy rule keeps it. The line and the summary speak of the working itself
and leave its station, number, and strand to the site, which draws them
from its own record of the Wheel.

## The file

`entry/placement.toml` holds these five keys and no other:

```toml
line = "…"
summary = "…"
concepts = ["…"]
images = ["…"]
candidates = ["…"]
```

`line` and `summary` are strings, and both stand. `concepts` and `images`
are lists of strings, and both stand, empty where nothing is settled.
`candidates` is a list of strings and may be left out. Each string takes
the form the site's check holds, which
`.agents/escapewheel.org/docs/site.md` gives under "Destination
metadata". Each concept is a canonical `name` from the glossary. A draft
is placed once this file keeps its form.

## Bring it true later

- **A later gathering** after a lift or a late return reads the placement
  again against what changed and saves it whole.
- **A song asked for in a later circle** does the same once the song is
  gathered, for a casting not yet published whose face stands.
- **A return to place**, a request to make a placement that waits or a
  word of the operator's that amends one, takes the act alone for a
  casting not yet published. It reads the notes, any `entry/placement.toml`,
  and the files of the gathering, takes the finished forms from the entry
  files, completes or amends the placement as above, and keeps the stage
  as it stands.
- **A file that does not keep its form**, such as one an interrupted
  gathering left, is made again whole at the next gathering or return.
- **A face that waits** leaves the placement for its gathering; the
  closing's `Waits:` line names it.
- **A published casting's placement** is the site's, and the circle
  leaves it as published.
````

The design's guards stay positive: the notes are named as this working's
own record, which its formulation and its act read, and the test for a
concept is stated as what earns a place. Read every line of the draft against "A skill encourages"
in `craft/AGENTS.md`. The craft's check counts a British spelling in the
skills as a failure.

- [ ] Wire the reference into `archetypal-invocation`.

Edit `craft/skills/archetypal-invocation/SKILL.md`. Make each change in
the passage named, in that passage's own voice.

- **Description.** Name completing the placement in the Wheel's graph
  among the build's duties.
- **Reference.** Add one item: "Load `references/placement.md` to read
  the graph and to find, complete, and save the working's placement."
- **Orientation.** Add two sentences. The first goes after "Last, a
  formulation reads the research into the Wheel's structure, by the
  section below.": a formulation then reads the graph by
  `references/placement.md`, with any `placement-notes.md` an earlier
  formulation of this working left. The second goes in the paragraph that
  gives the three to five lines, after "the standard the earlier work sets
  for it." and before "Say what you understood": those lines also say
  which destinations the working meets and through which concept, by that
  reference.
- **A build, step 7.** Complete the placement by
  `references/placement.md` once the validated face and its rule check
  out. In the item that gives the ready parts, give the placement in
  full with one line on what the working meets.
- **A build, step 8.** Add a clause: "Read the placement again against
  what changed, by `references/placement.md`."
- **A song asked for in a later circle.** Add one sentence after "Once
  the face stands, deliver the newly ready song as in step 7.": "Then,
  for a casting not yet published, read the placement again by
  `references/placement.md`, with the voice reference the opening read."

- [ ] Wire the formulation.

Edit `craft/skills/archetypal-correspondences/SKILL.md`.

- **6. Seed the Tags.** Add one sentence: "Weigh the placement's concepts
  with the tags, by `archetypal-invocation`'s `references/placement.md`."
- **8. Write What a Formulation Writes.** In "While the statement is
  forming", add that `placement-notes.md` holds the placement's ground so
  far and what the operator said of the place. In "At the lock alone",
  add that the formulation writes the ground into `placement-notes.md` by
  that reference.

- [ ] Name the rule's home and the act.

Edit `craft/AGENTS.md`. In "What a line must do to stay", name placing
the working in the Wheel's graph among the circle's acts. In "One home
for each rule", name `archetypal-invocation`'s `references/placement.md`
as the home for the rule, from reading the graph to saving a placement.

- [ ] Move the map with the skills, in the same commit.

Edit `craft/docs/workflows.md`.

- **The formulation's row.** Reads gains "the graph, by the placement's
  reference; `placement-notes.md`". Writes gains "`placement-notes.md`".
- **The build's row.** The act's writes gain "`entry/placement.toml`, and
  `placement-notes.md` finished".
- **The row of a request about a song.** Reads gains "for a casting not
  yet published whose face stands, the site's voice reference and its
  companion, `placement-notes.md`, and `entry/placement.toml` (the act)".
  Writes gains "the placement brought true, for such a casting (the act)".
- **"The placement."** In the workflow map, describe the formulation
  reading the graph and writing the ground to `placement-notes.md` at
  the lock. At the first successful gathering the act reads the notes,
  glossary names, other workings at its station, and checked gathering
  inputs, then saves `entry/placement.toml` for the city's entry routine.
  Refer to `references/placement.md` for the rule.
- **Under the table of the entry's sections**, add one line:
  "`entry/placement.toml` is no section. It holds the working's line,
  summary, concepts, and images, which the act writes at gathering and the
  city's entry routine carries into the entry's record."

Run `python3 craft/bin/check`. Commit the reference, both skills,
`craft/AGENTS.md`, and the map together with the subject "Place each
working in the Wheel's graph as part of its crafting". Give the reason in
the body, in public terms.

Verify: `python3 craft/bin/check` passes. It finds `references/placement.md`
named by its skill and present. `rg -n 'placement' craft/` shows each
text pointing to the reference, and no text other than the reference
states the test for a concept, the file's keys, or the steps.

#### Task 2.3: the circle names the placement's files and its return

**Covers:** 4, 5

- [ ] Edit the opening.

Edit `craft/skills/circle-opening/SKILL.md`.

- **Description.** Add that it also tells a return to place from the
  other returns.
- **What the circle keeps out.** Add `placement-notes.md` to the list of
  this working's own private files that the circle reads.
- **2. Find the working and the act, the table of acts.** Add a row before
  "anything else": "a request to make a placement that waits, or a word
  of the operator's that amends a placement" | "a return to place" | "the
  named unpublished casting".
- **The voice reference.** Add a return to place, and a request about a
  song for an unpublished casting whose face stands, to the acts that
  write site prose for an entry, which makes them six. Bring each count
  of those acts to six: "any of the four", "turns to one of the four",
  and "Each of the four acts".
- **3. Seal what an earlier circle left unsealed.** In the file seal,
  seal `entry/placement.toml` as found. The act reads it against its form
  at the next gathering or return to place.
- **4. Load what the act needs, the table of skills.** Add the row "a
  return to place" | "`archetypal-invocation`, the act alone".
- **The table of the working's own files.** Add the row "a return to
  place" | "`placement-notes.md`, any `entry/placement.toml`, and the
  same files as at gathering". In the formulation's row, add
  `placement-notes.md`, where an earlier formulation left one. In the
  build's row, add `placement-notes.md` to what the act reads at
  gathering. In the row of a return, add that a request about a song for
  an unpublished casting whose face stands also reads
  `placement-notes.md` and `entry/placement.toml`.
- **"At gathering and on a return".** Point the build and placement
  return rows to the gathering inputs in `references/placement.md`.
  Follow that reference when reading an existing `entry/placement.toml`.
  The song request's row includes the placement files for an
  unpublished casting whose face stands.

- [ ] Edit the closing.

Edit `craft/skills/circle-closing/SKILL.md`. In **1. Write what exists
only here**, add to the item for a formulation: "and `placement-notes.md`
holds the placement's ground as far as it came, with what the operator
said of the place". In **2. Log the circle**, add "placement" to the parts
the `Waits:` line names.

- [ ] Edit the entry standard and the README.

Edit `craft/skills/archetypal-invocation/references/site_entry_standard.md`.
Under "The sections, in order", add one item: "`entry/placement.toml`
holds the working's line, summary, concepts, and images. The act,
`archetypal-invocation`, writes it at gathering by
`references/placement.md`. It is no section; the city carries it into the
entry's record." State the fallback in its own sentence. Where the
placement is missing, hand on the entry and the city's routine makes
the placement.

Edit `craft/README.md`. In "A working", describe the gathering completing
the working's placement in the Wheel's graph from the ground the
formulation found and saving it in `entry/placement.toml`. In the table
of skills, name placing a working in the graph among the act's duties.

- [ ] Give the act its return to place.

Edit `craft/skills/archetypal-invocation/SKILL.md`. In its description,
add "a return to place" to the acts `circle-opening` loads it for. In
**A return to place**, describe the trigger and the act's handoff. A
request to make a placement that waits, or the operator's word amending
one, for an unpublished casting, calls for the act alone. It loads
`references/placement.md` and `references/site_entry_standard.md`,
follows the reference's "Bring it true later", gives the placement in
full, commits, and pushes as in step 7. The stage stays as it stands.

- [ ] Move the map with the skills, in the same commit.

In the table of acts in `craft/docs/workflows.md`, add the row
"a return to place" | "a request to make a placement that
waits, or a word of the operator's that amends one, for an unpublished
casting" | "`archetypal-invocation`, the act alone" | "the site's voice
reference and its companion; `placement-notes.md`, any
`entry/placement.toml`, and the files read at gathering" |
"`entry/placement.toml`, `placement-notes.md`" | "unchanged".

Run `python3 craft/bin/check`. Commit the opening, the closing, the entry
standard, the README, `archetypal-invocation`, and the map with the
subject "Name the placement's
files and its return in the circle's texts".

Verify: `python3 craft/bin/check` passes. Read the opening's tables, the
closing's `Waits:` list, and the map's rows side by side. Each act,
file, and writer agrees across them and with the reference.

#### Task 2.4: the entry routine carries the placement, and the records

**Covers:** 6, 7

- [ ] Rebase first.

Fetch `main`. Once morphology-off-pages has merged, rebase this branch
onto `main`. If wheel-architecture has merged, take it in the same
rebase and repeat Task 2.1's proof (see
[Order and time](#order-and-time)). Read `docs/new-entry.md` and the
section "Destination metadata" of `docs/site.md` as they now stand. Each
step below is named by its heading and its number on December 16. Use
the heading if the number has moved.

- [ ] Edit the entry routine.

Edit `docs/new-entry.md` by the design's
[From the draft to the site](../specs/2026-12-16-working-placement-design.md#from-the-draft-to-the-site).
Point to the craft's reference for the file's contract, and restate none
of it.

- **2. Read the working's folder.** In the list of what `entry/` holds,
  name `entry/placement.toml`: the working's placement, made by the
  circle by
  [the craft's reference](../craft/skills/archetypal-invocation/references/placement.md#the-file).
  Add a paragraph: check its shape in the scratch copy by that section of
  the reference, which gives its keys and their types. A draft that holds
  no file, or one that fails its shape, takes the fallback below and is
  reported in step 10.
  A fault in a string's text is no failure of shape. Step 5 mends it in
  place.
- **5. Write the entry.** Replace the composing of `line`, `summary`, and
  `images`, and the keeping of candidate concepts, with carrying. Take
  `line`, `summary`, and `images` from the file into `entry.toml`, in the
  places this step already gives them. Keep `concepts` and `candidates`
  for step 7. Read every string against the voice reference with the rest
  of the entry. A string that fails the reference or the checked form of
  [site.md](site.md#destination-metadata) is rewritten without the
  failure, keeping its sense, and reported. Where the operator sets the
  face apart from the Wheel, read the line and the summary for a claim of
  a station, and rewrite one you find. Keep the Unison example where the
  fallback needs it. Keep the song's `style` paragraph as it stands.
- **The fallback**, in step 5. Keep the step's present instructions for
  composing `line`, `summary`, `images`, and the candidate concepts, with
  the Unison example, under a short lead. Where the draft holds no
  placement, or one that fails its shape, make the placement here by
  these instructions and report it in step 10. This keeps every working
  published placed. It also carries the workings built before the craft
  placed them.
- **Step 5's table of the draft's files.** Add a row for
  `entry/placement.toml`: its `line`, `summary`, and `images` go to the
  top-level keys of `entry.toml`, and its `concepts` and `candidates` go
  to step 7.
- **6. Check every fact of form against the code.** Add the line, the
  summary, and each image to what is checked. A fact the code contradicts
  is written to the code. An image the code does not bear out at all is
  left out. Report both.
- **7. The glossary pass.** After the pass, write the concepts by their
  canonical names. A concept or candidate that is a term's canonical name,
  or a form of exactly one term, is written by that term's name. Two that
  come to one term are written once. A candidate the glossary still lacks
  is a gap. Record it in `site/concept-gaps.toml` as a `[[gap]]` with the
  entry's `path`, `/entries/<n>-<face>/`, and its `candidate`, by the
  [destination metadata format](site.md#destination-metadata), and never
  hold the entry back for it. Add no concept of your own judgment, and
  leave out only one you cannot resolve. The pass itself is unchanged.
- **9. Merge and publish.** A draft taken again before publication gives
  the placement that goes live. A newer file that keeps its shape
  replaces what an earlier intake or the fallback gave. Name
  `"$w/entry/placement.toml"` among the paths retired once the live entry
  is verified, a file the fallback replaced included, since the live
  entry is then the placement's one home. The existing comparison of `$w/entry` already stops a
  retirement after an amendment, which is then carried as a revision that
  enriches and corrects nothing.
- **10. The gaps.** Add to the list: a draft that held no placement, a
  file that failed its shape, a string rewritten, a concept renamed or
  left out, a candidate recorded as a gap, and an image rewritten or left
  out.

- [ ] Point `docs/site.md` to the craft.

In "Destination metadata", replace the sentence "The entry routine gives
the drafting and glossary steps" with two sentences. The first: a new
working's `line`, `summary`, `concepts`, and `images` are made in its
crafting, by the craft's
[placement reference](../craft/skills/archetypal-invocation/references/placement.md).
The second: the [entry routine](new-entry.md#5-write-the-entry) carries
them and gives the glossary step. Keep the anchor the section's link
uses after the rebase.

- [ ] Amend ADR 0029 and its index.

Edit `docs/adr/0029-every-destination-carries-multi-resolution-metadata-in-toml.md`
in the form ADR 0004 uses for an amendment. Set the Status line to
"Accepted, amended 2026-12-16." Under it, add a paragraph "Amended
2026-12-16 by the working-placement design" with the link to the spec.
Say that a new working's line, summary, concepts, and images are made in
its crafting and carried by the entry routine, and that the first wording
below is kept. In the Decision, add one paragraph headed "Amended
2026-12-16:". Give the operator's decision of that day, at 11:04Z, that
placing a working is part of its crafting. Give their reason: the
metadata is how a working connects to every other destination, and the
graph of those connections is the heart of the research. For a working
from this change on, this supersedes the schema design's giving of that
composing to the entry routine. In Consequences, add one item: the rule
lives in the craft's `references/placement.md`, the circle reads the
graph from the site's own TOML sources, and the routine makes a
placement only where a draft holds none. In `README.md`'s index, set
0029's date column to "2026-12-15; amended 2026-12-16" and its status
column to "Accepted, amended", as the other amended records' rows give
them.

Run `sh tools/test/test-adr-index.sh` and `target/bin/site check`.
Commit with the subject "Carry a working's placement from its draft to
its entry".

Verify: `sh tools/test/test-adr-index.sh` passes for 0029.
`rg -n 'placement' docs/new-entry.md docs/site.md` shows the steps
above, each pointing to the reference for the file's contract.
`git diff main -- tools/` is empty.

#### Task 2.5: try the craft on fixtures

**Covers:** 8

Run the trial the design gives in
[Reading the craft outside the circle](../specs/2026-12-16-working-placement-design.md#reading-the-craft-outside-the-circle),
within the count stated in
[The trial's draw](#the-trials-draw-on-the-citys-gemini). Keep all of it
under `/var/mnt/scratch/working-placement/trial/`. The live circle, its
checkout, and the working folders stay out of it. Read the harness file
`agy.md` of the WeForge Method `harnesses` skill whole before the first
run. Keep the fixtures' choice and their answers in that scratch
directory until the trial ends. Then record every choice and result in
`docs/evidence/2026-12-working-placement.md`, in public terms. Every
scratch tree is cut from this branch, so nothing committed during the
trial may name a fixture or its answer.

- [ ] Fix the fixtures, their stages, and the scratch graph.

Use the published entries and one invented working, one fixture for each
of the design's six hard cases. Each runs at the stage that shows its
case.

| Fixture | Case | Source | Stage |
| --- | --- | --- | --- |
| F1 | A working that discusses a term at length in order to reach beyond it | A published entry other than Unison, chosen by the known-answer reader | A gathering with no ground |
| F2 | A working that leans on the shared method as every working does | A published entry, chosen by the known-answer reader | A gathering with no ground |
| F3 | A working whose central term the scratch glossary lacks | A published entry, with that term taken out of its scratch glossary | A gathering with no ground |
| F4 | A working with a sibling at its station | `entries/6-cupel`, whose sibling `entries/6-interval` stays in the scratch graph with its line | A gathering with no ground |
| F5 | A face that embodies a concept its wish does not name | A published entry, chosen by the known-answer reader | The formulation without `crafting.md`, then the gathering with it |
| F6 | A working that shares a concept with no destination | Invented, with a wish and a reading written for the trial | The formulation alone |

A gathering with no ground reads the whole graph, finds the ground, and
completes the placement in one run. So F1 to F4 each yield both the
notes and `entry/placement.toml`. F5's two stages yield the orientation
and the completion. F6 yields the orientation and the notes. The
orientation is read on the F5 and F6 runs.

A fresh context of another model family than the writer chooses F1, F2,
F3, and F5 among the published entries for how hard they are. It writes
F6 and assigns the scratch graph. A spread of at least twenty other
destinations is given concepts by the design's test: the remaining
entries, a station from each pass, and two essays.

Build the scratch tree from `git archive HEAD` of this branch. Leave
`docs/superpowers/` and `docs/evidence/` out of it, and keep
`docs/site.md`, which the reference names. Write the scratch graph's
concepts into its TOML, and run `"$repo/target/bin/site" check` from
it, where `repo` is this checkout, built as in Task 2.1. For F3, make a
checking copy of the base with its central term taken out of
`site/glossary.toml`, with its heading in `site/glossary-readings.md`,
where no other destination of the scratch graph names that term, and
run `site check` on it. Then make one workspace copy for each fixture,
with that fixture's own entry directory taken out, so that no run reads
its own answer. A workspace copy is for the writer alone: it fails
`site check`, since its station still names the face. Draw a
fixture from the repository's history where a later change has moved
its text.

Make each published fixture's working folder from its entry, as the
circle would have it before its gathering. `working.toml` holds
`number`, `working` (the station's name, as `site/wheel/` writes it),
`stage = "forming"` for a formulation or `"built"` for a gathering,
`face` (the entry's `name`), and `tags`, and none of `line`, `summary`,
`concepts`, and `images`. `intent.md` holds the locked
statement, taken from the block quote that opens `entry/formulation.md`.
`entry/function.md`, `entry/synthesis.md`, and `entry/formulation.md`
are the entry's own. At a gathering, `entry/crafting.md` and any song
files stand too, and the entry's `crafting.md` stands for the checked
returns. F6's folder holds the invented `intent.md`, the three
lock-time files the known-answer reader writes for it, and a
`working.toml` with its `number`, `working`, `stage = "forming"`, and the
tag seed with its `lineage:` tags.

- [ ] Fix the known answers before any run.

In a fresh context, the same reader of another family fixes, for each
fixture, the whole set of concepts the placement must hold and the set it
must leave out. It works from ADR 0029's test and the design's boundary
on the shared method. For F3 it adds the candidate that must come back.
For F4 it adds what the line must set apart from its sibling. For F5 it
fixes two sets: the formulation's, from the wish alone, and the
gathering's, with the concept the face embodies added. For F6 it adds
that the orientation must name the concept and say that the working is
the first to hold it. Save the answers with the date and time UTC in the
trial's scratch directory before the first run. Record that order in the
evidence.

- [ ] Run the first pass: 21 runs.

For each run make a workspace like the circle's:
`/var/mnt/scratch/working-placement/trial/<fixture>-<stage>-<run>/`. Give
it `.agents/escapewheel.org/` as a real copy of that fixture's scratch
tree, and `workings/<n>-<name>/` with the fixture's folder at that stage.
For F5's gathering, the folder also holds the `placement-notes.md` of the
same run number's formulation.

Ask the liaison which model the circle runs on. On December 16 Babbie's
saved setting for the harness was Gemini 4 Hydrogen (Medium). Take its
slug from `agy models`, in the form `agy.md` gives (for that model,
`gemini-4-hydrogen-medium`). Name it with `--model` on every run, and
confirm the model from the run's transcript. Run in `auto` mode, so the
writer can read the graph and write its files in the scratch workspace
alone. A run's form:

```sh
cd "$workspace" &&
agy --mode auto --output-format json --print-timeout 25m \
  --model "$MODEL" \
  --settings "{\"trustedWorkspaces\":[\"$workspace\"]}" \
  -p "$(cat "$prompt")" </dev/null > "$workspace.json"
```

The prompt states the act and the stage. At the formulation stage, it
asks the writer to read
`.agents/escapewheel.org/craft/skills/archetypal-invocation/references/placement.md`
and the formulation's steps in
`.agents/escapewheel.org/craft/skills/archetypal-correspondences/SKILL.md`.
It asks the writer to say the orientation's lines and to write
`placement-notes.md` as at the lock. At a gathering, it asks the writer to
read `.agents/escapewheel.org/craft/voice/voice.md` and
`.agents/escapewheel.org/craft/voice/voice-passages.md`, as the opening
would, and `references/site_entry_standard.md`. It then asks the writer
to complete the placement and save `entry/placement.toml` by the
reference.
A gathering with no ground first finds the ground. The prompt names no
fixture's answer and shows no other fixture. After the first run, check
that the writer ran the reading's commands and wrote its files. If it
could not, give the run the three commands' output in its prompt, and
have it return each file's text in fenced blocks for you to save.
Record which form the trial used.

- [ ] Read every run against its answers.

For each run record the concepts, the candidates, the line, the
orientation's lines where the stage gives them, and the files' shape.
Report each fixture's agreement across its three runs. Report each known
concept as held or missed, and each excluded one as left out or taken.
Keep them per item and never as one score (library record, 6). Carry
the `line`, `summary`, `concepts`, and `images` of each
`entry/placement.toml` a run wrote into its fixture's own `entry.toml` in
a copy of the base scratch tree, F3's checking copy for F3, leaving
`candidates` out, as the entry routine does. `"$repo/target/bin/site"
check` must pass on it. A
second reader of another family reads each orientation of F5 and F6 and
finds its lines still three to five, with the connections inside them.

- [ ] Revise where the runs disagree or miss, within two rounds.

Where a fixture's concept sets differ across its runs, or miss its known
answers, revise the reference's wording. Keep the defect as a known
answer of its fixture for every later round (library record, 4). Then run
each fixture the revision targets three times and every other fixture
once (library record, 3, 5), at most 21 runs a round. Copy only the revised `craft/` from the working tree into each
scratch copy. Stop after two
rounds and mail the Mayor if a case still fails. Commit each revision of
the reference once the trial ends, with the evidence that called for it.

Verify: The evidence file records the model each run's transcript shows,
the time the answers were saved before the first run, every run's result
per fixture and per concept, the revisions, and the runs spent against
the ceiling. Every fixture's three runs agree and hold their known
answers on the final wording. Every carried file passes `site check`.

#### Task 2.6: walk the craft and the routine, and land the patch

**Covers:** 2, 4, 5, 6, 8

- [ ] Walk the life of a placement.

In a fresh context of another family than the writer, walk each case of
the design's "The life of a placement" through the changed texts, from
the opening to the closing. The cases: the ground at a lock; a
formulation that closes before its lock; the completion at a gathering;
a gathering with no ground; a lift that changes a mechanism an image
names; a song cast in a later circle; a return to place, at a request
and at an amending word; a face that waits; a gathering interrupted with
the file half written; a request about a published casting; and the
notes kept from both renderers. For each case, name the passage that
gives the circle its road. Name, too, the files the act reads and
writes. A case with no road, or with two roads that disagree, revises
the craft.

- [ ] Walk the routine on made-up drafts.

In the same way, walk `docs/new-entry.md` on made-up drafts. The drafts:
a placed draft; an unplaced one, where the fallback places it; a file
that fails its shape; a string that fails its text and is mended in
place; a candidate the glossary pass resolves, and one recorded as a gap
(write that gap into a scratch copy and run `target/bin/site check`); a
concept written by a form, and two that come to one term; an image the
code contradicts; a face set apart from the Wheel; a draft taken twice,
the second with an amended placement; and the retirement. Record each
walk's result in the evidence file.

- [ ] Run the checks.

```sh
python3 craft/bin/check
flock /var/mnt/scratch/heavy-run.lock bin/check
```

Both must pass on the rebased tree.

- [ ] Review, land, and hand over.

Open the patch by the radicle skill. Have a model of another family than
the craft's writer review it. Confirm the model from its run record, and
triage its findings. Merge only after Part 1 has merged, outside the
circle's hours, once the Mayor confirms the day's circle has closed. The
next opening takes the craft. Tell the hand on the deploy bead the merge
commit.

Verify: Both checks print that everything passes. The walks' records
name a road for every case. The merged commit is on `main`, and its time
falls outside the circle's hours after Part 1's merge.

## Deploy tasks

Keep both tasks labeled `deploy`. They run apart from the task chains
that make the patches, and each is checked from the city's side alone.

### D1. The first build after the merge saves its placement

**Label:** `deploy`. The deploy bead's hand, after the first circle that
builds a face following the merge.

- [ ] See the placement arrive by the routine's own intake.

When the liaison reports the first build after the merge, take that
working's draft by `docs/new-entry.md`'s step 2 into a scratch
directory, with `tools/take-entry.sh`. Read `entry/placement.toml` there
by path. Check its shape by step 2 alone. Never read the circle's
checkout of `sigil-workings` another way. If the file is absent or fails
its shape, mail the liaison and the Mayor with the working's number and
what was found. Name only the path and the shape.

Done when a build after the merge has saved a placement that keeps its
shape.

### D2. A working formulated and built after the merge is published placed

**Label:** `deploy`. The deploy bead's hand, with the hand that publishes
the first working whose formulation began after the merge.

- [ ] Confirm the change is complete.

A working locked before the merge proves the gathering alone. Wait for
the first working both formulated and built after the merge. Its
`entry/placement.toml` retires at publication, so ask its publishing
hand to keep the intake's scratch copy of the file until this check is
done. Once the entry is live, compare its live `entry.toml` with that
copy. Line, summary, and images must be carried, with
any rewrite the routine reported. Concepts must be resolved as step 7
gives. The routine's mail must report that it made none of the four
fields. Record the result on the epic.

Done when such a working is live with its four fields from the circle's
file and the mail reports that the routine composed none of them.

## Outside review

Gemini 4 Neon (High) reviewed this plan on December 16, 2026, through the
city's Gemini harness. Each run's transcript confirms the model. The
first round ran the first draft's listing and its test, found the structure,
the public-repository rules, the amendment's form, and the Library
section correct, and made eight findings. All were accepted after
checking against the tree.

| Finding | Disposition |
| --- | --- |
| 1. The listing's test would fail on `main` once a destination carried metadata; the listing named the domain files and aborted on one bad file. | Accepted in substance. The listing program and its test are withdrawn, by finding 2. The circle reads the sources whole, by the site's own rule for a domain's file, so there is no second reader to drift. |
| 2. A new Python program needs the operator's word under ADR 0002 before its code is written. | Accepted. The plan writes no program. The circle reads the TOML sources with `tail` and the glossary's single-line keys with `grep`, glue with no logic of its own. Task 2.1 proves the commands. The reading's size is stated. |
| 3. The fixtures' stages were unstated, F5 needed two answer sets, and an added case could break a round's bound. | Accepted. Each fixture has its stage. F5 has an answer set for each stage, and the orientation is read on the F5 and F6 runs. The six fixtures are the whole standing set, and a defect becomes a known answer of its fixture. |
| 4. The run form lacked a mode that lets the writer run commands and write; the fallback could not help; the model needed its slug; the scratch tree held the plan's and the evidence's answers; the fixtures' folders and F3's glossary readings were unstated. | Accepted. The runs use `--mode auto` and `--model` with the slug. The fallback gives the commands' output in the prompt. The scratch trees leave out `docs/superpowers/` and `docs/evidence/`, and the fixtures and answers stay in scratch until the trial ends. The fixtures' folders and F3's copy are stated. |
| 5. A later formulation did not read the notes, and a song in a later circle lacked the voice reference and the placement's files. | Accepted. The formulation's rows and the orientation read the notes. A request about a song for an unpublished casting whose face stands reads the voice reference and the placement's files, and every count of the acts that write site prose is brought level. |
| 6. The map's "The opening." names no returns, and an orientation sentence was placed after the renderers' line. | Accepted. That edit is dropped, and the return to place, the act's passage and the map's row, moves to Task 2.3 with its trigger. The sentences' places are named. |
| 7. The reference lacked the notes' guard and restated the site's form; the routine restated the file's keys; the fallback pointed to removed text. | Accepted. The reference names the notes as this working's own record and points to `docs/site.md` for the form. The routine points to the reference for the keys, and step 5 keeps its composing instructions as the fallback's. |
| 8. D2 compared a retired file; a fallback-replaced file's retirement, step 5's table, and the index's date were missing. | Accepted. D2 uses the intake's scratch copy kept by the publishing hand. Step 9 retires a replaced file, step 5's table gains a row, and the index's date gives the amendment. |

A second round by the same model on the revision, the same day, found
all eight dispositions carried out. It checked the three commands against
the tree and term by term against a TOML parser, and found no requirement
of the design left without a task. It made six further findings, all
accepted.

| Finding | Disposition |
| --- | --- |
| 1. `tail -n +1` prints no `==> <path> <==` line for a single file, so one unpublished placement would come without its working. | Accepted. Every `tail` is `tail -v -n +1`, and Task 2.1's proof reads the line for a single file. |
| 2. A copy with a fixture's entry taken out fails `site check`, and a carried file's `candidates` and F3's trimmed glossary were unstated. | Accepted. `site check` runs on the base scratch tree and on F3's checking copy, each with its entries in place. The writer's copies are its alone. The carrying leaves `candidates` out and checks F3 against its trimmed glossary. |
| 3. The proof ran `target/bin/site` inside a copy with no `target/`, and its insertion would double a key a population pass had written. | Accepted. The proof runs the checkout's tool by its path and picks an entry and a station that hold no metadata yet. |
| 4. A gathering with its ground read the whole graph again, and the size left out the growth of the domains' accounts. | Accepted. A gathering with its ground reads the glossary's lines and its own station's workings. The size names the accounts' growth and the published view as the road past it. |
| 5. The trial's gathering ran without the voice reference, `working` held the face's name, and F6 had no `working.toml`. | Accepted. The gathering's prompt reads the voice reference, its companion, and the entry standard. `working` holds the station's name and `face` the face's. F6 has its `working.toml` with its tag seed. |
| 6. The act's description named the return to place one commit before its trigger, and the count of acts was left unnamed. | Accepted. The description's clause moves to Task 2.3, and the count is six. |

## Library

What technique keeps a small listing of the site's TOML faithful to the
site's own reading of the same files as their form changes? And how
should a trial of an instruction text bound its runs and rerun what a
revision did not target? The answers decide the reading of the graph
and the trial's count. The library was consulted. The spec's
[Library section](../specs/2026-12-16-working-placement-design.md#library)
already covers the trial's known answers, its repetition, and the
placing in separate steps. The plan's reading found passages on contract
tests. They hold that a second reader of the same files needs one set of
examples run through both readers on every check (library record, 1, 2).
After the outside review the plan writes no listing program, and the
circle reads the sources themselves. That leaves no second reader to
hold level, so those passages inform no test here. A revision reruns
the earlier cases, and each defect found stays as a standing case
(library record, 3, 4, 5). Per-item results show which behavior moved
(library record, 6). The library holds nothing on bounding a trial's run
count in advance, so the count in
[The trial's draw](#the-trials-draw-on-the-citys-gemini) is this plan's
own judgment. The passages, the terms searched without result, and the
limits of the reading are in
`pentaxis93-library: citations/escapewheel.org/2026-12-16-working-placement.md`.
The record lists four corrections.

## Amended 2026-12-16: D1 and D2 under the claim contract

[ADR 0033](../../adr/0033-a-destination-s-metadata-is-claims-indexed-by-the-wheel-s-own-lenses.md) and the
[emergent destination metadata design](../specs/2026-12-16-metadata-emergence-design.md#the-placements-contract)
replace the placement's `summary`, `concepts`, and `images` with claims, on
the operator's decision of that day to pay the cost of changing this
contract now, to build the right long-term emergent structure. The tasks
above, and the decisions they carry out, are kept.

D1 and D2 keep the tests they make: that a gathering saves the placement,
and that a working placed in the circle is published placed. Where either
check is still outstanding when the claim contract lands, and no evidence
from a qualifying working under the former contract was saved, make it on
the first qualifying working under the claim contract:

- **D1.** At its gathering, check that the file holds the claim shape: a
  `line`, with any `[[claim]]` and `[[candidate]]` records.
- **D2.** At its publication, compare the live `entry.toml` with the saved
  intake copy and the routine's report: the line carried, each claim carried
  once any `takes` claim was read, and each resolved candidate attached or
  queued as the routine gives.

A working that the routine's fallback placed shows nothing about whether
the circle places its workings, so wait for one the circle placed.
