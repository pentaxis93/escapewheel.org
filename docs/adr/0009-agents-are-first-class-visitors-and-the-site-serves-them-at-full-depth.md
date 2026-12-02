# 9. Agents are first-class visitors, and the site serves them at full depth

Date: 2026-12-02

## Status

Accepted

Recorded on 2026-12-02 from the bridges design
([2026-12-02-bridges-structure-design.md](../superpowers/specs/2026-12-02-bridges-structure-design.md)),
which gives the decision with its time.

## Context

The site already serves agents. Every page of text has a Markdown twin, and
`llms.txt` lists them. The search index can be read whole, as one file. No
record says why the site does so, or binds what follows from it, so a change
that lightens a page could take from its twin what the page no longer shows.

One such change is on its way. The design that records this decision folds
some of an entry's sections, and adds controls and scripts to the pages. A
fold leaves text out of what a page shows, a control can take the place of a
link, and a script can build what a page shows from less than the page was
sent; each is a way for the text of a page to part from the text of its
twin.

## Decision

This is the operator's decision, made about 01:32Z on 2 December 2026, with
their reason: agents read the site, and it serves every reader fully. The
operator said that the decision deserves a record of its own.

- **Agents are first-class visitors.** The site serves them at full depth,
  and nothing built for a page comes at an agent's cost.
- **The rule.**
  - Every page of text has a Markdown twin, made from the same sources as
    the page.
  - `llms.txt` lists the twins.
  - The twins link one another, as the pages do.
  - The search index can be read whole.
  - A fold, a control, or a script on a page never takes text or a link out
    of its twin.
- **The scope is the pages of text.** A view that holds no text of the
  site's has no twin. A face's own address names its entry as its canonical
  address and the entry's twin as its text alternate, and the search page and
  the page for a missing address have none, as they have none today.

## Consequences

A change that adds a page of text, or a section to one, adds its twin and
its lines in `llms.txt` and the sitemap in the same change, so that the
site never serves a page of text without its twin.

A test holds every section of an entry to be in its twin, each under its
label as a heading, with every line of its text
(`an_entrys_twin_holds_every_section_it_holds`, in
`tools/site/tests/render.rs`). A section that a page folds is still whole in
the twin, and a change that took one out would fail it.

The decision binds the changes that follow it, the folding of an entry's
sections among them. A page may fold, and a page may run a script; the twin
is the same text, whole, in the form an agent reads.
