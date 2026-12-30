# Research for colleagues implementation plan

Date: 2026-12-30

Slug: `research-for-colleagues`

Status: approved by the Mayor on 2026-12-30 at
`0a8cd6ea97a74733ebc2967b85a63fcca7db9210`.

**Spec:** `docs/superpowers/specs/2026-12-30-research-for-colleagues-design.md`

Research gives a colleague a way to follow new work, inspect the evidence a
piece cites, and see what changed after they cited it. Writers still bring a
piece's words and any files it uses, and the publication routine carries them
from approval to the site. The [approved design](../specs/2026-12-30-research-for-colleagues-design.md)
holds the reader's needs and the publication decisions.

### Part 1: escapewheel.org, Research pages, evidence, and feed

**Waits on:** nothing

Extend the existing Research loader, renderer, and checks in one chain. The
Markdown parser already reads the required forms, the Library already accounts
for files and checks PNG bytes, and publication already keeps content-addressed
assets with the pages that name them. Research needs its own Atom writer and
discovery links, and a working-tree check that accounts for every file under
`site/studies/`. Use the shared mechanisms for the rest. The part is done at
merge, with a render and a phone-width browser run on the made-up pieces.

The first Research piece can be published independently if it fits the old
format. The Research section's build owns the normal first publication and
the two copy links. If publication comes first and the copy or a correction
still needs carrying, use the contingency in Task 1.4.

**Requirements**

1. A piece can carry an append-only list of dated corrections, rendered in
   order in HTML and its Markdown twin. Sitemap freshness follows the last
   correction. Research Markdown has tables, figures, and footnotes. Its
   opening and search omit note marks, and voice checks each cell, note, and
   correction as prose.
2. A piece can cite its own reviewed CSV, JSON, TXT, and PNG files. The check
   accounts for the working tree before a commit, and the page and its twin
   point to hashed copies whose bytes match the source files.
3. Research has an Atom feed when any piece exists. Corrections advance an
   item's updated time without changing its identity or position. The section
   exposes the feed to readers, feed clients, and agents. The existing feed is
   byte-identical across the change.
4. The site reference, ADR 0050, and the README carry the new routine and the
   recorded decisions. The machinery works on repository fixtures without
   requiring a live piece, and the no-piece site has the same visible output.

#### Task 1.1: Read Research prose and keep the correction record

**Covers:** 1

A colleague who has cited a Research piece needs to see each change and find
the exact places behind a claim. Work in `tools/site/src/study.rs`,
`markdown.rs`, `check.rs`, `voice.rs`, and `render.rs` in that directory. Use
`tools/site/tests/studies.rs` and the made-up texts in `tools/test/chord/studies/`.
The existing fixture has a corrected piece (`lamp-oil.toml`), a piece that
cites a Library passage (`lamp-list.toml`), and a piece with no pass. Production
sources are the operator's approved words.

- Replace the Research-only `corrected` key with optional `corrections`, a list
  of `{ day, changed }` records kept in the order written. Preserve the strict
  TOML schema and the existing publication date check. Accept equal dates and
  reject times, days before publication or the preceding correction, and blank
  or non-paragraph `changed` values. Treat `changed` as one paragraph of inline
  Markdown. Let the existing day helpers do date work where they fit. Entry
  dates and their correction key have their own callers.
- Give the checked Research text one event reading for the opening, body, and
  destinations that Task 1.2 will use. Extend the existing allowed-Markdown
  path for Research with pulldown-cmark's `ENABLE_TABLES` and `ENABLE_FOOTNOTES`.
  Preserve the paragraph opener, heading level floor, safe destinations, and
  authored heading IDs. Image permission arrives with its checks in Task 1.2.
  Keep table and footnote delimiters literal in the existing Library and site
  copy modes. Plain opening text retains link labels, omits footnote reference
  events, and is shared by the list, metadata, `llms.txt`, and the feed in Task
  1.3. Keep the existing Markdown source for the twin so its tables and notes
  travel with the prose.
- Render one correction paragraph per record immediately below the line of
  facts. Assemble its date and inline contents inside one paragraph, with the
  dated label `Corrected YYYY-MM-DD:` and the existing HTML `time` helper. The
  twin gives the same date and inline Markdown. Refuse images and unescaped
  footnote reference syntax in `changed`, including references that only find
  their definitions once the correction is in the twin. Ordinary inline links
  follow the body's link rules.
  Use the last correction day for the sitemap and the publication day when the
  list is empty. Expose one last-change day from the validated record so the
  feed can reuse it without introducing a second correction policy.
- In the existing voice check, take Research prose from the same event rules
  as the renderer. Give its passages their own Markdown mode alongside the
  current plain and Markdown readers in `check::Text` and keep those readers'
  behavior. Read each table cell and note in its own block, retaining
  ordinary quote and code exclusions, and read each correction separately.
  Keep note body words and cell words in the search extraction. Omit only the
  inline note-reference marks and generated note labels without inserting a
  space next to punctuation. Keep the note IDs and browser navigation in the
  visible HTML and retain ordinary superscripts in search.

Verify: `cargo test -p site --lib --test check --test insights --test studies --test library`
passes. Extend the fixture so two same-day corrections appear as ordered
paragraphs on both outputs, the last day reaches the sitemap, and earlier,
reversed, timed, blank, and multi-block corrections fail. Use two footnotes in
`lamp-list.toml`, one in its first paragraph. Exercise table parsing and search
in a temporary test fixture until Task 1.2 adds the wide table and its scrolling
box together to the shared browser fixture. Check the first paragraph in the
list, page metadata, and `llms.txt`, and the search record for words unique to a later cell
and a note with no generated labels. Check that the voice can flag a word in a
cell after an unclosed quotation in the preceding cell and in a note and
correction. Put literal pipe and caret syntax in a made-up Library text and
compare its reading. Preserve title and pass-link coverage by asserting link
destinations without fixing the site's public names or list description. Commit
this slice before the next task.

#### Task 1.2: Account for and serve the evidence a piece names

**Covers:** 2, 1

A colleague must be able to follow a claim to the exact file its page used. An
unexpected file in the writer's tree could become public forever when they
commit. In `tools/site/src/study.rs`, use the checked Research Markdown from
Task 1.1. The source layout is `site/studies/<name>.toml` and an optional sibling
`site/studies/<name>/`. The author addresses its files as
`/assets/research/<name>/<file>`. A Markdown link offers `.csv`, `.json`, or
`.txt` as UTF-8 bytes, and a Markdown image displays a `.png` with a description.
Use lowercase ASCII letters, digits, and hyphens for the stem. Author files
belong to the same approval as the piece's words. Fixture files are made up.

- Share the inventory walk and whole-PNG validator from `tools/site/src/library.rs`.
  The Research inventory sees directories as well as leaves, including dotfiles
  and untracked entries. Use symlink metadata for the root and every entry and
  classify it before reading, including when `check::texts` loads records for the
  voice check. Accept a genuinely absent root. Account for each regular
  root-level TOML, its optional sibling folder, and the regular files
  immediately inside that folder named by its body's links or pictures.
  Refuse and name leftover paths, empty orphan or nested folders, and symlinks,
  including a dangling or inward-pointing link. Keep the Library's own acceptance
  and diagnostics where the walk is shared.
- A piece's `check::face_name` grammar also fits its file stems. Require exact
  local destinations with no query or fragment. A link names an offered text
  file and an image names a PNG with visible alt words. A correction can link
  to the piece's offered text files through the same checks, with the body
  establishing which files the piece offers. Reuse repeated mentions of a file.
  The source check refuses a missing or foreign file, a wrong kind of
  reference, or a filename outside the grammar. Validate offered files as UTF-8
  and pass their original bytes into rendering. Use the existing PNG decoder
  checks for extra chunks and trailing bytes.
- In `tools/site/src/render.rs`, emit only accounted files under `assets/research/`
  before versioning. The content-address pass in `tools/site/src/assets.rs`
  should treat those files as opaque in both rewriting and reference checking.
  It still hashes them, rewrites links to them in HTML and Markdown, checks
  their hashes, and includes them in `.site-assets.json` so the existing
  one-day publish carry in `tools/site/src/publish.rs` applies. Files such as
  `notes.txt` can hold literal `/assets/` addresses as data. Keep the existing
  rewriting for site-owned assets outside this directory. Serve `.csv` as
  `text/csv; charset=utf-8` in `tools/site/src/preview.rs` and
  `tools/frames/serve.mjs`, and serve `.txt` as `text/plain; charset=utf-8` in
  the latter. The first offered CSV's publisher checks the live response type.
- Give the Research body its own styling scope in the existing component sheet
  where Research is styled. A wide semantic table has a focusable local scroll
  container with a visible keyboard focus style and an opaque sticky first
  column at phone width. Use the renderer's table event boundaries for the
  wrapper. Keep the row label readable in both themes and section-wide
  horizontal overflow at zero. A
  picture fits its text column with its aspect ratio intact. Use the rendered
  footnote anchors and browser Back. Keep the Research body in search, so the
  Library's `.reading` class, which search excludes, cannot wrap it.

Verify: `cargo test -p site --lib --test studies --test library --test publish`
passes. Add an offered CSV, TXT containing a literal `/assets/` address, and a
small valid PNG under `tools/test/chord/studies/lamp-list/`. This fixture already
reaches both the Rust tests and browser render through recursive copies. Follow
rendered HTML and twin links, compare the emitted bytes and hash, and check the
asset manifest. Confirm that replacing the TXT carries its earlier address and
unmodified bytes for the normal publish retention period using the existing
publish fixture. Show source-check failures in uncommitted trees for misplaced
and hidden files, nested and orphan paths, symlinks, missing or foreign assets,
unsupported destinations and reference kinds, malformed UTF-8, remote or
undescribed pictures, and malformed PNGs, including extra chunks and trailing
bytes. Check that removing an unaccounted path restores a passing check. Check
the served MIME types in preview and the browser fixture server.

In `tools/frames/test-site.mjs`, extend the existing 390 px Research journey with
the shared fixture's ten-question table plus row label. Use a touch-enabled
mobile context and both themes. Reach the last answer by touch and keyboard
with the row label still visible and no page-width overflow. Check that the
picture loads. Start with a visible claim and a note below the viewport, follow
its reference, then use Back to bring the claim into view again. Run `bin/check`
through that browser journey and commit the slice.

#### Task 1.3: Give Research its own Atom feed and discovery links

**Covers:** 3

A colleague can follow Research from its index or from a piece they were sent.
In `tools/site/src/render.rs`, `site/templates/page.html`, and the Research
module, emit `/research/feed.xml` only with pieces. Keep the existing Atom writer
for `/feed.xml`, which promises new watch faces and songs and feeds the song
workflow. Reuse existing XML escaping and date/instant formatting where useful.

- Use `Research · escapewheel.org` as the title, the existing list description
  as subtitle, the absolute list URL as feed ID and alternate link, the
  absolute feed URL as self link, and the existing `escapewheel.org` author.
  Write one item per piece in stable publication order, newest first. Use the
  absolute piece URL as ID and alternate link, and its absolute `index.md` as
  the second alternate with `type="text/markdown"`. Use the title and plain
  opening paragraph, without the inline note mark, as text fields. Match XML
  escaping to the existing writer.
- Set `<published>` to midnight UTC. Before a correction, `<updated>` equals
  that time. With corrections use the last day plus the full number of
  corrections so far, in seconds since midnight. Keep its timestamp valid and
  increasing for equal-day edits. The feed's `<updated>` is the maximum of
  item instants, including an older piece just corrected. Sort solely by the
  established publication order. Use the shared Research last-change day from
  Task 1.1 for date selection.
- Add “Follow new research by [its own feed](/research/feed.xml).” under the
  description of `/research/` and its twin. Add a Research Atom alternate to
  the index and each piece's head immediately before the site Atom alternate.
  Give that alternate the Research feed title and Atom media type. Keep the
  shared footer link on `/feed.xml`. Add a Research feed item with its absolute
  URL to the Research group of `llms.txt`. A render with no pieces has no Research
  feed file or reference.
  The feed nests under the existing `research/` route and adds no top-level
  name or Statistics row.

Verify: `cargo test -p site --test studies --test render --test publish` passes.
Parse the fixture's Atom as XML with the existing `roxmltree` dependency. Check
namespace, feed identity and links, item order, absolute links and stable IDs,
summary text, and UTC values using the same fixture with zero, one, and two
same-day corrections. Assert that an older correction controls feed freshness
without changing order. Read the HTML alternate ordering, footer destination,
list and twin links, and `llms.txt` entry. Compare `/feed.xml` bytes from the
same fixture with and without pieces and inspect the change against the base
feed. Extend the existing empty Research case to check no file or discovery
link. The publisher of the first real piece checks discovery with an actual feed
reader. Commit the verified slice.

#### Task 1.4: Record the publication routine and verify the whole change

**Covers:** 4

Update Research and its related Feed and voice references in `docs/site.md`,
the `site/studies/` row and ADR index in `README.md`, and amend
`docs/adr/0050-the-wheel-s-own-research-is-published-as-studies-beside-the-library.md`
with the dated amendment in the approved design's [records section](../specs/2026-12-30-research-for-colleagues-design.md#the-records).
Keep the initial record, add the amendment date to its status and README index,
and say which decisions the amendment replaces. A writer should be able to use
the site reference without a plan or spec.

- Give the Research section the new keys and kinds of Markdown and evidence,
  including how to cite a file where its claim stands, what its rows and
  columns mean, and what cannot be verified. Document the independent feed and
  how each correction is recorded. Keep the longstanding commissioning,
  edition, passage, quotation, and privacy rules for a piece. Explain that an
  open test states what to do and what counts for and against, and that results
  go to the colophon's existing contact address. The site receives no results.
  A stranger's words or results require an operator decision to publish. The
  lattice program is withheld until the factory's Rust version exists.
- Record the publication order. The writer previews the evidence and note
  navigation at phone width in both themes. A second reader reads all proposed
  bytes before a commit, checking what each file shows or contains, what is
  private or licensed, and where each citation lands. The operator approves the
  piece with its files and corrections. The liaison compares the final bytes
  with the approved version. Run `target/bin/site check` on the working tree
  after its last change and before committing. Repeat the check after any
  further change. The piece's commit holds its text and evidence alone. The
  publisher inspects the live page and downloads, their bytes and served types,
  and the first publication also verifies feed discovery and the two links.
  State what counts as a correction, including a changed edition or passage
  and replaced or removed evidence, and carry the same routine for corrections.
- The first piece's publication normally carries the approved method and
  colophon copy in its own commit. Check the canonical source and its first
  publication before this part ships. If a piece has already gone live and the
  links are missing, carry the two approved sentences in a separate copy
  commit here. At the end of “What is exact and what is chosen” in
  `site/copy/method.md`, add “The Wheel's own [research](/research/) is published
  with what it rests on and what could not be verified.” In
  `site/copy/colophon.md`, the revised license sentence reads “The faces,
  the entries, the [research](/research/) with its files, and the craft are
  anyone's to use, share, and adapt under [Creative Commons Attribution 4.0
  International](https://creativecommons.org/licenses/by/4.0/).” When the copy
  ships, keep empty Research fixtures valid by stripping those links in
  `tools/site/tests/common/mod.rs` and adapting `tools/test/chord-site.sh` only
  where its fixture needs it. Render the unstripped copy with made-up pieces to
  verify both HTML links and their twins. If the first piece is already live,
  whoever publishes this part checks live feed discovery and both copy links.
  If the published piece has the old correction key, the liaison gets its
  replacement wording approved
  before carrying the correction in a piece-only commit. Bring any authority
  or timing collision to the Mayor before the merge.
- The operator still owns the public word for one piece. Until the answer
  arrives, use the existing `study::AT_PASS` and `study::DESCRIPTION`. If the
  answer arrives before this part ships, it changes only those two source
  lines. The feed subtitle follows the existing list description by reference.
  If the answer arrives later, carry it in a small separate change.

Verify: run `bin/check` at the repository root and keep the results, including
the 390 px journey. Compare a render against the base with no Research pieces
and verify the reader sees the same pages and feed. Account for the new style
hash in the candidate's stylesheet and the links to it during the comparison.
`tools/site/tests/publish.rs`
continues to check the published top-level names. Check the ADR index and read
the working-tree routine against the new fixture and CLI. Confirm that the
part's commits contain only the planned machinery, docs, and fictional fixtures,
plus any separately approved first-piece contingency. Commit the documentation
and give the part its test and preview evidence for review.

## First publication in `research-section`

The Mayor's 2026-12-30 charge on the `research-section` build gives its first
publisher the method and colophon sentences. With the operator's approved piece,
that publisher carries the sentences in a separate copy commit, keeps
empty-Research fixtures valid, and verifies the links against the unstripped copy
with pieces, as described in Task 1.4. The links go up with the first piece
because they need a live destination. The publisher opens both links on the
live site. When the feed is live too, the publisher of that change checks that
a feed reader given `/research/` lists the piece, and compares `/feed.xml` with
its earlier bytes. Task 1.4 covers any copy still owed if the piece comes first.

## Library

The library question for this part was whether independently followed work
should share a feed, and which of the page and evidence techniques needed a
separate design decision. The [design's Library section](../specs/2026-12-30-research-for-colleagues-design.md#library)
and its record cover the feed decision and the searches for the other design
questions. The remaining choices here concern the checked-in Markdown parser,
Library inventory, asset pass, and fixtures. Their source and observable
interfaces establish what can be reused. No additional passage informs those
choices. The design record lists no catalogue corrections.
