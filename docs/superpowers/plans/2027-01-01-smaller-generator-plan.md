# The site's generator, written again and smaller: plan

Date: 2027-01-01

Slug: `smaller-generator`

**Spec:** `docs/superpowers/specs/2027-01-01-smaller-generator-design.md`

## Intent

Nine merges carry `tools/site` from what it is to what the design describes.
`main` can be published at each of them, and entries and corrections go on
landing between them. One author does the work in order, except that the first
waits for the circle now open to close.

## Every merge

1. Render the three trees with the program of the current `main` and keep them.
   Where `main`'s sources have moved since, render them again with both programs.
2. Write the part again with its present tests standing. Run
   `cargo test -p site --no-fail-fast`, and compare the three trees file by file.
   Only the font merge may differ, and only in its fonts.
3. Gather the part's tests: each refusal is a row in the table, and the patch
   lists the refusals before and after.
4. Bring `docs/site.md` and the records in `docs/adr/` true.
5. A model of another family names what could still go, and the same kind of
   reader reviews the patch after that is taken out.
6. Run `bin/check` whole, then merge.

## The merges

- **1, the voice's check out and the quotation rule in.** Tasks: the rule in
  `check`, with a row for each thing it accepts, refuses, and passes over; the
  sources the site's present text lacks, added where the rule finds one missing;
  ADR 0025 amended. Waits for the circle to close.
- **2, the cards by the commit.** Tasks: the drawer takes the sources' root; the
  publish links the installed packages into the export; a test gives the folder
  and the commit different drivers; the cards of both programs compared.
- **3, an address once given holds.** Tasks: the comparison, over two trees; its
  refusal in `publish`; `[[withdrawn]]` in `site/redirects.toml`; the notice in
  `bin/check`; a run over the last 60 publications, whose findings must be the 6
  the design counts or be explained.
- **4, each font cut once.** Tasks: the cut to one range of letters, with the
  letters the face's own files write; the end of the shaping and of its
  dependency; the pixel comparison of `tools/frames/test-site.mjs` kept. It
  lands with 2 and 3.
- **5, the entry's page.** Tasks: `Piece` and `Page`; the entry's page, twin,
  feed item, and search made from them; the design's table corrected by what
  this measures.
- **6, the other pages,** a patch for each group that stands alone: the Wheel,
  the glossary and library, the rest.
- **7, the lists:** search, the sitemap, the statistics page, the glossary's
  locators, and the links to twins, read off the pages.
- **8, the sources,** each read once, each rule beside its type, where merge 5
  shows a boundary should move.
- **9, the output's checks and the preview,** with one reader of tags and one
  walk of files.

## Non-goals

Those of the design.
