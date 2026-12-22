# Source library implementation plan

Date: 2026-12-22

Slug: `source-library`

**Spec:** `docs/superpowers/specs/2026-12-22-source-library-design.md`

**Goal** — Give the Wheel a public library of the editions its stations and
glossary rest on, and give the circle a way to find the passages for its work.

**Architecture** — The site reads one checked library from versioned TOML,
Markdown, and figures. The CLI and renderer use the same anchors and citation
matches. Each shelf import verifies the edition and its rights before it adds
reading text. The Wheel's graph acquires no relations from a shelf.

**Tools** — Rust, Serde TOML, pulldown-cmark, the existing site renderer and
asset pipeline, component CSS, Playwright, and the craft's Python check.

> Work from the approved design and this plan. Use the existing test-first
> build workflow for parts 1 and 2. Carry each import as its own reviewed
> patch and carry part 4 through the craft's merge window.

## Order and proof

| Part | Wait for merged parts | Delivery |
| --- | --- | --- |
| 1. Records and schema | None | One patch |
| 2. Reader's pages | 1 | One patch |
| 3. First shelves | 1 and 2 | Three patches, one per shelf |
| 4. Craft | 1 | One patch, merged outside the circle's hours |

Parts 5 and 6, the correspondence back test and admission gate, wait until the
operator names a first table. They have no tasks in this plan. Part 1 refuses
every file under `library/tables/`. The question of how the future back test
obtains the glossary-use projection belongs to the plan for the first table,
when the graph and its current renderer can be inspected.

Each code or content patch passes `bin/check` and
`python3 craft/bin/check`. The latter also proves the craft part alongside
the read-back in task 4.1. Use made-up words in fixtures. Keep existing
URLs, first-use accounting, entry instants, feed, share cards, term seals, and
the site-wide 112 MiB limit. Compare a render without shelves against the
same tree before each of parts 1 and 2, using identical render mode and
inputs. The stylesheet and specimen added in part 2 intentionally change
the design surface. Compare the rest of the empty-library rendering with
that change accounted for, including asset references as applicable.

Confirm each part on Radicle after merge. The Mayor starts dependent parts
from canonical `main`, and publishes from the seed's canonical checkout
after the three shelves and the craft have landed. Read back the live Library,
three shelves, their texts and twins, and each eligible station citation.
The live check should also confirm the library has no correspondence table.

## Planning decisions of 2026-12-22

- **ADR numbering.** The titles in task 1.1 identify the records. At build
  start, allocate the next free numbers from current `main` and check open
  patches for collisions. Recheck before merge. This follows the repository's
  sequence without reserving numbers on a planning branch.
- **Fetched source files.** Use the existing staging copy for the first
  imports and their reviews. Keep that copy until the three patches have
  landed. The durable record is the public source locator, date, hash,
  size, and role of each input, with the reviewed reading text and crops in
  Git. The build never needs the fetched files. For a later reading, fetch
  the stated edition and compare hashes. When an upstream file has changed,
  add a new source-file record and reread any affected extent. If no copy
  can be recovered, record the gap and keep the last reviewed text under
  its stated verification status. This implements the design's decision
  to avoid a permanent raw store and an import pipeline. The staging
  copy has no guarantee beyond review. In particular, a lost Ruland
  transcription may prevent future additions from that copy. The design's
  Library section supplies the trade-off about source bytes and hand
  corrections.
- **Staging manifest.** `tools/taiji.py` exists in the current staging
  tree, and the manifest's reconstruction directions already name it.
  Confirm the file is in the Apex hand's copy and use the staged inputs
  directly. Report any difference in that copy on the import task. The
  manifest omits the station-5 worksheet and in particular its separate
  Müller passage, *Bṛhadāraṇyaka Upaniṣad* 3.9.26. Task 3.3 reconciles all
  nine worksheet sections against their source records and the scope rule.
  The public replacements for the worksheet are the text records and the
  station report. Keep import notes on the task and leave the staging
  manifest and its scripts out of the public tree.
- **Station editions.** Read the station's citation and the printing
  together. Udāna's *Praśna* citation points to an English verse explicitly
  credited to Müller, Oxford Clarendon 1884, even though its host presents
  a larger compilation. Its account cites the verse and draws on the
  English translation. Link it to the checked 1884 verse once held.
  Apāna and Samāna's *Praśna* references point to the Sandeepany edition
  and stay there. Recheck the live accounts at build time.
  [Udāna's cited verse](https://upanishads.vidhyamitra.com/prashna/3/7/)
  [Müller's 1884 volume](https://archive.org/details/p2upanishads00mluoft)
- **Page order and names.** In sitemap order put the Library after the
  Glossary, then the shelves in file order and their texts on first
  encounter. The Statistics sorter follows sitemap order. Give `llms.txt`
  a Library section between Entries and Optional in the same order, with
  every twin listed once. The Colophon gives the Library its own
  “Source texts and their editions” line after Philosophy and before Guided
  Practice in both formats. Use “The Pujie library and what
  each face reads” for the Installation link when the Library line first
  appears, preserving the old empty-library output. The first shelf patch
  adds the license paragraph to the Colophon copy.
- **Parts and patches.** Keep the glossary line in part 2 with the pages
  it links. The three shelf patches share `shelves.toml`, the Hub file, and
  possibly the first Colophon paragraph. The three tasks are independently
  ready after part 2. Prefer Apex, alchemy, and vāyus when all are ready.
  The Mayor routes each task to its own import hand and publishes each
  patch independently. Use the part 3 convoy for tracking and the
  one-patch build continuation for parts 1 and 2. Before each shelf
  merge, compare with canonical main and resolve shared shelf and Hub
  edits by preserving prior imports. The first actual import to land
  includes the Colophon paragraph. Subsequent patches carry it forward
  from main. If ownership changes during rebase, recheck the revised
  patch and its rendered pages before merge. Close the tracking convoy
  when the three patches have landed. Part 4 may start as soon as part 1
  lands. Use a hand for part 4 so the Mayor can hold its merge until
  outside the circle's hours.

## Library

The need was a testing technique that catches a disagreement between the
library check, renderer, and report without requiring the browser or a real
edition for each rule. The reference library was read on 2026-12-22. Its
[design reading](../specs/2026-12-22-source-library-design.md#library)
already serves the choices about provenance and stable addresses. The plan
uses one synthetic source tree through the actual checker and renderer,
with small negative fixture variations and one narrow browser traversal
(library record, 1). The plan's reading is kept in
`pentaxis93-library: citations/escapewheel.org/2026-12-22-source-library.md`.
It lists no corrections.

### Part 1: escapewheel.org, Records and schema

Starts from the approved design and current main. It consumes no other
part. Ship checked schema and the report with no shipped shelf or public
library page, and record the decisions in the repository.

**Requirements**

1. Keep the two dated decisions, the license amendment, and the operator and contributor routines.
2. Load and validate the approved shelf, text, provenance, rights, passage, figure, and file rules, including a closed `library/tables/`.
3. Give the check, renderer, and report one heading and citation contract and keep the Wheel's graph independent of the library.
4. Provide a read-only `site library` with shelf, station, and weight read-back.

#### Task 1.1: Record the library's rules

**Covers:** 1

Files: `docs/adr/` (two new records), [ADR 0039](../../adr/0039-the-code-is-under-mit-the-content-under-cc-by-4-0-and-a-face-is-content.md),
`README.md`, `docs/site.md`, `docs/library.md`, `AGENTS.md`.
Read back the existing `.gitattributes` rule.

First run `sh tools/test/test-adr-index.sh` as a baseline. Confirm the
index catches the new files before indexing them. Use the titles
“The Wheel keeps a library of its source texts” and “A correspondence table
enters by admission after its back test.” The first records the operator's
2026-12-19 and 2026-12-20 decisions, the liaison's licensing answer, one
reading text per edition, and the native passage address. The second keeps
the operator's 2026-12-19 admission decision and reason, the glossary-term
boundary, the byte-specific admission, and the liaison's 2026-12-22 deferral.
Amend ADR 0039 with date and reason. Distinguish the license of the surrounding
site copy and records from the standing of each edition and its figures.

Put the file and CLI contract in `docs/site.md`. Write the eight import steps,
license-before-fetch and review-before-commit rules, staged-source handling,
and later table decision register in `docs/library.md`. State the gate stays
closed today and that formulation and casting continue while a shelf is being
prepared. Point `AGENTS.md` at that routine and keep unrelated scan pages
out of commits. Add the README layout, report command, license exception, and
ADR links. Keep the root's byte-preserving `* -text` attribute. Write
library Markdown and TOML as UTF-8 with LF, require LF for checked reading
text, and hash its actual bytes. Index figures as binary with the existing
attribute behavior and document the PNG contract. Avoid adding attributes
whose behavior the root rule already supplies.

Verify: `sh tools/test/test-adr-index.sh` and `git diff --check` pass. Read both ADRs against the decision dates and reasons in the design. From each README or AGENTS pointer, reach the one maintenance routine and the report contract. No command for future table work is presented as available.

#### Task 1.2: Check the library's inventory and edition records

**Covers:** 2, 3

Files: new `tools/site/src/library.rs`, `tools/site/src/{lib,check}.rs`,
`tools/site/tests/{check,common/mod}.rs`. Test first with one minimal
fictional shelf and held text, and a locator-only record. Mutate one field
or file per case and assert the rejecting file and field, covering unknown
keys and files; orphan, missing, duplicate, and empty membership; pass
references; reserved slugs; check-date and source hashes; license/status
combinations; and an unknown file at any depth under `library/tables/`.
Cover a missing library, an explicitly empty shelves file, and a nonempty
library with no shelves file. Test that check and render both reject the
invalid tree through the normal entry points.

Add a checked library to the site's existing `Checked` value so rendering
uses the same validation, and share the validator with the CLI. Keep
known-file checking strict and deterministic. Read real files and regular
directories only, rejecting symlinks. When no shelves or records exist the
library is empty. The only root entries are `shelves.toml`, `texts/`, and
an empty `tables/` if present on disk. Follow the design's order and
membership rules. In the braided Hub, resolve both pass shelves through
the set group `Pass 1 · The body`. When the single-tradition schema has
landed, resolve against the pass name and reject duplicate shelves for
one domain and pass. The second landing carries the cutover. Assert the
current branch of that behavior with fixtures.

Require held files for held editions and only a record in a locator
directory. Parse calendar dates, validate source file sizes and full
SHA-256 strings, compare kept bytes to their recorded hashes, and hold the
256 KiB Markdown bound and LF. Enforce one Apex shelf on the Hub and one
general reference. Refuse the Apex group as a pass and reject every
entry under `library/tables/`, including nested directories. A held
edition requires an HTTPS `source.url` and at least one source file. A
locator record can omit the source table entirely, state an HTTPS
landing page when one exists, and list files only when a copy was
fetched and read. A source may have multiple distinct files or hashes.

Held text requires `public-domain`, `cc0`, `cc-by`, or `cc-by-sa`.
A locator can carry any of those statuses while its reading text is
unavailable, or `not-open` when rights have not been established.
`not-open` allows only the record and is the only status that permits
`until`. Require the basis and a check day on every record and the
version, HTTPS deed, and credit on CC BY and CC BY-SA records. Require
the unverified note where applicable. The importer and second reader
judge the rights evidence. For the edition line add a required integer
`year` from 1 to 9999 to the text record, documented in `docs/site.md`.
This is the publication year of the held or cited edition. Keep the
prose `edition` field for the full statement.

Verify: `cargo test -p site --test check library` passes with each mutation diagnosed and a valid held and locator-only text accepted. `target/bin/site check` accepts the current tree with no library data. The test covering the closed table directory includes an arbitrary filename nested beneath it.

#### Task 1.3: Check passage addresses, figures, and citation matches

**Covers:** 2, 3

Files: `tools/site/src/{library,markdown,check,source,destination}.rs`
at their existing inputs and route helpers,
`tools/site/tests/{check,common/mod}.rs`. Test first with a valid H2 and nested
H3, a literal heading in a fence, a figure next to a paragraph, a recorded
citation whose URL is shared by two works, and an independent prose link.
Add failing cases for H1, initial H3, skipped levels, missing/duplicate/
retired IDs, invalid ID syntax, markup attributes, raw HTML and links
including autolinks, figure/file mismatch, a reversed passage range,
unresolved station, ambiguous prefix matches, and a broken local text
link or fragment. Include a text fragment that collides with a retired
ID and a link that mentions the library only inside a code block.

Use pulldown-cmark's heading-attribute option in library Markdown alone.
Check the source span of each heading for the terminal ` {#id}` form on
an ATX heading, and require the parsed heading to carry that ID with no
classes or additional attributes. Keep IDs unique and in document order.
IDs follow ASCII lowercase alphanumeric runs joined by single hyphens.
Treat a retired ID as reserved, and diagnose any new link to it. Leave the
existing Markdown parser options unchanged elsewhere. Retain the checked
heading and figure information for reuse by the renderer. Parse a figure
token only as its own top-level paragraph on a line by itself. Figures use
the four required keys `file`, `sha256`, `alt`, and `caption`. A filename
is a single lowercase hyphenated basename plus `.png`, with no path
components; require matching actual PNG bytes and one placement per figure.
Publish no other source artifacts. Test a malformed figure directive
instead of allowing it to leak into the rendered text. Check the
site-authored `line` fields through the existing voice check. Test a
voice failure on each kind of `line` and the same words passing in the
reading text, `cite`, `title`, `edition`, and `basis`.

For held passages, require `at` and an optional later `to`; for locator
passages, allow an HTTPS `url` and omit both anchors. A passage's optional
station list resolves domain and station anchor independently of citation
matches. For each recorded source use byte-prefix matching of its URL and
case-insensitive substring matching of an optional `cite` discriminator
in the source's `cite`. In prose match URL only against entries without a
discriminator. Detect more than one matching text on actual cited
sources rather than choose a winner. Use the existing Markdown link events
and site paths. Map station accounts (`station.text`) to
`destination::station_path` or to the domain anchor when the account
actually renders there. Map pass copy (`set.text`) to its domain and
group anchor, domain telling (`part.telling`) to its domain, and Quarter
seed sources to the seed fragment where one exists. Use `entry.shown()`
with the renderer's published sections, including its Formulation
commentary rule. Exclude the unpublished Morphology. Map Philosophy's
manuscript introduction to `/philosophy/` and each essay body to
`essay.path`. Read the other rendered page copy at its canonical route,
gating practice copy on the practice page's presence, and include the
public prose of the layers and faces with no station at their rendered
routes. Map each `term.source` to the glossary term's anchor. Test the
live kinds on the synthetic tree with one citation each from domain
telling, an essay, and a seed. Expose the destinations with their
citations for part 2's Rests here.

Resolve `/library/`, `/library/shelves/<id>/`, and
`/library/<text>/[#<id>]` in the checker against the library inventory
even before the pages render. Treat absolute URLs on the site's
configured origin the same as root-relative URLs. Diagnose an empty
library route, an unknown shelf or text, a missing or retired passage
fragment, and any unrecognized path under `/library/`. Leave fragment
checking on other sections to the existing output link check.

Verify: `cargo test -p site --test check library` and the Markdown unit tests pass. A malformed record or local citation fails at `site check`; the corresponding sound fixture passes. The loaded figure and anchor inventory agrees with the record and provides the match for the later renderer without another interpretation of the text.

#### Task 1.4: Report the checked library

**Covers:** 3, 4

Files: `tools/site/src/{main,library}.rs`, new `tools/site/tests/library.rs`,
`docs/site.md`. Start with process tests on a temporary site. Assert the
empty result, shelf and station filters, locator without an anchor, a
station that takes a passage in two shelves, and the error on invalid
input. Check that the CLI accepts a real station with no passages and
returns an empty result, and refuses an unknown station or shelf. Run
with an explicit rendered directory containing library HTML, twins, and
figures of known sizes, and confirm the report does not write anything.

Match `site library [<shelf>] [--rendered <dir>]` and
`site library --station <domain>#<anchor> [--rendered <dir>]`. Put
`--rendered` after the filter when a filter is present. Reject repeated
flags, missing values, and combining shelf and station selection. Use the
existing CLI usage and data error conventions and the shared checked
library. Print deterministic shelf and passage order and each text's
state, verification, extent, rights review date, any `until`, and
passages with station keys. Station mode prints each matching passage
once with its public address, or the locator reference and optional
external address. Require an existing rendered site directory with
`index.html` and a readable `.site-assets.json` when `--rendered` is set.
Sum current page and twin files below `library/`, and sum the deduplicated
current figure files selected by the manifest's `assets/library/` entries.
Exclude historical retained assets. Test a missing directory, an invalid
render marker, and a carried figure absent from the current manifest.
A valid rendering before part 2 gives zero library bytes.
With no rendering argument, show that rendered size was not measured.
This measures an explicit output without doing a render, reading network
state, or guessing whether some previous build is current.

Verify: `cargo test -p site --test library` passes. `target/bin/site library` reports an empty library on the underlying tree; both filtered forms on the fixture have the expected addresses. The directory's bytes are unchanged after the commands. A before-and-after empty-library render comparison produces no differences for part 1.

### Part 2: escapewheel.org, Reader's pages

Wait for part 1 on canonical main. Ship the reader's routes and the browser
fixture together. The library remains invisible on the live site until the
first shelf lands.

**Requirements**

1. Render Library, shelves, and held or locator text pages with Markdown twins, stable passages, and figures.
2. Connect the pages to the rest of the site and index each text by its metadata and passage lines.
3. Compute the glossary line and Rests here from the checked citation inputs.
4. Prove rendering and behavior on a synthetic fixture at 320 and 390 px, including without JavaScript.

#### Task 2.1: Render the library and its reading text

**Covers:** 1, 4

Files: `tools/site/src/render.rs`, new `tools/site/src/render/library.rs`,
`tools/site/src/{markdown,check,assets}.rs` as needed at their existing
integration points, `tools/site/tests/{render,common/mod}.rs`. First assert
the three rendered routes and their twins, including a locator record and
a shared text. Fixture expectations cover first-shelf breadcrumb and
neighbor path, the license and credit, a passage linked to its H2/H3, and
a figure/caption with a hashed output URL in both formats. Assert a verse
paragraph renders as `<p class="lines">`, the twin has a Markdown image and
no template token, and the empty fixture has no library routes. Assert
`check::written_at_top` recognizes the top-level `library` output of a
populated fixture.

Emit through the existing page and twin path. Teach `WRITTEN_FIRST`
about `library`. Register the library's twins before writing any page
that can link to them. Use the first shelf in file order for text
navigation and list all shelves in the edition block. Show locator status
and the passage's external link only where a locator URL exists.
Render checked headings with their validated IDs and checked figures as
`figure` with escaped alt and caption. Format hard-break verse paragraphs
with `markdown::lines()` and the existing lines stylesheet. Use the asset naming pass
under `/assets/library/<text>/` and preserve a working figure link from
the twin. Let the twin retain authored heading syntax and add explicit
generated anchors following the heading pattern in `twin::entry` where
the default Markdown heading has a different ID. Display the collected source
files, checked and fetched dates, source page, edition, license basis and
credit, verification, and omitted extent. Keep the rendering script-free
and outside automatic term linking.

Verify: `cargo test -p site --test render library` passes. Open a generated text link in its HTML and Markdown forms and read back the same passage ID and valid figure destinations. An empty fixture writes no library page, twin, or asset.

#### Task 2.2: Add navigation, page lists, search, and citation read-back

**Covers:** 2, 3

Files: `tools/site/src/{render,check,output}.rs`,
`tools/site/src/render/library.rs`, `tools/site/tests/{render,check}.rs`.
First assert footer order in both empty and populated fixtures, sitemap,
`llms.txt`, Statistics, Colophon, and both domain-to-shelf and shelf-to-
domain links. Stub a distinctive body token and prove it is absent from
the search record. Include a glossary term with two sources sharing one
URL and another term citing only the other work. Assert library links on
HTML and Markdown, glossary bytes and seal before and after, and Rests
here with one match from a direct link and another from an external
source. Include a seed, an entry and a page copy citation. A passage's
`stations` by itself produces no Rests here link.

Use the Learn footer item after Glossary, the ordering and Colophon labels
above, and the domain's actual rendered Apex or pass anchor. For the live
braided Hub, place both shelf links beside the common pass name. Carry the
same links in `twin::part` and add a generated heading anchor where
`source::heading_anchor` and `source::anchor` differ, including a pass with
diacritics. The library appends no content when empty. Emit one search record
per text with title, author, translator, shelves, and references and lines
from its passages. Match library paths explicitly in `emit` to bypass
generic body indexing, preserving public indexability. Use the normal search
payload and tokenizer.
Use the checked citations to add a quiet “In the library” line beneath a
matching glossary term and compute “Rests here” grouped or labeled by the
citing page or term, deduplicated by destination URL and fragment. Keep
the attribution to the actual station, passage, or seed where the
citation input identifies one. Render both HTML and twin from the same
matches. Stage internal Library links through checked routing and the
existing output link check. Use the same display names in the Colophon
HTML and twin.

Verify: `cargo test -p site --test render library`, `cargo test -p site --test check library`, and the targeted footer unit test pass. The built search JSON contains metadata and no fixture body phrase. The fixture's glossary file and seal match its pre-render copies. Every computed link resolves and cites the intended work even at a shared source URL.

#### Task 2.3: Check the pages at a phone's width

**Covers:** 4

Files: new `design/components/84-library.css`,
`design/specimen/specimen.html`, `tools/frames/test-site.mjs`,
`tools/test/chord-site.sh`, new `tools/test/chord/library/` fixture,
and `design/README.md` where the component list is documented.
Add the browser assertions before styling. Extend the existing synthetic
chord tree to copy one made-up Library, shelf, held text, and locator
record from the fixture directory. Reuse that data through an opt-in Rust
fixture helper, leaving `common::chords()` library-free for existing
tests. Keep negative variations local to the test.
Exercise `target/check-chord` even while `target/check-a` has no library.
At 390 px, walk all nested library routes in both generated trees where
present. At 320 px open one of each kind, scroll to a linked section,
confirm the URL fragment and visible heading target, and check for
horizontal overflow. Repeat the fixture traversal with JavaScript
disabled. Include a long source URL or hash and a figure.

Style with existing size and measure tokens in one column, with quiet
division labels, generous passage targets, responsive figures, and a
visible `:target` state. Keep edition provenance readable without folding.
Show one text page in the component specimen using text and an existing
specimen asset if a figure is needed. The empty-library preview must
resolve every image without a library asset. The shared stylesheet may
gain bytes before the first shelf is present. If so, explain this expected
asset difference in the empty-library comparison.

Verify: `bin/check` produces both chord renderings, compares them byte for byte, and runs the browser tests. The Library pages open at 320 and 390 px without horizontal scrolling and the linked heading receives the target treatment. The main rendering's existing lists, links, search, feed, and output remain identical except for intended design-system output and references.

### Part 3: escapewheel.org, First shelves

Wait for parts 1 and 2 on canonical main. Make one patch per shelf and
record each patch's read-back on its task. The first landed shelf also
adds the paragraph in `site/copy/colophon.md` stating that each library
text and figure has the public-domain or open-license standing named on
its page, and that the site's license applies to its own words and records.

For every shelf task, write an edition-and-passage checklist before
editing the tree. Open the printing, its rights evidence, and any separate
images or transcription. Record whether the edition is in the public
domain in the United States and under life plus 70, or has an allowed open
license, with evidence for the underlying work, translator, and any
separate material. Record a supported open license under its own terms.
Check license and textual evidence independently before the first
public commit. A source may be kept by locator within the design's scope
where rights are uncertain or its text cannot be prepared as required.
Record the reason on the task if an intended reading extent or repoint
is unavailable. Record every raw input that actually supports the kept
edition with its original URL, fetch date, byte length, hash, and role.
Treat staged files and old findings as starting material. Use the source
printing or licensed keyed transcription. Read OCR extents against page
images, and use the explicit unverified transcription status only for
qualifying cases. Show the reviewer the printed edition and the exact
proposed diff before anything becomes public.

**Requirements**

1. Import the Apex's approved sources, with a matching Banishing link and Spare locators.
2. Import the alchemy shelf with the passages the live alchemy stations and their glossary take.
3. Import the vāyu shelf with the matching station citations and reconcile the station-5 worksheet.
4. Verify each edition's rights, reading extent, citations, and phone rendering before committing its import.

#### Task 3.1: Import the Apex shelf

**Covers:** 1, 4

Files: `library/shelves.toml`, `library/texts/{liber-o,timaeus-jowett,book-of-pleasure,anathema-of-zos,daodejing-legge,taijitu-shuo-bruce}/`,
`site/wheel/0-hub.toml`, and `site/copy/colophon.md` if this shelf lands
first. First use the task's edition-and-passage checklist to check the
expected import and links, including the missing shelf and link on the
pre-import tree. Check the Thelemagick transcriptions only for locator
purposes and confirm which *Liber O* link is the first-printing scan.
Confirm the staged `tools/taiji.py` and staged source records are present
or use the recorded upstream printings directly.

Hold *Liber O* whole from the 1909 printing, including the work's plates
and its reference to *Liber 777*. Verify the rights of the plates and
exclude the scanning project's final page. Give Banishing's *Liber O*
link the shelf's `#iv-4`. Keep the glossary's later e-text and the shared
Equinox URL out of this edition's aliases unless the importer can
establish an edition-specific match for a particular recorded source.
The first-printing scan can serve as a URL alias for other citations to
that printing. Keep both of Spare's works as locator records while the
edition and scan conditions in the design remain unmet. Give the
conditional `until` date only where supported, and retain the Banishing
and Strength links to the outside copy.

Read Jowett's *Timaeus* 48e–53c, Legge's *Daodejing* chapter 42 with its
edition note, and the Bruce *Taijitu shuo* pp. 128–131 with the Diagram
and Zhu Xi's notes. Keep the work and relevant notes from those printings
and omit marks and material added by the scanning institution. Every
figure follows the edition's rights finding. Document any necessary
division boundary in the record's extent and omissions.

Verify: `target/bin/site library apex` shows the held editions and Spare's locator records, and `target/bin/site library --station 'hub#banishing'` shows the checked IV.4 address. Banishing's first-printing link resolves to that passage, and the Spare links stay external. An independent reader signs off on the precise edition, rights, crops, and reading extents, and reads all three page types at 320 and 390 px before the patch is committed.

#### Task 3.2: Import the alchemy shelf

**Covers:** 2, 4

Files: `library/shelves.toml`, `library/texts/{ruland-lexicon-waite,ripley-compound-of-alchymy,paracelsus-nature-of-things,smaragdine-table}/`,
`site/wheel/0-hub.toml`, and `site/copy/colophon.md` if this shelf lands
first. First write the edition-and-passage checklist from Calcination,
Dissolution, and Separation and the glossary sources they use. Resolve
the cited texts and their dates and compare the target passages with
the actual edition. Check the Text Creation Partnership license for each
relevant file, including the notice distributed with it, and verify
the original's standing. The scratch manifest's license finding is a lead.

Cover Ruland's *Lexicon* as translated by Waite with the entries for
Calcinatio, Balneum Maris or Mariae, Segregatio, Separatio Elementorum,
and the other headwords the linked glossary source cites. Verify that
the station links use the same edition and translation as the staged
copy. Make a fresh search for the 1893 scan. If no scan can be found
and the license finding supports publication, render the extent as an
unverified transcription and say it is a private transcription whose
printing could not be checked. Distinguish Waite's separately authored
supplement where a cited entry needs it. Repoint each qualifying station
link by its own headword, retaining the Separation link text and
marking the second headword separately in the reading body and passage
record. If the edition or passage fails verification, keep the affected
station link as it stands.

Check Ripley's Second Gate and any other gate the live pass uses,
Paracelsus's Solution in Book VII and the neighboring sequence needed
for it, and the short *Smaragdine Table* of 1597 against the scope rule.
The latter is an alchemical text, admitted by the shelf's editorial
routine only if the edition qualifies. Its title does not make it the
cross-tradition relationship table that the operator's gate covers.
Use a licensed keyed transcription where verified. Read the actual
Hub schema on the build head for the pass value and consider its
station accounts then. Record excerpts by whole native division.

Verify: `target/bin/site library alchemy` and the station filters for `hub#calcination`, `hub#dissolution`, and `hub#separation` show the selected passages. Each moved link resolves to the same edition and words the account names, and the glossary bytes are unchanged. The review states the rights and verification status of each kept extent and checks their pages at 320 and 390 px.

#### Task 3.3: Import the vāyu shelf

**Covers:** 3, 4

Files: `library/shelves.toml`, `library/texts/{siva-samhita-vasu,prasna-upanisad-muller,chandogya-upanisad-muller,brhadaranyaka-upanisad-muller,vedantasara-jacob}/`
as supported by the scope and rights checks, a Sandeepany *Praśna*
locator record if central under the same rule, `site/wheel/0-hub.toml`,
and `site/copy/colophon.md` if this shelf lands first.

First write the checklist for all five stations and their connected
glossary sources. Reconcile all nine worksheet sections for Apāna with
their exact printing, reference, and reason to carry them. They are
Vasu's *Śiva Saṃhitā* 3.1–7, 4.21–22, and 4.41–43, Müller's
*Praśna* 3.4–6 and 3.8, *Bṛhadāraṇyaka* 3.9.26, and *Chāndogya*
1.3.3, 3.13.3, and 5.21. Record on the task for each whether it is held,
cited by locator, or beyond the scope of what the stations or linked
glossary terms rest on. Correct the missing *Bṛhadāraṇyaka* passage in
the import trail by recording the distinct work within the Müller
volume, not by rolling it into *Praśna*. If it only served the worksheet,
record that scope decision. Never copy the worksheet into the site.

Start the held extent with Vasu's chapter 3 divisions that locate the
five winds, Müller's *Praśna* passages cited by the accounts,
*Chāndogya* 1.3.3–5 through the linked glossary, and Jacob's
*Vedāntasāra* pp. 59–60 where the glossary draws on it. Use one
record per work in a volume. Use the image-corrected printing
including diacritics. Recheck the live accounts and linked glossary
sources for additional extents. In particular evaluate the *Carakasaṃhitā*
share-alike edition cited by Grahaṇī if a linked term or a station brings
it into the shelf's scope. The previous staging exclusion of share-alike
does not determine the new import.

Repoint the Vasu links in Prāṇa, Apāna, Samāna, Udāna, and Vyāna
where the shelf holds the cited 1914 translation and passage. The
import can choose the start of the named range as the target and
record the end in `to`. Repoint Udāna's *Praśna* 3.7 to Müller's
checked verse. Compare the edition explicitly cited by the other
two *Praśna* links and retain Apāna's and Samāna's Sandeepany links.
Use the live Hub schema as in task 3.2, with separate shelf identities
even while the live pass name is shared.

Verify: `target/bin/site library vayus` and each of the five Hub station filters resolve the held passages or clearly identify a locator. The patch read-back states the disposition of all nine worksheet sections. Check the two outside Sandeepany links and each moved same-edition link. A second reader verifies rights and reads the corrected extents, and the importer reads their pages at 320 and 390 px.

### Part 4: escapewheel.org, Craft

Wait for part 1. A shelf arriving later enriches the work as soon as the
circle's normal checkout reaches it. The Mayor merges the patch outside
the crafting circle's hours.

**Requirements**

1. Read the relevant source shelf during formulation and find eligible sources on the shelves during the glossary pass.
2. Preserve a productive path for a partial or absent shelf while keeping the craft's source and lineage tests.
3. Keep the workflow map and the two skills in agreement.

#### Task 4.1: Read the shelves in the two existing steps

**Covers:** 1, 2, 3

Files: `craft/skills/archetypal-correspondences/SKILL.md`,
`craft/glossary/glossary-pass/SKILL.md`, `craft/docs/workflows.md`,
`craft/README.md`.
First read the two existing steps in order, and write three read-back
cases: the checkout has a matching held passage, has only a locator or
partial extent, and has no shelf. Run `python3 craft/bin/check` as the
baseline. Confirm `craft/skills/circle-opening/SKILL.md` already brings
the circle's `.agents/escapewheel.org/` checkout to main.

In formulation step 1, find the appropriate shelf in
`.agents/escapewheel.org/library/shelves.toml` and read checked passages
from that checkout's `library/texts/` before recalling the lineage's
scheme. The circle can read those files with no built `site` binary.
Mark absent material as a gap. Glossary pass step 4 works in the site's
own checkout. Look through `target/bin/site library` or `library/`
before the existing search and carry the edition and passage into the
existing source check. Keep the accessible-source, lineage, second
reading, and sealing rules. Use the current HTTPS source and definition
link behavior at sealing. A locator directs the search for a source the
reader can open. In both skills state that formulation and casting
continue while the shelf is being prepared. Update the formulation row
in `craft/docs/workflows.md` and the glossary pass description in
`craft/README.md`. Refer to `docs/library.md` from craft files as an
inline code path so the relative-link check stays inside the craft.

Verify: `python3 craft/bin/check` passes. A second reader walks the three cases through both skills and checks that the held case reads the named edition, the partial case records the gap and proceeds, and the empty case follows the normal act. The workflow map and the craft README each describe their relevant read. The merge record is outside the circle's hours.

## Outside review

Gemini 4 Neon High reviewed the draft read-only on 2026-12-22. The run's
transcript identifies `gemini-4-neon-high` in all 33 records that name a
model. It returned nine findings and asked for revision. The plan
takes all nine with these changes.

1. The shelf convoy tracks separate patches. Shared files are reconciled
   against canonical main and the first actual merge owns the Colophon copy.
2. Part 1 checks all three library routes and collects citations by the
   reader-facing route of each source, including the domain tellings and
   Philosophy essays.
3. The craft and glossary pass now name their respective checkouts and
   readers, with the related pointers in the workflow map and craft README.
4. The text renderer and its tests use the existing hard-break verse rule.
5. The record rules distinguish held and locator rights and source fields,
   exclude the Apex from pass joins, and specify the edition year.
6. The twin rules use the existing explicit heading pattern and preserve
   public indexing while excluding automatic body indexing.
7. The CLI measures an explicit valid render using its current asset
   manifest and fixes the allowed argument order.
8. The specimen works before there is data. Library fixtures are opt-in
   for Rust tests and exercise the populated top-level route.
9. The plan checks the existing Git attributes by read-back, tests the
   voice boundary, and fixes the Colophon row order.
