# The re-pass of the published first castings: implementation plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Bring each of the twelve published first castings within
`site/voice.md`, by a cut, a recast, or a fix of fact, and record the
decisions that the pass rests on.

**Architecture:** Thirteen patches to `main` and a fourteenth for the
evidence. The first holds the records: two amended ADRs, the routine, the
site's reference, and two sentences of the voice reference. Each of the
next twelve holds one entry, with its `corrected` day, the voice
reference's example where the entry gives one, and the glossary sentences
its cuts make untrue. Each is reviewed by a model of another family,
merged, published, and checked live before the next is opened.

**Tech stack:** Markdown and TOML under `entries/`, `site/`, and `docs/`;
the repository's `target/bin/site` and `bin/check`; `agy` for the outside
review; the WeForge pack's `weforge-method.radicle` and
`weforge-method.ship` skills for the patches.

The design is
[2026-12-05-entries-voice-design.md](../specs/2026-12-05-entries-voice-design.md),
approved by the operator on 2026-12-05 (17:41Z). This plan restates none
of its rules: a task names the rule by the design's section.

All commands run from the repository's root. A commit's subject is one
imperative sentence with no prefix, by `AGENTS.md`.

**What this plan does not hold.** The new wording of a recast sentence is
made when its entry is passed, and is read then by the outside reviewer
against the published text. A plan that held the wording would move the
whole pass into itself, before that reading. So each entry's task gives
the act for every sentence the audit lists, and what the recast must keep
and must lose, and not its final words.

**The audit's list.** It is the comment of 2026-12-04 (23:09Z) on the
closed bead of bridges-voice's audit, in this repository's scope of the
city's store. Its sentences are numbered 1 to 100, and its fifteen places
near the line are listed after them. A task names a sentence by its
number and by the words it opens with.

---

## The files

| File | Responsibility |
|---|---|
| `docs/adr/0014-…md` | amended: the re-pass of voice |
| `docs/adr/0013-…md` | amended: Field notes are the station's in meaning |
| `README.md` | the two records' status in the table of decisions |
| `docs/site.md` | "A station's faces", and when `corrected` is set |
| `docs/new-entry.md` | the gate on `field-notes.md`; the new section on a re-pass |
| `site/voice.md` | clause D's two sentences and reason; later, three mended examples and one made-up example |
| `entries/<n>-<face>/*.md`, `entry.toml` | each entry's pass, and `corrected` |
| `site/glossary.toml`, `site/glossary-readings.md` | a sentence a cut makes untrue; a term no text uses |
| `docs/evidence/2026-12-entries-voice.md` | new: the change's evidence |

---

## The procedure for an entry

Tasks 2 to 13 each run these steps on one entry, with what the task
gives. `<e>` is the entry's directory, as `entries/3-tide-basin`.

- [ ] **P1: Start from `main`.**

```sh
git fetch rad
git status --short            # expect nothing
git merge --ff-only rad/main  # the hand's branch follows main between patches
```

- [ ] **P2: Pass the naming sections, the Reflections, and the Field
  notes,** by the task's table and the design's
  [How a section is mended](../specs/2026-12-05-entries-voice-design.md#how-a-section-is-mended).
  Read each section first against `site/voice.md` and the matching pair of
  `site/voice-passages.md`. A section that empties loses its file
  (`git rm <e>/field-notes.md`).

- [ ] **P3: Read the Morphology against the face's code,** by
  `docs/new-entry.md`, step 6: each color, count, cadence, font, and
  position in `<e>/crafting.md` against
  `faces/<face>/face/watchface.xml` and the images under
  `faces/<face>/face/assets/drawable/`. Where they differ, write the text
  to the code. Check the same way any fact of form a recast keeps in
  another section.

- [ ] **P4: The reference's examples.** Find what `site/voice.md` quotes
  from the entry, and confirm that every quoted run of words still stands
  in the entry as quoted, or is one the task says is mended:

```sh
grep -n "<the entry's name>" site/voice.md
```

- [ ] **P5: The glossary.** Find the definitions that name the entry, and
  read each "Here …" sentence against the entry as it now stands:

```sh
grep -n "<the entry's name>" site/glossary.toml | cut -c1-160
```

  A sentence made untrue is reworded to what the entry still says. A term
  whose last use the pass removed is taken out of `site/glossary.toml`
  with its reading in `site/glossary-readings.md`, since the glossary is
  the home of the terms the site uses (`docs/site.md`, "The glossary").
  Whether a term is still used is read from the rendered site:
  `sh tools/glossary-links.sh list | grep -F '#<the term's anchor>'`
  prints a line for each page that still links it. A
  sealed term whose definition changed is read again and sealed by
  `skills/glossary-pass/SKILL.md`, its section on a term changed after
  its reading.

- [ ] **P6: Set `corrected`** in `<e>/entry.toml` to the day the patch
  will go live, in UTC, on the line after `published`, where the entries
  that have one keep it. Where the patch lands on a later day, move the
  day.

- [ ] **P7: Check.**

```sh
sh tools/build-tool.sh site
target/bin/site check
sh tools/glossary-links.sh diff --against rad/main || true   # exits 1 when a link changed
bin/check
```

  Expected: `site check` prints no problem; `glossary-links` lists the
  links made and unmade, which go in the patch's description; `bin/check`
  ends `bin/check: everything passes`. A step of `bin/check` that times
  out at five minutes is retried: the build runs on the compute host's
  two slots.

- [ ] **P8: Commit,** with the entry's name in the subject:

```sh
git add -A entries/ site/ && git status --short
git commit   # subject: "Pass <Name> again against the voice reference"
```

  The body gives, by the audit's numbers, what was cut, recast, kept, or
  fixed, and names nothing a private file holds.

- [ ] **P9: Open the patch,** by `weforge-method.radicle`. Its
  description is printable ASCII with no double quote or backslash, so it
  names sentences by the audit's numbers and by section and paragraph,
  and quotes none. It holds: the act for each numbered sentence and each
  place near the line; anything the hand found beyond the list; each fact
  of form corrected; each glossary sentence or term changed; and the term
  links made or unmade.

- [ ] **P10: The outside review.** Write the brief to a file in the
  session's scratch directory and run it from the repository's root:

```sh
agy --mode plan --output-format json \
  --model gemini-pro-orchestrator-neon \
  --settings '{"orchestrator":{"planner":"Gemini 4 Neon (High)","executor":"Gemini 4 Hydrogen (High)"}}' \
  --print-timeout 25m -p "$(cat "$BRIEF")" </dev/null > "$OUT" 2> "$ERR"
```

  The brief tells the reviewer: to work read-only and never to open
  `sigil-workings`; to read `site/voice.md`, `site/voice-passages.md`,
  the design, and this entry's files as `git show rad/main:<e>/<file>`
  gives them beside the files as the working tree holds them; and to
  report the eight things the design lists under
  [How it is proven](../specs/2026-12-05-entries-voice-design.md#how-it-is-proven),
  each with its place and the words. Afterward read which model ran, by
  `weforge-method.harnesses`, and confirm `git status --short` shows that
  the run changed nothing.

- [ ] **P11: Take the findings.** Check each against the repository
  before taking it. Whatever the reviewer reports as new is one of the
  things a recast may add or a fix of fact, or it is removed. Commit the
  fixes, run P7 again, and update the patch.

- [ ] **P12: Ship,** by `weforge-method.ship`: reshape, the accepting
  review recorded, the merge by fast-forward, then
  `target/bin/site publish` from the merged commit.

- [ ] **P13: Live.** WeForge Pages polls every five minutes.

```sh
n=<n>-<face>
curl -s "https://escapewheel.org/entries/$n/index.md" > "$SCRATCH/twin.md"
curl -s "https://escapewheel.org/entries/$n/" > "$SCRATCH/page.html"
for f in function synthesis formulation crafting reflections field-notes; do
  [ -f "entries/$n/$f.md" ] || { echo "$f: no file"; continue; }
  grep -v '^$' "entries/$n/$f.md" | while IFS= read -r line; do
    grep -q -F -- "$line" "$SCRATCH/twin.md" || echo "$f: NOT LIVE: $line"
  done
done
grep -n '^## ' "$SCRATCH/twin.md"
grep -c -F -- "$CUT" "$SCRATCH/twin.md" "$SCRATCH/page.html"
curl -s https://escapewheel.org/feed.xml > "$SCRATCH/feed.xml"
grep -B2 -A6 "<id>https://escapewheel.org/entries/$n/</id>" "$SCRATCH/feed.xml" | grep -E "<id>|<published>|<updated>"
grep -c -F -- "$CUT" "$SCRATCH/feed.xml"
curl -s https://escapewheel.org/sitemap.xml | grep -A1 "entries/$n/"
curl -s https://escapewheel.org/voice.md | cmp - site/voice.md
```

  `CUT` is a run of words from a sentence the patch removed, with no
  markup in it. Expected: no line prints `NOT LIVE`, so every line of
  every section the entry holds stands in the twin; a section the pass
  removed has no heading there; each count of `CUT` is 0, so the twin, the
  page, and the feed no longer hold the old text; the feed's item shows
  `<id>` and `<published>` as before and `<updated>` at the corrected day;
  the sitemap dates the entry by that day; and `cmp` prints nothing. Then write a note on the change's bead: the entry, the
  merged commit, and that it is live.

---

### Task 1: The records

**Files:**
- Modify: `docs/adr/0014-the-site-keeps-nothing-that-is-no-longer-true.md`
- Modify: `docs/adr/0013-a-face-of-the-wheel-is-a-sibling-at-its-station-or-has-no-station-yet.md`
- Modify: `README.md` (the table of decisions, rows 0014 and 0013)
- Modify: `docs/site.md` ("An entry", on `corrected`; "A station's faces")
- Modify: `docs/new-entry.md`
- Modify: `site/voice.md` (clause D of the Field notes)

- [ ] **Step 1: Amend ADR 0014.** Its Status becomes `Accepted, amended
  2026-12-05.`, followed by this block:

```markdown
Amended 2026-12-05: the operator decided (17:12Z, and 17:41Z on the
design) that a published entry may change in a second way beside the
correction below: a re-pass of voice, which reads the entry against
[the voice reference](../../site/voice.md) and brings it within it. The
limit of 2 December has two guards, one on what may change and one on
whose word changes it. A re-pass relaxes the first for the voice alone.
In place of the operator's word naming each text, it sets a design the
operator approved and a second reader. It keeps the limit's reason, that
no later session rewrites what was observed whenever the reading of it
shifts.

- It may reword a sentence of any section so that the sentence keeps the
  reference, and remove a sentence that the reference refuses, a sentence
  of the Field notes among them. In the Field notes it rewords only where
  the observation reported stays the same.
- It adds nothing of a wear. An addition to a published note is no part
  of a re-pass: it is the rare case, by the operator's guidance of the
  same day, and it enters only at their word naming the text.
- It runs only under a design the operator approved, which names the
  entries it covers and gives its reason. A later session cannot call on
  an earlier design again, or for other entries. The operator does not
  name each sentence.
- Before it lands, each entry is read by a reader other than the session
  that passed it, the published text beside the new, for anything added
  and for any observation changed.
- It sets `corrected`, as a correction does, and the rest of the
  correction's routine holds.

The operator took the hand's recommendation. Its reason: a re-pass runs
only under a design the operator approved, so no session rewrites an
entry on its own judgment, and a record that the history contradicts
would mislead the next session. Chosen over treating each entry as a
correction, which would have the operator read every entry before it
lands, and over changing no record.
[The design](../superpowers/specs/2026-12-05-entries-voice-design.md)
gives the decisions with their times, and
[the routine](../new-entry.md#passing-a-published-entry-again-against-the-voice)
the steps.
```

- [ ] **Step 2: Amend ADR 0013.** Its Status becomes `Accepted, amended
  2026-12-05.`, and this block follows the two lines that begin "Amends":

```markdown
Amended 2026-12-05: the operator decided (17:10Z) that each face keeps
its own entry, and that the Field notes are the station's in meaning and
not in where they are kept. An observation made while wearing any face of
a station is an observation of the station, since to wear any one is to
wear the station. It stands in the entry of the face worn when it was
made. Nothing is put back into an earlier casting's entry, an entry
without Field notes is no gap where a sibling holds them, and no page
gathers a station's analysis. The operator took the liaison's advice,
whose reasons were that siblings share an archetype and little else on
their pages, and that one page for a station would tend to make the
first casting the root. Chosen over one page of analysis for a station.
[The design](../superpowers/specs/2026-12-05-entries-voice-design.md)
gives the decision with the others of that day.
```

- [ ] **Step 3: The README.** In the table under "Decisions", the Status
  cell of rows 0014 and 0013 becomes `Accepted, amended`.

- [ ] **Step 4: `docs/site.md`.** In "An entry", the sentence on
  `corrected` becomes:

```markdown
  `corrected` is set when a published entry's text or tags are corrected,
  or when the entry is passed again against the voice, to the day the
  change goes live, by
  [Correcting a published entry](new-entry.md#correcting-a-published-entry)
  or
  [Passing a published entry again against the voice](new-entry.md#passing-a-published-entry-again-against-the-voice);
  an entry neither corrected nor passed again has none.
```

  Its example's comment on `corrected` becomes "optional: the day it was
  last corrected or passed again". In "The two orders", an item's
  `<updated>` moves when "the entry is corrected or passed again against
  the voice", and the sitemap "dates an entry that has `corrected` by that
  day". In "A station's faces", after the paragraph that begins "A face
  belongs at a station", add:

```markdown
Each face keeps its own entry, and its Field notes with it. The notes are
the station's in meaning: what is observed while wearing any face of a
station is observed of the station, and it stands in the entry of the
face worn when it was observed. Nothing is put back into an earlier
casting's entry, and an entry without Field notes is no gap where a
sibling holds them. This is the operator's decision of 5 December 2026,
recorded in
[ADR 0013](adr/0013-a-face-of-the-wheel-is-a-sibling-at-its-station-or-has-no-station-yet.md).
```

- [ ] **Step 5: `docs/new-entry.md`, the gate.** Under "The sealing is
  the word", `` `entry/` holds its sections, `field-notes.md` among
  them, `` becomes:

```markdown
  set, `entry/` holds its sections, and no
  placeholder is anywhere in it. Field notes are among the sections
  unless the liaison's mail says that the working is published without
  them (the operator's decision of 5 December 2026: an entry need not
  have Field notes, and none is better than notes that are forced). An
  unfinished entry waits, and the liaison hears what it lacks.
```

  In section 2, "Without `wear_closed`, or without
  `entry/field-notes.md`, the entry waits;" becomes:

```markdown
Without `wear_closed`, or without `entry/field-notes.md` (unless the
liaison's mail says that the working is published without Field notes),
the entry waits;
```

  In section 1, after its first paragraph's sentence on a later casting,
  add: "Where the working is published without Field notes, the mail
  says so."

- [ ] **Step 6: `docs/new-entry.md`, the re-pass.** In "Nothing no longer
  true stays", after the sentence that points to "Correcting a published
  entry", add:

```markdown
A published entry is also changed by a re-pass of voice, which
[Passing a published entry again against the voice](#passing-a-published-entry-again-against-the-voice)
gives.
```

  At the file's end, after the section "Correcting a published entry",
  add:

```markdown
## Passing a published entry again against the voice

A published entry may be read again against
[the voice reference](../site/voice.md) and brought within it. This is a
re-pass of voice, the operator's decision of 5 December 2026, recorded in
[ADR 0014](adr/0014-the-site-keeps-nothing-that-is-no-longer-true.md).

- **It runs under a design the operator approved,** which names the
  entries it covers and gives its reason. No session passes an entry
  again on its own judgment, and a design is not called on again, or for
  other entries.
- **It cuts, recasts, or fixes a fact.** A sentence the reference refuses
  is removed, or rewritten without the failure where it carries the
  working's own content. In the Field notes a sentence is reworded only
  where the observation it reports stays the same. A fact of form is
  brought to the face's code, and a citation to its source; no fact of a
  wear is touched.
- **It supplies nothing.** No occasion, baseline, feeling, doubt,
  reading, or event of a wear enters that the published entry does not
  hold. An addition to a published note is no part of a re-pass, and
  enters only at the operator's word naming the text.
- **A section that empties is left out,** and its file removed.
- **The reference's examples stay true.** A failing example the pass
  mends keeps its place in `site/voice.md` and says that it was mended;
  words quoted there as passing stay as quoted.
- **The glossary stays true.** A sentence of a definition that the pass
  makes untrue is reworded or removed, and a sealed term so changed is
  read again.
- **`corrected` is set,** the links are listed, and nothing in
  `sigil-workings` is edited, as for a correction.
- **A second reader reads it before it lands:** a reader other than the
  session that passed it, the published text beside the new, for
  anything added and for any observation changed.

Then check, patch, merge, and publish as steps 8 and 9 give them.
```

- [ ] **Step 7: `site/voice.md`, clause D.** After "A wear with little to
  observe gets a short section, and a nil result is recorded as one.",
  in the same paragraph, add:

```markdown
A nil result is an observation: an absence noticed against an expectation
or a baseline. Where a wear leaves no observation that these clauses
admit, the entry has no Field notes: the section is left out, and none is
made for it.
```

  After the paragraph that begins "The song stands beside the face", add:

```markdown
The section may be left out by the operator's decision of 5 December
2026: the notes are best when they hold only real insights, and a
station's notes may grow at a later casting.
```

- [ ] **Step 8: Check.**

```sh
sh tools/build-tool.sh site && target/bin/site check && bin/check
```

  Expected: no problem, and `bin/check: everything passes`. The cases
  block of `site/voice.md` is untouched, so the check's own test passes
  unchanged.

- [ ] **Step 9: Commit, in two commits.**

```sh
git add docs/superpowers/plans/2026-12-05-entries-voice.md
git commit -m "Plan the re-pass of the published first castings"
git add docs/adr README.md docs/site.md docs/new-entry.md site/voice.md
git commit -m "Record the re-pass of voice, and that an entry need not hold Field notes"
```

- [ ] **Step 10: Patch, review, ship, and live,** as P9 to P13, with
  these differences. The reviewer's brief asks whether each amendment
  says what the design's decisions say, whether the new sentences of
  clause D conflict with any clause or with the companion, and whether
  the routine's two changed lines leave any way to publish an entry whose
  notes are only not yet written. The live check is:

```sh
curl -s https://escapewheel.org/voice.md | cmp - site/voice.md
```

---

### Task 2: Salt & Void (`entries/0-salt-and-void`)

| Audit | Section | Act |
|---|---|---|
| 1 | Formulation, "The line names an established magical operation: …" | Recast: keeps that the line names an established magical operation; loses the clause after the colon, which restates the shared method. |
| 2 | Synthesis, "Before somatic voltage or complex archetypes …" | Cut. The fourth paragraph holds the position. |
| 3 | Synthesis, "This working is that clearing, …" | Recast as what the working names: a banishing, and baseline vacuity. |
| 4 | Synthesis, "It sets a clean perimeter …" | Cut. |
| 5 | Synthesis, "The pairing keeps the banishing from feeling sterile or hollow." | Cut. |
| 6 | Field notes, first paragraph | Cut. |
| 7–9 | Field notes, second paragraph | Cut. |

- [ ] **Steps: run P1 to P13 with this table.**
- The Field notes empty: `git rm entries/0-salt-and-void/field-notes.md`.
  The entry already has no Reflections.
- `site/voice.md`, clause A: the failing example keeps its place and
  becomes: `Fails: Salt & Void, as it stood before its re-pass of voice:
  "I felt noticeably lighter, more energized, and in less pain." It was
  cut in that re-pass, and the entry holds no Field notes.`
- `site/voice.md`, clause 11: its made-up failing example names Salt &
  Void's Field notes, which the entry no longer has. It becomes "the home
  page setting a sentence of Cupel's Field notes beside that entry's
  face."
- Words quoted as passing, which stay: "The qualifiers are postpositive."

### Task 3: Panthera (`entries/1-panthera`)

| Audit | Section | Act |
|---|---|---|
| 10 | Formulation, "The nervous system recognizes feline strength …" | Recast, joined to "Its immediacy is zoological.": keeps feline strength as smooth, integrated kinetic power and grace and not brute strain; loses the nervous system and "requires no conscious translation". |
| 11 | Synthesis, "Once Salt & Void has cleared …" | Cut. The next sentence, "This working is that ignition: …", is reworded so that it stands alone, as what the working names. |
| 12 | Synthesis, "Power is grounded directly in animal musculature …" | Recast: marked as the working's reading of Zos, where the glossary's definition of Zos supports that; else marked as the working's own. |
| 13 | Synthesis, "It operates as immediate physical poise …" | Recast as what it names; "strips away" becomes "without". |
| 14 | Reflections, "With the central ember core …" | Recast as what the form is: the ember core and the lower arc are bound to live heart rate. By position 5 it may say that Panthera is the one face whose code reads the wearer (`grep -l HEART_RATE faces/*/face/watchface.xml` names it alone). Loses "becomes an automatic cue for charging". |
| 15 | Reflections, "Because the encoding is of feline power …" | Cut. Its paragraph's first sentence is cut with it if nothing is left for it to stand on. |
| near | Function, "… without process or duration." | Mended: the phrase is cut. |
| near | Formulation, "The Wheel's statement drops it, …" | Kept: the dropped verb is this working's own. |
| near | Field notes, "I felt a distinct sensation of physical lightness: …" | Kept: it names its baseline. |

- [ ] **Steps: run P1 to P13 with this table.**

### Task 4: Datum Zero (`entries/2-datum-zero`)

| Audit | Section | Act |
|---|---|---|
| 16 | Function, second paragraph, "It clears the inner physiological container, …" | Cut. The sentence before it gives the place. |
| 17 | Formulation, "Egoic isolation is eliminated without traditional mysticism: …" | Recast: keeps "a grounded node neither hoards excess charge nor shocks what it touches"; loses the clause before the colon. |
| 18 | Synthesis, "It unbinds belief and releases neuromuscular tension, …" | Recast as what it names, the premise marked as the Wheel's. |
| 19 | Synthesis, "Calcination burns these narrative commitments …" | Recast as the working's figure, with no effect taken as done. |
| 20 | Synthesis, "Calcination discharges the excess sympathetic heat, …" | Recast as what Calcination names in the Wheel's reading. |
| 21 | Synthesis, "Where that banishing clears the outer ritual vessel, …" | Recast as topology: beneath Salt & Void; Dissolution and Separation follow in the solve. |
| 22 | Reflections, "The reduced letter counts (5, 4, and 10) …" | Recast: keeps the counts and their forms; loses "without triggering the conscious censor". |
| 23–24 | Reflections, third paragraph | Cut. |
| 25–26 | Reflections, fourth paragraph | Cut. |
| 27 | Reflections, "What I learned of the craft: …" | Cut. |

- [ ] **Steps: run P1 to P13 with this table.**
- Words quoted as passing, which stay: "Datum Zero names the discharge of
  excess inflammatory heat"; "The working produced no single dramatic
  peak."; "Full unique consonants (10): T, H, S, M, Y, W, N, D, G, R."
- P3 reads with care the count of cardinal notches against the images of
  the Cardinal Index.

### Task 5: Tide Basin (`entries/3-tide-basin`)

| Audit | Section | Act |
|---|---|---|
| 28 | Synthesis, "Once Calcination has discharged surface reactivity, …" | Cut. |
| 29 | Synthesis, "Intake shifts from active grasping …" | Recast as the intake the working names. |
| 30 | Synthesis, "Narrow, objective tunnel vision loosens, …" | Recast as what the working names. The sentence before it, which the reference quotes, stays as it is. |
| 31 | Synthesis, "It illuminates open inflow …" | Recast as topology: it follows Datum Zero, and Apāna follows it. |
| 32–34 | Reflections, first paragraph | Cut. |
| 35–36 | Reflections, second paragraph | Cut. |
| 37 | Field notes, first paragraph | Kept and reworded, by the design's exception: the connection is what the observer observed, not a fact of Prāṇa; its content words stay; no occasion is given. |
| 38 | Field notes, the name | Fixed: "E.J. Gold". |
| 39 | Field notes, third paragraph | Cut. |

- [ ] **Steps: run P1 to P13 with this table.**
- The Reflections empty: `git rm entries/3-tide-basin/reflections.md`.
- **The book.** Read the second paragraph of the Field notes against the
  book it cites: the chapter's number and title, each page number, and
  each paraphrase.
  Correct the page number in the paragraph's last sentence to the
  printed page, and any paraphrase the text does not bear out. The
  patch's description gives the pages read and names no private file.
- Words quoted as passing, which stay: "Its attention is diffused, a
  reach that is the working's and not the vāyu's."; the station's line,
  which is not the entry's.

### Task 6: Meniscus (`entries/4-meniscus`)

| Audit | Section | Act |
|---|---|---|
| 40 | Function, second paragraph, "It is the quiet, dark counterpart …" | Recast: keeps the counterpart to Tide Basin; the rest becomes topology, Separation following it. |
| 41 | Formulation, "It pairs a physical phase, LIQUID, …" | Recast: keeps the pairing; loses "and so gives the fascia and the nervous system …". |
| 42 | Synthesis, "This working softens encapsulated armor …" | Recast as what it names; the Wheel's reading stays declared. |
| 43 | Synthesis, "Dissolution introduces solvent yield, …" | Recast as what Dissolution names here. |
| 44 | Synthesis, "It works at the exact curved interface …" | Recast: the meniscus as the working's figure, and the tension it names as relaxed. |
| 45–46 | Synthesis, "As older micro-resistances soften …" and "Left storyless, …" | Cut (clause 11). |
| 47 | Synthesis, "It mirrors Tide Basin (Prāṇa) …" | Recast as topology: braided against Tide Basin; loses what restates the Field notes. |
| 48–49 | Reflections, third paragraph | Cut. |
| 50 | Field notes, "It exposed a recurring visual habit …" | Recast by a cut within the sentence: loses "and the stripping away of those rigid templates was its first tangible fruit". |
| 51 | Field notes, "Turned upon the very habits and methods …" | Cut. |
| 52 | Field notes, "Where Calcination discharges loose surface static, …" | Cut. |
| 53–54 | Field notes, third paragraph, last two sentences | Cut. |
| 55–58 | Field notes, fourth paragraph | Cut. |

- [ ] **Steps: run P1 to P13 with this table.**
- The synthesis stays the Wheel's reading and says so; no account of
  alchemy's Dissolution is written in.
- Words quoted as passing, which stay: "Meniscus exposed the hardening of
  a house style."; "I caught the urge to re-forge the face".
- P5: the cut of the Reflections' third paragraph removes the entry's use
  of "cap height". If P7 shows no text of the site links the term, it is
  taken out with its reading.
- P3 reads with care whether the ambient form holds a date.

### Task 7: Nadir (`entries/5-nadir`)

| Audit | Section | Act |
|---|---|---|
| 59 | Formulation, "It bypasses esoteric jargon …" | Cut. |
| 60 | Synthesis, "Vital intake stalls if waste, …" | Cut. |
| 61 | Synthesis, "In yogic physiology, Apāna governs …" | Recast in its second half: what this working names, the cycle completed with zero backflow. |
| 62 | Synthesis, "Unidirectional laminar descent replaces …" | Recast as the descent the working names. |
| 63 | Synthesis, "It clears what has been dissolved, …" | Recast as topology: Samāna follows it. |
| 64 | Reflections, "One-way descent, dissolving to zero opacity …" | Recast: keeps the one-way descent in place of cyclic expansion and contraction; loses "turns every casual glance into a somatic cue …". |
| near | Formulation, "It locks onto the completed discharge itself: …" | Kept. |
| near | Reflections, "Its gravity is without bounce." | Kept. |

- [ ] **Steps: run P1 to P13 with this table.**
- Words quoted as passing, which stay: "The coincidence of that opening
  with this working stood out to me as a synchronicity."
- Nadir stands in the charging strand of Pass 1, by ADR 0017, which
  dropped its tag of clearing before this pass. A recast that tells its
  place tells it so. The entry already has `corrected`, from that change;
  its day is replaced.

### Task 8: Cupel (`entries/6-cupel`)

| Audit | Section | Act |
|---|---|---|
| 65 | Formulation, "Its syntax holds structural polarity without avoidant negation." | Recast: loses "without avoidant negation". |
| 66 | Formulation, "Separatio is itself a parting line …" | Recast: ends at "the exact physical boundary of the operation". |
| 67 | Synthesis, "Calcination burns away volatile reactivity …" | Recast: each operation as what it names in the Wheel's reading, the crossing from alchemy named. |
| 68 | Synthesis, "The parting is achieved by difference of nature, …" | Recast: the step from cupellation to attention marked as the working's. |
| 69 | Synthesis, "Standing between Nadir (Apāna) and Samāna, …" | Recast as topology. |
| 70–71 | Field notes, third paragraph | Cut. |
| near | Function, second paragraph, "… parting what is essential from what is spent before …" | Mended as topology: it completes the triad, and Samāna, Udāna, and Vyāna follow. |

- [ ] **Steps: run P1 to P13 with this table.**
- The metallurgy of cupellation in the synthesis stays as it is.
- Words quoted as passing, which stay: "I found myself performing the
  exact operation of the archetype"; the sentence that opens "Going in".
- P5: the cut of the Field notes' third paragraph removes the entry's use
  of "Fourier transform", whose definition rests on that paragraph. The
  term is taken out with its reading unless another text uses it.

### Task 9: Athanor (`entries/7-athanor`)

| Audit | Section | Act |
|---|---|---|
| 72 | Formulation, "FURNACE anchors the nervous system …" | Recast: FURNACE names steady, contained thermal presence at the core; SYNTHESIS as it stands, its last phrase as a noun. |
| 73 | Synthesis, "Yet intake and clearance alone do not build living tissue." | Cut. |
| 74 | Synthesis, "In this working, assimilation proceeds …" | Recast as what the working names. |
| 75 | Synthesis, "Where Cupel parts essence from dross …" | Recast: what each names. |
| 76–78 | Field notes, first paragraph | Cut. |
| 79 | Field notes, second paragraph | Cut. |
| near | Formulation, "The phrase names the arrived, self-sustaining vessel …" | Kept. |
| near | Synthesis, its first sentence and its last | Mended: the first tells each working by what it names; the last as topology. |

- [ ] **Steps: run P1 to P13 with this table.**
- The Field notes empty: `git rm entries/7-athanor/field-notes.md`.
- `site/voice.md`, clause D: the failing example keeps its place and
  is introduced as "Athanor's second paragraph, as it stood before its
  re-pass of voice", and gains after the quotation: "It was cut in that
  re-pass, and the entry holds no Field notes."
- P5: the definition of Cloisonné rests on the Field notes. The term is
  taken out with its reading unless another text uses it. The definition
  of Chapter ring rests on the Morphology, and stays.

### Task 10: Thermal (`entries/8-thermal`)

| Audit | Section | Act |
|---|---|---|
| 80 | Function, second paragraph, "Standing between Athanor (Samāna) and Vyāna, …" | Recast as topology: the middle link of the charging tail. |
| 81 | Formulation, "BUOYANT anchors the nervous system …" | Recast: BUOYANT names upward lift that requires no straining. |
| 82 | Synthesis, "Once Athanor has gathered clarified substance …" | Cut. |
| 83 | Synthesis, "Where yogic physiology has Apāna discharge downward …" | Recast: the tradition's part kept as the tradition's; "in this working" marks what the working takes the wind as, told as what it names. |
| 84–85 | Field notes, first paragraph, last two sentences | Cut. |
| 86 | Field notes, "Just as Nadir lodged as a downward channel …" | Cut. |
| 87 | Field notes, fifth paragraph | Cut. |
| near | Synthesis, "… it establishes the vertical axis of poise and voice …" | Mended as topology. |
| near | Field notes, "… sending it brought tears of relief …" | Kept. |

- [ ] **Steps: run P1 to P13 with this table.**

### Task 11: Perfusion (`entries/9-perfusion`)

| Audit | Section | Act |
|---|---|---|
| 88 | Function, second paragraph, "Following Thermal (Udāna), …" | Recast as topology: it closes the charging tail and Pass 1; Pass 2 opens on Suññatā. |
| 89 | Synthesis, "Without a fifth current, …" | Cut. |
| 90 | Synthesis, "Vyāna is the omni-directional, pervasive wind …" | Recast: the tradition's part attributed; the reach to blood, lymph, fascia, and nerve tone marked as the working's. |
| 91 | Synthesis, "With the vital-somatic field circulating …" | Recast as topology. |
| 92 | Field notes, "The thought settled alongside …" | Cut. |
| 93 | Field notes, last paragraph | Cut. |
| near | Reflections, second and third paragraphs | Kept. |
| near | Field notes, "During a chaotic, frantic stretch, …" | Kept. |

- [ ] **Steps: run P1 to P13 with this table.**
- `site/voice.md`, clause C: the failing example keeps its place and
  becomes: `Fails: Perfusion's last paragraph, as it stood before its
  re-pass of voice, which opened: "In an unrelated stretch of work". It
  was cut in that re-pass.`
- Words quoted as passing, which stay: the sentence that opens "My first
  impression of Perfusion's deep carmine palette was guarded".
- The entry already has `corrected`; its day is replaced.

### Task 12: Diaphane (`entries/10-diaphane`)

| Audit | Section | Act |
|---|---|---|
| 97 | Synthesis, "Pass 1 seals the body …" | Recast as topology: Pass 1 closes on Vyāna, told by what its five workings name. |
| 98 | Synthesis, "Unlike Animitta, …" | Recast: what Suññatā names beside what Animitta and Appaṇihita name. |
| 99 | Synthesis, "Standing at the head of Pass 2, …" | Recast as topology. |
| 100 | Synthesis, "Only when fixed identity and proprietorship …" | Recast as topology: Chanda follows it; or cut. |
| near | Synthesis, "Yet a unified organism can still be claimed …", and *svabhāva-śūnyatā* beside the canon's term (one place in the audit's list) | Mended: the first marked as the Wheel's reading; the crossing to a later school's term named, as Dzogchen's is. |
| near | Reflections, both paragraphs | Kept. |

- [ ] **Steps: run P1 to P13 with this table.**
- Words quoted as passing, which stay: the passage that opens "As the
  mismatch dawned".
- The entry already has `corrected`; its day is replaced.

### Task 13: Unison (`entries/9-unison`)

| Audit | Section | Act |
|---|---|---|
| 94 | Synthesis, last paragraph | Cut. |
| 95–96 | Field notes, second paragraph | Cut. |
| near | Field notes, first paragraph | Kept. |

- [ ] **Steps: run P1 to P13 with this table.**
- P5: the definition of Amplitude modulation rests on the Field notes'
  second paragraph. The term is taken out with its reading unless another
  text uses it.
- The entry already has `corrected`; its day is replaced. Its page has no
  previous or next, and P13 reads `/entries/9-unison/`.

---

### Task 14: The evidence, and the close

**Files:**
- Create: `docs/evidence/2026-12-entries-voice.md`

- [ ] **Step 1: Write the evidence.** It holds: what the change does; the
  design's outside review, by reference to the design; for the records
  and for each entry, the merged commit, the model that reviewed the
  patch, the count of its findings and what became of them, the last line
  of `bin/check`, and the result of the live check; the counts of
  sentences cut, recast, kept, and fixed, by entry; the glossary terms
  changed or taken out; and what the hand found beyond the audit's list.
  It holds nothing of the notes, and it quotes only what the site
  publishes.

- [ ] **Step 2: Commit, patch, review, and merge** as P8 to P12, with no
  publication, since the file is no page of the site.

```sh
git add docs/evidence/2026-12-entries-voice.md
git commit -m "Record entries-voice's evidence"
```

- [ ] **Step 3: Close.** Close the change's bead. Mail the Mayor once,
  with `--notify`: every entry is live; the change to the pages beyond
  the entries has nothing to build, and why; the operator's proofread
  follows; the change in `sigil-craft` by which a skill writes no Field
  notes where there is no real observation; the question for later of an
  entry pointing to its siblings' Field notes; what the first reading of
  the companion found; and
  that `agy --print-timeout` takes a duration with its unit, for the
  harnesses skill. Then `gc weforge-method close hand`.

---

## What the plan was checked against

- **The design's sections.** The records: Task 1. How a section is
  mended, and near the line: the tables of Tasks 2 to 13. Facts: P3, and
  Tasks 4, 5, 6, and 7. The glossary: P5, and Tasks 6, 8, 9, and 13. The
  reference's examples: P4, and Tasks 2, 9, and 11. How it is proven: P7,
  P10, P11, P13, and Task 1's step 10. The parts: the tasks' order.
- **The audit's numbers.** Every number from 1 to 100 stands in one
  table, and each of the fifteen places near the line.
