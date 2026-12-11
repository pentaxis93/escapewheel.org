# 24. The craft's rules are kept privately

Date: 2026-12-08

## Status

Superseded

[ADR 0025](0025-the-craft-is-kept-in-this-repository-and-a-commit-is-checked-by-the-rules-it-holds.md)
supersedes this record, by the operator's decision of 9 December 2026: the
craft is kept in this repository. The record is kept as it stood, amended
2026-12-08.

Recorded on 2026-12-08 from the operator's decision of that day. It
supersedes ADR 0015, which is withdrawn from the current tree.

Amended 2026-12-08, at 21:06Z, by two answers to the outside review of
this change. The operator cut three sentences from the site's pages: from
the Philosophy page, a clause on how the entries' Field notes are made,
and from the colophon, two sentences on how a working's statement is
made. Reason (theirs): what the site does not claim is part of what the
work says, while how the notes and the workings are made is a promise of
method, and the entries show their practice without the pages promising
it. The liaison, reading the operator's decision of the same day, sent
ADR 0007, on how a glossary definition is sourced, and the glossary pass,
the procedure that writes the glossary, to the craft as well, since they
say how a definition is made and the glossary's own citations show the
practice; the operator may correct this. ADR 0007 is withdrawn from the
current tree with this amendment, and the glossary pass's design, plan,
and evidence leave it with the procedure. The glossary's file, its seal,
its readings, and their check stay here as machinery. ADR 0006, on the
register, stays, being house style that says nothing of how a working is
made.

## Context

The site's text was held to a voice reference kept in this repository, to
its companion of model passages, and to a check whose rules and cases the
tools carried. ADR 0015, now withdrawn, recorded that decision. The
repository is public, and the reference, its companion, and the check's
rules and cases were public with it.

## Decision

The operator decided on **2026-12-08** that the craft is private: the work
is public, and how it is made is not. Reason (theirs): the site earns its
reader's trust by following its craft consistently over a long time, not
by public promises or by making the craft public.

- **The rules by which the site's text is made are kept in the craft's
  private repository, sigil-craft, and nowhere in this repository or on
  the site.** They are the voice reference, the reference's companion, and
  the rules and cases of the voice's check. The reference is the file
  `voice/voice.md` there, and its companion `voice/voice-passages.md`.
- **The check's machinery stays here.** `site check` reads the rules and
  cases from a checkout of sigil-craft that the environment variable
  `SIGIL_CRAFT` names. Without it, or where the files cannot be read, it
  reports one problem and fails. `site publish` checks the voice the same
  way before it publishes and refuses without it, so every publish is still
  checked. `site render` and `site preview` do not read it.
- **ADR 0015 is withdrawn from the current tree, superseded by this
  record.** The repository's history keeps it. The designs, plans, and
  evidence that carried the rules leave the tree with it, and the history
  keeps them too.
- **The glossary pass is kept with them** (amended 2026-12-08, above).
  sigil-craft holds the procedure at `glossary/glossary-pass/SKILL.md`,
  and the decision ADR 0007 recorded beside it. A session reads both from
  the checkout that `SIGIL_CRAFT` names.
- **Nothing replaces them publicly.** No page or document of the site
  states a method of writing or promises objectivity.

## Consequences

- `bin/check` needs `SIGIL_CRAFT`, naming a checkout of sigil-craft. On
  the host where the site is published, that is a checkout at its `main`.
- The site no longer serves the reference or its companion, and
  `llms.txt` no longer lists them.
- A problem the check reports names its place, the word, and the clause of
  the voice reference; what the clause says is in the private repository.
  A problem in the reference or its companion is named against them.
- A record, document, or design in this repository that cites the
  reference names it and says it is kept privately; it does not restate
  what it holds.
- History is not rewritten. Only the current tree changes.
