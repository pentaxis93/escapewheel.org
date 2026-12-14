# Station pages implementation plan

**Goal** Give stations, Quarters, workings, and Philosophy pages a
shared way to supply cards, and publish the station and concept
destinations in both editions.

**Architecture** The Rust renderer resolves each card from the same
source records that give the destination its page. Static links and
redirects preserve the old paths. A browser following a moved fragment
can continue directly to its concept from the visible link at that anchor.

- [x] Extend the Philosophy manuscript parser and its tests for
  stable page IDs, a plain line, child pages, and malformed records.
  Keep the index anchors and test ordered pages, fragment destinations,
  and the three legacy redirects in both editions.
- [x] Write the six standalone concepts in `site/copy/philosophy.md`,
  with the opening at its existing address. Retain the argument's order,
  its public citations, and its distinction between analogy and evidence.
- [x] Read the destination data in `tools/site/src/render.rs` from the
  parsed site sources. In `tools/site/src/source.rs`, read the working
  line from `entry.toml`, the station account and caption from its Wheel
  record, and the Quarter line alongside its theme.
- [x] Render the station destinations and wire the domain's station links
  in both editions. Use station sequence numbers in paths and retain
  domain anchors. Add checks for metadata and for the links between each
  station, its domain, and its published entry pages.
- [x] Write the station accounts and four Quarter tellings using the
  approved public sources. Check the prose against the source passages
  and the voice reference and review the rendered pages.
- [x] Update `docs/site.md`, the bookmark design, and ADR 0019.

## Verification

Run `bin/check` on the tree that will merge. Check the station and
Philosophy routes, older redirects, card data, and the Markdown twins.
