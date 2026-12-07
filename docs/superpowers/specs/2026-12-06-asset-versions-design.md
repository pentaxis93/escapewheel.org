# A page names the assets it was built with

Date: 2026-12-06

## Decision and reason

The operator requested content-addressed assets on 2026-12-06 because an
entry's new HTML had arrived with the previous stylesheet and broken its
layout. The host gives HTML and assets alike `max-age=60,
stale-while-revalidate=3600`. A fixed asset address cannot bind a page to
its rendering, and the host ignores query strings when choosing a file.

Every file under the rendered `/assets/` takes the first 12 lowercase hex
digits of its own SHA-256 before its extension. Dependencies are rewritten
before their users are hashed; every emitted text file is then rewritten.
This covers fonts, the stylesheet, scripts and their imports, the renderer,
marks, and the search index. Missing dependencies and cycles refuse the
rendering. The local proof driver applies the same rule to its script and
renderer. Cards retain their existing content-address scheme.

The root favicon and touch icon keep their discovery addresses. The small
SVG mark also keeps `/assets/mark-small.svg` for outside links, while pages
name its hashed copy. No fixed stylesheet, script, or font is used by new
pages. Nothing in a page's content or presentation changes.

## Earlier pages

A publish keeps its parent's current asset set, regardless of age, and
those of every earlier first-parent `pages` commit whose immediate
successor has a committer timestamp at or after 24 hours before the
publish began. That includes a long-lived page replaced within the window,
and every page between rapid publishes. A day exceeds the host's 3,660
seconds of caching and its five-minute polling interval.

Each rendering records only its own source-to-address map in
`.site-assets.json`. Carried files never enter that map, so copying cannot
renew their lives. A publish reads historical maps and copies their exact
blobs, checks their addresses, and weighs the whole resulting tree against
the existing guard. An expired file absent from the current set is omitted
from the next tree; Git history is not rewritten. Preview and local render
carry nothing.

For the first publish under this scheme, selected commits with no map
supply their old `/assets/` files at their old paths. Those aliases expire
by the same replacement rule. This preserves old HTML's links through the
handoff; it cannot bind already-cached, unversioned assets retroactively.

## Verification

Rust tests check names against bytes, font URLs, module dependencies,
every emitted asset reference, the preview, missing dependencies, cycles,
rapid publishes, the retention boundary, expiry, and the first publish's
handoff. Browser fixtures follow the rendering's stylesheet address. The
proof tests check its generated addresses before drawing their frames.
