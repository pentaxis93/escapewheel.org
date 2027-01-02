---
name: field-notes
description: Write a working's Field notes from what the operator has already said, show the public text, and close it at their yes; or write a published working's public Field notes again by the site's voice, the re-pass. Use when the operator asks for "field notes", to "close the Field Notes", or for the re-pass, of any working, published or not. Followed by the operator's own project, in the thread where they spoke their notes, or by a circle in which they ask for it. The public text is worded by field-notes-voice.
---
# Field Notes

Field notes are the operator's to offer. The act begins when they ask for it,
writes from what is on file, and asks them nothing more (their decision of 25
December 2026: questions often asked for what the notes already held). An
entry goes up with the section where they have said yes to its text, and
without it otherwise; a text closed later joins the entry then (their decision
of 31 December 2026: publishing never depends on Field notes). Where it says
to push, push as this session pushes.

## The record

Two files in the working's folder, `workings/<casting>/`, read on `main`, give
the state of its public text.

| `entry/field-notes.md` | `field-notes.closed` | The state | The act |
| --- | --- | --- | --- |
| absent | whatever it holds | No text waits | [write](#write), then [show](#the-showing) |
| stands | its blob ID | Closed by their yes to that exact text | say so in one line and leave it |
| stands | absent, or anything else | A draft waits for the operator's yes | [show](#the-showing) it as it stands |

Every act here first puts [their words on file](#their-words-on-file). A draft
this session wrote waits as one on `main` does, and a change they ask for to a
closed text is taken as [at the showing](#what-they-say-at-the-showing).

## Their words on file

What the operator has said of the working in this session that the folder
lacks, and what they add, correct, withdraw, or release at the showing, is kept
first as a note, `workings/<casting>/notes/<moment>.md`, their words alone, as
said. The moment is `date -u +%Y-%m-%dT%H%MZ`, with `-2` where the name is
taken. The note is written before any text rests on it, and is committed and
pushed whatever the act comes to.

Where a note cannot be understood without the text it answers, a reading beside
it says what that was: `notes/<moment>-reading.md`, whose first line names the
note, `Reads: notes/<the note's file>`, with the session's account below it.

## Write

The sources of both texts, each where the folder has it:

- every file in `notes/`, and every file in `interviews/`, where earlier
  workings were recorded;
- their first reactions to the face and to the song, as `crafting-notes.md`
  and `song-notes.md` keep them;
- their own words in `formulation-insights.md` and `intent.md`;
- for a working older than the circle, which kept no notes, its
  `private-field-notes.md`, read as the raw record.

Only the operator's words are taken as theirs: what a model says in these files
is the model's. A file in `notes/` whose name ends `-reading.md` is a reading:
the private Field Notes record it where it fell, as a reading, and the public
ones draw on it through what the operator said of it. Beyond the operator's own
words, `intent.md`, the crafting notes, and the song's notes make clear what
they meant: how a face charges or releases, a cue pointed out at delivery, and
a candidate set aside stay in the private record. An observation they withdrew
stays in the private Field Notes, with the withdrawal and its date beside it,
and leaves the public ones.

Before writing, load `field-notes-voice`, the site's voice reference and
companion, and `archetypal-invocation`'s `references/site_entry_standard.md`.
The site references are in `craft/voice/` under `.agents/escapewheel.org/`.
If any cannot be read, keep their words on file and say in one line
what is missing.

1. **The private Field Notes,** `private-field-notes.md`, are for the operator
   alone, dated and complete: what they told, in order, with the
   people, places, and events as the operator gave them, every detail kept.
   This is the distilling that the circle's charter asks for. A published
   working's stay as they are where it has them.
2. **The public Field notes.** Give `field-notes-voice` the sources whole, and
   with them the working's entry, as it stands in `entry/` or, once published,
   on the site, the published entry of each working the operator compared it
   with, and, for a working that answers, that of the face it answers. The
   evidence of a finding is taken from those pages. For a working that answers,
   give the face as its own entry shows it and take findings about the song,
   the pair, or the working and what it names.
   Use `field-notes-voice` to write `entry/field-notes.md` from the sources,
   making `entry/` where the folder has none, and read it back by its step 5.
   Take its account of what was left out to the showing.

Where nothing is left for a public text, for any reason, remove any earlier
draft and say why in one line; a section already published stands until their
word. The one nil result still written as text is the one the operator
themselves reported, that the working gave nothing, as the voice reference's
clause D has it.

## The showing

Show the public text whole, and say that this is the text the entry will
publish. Then say what was left out and why, and what was held back as private,
by kind. For a draft that waited, draw that account from the sources. It stays
in this conversation, and `entry/` holds the public text alone.

Their yes to this exact text closes it. "Close the Field Notes", said of a
text they have been shown, is that yes.

## The close

At their yes, write the close, commit it with all the act wrote, and push at
once:

```sh
w=workings/<casting>
git add -- "$w/entry/field-notes.md" || exit 1
blob=$(git rev-parse --verify ":$w/entry/field-notes.md") || exit 1
printf '%s\n' "$blob" > "$w/field-notes.closed"
git add -A -- "$w"
git commit -m "Close the field notes of <casting>"
```

Of a working already published, say in one line that the published entry now
differs from the folder's, so that the city carries the section to the site.

An act that ends with no yes commits and pushes what it wrote all the same.
The draft then has no close that names it, and so waits.

## What they say at the showing

Keep it [on file](#their-words-on-file), and enter it in the private Field
Notes where this act writes them. Then have `field-notes-voice` make the change
and read the text back, and show it whole again, since their yes is to the
exact text.

Apply `field-notes-voice`'s public-text clauses to wording and releases.
Where a clause limits the change, say which in one line.
