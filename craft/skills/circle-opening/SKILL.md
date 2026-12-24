---
name: circle-opening
description: Open the crafting circle. Use at the start of every session in sigil-workings, before anything else, and whenever the operator says "open" or "open the circle". Brings the repository and the craft current, finds the casting and the act, seals what an earlier circle left unsealed in that folder, and loads what the act needs. Names the next casting by the vāyus-first rule, finds the named casting for a song send or repeat, tells a return to place from the other returns, and lays the folder of a song that answers a published face.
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
  `archetypal-invocation` and `circle-closing`. The keeper's tool alone writes outside it: it
  stores a song's audio and cover in the keepers' store. The quota meter
  keeps the opening's reading in the repository's git directory, for the
  closing.
- Keep reads of `formulation-insights.md`, `crafting-notes.md`, `song-notes.md`,
  `placement-notes.md`, `notes/`, `interviews/`, and
  `private-field-notes.md` to this working. For other workings' files,
  follow steps 2 and 4 and the skills they load. A song cast for a working
  that answers opens one further read, the record of the wear it answers,
  by `archetypal-invocation`'s *A song that answers a closed face*.
- Load only the skills the act calls for.
- Every write stays in this repository, so that a public place, the
  operator's own record, the city's beads and mail, and other repositories
  hold only what their own keepers write.

## 1. Bring the repository and the craft current

Steps 1 and 2 only read, pull, and take the quota's reading; writing and
committing come later.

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

Then take the opening's reading of the Antigravity quota, with the model
this circle runs on, from the repository's root:

```bash
.agents/escapewheel.org/craft/tools/circle-meter open
```

The closing reads it back and logs what the circle cost, so that the
operator can follow what each circle spends as the craft changes (their
request of 19 December 2026). Its lines are for the log alone. Where it
says a reading is missing, or the command cannot run, go on: the closing
logs the reason.

## 2. Find the working and the act

Read each `workings/*/working.toml`, which is small, and weigh the held
message only for what it is and which working it names.

| The held message | The act | The working |
| --- | --- | --- |
| a bare wish that is the locked statement of the working at stage `forming` | a build | that one |
| a statement to work on, any other wish, "formulate" | a formulation | the one named; else the one at stage `forming`; else the next casting on the Wheel |
| "build", "the face" | a build | the one at stage `forming` whose statement is locked |
| a lift or a late rendering return for a build already under way | a build, resumed at its next gathering; for a working that answers, the answering gathering | the named unpublished casting |
| a request for a song that answers a published face, naming the face: "a song for Salt & Void", "answer Salt & Void" | an answering build | the unpublished one that answers that face, where one stands; else a new one, laid at the naming, by **A working that answers** |
| an observation that also asks what it is, "what is this", "read it" | a reading: the observation is kept first, and the circle stays open | the one at stage `wearing`, or `built`; else the one named |
| an observation that does not ask what it is, "note", "jot" | an observation | the one at stage `wearing`, or `built` |
| "interview" | an interview | the published working the operator names, where they name one; else the one at stage `wearing` |
| "field notes", naming no published working | an interview | the one at stage `interviewed`; else the one at stage `wearing` |
| "field notes" naming a working whose stage is `published`, or the re-pass named | the re-pass | the one named |
| "open", "open the circle", or nothing more | waits on the operator's word | the next casting on the Wheel |
| a request to cast a working's song, to keep its audio, to keep its cover and gather its package, or to cast it anew | a return | the one named |
| a request to send or repeat the song on the phone | a send | the named casting |
| a request to make or repair a placement that waits, or a word of the operator's that amends a placement | a return to place | the named unpublished casting |
| anything else | a return | the one named |

A session started inside `workings/<casting>/` is on that working.
Where the message fits two workings or none, ask the operator one question:
which working.

**A casting's folder.** Each casting has a folder of its own, named by its
station's slug, as `AGENTS.md` lays them out: `separation`, then
`separation-2` for the station's second casting. `workings/<casting>` in
every skill means that casting's folder. Take the casting's station from
`station` in its `working.toml`, and its number on the Thread from `thread`
there, never from the folder's name: a slug may itself hold a hyphen, and
the number after it only tells that station's folders apart. A casting whose
station has no name yet stands under a neutral handle, by step 4.

**A working cast again.** A published casting admits the re-pass, an interview,
keeping a song's cover and gathering its package, and a song send or
repeat. For a placement request about a named published
casting, say in one line that the placement is the site's and end there.
A formulation takes the station's casting at stage `forming`; where every
casting stands past `forming`, it begins a further casting, and the
circle makes its folder once the operator names it, by step 4. For other
acts that call for an unpublished casting, choose that casting.
Where several castings fit the request, ask which before going on.
Treat each other casting as another working. Where all castings are
published and an act other than a formulation needs an unpublished one,
say so in one line.

**A working that answers.** A working whose `working.toml` holds `answers`
is a song cast for a published face that was closed without one, as
`archetypal-invocation`'s *A song that answers a closed face* says. One
request begins it and resumes it: the operator asks for the song and names
the face.

- *Its place among the castings.* It stands outside its station's castings.
  Every rule here that finds a station's casting, or counts them, passes
  over it: the bare wish and the working at stage `forming` it is held
  against, a formulation's casting, "build" and "the face", "open", the
  next casting, and a vāyu's three. Each chooses as it would were this
  working's folder not there.
- *How it is named.* A request that names a face and no song means the
  face's own working. A working that answers is named by its face together
  with the song, by its song's title once it has one, or by a session
  started in its folder. An observation, an interview, the field notes, a
  send, a return, and a return to place find it by its stage or its name,
  as they find any working, and where a message fits it and another working,
  ask which.
- *Its wear.* The wear is the pair, the face it answers worn again with the
  song, and it begins when the operator says so. Where they say that it has
  begun, or that it is over, or ask for its interview, while the stage is
  `built`, their word is its start: set `stage = "wearing"`, and go on with
  the act.
- *When a new one is laid.* The working whose `face` is the one named is
  `published` and holds no `[song]`, and no working yet answers that face.
  Where one of the three fails, say in one line which, and end there.
- *A song asked for again.* On a working that answers, as far as its stage
  admits it, a request to cast its waiting song, to keep its audio or its cover, to
  gather its package, or to cast it anew, a late return of its renderer,
  and a return to place are all taken up by the answering gathering of
  `archetypal-invocation`.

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

**The next casting.** The circle brings Pass 1's five vāyus, № 2 Prāṇa,
№ 3 Apāna, № 4 Samāna, № 5 Udāna, and № 6 Vyāna, to their third casting
first, in the Wheel's order, passing over a vāyu that already holds
three. Where the operator's discernment calls for another casting, they
choose it, and the circle casts what they chose. This is the operator's
decision of 20 December 2026: with all five vāyus at three castings,
Pass 1 is the first pass whose every station holds three, which is the
ground for testing a pass cast as one whole. It replaces their interim
rule of 17 December 2026, which brought each station holding two
castings to its third. That rule had set aside their decision of 16
December 2026, by which the circle rode the Wheel in sequence, each
station cast again in its turn after the one last cast, since the
sequence is the practice itself.

The vāyus' numbers are those of the Map as it stands, where the published
Wheel gives each beside its name. Their slugs, `prana`, `apana`, `samana`,
`udana`, and `vyana`, stay as they are when the Map moves.

A vāyu's castings are the folders here whose `station`, in `working.toml`,
is its slug, those that hold `answers` passed over, and a casting counts
toward its three once its `stage` is past `forming` and its station is
known, whether or not it is published. The Wheel's own page,
`/wheel/index.md`, read with `read_escapewheel`, lists under *Station not
yet known* each face whose station is still open; a casting whose `entry`,
in its `working.toml`, is one of those counts once its station is known.
This is the operator's decision of 20 December 2026: such a casting does not
answer its station's inquiry.

Take the vāyus in the Wheel's order: the next casting is at the station
of the first that holds fewer than three. Where all five hold three, the
rule names no station, since what follows has not been decided. Say so
in one line, and leave the naming of the casting to the operator.

At the station the rule names, a casting at stage `forming` is the next
casting. Where every casting of the station is past `forming`, the next
is a further casting, as **A working cast again** says. A new casting
takes its folder when the operator names it: offer it as the casting
due, and the operator names that one or the one their discernment
chooses. Step 4 then makes its folder. This is the
operator's decision of 18 December 2026: a folder holds only what
follows from the casting's name, and the operator names the casting in
their first move of every opening, so the folder is made at the naming.

**The voice reference.** An act that writes site prose for an entry is a
formulation, a build, an answering build, an interview, the re-pass, a
return to place, or a request about a song for an unpublished casting
whose face stands, or for one that answers.
For any of the seven, read the site's voice reference now, from the
craft's own copy in this folder's checkout of it, at
`.agents/escapewheel.org/craft/voice/voice.md`, and hold its stance, its
general clauses, and the sections for the surfaces the act writes.
Read with it its companion, at
`.agents/escapewheel.org/craft/voice/voice-passages.md`, and hold its
passages of those sections, where it holds any. Writing begins once the
reference is read. Where the act waits on the operator's word, or an open
circle turns to one of the seven, as from a reading to an interview, read
them then, before anything else. A build's renderers, and the song's
renderer in an answering build or a request about a song, read them again
in their own contexts, by `archetypal-invocation`'s orientation.

Each of the seven acts that write site prose writes with the voice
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

Say where the circle stands, in one line: the working's name, with its
number on the Thread where it has one (`#k`), its station, its stage, and
the act, or that the circle waits on the operator's word.

## 3. Seal what an earlier circle left unsealed

Look only at this working's folder:

```bash
git status --short -- workings/<casting>
git log --oneline origin/main..HEAD -- workings/<casting>
```

What an unsealed circle left in this folder is examined and sealed:

```bash
git add workings/<casting>
git commit -m "Seal what an earlier circle left unsealed in <casting>"
git push
```

Where the folder stands clean with commits still to push, push them
as they stand. A push carries every commit not yet pushed, another working's
among them, so before either push run the check of `archetypal-invocation`'s
rule for a number held twice. Say in one line what you sealed. Keep all of it, and keep every
observation as written. Stage only this working's folder. If `git status
--short` shows changes in another working's folder, name that folder in one
line, and its own circle reads and seals it.

Seal any `entry/placement.toml` as found. The act reads it against
its form. If it needs repair, the placement waits for the next
gathering or return to place. Preserve the keys in `working.toml` as
found too.

For an unpublished casting, even on a clean checkout, compare the
last close in `circles.md` with the commits that saved the parts.
Use the commit history of `working.toml`, `entry/placement.toml`, and
`entry/song.md` for their order alone. Where a save still awaits
its close, even the first close, name the gap and the parts caught in
it. Leave their send to the operator's word.

## 4. Load what the act needs, and begin

**The skills.** Load exactly the skills this act calls for:

| The act | The skills |
| --- | --- |
| a formulation | `archetypal-invocation`, `archetypal-correspondences` |
| a build | `archetypal-invocation` |
| an answering build | `archetypal-invocation`, the act and the song's renderer alone |
| a return to place | `archetypal-invocation`, the act alone |
| an observation | `working-note` |
| a reading | `working-note`, `archetypal-invocation` |
| an interview | `wear-interview`, then `field-notes` and `field-notes-voice` |
| the re-pass | `field-notes` and `field-notes-voice`; and `wear-interview` where the operator says "interview" within it |
| waits on the operator's word | `archetypal-invocation`, to read the published Wheel |
| a send | `circle-closing`, whose step 4 is the act |
| a return | whichever the request calls for; for a request about a song, `archetypal-invocation` |

`pujie-sigils`, `suno-sigils`, and `circle-closing` for the song's send
at readiness are loaded as `archetypal-invocation` says.

**The working's own files.**

| The act | Of this working |
| --- | --- |
| a formulation | `intent.md`: the statement as far as it has come, the candidates set aside, the reasons and the seeds. If there is none, the statement is still to be found. Read `placement-notes.md` where an earlier formulation left one. |
| a build | `intent.md`, then the placement gathering inputs below. When resuming at gathering, also read any saved `entry/placement.toml` by the placement rule. |
| an answering build | `intent.md` and `song-notes.md`, as far as it has them; the record of the wear it answers, by `archetypal-invocation`'s *A song that answers a closed face*; then, at its gathering, the placement gathering inputs below and any saved `entry/placement.toml` by the placement rule. Of the working it answers, `working.toml` too, and `intent.md` for its locked statement alone, when the folder is laid. |
| a return to place | the placement gathering inputs below and any saved `entry/placement.toml`, by the placement rule |
| an observation | nothing |
| a reading | `intent.md`, and `entry/function.md` and `entry/synthesis.md` where they exist. From the site, with `read_escapewheel`: the working's line, from its domain's twin; and, where `entry/` lacks either section, the published entry at the address `entry` in `working.toml` gives. For a working that answers, the two sections are those of the published entry of the face it answers, at the address in that working's `working.toml`. These are the whole of a reading's material, which draws on this working alone. |
| an interview | `intent.md`, every file in `notes/`, `crafting-notes.md` and `song-notes.md`, each where it has one, every file in `interviews/`. The voice reference, which step 2 read: its stance, its general clauses, and its section for the Field notes. The working's own entry, in `entry/` or, once published, on the site, the published entry of each working the operator compared it with, and, for a working that answers, that of the face it answers, for the evidence the notes show. Of a published working, also its Field notes as they stand: `entry/field-notes.md` where its folder has one, and else, with `read_escapewheel`, its published entry, at the address `entry` in `working.toml` gives; and, where it has no `notes/`, its `private-field-notes.md`. |
| the re-pass | `intent.md`, `crafting-notes.md` and `song-notes.md`, each where it has one, and the wear's sources: every file in `notes/` and in `interviews/`; or, where the folder has no `notes/`, its `private-field-notes.md`, as the raw record of the wear, with every file in `interviews/` where it has any. The voice reference, which step 2 read: its stance, its general clauses, and its section for the Field notes. The working's own entry, in `entry/` or, once published, on the site, the published entry of each working the operator compared it with, and, for a working that answers, that of the face it answers, for the evidence the notes show. |
| a send | the keeper reads the kept song and its lyrics |
| a return | what the request calls for. For any return on a working that answers, what the row for an answering build gives. For a request about a song for an unpublished casting whose face stands, also read the placement gathering inputs below and any saved `entry/placement.toml` by the placement rule. |

A formulation or an act making or bringing true a placement reads
other workings' placement files as `archetypal-invocation`'s
`references/placement.md` directs.

**Placement gathering inputs.** Read the sources under **Complete it, at
the gathering** in `archetypal-invocation`'s `references/placement.md`.
On a return, follow **Bring it true later**, taking the finished forms
from their entry files where the checked returns are no longer at hand.

**A new working's folder.** Where the act is a formulation on a new casting,
a station's first or a further one, make its folder once the operator names
the casting: now, where the held message named it, and else once the
operator's word names the casting offered as due or another. The orientation
and the act below follow the naming, on the casting named. The folder is
`workings/<casting>/`: for a station's first casting, the station's slug,
which is the last part of its page's address on the published Wheel
(`sunnata`, of `/wheel/stations/sunnata/`), or, where the station has no page
yet, the `id` that stands before its number in its domain's twin, and for a
further casting, that slug with the casting's place among the station's castings added, as
`AGENTS.md` lays them out (`vyana-4` after `vyana-3`), or, where a working
that answers holds that place, the next one free. Give the folder this
`working.toml`, and commit it. It holds no `thread`: a working is numbered
on the Thread when it is cast, by `archetypal-invocation`.

```toml
station = "<the station's slug>"
working = "<the name, as the Wheel writes it>"
stage = "forming"
```

```bash
git add workings/<casting>
git commit -m "Lay the ground of <casting>"
```

**The folder of a working that answers.** Where the answering build is a
new one, make its folder now. Its name is the next one free in the series
of the folder of the working it answers (`banishing-4` after
`banishing-3`), and this is its `working.toml`:

```toml
station = "<the answered working's station, as its working.toml gives it>"
working = "<the answered working's name, as its working.toml gives it>"
stage = "forming"
answers = "<the face's name, as `face` in the answered working's working.toml gives it>"
```

Where the answered working's record says that its station is not known, this
one says the same in the same way. It holds no `thread`: it is numbered on
the Thread as a working of its own when its song is kept.

Write its `intent.md` with two things alone: the locked statement, and one
line that names the working it answers by its folder and its face.
The statement is the bare words from `THIS MY WISH` to its last word, taken
word for word from the answered working's `intent.md` and held against the
quote under **Statement of intent** in its published entry. The rest of that
file stays there: the reading of the wish stands published in that entry,
and the reduction there is the face's own. Commit the folder as above, and
go on to the build in this same circle.

**A casting whose station has no name yet.** The operator may open a casting
for a station that is not on the Map, and leave its name to what the casting
shows. Ask for no name, and offer none. The folder takes the neutral handle
that `AGENTS.md` lays out for such a casting, and its `working.toml` says, as
`AGENTS.md` gives it, that the station is not yet named. Every act then runs on
that folder as on any other: the working is numbered on the Thread when it is
cast, and it counts toward no station. Never show the handle as a name, and
name no pass, neighbor, or track for the station until the Map has it. Once
the operator names the station, the folder and its record take the station's
slug, in one commit, and the working keeps its number on the Thread. That
comes before the station is written into the Map. Where `AGENTS.md` lays out
no handle yet, say so in one line, and make no folder under a form of your
own. The liaison settled this on 23 December 2026. Reason: the operator
decided that the name waits for what the casting shows, so asking at the
opening would ask again what they have answered.

**Orientation.** For a formulation, orient by `archetypal-invocation`.

Then act on what was held. If nothing was held, ask the operator what this
circle is for.

## What holds for the whole circle

- One circle serves one working. If the operator turns to another working,
  say that this circle closes first.
- Write each act into the working's folder and commit it when performed.
  Stage only that folder; an addition to `research/` has its own commit, by
  `archetypal-invocation`. A send alone leaves the folder as the opening sealed it.
  Give the result and end there.
- A commit message holds only what can be quoted anywhere.
- A circle opened to jot closes itself: once `working-note` has kept and
  pushed the note, perform `circle-closing` and say only that the circle is
  closed. A circle opened for a reading was not opened only to jot, and
  stays open. For a send alone finish as above. Close every
  other circle with `circle-closing` when the operator says it is done.
