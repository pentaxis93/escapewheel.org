---
name: circle-opening
description: Open the crafting circle. Use at the start of every session in sigil-workings, before anything else, and whenever the operator says "open" or "open the circle". Brings the repository and the craft current, finds the casting and the act, seals what an earlier circle left unsealed in that folder, and loads what the act needs. Distinguishes a request to finish cognitive instructions from a request to send them, the song, or both. Tells a return to place from the other returns.
---
# Circle Opening

The circle is the context itself: what this session lets in and what it
keeps out, for one working of the Wheel. Opening it is the steps below, in
order. They are your own work on your own context, so settle them
yourself, and ask the operator only where a step says to.

Hold whatever the operator's first message brought: a statement to work on,
an observation, a request. Act on it once the circle is open.

Say only what matters: where the circle stands (the working, its stage and
the act), what you found unsealed and sealed, and a failure. Speak in the
working's own terms, of what was found and done. A circle opened to jot says
one or two lines in all: that the note is kept and pushed, and that the
circle is closed.

## What the circle keeps out

These hold from the first step to the closing.

- Write only inside this repository, and, once the working is found, only
  in its folder, and in `research/` for what a formulation adds there by
  `archetypal-invocation`. The keeper's tool alone writes outside it: it
  stores a song's audio and cover in the keepers' store.
- Keep reads of `formulation-insights.md`, `crafting-notes.md`, `song-notes.md`,
  `placement-notes.md`, `notes/`, `interviews/`, and
  `private-field-notes.md` to this working. For other workings' files,
  follow steps 2 and 4 and the skills they load.
- Load only the skills the act calls for.
- Every write stays in this repository, so that a public place, the
  operator's own record, the city's beads and mail, and other repositories
  hold only what their own keepers write.

## 1. Bring the repository and the craft current

Steps 1 and 2 only read and pull; writing and committing come later.

The standing instruction has the session pull before it reads this skill,
so that the opening read is the craft's latest. Where that was not done,
do it now:

```bash
git pull --ff-only
git submodule update --init --remote .agents/escapewheel.org
```

Then keep the craft's short commit:

```bash
git -C .agents/escapewheel.org rev-parse --short HEAD
```

If GitHub cannot be reached, or the pull cannot fast-forward, say so in one
line and go on with what is here. Keep the craft's short commit: the
closing logs it, and commits the craft's pointer where it moved.

## 2. Find the working and the act

Read each `workings/*/working.toml`, which is small, and weigh the held
message only for what it is and which working it names.

| The held message | The act | The working |
| --- | --- | --- |
| a bare wish that is the locked statement of the working at stage `forming` | a build | that one |
| a statement to work on, any other wish, "formulate" | a formulation | the one named; else the one at stage `forming`; else the next casting on the Wheel |
| "build", "the face" | a build | the one at stage `forming` whose statement is locked |
| a lift or a late rendering return for a build already under way | a build, resumed at its next gathering | the named unpublished casting |
| an observation that also asks what it is, "what is this", "read it" | a reading: the observation is kept first, and the circle stays open | the one at stage `wearing`, or `built`; else the one named |
| an observation that does not ask what it is, "note", "jot" | an observation | the one at stage `wearing`, or `built` |
| "interview" | an interview | the published working the operator names, where they name one; else the one at stage `wearing` |
| "field notes", naming no published working | an interview | the one at stage `interviewed`; else the one at stage `wearing` |
| "field notes" naming a working whose stage is `published`, or the re-pass named | the re-pass | the one named |
| "open", "open the circle", or nothing more | waits on the operator's word | the next casting on the Wheel |
| a request to cast a working's song, to keep its audio, to keep its cover and gather its package, or to cast it anew | a return | the one named |
| a request to finish outstanding cognitive instructions | a return to finish the instructions | the named unpublished casting |
| a request to send the song, the cognitive instructions, or both to the phone, including a repeat | a send | the named casting |
| a request for a published casting's cognitive instructions | a published lookup | the named casting |
| a request to make or repair a placement that waits, or a word of the operator's that amends a placement | a return to place | the named unpublished casting |
| anything else | a return | the one named |

A session started inside `workings/<number>-<name>/` is on that working.
Where the message fits two workings or none, ask the operator one question:
which working.

**A working cast again.** A station cast again has a folder
for each casting, as `AGENTS.md` lays them out (`<number>-<name>`, then
`<number>-<name>-2`). A published casting admits the re-pass, an interview,
keeping a song's cover and gathering its package, a send, and a lookup
of its instructions. For a placement request about a named published
casting, say in one line that the placement is the site's and end there.
For other acts that call for an unpublished casting, choose that casting.
Where several castings fit the request, ask which before going on.
`workings/<number>-<name>` in every skill means that casting's folder.
Treat each other casting as another working. Where all castings are
published and the act needs an unpublished one, say so in one line.
The city lays each further casting's folder before its circle.

**Published instructions.** Take any request for a published casting's
instructions, including a send, as a lookup. Take the page address
from `entry` in `working.toml`, ending in a single slash. With
`read_escapewheel`, read its `index.md`. Where it holds the section
Cognitive instructions, give the page address with
`#cognitive-instructions` appended. Where the section still waits,
say the instructions are due. Where the address or the page is out
of reach, say what kept you from checking. Take the song part of a
combined request through its usual act in each case.

**A bare wish.** A held message that is a `THIS MY WISH ...` statement with
nothing above or below it is how the operator begins a build. Read the
`intent.md` of the working at stage `forming`, if there is one, for its
locked statement alone. Where it holds a locked statement and the wish is
that statement, the same words in the same order, whatever their case,
spacing or closing punctuation, the act is that working's build. Otherwise,
where `intent.md` is missing, holds no locked statement, or holds another,
the wish is a statement to work on and the act is a formulation.

**The published Wheel.** Where the act must name the next casting, or
is a formulation, load `archetypal-invocation` now and read the published
Wheel by it. A build's renderers read it, in their own contexts.

**The next casting.** The circle rides the Wheel in sequence, and each
station is cast again in its turn, whatever castings it already holds.
Where the operator's discernment calls for another casting, they choose
it, and the circle casts what they chose; the sequence then goes on from
the one last cast. This is the operator's decision of 16 December 2026:
the sequence is the practice itself, so it stays the default, and the
Wheel's structural redesign makes discernment the guide to its threading.
The next casting is at the station after the one last cast, in the
Wheel's order.

The station last cast is read from the folders here. This, run from the
repository's root, lists them by the commit that laid each, newest first:

```bash
git log --no-renames --diff-filter=A --format= --name-only -- 'workings/*/working.toml'
```

Take the first path it lists whose folder stands here with its `stage`
past `forming`; that folder's `number` is the station last cast. The
station after it is the next the published Wheel lists, numbered as
`archetypal-invocation` numbers them. After the Wheel's last station the
sequence turns to the Hub's first, № 0.

At that station, a casting at stage `forming` is the next casting. A
station with no folder here is cast for the first time, and step 4 lays
its folder. Where every casting of the station is past `forming`, the
next is a further casting, whose folder the city lays, as **A working
cast again** says; until it is laid, name the casting due in one line.
The opening ends there, and the circle opens on it once its folder
stands, or on another casting the operator chooses.

**The voice reference.** An act that writes site prose for an entry is a
formulation, a build, an interview, the re-pass, a return to place, or a
request about a song for an unpublished casting whose face stands.
For any of the six, read the site's voice reference now, from the
craft's own copy in this folder's checkout of it, at
`.agents/escapewheel.org/craft/voice/voice.md`, and hold its stance, its
general clauses, and the sections for the surfaces the act writes.
Read with it its companion, at
`.agents/escapewheel.org/craft/voice/voice-passages.md`, and hold its
passages of those sections, where it holds any. Writing begins once the
reference is read. Where the act waits on the operator's word, or an open
circle turns to one of the six, as from a reading to an interview, read
them then, before anything else. A build's renderers, and the song's
renderer in a request about a song, read them again in their own
contexts, by `archetypal-invocation`'s orientation.

At gathering and on a return to finish the instructions the act
writes the work itself. The site quotes it in its own voice. Follow
**Make the instructions** in `archetypal-invocation`.

Each of the six acts that write site prose writes with the voice
reference in hand: where the tool is missing, or the reference cannot be
read, the whole writing waits; say so in one line, and ask the operator
whether to wait for it, or to open a new conversation where the tool was
missing. An
interview differs: say so in one line, with the same advice where the
tool is missing, and gather. Only the writing waits, as `field-notes`
says.

Read the working's `working.toml`, and its `circles.md` where it has one;
the last entry's `Waits:` line is what the last circle left for this one.
Read these alone of the folder yet, and, for a bare wish, the locked
statement it is held against.

Say where the circle stands, in one line: the working's number and name,
its stage, and the act, or that the circle waits on the operator's word.

## 3. Seal what an earlier circle left unsealed

Look only at this working's folder:

```bash
git status --short -- workings/<number>-<name>
git log --oneline origin/main..HEAD -- workings/<number>-<name>
```

What an unsealed circle left in this folder is examined and sealed:

```bash
git add workings/<number>-<name>
git commit -m "Seal what an earlier circle left unsealed in <number>-<name>"
git push
```

Where the folder stands clean with commits still to push, push them
as they stand. Say in one line what you sealed. Keep all of it, and keep every
observation as written. Stage only this working's folder. If `git status
--short` shows changes in another working's folder, name that folder in one
line, and its own circle reads and seals it.

Seal any `entry/instructions.md` as found, even a fragment. Seal any
`entry/placement.toml` as found. The act reads it against its form. If it
needs repair, the placement waits for the next gathering or return to place.
Preserve the keys in `working.toml` as found too. A return to finish the
instructions checks its file and keys together.

For an unpublished casting, even on a clean checkout, compare the
last close in `circles.md` with the commits that saved the parts.
Use the commit history of `working.toml`, `entry/instructions.md`,
`entry/placement.toml`, and `entry/song.md` for their order alone. Where a save still awaits
its close, even the first close, name the gap and the parts caught in
it. Leave their send to the operator's word.

## 4. Load what the act needs, and begin

**The skills.** Load exactly the skills this act calls for:

| The act | The skills |
| --- | --- |
| a formulation | `archetypal-invocation`, `archetypal-correspondences` |
| a build | `archetypal-invocation` |
| a return to finish the instructions | `archetypal-invocation`, the act alone |
| a return to place | `archetypal-invocation`, the act alone |
| an observation | `working-note` |
| a reading | `working-note`, `archetypal-invocation` |
| an interview | `wear-interview`, then `field-notes` and `field-notes-voice` |
| the re-pass | `field-notes` and `field-notes-voice`; and `wear-interview` where the operator says "interview" within it |
| waits on the operator's word | `archetypal-invocation`, to read the published Wheel |
| a send | `circle-closing`, whose step 4 is the act |
| a published lookup | the opening alone for the instructions, plus the song's own row where asked for together |
| a return | whichever the request calls for; for a request about a song, `archetypal-invocation` |

`pujie-sigils` and `suno-sigils` are loaded as `archetypal-invocation`
says.

**The working's own files.**

| The act | Of this working |
| --- | --- |
| a formulation | `intent.md`: the statement as far as it has come, the candidates set aside, the reasons and the seeds. If there is none, the statement is still to be found. Read `placement-notes.md` where an earlier formulation left one. |
| a build | `intent.md`, then `placement-notes.md` and the files below for the instructions at gathering. When resuming at gathering, also read the saved `entry/placement.toml` where it stands. |
| a return to finish the instructions | the same files as at gathering, even after an interview |
| a return to place | `placement-notes.md`, any `entry/placement.toml`, and the same files as at gathering |
| an observation | nothing |
| a reading | `intent.md`, and `entry/function.md` and `entry/synthesis.md` where they exist. From the site, with `read_escapewheel`: the working's line, from its domain's twin; and, where `entry/` lacks either section, the published entry at the address `entry` in `working.toml` gives. These are the whole of a reading's material, which draws on this working alone. |
| an interview | `intent.md`, every file in `notes/`, `crafting-notes.md`, `song-notes.md` where it has one, every file in `interviews/`. The voice reference, which step 2 read: its stance, its general clauses, and its section for the Field notes; and its companion's passages of the Field notes, which step 2 read with it. Of a published working, also its Field notes as they stand: `entry/field-notes.md` where its folder has one, and else, with `read_escapewheel`, its published entry, at the address `entry` in `working.toml` gives; and, where it has no `notes/`, its `private-field-notes.md`. |
| the re-pass | `intent.md`, `crafting-notes.md`, `song-notes.md` where it has one, and the wear's sources: every file in `notes/` and in `interviews/`; or, where the folder has no `notes/`, its `private-field-notes.md`, as the raw record of the wear, with every file in `interviews/` where it has any. The voice reference, which step 2 read: its stance, its general clauses, and its section for the Field notes; and its companion's passages of the Field notes, which step 2 read with it. |
| a send | the keeper reads just the requested parts |
| a published lookup | the published entry for the instructions, plus the song's own row where asked for together |
| a return | what the request calls for, with the instructions checked for their state alone. For a request about a song for an unpublished casting whose face stands, also read `placement-notes.md` and `entry/placement.toml`. |

A formulation or an act making or bringing true a placement reads
other workings' placement files as `archetypal-invocation`'s
`references/placement.md` directs.

**At gathering and on a return** check `working.toml` and any
`entry/instructions.md` together by `archetypal-invocation`'s return
table. For composing or finishing the instructions alone, take the
locked line from `intent.md`, `entry/function.md`, `entry/synthesis.md`,
`entry/formulation.md`, `entry/crafting.md`, and the checked returns.
Only a kept song adds `entry/song.md` and `entry/song-crafting.md`.
The act completes or brings true the placement from `placement-notes.md`
and the same files, by `archetypal-invocation`'s `references/placement.md`.
An observation, interview, request about a song, or send keeps to
its own row. The song request's row includes the placement's files for
an unpublished casting whose face stands.

**A new working's folder.** Where the act is a formulation and its station
has no folder here yet, lay it now, or, where the act waits on the
operator's word, once that word makes the act a formulation. Make
`workings/<number>-<name>/`, the number unpadded and the name in lowercase
kebab case with diacritics dropped (`10-sunnata`), with this
`working.toml`, and commit it:

```toml
number = <number>
working = "<the name, as the Wheel writes it>"
stage = "forming"
```

```bash
git add workings/<number>-<name>
git commit -m "Lay the ground of <number>-<name>"
```

**Orientation.** For a formulation, orient by `archetypal-invocation`.

Then act on what was held. If nothing was held, ask the operator what this
circle is for.

## What holds for the whole circle

- One circle serves one working. If the operator turns to another working,
  say that this circle closes first.
- Write each act into the working's folder and commit it when performed.
  Stage only that folder; an addition to `research/` has its own commit, by
  `archetypal-invocation`. A lookup or send alone leaves the folder as
  the opening sealed it. Give the answer and end there.
- A commit message holds only what can be quoted anywhere.
- A circle opened to jot closes itself: once `working-note` has kept and
  pushed the note, perform `circle-closing` and say only that the circle is
  closed. A circle opened for a reading was not opened only to jot, and
  stays open. For a lookup or send alone finish as above. Close every
  other circle with `circle-closing` when the operator says it is done.
