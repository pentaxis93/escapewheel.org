# A working's Field notes without an interview: implementation plan

Date: 2026-12-25

Slug: `notes-without-interview`

**Spec:** `docs/superpowers/plans/2026-12-25-notes-without-interview.md`

There is no separate spec. The change's brief holds the operator's decisions of
25 December 2026, 21:16Z, and the two sections below carry them here.

## Intent

A working's Field notes are written from what the operator already said, in the
wear and in the formulation, and nobody interviews them. Their reason: the
interview after each wear often asks for what the notes already hold. They
leave notes as they go, and say more when there is more to say.

The operator's decisions, with the reasons they gave:

1. Nobody asks them for notes or an interview. They speak when they want, and
   every message is kept word for word.
2. The sealing ends the wear and dates `wear_closed`, unless they named an
   earlier close. The sealing already starts the entry, so a second step adds
   nothing.
3. The public text is written from what is on file: the wear's notes, the first
   reactions, and their own words from the formulation. A reading, or a model's
   words, is never used as theirs.
4. The text says only what the notes support. An observation that does not say
   what it bore on or rested on stays private. They are told at the showing
   that it was left out. Nobody asks about it, and nobody guesses.
5. They read the text once, with what was left out and why, and their yes
   closes it. What is published stays in the history, and they have corrected
   or added something at earlier showings. A correction is kept as a note
   before the text changes.
6. Where the notes hold no finding, the entry goes up without the section and
   with no close asked for, and they are told in one line. A text that exists
   goes up only on their yes to that exact text.
7. Later notes are kept with the working. The published text changes only when
   they ask.
8. A song that answers a closed face has no sealing, so it still waits for
   their word, in the lightest form. Otherwise one with no finding would be
   published on nobody's word.

The wear's notes stay private, and what the guards keep out of a public text
stays out.

**Who writes.** The operator's own Claude project, the Escape Wheel project,
where they speak their notes in a thread for each face. Once the sealing is in,
it writes the text, shows it there and takes the yes. It pushes the notes, the
text and the close together by a branch of the workings' repository, and the
liaison lands the branch on `main`. The operator opens nothing for it, and no
session of the city gains the reading of a wear's notes. This is the liaison's
answer of 25 December 2026, open to the operator's correction. Its reason: the
notes, the formulation's words and the operator are all there.

## Non-goals

- The rules for what a Field notes text holds and for its voice do not change.
- Published entries and past interviews stay as they are. The interviews remain
  sources.
- The sitting kit on Oreb does not change.
- No new form of the close, no new stage, and no new program.

## The record

All three repositories read this, and none sees the others, so it is settled
here. Until a working is published, two files in its folder, read on `main`,
give the state. (After it, the entry's routine has retired the text, and the
stage says `published`.)

| `entry/field-notes.md` | `field-notes.closed` | The state |
| --- | --- | --- |
| absent | absent, or a blob ID | No text is on record: unwritten, or written and not landed |
| stands | absent, or anything but its blob ID | A draft waits for the operator's yes |
| stands | its blob ID | Closed by their yes to that exact text |
| absent | `none` | The entry goes up without the section |

The forms are the ones in use since 17 December, so every working closed the
old way reads as before, and neither `tools/check-field-notes-close.sh` nor its
tests of the close change. What changes is who may write `none`. For a working
with a face, the session that finds no finding writes it itself. For a working
that answers, only the operator's word does. `working.toml` says which kind a
working is.

`main` lags the project until the liaison lands its branch, so an absence there
never means "no finding". Only `none`, written on purpose, does.

**The wear.** `wear_closed` is written with the Field notes, where it is still
missing, as `YYYY-MM-DD` with no quotation marks: the day the operator named,
or else the sealing's. The archive's name, `sealing-<time in
UTC>-<digest>.tar`, gives that day, so the kit needs no change. The archive
lies on Babbie, where the project cannot look, so the sweep puts the day in its
message to the liaison, who tells the project that the sealing is in. Where the
operator asks for the Field notes before any sealing, they are saying that the
wear is over, and the day they ask is its close. For a working with a face no
program waits for this date, because the sealing itself ends the wear. A
working that answers needs it as before.

**The stage.** `interviewed` is no longer set. A working goes from `wearing` to
`published`. The one being worn has no `wear_closed` and is at `wearing`, or,
where none is, at `built`. A program that still accepts `interviewed` stays
right, since the stages in use are fewer and none is new. As today, a sealed
working looks worn on `main` until its wear's close lands there, so a note for
the next face in that time names its working.

## Order

| Part | Starts when | Live when |
| --- | --- | --- |
| 1. weforge-method: the sweep | at once | the city's installed programs and pin hold the merge |
| 2. escapewheel.org: the craft and the routine | part 1 is live | merged: the next session that opens on the craft and the next entry hand read it |
| 3. weforge-internal: the field-notes session | part 2 is merged | the pin holds the merge and the session has restarted |

The reader goes first, and accepts both ways before anyone writes the new one
(library record, 1 and 2). At each step:

- **Part 1 live, part 2 not merged.** A session on the old craft still writes
  both closes, which the sweep accepts. Its hand follows the old routine, whose
  checks they meet. A close with no wear's date waits there and is told, as it
  is today.
- **Part 2 merged, part 3 not live.** The field-notes session still keeps every
  word and still draws nothing out of the operator. Only the reason it holds
  for that is old.
- **A working under way at any of these moments** is read by the table above,
  whichever way its text was written.

Part 2 waits for part 1 to be closed, not merged, and part 1's last task closes
only once the sweep is live. A hand works each part. Weforge-internal is no rig
of the city, so the Mayor makes part 3's beads by hand.

**The other change to `docs/new-entry.md`.** The task "Write the routine" of
`formulation-insights-shown` also edits that page, and waits for a part not yet
built. This change goes first. That task then keeps this change's gate in steps
2 and 9 and adds its own three things: the pass named in the live notice, the
insights read again after a correction, and the wider reach of a correction.
They touch different sentences, so neither records a wait for the other, and if
that task lands first, this change keeps those three.

## Library

The need was how to change what a shared record means, for readers that go live
at different times, with no moment at which one expects what another no longer
writes. The passages read are in `pentaxis93-library:
citations/escapewheel.org/2026-12-25-notes-without-interview.md`. The record
lists no corrections.

### Part 1: weforge-method, The sweep takes the sealing as the wear's close

The city's sweep starts the entry of a Wheel working once its face's sealing
has arrived. Until now it also waited for a recorded close of the wear. The
operator decided on 25 December 2026 that the sealing itself ends the wear, and
that nobody asks them for an interview or for a close where there is no text.
The sweep changes first, before anything writes the record the new way.

This part is complete when its patch is merged and the city runs it. A hand
works it, since its last task comes after the merge.

**Waits on:** nothing

**Requirements**

1. A sealing whose working's Field notes are closed starts the entry hand,
   whether or not `wear_closed` is set.
2. Where they are not closed, the liaison is told the sealing's day and which
   it is: no text on record yet, or a draft that waits for the operator's yes.
3. A working that answers a face still needs both closes.
4. The decision record and the delivery guide say this.
5. The city's running sweep is the merged one.

#### Task 1.1: Take the sealing as the wear's close

**Covers:** 1, 2, 3, 4

Files: `src/wake/wheel.rs`, `src/wake/wheel/tests.rs`,
`docs/adr/0045-start-wheel-entries-from-the-sealing-and-field-notes-close.md`,
`docs/delivery.md`.

The record's forms do not change. In a working's folder, `field-notes.closed`
holds the Git blob ID of `entry/field-notes.md`, or the line `none` where there
is no such file. Anything else is not closed, and a `none` beside a draft is
not closed either. The function `notes_closed` already holds this rule; the
record's method of that name reads both files and gives back only whether they
are closed, so it must also say whether a draft stands.

In `sealings`, the gate on `wear_closed` goes, and with it the messages that
call the wear's close due. The message for open notes tells the two cases apart
by whether `entry/field-notes.md` stands in the pushed tree. It gives the
sealing's day as `YYYY-MM-DD`, from the archive's name. The liaison passes that
day on to the session that writes the notes, for which this message is the only
sign that the sealing came. That session's work can exist and not yet be on
`main`, so the first case says that no text is on record, not that none was
written. `answers` keeps its gate and its message. In the charge given to the
hand, "Verify the fresh intake and both closes by the routine" becomes "Verify
the fresh intake by the routine", which holds for both kinds of working.

ADR 0045 gets an amendment dated by the operator's decision, with its reason:
the sealing already starts the entry, so a second step adds nothing. It says
that for a working with a face `none` now records that the notes held no
finding, written on no word of the operator's, and that for a working that
answers it is still their word. The verification steps in `docs/delivery.md`
follow.

Verify: `cargo test wheel` passes, with a sealing that starts its hand with no
`wear_closed`, each of the two messages with the sealing's day, `none` beside a
draft starting nothing, and the tests of answering workings unchanged. Then
`nix flake check`.

#### Task 1.2: See it live

**Covers:** 5

After the merge, wait for the city's own delivery of it by `docs/delivery.md`;
nothing is moved by hand. `weforge-pin --check --city <city>` prints `level:`,
and the commit it names contains the merge. Note the commit on the part, then
close the task and the part. Closing the part lets part 2 start, so it is
closed on the live check and not on the merge.

Verify: the command's line, and `git merge-base --is-ancestor <merge> <commit>`
exits 0.

### Part 2: escapewheel.org, The craft and the routine without the interview

The craft has a working's Field notes written from what is on file, shown once,
and closed by the operator's yes. The interview's skill goes. The entry's
routine takes the sealing as the wear's close. Most of this is text taken out:
the patch leaves the craft and the routine shorter than it found them.

The craft and the routine land in one patch, so no session reads one without
the other. It is merged while no circle is open, once the liaison says that the
private instructions that change with it are ready, the workshop's link to the
removed skill among them. Their list is the liaison's, and nothing of it enters
this repository, a bead or a mail. The part is complete when canonical `main`
holds the patch.

**Waits on:** Part 1 closed

**Requirements**

1. No skill or document has anyone ask the operator for notes or an interview.
2. The Field notes are written from what is on file, shown once with what was
   left out and why, and closed by the operator's yes.
3. The folder on `main` tells which of the plan's states a working is in, and
   an absence there never stands for "no finding".
4. Where the notes hold no finding, a working with a face goes up without the
   section and the operator is told in one line. One that answers waits for
   their word.
5. The entry's routine asks for no recorded wear close where there is a
   sealing.
6. The decision is recorded.

#### Task 2.1: Write the Field notes from what is on file

**Covers:** 1, 2, 3, 4

Spec: `docs/superpowers/plans/2026-12-25-notes-without-interview.md`, its
Intent and "The record". The numbers below are the Intent's.

Files: `craft/skills/field-notes/SKILL.md`,
`craft/skills/field-notes-voice/SKILL.md` (its description),
`craft/skills/wear-interview/` (removed),
`craft/skills/circle-opening/SKILL.md`, `craft/skills/circle-closing/SKILL.md`,
`craft/skills/working-note/SKILL.md`,
`craft/skills/archetypal-invocation/SKILL.md`, its
`references/site_entry_standard.md`, `craft/docs/workflows.md`,
`craft/README.md`, `craft/AGENTS.md`, `README.md`.

`field-notes` becomes one act, begun by "field notes" or "close the Field
Notes" for a working not yet published, or by word that its sealing is in. It
is the home of the record's table; other pages point to it. It is followed by
the operator's own project, in the thread where they spoke their notes, or by a
circle in which they ask for it, so it names no harness and pushes as its
session pushes.

- **It starts from the state.** A waiting draft is shown, not written again. A
  closed one is left alone.
- **It asks nothing.** Its sources are those it has now, and also the
  operator's own words in `formulation-insights.md` and `intent.md`, which
  until now only made clear what they meant. What a model says in either is not
  a source (3). The opening and the map list the first file among what the act
  and the re-pass read. `interviews/` is still read where a folder has it, and
  is no longer written.
- **It writes** the private Field Notes, the public text where there is a
  finding, and `wear_closed` where it is missing, in the plan's form, whose
  home moves here from the removed skill. The private notes no longer repeat
  that date. Where the voice cannot be read or loaded, the writing waits.
- **The showing is the text whole, then what was left out and why.** At their
  yes the text and its close are committed together and pushed at once, so
  `circle-closing` no longer records a close. They may still close with none. A
  text committed before the yes has no close beside it, and so waits.
- **Where nothing is left to write,** for any reason, there is no text, and an
  earlier draft is removed. For a face it writes `none` and tells the operator
  in one line, which says why where something was left out. For a working that
  answers it says the same line and asks whether the entry may go up so; their
  yes writes `none` (8). The one nil result still written as text is the one
  the operator themselves reported, as the voice reference's clause D has it.
- **What they add, correct, withdraw or release there** is kept first as a
  note, `notes/<moment>.md`, their words alone, and is pushed with the act.
  Where it cannot be understood without the text it answers, a reading beside
  it says what that was, in the form `archetypal-invocation` gives a reading.
  The skill says both itself, since its session may hold no other. The changed
  text is shown again, since their yes is to the exact text.
- **The re-pass** stays, without its interview, and only when they ask (7).

In `circle-opening` the interview's rows go, and with them the exception by
which an interview went on without the voice reference. An observation or a
reading that names no working goes to the one being worn, by the plan's rule.
An observation that names a working is kept there whatever its stage, so a
published casting admits one too (7). "Field notes" and "close the Field Notes"
find the working past `forming` and not published whose notes are not closed,
for which the opening may read the two files of the record beside
`working.toml`. Asking for the Field notes of a working that answers starts its
wear where asking for its interview did. `circle-closing` keeps recording a
close of the wear that the operator names, by the form in `field-notes`, and in
its table of stages a first observation sets `wearing` from `built` alone, so a
later note leaves a published working published.

`site_entry_standard.md` calls an entry finished, and handed on, once its Field
notes are closed, with the section or without it. That one sentence serves both
kinds of working, and mends the standard's asking for a file that may not
exist. The counts of the skills in the READMEs and `craft/AGENTS.md` go down by
one.

In `field-notes-voice` only the description changes, where it names the
interview. No rule of finding, ordering or wording moves, so the trial on whole
wears that `craft/AGENTS.md` asks of a change to the voice does not apply.
Evidence and decision records that speak of past interviews stay.

Verify: `python3 craft/bin/check` passes. `git grep -niE 'interview' -- craft
README.md` finds only past interviews as sources, past evidence, and the
meter's test data. Then read `field-notes` as a session that has only a folder,
once for each row of the record's table and once for a working that answers
with no finding: each reading ends in one act.

#### Task 2.2: Take the sealing as the wear's close in the routine

**Covers:** 3, 4, 5, 6

Spec: `docs/superpowers/plans/2026-12-25-notes-without-interview.md`, its
Intent and "The record".

Files: `docs/new-entry.md`,
`docs/adr/0037-a-new-entry-follows-the-sealing-and-field-notes-close.md`,
`README.md` (its index of the records), `tools/test/test-take-entry.sh` (one
fixture's stage).

In `docs/new-entry.md`, the introduction, "The wear first", "The sealing is the
word", "The Field Notes close can be 'none'", and steps 1, 2 and 9 are brought
to this: the sealing ends the wear; the entry waits while no close of the Field
notes is on record, a draft beside it or none; `none` lets it go up without the
section. `wear_closed` is asked for only of a working that answers, and that
section says so for steps 2 and 9, which no longer do. The page points to
`field-notes` for the record's table. Its commands stay:
`check-field-notes-close.sh` already refuses a draft with no yes and a folder
with no close.

ADR 0037 gets an amendment dated 25 December 2026, with decisions 2, 5 and 6
and their reasons. It says that for a sealed working decision 6 replaces the
part of the 17 December decision by which the operator closes with none, and
that the other half stands: a text goes up only on their yes to it. ADR 0047
stands as it is. The README's index gives the amendment's date.

The fixture's `interviewed` becomes `wearing`, since no working takes that
stage now.

Verify: `sh tools/test/test-take-entry.sh` and `sh
tools/test/test-adr-index.sh` pass, then `bin/check`. Follow the page for a
sealed working with a closed text, with a waiting draft, and with `none`, none
of them with a `wear_closed`: only the second waits. Follow it for an answering
one with `none`: it waits without `wear_closed` and goes up with it.

### Part 3: weforge-internal, The field-notes session after the interview

The repository is private, so this part names what it delivers and quotes
nothing. The city's own session that keeps the operator's notes during a wear
is told what its notes now carry: the public text is written from them, with no
interview after. How the worn working is found stays as it is. The part is
complete when its patch is merged, the city's pin holds it, and the session has
restarted on it.

**Waits on:** Part 2 merged

**Requirements**

1. The session's instructions expect no later interview, and rest no rule on
   one.
2. The session still keeps every message word for word, still keeps its own
   words out of an observation, and still asks nothing to draw the operator
   out.

#### Task 3.1: Bring the session's instructions to the new way

**Covers:** 1, 2

The liaison gives the hand the places, privately. Each rule that rested on the
interview keeps its act and gets the reason that now holds: what the operator
says is published from the note itself, so an idea put to them first would be
published as theirs. Nothing tells the session to ask for a missing piece: such
an observation stays private, by the operator's decision.

Verify: a search of the instructions finds no interview still to come, and
after the pin has moved the restarted session answers that it has resumed on
the new ones.

## What proves the whole

One working goes from its sealing to its entry with no interview asked for. Its
text is shown once and closed by the operator's yes, or its notes hold no
finding and the operator is told in one line. The Mayor sees this on the first
working sealed after part 2 is merged.
