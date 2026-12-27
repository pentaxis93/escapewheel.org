# The library: filling a shelf, and the gate for a table

The Wheel keeps a library of its source texts in `library/`: a shelf for each
pass and one for the Apex, each holding what its stations rest on and what the
glossary cites for them, and a general reference tied to no pass
([ADR 0044](adr/0044-the-wheel-keeps-a-library-of-its-source-texts.md)). This
file is the routine that fills a shelf and the gate a table of
correspondences passes. [docs/site.md](site.md#the-library) is the reference
for the files and what `site check` holds them to.

## When a shelf is filled

The library step runs at the start of a pass, before the pass's first
formulation, and again whenever a station of the pass comes to rest on a
passage the shelf lacks. The Mayor starts it.

No formulation and no casting waits for a shelf. Formulation and casting
continue while a shelf is being prepared: where a pass's shelf is not ready,
the circle works as it does without one, and the shelf serves from the day it
lands.

## The library step

It is session work with ordinary tools, and no program imports a text.
Before editing the tree, write on the task a checklist of the editions and
passages expected.

1. **List what the unit rests on:** the citations in its stations' accounts
   and its pass's text, and the sources of the glossary terms those accounts
   link (`target/bin/site sources`).
2. **Find the edition** for each, preferring the printing the site already
   cites. The scope is what the stations rest on and what the glossary cites,
   never the tradition's canon. A work that is itself a table of
   correspondences is not imported: it goes to [the gate](#the-gate-for-a-table).
3. **Make the license finding** and write it, before anything is fetched to
   keep. A text is kept only in the public domain, meaning out of copyright
   both in the United States and under a term of the author's life plus 70
   years, or under CC0, CC BY, or CC BY-SA
   ([ADR 0044](adr/0044-the-wheel-keeps-a-library-of-its-source-texts.md)).
   The finding covers the work, its translator, and any figure or other part
   made apart from them. Where a text that fails is central to the unit, the
   shelf names its edition and places, and none of its words are kept.
   Austin Osman Spare's *Book of Pleasure* and *Anathema of Zos* stay cited
   by locator, none of their words held, until a scan of each first printing
   is found, whatever the date
   (`docs/superpowers/specs/2026-12-22-source-library-design.md` at commit
   `08f6996b3f9d`, under "The parts, in order").
4. **Fetch, and record the bytes** as fetched: each file's address, the day,
   its SHA-256, and its size, before anything is decoded or converted.
5. **Prepare the reading text** for the extent the unit rests on, give each
   division the address its work's own reference system gives it, and read it
   against the page images, or record what it could be read against. OCR is
   never kept as it comes: it is held only as far as it has been corrected
   against the page images. Tabular matter inside a text stays as the
   printing has it: as words in their order where it reads so, and as a
   figure of the page where it does not. Nothing is drawn out of it into
   rows and columns, since a source held whole overlays nothing on the
   site's graph (the liaison, 2026-12-20).
6. **Write the record,** and the shelf in `site/copy/library.md`, with a link
   to each text and to the passages the unit rests on.
7. **Point the citations at the shelf,** where the shelf holds the edition
   and translation an account cites. Where it holds another, the account's
   link stays as it is. The glossary's definitions and sources are not
   edited: their links to the shelf are computed.
8. **Check, look at the page at a phone's width, and patch.** Run `bin/check`.

**Review before commit.** The repository is public, and what is committed
cannot be taken back. Before the first commit of an import, a second reader
verifies, from the working tree and the sources: each license finding against
the facts its `basis` names, the edition, every figure cut from it, looked at
for a stamp or a mark that is not the work, the reading text against its
source, and that no text in the import is itself a table of correspondences.
The patch's review is asked to verify the license findings and the reading
text again.

## The fetched files

The fetched files are not committed. The record names them in comments: the
public locator, the day, the SHA-256, the size, and, where a source has
several files, what each one is.

- **Staged files.** A file fetched for an import is kept outside the
  repository until the import's patch has landed, so that the review reads
  what the importer read. Nothing promises it beyond that.
- **A later reading** fetches the stated edition again and compares hashes.
  Where the file upstream has changed, name the new file beside the first, never
  over it, and read the affected extent again.
- **Where no copy can be recovered,** record the gap on the task. The last
  reviewed text stays under its stated verification status.
- **Pages that are not the work** are never committed: a scanner's page of
  thanks, a lending library's stamps, and their like.

## The gate for a table

A table of correspondences enters the site's graph only when the operator
admits it, one table at a time, after its back test
([ADR 0045](adr/0045-a-correspondence-table-enters-by-admission-after-its-back-test.md)).

**The gate is closed.** `site check` refuses any file under `library/tables/`.
The back test and the checks of an admission are not built: they are built
when the operator names the first table, which waits for them. No table is
prepared, as a candidate or otherwise, until the operator names one, through
the liaison.

The design,
`docs/superpowers/specs/2026-12-22-source-library-design.md`
at commit `08f6996b3f9d`, gives, under "The gate", the steps the change that
builds them follows. In short:

1. The candidate is prepared outside the repository, its license found by the
   rule above, its cells read against the page images, and its bindings to
   glossary terms read by a second reader.
2. Its back test shows what it would change, and its report waits for the
   operator with no deadline. Only that table waits.
3. The operator's decision, its date, and its reason are recorded below,
   whether they admit the table, refuse it, or ask for a narrower one.
4. On an admission, the back test runs again against `main`. A difference from
   the report the operator read goes back to them before anything is merged.
5. One patch adds the table with its report and its admission.

## The tables put to the operator

| Table | Date | The operator's decision | Their reason |
| --- | --- | --- | --- |

No table has been put to the operator.
