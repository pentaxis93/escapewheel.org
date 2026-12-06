# Rearrange an entry's columns

Date: 2026-12-06

The operator's decision and reason are in the
[design](../specs/2026-12-06-entry-columns-design.md).

1. Group the title and art as an opening and the facts and date as an end
   in `tools/site/src/render.rs`. Keep the source in the narrow-screen
   reading order, and keep the path last. Move the lyrics and statement
   under the song, and hide only the lyrics' heading. Preserve the existing
   rendering of every block, including its glossary links.
2. In `design/components/40-entry.css`, place the opening and end on the
   left and the standfirst and sections on the right, letting the first
   grid row take only the opening's height. Put the path at the right
   after both columns. Stack the blocks below 1025 px and remove sticky
   positioning. In `42-song.css`, hide the lyrics' heading and restore
   ordinary scrolling to the song's target.
3. Update source-order assertions in `tools/site/tests/render.rs`, keeping
   the twin, feed, search, optional-song, and content checks. Update
   `tools/frames/test-site.mjs` for the wide and narrow orders, the note's
   new place, the hidden lyrics heading, and ordinary fragment scrolling.
4. Amend ADR 0018 with this dated decision and its reason, keeping the
   earlier decision as history, and update the README's index status.
5. Run `bin/check` on the build host, and render the wide and narrow pages
   at 1440 and 390 px to check them against the orders in the design.
