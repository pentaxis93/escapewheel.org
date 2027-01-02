# 54. Each part of a page is made once, and every list is read off the pages

Date: 2027-01-01

## Status

Accepted.

## Context

`site render` described each page twice, as HTML and as its Markdown twin, in
functions far apart (ADR 0009). The sitemap, search, `llms.txt`, the statistics
page, and the glossary's locators were each written beside the pages by hand,
and some read a page's title or words back out of its HTML. A page added or
changed had to be told to each of them, and each told it a little differently.

## Decision

A part of a page is a `Piece`, made by one function that gives its HTML and its
Markdown together. A page is a value: its address, title, description, card,
pieces, and dates. `pages` in `tools/site/src/render.rs` gives every page in one
order, and the sitemap, search, `llms.txt`, the statistics page, and the
glossary's locators read that list. The render refuses two pages at one address.

What a reader, a feed reader, and a search engine get of a made-up site is kept
in `tools/test/expected/`, and `bin/check` compares a fresh rendering with it. A
change that means to move it writes it again with `tools/test/test-expected.sh
<rendering> --update`, and its patch then shows what moved.

## Consequences

A page's twin, its line in `llms.txt`, and its place in every list come with the
page. A title or a description is written once, so it must read well wherever it
is shown. The order of the pages is one decision, seen in every list. A change
of wording in the program is reviewed as the text a reader gets, and no longer
as a test's assertion about it. The kept rendering is made up, so an entry or a
correction to the site's own text leaves it as it is.
