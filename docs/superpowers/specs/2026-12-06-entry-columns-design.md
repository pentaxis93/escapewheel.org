# An entry keeps its song and data beside its prose

Date: 2026-12-06

## Decision and reason

The operator decided on 2026-12-06 that a wide entry's left column holds
its face, song, and data, and its right column holds its prose. Reason:
to keep the focus on the song and to keep the two sides as near in balance
as is natural. This supersedes the placement of these blocks and the
sticky art column recorded in
[ADR 0018](../../adr/0018-an-entry-leads-with-its-art-and-its-text-opens-with-the-lyrics.md).

The left column holds, in order: the place, number, and title; the dial
and its forms' control; the song's title, audio, description, and lyrics;
the statement; the facts, from the chord through Share, in their present
order and form; and the published date. The lyrics keep an accessible
heading and their anchor, but show no heading.

The right column opens with the standfirst, then Function and role and
the remaining sections in their present order, ending with the path.
An entry without a song omits only the song and lyrics.

## Layout and reading order

At widths below 1025 px, the source order is the title, art, song and
lyrics, statement, standfirst and prose, facts, published date, and path.
A face without a station keeps its explanatory note after the standfirst,
before the sections. This keeps the note with the prose it introduces.

Above that width, a grid gives five shares of the available width to the
left and six to the right, with the existing gutter. The dial keeps its
existing size, and the song keeps its existing maximum width. Neither
column is sticky. The path follows the taller column at the right, so it
also remains the last item in the source without duplicating navigation.

The type, rules, spacing tokens, facts' label column, content, and links
remain as before. No entry text, kept face bytes, vendor code, icons, page
template, Markdown twin, or feed changes.

## Verification

Rendering tests hold the source order, hidden lyrics heading, optional
song, statement, facts, and unchanged links. Browser assertions hold the
two-column placement at 1280 and 1440 px, normal scrolling, one-column
order at 360 and 390 px, fragment targets, and the existing facts' alignment
and overflow checks. The rendered pages are built and checked on the
build host before publication, and the operator reviews the published page.
