# An entry's left column uses the page's dividers and headings

Date: 2026-12-07

The operator decided at 00:00Z that the lower left column uses the page's
existing thin dividers and small capitalized headings. Reason: the left
column now reads well, and its lower half should use the format the page
already has, instead of devices of its own. This supersedes the statement's
paired rules and the hidden Facts heading recorded in
[ADR 0018](../../adr/0018-an-entry-leads-with-its-art-and-its-text-opens-with-the-lyrics.md).
The placement decided on 2026-12-06 remains in force.

After the lyrics, the statement opens with the ordinary `.section`
hairline and an `h2.label`, Statement of intent, at `#statement-of-intent`.
Its words remain in capitals, without rules around the quotation. The
chord opens with the same hairline and heading form, at `#chord`. Metadata,
at `#metadata`, heads the data and tags after another hairline. Share
follows them unchanged. A final hairline precedes the published date.
The three headings carry the sections' usual self-links.

Each optional block owns its divider and heading, so that omitting a song,
statement, chord, or kept face leaves no empty section or repeated divider.
The data and tags retain their shared label column. The six prose sections,
the narrow reading order, and the wide columns retain their existing form.
The Formulation's quotations retain their paired rules.

The Markdown twin and feed also name the statement, where present, with
Statement of intent. Their content and order stay as before. Neither has a
Facts heading to rename. The twin keeps its compact head list, which also
holds place and date; the feed continues to omit that list. No Metadata
section is added to either surface.

Rendering tests hold the headings, anchors, conditional sections, content
order, and search exclusions. Browser tests compare the new dividers and
labels with the prose's computed style, check the quotation has no border,
and retain layout, alignment, overflow, and Share checks.
