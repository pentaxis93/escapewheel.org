# Site support for The First Turn

Date — 2026-12-17

Slug: `sales-page-builder`

## Intent

Make `/first-turn/` an optional page in the site renderer. A visitor exploring the site reaches it from Approaches, Colophon, Search, the sitemap, Statistics, `llms.txt`, or the footer’s Site group. Keep the welcome and header free of an offer link. The operator chose these routes on December 17, 2026, so a newcomer exploring the site can find the page.

Use the site’s ordinary expository voice and text-only Markdown. The copy chooses where the purchase link appears and the words it uses. The renderer resolves a symbolic destination using `[first_turn].checkout` in `site/site.toml`. The HTML link uses `rel="noreferrer"`, and the Markdown twin carries the same destination. The operator left the page’s composition open on December 17, 2026, so the site’s architecture can govern presentation while the copy determines what serves the page. A new rendered element follows the site’s ordinary change process.

## Non-goals

Offer copy and checkout activation are separate from this renderer change. The home page’s copy, the top navigation, the kit contents, and the Guided Practice invitation are outside its scope.

## Renderer and checks

When the page is enabled, emit its HTML in `site/templates/page.html` and its Markdown twin. Reuse the home share card. Give the page its own metadata and publish it in the site indexes. Derive search, Statistics and glossary records from ordinary emission. With the page disabled, reserve its path and retain the current Approaches invitation. [docs/site.md](../../site.md#the-first-turns-page) gives activation, pause and withdrawal.

Validate configured checkout destinations with `public_link` and check rendered destinations across the site. Each offer’s checkout is confined to its own HTML and Markdown twin. The site fetches no third-party resources when the page loads. Test the disabled, paused and open states with synthetic inputs.

A page quoting E.J. Gold can merge once the separate lineage decision is on `main`.
