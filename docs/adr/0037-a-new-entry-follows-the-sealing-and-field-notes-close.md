# 37. A new entry follows the sealing and Field Notes close

Date: 2026-12-17

## Status

Accepted, amended 2026-12-23, 2026-12-25, and 2026-12-31.

Amended 2026-12-31 by
[ADR 0055](0055-a-working-is-complete-by-what-was-made.md):
an entry follows the sealing alone. It waits for no wear and no close of the
Field Notes, and carries them only on the operator's yes to the exact text.

Amended 2026-12-23 by
[ADR 0047](0047-a-song-may-answer-a-closed-face-as-a-working-of-its-own.md):
an entry that answers a face follows its two closes, its closed 24-hour wear
and the operator's close of its Field Notes. It has no sealing, and that close
is their word to publish.

Amended 2026-12-25. The operator decided that a working's Field notes are
written from what they have already said, with no interview, because an
interview after each wear often asked for what their notes already held.
Three points of that decision bear on this record:

- **The sealing ends the wear** and dates `wear_closed`, unless they named an
  earlier close. Reason: the sealing already starts the entry, so a second step
  adds nothing. An entry that follows a sealing waits for no recorded close of
  the wear.
- **They read the public text once,** with what was left out and why, and their
  yes closes it. Reason: what is published stays in the history, and they have
  corrected or added something at earlier showings.
- **Where the notes hold no finding,** the entry goes up without the section
  and with no close asked of them, and they are told in one line. They gave no
  reason for this point apart from that of the change. For a sealed working it
  replaces the part of the 17 December decision by which the operator closes
  with none: the session that writes the notes records `none`. The other half
  stands: a text that exists goes up only on their yes to that exact text.

An entry that answers a face has no sealing, and follows its two closes as
before.

The operator's own Claude project, the Escape Wheel project, writes a
working's Field notes, shows the text in the thread where they spoke their
notes, and takes their yes. It pushes the notes, the text, and the close by a
branch of the workings' repository, which the liaison lands. No session of the
city gains the reading of a wear's notes. This was the liaison's answer of 25
December 2026, open to the operator's correction. Its reason: the notes, their
words from the formulation, and the operator are all there. On 26 December
2026 the operator retired the city's own session that had kept their notes
during a wear. Their reason: the notes then have one home, the threads of that
project, which already did the job, and there is one session less to look
after. The change's plan is
`docs/superpowers/plans/2026-12-25-notes-without-interview.md` at commit
`3516b430`.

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
