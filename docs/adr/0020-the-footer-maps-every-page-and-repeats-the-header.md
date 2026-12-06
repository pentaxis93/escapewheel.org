# 20. The footer maps every page and repeats the header

Date: 2026-12-06

## Status

Accepted.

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
