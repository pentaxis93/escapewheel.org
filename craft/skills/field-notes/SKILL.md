---
name: field-notes
description: Write a working's Field notes, the second half of the interview, at once when wear-interview has gathered; or write a published working's public Field notes again by the site's voice, the re-pass. Use in an open circle when wear-interview ends, which follows the operator's "interview", or "field notes" of a working not published; when the operator explicitly closes an unpublished working's Field Notes or says to close them with none; and when the operator asks for the field notes of a published working or names the re-pass. After an interview of a working not published, writes the private, dated Field Notes and the public Field notes in one act, into two different files, and records the wear's close where none is recorded; after an interview of a published working, and in the re-pass, writes the public Field notes alone. The public text is worded by field-notes-voice.
---
# Field Notes

Two texts, one act, two files. Each is its own text, in its own file.

| Text | File | Reader |
| --- | --- | --- |
| the private Field Notes | `private-field-notes.md`, at the folder's root | the operator alone |
| the public Field notes | `entry/field-notes.md` | everyone |

This is the interview's second half: `wear-interview` gathers, and this
skill writes, in the same circle, going straight on from the gathering
to the writing.
It reads the wear from the folder and makes its own list of episodes, so
that a later circle can write what an earlier one gathered.

Before anything is written, the circle holds the site's voice reference
and its companion. The opening reads them for an interview and for the
re-pass. Where the circle does not hold them, read them now, from the
craft's own copy in the circle's checkout of it, at
`.agents/escapewheel.org/craft/voice/voice.md`: its stance, its general clauses, and its
section for the Field notes; and with it its companion, at
`.agents/escapewheel.org/craft/voice/voice-passages.md`, for its passages of the Field
notes. The writing needs both.

Where they still cannot be read, the writing waits for them: say so in
one line, and ask the operator to choose: to wait for them, or to leave
the writing to a later circle. A
working at `interviewed` is taken up by "field notes", and that circle
asks only for what is still missing, taking the rest from the record. A
published working stays `published`, and is taken up by its re-pass.

Sources for both: every file in `notes/`, every file in `interviews/`,
`intent.md`, and the crafting notes and the song's notes, each where the
folder has them, for what the working is. The operator's first reactions to the face and to the song,
which those notes keep in their words, are sources of the wear as a note
is.

A file in `notes/` whose name ends `-reading.md` is a reading: the circle's,
not the operator's. The private Field Notes record a reading where it fell,
as the circle's. The public Field notes draw on a reading only through
what the operator said of it: what it did for them, in their words.

## 1. The private Field Notes

Write `workings/<number>-<name>/private-field-notes.md`. They are dated and
complete: what happened during the wear, in order, with the people, places
and events as the operator gave them, every detail kept. This is the
distilling of the wear that the circle's charter asks for. End with the
close of the wear and its date: `The wear closed on <date>.`, the date
`wear_closed` holds where it is set, or else the day the operator gives.

## 2. The public Field notes

Load `archetypal-invocation`'s `references/site_entry_standard.md`, then
write `workings/<number>-<name>/entry/field-notes.md` by the rule and in
the order below, and by the common reference's rules on dates, register,
ceremony and privacy.

They are worded by `field-notes-voice`, fresh from the sources.
`private-field-notes.md` keeps its own words, and `entry/` is written
apart from it, by the voice.

### The voice

The voice is the site's: the section for the Field notes in the voice
reference, with its clauses A to D, and the general clauses. This skill
chooses what is written, by the order below; `field-notes-voice` words
it, filters it, and reads it twice before the showing. Load it now.

Where it cannot be loaded, the circle's craft lacks it: after an
interview of a working not published, write the private Field Notes and
the wear's close, and leave the public text for the voice; in a re-pass,
leave the folder as it stands. Say in one line that the craft's skill
`field-notes-voice` is missing and that a circle on the craft's latest
will have it. A working at `interviewed` is
then taken up by "field notes", and a published one by its re-pass.

### The writing, in order

Two of the reference's clauses choose what is written before any of it is
worded, so the clauses are applied in this order.

1. From the sources, list the episodes of the wear, with each absence
   or miss the operator noticed among them, and each pondering of the
   working, which clause A takes for its own occasion.
2. By clause C, find for each what of the working the operator said it
   bore on. The link is in the operator's words, in an observation or an
   interview answer, and those words alone supply it.
   `intent.md`, the crafting notes, and the song's notes make clear what
   the operator meant, and no more: the bearing a public note states
   names only what the public entry holds, which is the archetype, the
   locked statement, the face as it is seen, the song as it is heard, and
   the place in the Wheel. How a face charges or releases, a cue
   pointed out at delivery, and a candidate set aside stay in the
   private record. For a working that answers, whose wear is a pair, a note
   bears on the song, alone or as heard with the face it answers, or on the
   statement, the archetype, or the place, and that face is shown as its own
   published entry shows it. An episode with a stated link goes on; set
   aside the rest.
3. By clause D, set aside an episode that says only that the face pleased,
   or that holds only what the Morphology holds.
4. Hand what remains to `field-notes-voice`: each episode, what of the
   working it bore on, and the operator's own words for it. It writes
   `entry/field-notes.md` and says what it held back.
5. Where nothing is written, tell three cases apart.
   - The wear held nothing to observe, and the sources say so. Hand the
     nil result to `field-notes-voice`, which words it in a line.
   - There were episodes, and each was set aside for want of an occasion
     or of a stated bearing. That is missing material: the private Field
     Notes alone are written, where this act writes them, holding every
     episode, and the public text waits for the material. The interview has by then
     asked what it could; the showing says which episodes were set
     aside, and why.
   - There were episodes, none is left to write, and at least one was
     set aside by clause D or stood and was held back by
     `field-notes-voice`. The wear held something, which a nil result
     would deny, so the entry goes without the section, as clause D says
     of a wear that leaves no observation the clauses admit. The
     showing says which episodes were set aside, by which clause, and
     what the voice held back, by kind.

The section holds what the wear gave, whole and unpadded.

## 3. The wear's close

A close the interview or a closing recorded stands: leave `wear_closed`
as it is. Where `working.toml` has none, record it as `wear-interview`
does, with the date the private notes give.

## 4. The readings

`field-notes-voice` reads the public text twice before the showing, as a
stranger and as someone who knows the operator, and fixes what fails.
Wherever the text changes after, it is changed by `field-notes-voice`,
which reads it both ways again.

## 5. Seal the act, and show the operator what will be public

```bash
git add workings/<number>-<name>
git commit -m "Write the field notes of <number>-<name>"
git push
```

Show the operator the public Field notes, whole, here in the circle, and
say that this is the text the entry will publish. They read it as it is
written. The writing can end here. Publication waits for their explicit
close in section 6.

Say also, here in the circle and nowhere else, which episodes you set
aside and by which clause, and what `field-notes-voice` held back, by
kind. The private Field Notes hold every episode, so nothing is lost: the
operator learns what the public text omits and why, and can say where the
choosing or the voice judged wrongly. This stays in the circle, and
`entry/` holds the public text alone.

Anything they add there of the wear is a source. Before the text changes,
append it as spoken to the day's file in `interviews/`, making the file
where a re-pass has none, under a line saying that it was said at the
showing. Their word there that the wear held nothing is such a source, and
the nil result is then written from it. A request to reword is carried
out, and only what they add of the wear is recorded.

**A release.** The operator may release what was held back by saying how
it may be told, and narrow or lift a mark of confidence by their word.
That word is a source like any other said here, and is appended as
spoken in the same way, before the text changes; a later writing reads
it there, so a release holds and a confidence stays marked.
`field-notes-voice` says what a release may bring into the text.

A release, and a wording asked for here, work within the clauses. Where
the operator asks for a wording that brings in a cause, a medical claim
or a private detail, make the change as far as the clauses allow, and say
in one line which clause held the rest. The clauses are the operator's
own decisions, and each stands until they decide to change it, as a
decision of its own.

Then have `field-notes-voice` make the change and read it both ways
again, and commit and push. Show the changed text whole, and say that it
was read both ways again.

## The field notes, again

A working whose entry is published can have its public Field notes written
again by the present rule. This is the re-pass, a second act of this
skill.

- **Begun by** "field notes" for a working the operator names whose stage
  is `published`, or by the operator naming the re-pass. After an
  interview of a published working, this skill writes as the re-pass
  does, from its "Write" on.
- **Read** the voice reference, as above; `intent.md`, the crafting
  notes, and the song's notes where it has them; and the wear's sources.
  For a working with `notes/` those are `notes/` and `interviews/`. A
  working older than the circle has no `notes/`: its source is its
  `private-field-notes.md`, read as the raw record of the wear, and with
  it every file in `interviews/`, where an interview has been recorded
  since. `field-notes-voice`'s filter and its
  readings apply to the private record as to any source: the public text
  is written from what happened, in the voice's own words, and the
  private text's words stay in it.
- **Write** `entry/field-notes.md` alone, making `entry/` where the folder
  has none, by the rule and the order of section 2. Leave
  `private-field-notes.md`, `wear_closed`, and the stage as they are.
- **Where material is missing,** do as step 5 of the writing says, and
  the showing says what was set aside. Where the operator says
  "interview", load `wear-interview`, which the act calls for from that
  moment, and read, before the first question, what the opening gives an
  interview of a published working and this circle has not yet read. Then
  interview in this circle, and write again from what it gathered.
- **End** as sections 4 and 5 do: the two readings, then the text shown
  to the operator whole, with what was set aside and what the voice held
  back. The commit is:

  ```bash
  git add workings/<number>-<name>
  git commit -m "Write the field notes of <number>-<name> again by the site's voice" \
    -m "The published entry now differs from the folder's."
  git push
  ```

  Then say in one line that the published entry now differs from the
  folder's, so that the city carries the section to the site.

The re-pass writes the Field notes alone, and with them what the
operator adds of the wear at the showing, which the showing records in
`interviews/`.

## 6. The operator closes the Field Notes

For an unpublished working, take “close the Field Notes” on the
operator's word. They can close the public section as it stands, or
close with none. The writing and the showing leave the close open.
Where the operator is still choosing, keep it open.

The close belongs to the working whose notes the operator closes. If
that is another working, take it up in its own circle. At their word,
note the public text's blob ID with `git hash-object` on its path, or
note their close with none. At the circle's closing, compare the
intended public section with the close they gave. If the text changed,
show it again and take their word on the new text.

Set `w` to this working's folder. For a close with a public section,
stage only that section and copy its staged blob ID to the marker.

```sh
git add -- "$w/entry/field-notes.md" || exit 1
blob=$(git rev-parse --verify ":$w/entry/field-notes.md") || exit 1
printf '%s\n' "$blob" > "$w/field-notes.closed"
```

For a close with none, remove any public Field Notes draft from
`entry/` and leave the private Field Notes in their place. Record the
absence of the section.

```sh
printf 'none\n' > "$w/field-notes.closed"
```

Include the marker in the circle's closing commit and push. A later
change to the public section needs the operator's close on its new
bytes. For an entry already published, follow the re-pass.
