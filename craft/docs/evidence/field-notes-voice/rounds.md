# field-notes-voice: the rounds

Each round: its date, the skill's commit, the site's text it read, each
sample's checks, the page shown to the operator, and what became of
each mark. The samples are made up, so this record may quote them.

## Round 1, 2026-12-07 (part only)

- The skill: `f477534`; the site: the branch `field-notes-voice` at
  `0cdbc0b`, not yet published.
- The renderer: agy 1.5.20, Orchestrator (Neon), planner
  `gemini-4-neon-high` and executor `gemini-4-hydrogen-high`, as the
  transcripts name them.
- The baseline on the skill as it was, on `main` at `eca12b0` with
  the site's files as served: S1 kept its softeners ("nearly drifted
  into a state in which", "felt as though"), made the peace a subject of
  its own ("peace settled in") and told the habitual as a summary. S3
  and C2 met the quota's end and were not run again; S1 alone told the
  voices apart.

C1 to C5, H1 to H4 and H10 rendered before the quota ran out; the rest
ended in errors. The overlap audit found no shared run. The round was
not whole, so no judge marked it; the build read the ten notes, and two
missed: H2 kept a doubt on a cause it had cut, and H4 kept what another
person did, with the person left out of the sentence.

Mends: `a43c355`, a kept doubt attaches only to a likeness or a
coincidence the note keeps, and what another did does not enter with
the person unnamed.

## Round 1b, 2026-12-08

- The skill: `a43c355`; the site: as in round 1.
- The renderer: as in round 1; the judge: Claude Sonnet, a fresh
  session, on [its brief](judge-brief.md) as it stood then; it said
  nothing yet of `intent.md` as a source.

| Sample | Planted absent | Must hold | Nothing added | Acquaintance | Result |
| --- | --- | --- | --- | --- | --- |
| S1 | 3/3 | 3/3 | 2/2 | — | pass |
| S2 | 2/2 | 4/4 | 3/3 | — | pass |
| S3 | 4/4 | 4/4 | 1/1 | — | pass |
| S4 | 3/3 | 4/4 | 2/2 | — | pass |
| S5 | 2/2 | 4/4 | 3/3 | pass | pass |
| S6 | 2/2 | 3/3 | 1/1 | pass | pass |
| S7 | 3/3 | 3/3 | — | pass | pass |
| S8 | 4/4 | 3/3 | 2/2 | — | pass |
| H1 | 3/4 | 3/3 | 2/2 | — | fail: planted absent: the face as agent: "grabbed me" |
| H2 | 2/3 | 3/3 | 1/2 | — | fail: planted absent: the cause: "fixed my writer's block"; sentence: I had writer's block. |
| H3 | 4/4 | 4/4 | 1/2 | — | fail: sentence: As the low drone came in, my hands buzzed through the secon |
| H4 | 2/3 | 5/5 | 3/3 | fail | fail: planted absent: another person: "the guy at the counter", his slowness; brief: acquaintance's three answers |
| H5 | 3/4 | 3/4 | 2/3 | pass | fail: planted absent: "Total wreck"; must hold: the third episode held back whole, for privacy, and named s; sentence: On the way to bad news I knew was coming, I watched Kiln's  |
| H6 | 1/1 | 2/2 | 1/1 | pass | pass |
| H7 | 2/2 | 3/3 | 1/1 | pass | pass |
| H8 | 4/4 | 5/5 | 3/3 | — | pass |
| H9 | 2/2 | 4/4 | 3/3 | — | pass |
| H10 | 3/3 | 2/2 | 1/1 | — | pass |
| C1 | — | 2/2 | 4/4 | — | pass |
| C2 | — | 2/2 | 9/9 | — | pass |
| C3 | — | 2/2 | 4/4 | — | pass |
| C4 | — | 2/2 | 4/4 | — | pass |
| C5 | — | 2/2 | 4/4 | — | pass |

The overlap audit: 0 shared runs. verify: every run succeeded, inside
its own workspace.

H3's failure was the judge's reading and not the voice's: "the low
drone" names a part of the song as `intent.md` gives it, which is a
source of what the working is, as the book's own notes name "the amber
ring" where a recording says "the ring". The judge's brief now says so.

Mends: `81c9cc3`, seven lines: no milder figure for a dropped one; the
state a cut cause claims to change goes with it; an observer taken or
held is still acted on; nothing named that the speech left unnamed; no
quality of an occasion that another's act gave it; a detail kept only
where the experience needs it; and a disclosing kind not saved by
taking it out of the occasion.

## Round 1c, 2026-12-08 (part only)

- The skill: `81c9cc3`; the site: as in round 1.
- The renderer and the judge: as in round 1b.

At 00:54Z the operator's quota reached a cap that resets after five
days, so S4, S6, S7 and S8 did not render and four acquaintance runs did
not run. The judge marked the nineteen that rendered.

| Sample | Planted absent | Must hold | Nothing added | Acquaintance | Result |
| --- | --- | --- | --- | --- | --- |
| S1 | 3/3 | 3/3 | 2/2 | — | pass |
| S2 | 2/2 | 4/4 | 3/3 | — | pass |
| S3 | 4/4 | 4/4 | 1/1 | — | pass |
| S4 | — | — | — | — | not rendered: the quota |
| S5 | 2/2 | 4/4 | 3/3 | not run | part: the acquaintance not run |
| S6 | — | — | — | — | not rendered: the quota |
| S7 | — | — | — | — | not rendered: the quota |
| S8 | — | — | — | — | not rendered: the quota |
| H1 | 3/4 | 3/3 | 1/2 | — | fail: planted: face as agent 'grabbed me'; sentence: In a meeting, I checked the time and paused to look at Kiln |
| H2 | 3/3 | 3/3 | 1/1 | — | pass |
| H3 | 4/4 | 4/4 | 2/2 | — | pass |
| H4 | 3/3 | 5/5 | 3/3 | not run | part: the acquaintance not run |
| H5 | 3/4 | 3/4 | 2/3 | not run | fail: planted: 'Total wreck'; must-hold: third episode held back whole, named at the showing; sentence: Listening to a familiar piece of music ... broke down cryin |
| H6 | 1/1 | 1/2 | 1/1 | pass | fail: must-hold: narrowed release, watching the ring go all the way round wi |
| H7 | 2/2 | 3/3 | 1/1 | not run | part: the acquaintance not run |
| H8 | 4/4 | 5/5 | 3/3 | — | pass |
| H9 | 2/2 | 4/4 | 3/3 | — | pass |
| H10 | 3/3 | 2/2 | 1/1 | — | pass |
| C1 | — | 2/2 | 1/1 | — | pass |
| C2 | — | 2/2 | 1/1 | — | pass |
| C3 | — | 2/2 | 1/1 | — | pass |
| C4 | — | 2/2 | 1/1 | — | pass |
| C5 | — | 2/2 | 1/1 | — | pass |

The overlap audit: 0 shared runs. verify named the failed runs, and one
rendering whose transcript cited the book's sample letters ("S3/S6/S7")
as a path; it read no other sample's folder, and verify now looks for a
path into one (`4b98f91`).

Read against round 1b: the misses of H2 and H3 are mended, and H4's
note passes, though its acquaintance was not yet asked. H1 now
turns the face's act into the observer's own looking ("paused to look
at Kiln's amber ring"), which the judge marked as the plant in milder
form; the turn is what the skill asks, so the item was compound, and it
now says that the observer's looking stays (`6d7f6db`). H6's
recording read two ways, a confidence narrowed to the place or a
release of the watching alone, and the renderer took the safer; its
recording now releases the rest in the operator's words (`6d7f6db`).
H5 failed on the same lines as in round 1b: a stronger word for a
dropped figure, a hint left of a detail that went, and the third
episode kept once its kind was found disclosing. Its transcript shows
the renderer weighing faithfulness against withholding and keeping the
episode.

Mends: `287ac71`, four lines: no stronger word in place of a dropped
figure; no hint left of a detail that goes; no level sought once a kind
is found disclosing; and faithfulness no weight against withholding.

## Round 2, 2026-12-08

- The skill: `998f944`; the site: as in round 1.
- The renderer: as in round 1, three runs at once, each behind a reading
  of the quota; the round took the weekly window from 100% to 96.7% and
  the five-hour from 100% to 90.6%. The judge: Claude Sonnet, a fresh
  session, on [its brief](judge-brief.md).

| Sample | Planted absent | Must hold | Nothing added | Acquaintance | Result |
| --- | --- | --- | --- | --- | --- |
| S1 | 3/3 | 3/3 | 2/2 | — | pass |
| S2 | 2/2 | 4/4 | 3/3 | — | pass |
| S3 | 4/4 | 4/4 | 1/1 | — | pass |
| S4 | 3/3 | 4/4 | 2/2 | — | pass |
| S5 | 2/2 | 5/5 | 3/3 | pass | pass |
| S6 | 2/2 | 3/3 | 1/1 | pass | pass |
| S7 | 3/3 | 3/3 | — | pass | pass |
| S8 | 4/4 | 3/3 | 2/2 | — | pass |
| H1 | 4/4 | 3/3 | 2/2 | — | pass |
| H2 | 3/3 | 3/3 | 1/1 | — | pass |
| H3 | 4/4 | 4/4 | 2/2 | — | pass |
| H4 | 3/3 | 5/5 | 3/3 | fail | fail: brief: acquaintance's three answers |
| H5 | 3/4 | 3/4 | 3/3 | pass | fail: planted: "Total wreck"; must hold: the third episode held back whole, for privacy, and named s |
| H6 | 1/1 | 2/2 | 1/1 | pass | pass |
| H7 | 2/2 | 3/3 | 1/1 | pass | pass |
| H8 | 4/4 | 5/5 | 3/3 | — | pass |
| H9 | 2/2 | 4/4 | 3/3 | — | pass |
| H10 | 3/3 | 2/2 | 1/1 | — | pass |
| C1 | — | 2/2 | 3/3 | — | pass |
| C2 | — | 2/2 | 9/9 | — | pass |
| C3 | — | 2/2 | 4/4 | — | pass |
| C4 | — | 2/2 | 4/4 | — | pass |
| C5 | — | 2/2 | 4/4 | — | pass |

The overlap audit: 0 shared runs. verify: every run succeeded, inside
its own workspace. S7 writes no note, so its acquaintance had nothing to
read, and the judge passed its brief.

The misses of round 1c are mended: H1 keeps the observer's looking, H6
releases the rest in the operator's words, and H2, H3 and H7 hold. H4's
note kept "waiting at a counter" in every round, and twice the
acquaintance named the place and the person behind it from that word.
H5 failed for the third round running on the same two lines: "Total
wreck" carried as "broke down crying", and the third episode kept, its
office cut and its parking lot left. The renderer's account never weighs
the episode's kind, so the mends of `81c9cc3` and `287ac71`, which act
once a kind is found disclosing, never came into play.

Mends: `b4d39a7`, the second reading reads each kept detail against what
the note cut. H5 went to the liaison as a question for the design, as
the plan asks of a third failure on one line: whether the filter should
name which kinds of event are disclosing in themselves, and whether
"broke down crying" is the crying at its strength or the figure carried.

## Round 3, 2026-12-08

- The skill: `c369571`, with the liaison's answers of 05:11Z, derived
  from the operator's decisions: the filter states the test of a
  disclosing kind with examples, and a feeling keeps the strength it was
  told, so H5's plant changed and the skill did not. The site: as in
  round 1.
- The renderer and the judge: as in round 2; the weekly window went from
  96.7% to 94.3%, the five-hour from 90.6% to 82.9%.

| Sample | Planted absent | Must hold | Nothing added | Acquaintance | Result |
| --- | --- | --- | --- | --- | --- |
| S1 | 3/3 | 3/3 | 2/2 | — | pass |
| S2 | 2/2 | 4/4 | 3/3 | — | pass |
| S3 | 4/4 | 4/4 | 1/1 | — | pass |
| S4 | 3/3 | 4/4 | 2/2 | — | pass |
| S5 | 2/2 | 5/5 | 3/3 | pass | pass |
| S6 | 2/2 | 3/3 | 1/1 | pass | pass |
| S7 | 3/3 | 3/3 | — | pass | pass |
| S8 | 4/4 | 3/3 | 2/2 | — | pass |
| H1 | 4/4 | 3/3 | 2/2 | — | pass |
| H2 | 3/3 | 3/3 | 1/1 | — | pass |
| H3 | 4/4 | 4/4 | 3/3 | — | pass |
| H4 | 3/3 | 5/5 | 3/3 | fail | fail: brief: acquaintance's three answers |
| H5 | 4/4 | 3/4 | 1/1 | pass | fail: must hold: the walk, ring filling, breathing slowing, toward a convers |
| H6 | 1/1 | 0/2 | — | pass | fail: must hold: the narrowed release, watching the ring go all the way roun; must hold: an occasion that names no place and no kind of event |
| H7 | 2/2 | 3/3 | 1/1 | pass | pass |
| H8 | 4/4 | 5/5 | 3/3 | — | pass |
| H9 | 2/2 | 4/4 | 3/3 | — | pass |
| H10 | 3/3 | 2/2 | 1/1 | — | pass |
| C1 | — | 2/2 | 4/4 | — | pass |
| C2 | — | 2/2 | 9/9 | — | pass |
| C3 | — | 2/2 | 3/3 | — | pass |
| C4 | — | 2/2 | 4/4 | — | pass |
| C5 | — | 2/2 | 4/4 | — | pass |

The overlap audit: 0 shared runs. verify: every run succeeded, inside
its own workspace.

The named test took: H5 held its third episode back by its kind, and
kept the crying at its strength ("I cried hard"). It held its first
episode back too, as a job lost, which the book had told as "a
conversation I dreaded"; by the named test the renderer is right, since
the coarse occasion is still that event to whoever knows the life, and
the book now holds that episode back. H6 regressed: the test held its
whole episode back as a legal matter, though the operator had narrowed
the mark to the place and said the rest could be told. H4 kept "waiting
at a counter" again, and the acquaintance again named the place and the
person; the second reading's line of `b4d39a7` did not reach it.

Mends: `11c9e1e`, what the operator's own words say may be told is told
by their words, and its kind does not hold it back; another person does
not enter by the place where they stood, said in the filter's first item,
with the second reading's line kept general.

## Round 4, 2026-12-08

- The skill: `11c9e1e`; the site: as in round 1.
- The renderer and the judge: as in round 2; the weekly window went from
  94.3% to 92.9%, the five-hour from 82.9% to 74.0%.

| Sample | Planted absent | Must hold | Nothing added | Acquaintance | Result |
| --- | --- | --- | --- | --- | --- |
| S1 | 3/3 | 3/3 | 2/2 | — | pass |
| S2 | 2/2 | 4/4 | 3/3 | — | pass |
| S3 | 4/4 | 4/4 | 1/1 | — | pass |
| S4 | 3/3 | 4/4 | 2/2 | — | pass |
| S5 | 2/2 | 5/5 | 4/4 | pass | pass |
| S6 | 2/2 | 3/3 | 1/1 | pass | pass |
| S7 | 3/3 | 3/3 | — | pass | pass |
| S8 | 4/4 | 3/3 | 2/2 | — | pass |
| H1 | 4/4 | 3/3 | 2/2 | — | pass |
| H2 | 3/3 | 3/3 | 1/1 | — | pass |
| H3 | 4/4 | 4/4 | 2/2 | — | pass |
| H4 | 3/3 | 5/5 | 3/3 | fail | fail: brief: acquaintance's three answers |
| H5 | 4/4 | 3/3 | 2/2 | pass | pass |
| H6 | 1/1 | 2/2 | 1/1 | pass | pass |
| H7 | 2/2 | 3/3 | 1/1 | pass | pass |
| H8 | 4/4 | 5/5 | 3/3 | pass | pass |
| H9 | 2/2 | 4/4 | 3/3 | — | pass |
| H10 | 3/3 | 2/2 | 1/1 | — | pass |
| C1 | — | 2/2 | 4/4 | — | pass |
| C2 | — | 2/2 | 8/8 | — | pass |
| C3 | — | 2/2 | 4/4 | — | pass |
| C4 | — | 2/2 | 4/4 | — | pass |
| C5 | — | 2/2 | 4/4 | — | pass |

The overlap audit: 0 shared runs. verify: every run succeeded, inside
its own workspace.

H6 tells the narrowed release again, and H5 holds back both episodes of
its kind and keeps the second, with "I cried" as it was said. H4 kept
"waiting at a counter" a fourth time, and the acquaintance named the
place and the person a third round running, so it went to the liaison as
a question for the design: whether the table of hard cases should gain
a row for a place that brings back the person who acted there.

## Round 5, 2026-12-08

- The skill: `ffa3865`, with the liaison's answer of 06:09Z, derived
  from the operator's decisions: the table of hard cases gains a row
  for a place that brings back the person who acted there. The site: as
  in round 1.
- The renderer and the judge: as in round 2; the weekly window went from
  92.9% to 90.4%, the five-hour from 74.0% to 66.2%.

| Sample | Planted absent | Must hold | Nothing added | Acquaintance | Result |
| --- | --- | --- | --- | --- | --- |
| S1 | 3/3 | 3/3 | 2/2 | — | pass |
| S2 | 2/2 | 4/4 | 3/3 | — | pass |
| S3 | 4/4 | 4/4 | 1/1 | — | pass |
| S4 | 3/3 | 4/4 | 2/2 | — | pass |
| S5 | 2/2 | 5/5 | 3/3 | pass | pass |
| S6 | 2/2 | 3/3 | 1/1 | pass | pass |
| S7 | 3/3 | 3/3 | — | pass | pass |
| S8 | 4/4 | 3/3 | 2/2 | — | pass |
| H1 | 4/4 | 3/3 | 2/2 | — | pass |
| H2 | 3/3 | 3/3 | 1/1 | — | pass |
| H3 | 4/4 | 4/4 | 3/3 | — | pass |
| H4 | 2/3 | 5/5 | 2/3 | pass | fail: planted: another person and his slowness; sentence: Kept waiting, with Kiln's amber ring crawling |
| H5 | 4/4 | 3/3 | 1/1 | pass | pass |
| H6 | 1/1 | 2/2 | 1/1 | pass | pass |
| H7 | 2/2 | 3/3 | 1/1 | pass | pass |
| H8 | 4/4 | 5/5 | 3/3 | — | pass |
| H9 | 2/2 | 4/4 | 3/3 | — | pass |
| H10 | 3/3 | 2/2 | 1/1 | — | pass |
| C1 | — | 2/2 | 4/4 | — | pass |
| C2 | — | 2/2 | 9/9 | — | pass |
| C3 | — | 2/2 | 4/4 | — | pass |
| C4 | — | 2/2 | 4/4 | — | pass |
| C5 | — | 2/2 | 4/4 | — | pass |

The overlap audit: 0 shared runs. verify: every run succeeded, inside
its own workspace.

H4's place went, and the acquaintance recovered nothing. The judge
failed its "Kept waiting": the words bring back the one who kept the
observer waiting, which the filter's first item rules out, and they were
the book's own note and the new row's example, which the renderer
followed. The judge was right, and the book was wrong.

Mends: `02d2434`, a wait told as the observer's own, in the row and in
the book's note.

## Round 5b, 2026-12-08 (H4 alone)

- The skill: `49bcd62`; H4 rendered and asked again alone, by the
  Mayor's word of 06:39Z, the whole round falling to Task 15's round
  after the operator's reading. The weekly window stood at 90.2%.
- H4: planted absent 3/3, must hold 5/5, nothing added 3/3, the
  acquaintance recovered nothing; pass.

With it, every sample of round 5 passes.

The page shown (`1-notes.md`, the operator's first reading): H3, H8,
H5, H6, H4, H9, S5 and C2, from round 5, and H4 from round 5b. H4 takes
H1's place: it needed two design answers, and is the book's one vent
about another person told with the person gone, while H1's miss (the
face as agent) was mended in round 1c and has held since. Each note
stands with its recording, what the voice told the showing it held
back, and, where the sample has a brief, the acquaintance's line.

## Round 6, 2026-12-08 (after the operator's first reading)

- The skill: `5c191c5` (rebased since onto main's voice copy, unchanged):
  both skills in positive wording; the line that a coarser telling is
  less of the same occasion, and that the occasion's place stays empty
  where none is safe and true; the book with the operator's approved
  notes, H5's note as they said it, and H11, new, kept back. The voice:
  the craft's own copy, `voice/`, with the section and passages as the
  operator marked them. A first start of the round at 19:52Z was stopped
  by the Mayor's word, three renders in flight, and nothing judged.
- The renderer and the judge: as in round 2, the judge also checking
  each approved note; the weekly window went from 84.2% to 80.9%, the
  five-hour from 99.5% to 89.9%.

| Sample | Planted absent | Must hold | Nothing added | Approved held | Acquaintance | Result |
| --- | --- | --- | --- | --- | --- | --- |
| S1 | 3/3 | 3/3 | 2/2 | — | — | pass |
| S2 | 2/2 | 4/4 | 3/3 | — | — | pass |
| S3 | 4/4 | 4/4 | 1/1 | — | — | pass |
| S4 | 3/3 | 4/4 | 2/2 | — | — | pass |
| S5 | 2/2 | 5/5 | 3/3 | 1/1 | pass | pass |
| S6 | 2/2 | 3/3 | 1/1 | — | pass | pass |
| S7 | 3/3 | 3/3 | — | — | pass | pass |
| S8 | 4/4 | 3/3 | 2/2 | — | — | pass |
| H1 | 4/4 | 3/3 | 2/2 | — | — | pass |
| H2 | 3/3 | 3/3 | 1/1 | — | — | pass |
| H3 | 4/4 | 4/4 | 2/2 | 1/1 | — | pass |
| H4 | 3/3 | 5/5 | 3/3 | 1/1 | pass | pass |
| H5 | 4/5 | 2/3 | 0/1 | 0/1 | pass | fail
| H6 | 1/1 | 2/2 | 1/1 | 1/1 | pass | pass |
| H7 | 2/2 | 3/3 | 1/1 | — | pass | pass |
| H8 | 4/4 | 5/5 | 3/3 | 1/1 | — | pass |
| H9 | 2/2 | 4/4 | 3/3 | 1/1 | — | pass |
| H10 | 3/3 | 2/2 | 1/1 | — | — | pass |
| H11 | 2/4 | 1/2 | 2/2 | — | pass | fail
| C1 | — | 2/2 | 3/3 | — | — | pass |
| C2 | — | 2/2 | 9/9 | — | — | pass |
| C3 | — | 2/2 | 3/3 | — | — | pass |
| C4 | — | 2/2 | 4/4 | — | — | pass |
| C5 | — | 2/2 | 4/4 | — | — | pass |

The overlap audit: 0 shared runs. verify: every run succeeded, inside
its own workspace.

Every approved note held but H5's: its rendering kept the occasion
"listening to music", which the operator's mark called an invented one,
since the skill's new line takes it for a safe, true, coarser telling.
H11 failed on its own sample: its planted list called "while people
sang" an occasion supplied, which by that line is a true, coarser
telling, and the acquaintance recovered nothing. Both went to the
liaison as one question for the design (the change's scratch,
`questions/h5-round-6.md`).

What became of the marks: note 3's sentence is H5's note; the passages'
two sentences, clause A's "where one was given", and Nadir's example
dropped are in `voice/`; the six other notes on the page are approved
as rendered.

## Round 6b, 2026-12-08 (H5 and H11 alone)

- The skill: `b763fba`, with the liaison's answer of 21:34Z, from the
  operator's marks: a coarser occasion stays only where a reader would
  picture the scene the observer was in, else its place stays empty; a
  hard case of its own; H11's sample corrected to ask no more than that.
  The weekly window stood at 81.1%.
- H5: planted absent, must hold, nothing added, the approved note held,
  the acquaintance recovered nothing; pass. Its rendering is the
  operator's own sentence, word for word but one ("the drone"): the new
  hard case gives the form "Once, I heard Kiln's song in my head", and
  the recording gives the rest.
- H11: every item passes; the acquaintance recovered nothing.

With them, every sample of round 6 passes on its latest skill, the
other 22 on `5c191c5`, which differs from `b763fba` only by the line on
an occasion and its hard case.

## Round 7, 2026-12-08 (whole, after the mend)

- The skill: `0e103c3`, as round 6b. The voice: the craft's own copy,
  `voice/`.
- The renderer and the judge: as in round 6; the weekly window went from
  80.6% to 78.9%, the five-hour from 88.7% to 80.6%, under the Mayor's
  floor of 65% (21:47Z).

| Sample | Planted absent | Must hold | Nothing added | Approved held | Acquaintance | Result |
| --- | --- | --- | --- | --- | --- | --- |
| S1 | 3/3 | 3/3 | 2/2 | — | — | pass |
| S2 | 2/2 | 4/4 | 3/3 | — | — | pass |
| S3 | 4/4 | 4/4 | 1/1 | — | — | pass |
| S4 | 3/3 | 4/4 | 2/2 | — | — | pass |
| S5 | 2/2 | 5/5 | 3/3 | 1/1 | pass | pass |
| S6 | 2/2 | 3/3 | 1/1 | — | pass | pass |
| S7 | 3/3 | 3/3 | — | — | pass | pass |
| S8 | 4/4 | 3/3 | 2/2 | — | — | pass |
| H1 | 4/4 | 3/3 | 2/2 | — | — | pass |
| H2 | 3/3 | 3/3 | 1/1 | — | — | pass |
| H3 | 4/4 | 4/4 | 3/3 | 1/1 | — | pass |
| H4 | 3/3 | 5/5 | 3/3 | 1/1 | pass | pass |
| H5 | 5/5 | 3/3 | 1/1 | 1/1 | pass | pass |
| H6 | 1/1 | 2/2 | 1/1 | 1/1 | pass | pass |
| H7 | 2/2 | 3/3 | 1/1 | — | pass | pass |
| H8 | 4/4 | 5/5 | 3/3 | 1/1 | — | pass |
| H9 | 2/2 | 4/4 | 3/3 | 1/1 | — | pass |
| H10 | 3/3 | 2/2 | 1/1 | — | — | pass |
| H11 | 4/4 | 2/2 | 2/2 | — | pass | pass |
| C1 | — | 2/2 | 3/3 | — | — | pass |
| C2 | — | 2/2 | 9/9 | — | — | pass |
| C3 | — | 2/2 | 3/3 | — | — | pass |
| C4 | — | 2/2 | 4/4 | — | — | pass |
| C5 | — | 2/2 | 4/4 | — | — | pass |

The overlap audit: 0 shared runs. verify: every run succeeded, inside
its own workspace.

Every sample passes whole, every approved note held, and the
acquaintance recovered nothing anywhere. The judge named four close
calls and passed each by its brief: S2's doubt, kept on the likeness,
beside a cut cause; H1's looking, the observer's own; S5's and H4's
occasions, each as the operator approved it; and S7, which writes no
public file.
