# Reuse the page's format in an entry's left column

Date: 2026-12-07

The operator's decision and reason are in the
[design](../specs/2026-12-07-entry-format-design.md).

1. Give the statement, chord, metadata, and date the existing `.section`
   wrapper. Use anchored `h2.label` headings for the first three. Render
   optional wrappers only with their content, keep Share unchanged, and
   preserve search exclusions and the existing content order.
2. Remove the hidden Facts heading and its CSS, the facts' separate rule,
   and the statement's paired borders. Keep the lists' shared label column
   and the Formulation's quotation style. Account for the section list
   rules on the chord's grid without changing its layout.
3. Name the statement in the twin and feed without moving content. Record
   the amendment beside the earlier decisions in ADR 0018 and docs/site.md.
4. Update markup and browser assertions, including absent optional blocks.
   Build the site tool, check sources, run its tests, render Isobar and
   Nadir under /tmp, and inspect their HTML. Run bin/check, record any
   sandbox limits, review the diff for public content, and commit on
   entry-format without pushing.
