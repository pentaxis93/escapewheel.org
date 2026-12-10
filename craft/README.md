# sigil-craft

The craft of the Wheel's archetypal invocation, as skills: calling a force
into oneself by a worn face and a sung song, one working of the Wheel at a
time, and the
crafting circle in which every working is made.

This repository is private and stays private. Its skills are not to be public:
none of their text goes into a public repository, an issue tracker, a public
work store or mail. A public note may name this repository and a skill's name
or path, and nothing more.

## A working

A working is one station of the Wheel, made into a watch face and a song.
Its life has four acts. A statement of intent is formulated and locked. The
statement is reduced to its mark, and rendered twice in one build: built
into a face on the watch, and cast as a song. The face is worn, and the
operator notes what the wear brings, asking, when they want, what something
is. An interview follows the wear and writes the field notes, the private
and the public, which finish the working's entry for escapewheel.org.
Each act is a circle in `sigil-workings`, where
the working's folder holds everything the circle makes.

## The skills

Each skill is a directory under `skills/` in the
[Agent Skills](https://agentskills.io) format.

The craft:

| Skill | Its act |
| --- | --- |
| `archetypal-correspondences` | formulates the statement, from the archetype to the locked `THIS MY WISH`, and writes the entry's first three sections |
| `archetypal-invocation` | holds what a formulation, a build and its renderers share; performs a build's act, reducing the locked statement to its mark and gathering what its two renderers make; reads the wear back |
| `pujie-sigils` | the face's renderer: builds the face on the watch through Pujie, and writes its notes and its entry's Morphology and Reflections |
| `suno-sigils` | the song's renderer: renders the statement as a song through Suno, keeps its audio, and writes its notes and its entry's Song and Sonic Transmutation |

The circle:

| Skill | Its act |
| --- | --- |
| `circle-opening` | opens a circle: finds the working and the act, and loads what the act needs |
| `circle-closing` | closes it: writes what the circle made, records a wear's close where no interview did, logs it, commits and pushes |
| `working-note` | keeps one observation from the wear, as the operator said it |
| `wear-interview` | gathers, after the wear, what its Field notes still lack, and records the wear's close |
| `field-notes` | writes the private and the public Field notes, as the interview's second half, and a published working's again; records the wear's close where nothing has |
| `field-notes-voice` | words the public Field notes from the operator's own speech, in the site's voice, and holds back what they would not have public |

## The site's voice

`voice/voice.md` is the reference for the voice of escapewheel.org, and
`voice/voice-passages.md` its companion of made-up model passages: the one
copy of each. Every skill that writes for the site reads them here, and a
circle reads them from its checkout of this repository, at
`.agents/craft/voice/`. The site neither serves them nor holds them, since
the craft is private (the operator's decision of 8 December 2026).

## The site's glossary

`glossary/glossary-pass/SKILL.md` is the glossary pass, the procedure that
writes escapewheel.org's glossary, with the decision it rests on: the one
copy, read from a checkout of this repository by the sessions that run it
on escapewheel.org. It is no skill of the circle's, so it stands outside
`skills/` and no circle loads it.

## Loading the skills

On Babbie the skills reach one place: the crafting circle. `sigil-workings`
carries this repository as a submodule at `.agents/craft` and links each
skill into its own `.agents/skills`, so a session of Antigravity started
there has them and no other session on the host does. Do not link or
install them anywhere global on Babbie. A circle's opening brings the
submodule to this repository's `main`, so a change here is live in the next
circle.

The repository also describes itself as one plugin, `sigil-craft`, for
other harnesses and other hosts: `.claude-plugin/plugin.json` with the
marketplace in `.claude-plugin/marketplace.json`, `.codex-plugin/plugin.json`,
and `gemini-extension.json`. Fetching a private repository needs git
credentials for GitHub; on Babbie, `gh` provides them.

## Source

This repository's source is on Radicle, at
`rad:z3Sog9utKVCh7LtJbeexN6qzijvgL`, and is private. GitHub holds a
read-only mirror of its main branch at
<https://github.com/pentaxis93/sigil-craft>, which the hosted Gemini app
and `sigil-workings` read. GitHub is not the forge this repository is
developed with: it takes no issues or pull requests.

## Further

[docs/workflows.md](docs/workflows.md) maps each act of the circle to the
skills that act in it. [AGENTS.md](AGENTS.md) holds the rules for changing a
skill.
