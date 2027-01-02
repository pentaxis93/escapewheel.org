# 21. A page names its assets by their bytes, and publishing keeps earlier sets

Date: 2026-12-06

## Status

Accepted, amended 2026-12-30 and 2027-01-01.

## Context

After a layout change, an entry's new HTML arrived with the old stylesheet,
which broke the page. WeForge Pages, behind Caddy, serves every file,
including HTML, with `cache-control: max-age=60,
stale-while-revalidate=3600`. The repository configures no headers. Its
stylesheets, scripts, and fonts had fixed addresses, so a returning visitor
could receive a mixture of two renderings for an hour. Query strings do
not distinguish the host's files.

Cards already take content addresses, but their former addresses are no
longer served. Applying that rule alone to assets would leave cached HTML
with links to files removed by a later publish.

## Decision

The operator requested on 2026-12-06 that a page and the assets it was
built with always arrive together, with no other visible change. Every
rendered asset under `/assets/` takes a filename containing the first 12
lowercase hex digits of its own SHA-256. Dependencies are rewritten before
their users are hashed. Pages, preloads, stylesheet URLs, script imports,
and the other emitted text files name those addresses. The local proof
driver gives its script and renderer the same kind of address.

The favicon and touch icon keep their root discovery paths. The small SVG
mark keeps a fixed copy for outside links; pages use its hashed copy.
Cards and hosted audio keep their own existing content-address schemes.
Kept faces retain their paths and their resource maps.

Publishing keeps the immediately previous rendering's current asset set,
regardless of age, and every earlier first-parent `pages` commit's set
whose immediate successor's committer timestamp falls at or after 24
hours before the publish began. A long-lived page superseded recently is
therefore covered, as is every page between rapid publishes. This interval
exceeds the host's cache lifetime and polling interval.

A rendering records only its current assets in `.site-assets.json`.
Publishing reads those maps from history, never copies a carried set as a
new current set, and checks and weighs the whole resulting tree. Expired
assets disappear from the next tree. Local renders and previews carry no
history. During the first handoff, selected commits without a map supply
their old fixed assets, which expire by the same rule.

## Reason

A filename that names the bytes binds a page to the stylesheet, scripts,
and fonts it was rendered with, regardless of which copy the host caches.
Keeping each superseded set for a day lets cached pages finish their
lives, while separate current sets make pruning possible without allowing
a carried file to renew itself. No server configuration is needed.


## The local proof

Amended 2026-12-30. The proof driver serves the proof page and its imports directly from the
checkout on a new loopback port per run. It shares the static server used by
the browser tests. The proof never goes through the site's publication cache,
so rewriting and hashing its two scripts only duplicated the publishing
machinery. Its pixel comparisons still exercise the same renderer bytes.

## Whole addresses, and the handoff

Amended 2027-01-01. A source names an asset by its whole address, `/assets/…`.
The render once read relative addresses out of stylesheets and scripts, which
took a reader of JavaScript's strings and comments, and no source used one. It
now refuses one. The first handoff is over, so a commit without a map is no
longer read.
