---
name: circle-closing
description: Close the crafting circle. Use when the operator says the circle is done, says "close", "close the circle", or "seal", or ends a session in sigil-workings, and at once after a circle opened only to jot has kept its note. Writes into the working's folder what exists only in the conversation, keeps the insights of a formulation that closed with no lock in the circle's research, logs the circle, commits and pushes the folder, and sends a song this circle brought to readiness whose send still waits. Its step 4 is how the act sends a song to the operator's phone the moment the song is ready, and is used alone for an explicit send or repeat.
---
# Circle Closing

The circle did its work. Before it ends, everything it made is in the
working's folder, the circle is logged, and the folder is committed and
pushed. All of it stays in the folder, and in `research/` for what a
formulation found of the Wheel's structure. A song this circle brought to
readiness is already on the operator's phone, sent by the act; where its
send still waits, it goes now.

Say what the circle left in the folder, what went to the phone, any
failure, and that the circle is closed. A circle opened to jot says
only that it is closed.

A circle that waited on the operator's word and was never given an act has
no working's folder. Its one act is to commit `.agents/escapewheel.org` where the
opening moved it; where nothing is staged, the circle is closed as it
stands.

For a build that includes film, follow `archetypal-invocation`'s
[one-sigil rule](../archetypal-invocation/SKILL.md#one-sigil-and-its-renderings)
and its gathering: close the completed film build after the face, song,
and film have each been checked and gathered. If the circle stops while any
waits, log the outstanding work and its last checked inputs for resumption;
the song send stays at its readiness point.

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
`workings/<casting>/formulation-insights.md` in `sigil-workings`, beside
the current casting's `intent.md`. Date the capture in UTC and name the
person and each model that took part under **Voices**. Give each insight
its own heading and keep the thread's words for the insight and the
reasoning that brought it out.

Close each insight with four lines, which the city reads when it carries a
reader's insights to the site:

- **About:** the station or stations it speaks of, or the pass, by name.
- **Rests on:** each casting it draws on, by its face.
- **Would test it:** what a later casting would have to show to go against
  it.
- **Already shown:** where this formulation bore out, sharpened, or went
  against an insight the site shows, which of the three it did, and that
  insight's id, which is its anchor on its page.

Take each from the thread, and write `not said` where the thread leaves one
open.

Add this capture after any earlier ones in the private file. If the thread
is unavailable, say so when you say what the circle left in the folder.

The operator decided this on 17 December 2026, so each station keeps what
its formulations find while the thread is still available.

When a formulation from the Gemini app closed in this circle with no
lock, its insights go to `research/` in `sigil-workings` instead, as a
file of their own, named in kebab case for what the formulation tested.
Take its thread from the operator now, where they have yet to bring it
back. Write the capture as above, and say under its heading that the
formulation closed with no lock. An addition it makes to a file already in `research/` goes there by
`archetypal-invocation`'s rule for the research. Commit the file as that
rule commits an addition, with a message naming the formulation in
public words; step 3's push carries it. Where the circle has no
working's folder, as when the formulation tested what no casting holds,
there is nothing to log or to commit of a working: commit
`.agents/escapewheel.org` where the opening moved it, push, and close.
This is the liaison's decision of 20 December 2026: a formulation that
locks nothing has found something about the Wheel's structure, not about
a working, and every formulation reads `research/` whole.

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
  Keep both first reactions in their words for the Field notes to draw on.

Bring `stage` in `working.toml` true:

| What this circle did | `stage` |
| --- | --- |
| the validated face and its rule checked out for the first time | `built` |
| the song of a working that answers was kept for the first time | `built` |
| GitHub is back, and either one, kept in an earlier circle, still stands at `forming` | `built` |
| the face of a working at `built` was put on, or its first observation was noted | `wearing` |

A stage that leaves `forming` here for the first time numbers the working by
`archetypal-invocation`'s rule for its number on the Thread.
`published` is set by the city's entry routine alone.

Where the operator said in this circle that an unpublished working's wear has
closed, record the close by the form in
[field-notes](../field-notes/SKILL.md#write), with the day they gave, or
today's where they gave none. Its stage stays as it is. A close already
recorded stands.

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
that line, whether face, song, map, film, audio, cover, or placement.
The log holds only the circle's act, what it left, what waits, the
craft's commit and the circle's quota; the statement, the observations and
whatever is private to a person stay in the working's own files.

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

Once the entry is whole, its `Cast:` and `Finding:` lines included, the
quota meter adds the circle's quota to it, taking the closing's reading
now:

```bash
.agents/escapewheel.org/craft/tools/circle-meter close workings/<casting>/circles.md
```

It adds four lines: `- Model:`, the model the circle ran on, with its
planner and executor where it is an orchestrator; `- Quota open:` and
`- Quota close:`, each window's percent used of both of Antigravity's
groups, with its reset; and `- Quota cost:`, each window's difference in
points. A reading that failed stands there as missing, with its reason,
and the closing goes on. Where the meter says it could not add its
lines, add the lines it printed to this circle's entry; where it cannot
run at all, add `- Quota cost: unknown (<the reason>)`. Its lines are for the log
alone.

## 3. Commit and push

Commit this working's folder, and the craft's pointer where the opening
moved it, and those two alone:

```bash
git add workings/<casting> .agents/escapewheel.org
git commit -m "Close a circle on <casting>"
git push
git status --short -- workings/<casting> .agents/escapewheel.org
git log --oneline origin/main..HEAD
```

Both of the last two print nothing when the circle is closed. If the push
fails, say that the circle is closed but not yet pushed to GitHub; the next
opening seals it.

## 4. Send the song to the phone

The operator hears a working's song first from their phone, so a crafting
that reaches its end sends it there (the operator's decision of 11
December 2026, which placed the send at the close). The song goes there
inside the circle, the moment it is ready, so that the operator listens
within the circle and closes it after: listening is part of the working
(the operator's decision of 18 December 2026, which supersedes the
placement of the send at the close by that of 11 December).

The song is ready with its MP3 and lyrics once the validated face and its
rule check out, even when the face came last. The song of a working that
answers is ready with its MP3 and lyrics once it is kept. The act that brings it to
readiness sends it then, by this step, with no request, as
`archetypal-invocation` says.

Each song goes once. At the close, a send that went stands. Where this
circle brought the song to readiness and its send failed before either
file went, or was never made, send it now, after the push step, even
where the push itself waits. An ordinary later close leaves earlier sends
standing.

On an explicit request to send or repeat, perform this step alone at
once for the named casting, resolved by `circle-opening`. Count the MP3
and lyrics together, even on a repeat. For a request for one file of
that pair, offer the pair and wait for the operator's word. Where the
pair still waits, say what waits.

Use the keeper's `send_song(working)`. Give `working` the casting's
folder name, including any suffix for a later casting. The keeper
checks the sources and sends the MP3 and lyrics in that order.

Say which files went. On failure give the files sent, what remains,
and why, and carry on with the act or the close, with the work intact.
Take a repeat, even after an uncertain transfer, only at the operator's
word.

At the end of a closing, say that the circle is closed.
