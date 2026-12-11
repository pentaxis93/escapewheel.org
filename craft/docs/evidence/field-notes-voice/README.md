# field-notes-voice: the book and its rounds

The book of [`field-notes-voice`](../../../skills/field-notes-voice/SKILL.md)
has two parts: the shown part, which the skill reads,
[`field-notes-voice`'s `references/book.md`](../../../skills/field-notes-voice/references/book.md),
and the kept-back part, [here](kept-back.md), which no session that
renders ever reads. [AGENTS.md](../../../AGENTS.md) makes it the voice's
standing test; this file says how a round is run.

## A round

1. Render every sample, and ask the acquaintance's questions:
   `bash craft/docs/evidence/field-notes-voice/round.sh <out-dir>`, which gives
   each session this checkout's [voice reference](../../../voice/voice.md)
   and its companion where a circle's checkout of the craft holds them.
2. The judge, a fresh session of another family than the renderer's,
   marks each sample's checklist by [its brief](judge-brief.md), with
   `<out-dir>` the round's directory.
3. `round.sh` ends with `book.py overlap`, which reports any run of
   eight words shared across the two parts, a shared run in a rendering
   of a kept-back sample being a failure of the round; and with
   `book.py verify`, which names every run that failed or read outside
   its own workspace. No round is judged until verify passes.
4. What fails is mended in the skill, and the round runs again whole. A
   sample that passed before and fails now is mended before anything is
   shown to the operator.
5. The round is recorded in [rounds.md](rounds.md): its date, the
   skill's commit, each check's result, the page shown, and what became
   of each mark.

## The operator's page

One page a round: the notes alone, each a paragraph, eight at most,
chosen for the highest risk, with kept-back samples among them; each
with its recording a glance away, and one line beside it that the
acquaintance recovered nothing, or what they recovered. The operator
says nothing of a note, which is a pass, or points at a sentence and
says what is wrong, or says it right themselves. A page reaches them
through the liaison alone.

A mark becomes three things: the sentence as they said it becomes that
sample's approved note; the cause of the miss becomes a change, to the
skill, or to the reference's clause where the rule itself is wrong,
which the liaison says to them in a line, since a rule is theirs; and a
kind the book lacked becomes a new recording in the kept-back part.
