# 20. The footer maps every page and repeats the header

Date: 2026-12-06

## Status

Superseded

On 2026-12-14,
[ADR 0027](0027-best-practice-navigation-in-the-header-and-footer-is-the-top-priority.md)
replaced the decisions of 2026-12-06 and 2026-12-07 with the navigation goal.

## Context

The home page became the operator's welcome, and Philosophy and the Wheel
gained pages of their own under ADR 0019. The header named The Wheel, Glossary,
Colophon, and Search; the footer named the Wheel's four Quarters and Hub, and
The method. Philosophy, Installation, and Approaches depended on links in the
welcome or Colophon, while `/tags/` was linked only from its own descendants.
The two navigations did not agree, and several useful pages had no site-wide
path.

## Decision

Keep the short header as it is. Repeat every header path in the footer, then
give the fuller map there: the Wheel's domains, The method, Philosophy,
Installation, Approaches, and Tags when that index is emitted. Mark a current
page in the footer, and mark a current Wheel domain as within The Wheel.

## Reason

The header stays brief on phones, while the footer makes every main page and
the tags index reachable from any page. Repeating the header's paths makes the
two navigations agree without making either a substitute for the welcome's
routes or the pages' internal links.

## Amended 2026-12-07

Keep The Wheel, Glossary, and Search in the header. Move Colophon to the
footer, where the site's own account belongs. Keep every page in the footer,
including the header's links, and arrange them under Wheel, Explore, and Site:
the Wheel and its domains; Glossary, Search, and Tags; and Colophon, The
method, Philosophy, Installation, and Approaches. Give each group a heading
and a list.

Common practice keeps the header to the main sections and useful site-wide
tools, while site information belongs in the footer. The former footer put
every link in one flat run of uppercase labels, which read as everything
dropped there. Groups let visitors scan the same complete map at a glance.
