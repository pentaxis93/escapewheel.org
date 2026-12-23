# 37. A new entry follows the sealing and Field Notes close

Date: 2026-12-17

## Status

Accepted, amended 2026-12-23.

Amended 2026-12-23 by
[ADR 0047](0047-a-song-may-answer-a-closed-face-as-a-working-of-its-own.md):
an entry that answers a face follows its two closes, its closed 24-hour wear
and the operator's close of its Field Notes. It has no sealing, and that close
is their word to publish.

## Context

On 17 December 2026 the operator made their sealing the trigger for a
new entry because it already gives their word to publish, and a separate
carry request could be missed. They made their close of the Field Notes
a second condition so the entry goes up once and complete. They can
close the Field Notes with none, since observations cannot be forced.

The cross-repository convention is proposed in weforge-commons
(`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`, issue
`47b66747b277eee71bff4d0af973a2cbf304b80d`).

## Decision

The city starts a hand with a specific sealing archive and casting.
The hand takes a sparse draft that includes the operator's Field Notes
close. The close identifies the exact public draft by its Git blob ID,
or records that there is no public section. A changed draft needs the
operator's close on the new text.

The hand verifies the closed 24-hour wear, the finished entry, and the
Field Notes close in a fresh intake before the patch enters canonical
main. It checks that the patch carries that same public section, or
that it omits the section if the operator closed with none.

## Consequences

The [entry routine](../new-entry.md) tells the liaison what is due when
an entry waits, and gives the liaison the public address once it is
live. The archive is kept until the live notice. The hand retires the
draft only after the liaison confirms that the circle is closed.
