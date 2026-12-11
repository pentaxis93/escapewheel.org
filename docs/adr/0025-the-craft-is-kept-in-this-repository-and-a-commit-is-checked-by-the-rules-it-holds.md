# 25. The craft is kept in this repository, and a commit is checked by the rules it holds

Date: 2026-12-09

## Status

Accepted.

Recorded on 2026-12-11 from the operator's standing decision of 9 December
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
