# 55. A working is complete by what was made

Date: 2026-12-31

## Status

Accepted.

## Context

A casting's record followed the operator's wear of it. A face was worn for 24
hours before its entry, an answering song had a wear of its own, the sealing
dated the wear's end, and an entry waited for the close of its Field notes
([ADR 0037](0037-a-new-entry-follows-the-sealing-and-field-notes-close.md),
[ADR 0047](0047-a-song-may-answer-a-closed-face-as-a-working-of-its-own.md)).

## Decision

The operator's decisions of 31 December 2026:

- **The circle and the wear are separate** (13:15Z). A circle is the closed
  space of a making: it opens for one and closes when that is done. What the
  operator wears is theirs alone, and the Wheel keeps no record of it. Reason:
  the wear has no effect on the Wheel's research or on crafting the next
  station, and leaving it out makes things much simpler.
- **Publishing never depends on Field notes** (13:24Z). An entry has the
  section where the operator offered something and said yes to the exact text,
  and goes up without it otherwise. A text closed later joins the entry then.
  They gave no separate reason.

So a casting's stage is `forming`, `built`, then `published`, and the next
casting can open while an earlier one is at any stage.

The Mayor's, on the same day: **the word to publish an answering song is a line
of its own,** `publish = YYYY-MM-DD`, above every table of its `working.toml`.
Reason: the close of its Field notes was that word, and there may now be none;
the sweep that starts entries and the entry's intake both read that file
already.

## Consequences

A face's sealing stays the operator's word to publish, and nothing else is
waited for. Their yes to the exact text of Field notes stands, and so does
every record of an earlier wear, as it was written. The intake refuses an
answering song without its line, and takes Field notes only where their close
names the draft's exact bytes.

This amends
[ADR 0013](0013-a-face-of-the-wheel-is-a-sibling-at-its-station-or-has-no-station-yet.md),
[ADR 0023](0023-a-song-goes-up-on-youtube-by-a-job-that-reads-the-live-site.md),
[ADR 0037](0037-a-new-entry-follows-the-sealing-and-field-notes-close.md), and
[ADR 0047](0047-a-song-may-answer-a-closed-face-as-a-working-of-its-own.md).
[docs/new-entry.md](../new-entry.md) gives the routine.
