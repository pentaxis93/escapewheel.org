# 3. The site is the Wheel's sigil library and the notes of its workings

Date: 2026-11-22, 2026-11-24

## Status

Accepted, amended 2026-11-26, 2026-11-30, and 2026-12-14.

Recorded on 2026-12-01, after the fact, from the sigil-library design
([2026-11-25-sigil-library-design.md](../superpowers/specs/2026-11-25-sigil-library-design.md)),
the repository's history, and the operator's own record, which the liaison
checked.

Amended 2026-11-26 by the operator: the site is named "a horological
grimoire", and no longer "lab notes".

Amended 2026-11-30 by the crafting-circle design: the shaping of a working
before its publication moved into `sigil-workings`, a private repository, so
"no second archive" holds of published work.

Amended 2026-12-14 when the operator withdrew the request of 2026-11-26 to
keep "Notes from the escapement" in the footer, as recorded in
[ADR 0027](0027-best-practice-navigation-in-the-header-and-footer-is-the-top-priority.md).
The line left the footer on 2026-12-19, when the operator decided that the
footer is designed at the project's discretion, by convention, as ADR 0027
records.

## Context

The Wheel's workings each take the form of a watch face, and each, once its
wear has closed, is published. Before escapewheel.org existed there was no
one place that kept a working and its face together for a reader, and the
question was whether the site would be that place or a window onto an
archive kept elsewhere.

The operator decided it in two steps. On 2026-11-22 they decided that
escapewheel.org is the sigil library: each working and its face are kept on
the site once published, with no second archive and no separate private
sigil repository. On 2026-11-24 they decided that the site is the Wheel's
public lab notes: a public journal exactly, framed and named as lab notes.
No reason for either was recorded.

Two later decisions changed parts of this. On 2026-11-26 the operator gave
the site its words: "a horological grimoire" beside its name and as its
short description wherever one is declared, and "Notes from the
escapement" on the footer's last line. From then no string of the site says
"lab notes". No reason was recorded. The framing stayed: the look is a
watchmaker's lab notebook, and the design names the lab-notes framing among
the sources of its look.

On 2026-11-30 the crafting-circle design was decided. Its file is
`sigil-craft`'s `docs/superpowers/specs/2026-11-29-crafting-circle-design.md`,
named for the day it was begun. It moved the shaping of a working before
its publication into `sigil-workings`, a private repository. That is a
private repository of workings, which the decision of 2026-11-22 had
excluded, and it holds what is not yet published. What is published is
still kept in one place.

## Decision

What holds now:

escapewheel.org is a horological grimoire: the Wheel's sigil library, and
the notes of its workings. Each published working and its face are kept
here, in this repository and on the site, and there is no second archive of
published work. The site's look is framed as a watchmaker's lab notes, and
the site is named "a horological grimoire", the operator's phrase.

A working before its publication is not this repository's: it is shaped in
`sigil-workings`, and its entry comes here when it is published.

## Consequences

The site's design states the sigil library as its purpose, and "a
horological grimoire" as its short description, in `site/site.toml`, the
frame, the cards, the feed, and `llms.txt`.

An entry, its face, and its prayer in the Escape Wheel are kept here and
nowhere else once published. Nothing keeps a second copy of a published
entry in sync, and a change to a published entry is made here.

An entry is drafted from its working's folder in `sigil-workings`, by
[docs/site.md](../site.md#drafting-an-entry) and
[docs/new-entry.md](../new-entry.md), which take only the entry's files and
the working's facts from it. Public text names that repository and a file's
path, and nothing of what a file holds.
