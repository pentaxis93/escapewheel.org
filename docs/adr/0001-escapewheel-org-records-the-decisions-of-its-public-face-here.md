# 1. escapewheel.org records the decisions of its public face here

Date: 2026-12-01

## Status

Accepted, amended 2026-12-09.

Amended 2026-12-09 by
[ADR 0025](0025-the-craft-is-kept-in-this-repository-and-a-commit-is-checked-by-the-rules-it-holds.md):
decisions of the craft, how a working is crafted, are recorded with the
craft, under `craft/`, in this repository. The decision ADR 0007 recorded
stands there with the glossary pass. The sentences below that place the
craft's records in `sigil-craft` say what held from 8 December 2026 until
this amendment.

## Context

escapewheel.org is the public face of the Wheel's published work: the site,
the faces it keeps as their code, the Escape Wheel, and the machinery that
checks, renders, and publishes them. Many decisions shape it, and until now
they were kept in the designs that made them, under
`docs/superpowers/specs/`, each with its date and reason beside the rule it
set. A design is the record of one change, however. A session that plans a
later change reads the designs its own work names, and a decision made in an
earlier design, or amended by a later one, is easy to miss. Some decisions
were never written in this repository at all, such as the rule that the
programs WeForge writes are in Rust, which lives in weforge-commons.

On 2026-12-01 the operator decided that escapewheel.org keeps Architecture
Decision Records for the decisions of its public face, its machinery and its
published form. Their reason: the decision that its machinery is written in
Rust needs a home, and so do the earlier decisions that still shape the site.

weforge-commons (`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`) keeps WeForge's
ecosystem decisions in `docs/adr/`, in Michael Nygard's form, and the city
reads that form. A record here takes the same form, so that a session that
knows one series reads the other.

## Decision

Decisions of architecture for escapewheel.org's public face are recorded as
ADRs in `docs/adr/` of this repository. The public face is the site's
machinery and its published form: what the repository keeps, how the site
is built, checked, rendered, and served, and what a reader is shown and
how. A change that makes such a decision, or that meets one not yet
recorded, writes its record in the same change.

A record is a Markdown file named `NNNN-sentence-slug.md`, numbered in
sequence from 0001 and never reused, whose slug is its title in lowercase
words joined by hyphens. Its title states the decision as a sentence. It
gives its date, then the sections Status, Context, Decision, and
Consequences, as weforge-commons' records do. A record of a decision of the
operator's names it as theirs and gives their reason, or says that no reason
was recorded and supplies none.

A record is history and stays. A later decision that amends or replaces one
is a new record, or a note in the old record's Status that names the later
decision and its date, and the old record is kept, marked amended or
superseded, with a link to what replaced it.

A decision made before this record that still shapes the site is recorded
after the fact. Such a record is dated when the decision was made, and its
Status says when and from what it was recorded: the designs, the
repository's history, and the operator's own record, as checked by the
liaison, the session that speaks for the operator in WeForge's city. The opening set records the
earliest of them (ADRs 0003 to 0007, of which
[ADR 0024](0024-the-craft-s-rules-are-kept-privately.md) has since withdrawn
0007 from the current tree). The rest of the past is recorded on
contact: a change that meets an unrecorded decision writes its record then.

Decisions of the craft, how a working is crafted, are not this
repository's. They are to get records of their own in `sigil-craft`,
privately, by a later change there.

## Consequences

The [README](../../README.md) indexes the records in a table, newest first,
with each one's status, and a change that adds or amends a record updates
it.

[AGENTS.md](../../AGENTS.md) points a session here, so that a change finds
the decisions it touches before its design is written.

A design under `docs/superpowers/specs/` still states the operator's
decisions with their dates and reasons, as the design's own record. Where a
design makes a decision of architecture, it is recorded here as well, in the
same change.

A decision that binds more than one WeForge repository is recorded in
weforge-commons, by its own
[ADR 0006](https://weforge.build/nodes/seed.weforge.build/rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY/tree/docs/adr/0006-ecosystem-decisions-are-public-in-weforge-commons.md),
as WeForge's choice of Rust and its American English are. A record here
cites such a decision where it bears on the site.

Everything committed here is public, so a record holds what
[AGENTS.md](../../AGENTS.md) allows any committed text to hold: a private
repository is named by a file's path, and never by what the file holds.
