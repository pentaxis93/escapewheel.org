# sigil-craft

These skills hold the craft of the Wheel's archetypal invocation and
the crafting circle in which each working is made.

The craft is kept under `craft/` in escapewheel.org's public repository.
The operator decided this on 9 December 2026, superseding their decision of
8 December that it was kept privately: the Escape Wheel is self-contained,
and each published commit names the rules that checked it.

## A working

A statement of intent is formulated and locked. The same bare line
begins the build. Its mark is rendered twice, in a face on the watch
and in a song. When the validated face and its rule check out, the
act gathers the face and completes the working's placement in the
Wheel's graph, whose ground the formulation found. It saves the
placement in `entry/placement.toml` and gives it with the ready parts.
The face alone decides when the working is `built`. A kept song can
arrive before or after the face. Once both stand, the song and its lyrics
go to the operator's phone, within the circle, by step 4 of
`circle-closing`. A request to send or repeat the song calls for that
step alone.

The operator wears the face and notes what the wear brings, asking,
when they want, what something is. An interview follows the wear and
writes the private and public Field notes, which finish the entry for
escapewheel.org. Each act is a circle in `sigil-workings`, where the
working's folder holds everything the circle makes.

## The skills

Each skill is a directory under `skills/` in the
[Agent Skills](https://agentskills.io) format.

The craft:

| Skill | Its act |
| --- | --- |
| `archetypal-correspondences` | formulates the statement, from the archetype to the locked `THIS MY WISH`, and writes the entry's first three sections |
| `archetypal-invocation` | holds what a formulation, a build, and its renderers share, reduces the locked statement to its mark, gathers both renderings, places the working in the graph, and reads the wear back |
| `pujie-sigils` | the face's renderer: builds the face on the watch through Pujie, and writes its notes and its entry's Morphology and Reflections |
| `suno-sigils` | the song's renderer: renders the statement as a song through Suno, keeps its audio, and writes its notes and its entry's Song and Sonic Transmutation |

The circle:

| Skill | Its act |
| --- | --- |
| `circle-opening` | opens a circle: finds the working and the act, and loads what the act needs |
| `circle-closing` | writes what the circle made, including `formulation-insights.md` from a thread returned at the lock, records a wear's close where needed, logs the circle, commits and pushes, and sends a newly ready song whose send still waits; its step 4 is the send to the operator's phone |
| `working-note` | keeps one observation from the wear, as the operator said it |
| `wear-interview` | gathers, after the wear, what its Field notes still lack, and records the wear's close |
| `field-notes` | writes the private and the public Field notes, as the interview's second half, and a published working's again; records the wear's close where nothing has |
| `field-notes-voice` | words the public Field notes from the operator's own speech, in the site's voice, and holds back what they would not have public |

## The circle's quota

Each circle logs what it cost of the Antigravity account's quota, so that
the operator can follow it as the craft changes: they asked for it on 19
December 2026, when the first build on Gemini 4 Carbon could not be costed,
since the city's own Antigravity work draws on the same quota.

`tools/circle-meter` takes the readings. `circle-opening` runs
`circle-meter open`, which reads agy's `/usage`, a reading that starts no
turn and spends no quota, and keeps it in sigil-workings' git directory.
`circle-closing` runs `circle-meter close` on the casting's `circles.md`,
which takes the closing's reading and adds four lines to the entry the
closing just wrote:

```markdown
- Model: Gemini Carbon (High)
- Quota open: 2026-12-19T10:29:12Z; Gemini weekly 72.8% used, resets 2026-12-22T04:42Z; Gemini 5h 5.0% used, resets 2026-12-19T13:05Z; Claude and GPT weekly 50.0% used, resets 2026-12-25T14:22Z; Claude and GPT 5h 0.0% used, not begun
- Quota close: 2026-12-19T11:40:03Z; Gemini weekly 88.0% used, resets 2026-12-22T04:42Z; Gemini 5h 66.0% used, resets 2026-12-19T13:05Z; Claude and GPT weekly 50.0% used, resets 2026-12-25T14:22Z; Claude and GPT 5h 0.0% used, not begun
- Quota cost: Gemini weekly 15.2 points; Gemini 5h 61.0 points; Claude and GPT weekly 0.0 points; Claude and GPT 5h 0.0 points
```

- Each reading holds the weekly and five-hour windows of both of
  Antigravity's groups, "Gemini Models" and "Claude and GPT models": the
  percent used, its reset, and the moment read. The cost is the closing's
  percent used less the opening's, in points. Where a window reset during
  the circle, the cost is `at least` what the readings show, since one of
  the two windows' use falls outside them, and so for a window that could
  have begun and ended within a long circle.
- The meter serves one of two snapshots about 0.6 points apart, so a
  reading takes up to three reads and keeps each window's least used, of
  its newest window.
- The model is the one agy has saved in its settings, on which a circle
  started as `agy --project sigil-workings` runs; an orchestrator is given
  with its planner and executor, or `agy's default` for one the settings
  leave unsaved. Where it changed during the circle, the line gives both.
  It is read at the opening and the closing alone, so a model chosen and
  put back between them is not seen.
- An opening reading that no closing used, as a send alone leaves, is set
  aside by the next opening, so that no circle takes another's.
- A read that fails or waits out its 30 seconds never stops a circle: the
  reading stands as missing, with the reason, and the cost as unknown. A
  read that timed out is not tried again.
- The city's other uses of the quota fall in the same windows, so a cost
  holds whatever else ran during the circle.

`circle-meter list` reads the logs back, one row per circle, with each
window's cost: run in sigil-workings' root, it reads every casting's
`circles.md`; given a casting's folder, that casting's alone. `--json`
gives every reading in full. From a checkout of this repository, give it
the `workings` folder of a checkout of sigil-workings. Its test is
`tools/test_circle_meter.py`, which `bin/check` runs.

## The site's voice

`voice/voice.md` is the reference for the voice of escapewheel.org, and
`voice/voice-passages.md` its companion of made-up model passages: the one
copy of each. Every skill that writes for the site reads them here, and a
circle reads them from its checkout of this repository, at
`.agents/escapewheel.org/craft/voice/`. The site's repository holds them
under `craft/voice/`; the site serves neither.

## The site's glossary

`glossary/glossary-pass/SKILL.md` is the glossary pass, the procedure that
writes escapewheel.org's glossary, with the decision it rests on: the one
copy, read from a checkout of this repository by the sessions that run it
on escapewheel.org. It is no skill of the circle's, so it stands outside
`skills/` and no circle loads it.

## Editing the site's prose

`voice/edit-escapewheel-prose/` is the skill for editing escapewheel.org's
public prose with its author, beside the voice it applies: the one copy. It
is no skill of the circle's either, so it too stands outside `skills/`. On
Babbie, Codex loads it from the rig's checkout of this repository, which
follows `main`, by a link at `~/.codex/skills/edit-escapewheel-prose` to that
checkout's `craft/voice/edit-escapewheel-prose/`; a change to it is a patch
here, and is live in Codex once it is merged.

## Loading the skills

On Babbie the skills reach one place: the crafting circle. `sigil-workings`
carries a checkout of escapewheel.org as a submodule at
`.agents/escapewheel.org` and links each skill under its `craft/skills/`
into its own `.agents/skills`, so a session of Antigravity started there
has them and no other session on the host does. Do not link or install them
anywhere global on Babbie. A circle's opening brings the submodule to this
repository's `main`, so a change here is live in the next circle.

The craft also describes itself as one plugin, `sigil-craft`, for
other harnesses and other hosts: `.claude-plugin/plugin.json` with the
marketplace in `.claude-plugin/marketplace.json`, `.codex-plugin/plugin.json`,
and `gemini-extension.json`, each relative to this directory.

## Source

The craft's source is `craft/` of escapewheel.org, on Radicle at
`rad:z3qzBQqJpzAQnQ1NRfUXxUT7eXNb6`. It is changed by a patch to this
repository's `main`, by this repository's delivery, merged outside the
crafting circle's hours.

The dated documents under `craft/docs/` came with identifiers withheld
where the reading withheld any, and those the reading held back are kept
in the craft's private archive.

## Further

[docs/workflows.md](docs/workflows.md) maps each act of the circle to the
skills that act in it. [AGENTS.md](AGENTS.md) holds the rules for changing a
skill.
