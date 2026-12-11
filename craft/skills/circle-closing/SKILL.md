---
name: circle-closing
description: Close the crafting circle. Use when the operator says the circle is done, says "close", "close the circle" or "seal", or ends a session in sigil-workings, and at once after a circle opened only to jot has kept its note. Writes into the working's folder what exists only in the conversation, logs the circle, commits and pushes the folder, and sends a working's finished song and its lyrics to the operator's phone.
---
# Circle Closing

The circle did its work. Before it ends, everything it made is in the
working's folder, the circle is logged, and the folder is committed and
pushed. All of it stays in the folder. Where the circle brought a working
to its face and its song both, the song then goes to the operator's phone.

Say only what matters: what the circle left in the folder, a failure, the
song sent, and that the circle is closed. A circle opened to jot says only
that it is closed.

A circle that waited on the operator's word and was never given an act has
no working's folder. Its one act is to commit `.agents/escapewheel.org` where the
opening moved it; where nothing is staged, the circle is closed as it
stands.

## 1. Write what exists only here

Everything the circle made is in the working's folder. Look back over the
conversation: anything that belongs to the working and exists only here,
write now into the file where it belongs.

- After a formulation, `intent.md` holds the reading of the set in its
  tradition, the statement as far as it came, why it is worded so, the
  candidates set aside and why, and the aesthetic and somatic seeds that
  surfaced, for the build to draw on.
- After a build, `crafting-notes.md` holds the cues pointed out at delivery
  and the operator's first reaction to the face, and `song-notes.md`, where
  a song was cast, their first reaction to the song, each in their words;
  the first reactions are for the interview to draw on.

Bring `stage` in `working.toml` true:

| What this circle did | `stage` |
| --- | --- |
| the face was validated and its notes written | `built` |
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

The next circle's opening reads `Waits:`. A rendering that waits, the face
or the song, is named on the `Waits:` line, as is a song's cover not kept.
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

## 4. Send the song to the phone

The operator hears a working's song first from their phone, so a crafting
that reaches its end sends it there (the operator's decision of 11
December 2026). Where this circle built the face or kept the song, and
`working.toml` now holds both `face` and `[song]`, call the keeper's tool
`send_song` with the working's folder, `<number>-<name>`, as its
`working`. The keeper makes the two files from
the folder, the song's MP3 and its lyrics, and sends those alone.

The send follows the push, so the circle is closed whatever it answers.
Where the keeper answers that the song went, say so in a line. Where it
answers with a failure, give its answer in a line, so that the operator can
ask for the send again. A later circle asked for it makes this same call
at once, as its act.

Say that the circle is closed.
