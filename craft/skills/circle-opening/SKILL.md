---
name: circle-opening
description: Open the crafting circle. Use at the start of every session in sigil-workings, before anything else, and whenever the operator says "open" or "open the circle". Brings the repository and the craft current, finds the working and the act, seals what an earlier circle left unsealed in that working's folder, and loads what the act needs.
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
  in its folder. The keeper's tool alone writes outside it: it stores a
  song's audio and cover in the keepers' store.
- Read only this working's `crafting-notes.md`, `song-notes.md`, `notes/`,
  `interviews/` and `private-field-notes.md`. Of another working, read only
  what step 4 gives the act.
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
| a statement to work on, any other wish, "formulate" | a formulation | the one named; else the one at stage `forming`; else the next open place on the Wheel |
| "build", "the face" | a build | the one at stage `forming` whose statement is locked |
| an observation that also asks what it is, "what is this", "read it" | a reading: the observation is kept first, and the circle stays open | the one at stage `wearing`, or `built`; else the one named |
| an observation that does not ask what it is, "note", "jot" | an observation | the one at stage `wearing`, or `built` |
| "interview" | an interview | the published working the operator names, where they name one; else the one at stage `wearing` |
| "field notes", naming no published working | an interview | the one at stage `interviewed`; else the one at stage `wearing` |
| "field notes" naming a working whose stage is `published`, or the re-pass named | the re-pass | the one named |
| "open", "open the circle", or nothing more | waits on the operator's word | the next open place on the Wheel |
| a request to cast a working's song, to keep its audio, to keep its cover and gather its package, or to cast it anew | a return | the one named |
| a request to send a working's song to the phone | a send | the one named |
| anything else | a return | the one named |

A session started inside `workings/<number>-<name>/` is on that working.
Where the message fits two workings or none, ask the operator one question:
which working.

**A working cast again.** A working the operator casts again has a folder
for each casting, as `AGENTS.md` lays them out (`<number>-<name>`, then
`<number>-<name>-2`). The re-pass, an interview, a request to keep a song's
cover and gather its package, and a request to send its song to the phone,
when of a published working, are of the published casting the operator
names; where the name fits more than one
published casting, ask which. For every other act, a working named, or
found by its stage, is its casting not yet `published`. Either way,
`workings/<number>-<name>` in every skill is that casting's folder, and
another casting's folder is another working's. Where every casting of the
working named is `published` and the act is none of these four, say so in
one line: only the operator casts a working again, and the city lays its
folder.

**A bare wish.** A held message that is a `THIS MY WISH ...` statement with
nothing above or below it is how the operator begins a build. Read the
`intent.md` of the working at stage `forming`, if there is one, for its
locked statement alone. Where it holds a locked statement and the wish is
that statement, the same words in the same order, whatever their case,
spacing or closing punctuation, the act is that working's build. Otherwise,
where `intent.md` is missing, holds no locked statement, or holds another,
the wish is a statement to work on and the act is a formulation.

**The published Wheel.** Where the act must name the next open place, or
is a formulation, load `archetypal-invocation` now and read the published
Wheel by it. A build's renderers read it, in their own contexts.

The next open place on the Wheel is the first working, in the Wheel's
order, with neither an entry on escapewheel.org nor a folder here.

**The voice reference.** An act that writes a section of an entry is a
formulation, a build, an interview, or the re-pass. For any of the four,
read the site's voice reference now, from the craft's own copy in this
folder's checkout of it, at `.agents/escapewheel.org/craft/voice/voice.md`, and hold its
stance, its general clauses, and the sections for the surfaces the act
writes. Read with it its companion, at
`.agents/escapewheel.org/craft/voice/voice-passages.md`, and hold its passages of
those sections, where it holds any. Writing begins once the reference is
read. Where the act waits on the operator's word, or an open
circle turns to one of the four, as from a reading to an interview, read
them then, before anything else. A build's renderers, and the song's
renderer in a request about a song, read them again in their own
contexts, by `archetypal-invocation`'s orientation.

Each of the four acts that write a section writes with the voice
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

Say in one line what you sealed. Keep all of it, and keep every
observation as written. Stage only this working's folder. If `git status
--short` shows changes in another working's folder, name that folder in one
line, and its own circle reads and seals it.

## 4. Load what the act needs, and begin

**The skills.** Load exactly the skills this act calls for:

| The act | The skills |
| --- | --- |
| a formulation | `archetypal-invocation`, `archetypal-correspondences` |
| a build | `archetypal-invocation` |
| an observation | `working-note` |
| a reading | `working-note`, `archetypal-invocation` |
| an interview | `wear-interview`, then `field-notes` and `field-notes-voice` |
| the re-pass | `field-notes` and `field-notes-voice`; and `wear-interview` where the operator says "interview" within it |
| waits on the operator's word | `archetypal-invocation`, to read the published Wheel |
| a send | `circle-closing`, whose step 4 is the act |
| a return | whichever the request calls for; for a request about a song, `archetypal-invocation` |

`pujie-sigils` and `suno-sigils` are loaded as `archetypal-invocation`
says.

**The working's own files.**

| The act | Of this working |
| --- | --- |
| a formulation | `intent.md`: the statement as far as it has come, the candidates set aside, the reasons and the seeds. If there is none, the statement is still to be found. |
| a build | `intent.md` |
| an observation | nothing |
| a reading | `intent.md`, and `entry/function.md` and `entry/synthesis.md` where they exist. From the site, with `read_escapewheel`: the working's line, from its domain's twin; and, where `entry/` lacks either section, the published entry at the address `entry` in `working.toml` gives. These are the whole of a reading's material, which draws on this working alone. |
| an interview | `intent.md`, every file in `notes/`, `crafting-notes.md`, `song-notes.md` where it has one, every file in `interviews/`. The voice reference, which step 2 read: its stance, its general clauses, and its section for the Field notes; and its companion's passages of the Field notes, which step 2 read with it. Of a published working, also its Field notes as they stand: `entry/field-notes.md` where its folder has one, and else, with `read_escapewheel`, its published entry, at the address `entry` in `working.toml` gives; and, where it has no `notes/`, its `private-field-notes.md`. |
| the re-pass | `intent.md`, `crafting-notes.md`, `song-notes.md` where it has one, and the wear's sources: every file in `notes/` and in `interviews/`; or, where the folder has no `notes/`, its `private-field-notes.md`, as the raw record of the wear, with every file in `interviews/` where it has any. The voice reference, which step 2 read: its stance, its general clauses, and its section for the Field notes; and its companion's passages of the Field notes, which step 2 read with it. |
| a send | nothing; the keeper reads the folder |
| a return | what the request calls for |

**A new working's folder.** Where the act is a formulation and the working
has no folder yet, lay it now; where the act waits on the operator's word,
lay it once that word makes the act a formulation. Make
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
- Every act is written into the working's folder and committed when it is
  performed. Stage only that folder.
- A commit message holds only what can be quoted anywhere.
- A circle opened to jot closes itself: once `working-note` has kept and
  pushed the note, perform `circle-closing` and say only that the circle is
  closed. A circle opened for a reading was not opened only to jot, and
  stays open. Every other circle ends with `circle-closing` when the
  operator
  says it is done.
