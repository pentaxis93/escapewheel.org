# 45. A correspondence table enters by admission after its back test

Date: 2026-12-19 and 2026-12-22

## Status

Accepted

## Context

A table of correspondences is a third party's tabulation that sets items of
several traditions in rows. Such a table lays relationships over the site's
graph, so it can change what the Wheel is as the graph grows. A text that
carries tabular matter in passing is a text and not a table.

The general reference of the Wheel's library
([ADR 0044](0044-the-wheel-keeps-a-library-of-its-source-texts.md)) is where
such tables stand. The
design (`docs/superpowers/specs/2026-12-22-source-library-design.md`
at commit `08f6996b3f9d`, under "A table of correspondences") gives the back
test and the gate in full.

## Decision

### Admission, decided by the operator

On 2026-12-19 (23:40Z) the operator decided that a correspondence table
enters the site's graph only when the operator admits it, one table at a
time, after its back test. The back test shows what the table would change in
the site's graph. Its report waits for the operator with no deadline, and
only that table waits, while the pass shelves and the rest of the library
keep moving. Their reason: whether an overlay spoils the Wheel is a judgment
of magical validity, the operator's test for the Wheel.

The liaison, in the operator's part and for the operator to correct, answered
on 2026-12-22 (19:51Z) that a book that is itself such a table comes in only
by admission, and is not on the site to read before it. An admission may be
of a table to read, with nothing bound.

### A table is bound to glossary terms alone

By the liaison's second answer of 2026-12-22 (19:51Z), an admitted table is
bound to glossary terms and never to a station, a pass, a Quarter, a tag, or
a lens. A binding says that one cell names the same item as one term, and a
binding never names a term of the site's own. The liaison's reason: the
charge wants tables there to identify correspondences, and not to put any
tradition at the Wheel's center. This is the scope of the change that builds
the library and no rule for good: a later table that needs more is a new
question for the operator.

A correspondence changes nothing the graph already holds. It adds no term, no
claim, no lens, and no link in any page's prose, and the assertion stays the
table's.

### An admission is tied to the bytes it admitted

The design, which the liaison approved in the operator's part on 2026-12-22
(20:12Z), has an admission record the hashes of the table's record, its
cells, its bindings, and the report the operator read. A table with no
admission, or with a file or report changed since, is refused until it is
tested and admitted again, as a changed definition is refused until it is
read again. A candidate is prepared outside the repository, so the tree holds
admitted tables alone.

### The back test and the gate are built when a table is named

On 2026-12-22 (20:12Z) the liaison, in the operator's part, decided that the
back test and the gate's own parts are built when the operator names the
first table, and not before. Their reason: until a table is named, the two
protect nothing, and the operator's principle of 2026-12-19 on the site's own
machinery counts what a program costs to keep for its whole life. The cost,
as the liaison put it: the first table named waits for those two parts to be
built.

## Consequences

`site check` refuses any file under `library/tables/`, at any depth, so the
gate is closed before it is built. The change that builds the back test and
the gate replaces that refusal with the admission's checks.

No table is prepared, as a candidate or otherwise, until the operator names
one. The tables put to the operator, the refused ones included, are
registered with their date and reason in
[docs/library.md](../library.md#the-tables-put-to-the-operator).

The check cannot tell that a work brought in as a text is itself a table. The
library step says that such a work is not imported, and the review of an
import is asked whether any text in it is one. A check also cannot tell
whether an admission was given: the register in `docs/library.md` is what a
reader checks it against.
