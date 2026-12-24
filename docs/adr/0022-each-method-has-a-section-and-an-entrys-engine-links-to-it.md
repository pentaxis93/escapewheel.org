# 22. Each method has a section, and an entry's Engine links to it

Date: 2026-12-07

## Status

Superseded in part

[ADR 0031](0031-an-entry-s-morphology-stays-in-its-source-and-no-surface-shows-it.md) supersedes this record on 16 December 2026 as to the Engine's link
and its check: no surface shows an entry's Morphology, which holds the Engine
item, so the item links nowhere and `tools/site/src/method.rs` is removed.
What stands is each method's own section on the Method page, with its
anchor. The text below is kept as it was decided.

## Context

The published entries name Spare Direct. New entries will name Spare
Direct, letter wheel and give a mark of two position sequences in place
of the earlier counts. The Method page must tell both transformations
before the first entry under the new method appears. The draft writes
names rather than links to the site's pages, so the site must supply the
route from an entry's Engine to the account that explains it.

## Decision

The operator decided on 2026-12-07 at 04:52Z that entries under the mark
name `Spare Direct, letter wheel`. The wording was proposed for them and
is open to their later correction. Earlier entries keep `Spare Direct`.
Their intent with this decision is that each method has its own section
on the Method page and that the Engine item links to it. Reason: readers
can distinguish the transformations and reach the account of the one an
entry used.

The shared rule and the two operations stand once. Spare Direct has
`/method/#spare-direct`; The letter wheel has
`/method/#the-letter-wheel`. The site's render supplies the method link
from the name in the Morphology's top-level Engine item, matching the
longer name first. The rest of the item remains the draft's text.

The generated link is an ordinary link. Glossary linking passes over its
label and leaves first-use accounting untouched, so the first prose use
elsewhere still leads to the glossary's short definition. The method
names in the glossary each link onward to their section. The twin carries
the generated link to the Method twin's section, and the feed makes the
page's destination absolute, by their existing treatment of links.

## Reason

A method's section is the account of a transformation, while its glossary
definition is a short explanation of a term. The Engine is an entry's
explicit record of which transformation was used, so its name leads
directly to that account. One mapping for the render and check prevents
an accepted Engine name from having no destination. No entry source needs
a link written into it, and an earlier entry gains only the method link.

## Consequences

`site check` refuses an Engine item with an unsupported or already linked
name, a name that is not plain text, or a method whose corresponding
level-2 heading is absent from the Method page. An absent Engine item is
not a new refusal. The generic Markdown checks continue to accept both
forms of Symbolic Reduction, and do not verify their arithmetic.

The method page gives the wheel, the mark, and the rule that each rendering
states. Its lineage rests on linked source quotations on that page; no
lineage glossary term is introduced. Existing count-specific glossary
terms remain for earlier entries. The wordless song's lyric is a separate
amendment to [ADR 0018](0018-an-entry-leads-with-its-art-and-its-text-opens-with-the-lyrics.md).
The design (`docs/superpowers/specs/2026-12-07-letter-wheel-site-design.md` at commit `fe313b54bcf9`)
and plan (`docs/superpowers/plans/2026-12-07-letter-wheel-site.md` at commit `fe313b54bcf9`) give the
change and its verification.
