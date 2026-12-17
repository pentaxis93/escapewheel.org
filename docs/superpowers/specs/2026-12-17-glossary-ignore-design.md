# The glossary ignore

Slug: `glossary-ignore`

On 2026-12-17 the operator decided that the glossary should keep the terms
of every field the Wheel draws on except computing. Readers need the
glossary to follow those fields, and the Wheel leaves the documentation of
computing vocabulary to its field. The operator chose a plain ignore list
so that a later exclusion can be made in one place.

The list lives at `site/glossary.ignore` beside the definitions. Each entry
is an exact lineage key on its own line. Surrounding whitespace, blank
lines, and lines starting with `#` after trimming are ignored. The initial
entry is `computing`. The site check reports keys outside the closed list
of lineages.

The glossary pass reads the list before it gathers candidates. Terms of a
listed lineage stay in the entry’s prose and are left out of the pass’s
candidates and gaps. The site checks for excluded definitions alongside
its other glossary rules. An earlier source tree without the list can still
render for a comparison of glossary links.

Remove the six computing terms and their readings. The site builds its
first-use links from the definitions present in the glossary, so the prose
remains readable and the removed terms lose their generated links. Keep
the other definitions, forms, and readings as written.
