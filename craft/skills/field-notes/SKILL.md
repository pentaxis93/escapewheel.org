---
name: field-notes
description: Write a working's Field notes from what is on file, show the public text once, and close it at the operator's yes; or write a published working's public Field notes again by the site's voice, the re-pass. Use for "field notes" or "close the Field Notes" of a working not yet published, or on word that its sealing is in; and when the operator asks for the field notes of a published working or names the re-pass. Followed by the operator's own project, in the thread where they spoke their notes, or by a circle in which they ask for it. The public text is worded by field-notes-voice.
---
# Field Notes

The act writes from what is on file and asks the operator nothing about the
wear (their decision of 25 December 2026: questions put after each wear often
asked for what the notes already held). Where it says to push, push as this
session pushes.

## The record

Until a working is published, two files in its folder, `workings/<casting>/`,
read on `main`, give the state of its Field notes.

| `entry/field-notes.md` | `field-notes.closed` | The state | The act |
| --- | --- | --- | --- |
| absent | absent, or a blob ID | No text is on record: unwritten, or written and not landed | [write](#write), then [show](#the-showing) |
| stands | absent, or anything but its blob ID | A draft waits for the operator's yes | [show](#the-showing) it as it stands |
| stands | its blob ID | Closed by their yes to that exact text | say so in one line and leave it |
| absent | `none` | The entry goes up without the section | say so in one line and leave it |

Every act here, the re-pass and a close with none among them, first puts [their
words on file](#their-words-on-file). A working at `published` takes [the
re-pass](#the-re-pass) instead of the table's acts. A draft this session wrote
waits as one on `main` does, and a change they ask for to a closed record is
taken as [at the showing](#what-they-say-at-the-showing). Their word to close
with none is taken at any point, by [the close](#the-close).

`main` can lag the session that writes, so an absence there tells nothing of
what the wear held. The record of no finding is `none`, written on purpose.
For a working with a face, the session that finds no finding writes it. For a
working that answers, whose `working.toml` holds `answers`, the operator's
word alone writes it: it has no sealing, so nothing else gives their word to
publish.

## Their words on file

What the operator has said of the wear in this session that the folder lacks,
and what they add, correct, withdraw, or release at the showing, is kept first
as a note, `workings/<casting>/notes/<moment>.md`, their words alone, as said.
The moment is `date -u +%Y-%m-%dT%H%MZ`, with `-2` where the name is taken. The
note is written before any text rests on it, and is committed and pushed
whatever the act comes to.

Where a note cannot be understood without the text it answers, a reading beside
it says what that was: `notes/<moment>-reading.md`, whose first line names the
note, `Reads: notes/<the note's file>`, with the session's account below it.

## Write

The sources of both texts, each where the folder has it:

- every file in `notes/`, and every file in `interviews/`, where earlier wears
  were recorded;
- their first reactions to the face and to the song, as `crafting-notes.md`
  and `song-notes.md` keep them;
- their own words in `formulation-insights.md` and `intent.md`.

Only the operator's words are taken as theirs: what a model says in these files
is the model's. A file in `notes/` whose name ends `-reading.md` is a reading:
the private Field Notes record it where it fell, as a reading, and the public
ones draw on it through what the operator said of it. Beyond the operator's own
words, `intent.md`, the crafting notes, and the song's notes make clear what
they meant: how a face charges or releases, a cue pointed out at delivery, and
a candidate set aside stay in the private record. An observation they withdrew
stays in the private Field Notes, with the withdrawal and its date beside it,
and leaves the public ones.

Hold the site's voice reference, `craft/voice/voice.md` of escapewheel.org (its
stance, its general clauses, and its section for the Field notes), and its
companion, `craft/voice/voice-passages.md`. A circle reads both under
`.agents/escapewheel.org/`. Load `field-notes-voice`, and
`archetypal-invocation`'s `references/site_entry_standard.md`. Where the voice
cannot be read or loaded, the writing waits, whole: keep their words on file,
and say in one line what is missing.

1. **The private Field Notes,** `private-field-notes.md`, are for the operator
   alone, dated and complete: what happened during the wear, in order, with the
   people, places, and events as the operator gave them, every detail kept.
   This is the distilling of the wear that the circle's charter asks for.
2. **The public Field notes.** Give `field-notes-voice` the sources whole, and
   with them the working's entry, as it stands in `entry/` or, once published,
   on the site, the published entry of each working the operator compared it
   with, and, for a working that answers, that of the face it answers. The
   evidence of a finding is taken from those pages. For a working that answers,
   whose wear is a pair, a finding bears on the song, alone or as heard with
   the face, or on the statement, the archetype, the place, or what it names in
   the world, and that face is shown as its own entry shows it.
   `field-notes-voice` writes `entry/field-notes.md` fresh from the sources,
   reads it back, and says what it left out and why. A gap in an observation
   stays as the operator left it.
3. **The wear's close.** Where `working.toml` has no `wear_closed`, write
   `wear_closed = YYYY-MM-DD` there, an unquoted date, above every table: the
   day the operator named, or else the sealing's, which comes with the word
   that the sealing is in. Where they ask for the Field notes before any
   sealing, they are saying that the wear is over, and the day they ask is its
   close. A close already recorded stands.

## Nothing left to write

Where nothing is left for a public text, for any reason, there is no text, and
any earlier draft and any close are removed.

- **For a working with a face,** [close with none](#the-close), and tell the
  operator in one line that the entry goes up without Field notes, and why,
  where something was left out.
- **For a working that answers,** say the same line and ask whether the entry
  may go up so. Their yes closes with none. Until then the record stays open.

The one nil result still written as text is the one the operator themselves
reported, that the wear gave nothing, as the voice reference's clause D has it.

## The showing

Show the public text whole, and say that this is the text the entry will
publish. Then say what was left out and why, and what was held back as private,
by kind. For a draft that waited, draw that account from the sources. It stays
in this conversation, and `entry/` holds the public text alone.

Their yes to this exact text closes it. "Close the Field Notes", said of a
text they have been shown, is that yes.

## The close

At their yes, write the close:

```sh
w=workings/<casting>
git add -- "$w/entry/field-notes.md" || exit 1
blob=$(git rev-parse --verify ":$w/entry/field-notes.md") || exit 1
printf '%s\n' "$blob" > "$w/field-notes.closed"
```

To close with none, at their word or where a face's notes leave nothing to
write:

```sh
w=workings/<casting>
rm -f -- "$w/entry/field-notes.md"
printf 'none\n' > "$w/field-notes.closed"
```

With the wear's close written where it is still missing, commit the text and
its close together with all the act wrote, and push at once:

```sh
git add -A -- "$w"
git commit -m "Close the field notes of <casting>"
```

An act that ends with no close commits and pushes what it wrote all the same.
A draft then has no close beside it, and so waits.

## What they say at the showing

Keep it [on file](#their-words-on-file), and enter it in the private Field
Notes, outside the re-pass. Then have `field-notes-voice` make the change and
read the text back, and show it whole again, since their yes is to the exact
text.

A release, and a wording they ask for, work within the clauses. Where a wording
would bring in a cause, a medical claim, or a private detail, make the change
as far as the clauses allow, and say in one line which clause held the rest.
The clauses are the operator's own decisions, and each stands until they decide
to change it, as a decision of its own.

## The re-pass

A published working's public Field notes, written again by the present rule.
Later notes are kept with the working, and the published text changes only when
the operator asks: by "field notes" for a published working they name, or by
naming the re-pass.

- **Read** as [Write](#write) says. A working older than the circle kept no
  note of its wear: its source is its `private-field-notes.md`, read as the
  raw record of the wear, with every file in `interviews/` and any note added
  since. The public text is written from what that record tells, in the
  voice's own words.
- **Write** `entry/field-notes.md` alone, making `entry/` where the folder has
  none. `private-field-notes.md`, `field-notes.closed`, `wear_closed`, and the
  stage stay as they are. Where nothing is left to write, remove an earlier
  draft, say why in one line, and leave the published section to their word.
- **Show** it as [the showing](#the-showing) says. At their yes, commit and
  push:

  ```sh
  git add workings/<casting>
  git commit -m "Write the field notes of <casting> again by the site's voice" \
    -m "The published entry now differs from the folder's."
  ```

  Then say in one line that the published entry now differs from the folder's,
  so that the city carries the section to the site. With no yes, leave
  `entry/` as the re-pass found it, and commit and push their notes alone.
