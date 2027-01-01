# 53. A published address holds, or is withdrawn on purpose

Date: 2027-01-01

## Status

Accepted.

## Context

A bookmark in a page is the name of a heading, and a harmonic's is the name it
was given (ADR 0049). An editor who renames one takes the bookmark away, and
`site check` cannot say so, since it reads the sources as they are and not as
they were. In the 60 publications before this record no page's address was lost
and no feed item changed its identity, but 6 took bookmarks away for good, each
time unseen.

## Decision

`site publish` compares the rendering with the publication it replaces, and
refuses one that loses an address: a page's, a twin's, a feed's, a bookmark's in
a page's text, or a feed item's `id`. An address is followed through its
redirects on both sides, so a page may move and take its bookmarks along. What
is meant to go is listed as `[[withdrawn]]` in `site/redirects.toml`, with its
reason. `bin/check` makes the same comparison before a merge with the
publication the checkout last fetched, and tells what it finds.

Each publication was compared with the one before it, so the last one holds
every address given and not withdrawn, and no list of them is kept.

## Consequences

A bookmark is withdrawn by itself, at each address its page has had, and a page
or a feed that is withdrawn takes its bookmarks or items with it. An address
whose meaning changes while its name stays is not seen: a list of what each once
meant would be upkeep for every edit. Cards and assets are not compared, since
their names are their bytes (ADR 0021).
