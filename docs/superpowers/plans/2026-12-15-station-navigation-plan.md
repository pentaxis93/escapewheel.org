# Station navigation implementation

The [station navigation design](../specs/2026-12-15-station-navigation-design.md)
gives the routes and their purpose.

1. Render canonical `main` to check the station pages, index address,
   and working links. Check the same routes on the live site.
2. Extend the station-account render test to follow the index,
   neighbors, working links, and Markdown twins. Include sequence ends,
   a domain boundary, and a station with a ledger place alone.
3. Use the existing station page destinations in `tools/site/src/render.rs`
   for the directory and neighboring links. Register the index with the
   usual page and twin output and update the routes from workings.
4. Update ADR 0027 and the site reference. Run `bin/check`, submit the
   whole patch for cross-family review, and ship. Check the navigable
   sequence and working links on both published hosts.
