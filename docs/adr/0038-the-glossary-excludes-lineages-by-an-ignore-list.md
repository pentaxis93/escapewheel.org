# 38. The glossary excludes lineages by an ignore list

Date: 2026-12-17

## Status

Accepted

## Context

On 17 December 2026 the operator decided to keep the terms of every field
the site draws on, with computing as the exception. The glossary makes
those fields accessible to readers. Computing vocabulary is documented
by its own field.

## Decision

Keep the exclusions in a plain list, which the operator calls the glossary
ignore. Its first entry is `computing`. A later exclusion changes the list
and leaves the scope of the rest of the glossary in place.

## Consequences

The [glossary reference](../site.md#the-glossary) describes the list’s
format. The site validates it alongside the definitions, and the
[glossary pass](../../craft/glossary/glossary-pass/SKILL.md) reads it when
gathering terms. Computing vocabulary reads in context without glossary
links.
