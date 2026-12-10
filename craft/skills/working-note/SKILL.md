---
name: working-note
description: Enter an observation on a working. Use in an open circle whenever the operator jots, notes or reports something they noticed while a working is worn, or says "note", "jot" or "observation". Writes the operator's words as they said them into the working's folder and pushes them at once.
---
# Working Note

Enter one observation. It works the same whatever the working already
holds, from no notes upward. Begin at step 1 with the operator's message as
the only thing read; the statement, the crafting notes and earlier
observations belong to other acts. The note is kept as said. The distilling
of the wear that the circle's charter asks for is `field-notes`' act.

1. Take the moment in UTC: `date -u +%Y-%m-%dT%H%MZ`.
2. Write the operator's words into
   `workings/<number>-<name>/notes/<moment>.md`, exactly as they said them.
   The file begins at their first word and holds their words alone, each
   dictated word as dictated, with the meaning left in their own phrasing.
   A message that holds several observations is one file, as sent. An
   earlier note stays exactly as it was written. If a file of that name
   exists, add `-2` to the name.
3. Commit and push it, in this same act:

   ```bash
   git add workings/<number>-<name>/notes/<moment>.md
   git commit -m "Note an observation on <number>-<name>"
   git push
   ```

   If the push fails, say so in the confirmation; the note is kept here and
   the next opening pushes it.
4. If `stage` in `working.toml` is `built`, set it to `wearing`, and commit
   and push that with the note.
5. Confirm in one line: `Noted and pushed, <moment>.`

For an observation alone, the confirmation is the whole reply; where the
operator also asks for an answer, a question or a reading, the reply gives
what they ask. The observation is theirs, unrestrained and private. The interview is
where it is taken up.
