# The craft in escapewheel.org: implementation plan

Date: 2026-12-09. Status: planned by a hand the Mayor charged on 2026-12-09,
awaiting the Mayor's approval. Slug: `craft-public`. Home: escapewheel.org,
with parts in sigil-craft, sigil-workings, weforge-commons, and weforge-infra.

**Spec:** `docs/superpowers/plans/2026-12-09-craft-public.md`, this plan
itself. The change was opened with plan, build, and deploy phases and no
brainstorm: the operator gave the outcome whole and asked for no review step
of their own, so the plan holds the design, each choice with its reason, and
its [Intent](#intent) and [Non-goals](#non-goals) stand where a spec's would.

> **For agentic workers:** REQUIRED SUB-SKILL: Use
> superpowers:subagent-driven-development (recommended) or
> superpowers:executing-plans to implement this plan task-by-task. Steps use
> checkbox (`- [ ]`) syntax for tracking. Parts 1, 2, 4, 5, and 6 are in
> rigs, and their beads are derived from this plan. Part 3 is in
> sigil-workings, which is no rig, and is worked by a hand the Mayor
> charges. A step that names the Mayor or the operator is theirs.

**Goal:** escapewheel.org holds the craft under `craft/`, checks and
publishes itself from its own files alone, and is what the crafting circle
reads the craft from, with nothing of the operator's own made public on the
way.

**Architecture:** the craft's files are read once for private matter where
they stand, in sigil-craft, and a manifest of the files that read clear,
each with its SHA-256, is the only door into the public tree: the import
copies exactly those bytes into `craft/` as one new commit, with no
history. `site check` and `site publish` then read the voice's rules from
the tree they check, so a commit is checked by the rules it holds, and the
environment variable `SIGIL_CRAFT` ends. The circle's checkout swaps its
submodule of sigil-craft for one of escapewheel.org, and sigil-craft stays
private, frozen, as the archive of the craft's history to the move.

**Tech Stack:** Rust (`tools/site`), POSIX shell (`tools/test/`), the
craft's own check as it comes (Python 3, see decision 10), git submodules,
Radicle patches, Antigravity CLI (`agy`) for the second reader. The one
program this change writes outside Rust is the reading's scan tool, a
Python 3 script kept privately with the reading's record: it is used once,
on private text, and joins no repository's machinery, which is why it
follows neither
[ADR 0002](../../adr/0002-machinery-built-for-escapewheel-org-is-written-in-rust.md)
nor weforge-commons ADR 0014 (`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`,
`docs/adr/0014-weforge-writes-its-programs-in-rust.md`).

---

## Intent

The operator's standing decision of 2026-12-09, 15:38Z, given through the
liaison, replaces their decision of 2026-12-08 that the craft is private.
The Escape Wheel is one public repository, escapewheel.org: the site, its
entries, and the craft that makes them. The craft moves into it out of
sigil-craft. The crafting circle reads the craft from escapewheel.org.

Their reason: the Escape Wheel should be a self-contained entity. Anyone can
check, build, and publish it from one public repository, so nothing public
depends on private files; that is the ground on which the operator opened
the agents' instructions on 2026-11-04, and the decision of 2026-12-08
collided with it, since from that day this repository's own check and its
publishing command have needed a private checkout. With the rules and the
pages in one repository, each publication's commit also identifies the rules
that checked it, and the craft's consistency over a long practice can be
seen in its history.

What stays private, and why: the operator's working folders in
sigil-workings, which hold their wishes as they form, private field notes,
crafting and song notes, and interviews. The privacy wall around those
folders is what lets the operator speak candidly from the wear, so it
stays. The standing decisions that keep private matter out of public text
hold for what moves: which books are on the operator's shelves, the private
reference, and the notes. Before the craft enters the public tree it is
read once for that.

The glossary procedure and the decision ADR 0007 recorded move with the
craft: the liaison's reading of 2026-12-08, that they are kept privately,
ends with this decision.

What counts as done:

- escapewheel.org is the Escape Wheel's one public repository: the site, its
  entries, and the craft.
- `site check` and `site publish` pass on a fresh clone with nothing private
  supplied: no `SIGIL_CRAFT`, no other private checkout.
- The crafting circle reads the craft from escapewheel.org, and works on
  every day of the change. It opens daily at 14:00Z, usually until about
  17:00Z, and sigil-workings is not touched while a circle is open.
- Nothing of the operator's own went public in the move.

Left to the city by the operator, and settled here: what becomes of
sigil-craft, its history, and its mirror, and with it the earlier change
`sigil-craft-rig`, whose parts are closed and whose epic is still open.

## Non-goals

- **The site's pages do not change.** No page serves the craft, `llms.txt`
  lists none of it, and the operator's cuts of 2026-12-08 from the
  Philosophy page and the colophon stand: their reason was the pages' own
  (what the site does not claim is part of what the work says). Whether the
  site serves the craft's files again is a decision of its own, which this
  change neither makes nor blocks.
- **The craft's rules do not change.** What a skill, the voice reference, or
  the glossary pass asks is as it was. Only where the files live, and what
  they say of their home, changes.
- **sigil-craft's history is not published,** and no history is rewritten
  anywhere.
- **Nothing in a working's folder moves or changes.** sigil-workings changes
  only in its pointer to the craft and in the instructions and README that
  name it.
- **The records withdrawn on 2026-12-08 are not restored to the tree:** ADR
  0007, ADR 0015, and the designs, plans, and evidence that left with them.
  This repository's history keeps them, as ADR 0024 said it would.
- **Dated documents are not rewritten.** A spec, a plan, or an evidence
  record that names sigil-craft says what was true on its day.
- **No GitHub mirror of escapewheel.org is added.**
- **The craft's check is not ported to Rust here** (decision 10).
- **GitHub's copy of sigil-craft is neither archived nor deleted here.** It
  stops being written; what becomes of it is the operator's hand, offered by
  the Mayor.

## What the plan found

Read on 2026-12-09 from escapewheel.org at `c4e5f89`, sigil-craft at
`de901b1`, sigil-workings' tracked tree, weforge-commons at `211dbcc`,
weforge-infra at `42b61a7`, and the city's configuration. Of the private
repositories the plan names files by path and says nothing of what they
hold.

- **`site check` cannot pass without a private file today.** `tools/site/src/check.rs`
  reads the voice reference and its companion from the checkout that
  `SIGIL_CRAFT` names, and `tools/site/src/publish.rs` refuses to publish
  without it. On a copy of this repository's tracked files alone, with an
  empty environment, the built `site check` prints "the voice is not
  checked: SIGIL_CRAFT names no checkout of sigil-craft" and fails. Given
  the variable, the same copy passes, so nothing else of the check reaches
  outside the tree, and the check needs no `.git`.
- **One test already reads the real tree.**
  `the_dedication_is_one_paragraph_that_links_nothing` in
  `tools/site/tests/check.rs` asserts that the repository itself has no
  problem. Once the check reads the reference from the tree, that test
  fails until `craft/voice/voice.md` is there, and passes once the import
  has brought it. The plan's change to the check was tried on the tree and
  taken out again: with it, `cargo clippy` is clean and every test of
  `tools/site` passes except that one, which waits for the import.
- **sigil-craft is small and still.** Its `main` tracks 58 files, 1.7 MB,
  in 204 commits: ten skills under `skills/`, the voice reference and its
  companion under `voice/`, the glossary pass under `glossary/`, its
  `AGENTS.md`, `README.md`, and `docs/workflows.md`, its own check at
  `bin/check` (Python 3), four plugin manifests, the files under
  `docs/evidence/field-notes-voice/`, and the dated designs, plans,
  records, and evidence under `docs/`. It has no open patch, no work in
  progress, and no worktree in use. Six findings are open in its scope.
- **The circle reads the craft through a submodule.** sigil-workings
  carries sigil-craft at `.agents/craft`, from
  `https://github.com/pentaxis93/sigil-craft.git`, the private mirror, and
  links each skill into `.agents/skills`. Antigravity lists a skill whose
  link stays inside the workspace, a submodule included, and not one whose
  link leaves it (the pack's harnesses skill, checked on agy 1.5.20). So
  the craft has to stand inside the circle's workspace, and a link to a
  checkout elsewhere on the host would not do.
- **escapewheel.org can be cloned by anyone over HTTPS.** The seed serves
  it at `https://seed.weforge.build/z3qzBQqJpzAQnQ1NRfUXxUT7eXNb6.git`,
  the address `site publish` already confirms against. A full clone is 21
  MB and took under a second on Babbie. It has no mirror on GitHub.
- **sigil-workings is on GitHub alone** and is no rig. The city changes it
  by a hand that commits on its `main`. Circles run in its one shared
  checkout, `~/src/sigil-workings`, so the city commits nothing there in
  circle hours.
- **The mirror list is the operator's.** weforge-commons ADR 0036 lists
  sigil-craft among the mirrored repositories and says a repository is
  taken off the list only by the operator's decision, which amends the
  record and Babbie's list together. Babbie's list is part of its guest
  configuration, so a change to it reaches Babbie at a restart.
- **What else names the craft's place:** in escapewheel.org, `AGENTS.md`,
  `README.md`, `docs/site.md`, `docs/new-entry.md`, ADRs 0001, 0006, 0014,
  and 0024, `site/glossary.toml`, and `site/glossary-readings.md`, beside
  the tool's sources and tests; in the city, the rig `sigil-craft` in
  `city.toml` and the Mayor's notes that tell a site hand to set
  `SIGIL_CRAFT`; in pentaxis93-nix-config, one check
  (`checks/weforge.nix`) that no unit links a clone's skills into
  Antigravity's global skills. No file of weforge-method or
  weforge-internal names it, and nothing in Babbie's environment sets
  `SIGIL_CRAFT`.
- **`site publish` ends in one of two ways when nothing is wrong.** Where
  the rendering's tree is the one `pages` already holds and the seed
  serves it, it says so and makes no commit; otherwise it commits, pushes,
  and confirms. Either way it has checked the voice first.
- **The private sources' places are public already.** The README of
  pentaxis93-nix-config, a public repository, names the library's copy on
  Babbie and the directory of the private reference's text. The plan names
  those two paths and nothing of what stands under them.
- **The rehearsals.** The submodule change of Part 3, prepared in a clone
  of its own, its cutover in a live checkout, and the way back were run on
  made-up repositories, and the commands in this plan are the ones that
  worked. The import of Task 2.1 was run on made-up repositories, with
  each of its refusals. The scan tool of Task 1.1 was tested on made-up
  files, then run on the real trees to time it: it finishes in under
  fifteen seconds.

## Decisions this plan makes

1. **The craft lives at `craft/`, in the shape it has.** Every file keeps
   its path under that directory: `craft/skills/`, `craft/voice/`,
   `craft/glossary/`, `craft/docs/`, `craft/bin/check`, `craft/AGENTS.md`,
   `craft/README.md`. Reason: the craft's files name each other by
   relative path and its own check reads them by those paths, so a move
   that keeps the shape changes no rule and breaks no link, and one
   directory is one answer to "where is the craft". The alternative,
   spreading its documents into this repository's `docs/`, would mix two
   sets of dated designs whose names already run close, and would change
   every link.
2. **The files come in as one new commit, and sigil-craft's history stays
   private.** Reason: what is published stays published, so the reading
   must cover exactly what goes out. A reading of the tree covers 58
   files. Carrying the history would put every earlier version of every
   file, and 204 commit messages, into a public repository, each of which
   would have to be read as carefully, and one miss could not be taken
   back (library record, 1). The operator's point about the craft's
   history is met from the move on: from the import's commit, every
   change to the craft is in this repository's history beside the pages
   it checked.
3. **sigil-craft is kept, private and frozen, as the archive.** Its
   Radicle repository stays as it is, with its history, and with the
   reading's record as its last work. Reason: it is the only record of how
   the craft came to its present text, and of what the reading held back.
   It leaves the mirror list and stops being a rig, since nothing is
   worked there again (decisions 9 and 14).
4. **The reading: two readers and four scans, before any copy.** Every
   tracked file of sigil-craft is read whole by two readers of different
   model families, neither seeing the other's verdicts, after four
   mechanical scans have listed what a program can find. Reason: a single
   reader of 1.7 MB misses things, the cost of a miss is permanent, and
   the two kinds of check find different things: a scan finds a shared
   sentence or an identifier wherever it is, and a reader judges what a
   passage tells (library record, 3, 4, and 5). The second reader is
   Gemini, the family that already reads the craft every day in the
   circle, so the reading shows the craft to no party that does not see
   it now.
5. **A manifest is the only door.** The reading ends in a list of the
   files that read clear, each with the SHA-256 of its bytes, cut from the
   record's own table of verdicts and merged in sigil-craft. The import
   reads that list from sigil-craft's canonical `main`, refuses it where
   the record's verdicts do not bear it out, and copies only its files,
   refusing any whose bytes differ.
   Reason: the order "read, then publish" should not rest on a builder's
   care. A file nobody read cannot enter, and a file changed after it was
   read cannot enter either.
6. **Two sets, two rules.** The craft's living files (the skills and their
   references, the voice reference and its companion, the glossary pass,
   `AGENTS.md`, `CLAUDE.md`, `README.md`, `docs/workflows.md`, `bin/check`,
   the manifests, and the files under `docs/evidence/field-notes-voice/`)
   must all enter, so one that holds
   private matter is mended in sigil-craft, by the craft's own rules for a
   change, and read again. The dated documents (`docs/superpowers/` and
   the dated files of `docs/evidence/`) enter whole where they read clear
   and stay in the archive whole where they do not; the one change such a
   document may take is that an identifier the patterns scan finds is
   replaced by the words `(identifier withheld)`. Reason: the circle needs
   every living file on the day of the cutover, so none may be left
   behind, while a dated document is a record and is not reworded to make
   it publishable. The dated documents are read as carefully as the
   rules, since designs and evidence carry private detail out with them
   as readily as rules do (library record, 2). A dated document held back can enter later by a patch
   of its own; one let in cannot be taken out.
7. **The check reads the craft from the tree it checks, with no way
   round.** `site check` reads `craft/voice/voice.md` and
   `craft/voice/voice-passages.md` under the root it checks, and
   `site publish` reads them from the commit it publishes. `SIGIL_CRAFT`
   is removed, not kept as an override. Reason: an override would keep the
   door open for a check that passes only with a file from elsewhere,
   which is the fault this change mends, and with the rules read from the
   published commit, that commit names the rules that checked it, as the
   operator's reason asks.
8. **The circle reads a submodule of escapewheel.org, whole, at
   `.agents/escapewheel.org`, from the seed's HTTPS address, following
   `main`.** The skills' links point into its `craft/skills/`. Reasons:
   the craft has to stand inside the workspace (above); the seed's address
   needs no credential and no new mirror; a whole clone is small; and
   following `main`, as the present submodule does, keeps the rule that a
   change to the craft is live in the next circle. The path names what
   the directory is, since it holds the site's whole repository, and a
   model reads a path as meaning. Three costs are accepted. The recorded
   pointer is not what a circle reads, since the opening follows `main`,
   and it drifts from `main`'s head as the present pointer does, only more
   often, since entries merge daily; nothing depends on it, and a hand that
   changes sigil-workings may bring it level. The clone grows with the
   site, by about the size of each new face; a shallow clone would save
   little, since most of the weight is the tip's own files. And the
   site's `AGENTS.md` stands inside the circle's workspace, as
   sigil-craft's does today: it speaks to a session that changes this
   repository, which a circle never does. The library holds nothing on
   git submodules (library record, Searched), so the mechanics were
   rehearsed instead.
9. **Add the new home, move the reader, prove it, then take the old home
   out of service** (library record, 6 and 7). sigil-craft is frozen from
   the manifest's commit, so the two copies cannot drift: until the
   cutover the circle reads the frozen one, and after it the one in
   escapewheel.org. Everything that retires the old home (the archive's
   notice, the mirror list's change, the old module's removal from the
   shared checkout, the rig's removal, and Babbie's restart with the
   shorter list) waits for the first circle on the new home. Until then
   sigil-craft's `main` stays at the manifest's commit and the way back is
   one revert in sigil-workings ([The way back](#the-way-back)).
10. **The craft's check comes as it is,** to `craft/bin/check`, and
    `bin/check` runs it. Reason: it holds rules of the craft that matter
    on every working, and porting several hundred lines of a careful
    reader to Rust is work of its own that the outcome does not need. ADR 0025 records it as
    the craft's own check, kept in the form it came in, and the plan's
    closing mail names the port to the Mayor as a finding.
11. **ADR 0025 supersedes ADR 0024, which is kept and marked.** ADR 0007's
    decision stays where the craft records it now, beside the glossary
    pass, in one home; ADR 0025 says where. ADRs 0001, 0006, and 0014,
    which name the craft's old place, each take a dated amendment and keep
    their earlier sentences. Reason: this repository's rule
    keeps a superseded record, and one home for a rule is the craft's own
    test.
12. **A change to `craft/` merges outside the circle's hours** once the
    circle reads it. The rule the city keeps for sigil-craft today moves
    with the craft, and `AGENTS.md` says so.
13. **The proof is kept, not run once.** `bin/check` gains a test that
    copies the tracked files to an empty directory and runs `site check`
    there with an empty environment and an empty home, and that fails if
    a living file names `SIGIL_CRAFT` again (library record, 8, 9, and
    10). The deploy also checks and publishes from a fresh clone and
    records it.
14. **Taking sigil-craft off the mirror list rests on the operator's
    decision of 2026-12-09 and their leaving sigil-craft's fate to the
    city.** ADR 0036 asks the operator's decision for it, and this plan
    reads those two as that decision. It is named to the Mayor in the
    plan's closing mail, and Parts 5 and 6 start on the Mayor's word, once
    the liaison has confirmed the reading or the Mayor has judged that the
    delegation covers it. Nothing else of the change waits on them: until
    Babbie's list changes, the mirror copies a repository that no longer
    moves.

## Answered from the record

Two things the plan could not ask, and how it answered them. Each is named
in the closing mail.

- **The hosted Gemini app.** The `sigil-craft-rig` change kept GitHub's copy
  of sigil-craft because the hosted Gemini app read it, and the operator's
  confirmation asked then was never recorded. Since then every circle has
  run in Antigravity on Babbie, and the charge for this plan names the
  circle as the mirror's reader. The plan takes the hosted app as no longer
  a reader. If it still is, it reads GitHub alone, and escapewheel.org
  would need a mirror there by a decision of the operator's under ADR 0036:
  a part to add, which nothing here blocks.
- **What a book named in the craft tells.** The standing decision is that
  which books are on the operator's shelves is private. A craft file that
  cites a published work says nothing of the shelves by citing it; a file
  that names a book as held, by a path, a file's name, a checksum, a
  catalogue's slug, or a citation record, does. The reading holds back the
  second and, where it cannot tell, holds the file and names its path to
  the Mayor for the liaison.

## Library

The need: how to move a privately kept body of documents into a public
repository that others read every day, so that nothing private is
published, every reader keeps working, and a clean clone proves the public
repository needs nothing private; answered at the level of a decision
between techniques.

The library was read, and the record holds the passages cited:
`pentaxis93-library: citations/escapewheel.org/2026-12-09-craft-public.md`.
It informed five of this plan's choices, each marked above by the passage's
number: the fresh import, the reading of the dated documents with the
rules, the scan before the reading with two readers, the order of the
cutover with a recorded condition for retiring the old home, and a proof
that runs with every check. It held nothing on git submodules
or on carrying history between repositories, and the record lists what was
searched. The record lists three corrections to the catalogue.

## Order

Part 1 → Part 2 → Part 3 → Parts 4, 5, and 6. The deploy's D1 and D2 may
follow Part 2 at once; D3 and D4 follow the parts.

- Part 2 starts only when Part 1's patch is merged to sigil-craft's `main`:
  its first task reads the manifest and the record from there and refuses
  without them.
- Part 3 starts when Part 2 is merged and the seed serves it. Its
  preparation may run at any hour; its cutover is outside circle hours;
  and it closes a day later at the earliest, once a circle has run on the
  new home.
- Parts 4, 5, and 6 retire the old home and wait for Part 3 to close.
  Parts 5 and 6 also wait for the Mayor's word (decision 14).

## Global constraints

- **Nothing of the craft enters a public place before Part 1's patch is
  merged:** no file, branch, patch, bead, mail, or log of a public
  repository or the city's scope. Parts 1 and 4 are worked in sigil-craft's
  private scope.
- **Public text names a private file by its path and says nothing of what
  it holds:** this plan, a bead, a mail, a commit message, a patch. A
  finding of the reading is named publicly by its file's path and its kind
  alone. The reading's detail is in its private record.
- **No public text names a book of the library** or a file of the private
  reference.
- **Circle hours.** Between 14:00Z and the circle's close, nothing is
  written in `~/src/sigil-workings` or its git directory, nothing is pushed
  to sigil-workings, and no patch is merged to what the circle reads:
  sigil-craft until the cutover, and `craft/` of escapewheel.org after it.
  A hand reads the clock (`date -u`) before each such step.
- **escapewheel.org's `main` is publishable at every merge.** Part 2 is
  one patch: the craft and the check that reads it land together.
- **No commit or patch carries `Co-Authored-By`, `Claude-Session`, or a
  session link.** A commit's subject is one imperative sentence with no
  prefix.
- **Times** in notes and records come from `date -u +%FT%TZ`, in the
  command that writes them.

## The parts

### Part 1: sigil-craft, the craft is read before it moves

Repository sigil-craft, `rad:z3Sog9utKVCh7LtJbeexN6qzijvgL`, private, a rig
of the city (prefix `sc`), default branch `main`. This part reads every
tracked file of the craft for the operator's own matter, mends the living
files that hold any, and ends in a private record and a manifest of the
files that read clear. Nothing leaves sigil-craft in this part. The
part's beads, notes, and reviews stay in the rig's own scope, and what
they say of a finding is its file's path and its kind.

**What is read for.** A file is flagged where it holds, in the operator's
words or retold, any of these:

- (a) **The notes.** Anything from a working's folder in sigil-workings
  that the working's published entry does not show: a wish as it formed, a
  private field note, a crafting or song note, an interview.
- (b) **The shelves.** A book named as one the operator holds: by a path
  into the library, a file's name, a checksum, a catalogue's slug, a
  citation record, or a statement that it was read there.
- (c) **The private reference.** Its kept text beyond what a page of the
  published site quotes, a file's name in it, or a page image.
- (d) **The operator's life and person.** A name, a contact, family,
  health, work, money, a place they live or go, a date of their life, and
  any other private person.
- (e) **The operator's own record.** Its name, its address, a tool that
  reaches it, or an identifier in it.
- (f) **Accounts and machines.** A credential or token, an account's name
  or identifier at a service, a device's identifier, a private host
  address or tailnet name, and a work-store identifier.

Text that this repository's public history or the published site already
holds, word for word, is public and is not flagged. Where a reader cannot
tell, it flags.

**The two sets.** The living set: `skills/`, `voice/`, `glossary/`,
`AGENTS.md`, `CLAUDE.md`, `README.md`, `docs/workflows.md`, `bin/check`,
`.claude-plugin/`, `.codex-plugin/`, `gemini-extension.json`, and
`docs/evidence/field-notes-voice/`. The dated set: `docs/superpowers/` and
the files `docs/evidence/2026-12-*.md`. `.gitignore` is not moved.

The part is complete when its patch is merged to sigil-craft's `main`
outside circle hours, the manifest lists every file of the living set and
no file the record holds back, and `sha256sum -c` on the manifest passes
at that commit.

**Requirements**

1. The four scans run over every tracked file of sigil-craft's `main`, and
   every hit is settled in the record: mended, held, or shown to be public
   already or no private matter.
2. Two readers of different model families each read every tracked file
   whole against the list above, neither given the other's verdicts.
3. Every tracked file but `.gitignore` has one verdict in the record:
   clear, mended, or held. A file either reader flags is mended or held
   unless the record shows from the public tree that the flagged text is
   public already. A mended file is read again by both readers.
4. Every file of the living set is clear or mended, and none is held. A
   living file that cannot be mended without changing what the craft asks
   stops the part, and the Mayor is told its path.
5. A dated file is clear or held whole, with the one change that an
   identifier the patterns scan finds is replaced by `(identifier
   withheld)`.
6. The record, the manifest, and the scan tool are merged to sigil-craft's
   `main` by its own delivery, outside circle hours. The manifest lists
   exactly the files the record's table calls clear or mended, and from
   its commit sigil-craft's `main` does not move until Part 4.
7. Nothing of the craft, and nothing of a finding beyond a path and a
   kind, is written outside sigil-craft and the build's private scratch.

#### Task 1.1: The scans

**Covers:** 1, 7

**Files:**
- Create: `docs/evidence/craft-public/scan.py`

Every file this task and the next two make, but the tool itself, the
record, and the manifest, is made in the build's scratch directory, outside
the repository. `$scratch` names that directory below.

- [ ] **Step 1: Write the scan tool**

Create `docs/evidence/craft-public/scan.py` with exactly this, and make it
executable:

```python
#!/usr/bin/env python3
"""Scans a tree of text for what it shares with private sources.

    scan.py shared <tree> --private <dir>... [--public <dir>...] [--skip <dir>...]
    scan.py names <cards dir> <texts dir>
    scan.py terms <tree> <terms file>
    scan.py patterns <tree>

shared: each run of WINDOW words of <tree> that a private source also holds
and no public source does. It prints the tree's file, the lines such runs
open on and the private file's path, and never the private text.
names: the terms file for `terms`, on standard output: for each card,
<cards dir>/<slug>/card.md, its slug and each value of its front matter,
and for each <texts dir>/<stem>.txt its stem, as written and with its
hyphens as spaces. A value under five characters, one with neither a letter
nor nine digits, and one of a single lowercase word under twelve letters
are left out, being a year, a mark or a tag and no name.
terms: each place in <tree> that holds a term of the terms file, one term
to a line there, matched whole, without regard to case, and across a line's
end, since a name may be wrapped.
patterns: each line of <tree> that holds an address, a token, a host path
or a work-store identifier, by the patterns below.

Each mode prints one hit to a line and exits 0; a count goes to standard
error. A file that is not UTF-8 text is passed over and counted, and where
it is a file of <tree> it is named on standard error, to be read by eye.
"""

import os
import re
import sys

WINDOW = 8
WORD = re.compile(r"[^\W_]+")
PATTERNS = {
    "an e-mail address": re.compile(r"[\w.+-]+@[\w-]+(?:\.[\w-]+)+"),
    "an IPv4 address": re.compile(r"(?<![\d.])(?:\d{1,3}\.){3}\d{1,3}(?![\d.])"),
    "a tailnet name": re.compile(r"[\w-]+\.ts\.net\b"),
    "a home path": re.compile(r"(?:/var)?/home/[\w.-]+"),
    "a work-store identifier": re.compile(
        r"(?<![\w-])(?:wf|wc|wm|wi|wx|ew|sc)-[a-z0-9]{3,6}(?:\.\d+)*(?![\w-])"
    ),
    "a long token": re.compile(
        r"(?<![0-9A-Za-z+/])(?:[0-9a-f]{32,}|(?=[A-Za-z+/]*\d)[A-Za-z0-9+/]{40,}={0,2})"
        r"(?![0-9A-Za-z+/])"
    ),
    "a key or token in an address": re.compile(
        r"[?&](?:key|token|secret|sig|signature|access_token)=", re.I
    ),
    "a telephone number": re.compile(r"(?<![\w.])\+\d[\d ().-]{8,}\d(?![\w.])"),
}


def files(root, skip=()):
    """Every regular file under root, outside .git and the skipped paths."""
    skip = {os.path.abspath(s) for s in skip}
    if os.path.isfile(root):
        yield root
        return
    for at, dirs, names in os.walk(root):
        dirs[:] = sorted(
            d for d in dirs
            if d != ".git" and os.path.abspath(os.path.join(at, d)) not in skip
        )
        for name in sorted(names):
            path = os.path.join(at, name)
            if os.path.isfile(path) and os.path.abspath(path) not in skip:
                yield path


unread = 0


def text_of(path, named=False):
    """A file's text, or None where it is not UTF-8 text."""
    global unread
    try:
        with open(path, encoding="utf-8") as f:
            return f.read()
    except (UnicodeDecodeError, OSError):
        unread += 1
        if named:
            print(f"scan.py: {path} is not UTF-8 text and was not scanned", file=sys.stderr)
        return None


def runs(text):
    """Each run of WINDOW words, as (the run, the line it opens on)."""
    words = [(m.group(0).lower(), m.start()) for m in WORD.finditer(text)]
    line, at = 1, 0
    for i in range(len(words) - WINDOW + 1):
        start = words[i][1]
        line += text.count("\n", at, start)
        at = start
        yield " ".join(w for w, _ in words[i:i + WINDOW]), line


def shared(tree, private, public, skip):
    held = {}
    for path in files(tree):
        text = text_of(path, named=True)
        if text is None:
            continue
        for run, line in runs(text):
            held.setdefault(run, []).append((os.path.relpath(path, tree), line))
    open_already = set()
    for root in public:
        for path in files(root, skip):
            text = text_of(path)
            if text is None:
                continue
            for run, _ in runs(text):
                if run in held:
                    open_already.add(run)
    hits = {}
    for root in private:
        for path in files(root, skip):
            text = text_of(path)
            if text is None:
                continue
            for run, _ in runs(text):
                if run in held and run not in open_already:
                    for where, line in held[run]:
                        hits.setdefault((where, path), set()).add(line)
    for (where, source), lines in sorted(hits.items()):
        ordered = sorted(lines)
        print(f"{where}:{ordered[0]}: runs of {WINDOW} words opening on {len(ordered)} "
              f"lines, {ordered[0]} to {ordered[-1]}, shared with {source}")
    return len(hits)


def named(value):
    """Whether a card's value can name a book: five characters or more,
    with a letter or nine digits, and no single lowercase word under
    twelve letters."""
    return (len(value) >= 5
            and (re.search(r"[^\W\d_]", value) or len(re.findall(r"\d", value)) >= 9)
            and not re.fullmatch(r"[a-z]{1,11}", value))


def names(cards, texts):
    found = set()
    for slug in sorted(os.listdir(cards)):
        card = os.path.join(cards, slug, "card.md")
        text = text_of(card) if os.path.isfile(card) else None
        if text is None:
            continue
        found.add(slug)
        parts = text.split("\n---", 1)
        if not text.startswith("---") or len(parts) < 2:
            continue
        for line in parts[0].split("\n")[1:]:
            value = line.split(":", 1)[1] if ":" in line else line
            value = value.strip()
            items = re.findall(r'"([^"]*)"|\'([^\']*)\'', value)
            values = [a or b for a, b in items] or [value.lstrip("- ").strip()]
            for v in values:
                v = v.strip()
                if named(v):
                    found.add(v)
    for name in sorted(os.listdir(texts)):
        if name.endswith(".txt"):
            found.add(name[:-4])
            found.add(name[:-4].replace("-", " "))
    for term in sorted(found):
        print(term)
    return len(found)


def terms(tree, listing):
    with open(listing, encoding="utf-8") as f:
        wanted = sorted({line.strip() for line in f if line.strip()}, key=len, reverse=True)
    if not wanted:
        return 0
    found = 0
    pattern = re.compile(
        r"(?<!\w)(?:"
        + "|".join(r"\s+".join(re.escape(w) for w in t.split()) for t in wanted)
        + r")(?!\w)",
        re.I,
    )
    for path in files(tree):
        text = text_of(path, named=True)
        if text is None:
            continue
        for m in pattern.finditer(text):
            line = text.count("\n", 0, m.start()) + 1
            term = " ".join(m.group(0).split())
            print(f"{os.path.relpath(path, tree)}:{line}: holds the term {term!r}")
            found += 1
    return found


def patterns(tree):
    found = 0
    for path in files(tree):
        text = text_of(path, named=True)
        if text is None:
            continue
        for n, line in enumerate(text.split("\n"), start=1):
            for kind, pattern in PATTERNS.items():
                for m in pattern.finditer(line):
                    print(f"{os.path.relpath(path, tree)}:{n}: {kind}: {m.group(0)}")
                    found += 1
    return found


def main(argv):
    if len(argv) >= 3 and argv[1] == "shared":
        groups = {"--private": [], "--public": [], "--skip": []}
        into = None
        for arg in argv[3:]:
            if arg in groups:
                into = groups[arg]
            elif into is None:
                break
            else:
                into.append(arg)
        else:
            if groups["--private"]:
                n = shared(argv[2], groups["--private"], groups["--public"], groups["--skip"])
                print(f"scan.py: {n} pairs of files share text; {unread} files passed over",
                      file=sys.stderr)
                return 0
    elif len(argv) == 4 and argv[1] == "names":
        n = names(argv[2], argv[3])
        print(f"scan.py: {n} names; {unread} files passed over", file=sys.stderr)
        return 0
    elif len(argv) == 4 and argv[1] == "terms":
        n = terms(argv[2], argv[3])
        print(f"scan.py: {n} terms found; {unread} files passed over", file=sys.stderr)
        return 0
    elif len(argv) == 3 and argv[1] == "patterns":
        n = patterns(argv[2])
        print(f"scan.py: {n} patterns found; {unread} files passed over", file=sys.stderr)
        return 0
    print(__doc__, file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv))
```

- [ ] **Step 2: Prove the tool on made-up files**

In the part's worktree, name the tool, `scan=$(git rev-parse
--show-toplevel)/docs/evidence/craft-public/scan.py`. Then, in scratch:

```sh
cd "$scratch"
mkdir -p t/tree/skills t/private/notes t/private/skip t/public t/cards/a-made-up-book t/texts
cat > t/tree/skills/a.md <<'EOF'
# A made-up skill

The dial turns once and the copper hand comes round to the mark again today.
Write to zorp@example.org or 10.1.2.3, see sc-ab12.3 and /var/home/zorp/notes.
The entry says the ring is still while the hand keeps its slow turn.
It is told in The Made-Up
Book of Marks, and in zorp talk.
EOF
printf 'Private: the copper hand\ncomes round to the mark again today, I thought.\n' > t/private/notes/n.md
printf 'The entry says the ring is still while the hand keeps its slow turn.\n' > t/private/notes/published.md
cp t/private/notes/published.md t/public/entry.md
cp t/tree/skills/a.md t/private/skip/copy.md
printf -- '---\ntitle: "The Made-Up Book of Marks"\nauthors: ["Zorp Quim"]\nkind: book\nyear: 2026\ntags: ["marks", "made-up-things"]\nfile: a_made_up_book.epub\n---\n\nA card.\n' > t/cards/a-made-up-book/card.md
printf 'x\n' > t/texts/zorp-talk.txt
printf '\377\376\000' > t/tree/skills/image.bin
python3 "$scan" shared t/tree --private t/private --public t/public --skip t/private/skip
python3 "$scan" names t/cards t/texts > t/terms.txt
python3 "$scan" terms t/tree t/terms.txt
python3 "$scan" patterns t/tree
```

Expected: `shared` prints one line, naming `skills/a.md:3` and
`t/private/notes/n.md`, and nothing for the sentence the public file also
holds or for the skipped copy. `t/terms.txt` holds seven lines, the title,
the author, the slug, the file's name, `made-up-things`, `zorp talk`, and
`zorp-talk`, and none of `book`, `marks`, and `2026`. `terms` prints two lines: the
title at `skills/a.md:6`, found across the line's end, and `'zorp talk'` at
line 7. `patterns` prints four lines: an e-mail address, an IPv4 address, a
home path, and a work-store identifier. Each run names `image.bin` on
standard error as not scanned.

- [ ] **Step 3: Export the trees and run the four scans**

Export the craft's tree and the site's, so that the scans read tracked
files of each `main` and nothing else. Each scan's standard error holds its
count and the name of any file of the tree it could not read as text:

```sh
cd "$scratch"
craft=~/src/sigil-craft
site=~/src/escapewheel.org-fresh-root
workings=~/src/sigil-workings       # the circle's checkout
library=~/.local/share/library      # the library's copy on this host
reference=/gold-reference/text      # the private reference's text
git -C "$craft" fetch -q rad
at=$(git -C "$craft" rev-parse refs/remotes/rad/main)
mkdir tree && git -C "$craft" archive "$at" | tar -x -C tree
git -C "$site" fetch -q rad
mkdir public && git -C "$site" archive refs/remotes/rad/main | tar -x -C public

# 1. Text shared with a private source and with no public one.
python3 "$scan" shared tree --private "$workings" "$reference" "$library" \
  --public public --skip "$workings/.agents/craft" > shared.out 2> shared.err

# 2. The library's and the reference's names.
python3 "$scan" names "$library/books" "$reference" > terms.txt
python3 "$scan" terms tree terms.txt > terms.out 2> terms.err

# 3. Addresses, tokens, host paths, and work-store identifiers.
python3 "$scan" patterns tree > patterns.out 2> patterns.err

# 4. Secrets, by the scanner the mirror service runs before a push.
free -m | awk '/^Mem:/ { exit !($7 >= 1024) }' || echo "wait: less than 1 GiB is available for Nix" >&2
nix shell nixpkgs#gitleaks --command gitleaks detect --no-git --redact \
  --source tree --report-path gitleaks.json > gitleaks.log 2>&1
ran=$?
[ "$ran" -le 1 ] && [ -s gitleaks.json ] || echo "the secrets scan did not run: exit $ran" >&2
```

The private sources are read by the program alone: do not open a working's
folder, the reference's text, or a book to look at a hit. `shared` names
the craft's file and line and the private file's path, which is enough to
judge the craft's own passage. `terms.txt` holds the library's catalogue and
stays in scratch: it is not committed, it is shown to no reader, and it is
removed when the part closes. `gitleaks` ends with 0 where it finds nothing
and 1 where it finds something, and writes its report either way; any other
ending, or no report, is a scan that did not run, and it is run again. A
scan that did not run is not a scan that found nothing. A file that a scan
names as not scanned is read by eye in Task 1.2, by both readers.

- [ ] **Step 4: Commit the tool**

```sh
git add docs/evidence/craft-public/scan.py
git commit -m "Add the scan tool of the reading that precedes the craft's move"
```

Verify: Step 2's commands print what it expects; Step 3 leaves
`shared.out`, `terms.out`, `patterns.out`, and `gitleaks.json` in scratch,
each from a run whose `.err` or log shows that it ran; and the build's
notes name the commit `$at` and the version `gitleaks version` prints.

#### Task 1.2: The two readings

**Covers:** 2, 7

**Files:**
- None in the repository; the readers' verdicts are kept in scratch.

- [ ] **Step 1: Write the readers' brief**

In scratch, write `criteria.md`: the list (a) to (f) of this part, its
rule for text that is public already, and its rule that a doubt is a flag,
word for word from this part. Add the form of an answer: one line for each
file, `<path>: clear`, or `<path>: flag <line numbers>: <letter>`, with one
flag line for each passage.

- [ ] **Step 2: List the files and cut the batches**

```sh
cd "$scratch/tree"
find . -type f ! -path './.gitignore' | sed 's|^\./||' | sort > ../files.txt
python3 - <<'EOF'
import os
limit, batch, size, n = 200_000, [], 0, 1
def close():
    global batch, size, n
    if batch:
        with open(f"../batch-{n:02d}.txt", "w") as f:
            f.write("\n".join(batch) + "\n")
        batch, size, n = [], 0, n + 1
for path in open("../files.txt").read().split("\n"):
    if path:
        weight = os.path.getsize(path)
        if batch and size + weight > limit:
            close()
        batch.append(path)
        size += weight
close()
EOF
cat ../batch-*.txt | sort | diff - ../files.txt
```

Expected: the last command prints nothing: every file is in one batch. A
file larger than the limit stands in a batch of its own or closes one.

- [ ] **Step 3: The first reader**

The first reader is the worker's own model family. For each batch, a fresh
reader is given `criteria.md` and the batch's paths and nothing else: not
the scans' output, not another batch's verdicts, and not the second
reader's. It reads every file of the batch whole. Collect the lines in
`reader-a.out`, and note the model's ID.

- [ ] **Step 4: The second reader**

The second reader is Gemini, through `agy`, as the pack's harnesses skill
gives a print-mode run. Read that skill's file on `agy` whole first. Run
from the exported tree, which declares no plugin, one run for each batch,
with the criteria in the prompt, so that the run reads nothing outside the
tree:

```sh
cd "$scratch/tree"
for batch in ../batch-*.txt; do
  PROMPT="$(cat ../criteria.md)

Read each of these files whole, from this directory, and answer in the form
above and with nothing else. Flag when in doubt. Change no file. The files:
$(cat "$batch")"
  agy --mode plan --output-format json \
    --model gemini-pro-orchestrator-neon \
    --settings "{\"orchestrator\":{\"planner\":\"Gemini 4 Neon (High)\",\"executor\":\"Gemini 4 Hydrogen (High)\"},\"trustedWorkspaces\":[\"$(pwd -P)\"]}" \
    -p "$PROMPT" </dev/null > "../reader-b.$(basename "$batch" .txt).json"
done
```

Read each run's `status` and `response`; where the response links a plan
under `brain/<conversation id>/`, the answer is in that file. Read what
each run used, as the harnesses skill gives, and note it. A run that ended
in `ERROR`, or that answered for fewer files than its batch, is run again.
Collect the lines in `reader-b.out`. Then remove these runs' conversations,
and no other, since each holds the craft's text:

```sh
python3 -c 'import json, sys
for f in sys.argv[1:]:
    print(json.load(open(f))["conversation_id"])' ../reader-b.*.json > ../conversations.txt
xargs agy conversations clean --dry-run < ../conversations.txt
xargs agy conversations clean --yes < ../conversations.txt
```

The dry run lists exactly the identifiers of `conversations.txt` before the
second command is run.

Verify: `cut -d: -f1 reader-a.out | sort -u | diff - files.txt` prints
nothing, the same command on `reader-b.out` prints nothing, and the build's
notes name both readers' models as the runs recorded them.

#### Task 1.3: The verdicts, the mends, the record, and the manifest

**Covers:** 1, 3, 4, 5, 6, 7

**Files:**
- Modify: any file of the living set that the reading mends
- Modify: any dated file with an identifier withheld
- Create: `docs/evidence/craft-public/reading.md`
- Create: `docs/evidence/craft-public/manifest.sha256`

- [ ] **Step 1: Settle every scan hit and every flag, and commit the mends**

For each hit of the four scans and each flag of either reader, read the
craft's passage and settle it:

- **Public already:** the same words stand in escapewheel.org's tracked
  tree or its history (`git -C ~/src/escapewheel.org-fresh-root log
  -S'<a phrase>' --oneline refs/remotes/rad/main` finds them), or the hit
  is no private matter, such as a public address of a public service. The
  record says which.
- **A living file:** mend it. The mend takes the private matter out and
  keeps what the craft asks; it is a change to the craft, held to this
  repository's `AGENTS.md`, its test for any change included. A detail a
  circle needs and that cannot be public belongs in the circle's own
  private instructions: name it in the build's notes for Part 3, and do
  not write it here.
- **A dated file:** where the hit is an identifier the patterns scan
  found, replace it with `(identifier withheld)`. For anything else, hold
  the file whole.
- **A doubt:** hold a dated file; for a living file, stop, and tell the
  Mayor the file's path and the letter of the kind.

When every hit and flag is settled, check and commit the changed files of
the craft, and nothing from scratch:

```sh
bin/check
git add -u
git commit -m "Take out of the craft what the reading before its move found"
```

Expected: `bin/check: everything passes`. The message says nothing of what
was found. Where nothing was mended, there is no commit.

- [ ] **Step 2: Read the changed files again**

Export the new `HEAD` to a fresh directory of scratch, run the four scans
of Task 1.1 on it, and give every file the commit changed (`git diff
--name-only "$at" HEAD`), whole, to both readers again, as Task 1.2 did,
the dated files with an identifier withheld among them. Repeat Step 1 and
this step until both readers answer `clear` for every living file and no
hit is unsettled.

- [ ] **Step 3: Write the record**

Create `docs/evidence/craft-public/reading.md` in this form, with one row
for every tracked file but `.gitignore` and the files of
`docs/evidence/craft-public/`. The table's first column holds the path
alone, in backticks, and its third column one word:

```markdown
# The reading before the craft's move

- read: <date -u +%F>, at sigil-craft `<the commit the tree was exported from>`
- mended in: `<the commit of Step 1>`, or none
- for: the change craft-public, by the operator's decision of 2026-12-09
- first reader: <model ID>
- second reader: <models, as the runs recorded them>
- scans: shared text, names, patterns, and gitleaks <version>; the sources
  each read, by path

## Verdicts

| File | Set | Verdict | Kind | Why |
| --- | --- | --- | --- | --- |
| `<path>` | living or dated | clear, mended, or held | (a) to (f), or none | one line |

## Held

Each held file, the passage by its lines, and what it tells.

## Mended

Each mended file and what was taken out.

## Hits shown public or no matter

Each scan hit settled so, and where the public tree holds the words.
```

- [ ] **Step 4: Write the manifest from the record**

From the repository's root, with the lists in scratch. The manifest is cut
from the record's own table, so that the two cannot disagree:

```sh
record=docs/evidence/craft-public/reading.md
git ls-files | grep ' '                                  # nothing: no path holds a space
awk -F'|' '/^\| `/ { gsub(/[ `]/, "", $2); gsub(/ /, "", $4); print $4 "\t" $2 }' \
  "$record" > "$scratch/verdicts.tsv"
cut -f1 "$scratch/verdicts.tsv" | sort -u                # clear, held, mended, and no other word
cut -f2 "$scratch/verdicts.tsv" | sort > "$scratch/rows.txt"
git ls-files | grep -v -e '^\.gitignore$' -e '^docs/evidence/craft-public/' \
  | sort > "$scratch/tracked.txt"
diff "$scratch/rows.txt" "$scratch/tracked.txt"          # nothing: one row for each tracked file
awk -F'\t' '$1 == "clear" || $1 == "mended" { print $2 }' "$scratch/verdicts.tsv" \
  | sort > "$scratch/cleared.txt"
awk -F'\t' '$1 == "held" { print $2 }' "$scratch/verdicts.tsv" | sort > "$scratch/held.txt"
xargs -d '\n' sha256sum < "$scratch/cleared.txt" > docs/evidence/craft-public/manifest.sha256
sha256sum -c --quiet docs/evidence/craft-public/manifest.sha256
cut -c67- docs/evidence/craft-public/manifest.sha256 | sort > "$scratch/listed.txt"
for p in skills voice glossary AGENTS.md CLAUDE.md README.md docs/workflows.md \
         bin/check .claude-plugin .codex-plugin gemini-extension.json \
         docs/evidence/field-notes-voice; do
  git ls-files -- "$p"
done | sort > "$scratch/living.txt"
comm -12 "$scratch/held.txt" "$scratch/listed.txt"       # nothing: no held file is listed
comm -23 "$scratch/living.txt" "$scratch/listed.txt"     # nothing: every living file is listed
```

Expected: the first command prints nothing; the verdicts are the three
words alone; `diff` prints nothing, which also shows no file has two rows;
`sha256sum -c` prints nothing; and the two `comm` lines print nothing.

- [ ] **Step 5: Check, commit, and deliver**

```sh
bin/check
git add docs/evidence/craft-public/reading.md docs/evidence/craft-public/manifest.sha256
git commit -m "Record the reading that precedes the craft's move, with its manifest"
git status --porcelain
```

Expected: `bin/check: everything passes`, and a clean status: nothing of
scratch is in the repository. No file of the craft changes after Step 4:
a change after it means Steps 2 to 4 again. The patch's title and
description say nothing of what was found. Deliver the patch as this
repository's `AGENTS.md` gives, and merge it outside circle hours. Then
remove the scratch files: the exported trees, the scans' outputs,
`terms.txt`, the lists, and the readers' outputs.

Verify: at sigil-craft's merged `main`, `sha256sum -c --quiet
docs/evidence/craft-public/manifest.sha256` prints nothing, and Step 4's
`diff` and its two `comm` commands, run again there, print nothing.

### Part 2: escapewheel.org, the craft enters and the check reads it from the tree

Repository escapewheel.org, `rad:z3qzBQqJpzAQnQ1NRfUXxUT7eXNb6`, public, a
rig of the city (prefix `ew`), default branch `main`. This part brings the
cleared files into `craft/`, turns the voice's check to read them from the
tree it checks, brings the craft's text and this repository's living
documents true to the new home, records the decision, and adds the test
that keeps the repository checking itself from its own files. It is one
patch, so `main` passes `bin/check` and can be published before it and
after it.

The part is complete when its patch is merged, `bin/check` passes with
`SIGIL_CRAFT` unset, and `craft/` holds exactly the manifest's files as
Task 2.3 left them.

**Requirements**

1. `craft/` holds every file of the manifest at sigil-craft's canonical
   `main`, at the same path under `craft/`, and no other file; the import's
   commit holds each with the manifest's bytes.
2. `site check` reads the voice reference and its companion from
   `craft/voice/` under the root it checks, and `site publish` from the
   commit it publishes. Neither reads the environment or another checkout
   for them, and `SIGIL_CRAFT` is named by no source file of the tools.
3. No file under `craft/` says that the craft is private or kept in
   sigil-craft, and each names the craft's paths as they are in this
   repository and in the circle's checkout.
4. `python3 craft/bin/check` passes, and `bin/check` runs it.
5. `AGENTS.md`, `README.md`, `docs/site.md`, `docs/new-entry.md`,
   `site/glossary.toml`, and `site/glossary-readings.md` name the craft's
   place as it is; ADR 0025 records the decision; ADR 0024 is marked
   superseded; ADRs 0001, 0006, and 0014 each say so by a dated amendment
   that keeps their earlier text; and the README's index agrees.
6. `bin/check` runs a test that passes only where `site check` passes on a
   copy of the tracked files alone, with an empty environment and an empty
   home, and where no living file names `SIGIL_CRAFT`.
7. `docs/evidence/2026-12-craft-public.md` records the import: the
   commit of sigil-craft it was taken from, the count of files entered and
   of files held, the two readers by model, and the scans by kind, naming
   the private record by its path.
8. No dated document of this repository is changed, and no page of the
   site.

#### Task 2.1: Bring the craft in, each file as its reading cleared it

**Covers:** 1

**Files:**
- Create: `craft/` and every file of the manifest under it

- [ ] **Step 1: See the test that waits for the craft**

Nothing to change yet. Note that after Task 2.2 the test
`the_dedication_is_one_paragraph_that_links_nothing` reads
`craft/voice/voice.md` of this tree, and that this task is what gives it
the file.

- [ ] **Step 2: Import by the manifest**

Save this as `import.sh` in the build's scratch directory and run it from
the repository's root, as `sh <scratch>/import.sh ~/src/sigil-craft`:

```sh
#!/bin/sh
# Copies into craft/ each file of the reading's manifest, from sigil-craft's
# canonical main, and refuses a manifest that the record's verdicts do not
# bear out, a file that is missing there, one whose bytes are not the
# manifest's, one that is no regular file, and a path that would leave craft/.
#
# Usage, from this repository's root: sh import.sh <sigil-craft's checkout>
set -eu
[ $# -eq 1 ] || { echo "usage: sh import.sh <sigil-craft's checkout>" >&2; exit 2; }
craft=$1
record=docs/evidence/craft-public
[ ! -e craft ] || { echo "import: craft/ is already here" >&2; exit 1; }
git -C "$craft" fetch -q rad
at=$(git -C "$craft" rev-parse refs/remotes/rad/main)
tmp=$(mktemp -d)
whole=no
trap 'rm -rf "$tmp"; [ "$whole" = yes ] || rm -rf craft' EXIT
git -C "$craft" show "$at:$record/manifest.sha256" > "$tmp/manifest" &&
    git -C "$craft" show "$at:$record/reading.md" > "$tmp/reading" || {
    echo "import: sigil-craft's main at $at has no manifest and record; Part 1 is not merged" >&2
    exit 1
}
# The manifest lists exactly the files the record's table calls clear or mended.
awk -F'|' '/^\| `/ { gsub(/[ `]/, "", $2); gsub(/ /, "", $4)
    if ($4 == "clear" || $4 == "mended") print $2 }' "$tmp/reading" | sort > "$tmp/cleared"
cut -c67- "$tmp/manifest" | sort > "$tmp/listed"
[ -s "$tmp/listed" ] && cmp -s "$tmp/cleared" "$tmp/listed" || {
    echo "import: the manifest and the record's verdicts do not agree" >&2
    exit 1
}
count=0
while read -r sum path; do
    case $path in
    /* | *..* | "$record"/* | .gitignore | "")
        echo "import: the manifest names $path, which may not enter" >&2
        exit 1 ;;
    esac
    mode=$(git -C "$craft" ls-tree "$at" -- "$path" | cut -d' ' -f1)
    case $mode in
    100644 | 100755) ;;
    *)
        echo "import: $path at $at is no regular file (mode ${mode:-none})" >&2
        exit 1 ;;
    esac
    mkdir -p "craft/$(dirname "$path")"
    git -C "$craft" show "$at:$path" > "craft/$path"
    got=$(sha256sum "craft/$path" | cut -d' ' -f1)
    [ "$got" = "$sum" ] || {
        echo "import: $path at $at is not the file that was read" >&2
        exit 1
    }
    [ "$mode" = 100644 ] || chmod +x "craft/$path"
    count=$((count + 1))
done < "$tmp/manifest"
[ "$(find craft -type f | wc -l)" -eq "$count" ] || {
    echo "import: craft/ holds a file the manifest does not name" >&2
    exit 1
}
(cd craft && sha256sum -c --quiet "$tmp/manifest")
whole=yes
echo "import: $count files from sigil-craft at $at"
```

Expected: one line, `import: <n> files from sigil-craft at <commit>`, with
`<n>` the manifest's count of lines. The script was tried on made-up
repositories, each refusal among them: a manifest that lists a file the
record holds back, a file changed after it was read, and a link. A refusal
removes what it had copied and stops the part: do not copy a file by hand,
and take the refusal to the Mayor.

- [ ] **Step 3: Commit the import alone**

```sh
git add craft
git commit -m "Bring the craft in from sigil-craft, each file as its reading cleared it" \
  -m "The files are those of the reading's manifest at sigil-craft <commit>, byte for byte, at the same paths under craft/. sigil-craft's history stays with it, privately; ADR 0025 gives the reason."
```

Put the commit the import printed in place of `<commit>`. This commit
holds the manifest's bytes and nothing else, so that anyone holding the
manifest can check it; every change to those files is in a later commit.

Verify: `git show --stat --format=%s HEAD` lists only paths under
`craft/`, as many as the manifest has lines, and `git ls-files craft | wc
-l` equals that count.

#### Task 2.2: The check reads the voice from the tree it checks

**Covers:** 2

**Files:**
- Modify: `tools/site/src/check.rs`
- Modify: `tools/site/src/main.rs`
- Modify: `tools/site/src/publish.rs`
- Modify: `tools/site/src/voice.rs`
- Test: `tools/site/tests/check.rs`
- Test: `tools/site/tests/publish.rs`
- Test: `tools/site/tests/common/mod.rs`
- Test: `tools/site/tests/render.rs`

- [ ] **Step 1: Turn the tests first**

Save the patch below as `check-reads-the-tree.diff` in scratch and apply
its four test files alone:

```sh
git apply --include='tools/site/tests/*' check-reads-the-tree.diff
cargo test -p site --no-run
```

Expected: the build fails, since `site::check::voice` still takes two
arguments and `Options` still has its `craft` field.

- [ ] **Step 2: Turn the sources**

```sh
git apply --exclude='tools/site/tests/*' check-reads-the-tree.diff
cargo fmt --check
cargo clippy -p site --all-targets -- -D warnings
cargo test -p site --no-fail-fast
```

Expected: no formatting difference, no lint, and every test passes,
`the_dedication_is_one_paragraph_that_links_nothing` among them, which now
holds the repository's own text to the repository's own voice reference,
and `the_site_serves_no_rule_of_its_voice`, which now also holds that the
rendering has no `craft` directory.
Where the patch does not apply because a file has moved since `c4e5f89`,
apply it with `git apply --3way` and settle what it reports; the change it
makes is the one below, whole.

The patch:

```diff
diff --git a/tools/site/src/check.rs b/tools/site/src/check.rs
index d06557a7..7fdf30c1 100644
--- a/tools/site/src/check.rs
+++ b/tools/site/src/check.rs
@@ -222,43 +222,25 @@ pub fn voiced(text: &Text, voice: &voice::Voice) -> Vec<String> {
         .collect()
 }

-/// The environment variable that names a checkout of sigil-craft, the
-/// craft's private repository, which keeps the voice reference.
-pub const CRAFT: &str = "SIGIL_CRAFT";
+/// The voice reference, within the repository: the craft keeps it there.
+pub const REFERENCE: &str = "craft/voice/voice.md";

-/// The voice reference, within a checkout of the craft.
-pub const REFERENCE: &str = "voice/voice.md";
+/// The reference's companion, within the repository.
+pub const COMPANION: &str = "craft/voice/voice-passages.md";

-/// The reference's companion, within a checkout of the craft.
-pub const COMPANION: &str = "voice/voice-passages.md";
-
-/// The checkout of the craft that the environment names, or why there is
-/// none.
-///
-/// # Errors
-///
-/// When `SIGIL_CRAFT` is unset or empty.
-pub fn craft() -> Result<std::path::PathBuf, String> {
-    match std::env::var_os(CRAFT) {
-        Some(path) if !path.is_empty() => Ok(path.into()),
-        _ => Err(format!(
-            "the voice is not checked: {CRAFT} names no checkout of sigil-craft, which keeps the voice reference"
-        )),
-    }
-}
-
-/// The site's voice, where a machine can hold it, by the reference in the
-/// checkout of the craft at `craft`: what `voiced` finds in each of
-/// `texts`, each of the reference's own cases that its rules judge
-/// otherwise than it is marked, and what the reference's companion holds
-/// that `voice::unkept` refuses.
+/// The site's voice, where a machine can hold it, by the reference the
+/// tree at `root` keeps: what `voiced` finds in each of `texts`, each of
+/// the reference's own cases that its rules judge otherwise than it is
+/// marked, and what the reference's companion holds that `voice::unkept`
+/// refuses. The rules are read from `root` and from nowhere else, so a
+/// commit is checked by the rules it holds.
 #[must_use]
-pub fn voice(root: &Path, craft: &Path) -> Vec<String> {
-    let reference = match fs::read_to_string(craft.join(REFERENCE)) {
+pub fn voice(root: &Path) -> Vec<String> {
+    let reference = match fs::read_to_string(root.join(REFERENCE)) {
         Ok(reference) => reference,
         Err(error) => {
             return vec![format!(
-                "the voice reference ({REFERENCE} of {CRAFT}) cannot be read: {error}"
+                "the voice reference ({REFERENCE}) cannot be read: {error}"
             )];
         }
     };
@@ -278,28 +260,19 @@ pub fn voice(root: &Path, craft: &Path) -> Vec<String> {
         ),
         Err(error) => problems.push(format!("the voice reference: {error}")),
     }
-    match fs::read_to_string(craft.join(COMPANION)) {
+    match fs::read_to_string(root.join(COMPANION)) {
         Ok(companion) => problems.extend(
             voice::unkept(&companion, &rules)
                 .into_iter()
                 .map(|line| format!("the voice reference's companion: {line}")),
         ),
         Err(error) => problems.push(format!(
-            "the voice reference's companion ({COMPANION} of {CRAFT}) cannot be read: {error}"
+            "the voice reference's companion ({COMPANION}) cannot be read: {error}"
         )),
     }
     problems
 }

-/// The voice, by the checkout of the craft that the environment names.
-#[must_use]
-pub fn voice_of_env(root: &Path) -> Vec<String> {
-    match craft() {
-        Ok(craft) => voice(root, &craft),
-        Err(problem) => vec![problem],
-    }
-}
-
 /// What a check found: the entries and their faces, ready to render, or every
 /// problem.
 pub struct Checked {
diff --git a/tools/site/src/main.rs b/tools/site/src/main.rs
index 1dd1d4a1..8818865e 100644
--- a/tools/site/src/main.rs
+++ b/tools/site/src/main.rs
@@ -45,7 +45,7 @@ fn run(args: &[String]) -> Result<Vec<String>, (u8, Vec<String>)> {
     {
         ["check"] => {
             let checked = check::check(root);
-            let mut problems = check::voice_of_env(root);
+            let mut problems = check::voice(root);
             match checked {
                 Ok(checked) if problems.is_empty() => Ok(vec![format!(
                     "site check: {} entries, every rule holds",
diff --git a/tools/site/src/publish.rs b/tools/site/src/publish.rs
index ec52d178..39881862 100644
--- a/tools/site/src/publish.rs
+++ b/tools/site/src/publish.rs
@@ -3,7 +3,7 @@

 use std::collections::BTreeSet;
 use std::fs;
-use std::path::{Path, PathBuf};
+use std::path::Path;
 use std::thread;
 use std::time::{Duration, SystemTime, UNIX_EPOCH};

@@ -32,9 +32,6 @@ pub struct Options {
     pub cards: Box<dyn Cards>,
     /// What asks the live site for a song's address.
     pub served: Box<dyn Served>,
-    /// A checkout of sigil-craft, which keeps the voice reference the
-    /// published text is checked against; `None` refuses the publish.
-    pub craft: Option<PathBuf>,
 }

 impl Options {
@@ -51,7 +48,6 @@ impl Options {
                 root: root.to_owned(),
             }),
             served: Box::new(Curl),
-            craft: check::craft().ok(),
         }
     }
 }
@@ -362,13 +358,7 @@ fn render(
         &env,
     )
     .map_err(one)?;
-    let voiced = match &options.craft {
-        Some(craft) => check::voice(&source, craft),
-        None => vec![format!(
-            "the voice is not checked: {} names no checkout of sigil-craft, which keeps the voice reference",
-            check::CRAFT
-        )],
-    };
+    let voiced = check::voice(&source);
     if !voiced.is_empty() {
         return Err(Problems(voiced));
     }
diff --git a/tools/site/src/voice.rs b/tools/site/src/voice.rs
index 659a61bd..31139d93 100644
--- a/tools/site/src/voice.rs
+++ b/tools/site/src/voice.rs
@@ -1,7 +1,7 @@
 //! The voice's check: the rules a machine can enumerate, applied to the
-//! words a text shows. The rules and their cases are the craft's, kept
-//! privately in the voice reference (`voice/voice.md` of a checkout of
-//! sigil-craft); this module holds only how a text is read and judged.
+//! words a text shows. The rules and their cases are the craft's, kept in
+//! the voice reference (`craft/voice/voice.md` of this repository); this
+//! module holds only how a text is read and judged.

 use pulldown_cmark::{CodeBlockKind, Event, Options, Parser, Tag, TagEnd};

diff --git a/tools/site/tests/check.rs b/tools/site/tests/check.rs
index b7de640e..0c50462b 100644
--- a/tools/site/tests/check.rs
+++ b/tools/site/tests/check.rs
@@ -9,14 +9,14 @@ use std::path::Path;
 use common::{apart, entry, hash, keep, site, write};
 use site::check::check;

-/// What the check finds, and what the voice finds by the made-up craft.
+/// What the check finds, and what the voice finds by the site's made-up
+/// reference.
 fn problems(root: &Path) -> Vec<String> {
-    let craft = common::craft();
     let mut found = match check(root) {
         Ok(_) => Vec::new(),
         Err(p) => p,
     };
-    found.extend(site::check::voice(root, craft.path()));
+    found.extend(site::check::voice(root));
     found
 }

@@ -2196,7 +2196,7 @@ fn the_door_keeps_the_rules_that_hold_there() {
             &format!("# Welcome\n\n{sentence}\n\n[Explore](/wheel/)\n"),
         );
         assert_eq!(
-            site::check::voice(s.path(), common::craft().path()),
+            site::check::voice(s.path()),
             [format!(
                 "site/copy/door.md: \"{word}\" breaks clause {clause} of the voice reference"
             )]
@@ -2358,10 +2358,9 @@ fn what_a_page_does_not_show_as_prose_is_not_read() {
 fn the_references_rules_and_cases_are_held_by_the_check() {
     let s = site();
     entry(s.path(), 0, "salt-and-void", "Salt & Void");
-    let craft = common::craft();
-    let voice = || site::check::voice(s.path(), craft.path());
+    let voice = || site::check::voice(s.path());
     assert_eq!(voice(), Vec::<String>::new());
-    let path = craft.path().join(site::check::REFERENCE);
+    let path = s.path().join(site::check::REFERENCE);
     let original = common::REFERENCE;
     // A case its own rules judge otherwise than it is marked.
     fs::write(
@@ -2387,7 +2386,7 @@ fn the_references_rules_and_cases_are_held_by_the_check() {
     let found = voice();
     assert_eq!(found.len(), 1, "{found:#?}");
     assert!(
-        found[0].starts_with("the voice reference (voice/voice.md of SIGIL_CRAFT) cannot be read"),
+        found[0].starts_with("the voice reference (craft/voice/voice.md) cannot be read"),
         "{found:#?}"
     );
 }
@@ -2396,10 +2395,9 @@ fn the_references_rules_and_cases_are_held_by_the_check() {
 fn the_companions_passages_are_held_by_the_check() {
     let s = site();
     entry(s.path(), 0, "salt-and-void", "Salt & Void");
-    let craft = common::craft();
-    let voice = || site::check::voice(s.path(), craft.path());
+    let voice = || site::check::voice(s.path());
     assert_eq!(voice(), Vec::<String>::new());
-    let path = craft.path().join(site::check::COMPANION);
+    let path = s.path().join(site::check::COMPANION);
     let original = common::COMPANION;

     // A word the voice refuses in a passage is a problem that names the
@@ -2432,7 +2430,7 @@ fn the_companions_passages_are_held_by_the_check() {
     assert_eq!(found.len(), 1, "{found:#?}");
     assert!(
         found[0].starts_with(
-            "the voice reference's companion (voice/voice-passages.md of SIGIL_CRAFT) cannot be read"
+            "the voice reference's companion (craft/voice/voice-passages.md) cannot be read"
         ),
         "{found:#?}"
     );
@@ -2526,21 +2524,17 @@ fn an_engine_names_a_method_with_a_section_and_no_authored_link() {
 fn a_reductions_letters_pass_and_the_same_capital_as_a_word_is_refused() {
     let s = site();
     entry(s.path(), 0, "salt-and-void", "Salt & Void");
-    let craft = common::craft();
     let file = "entries/0-salt-and-void/crafting.md";
     for reduction in [
         "- Symbolic Reduction\n  - Clauses: SEEK K NOW (S E K N O W, 6).\n",
         "- Symbolic Reduction\n  - SOI: SEEK K NOW.\n  - The mark:\n    - SEEK K NOW → S 18 · E 4 · K 10 · N 13 · O 14 · W 22.\n",
     ] {
         write(s.path(), file, reduction);
-        assert_eq!(
-            site::check::voice(s.path(), craft.path()),
-            Vec::<String>::new()
-        );
+        assert_eq!(site::check::voice(s.path()), Vec::<String>::new());
     }
     write(s.path(), file, "K chose copper for the hands.\n");
     assert!(
-        site::check::voice(s.path(), craft.path())
+        site::check::voice(s.path())
             .iter()
             .any(|p| p.contains("breaks clause 3"))
     );
diff --git a/tools/site/tests/common/mod.rs b/tools/site/tests/common/mod.rs
index 4c5b63dd..ed5c114f 100644
--- a/tools/site/tests/common/mod.rs
+++ b/tools/site/tests/common/mod.rs
@@ -58,6 +58,9 @@ pub fn site_in(dir: &Path) {
     // The repository's file of the faces with no station names a face a
     // made-up site lacks.
     let _ = fs::remove_file(dir.join("site/wheel/apart.toml"));
+    // The repository's voice reference holds the site's own rules; a
+    // made-up site keeps a made-up one, so that a test shows the machinery.
+    voice_in(dir);
     fs::create_dir_all(dir.join("wheel")).unwrap();
     fs::write(dir.join("wheel/manifest"), "").unwrap();
     fs::write(dir.join("wheel/.gitattributes"), "* -text\n").unwrap();
@@ -443,17 +446,9 @@ pub const REFERENCE: &str = "# A made-up voice\n\n```rules\n1 | witness elsewher
 /// models, beside a failing telling and a recording.
 pub const COMPANION: &str = "# A made-up companion\n\n```fails\nIt steadies zorp.\n```\n\n```function\nThe dial is still.\n```\n\n```synthesis\nThe dial is still.\n```\n\n```formulation\nThe dial is still.\n```\n\n```recording\nK love it¤\n```\n\n```reflections\nThe dial is still.\n```\n\n```field-notes\nAt first sight on the wrist, the dial read as a fault.\n```\n";

-/// Writes the made-up reference and companion into `dir`, as a checkout
-/// of the craft holds them.
-pub fn craft_in(dir: &Path) {
-    fs::create_dir_all(dir.join("voice")).unwrap();
-    fs::write(dir.join(site::check::REFERENCE), REFERENCE).unwrap();
-    fs::write(dir.join(site::check::COMPANION), COMPANION).unwrap();
-}
-
-/// A made-up checkout of the craft, with `craft_in`'s files.
-pub fn craft() -> tempfile::TempDir {
-    let dir = tempfile::tempdir().unwrap();
-    craft_in(dir.path());
-    dir
+/// Writes the made-up reference and companion into the site at `root`,
+/// where a site keeps them.
+pub fn voice_in(root: &Path) {
+    write(root, site::check::REFERENCE, REFERENCE);
+    write(root, site::check::COMPANION, COMPANION);
 }
diff --git a/tools/site/tests/publish.rs b/tools/site/tests/publish.rs
index f07744c9..8dbcc602 100644
--- a/tools/site/tests/publish.rs
+++ b/tools/site/tests/publish.rs
@@ -156,7 +156,6 @@ impl Fixture {
             git_env: ENV.map(|(k, v)| (k.to_owned(), v.to_owned())).to_vec(),
             cards: Box::new(FakeCards),
             served: Box::new(Live::default()),
-            craft: Some(self.tmp.path().join("craft")),
         }
     }

@@ -209,7 +208,6 @@ fn fixture() -> Fixture {
 /// A fixture whose first commit holds the site as `setup` leaves it.
 fn fixture_with(setup: impl FnOnce(&Path)) -> Fixture {
     let tmp = TempDir::new().unwrap();
-    common::craft_in(&tmp.path().join("craft"));
     let work = tmp.path().join("work");
     common::site_in(&work);
     setup(&work);
@@ -285,14 +283,15 @@ fn refuses_untracked_files() {
 }

 #[test]
-fn refuses_without_a_checkout_of_the_craft() {
-    let f = fixture();
-    let options = Options {
-        craft: None,
-        ..f.options()
-    };
-    let line = refused(&f, &f.rad(), &options);
-    assert_has(&line, &["the voice is not checked", "SIGIL_CRAFT"]);
+fn refuses_a_commit_that_lacks_its_voice_reference() {
+    let f = fixture_with(|work| {
+        fs::remove_file(work.join(site::check::REFERENCE)).unwrap();
+    });
+    let line = refused(&f, &f.rad(), &f.options());
+    assert_has(
+        &line,
+        &["the voice reference (craft/voice/voice.md) cannot be read"],
+    );
 }

 #[test]
diff --git a/tools/site/tests/render.rs b/tools/site/tests/render.rs
index c53f5d66..d9fafbf7 100644
--- a/tools/site/tests/render.rs
+++ b/tools/site/tests/render.rs
@@ -1200,6 +1200,10 @@ fn the_site_serves_no_rule_of_its_voice() {
     }
     assert!(!out.join("voice").exists());
     assert!(!out.join("voice-passages").exists());
+    // The made-up site keeps its voice reference under craft/, as the
+    // repository does, and the rendering holds nothing of that directory.
+    assert!(s.path().join(site::check::REFERENCE).is_file());
+    assert!(!out.join("craft").exists());
     let mut output = Vec::new();
     files(&out, &out, &mut output);
     for (path, bytes) in output {
```

- [ ] **Step 3: See that no source names the old way**

```sh
git grep -n 'SIGIL_CRAFT\|sigil-craft\|voice_of_env' -- tools/
```

Expected: nothing.

- [ ] **Step 4: Commit**

```sh
git add tools/site
git commit -m "Read the voice's rules from the tree being checked, so a commit is checked by the rules it holds"
```

Verify: `cargo test -p site --no-fail-fast` passes whole with `SIGIL_CRAFT`
unset, and after `sh tools/build-tool.sh site`, `env -u SIGIL_CRAFT
target/bin/site check` prints `site check: <n> entries, every rule holds`.

#### Task 2.3: The craft's text follows its new home, and its own check joins bin/check

**Covers:** 3, 4

**Files:**
- Modify: files under `craft/` that name the craft's home or its paths
- Modify: `bin/check`

- [ ] **Step 1: List what the move made untrue**

```sh
git grep -n -i 'sigil-craft\|private\|\.agents/craft\|github\.com/pentaxis93\|z3Sog9utKVCh7LtJbeexN6qzijvgL\|submodule\|mirror' -- craft/
python3 craft/bin/check
```

The first command lists the candidates and the second what the craft's own
check refuses in its new place. That check reads the tracked files of the
directory above its own `bin/`, wherever it is run from, so it needs no
change to find `craft/`. The plugin manifests came with the craft and name
their skills by a path relative to themselves, so each describes the
directory it stands in, as the craft's check holds them to. Read
`craft/AGENTS.md` whole before changing a line: its test for any change to
a skill holds for this task.

- [ ] **Step 2: Bring each statement true**

In the living files under `craft/` (not `craft/docs/superpowers/` and not
the dated files of `craft/docs/evidence/`, which are records and stay as
they came), change what the move made untrue, and nothing else:

- A statement that the craft's repository is private, or that a skill's
  text may not leave it, goes. In its place `craft/AGENTS.md` points once
  to this repository's `AGENTS.md`, "Everything committed is public",
  which Task 2.4 gives a line on the craft.
- A statement of where the craft lives, how it is cloned, loaded, or
  mirrored, or how it is changed, says what is true now: the craft is the
  directory `craft/` of escapewheel.org; it is changed by a patch to this
  repository's `main`, by this repository's delivery, merged outside the
  crafting circle's hours; and a circle reads it from its checkout of this
  repository at `.agents/escapewheel.org`.
- A path of the form `.agents/craft/<x>` becomes
  `.agents/escapewheel.org/craft/<x>`.
- `sigil-craft` stays where it is the craft's own name, as in the plugin
  manifests, and goes where it means a repository.
- The sentence in the glossary pass that says where ADR 0007's decision
  went on 2026-12-08 says what is true now: the decision is recorded
  there, with the procedure, in this repository.
- A link from a living file to a dated file the reading held back becomes
  a plain mention of the file's name, with the words "kept in the craft's
  private archive".
- `craft/README.md` says in one sentence that the dated documents under
  `craft/docs/` came with identifiers withheld where the reading withheld
  any, and that those the reading held back are in the private archive.

Where the craft's own rules ask for something of a change to a skill's
text, follow them as written, and say in the patch's description what was
done for each.

- [ ] **Step 3: The craft's check passes, and bin/check runs it**

In `bin/check`, add the line `python3 craft/bin/check` on the line after
`sh tools/test/test-adr-index.sh`, and in the comment at the file's head,
after "the decision records against the README's index;", add "the
craft's own check;". Then:

```sh
python3 craft/bin/check
git grep -n -i 'the repository is private\|stays private' -- craft/ ':!craft/docs/superpowers' ':!craft/docs/evidence/2026-12-*'
```

Expected: `bin/check: everything passes` from the craft's check, and
nothing from the search.

- [ ] **Step 4: Commit**

```sh
git add craft bin/check
git commit -m "Bring the craft's text true to its home in this repository, and run its check with the rest"
```

Verify: `python3 craft/bin/check` prints `bin/check: everything passes`;
`git grep -n -e '\.agents/craft' -e 'z3Sog9utKVCh7LtJbeexN6qzijvgL' -e
'github\.com/pentaxis93/sigil-craft' -e 'SIGIL_CRAFT' -- craft/
':!craft/docs/superpowers' ':!craft/docs/evidence/2026-12-*'` prints nothing; and `git diff HEAD~1
--stat` shows no file under `craft/docs/superpowers/` and no dated file of
`craft/docs/evidence/`.

#### Task 2.4: The living documents and ADR 0025

**Covers:** 5, 8

**Files:**
- Create: `docs/adr/0025-the-craft-is-kept-in-this-repository-and-a-commit-is-checked-by-the-rules-it-holds.md`
- Modify: `docs/adr/0024-the-craft-s-rules-are-kept-privately.md`
- Modify: `docs/adr/0001-escapewheel-org-records-the-decisions-of-its-public-face-here.md`
- Modify: `docs/adr/0006-the-site-s-prose-is-american-english-in-an-erudite-register-with-the-serial-comma.md`
- Modify: `docs/adr/0014-the-site-keeps-nothing-that-is-no-longer-true.md`
- Modify: `AGENTS.md`, `README.md`, `docs/site.md`, `docs/new-entry.md`
- Modify: `site/glossary.toml`, `site/glossary-readings.md`

- [ ] **Step 1: Write ADR 0025**

Create the record with this text, putting the day's date (`date -u +%F`)
in place of each `<today>`:

```markdown
# 25. The craft is kept in this repository, and a commit is checked by the rules it holds

Date: 2026-12-09

## Status

Accepted.

Recorded on <today> from the operator's standing decision of 9 December
2026, 15:38Z, given through the liaison. It supersedes
[ADR 0024](0024-the-craft-s-rules-are-kept-privately.md).

## Context

From 8 December 2026 the craft, the rules by which the Wheel's workings and
the site's text are made, was kept in a private repository, sigil-craft
(ADR 0024). `site check` and `site publish` read the voice's rules from a
checkout of it that the environment named. A public repository's own check
and its publishing command therefore needed private files, and a commit of
this repository did not say by which rules it had been checked.

## Decision

The operator decided on **2026-12-09** that the Escape Wheel is one public
repository, this one: the site, its entries, and the craft that makes them.
Reason (theirs): the Escape Wheel should be a self-contained entity. Anyone
can check, build, and publish it from one public repository, so nothing
public depends on private files. Each publication's commit then also
identifies the rules that checked it, and the craft's consistency over a
long practice can be seen in its history.

- **The craft is kept under `craft/`.** It holds the craft's skills, the
  voice reference (`craft/voice/voice.md`) with its companion
  (`craft/voice/voice-passages.md`), the glossary pass
  (`craft/glossary/glossary-pass/SKILL.md`), the craft's own rules for a
  change (`craft/AGENTS.md`), its own check (`craft/bin/check`), and its
  dated designs, plans, and evidence, each at the path it had in
  sigil-craft.
- **A commit is checked by the rules it holds.** `site check` reads the
  voice's rules and cases from `craft/voice/` under the tree it checks, and
  `site publish` reads them from the commit it publishes. Neither reads the
  environment or another checkout for them, and there is no setting that
  points them elsewhere.
- **The working folders stay private.** sigil-workings keeps the operator's
  wishes as they form, their private field notes, crafting and song notes,
  and interviews. Reason (the operator's): the privacy wall around the
  working folders is what lets them speak candidly from the wear. The
  standing decisions that keep private matter out of public text hold for
  the craft as for every file here: which books are on the operator's
  shelves, the private reference, and the notes.
- **What moved was read first, and came without its history.** Before a
  file entered this tree it was read for the operator's own matter, where
  it stood, by two readers and by scans, and only the files that read
  clear entered, each with the bytes that were read. sigil-craft is kept,
  privately, as the archive of the craft's history to the move and of what
  the reading held back. Reason (the plan's): what is published stays
  published, so the reading had to cover exactly what went out, and a
  history of every earlier version could not be read to that standard.
- **The glossary pass and the decision it rests on came with the craft.**
  The decision ADR 0007 recorded, on how a glossary definition is sourced,
  is recorded with the procedure, in
  `craft/glossary/glossary-pass/SKILL.md`. The liaison's reading of 8 December 2026,
  that both are kept privately, ended with this decision.
- **What the site serves is not changed by this record.** No page serves
  the craft, and the operator's cuts of 8 December 2026 from the Philosophy
  page and the colophon stand, for the reason ADR 0024's amendment gives,
  which was the pages' own.

## Consequences

- `bin/check` and `site publish` need nothing private. `bin/check` runs
  `tools/test/test-one-repository.sh`, which holds the repository to that:
  `site check` passes on a copy of the tracked files alone, with an empty
  environment.
- A change to the craft is a patch to this repository's `main`, held to
  `craft/AGENTS.md`. The crafting circle reads the craft from a checkout of
  this repository that follows `main`, so a patch that changes `craft/` is
  merged outside the circle's hours.
- The craft's check is the craft's own, kept in the form it came in, in
  Python, and `bin/check` runs it. It stands outside
  [ADR 0002](0002-machinery-built-for-escapewheel-org-is-written-in-rust.md)
  until it is written again.
- A record written before this one that names a file by its path in
  sigil-craft names the file as it stood there. Where the file moved, it
  is at the same path under `craft/`.
- ADR 0015 and ADR 0007 are not restored as records. The repository's
  history keeps each as it stood.
```

- [ ] **Step 2: Mark ADR 0024 superseded**

In `docs/adr/0024-the-craft-s-rules-are-kept-privately.md`, replace the
line `Accepted, amended 2026-12-08.` under `## Status` with:

```markdown
Superseded

[ADR 0025](0025-the-craft-is-kept-in-this-repository-and-a-commit-is-checked-by-the-rules-it-holds.md)
supersedes this record, by the operator's decision of 9 December 2026: the
craft is kept in this repository. The record is kept as it stood, amended
2026-12-08.
```

- [ ] **Step 3: The README**

In `README.md`:

- In the Layout table, after the row for `tools/`, add:
  ``| `craft/` | The craft that makes the workings and the site's text: its skills, the voice reference, the glossary pass, and its own rules and check ([craft/README.md](craft/README.md), [ADR 0025](docs/adr/0025-the-craft-is-kept-in-this-repository-and-a-commit-is-checked-by-the-rules-it-holds.md)). |``
- In Commands, the comment of `target/bin/site check` becomes
  `# the sources, and the voice by craft/voice/`, and the comment of
  `target/bin/site publish` becomes
  `# canonical main's rendering, to pages`.
- In the index, add above the row for 0024:
  ``| [0025](docs/adr/0025-the-craft-is-kept-in-this-repository-and-a-commit-is-checked-by-the-rules-it-holds.md) | The craft is kept in this repository, and a commit is checked by the rules it holds | 2026-12-09 | Accepted |``
  and change the status of the row for 0024 from `Accepted, amended` to
  `Superseded`, and of the row for 0001 from `Accepted` to `Accepted,
  amended`.

- [ ] **Step 4: AGENTS.md**

In `AGENTS.md`:

- The opening paragraph's first sentence becomes: "This repository is the
  source of escapewheel.org: the site, the Wheel's kept faces with their
  code, the Escape Wheel, and the craft that makes them."
- In Checks, replace the two lines "It also needs `SIGIL_CRAFT`, naming a
  checkout of sigil-craft, the private repository that keeps the voice's
  rules for `site check`." with: "It also needs Python 3, for the craft's
  own check. It needs nothing outside the repository but those tools."
- Under "Everything committed is public", add a fourth item to the list:
  "The craft, under `craft/`, is held to the same rule. A skill, the voice
  reference, and every file beside them hold nothing from a working's
  private folder, name no book as one the operator holds, and hold nothing
  of the private reference's kept text beyond what a page of the site
  quotes."
- Under "Writing here", the first item's second sentence becomes: "The
  site's prose follows the voice reference at `craft/voice/voice.md`, with
  its companion `craft/voice/voice-passages.md`, and the further rules of
  [docs/new-entry.md](docs/new-entry.md#what-holds-for-every-entry)."
- After the section "Kept and pinned bytes", add:

```markdown
## The craft

`craft/` is the craft of the Wheel's workings and of the site's text
([ADR 0025](docs/adr/0025-the-craft-is-kept-in-this-repository-and-a-commit-is-checked-by-the-rules-it-holds.md)).
[craft/AGENTS.md](craft/AGENTS.md) holds its rules for a change, which hold
beside these. The crafting circle reads it from a checkout of this
repository that follows `main`, so a patch that changes `craft/` is merged
outside the circle's hours, which the city's Mayor keeps. The craft's
skills are a circle's alone: nothing links `craft/skills/` into a
harness's skills on a host.
```

- [ ] **Step 5: docs/site.md**

- Replace the paragraph under `### The glossary pass` with:

```markdown
The glossary pass is the procedure that writes to the file. The craft keeps
it in this repository, at `craft/glossary/glossary-pass/SKILL.md`, with the
files it draws on beside it
([ADR 0025](adr/0025-the-craft-is-kept-in-this-repository-and-a-commit-is-checked-by-the-rules-it-holds.md)).
A change to a term, new or old, runs it, whether for an entry newly
written, for a pass over what is published, or because `site check` refuses
a term changed after its reading.
```

- Replace the first two paragraphs under `## The voice` (from "The site's
  text is held" to "that is a checkout of sigil-craft at `main`.") with:

```markdown
The site's text is held to a voice reference, with a companion of model
passages. The craft keeps both in this repository, at
`craft/voice/voice.md` and `craft/voice/voice-passages.md`
([ADR 0025](adr/0025-the-craft-is-kept-in-this-repository-and-a-commit-is-checked-by-the-rules-it-holds.md)
records the operator's decision of 9 December 2026 and its reason). The
site serves neither.

`site check` reads the voice's rules and cases from the tree it checks. It
reads `craft/voice/voice.md`, its fenced `rules` block and its fenced
`cases` block, and `craft/voice/voice-passages.md`, the companion, whose
labeled passages it holds to the same rules. Where either file cannot be
read, `site check` reports one problem and fails. `site publish` checks the
commit it publishes the same way, by the reference that commit holds, so
every publish is checked and its commit names the rules that checked it.
`site render` and `site preview` do not read the voice. Nothing outside
the repository is read for it.
```

- Under `## Publishing`, the command's last line becomes
  `target/bin/site publish`.

- [ ] **Step 6: docs/new-entry.md**

Each of these passages names the craft's old place; give each its new one
and change nothing else of the routine:

- Under "What holds for every entry", the item "The voice is the site's."
  becomes:

```markdown
- **The voice is the site's.** Every section is written and read against
  the voice reference ([craft/voice/voice.md](../craft/voice/voice.md)).
  Its companion
  ([craft/voice/voice-passages.md](../craft/voice/voice-passages.md)) shows
  the voice at the length of a section. `site check` holds the part of it
  a machine can, reading it from the tree it checks; the rest is held by a
  reading of the draft against the reference
  ([ADR 0025](adr/0025-the-craft-is-kept-in-this-repository-and-a-commit-is-checked-by-the-rules-it-holds.md)).
```

- Each of the three sentences that names "`voice/voice.md` in
  sigil-craft" names `craft/voice/voice.md` in its place, and where it
  names the companion, "`voice/voice-passages.md` there",
  `craft/voice/voice-passages.md`.
- In the numbered list that places a face, step 3 becomes: "Run
  `target/bin/site check`, which refuses a list, an entry, or a manifest
  that do not agree."
- Under "7. The glossary pass", the sentence that begins "The craft keeps
  it privately" becomes: "The craft keeps it at
  [craft/glossary/glossary-pass/SKILL.md](../craft/glossary/glossary-pass/SKILL.md)
  ([site.md](site.md#the-glossary-pass))."
- Under "8. Check, look, and patch", the two commands become
  `target/bin/site check` and `bin/check`.

- [ ] **Step 7: The three records and the glossary's two files**

Each of the three records names the craft's old place in a sentence that
was true on its day. Keep those sentences as they stand, and give each
record a dated amendment under `## Status`, which
`tools/test/test-adr-index.sh` holds to its form:

- ADR 0001: the line `Accepted` under `## Status` becomes `Accepted,
  amended 2026-12-09.`, and after the Status section's last paragraph add:

```markdown
Amended 2026-12-09 by
[ADR 0025](0025-the-craft-is-kept-in-this-repository-and-a-commit-is-checked-by-the-rules-it-holds.md):
decisions of the craft, how a working is crafted, are recorded with the
craft, under `craft/`, in this repository. The decision ADR 0007 recorded
stands there with the glossary pass. The sentences below that place the
craft's records in `sigil-craft` say what held from 8 December 2026 until
this amendment.
```

- ADR 0006: `Accepted, amended 2026-12-03.` becomes `Accepted, amended
  2026-12-03 and 2026-12-09.`, and after the paragraph that begins
  "Amended 2026-12-03" add:

```markdown
Amended 2026-12-09 by
[ADR 0025](0025-the-craft-is-kept-in-this-repository-and-a-commit-is-checked-by-the-rules-it-holds.md):
the voice reference is kept in this repository, at `craft/voice/voice.md`.
The register stands.
```

- ADR 0014: `Accepted, amended 2026-12-05.` becomes `Accepted, amended
  2026-12-05 and 2026-12-09.`, and after the paragraph that begins
  "Amended 2026-12-05" add:

```markdown
Amended 2026-12-09 by
[ADR 0025](0025-the-craft-is-kept-in-this-repository-and-a-commit-is-checked-by-the-rules-it-holds.md):
the voice reference that a re-pass reads is kept in this repository, at
`craft/voice/voice.md`.
```

The glossary's two files are living text and say where the procedure is
now:

- `site/glossary-readings.md`: "The procedure is the glossary pass, which
  the craft keeps privately
  ([ADR 0024](../docs/adr/0024-the-craft-s-rules-are-kept-privately.md))."
  becomes "The procedure is the glossary pass, which the craft keeps
  ([ADR 0025](../docs/adr/0025-the-craft-is-kept-in-this-repository-and-a-commit-is-checked-by-the-rules-it-holds.md))."
- `site/glossary.toml`, in its head comment: "which the craft keeps
  privately (docs/adr/0024)" becomes "which the craft keeps
  (craft/glossary/glossary-pass/SKILL.md)".

- [ ] **Step 8: Check and commit**

```sh
sh tools/test/test-adr-index.sh
sh tools/build-tool.sh site && target/bin/site check
git grep -n -i 'SIGIL_CRAFT\|privately\|in sigil-craft' -- AGENTS.md README.md docs/site.md docs/new-entry.md site/ \
  | grep -v '0024-the-craft-s-rules-are-kept-privately\.md'
git diff --stat HEAD -- docs/superpowers docs/evidence entries site/copy
git add -A
git commit -m "Record that the craft is kept in this repository, and name its place in the living documents"
```

Expected: `test-adr-index: all ok`; `site check: <n> entries, every rule
holds`, which shows the glossary's seals unmoved by the comment's change;
nothing from the search, whose filter passes over the README's row for
ADR 0024, which keeps that record's title; and nothing from the `diff
--stat`.

Verify: `sh tools/test/test-adr-index.sh` ends `test-adr-index: all ok`,
the search of Step 8 prints nothing, and `git diff --stat HEAD~1 --
docs/superpowers docs/evidence entries site/copy` prints nothing.

#### Task 2.5: The repository checks itself from its own files

**Covers:** 6, 7

**Files:**
- Create: `tools/test/test-one-repository.sh`
- Create: `docs/evidence/2026-12-craft-public.md`
- Modify: `bin/check`

- [ ] **Step 1: Write the test**

Create `tools/test/test-one-repository.sh`:

```sh
#!/bin/sh
# The repository checks itself from its own files, from any directory: the
# built `site check` passes on a copy of the tracked files alone, with an
# empty environment and an empty home, and no living file names the setting
# that once pointed the check at another checkout. The dated designs,
# plans, evidence, and decision records may name it, as what was true on
# their day.
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
cd "$root"
failed=0
fail() { echo "FAIL $*"; failed=1; }
ok() { echo "ok   $*"; }

[ -x target/bin/site ] || { echo "test-one-repository: build target/bin/site first" >&2; exit 2; }

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
mkdir "$tmp/tree" "$tmp/home"
git ls-files -z | xargs -0 cp -P --parents -t "$tmp/tree" --
if (cd "$tmp/tree" && env -i PATH=/usr/bin:/bin HOME="$tmp/home" "$root/target/bin/site" check) > "$tmp/out" 2>&1; then
	ok "site check passes on the tracked files alone, with an empty environment"
else
	fail "site check on the tracked files alone, with an empty environment:"
	sed 's/^/     /' "$tmp/out"
fi

named=$(git grep -n 'SIGIL_CRAFT' -- . ':!docs/superpowers' ':!docs/evidence' ':!docs/adr' \
	':!craft/docs' ':!tools/test/test-one-repository.sh' || true)
if [ -z "$named" ]; then
	ok "no living file names SIGIL_CRAFT"
else
	fail "a living file names SIGIL_CRAFT:"
	printf '%s\n' "$named" | sed 's/^/     /'
fi

[ "$failed" = 0 ] || exit 1
echo "test-one-repository: all ok"
```

- [ ] **Step 2: See it fail for the right reason, then pass**

Run it first against the commit this part started from, to see it fail
for the reason the part removes. The test ends with 1 there, by design, so
the line that runs it goes on to say so:

```sh
before=$(mktemp -d)
git worktree add -q --detach "$before/tree" "$(git merge-base HEAD refs/remotes/rad/main)"
cp tools/test/test-one-repository.sh "$before/tree/tools/test/"
(cd "$before/tree" && sh tools/build-tool.sh site > /dev/null && sh tools/test/test-one-repository.sh) \
  || echo "the test failed on the commit before this part, as it should"
git worktree remove --force "$before/tree"
rm -rf "$before"
```

Expected: `FAIL site check on the tracked files alone, with an empty
environment:`, with the line "the voice is not checked: SIGIL_CRAFT names
no checkout of sigil-craft, which keeps the voice reference", and `FAIL a
living file names SIGIL_CRAFT:`. Then, in the part's own worktree:

```sh
sh tools/build-tool.sh site
sh tools/test/test-one-repository.sh
```

Expected: two `ok` lines and `test-one-repository: all ok`. The craft's
own check is not run in the bare copy: it reads git's list of tracked
files, which a copy without `.git` has not. `bin/check` runs it in the
checkout, and the deploy runs it in a fresh clone (D1).

- [ ] **Step 3: Run it from bin/check**

In `bin/check`, add the line `sh tools/test/test-one-repository.sh` on the
line after `target/bin/site check`, and in the comment at the file's head,
after "the site's sources;", add "that those sources check from the
tracked files alone;".

- [ ] **Step 4: Record the import**

Create `docs/evidence/2026-12-craft-public.md`:

```markdown
# The craft's move into this repository

The record of the change `craft-public`, planned in
[2026-12-09-craft-public.md](../superpowers/plans/2026-12-09-craft-public.md)
and decided in
[ADR 0025](../adr/0025-the-craft-is-kept-in-this-repository-and-a-commit-is-checked-by-the-rules-it-holds.md).

## The import

- From: sigil-craft at `<the commit the import printed>`.
- Entered: <n> files, each with the bytes its reading cleared, in the
  commit whose subject is "Bring the craft in from sigil-craft, each file
  as its reading cleared it".
- Held back in the private archive: <m> files.
- Read by: <the first reader's model> and <the second reader's models>,
  each reading every file whole.
- Scanned for: text shared with a private source, names of the library and
  the private reference, addresses, tokens, host paths, and work-store
  identifiers, and secrets.
- The reading's record and its manifest:
  `sigil-craft: docs/evidence/craft-public/reading.md` and
  `sigil-craft: docs/evidence/craft-public/manifest.sha256`.

## The proof

Added by the deploy.
```

Fill each `<...>` from the import's output, the manifest, and the record's
head: `<m>` is the count of rows whose verdict is held. Name no held file
and nothing of what a file holds.

- [ ] **Step 5: The whole check, and the commit**

```sh
env -u SIGIL_CRAFT bin/check
git add -A
git commit -m "Hold the repository to checking itself from its own files, and record the craft's import"
```

Expected: `bin/check: everything passes`. Deliver the part as one patch,
by this repository's delivery.

Verify: `env -u SIGIL_CRAFT bin/check` ends `bin/check: everything passes`,
its output holding `test-one-repository: all ok` and the craft's own
`bin/check: everything passes`.

### Part 3: sigil-workings, the circle reads the craft from escapewheel.org

Repository sigil-workings, private, on GitHub alone, no rig: this part is
worked by a hand the Mayor charges, and its bead is in the city's scope.
It prepares, in a clone of its own, the commit that swaps the submodule of
sigil-craft for one of escapewheel.org; brings that commit into the shared
checkout outside circle hours; and, once a circle has run on the new home,
removes what the old one left. It starts once Part 2 is merged and the
seed serves it. sigil-workings has no patches, so the commit's arrival on
its `main` is this part's delivery.

The part is complete when a circle has opened and closed on the new home
and the old module is removed from the shared checkout.

**Requirements**

1. `.gitmodules` declares one submodule, `.agents/escapewheel.org`, from
   `https://seed.weforge.build/z3qzBQqJpzAQnQ1NRfUXxUT7eXNb6.git`,
   following `main`; `.agents/craft` is no longer one.
2. Every link in `.agents/skills` that pointed into `.agents/craft/skills/`
   points to the same skill under `.agents/escapewheel.org/craft/skills/`,
   and resolves. No other link changes.
3. In `AGENTS.md` and `README.md`, every place that names the submodule's
   path or the craft's repository names the new path and home, and a
   detail that Part 1's notes name for the circle's private instructions
   is added. No other line of either file changes.
4. Nothing under `workings/` changes. The shared checkout,
   `~/src/sigil-workings`, and its git directory are not written before
   the cutover, and the cutover and every later step in it are outside
   circle hours.
5. After the cutover the shared checkout's status is clean, every skill's
   link resolves, and its `main` is pushed.
6. The old module is removed only after a circle has run on the new home.

#### Task 3.1: The change, prepared in a clone of its own

**Covers:** 1, 2, 3, 4

**Files:**
- Modify: `.gitmodules`
- Delete: `.agents/craft` (the submodule's entry)
- Create: `.agents/escapewheel.org` (the submodule's entry)
- Modify: the links under `.agents/skills/`
- Modify: `AGENTS.md`, `README.md`

- [ ] **Step 1: Clone, and swap the submodule**

These are the commands the rehearsal ran. The clone reads the shared
checkout and writes nothing to it, so this step may run at any hour.
`$scratch` is the hand's scratch directory:

```sh
prep="$scratch/sigil-workings"
git clone -q --no-recurse-submodules ~/src/sigil-workings "$prep"
cd "$prep"
git switch -q -c craft-public
git rm -q .agents/craft
git submodule add -q -b main https://seed.weforge.build/z3qzBQqJpzAQnQ1NRfUXxUT7eXNb6.git .agents/escapewheel.org
test -d .agents/escapewheel.org/craft/skills
for link in .agents/skills/*; do
    target=$(readlink "$link")
    case $target in
    ../craft/skills/*) ln -sfn "../escapewheel.org/craft/skills/${target#../craft/skills/}" "$link" ;;
    esac
done
```

Expected: the `test` succeeds, which shows that the seed serves Part 2. A
failure there stops the task until it does.

- [ ] **Step 2: Bring the instructions and the README true**

```sh
git grep -n '\.agents/craft\|sigil-craft' -- . ':!workings'
```

In `AGENTS.md` and `README.md`, change each place this lists, and keep
each change within its own lines: the path `.agents/craft` becomes
`.agents/escapewheel.org`, with `craft/` after it where a file of the
craft is meant; and the craft's repository is escapewheel.org, which is
public and read without a credential. Reword no sentence beyond that, and
rewrap none. Then add any detail Part 1's notes named for the circle's
private instructions. Read the whole of `AGENTS.md` before changing a line
of it, and keep to what it asks of a session that changes it.

- [ ] **Step 3: Verify, and commit**

```sh
for link in .agents/skills/*; do test -e "$link/SKILL.md" || echo "broken: $link"; done
python3 .agents/escapewheel.org/craft/bin/check
git grep -n '\.agents/craft\|sigil-craft' -- . ':!workings'
git add -A
git diff --cached --stat -- workings
git diff --cached -U0 -- AGENTS.md README.md | grep '^[-+][^-+]' \
  | grep -v -e 'craft' -e 'escapewheel'
git commit -q -m "Read the craft from escapewheel.org, where it is kept"
git show --stat --format=%s HEAD
```

Expected: no `broken:` line; `bin/check: everything passes`; nothing from
the search; nothing staged under `workings`; from the filtered diff, only
the lines added for a detail of Part 1's notes, each of which the hand
names in its note on the bead by its place, with nothing of what it says;
and the commit's files are `.gitmodules`, `.agents/craft`,
`.agents/escapewheel.org`, the links, `AGENTS.md`, and `README.md`.

Verify: `git -C "$prep" status --porcelain` prints nothing, `git -C "$prep"
log --oneline origin/main..craft-public` shows one commit, the filtered
diff of Step 3 showed no line the hand cannot account for, and `git -C
~/src/sigil-workings status -sb` shows the shared checkout as it was.

#### Task 3.2: The cutover, outside circle hours

**Covers:** 4, 5

**Files:**
- None beyond Task 3.1's commit, which arrives on `main`.

- [ ] **Step 1: See that the hour and the checkout are right**

```sh
date -u
cd ~/src/sigil-workings
git status --porcelain
git fetch -q origin && git status -sb | head -1
```

Expected: an hour outside the circle's, with the last circle closed and
the next not within the hour; no line of status but, as today, the craft's
submodule where a circle's opening has moved it; and a `main` neither ahead
of nor behind its remote. Otherwise stop: a circle's work is not yet
pushed, or someone else's is in the checkout, and the Mayor is told.

- [ ] **Step 2: Bring the commit in, and stop if it does not fast-forward**

```sh
git fetch -q "$prep" craft-public
new=$(git rev-parse FETCH_HEAD)
git merge-base --is-ancestor HEAD "$new" && echo "fast-forward" || echo "rebase first"
```

Where it prints `rebase first`, a circle has committed since Task 3.1.
Nothing has been changed yet. In the clone, `git pull -q --rebase
~/src/sigil-workings main`, run Task 3.1's Step 3 checks again, and start
this step again.

- [ ] **Step 3: Swap, check, and push**

In this order, which the rehearsal showed leaves the checkout clean:

```sh
git submodule deinit -f .agents/craft
git merge --ff-only "$new"
git submodule update --init .agents/escapewheel.org
for link in .agents/skills/*; do test -e "$link/SKILL.md" || echo "broken: $link"; done
git status --porcelain
git push origin main:refs/heads/main
```

Expected: no `broken:` line, an empty status, and the push taken. The
submodule is checked out at the commit Task 3.1 recorded, which holds
`craft/`; a circle's opening then moves it to `main`'s head, as it does the
present one. The old module's directory, `.git/modules/.agents/craft`,
stays for now: [the way back](#the-way-back) uses it. A broken link or a
status that is not clean is put right before the push, or the way back is
taken.

Verify: `git -C ~/src/sigil-workings status --porcelain` prints nothing,
`git -C ~/src/sigil-workings submodule status` lists
`.agents/escapewheel.org` alone, every link under `.agents/skills`
resolves, and `git -C ~/src/sigil-workings status -sb` shows `main` level
with its remote.

#### Task 3.3: The first circle on the new home, and the old module's removal

**Covers:** 5, 6

**Files:**
- None tracked.

- [ ] **Step 1: See that a circle ran on the new home**

After the next circle closes, read two things: the shared checkout's log,
for a commit a circle made after the cutover; and that circle's transcript,
under `~/.gemini/antigravity-cli/brain/`, for its opening's read of
`circle-opening`, by its link under `.agents/skills/` or by its path under
`.agents/escapewheel.org/craft/skills/`. Note both on the bead, by the
commit and the conversation's identifier. Where the circle did not open
with its skills, take [the way back](#the-way-back) before the next
circle, and tell the Mayor.

- [ ] **Step 2: Remove what the old home left**

Outside circle hours:

```sh
cd ~/src/sigil-workings
test "$(readlink -f .agents/skills/circle-opening)" = "$(pwd -P)/.agents/escapewheel.org/craft/skills/circle-opening"
rm -rf .git/modules/.agents/craft
rm -rf "$prep"
git status --porcelain
```

Expected: the `test` succeeds and the status is empty. From here the old
home is out of service, and the way back is closed.

Verify: the bead's notes name the circle's commit and conversation,
`.git/modules/.agents/craft` is gone from the shared checkout, and its
status is clean.

### Part 4: sigil-craft, the archive's notice

Repository sigil-craft, as in Part 1. This part makes the repository say
what it now is, so that no session works in the wrong place. It follows
Part 3: until a circle has run on the new home, sigil-craft's `main` stays
at the manifest's commit, which the way back reads.

The part is complete when its patch is merged to sigil-craft's `main`.

**Requirements**

1. `README.md` and `AGENTS.md` each open by saying that this repository is
   the craft's private archive; that the craft lives in escapewheel.org
   under `craft/` and is changed there; that nothing is changed here
   again; and at which commit the reading's manifest verifies.
2. No skill, reference, or other file changes.

#### Task 4.1: The notice

**Covers:** 1, 2

**Files:**
- Modify: `README.md`
- Modify: `AGENTS.md`

- [ ] **Step 1: Write the notice**

Read the two values the notice names:

```sh
git -C ~/src/escapewheel.org-fresh-root fetch -q rad
git -C ~/src/escapewheel.org-fresh-root log --diff-filter=A --format=%cs refs/remotes/rad/main -- craft/README.md | tail -1
git log -1 --format=%h -- docs/evidence/craft-public/manifest.sha256
```

The first prints the day the craft entered escapewheel.org's `main`, and
the second the commit of the manifest. At the head of `README.md`, under
its title, and at the head of `AGENTS.md`, under its title, add this
paragraph, with those two in place of `<day>` and `<commit>`:

```markdown
**This repository is the craft's private archive.** The craft lives in
escapewheel.org, under `craft/`, since <day>, by the operator's decision of
9 December 2026, and is changed there, by that repository's delivery. This
repository is kept as the record of the craft's history to the move and of
the reading that preceded it (`docs/evidence/craft-public/`, whose manifest
verifies at `<commit>`). Nothing is changed here again, and what follows
describes the craft as it stood.
```

- [ ] **Step 2: Check and deliver**

```sh
bin/check
git add README.md AGENTS.md
git commit -m "Say that this repository is the craft's archive, and where the craft lives"
```

Expected: `bin/check: everything passes`. Deliver the patch as this
repository's `AGENTS.md` gives.

Verify: `git diff --stat HEAD~1` lists `README.md` and `AGENTS.md` alone,
both open with the notice, and in a scratch export of `<commit>`,
`sha256sum -c --quiet docs/evidence/craft-public/manifest.sha256` prints
nothing.

### Part 5: weforge-commons, sigil-craft leaves the mirror list

Repository weforge-commons, `rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`, public, a
rig of the city. ADR 0036 lists the repositories mirrored on GitHub and is
amended when one leaves the list. This part and Part 6 follow Part 3 and
start on the Mayor's word, given once the liaison has confirmed, or the
Mayor has judged, that the operator's decision of 2026-12-09 covers taking
sigil-craft off the list (decision 14).

The part is complete when its patch is merged.

**Requirements**

1. ADR 0036's Status says, dated, that sigil-craft left the list by the
   change `craft-public`, on what decision, and why.
2. The record's table and its count name nine repositories, without
   sigil-craft, and `checks/tests/mirrors.rs` agrees.

#### Task 5.1: Amend ADR 0036

**Covers:** 1, 2

**Files:**
- Modify: `docs/adr/0036-radicle-is-weforge-s-only-source-and-github-holds-read-only-mirrors-of-its-live-repositories.md`
- Test: `checks/tests/mirrors.rs`

- [ ] **Step 1: Turn the test first**

In `checks/tests/mirrors.rs`, remove the line `("sigil-craft",
"rad:z3Sog9utKVCh7LtJbeexN6qzijvgL"),` from `MIRRORS`, make its type
`[(&str, &str); 9]`, and make its comment "The nine repositories
mirrored". Run `cargo test --test mirrors` in `checks/`.
Expected: a failure, since the record still lists ten.

- [ ] **Step 2: Amend the record**

Under `## Status`, after the paragraph that begins "Amended 2026-12-01",
add, with the day's date (`date -u +%F`) in place of `<today>`:

```markdown
Amended <today> by the change `craft-public`, under the operator's
decision of 2026-12-09, 15:38Z, that the Escape Wheel is one public
repository, escapewheel.org, into which the craft moves out of sigil-craft,
with what becomes of sigil-craft left to the city. sigil-craft leaves the
list: it is kept privately on Radicle as the archive of the craft's
history, nothing is changed in it again, and the crafting circle, which
read its copy on GitHub, reads the craft from escapewheel.org. The mirror
stops writing that copy when Babbie's list follows this record.
```

In the Decision, "The ten repositories mirrored" becomes "The nine
repositories mirrored", and the table's row for sigil-craft goes. Change
no other sentence. Run the tests again, and the repository's whole check
as its `AGENTS.md` gives.
Expected: every test passes.

- [ ] **Step 3: Commit and deliver**

```sh
git add -A
git commit -m "Take sigil-craft off the GitHub mirrors, since the craft is kept in escapewheel.org"
```

Verify: the repository's check passes, and `grep -n sigil-craft` on the
record finds it in the two Status paragraphs alone and in no row of the
table.

### Part 6: weforge-infra, Babbie's mirror list follows

Repository weforge-infra, private, a rig of the city. Babbie's list of
mirrors is part of its guest configuration and follows ADR 0036. The
change reaches Babbie at its next restart, which is the Mayor's to
schedule (D3), and until then the mirror goes on reading a repository
that no longer moves. This part starts with Part 5, on the same word.

The part is complete when its patch is merged and the repository's checks
pass.

**Requirements**

1. `os/guest/babbie/github-mirrors.nix` no longer lists sigil-craft, and
   `os/guest/babbie/github-mirrors/sigil-craft.pub` is removed.
2. Every other living file of the repository that names sigil-craft,
   `AGENTS.md` and `docs/operations.md` among them where they do, says
   what is true now: the craft is kept in escapewheel.org under `craft/`.
   Nothing else of those files changes.
3. The repository's checks pass.

#### Task 6.1: Shorten the list

**Covers:** 1, 2, 3

**Files:**
- Modify: `os/guest/babbie/github-mirrors.nix`
- Delete: `os/guest/babbie/github-mirrors/sigil-craft.pub`
- Modify: `AGENTS.md`, and `docs/operations.md` where it names the mirror

- [ ] **Step 1: Find what names it**

```sh
git grep -n 'sigil-craft' -- . ':!docs/superpowers' ':!docs/evidence'
git grep -n -i 'ten mirrors\|ten repositories\|10 mirrors' -- . ':!docs/superpowers' ':!docs/evidence'
```

- [ ] **Step 2: Make the change**

Remove sigil-craft's entry from the list, remove its key file with `git
rm`, and bring true each living file the first step lists, changing the
lines that name sigil-craft or count the mirrors and no other. A check
that counts the mirrors is changed with the list, test first. Run the
repository's checks as its `AGENTS.md` gives.
Expected: they pass.

- [ ] **Step 3: Commit and deliver**

```sh
git add -A
git commit -m "Take sigil-craft off Babbie's mirror list, as ADR 0036 now reads"
```

The patch's description says that the change reaches Babbie at its next
restart and asks for none of its own.

Verify: `git grep -n 'sigil-craft' -- os/` prints nothing; the first
step's two searches print only lines that are true as they stand, each
named in the patch's description by its file; and the repository's checks
pass.

## The deploy

The deploy's tasks, in order. Each is a step on a machine or in the store
that no patch delivers. D1 and D2 are a hand's and may follow Part 2 at
once; D3 and D4 are the Mayor's and follow the parts.

- **D1. Check and publish from a fresh clone.** After Part 2's merge, and
  agreed with the Mayor so that no entry's hand publishes at the same
  time. In a new scratch directory, in a shell where `unset SIGIL_CRAFT`
  has run and `[ -z "${SIGIL_CRAFT:-}" ]` holds: `rad clone
  rad:z3qzBQqJpzAQnQ1NRfUXxUT7eXNb6`; then in the clone, the frames'
  install as `AGENTS.md` gives, `bin/check`, and `target/bin/site
  publish`. Done when `bin/check` ends `everything passes` and the publish
  ends without a problem, in one of its two ways: it publishes `main` and
  confirms that the seed serves the new `pages`, or, since this change
  alters no page, it says "the seed already serves pages at <commit>,
  published from main at <commit>". Either way it has checked that
  commit's text by that commit's `craft/voice/`, in a clone that holds
  nothing private.
- **D2. Record the proof.** A patch to escapewheel.org that fills "The
  proof" in `docs/evidence/2026-12-craft-public.md`: the clone's commit,
  the commands as run, the last line of each, and the time (`date -u
  +%FT%TZ`). Done when the patch is merged.
- **D3. Babbie's restart, the Mayor's.** The restart that next carries
  weforge-infra's `main` carries Part 6. Nothing waits on it. Done when
  the mirror service on Babbie no longer lists sigil-craft.
- **D4. The city's own, the Mayor's, after Part 4.** Re-file sigil-craft's
  six open findings in escapewheel.org's scope, each naming the bead it
  replaces, and close the old ones with the new bead's name. Remove the
  rig (`gc rig remove sigil-craft`) and commit the city's `city.toml`.
  Close the `sigil-craft-rig` change's epic: its parts were closed on
  2026-12-02 with its conditions checked, and its outcome is superseded
  by `craft-public`. Bring the Mayor's notes true: a site hand's charge
  no longer sets `SIGIL_CRAFT`, and a change to the craft is a change to
  escapewheel.org, merged outside circle hours. Offer the operator, as
  one act file, what only their hand can do to GitHub's copy of
  sigil-craft and its deploy key: archive it or delete it. The change
  does not wait on the answer.

One check in pentaxis93-nix-config, `checks/weforge.nix`, makes a
directory at the old clone's path inside its test machine to show that no
unit links a clone's skills into Antigravity's global skills. It stays as
it is: what it guards, that no such unit exists, is as true after the move
as before, and changing it would ask a restart of Babbie for no change in
what is checked.

## The way back

From the cutover (Task 3.2) until the old module's removal (Task 3.3), the
circle can be returned to sigil-craft's copy, which is frozen but whole,
outside circle hours, in the shared checkout:

```sh
cd ~/src/sigil-workings
git submodule deinit -f .agents/escapewheel.org
git revert --no-edit <the commit of Task 3.1, as it arrived on main>
git submodule update --init .agents/craft
git status --porcelain
git push origin main:refs/heads/main
```

The rehearsal ran this order: it restores the links and the old submodule
and leaves the status clean. Parts 4, 5, and 6 wait for Task 3.3, so
nothing has been retired while the way back is open. Part 2 needs no way
back for the circle's sake: escapewheel.org checks itself whether or not
the circle reads it. Should a circle open on the new home without its
skills, its instructions give it the one command that fetches them, as
they do today.

## The outside review

Reviewed once, on 2026-12-09, by Gemini through `agy` (Orchestrator
(Neon); the run recorded `gemini-4-neon-high` for every step),
read-only, from this checkout, against the operator's outcome and the
charge's questions. Its verdict was to revise, with six blockers, eight
should-fixes, and seven notes. What the plan took, and what it did not:

- **Taken, the manifest's gate.** The list of cleared files was made by
  hand, and nothing checked that a held file was off the manifest. The
  manifest is now cut from the record's own table (Task 1.3), and the
  import refuses a manifest the record's verdicts do not bear out (Task
  2.1), along with a link or any file that is not a regular one.
- **Taken, the scans' blind spots.** Names are now found across a line's
  end, taken from a card's quoted and unquoted values alike, a file the
  scans could not read is named, and the secrets scan can no longer fail
  unseen.
- **Taken, the cutover.** The change is prepared in a clone of its own,
  so the shared checkout's git directory is not written before the
  cutover; the fast-forward is checked before anything is torn down; and
  the submodule is checked out at the recorded commit, so the status is
  clean. The rehearsal was run again in this form.
- **Taken, the order.** The archive's notice and the mirror list's change
  now follow the first circle on the new home, as decision 9 had said and
  the first draft's order had not. The cutover is Part 3's own delivery,
  so the build's parts still precede the deploy.
- **Taken, smaller things:** Task 1.3's order and its scratch files; the
  publish's second way of ending; ADRs 0001, 0006, and 0014 amended by
  dated paragraphs; the second reader's prompt, batches, and the removal
  of its own conversations alone; the wider searches of Tasks 2.3 and 6.1;
  the render test's line on `craft/`; and the word of the Mayor before
  Parts 5 and 6.
- **Taken in part, what the plan says of private files.** The plan no
  longer says how a private file is laid out or quotes a heading of one,
  and host paths are written from the home directory. It still names the
  library's copy on Babbie and the private reference's text directory by
  path: pentaxis93-nix-config's README, which is public, names both, and
  the plan says nothing of what stands under them.
- **Not taken: a shallow or sparse submodule.** The whole repository is
  21 MB, most of it the tip's own files, so a shallow clone saves little,
  and a sparse checkout is a setting of each clone that `.gitmodules`
  cannot carry. Decision 8 now gives the weight, the pointer's drift, and
  the nested instructions file their sentences.
- **Not taken: running the craft's own check in the bare copy of Task
  2.5.** That check reads git's list of tracked files, which a bare copy
  has not. `bin/check` runs it in the checkout, and D1 in a fresh clone.

## Self-review

- **The brief's six conditions:** one public repository, Part 2; check and
  publish from a fresh clone, Tasks 2.2 and 2.5 and D1; the circle reads
  escapewheel.org and sigil-workings stays private, Part 3; nothing of the
  operator's own goes public, Part 1 and the import of Task 2.1; the
  glossary pass and ADR 0007's decision move with the craft, Tasks 2.1 and
  2.4; the circle works every day and sigil-workings is untouched in its
  hours, the global constraints, Task 3.2, and the way back.
- **The charge's six questions:** where the craft lives and how the circle
  reads it, decisions 1 and 8; the reading, by whom, against what, and its
  record, decisions 4 to 6 and Part 1; sigil-craft, its history, its
  mirror, and the `sigil-craft-rig` change, decisions 2, 3, and 14, Parts
  4 to 6, and D4; what else names the craft's path, "What the plan found",
  Tasks 2.3 and 2.4, and D4; the proof, decision 13, Task 2.5, D1, and D2;
  the parts by repository and the deploy's tasks, above.
- **Names agree across tasks:** the manifest is
  `docs/evidence/craft-public/manifest.sha256` and the record
  `docs/evidence/craft-public/reading.md` in Tasks 1.3, 2.1, and 4.1; the
  constants `REFERENCE` and `COMPANION` and the function `voice(root)` in
  Task 2.2 are the ones the tests of the same patch use; the submodule's
  path is `.agents/escapewheel.org` in Tasks 2.3, 3.1, and 3.2 and in ADR
  0025's consequences.
