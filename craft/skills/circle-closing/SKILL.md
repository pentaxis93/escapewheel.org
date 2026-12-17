---
name: circle-closing
description: Close the crafting circle. Use when the operator says the circle is done, says "close", "close the circle", or "seal", or ends a session in sigil-workings, and at once after a circle opened only to jot has kept its note. Writes into the working's folder what exists only in the conversation, logs the circle, commits and pushes the folder, and sends the newly ready song, cognitive instructions, or both to the operator's phone. Use step 4 alone for an explicit send or repeat.
---
# Circle Closing

The circle did its work. Before it ends, everything it made is in the
working's folder, the circle is logged, and the folder is committed and
pushed. All of it stays in the folder. Send the parts this circle brought
to readiness to the operator's phone.

Say what the circle left in the folder, what went to the phone, any
failure, and that the circle is closed. A circle opened to jot says
only that it is closed.

A circle that waited on the operator's word and was never given an act has
no working's folder. Its one act is to commit `.agents/escapewheel.org` where the
opening moved it; where nothing is staged, the circle is closed as it
stands.

## 1. Write what exists only here

Everything the circle made is in the working's folder, and a
formulation's addition to the research is already committed in
`research/`, by `archetypal-invocation`. Look back over the
conversation: anything that belongs to the working and exists only here,
write now into the file where it belongs.

### Formulation insights

When a formulation from the Gemini app reached the lock in this circle,
write the raw insights from the thread taken at the lock by
[`archetypal-correspondences`](../archetypal-correspondences/SKILL.md#7-lock) to
`workings/<working>/formulation-insights.md` in `sigil-workings`, beside
the current casting's `intent.md`. Date the capture in UTC and name the
person and each model that took part under **Voices**. Give each insight
its own heading and keep the thread's words for the insight and the
reasoning that brought it out. Add this capture after any earlier ones
in the private file. If the thread is unavailable, say so when you say
what the circle left in the folder.

The operator decided this on 17 December 2026, so each station keeps what
its formulations find while the thread is still available.

### The working's notes and stage

- After a formulation, `intent.md` holds the reading of the set in its
  tradition, the statement as far as it came, why it is worded so, the
  candidates set aside and why, and the aesthetic and somatic seeds that
  surfaced, for the build to draw on. `placement-notes.md` holds
  the placement's ground as far as it came, with what the operator said
  of the place.
- After a build, `crafting-notes.md` holds the cues pointed out at delivery
  and the operator's first reaction to the face. At the song's first
  delivery, `song-notes.md` holds their first reaction to the song.
  Keep both first reactions in their words for the interview to draw on.

Bring `stage` in `working.toml` true:

| What this circle did | `stage` |
| --- | --- |
| the validated face and its rule checked out for the first time | `built` |
| the face was put on, or a first observation was noted | `wearing` |
| an interview was recorded, of a working not published | `interviewed` |
| a published working was interviewed, or its field notes were written again | unchanged: `published` |

`published` is set by the city's entry routine alone.

Where the working is at stage `wearing`, the operator said in this circle
that the wear has closed, and no interview was recorded, record the close
as `wear-interview` does, with the day they gave, or today's where they
gave none. Its stage stays `wearing`. A close already recorded stands.

## 2. Log the circle

Add one entry to the working's `circles.md`. This is the only place and the
only moment the log is written.

```markdown
## <date and time, UTC>

- For: <the circle's act, in a line>
- Left: <what is now in the folder that was not>
- Waits: <what the next circle takes up, or "nothing">
- Craft: <the short commit of escapewheel.org this circle opened on>
```

The next circle's opening reads `Waits:`. Name each part still due on
that line, whether face, song, audio, cover, cognitive instructions, or
placement.
For the instructions say whether writing or recovery waits. Leave
earlier builds with neither key to the work after publication.
The log holds only the circle's act, what it left, what waits and the
craft's commit; the statement, the observations and whatever is private to
a person stay in the working's own files.

Where a song was cast in this circle, add a line `- Cast: <the notch of
each call and how its pair ended; the notch the keeper came from, or that
the song waits>` to the entry. The line is written silently, for the log
alone.

If the circle learned something about the craft itself that belongs in a
skill, add a line `- Finding: <what>` to the entry, and tell the operator in
one line that a craft finding is logged, so that they can bring it to the
liaison. What a build or a cast logs as a `Finding:` line is listed in
`archetypal-invocation`, under *What the closing logs*. The city alone
edits a skill; the circle's part is the `Finding:` line.

## 3. Commit and push

Where the operator explicitly closed an unpublished working's Field
Notes in this circle, record their close by
[field-notes](../field-notes/SKILL.md#6-the-operator-closes-the-field-notes)
and include it in this commit.

Commit this working's folder, and the craft's pointer where the opening
moved it, and those two alone:

```bash
git add workings/<number>-<name> .agents/escapewheel.org
git commit -m "Close a circle on <number>-<name>"
git push
git status --short -- workings/<number>-<name> .agents/escapewheel.org
git log --oneline origin/main..HEAD
```

Both of the last two print nothing when the circle is closed. If the push
fails, say that the circle is closed but not yet pushed to GitHub; the next
opening seals it.

## 4. Send the ready parts to the phone

The operator hears a working's song first from their phone, so a crafting
that reaches its end sends it there (the operator's decision of 11
December 2026). After the push step, even where the push itself waits,
send once for just what this circle brought to readiness. Both parts
require a validated face whose rule checks out. Each kept song is ready
with its MP3 and lyrics, even when the face came last. The instructions
are ready once saved and checked for that face. For a restored set
take the send decision from **The instructions on a return** in
`archetypal-invocation`.

Use the keeper's `send_working(working, parts)`. Give `working` the
casting's folder name, including any suffix for a later casting.

| Newly ready | Call | Files in order |
| --- | --- | --- |
| Both parts | `send_working(working, "both")` | MP3, lyrics, instructions |
| Instructions alone | `send_working(working, "instructions")` | Instructions |
| Song alone, including a late song | `send_working(working, "song")` | MP3, lyrics |
| Neither | Skip the call | None |

The instructions go as `<working> - instructions.txt`, the exact bytes
of the saved file. An ordinary later close leaves earlier sends standing.

On an explicit request to send or repeat, perform this step alone at
once for the named casting and just the parts requested. Resolve the
casting first by `circle-opening`, which answers a request for published
instructions with a lookup. That leaves just the song for the phone
on a combined request for published work.

Count the MP3 and lyrics together as one part, even on a repeat.
For a request for one file of that pair, offer the pair and wait
for the operator's word. Where the parts meant are unclear, ask which.
Use the table for the whole phone request. Where a requested part
still waits, hold the phone request together and say what waits.
Leave the sources and the check of all the files to the keeper.
The earlier `send_song(working)` remains available for an explicit
song request with the same meaning.

Say which files went. On failure give the files sent, what remains,
and why. Leave the close and the work intact. Take a repeat, even
after an uncertain transfer, only at the operator's word.

At the end of a closing, say that the circle is closed.
