# The craft

The [style atlas](skills/pujie-sigils/references/style_atlas.md) gives
recipes for watch faces drawn from 47 traditions of clocks and watches.
The [sound atlas](skills/suno-sigils/references/sound_atlas.md) gives
recipes for songs in 40 musical grammars. Each atlas stands on its own.
A designer or an agent can read and adapt either, with or without a
*sigil*, a mark made from the letters of a wish.

## The style atlas

In the ship's watch, № 6 in the atlas, the sand runs through the glass
in half an hour. At each turn of the glass the bell is struck. Eight
bells mark the end of the four-hour watch.

The recipe for Pujie, the watch-face design app, draws the two bulbs
of the glass. Each cuts a rectangle of sand to the shape of the bulb.
As the upper rectangle shrinks, the lower one grows. A fine line draws
the falling thread of sand. Eight circles down the side of the dial
count the bells.

The atlas runs in eight parts from time told by shadow, water, fire,
and sand to the digital watch. Five choices vary independently in a
face. They are the tradition that gives the dial its forms, the
arrangement of time on the dial, the surface and its light and dark,
the density and temper of the design, and the way it carries the mark.
Five standards of craft and twelve ways of working in Watch Face Format,
the watch's own language for drawing a face, follow the recipes.

The atlas borrows a tradition's forms and ornament. Sacred scripts
and texts stay in sacred use, and deities, sacred figures, and named
sacred diagrams stay with their traditions.

Building from the recipes takes Pujie. An agent building a face needs
Pujie's Model Context Protocol (MCP) connection, through which it
operates the app, a phone with AI assistants enabled in Pujie, and a
Wear OS watch. The last section of [Pujie Sigils](skills/pujie-sigils/SKILL.md)
records the limits of the hardware, the connection, and Watch Face
Format.

## The sound atlas

In a sea shanty, one of the work songs in the atlas, the leader
varies the call. The crew sings the same answer each time. The pull
falls on the answer.

The atlas groups 40 musical grammars in six families by the place of
the voice in the music. Each grammar gives the form of a song, how it
may unfold and end, and a recipe for Suno, the app that generates the
music. Each recipe is a hypothesis. A flag marks a point to listen
for. In the work song the crew's answer stands in parentheses after
each line. The atlas has only one report of how Suno reads those
parentheses.

Generating a song takes a Suno account. The advanced controls in the
recipes need a plan that grants them. [Suno Sigils](skills/suno-sigils/SKILL.md)
gives the listening tests by which a recording is kept.

## A working

On [the Wheel](https://escapewheel.org/wheel/), a *working* begins
with a statement of intent, a wish in one line without a verb. The
operator, pentaxis93, made the Wheel and decides for it. Each act
of the working takes place in a *crafting circle*, a session in
which the operator and the agents work together.

The circle formulates the statement and locks it, fixing its words.
The bare line, given again, begins the build. Its letters, reduced
by a rule, give the mark. Two agents render the same mark independently,
one as a watch face and the other as a song. The craft calls this
*archetypal invocation*, the calling of a force into oneself by a
face worn and a song sung.

The Wheel's graph links pages that share a term or a lens. The circle begins
placing the working in that graph as it formulates the wish. Once
the validated face and the rule by which it carries the mark check
out, the circle gathers the face, completes the placement, saves it
in `entry/placement.toml`, and passes it on with the parts that are
ready.

The face alone decides when a working made with one is `built`. The recording
chosen for the song may be kept before or after the face is ready.
Once both are ready, step 4 of `circle-closing` sends the song and its
lyrics to the operator's phone within the circle. A request to send
the song or send it again calls for that step alone.

A song may also be cast later for a face that was closed without one. It
is then a working of its own that answers the face. It takes over the
face's wish, and it is made from that wish and from what wearing the face
showed. The operator wears the face again with the song, and the song has
its own notes and its own entry. The closed working stays as it is.

The operator wears the face, notes what the wear brings, and may ask
the circle what an observation means. An interview follows the wear.
Its second half gives the private and public Field notes and finishes
the *entry*, the working's page on escapewheel.org.

## The skills

The ten skills are best read and adapted for use outside the circle.
Running them as written takes access to private working folders, a
Git submodule, and private tools. The [map of the circle](docs/workflows.md)
gives the skills, files, and order of work for each act.

Each skill has a directory under [`skills/`](skills/) in the
[Agent Skills](https://agentskills.io) format.

### The craft

| Skill | Its act |
| --- | --- |
| `archetypal-correspondences` | [Formulates the wish](skills/archetypal-correspondences/SKILL.md) from the archetype, the state the working names, to the locked statement beginning `THIS MY WISH`, and writes the entry's first three sections. |
| `archetypal-invocation` | [Holds the rules](skills/archetypal-invocation/SKILL.md) the formulation, the build, and the two rendering agents share. It reduces the locked statement to its mark, gathers both renderings, or the one song of a working that answers a closed face, places the working in the graph, and reads the wear back when asked. |
| `pujie-sigils` | [Builds the face](skills/pujie-sigils/SKILL.md) in Pujie's phone app, from which the operator sends it to the watch, and writes the face's notes, the entry's Morphology (the account of its making), and its Reflections where the craft changed. |
| `suno-sigils` | [Renders the statement as a song](skills/suno-sigils/SKILL.md) through Suno, keeps the audio, and writes the song's notes and the entry's Song and Sonic Transmutation (the song's part of the Morphology). |

### The circle

| Skill | Its act |
| --- | --- |
| `circle-opening` | [Opens the circle](skills/circle-opening/SKILL.md), finds the working and the act, names the next casting by the vāyus-first rule, and loads what the act needs. |
| `circle-closing` | [Writes what the circle made](skills/circle-closing/SKILL.md), including `formulation-insights.md` from a thread returned at the lock. It records the close of the wear where needed, logs the circle, commits and pushes, and sends a newly ready song if the send still waits. Step 4 is the send to the operator's phone. A formulation that closes with no lock leaves its insights in the circle's research instead. |
| `working-note` | [Keeps one observation](skills/working-note/SKILL.md) from the wear as the operator said it. |
| `wear-interview` | [Gathers what the Field notes still lack](skills/wear-interview/SKILL.md) after the wear and records its close. |
| `field-notes` | [Writes the private and public Field notes](skills/field-notes/SKILL.md) in the interview's second half and writes a published working's public notes anew. It records the close of the wear where it is still unrecorded. |
| `field-notes-voice` | [Words the public Field notes](skills/field-notes-voice/SKILL.md) in the site's voice from the operator's own speech, holding back what the operator would keep private. |

## The site's voice

The [voice reference](voice/voice.md) gives each rule of the site's
prose with its reason and a sentence on either side of the rule. Its
[companion](voice/voice-passages.md) sets made-up passages side by
side at the length of an entry's sections. `site check` reads the rules
it can test from the reference itself.

The repository keeps the one copy of each under `craft/voice/`. Every
skill that writes for the site reads both here. A circle reads them
at `.agents/escapewheel.org/craft/voice/` in its checkout. The site
serves neither.

## The site's glossary

The [glossary pass](glossary/glossary-pass/SKILL.md) is the procedure
that writes the site's glossary. A definition rests on a source in
the term's own lineage. In finding it, the pass reads the shelves of the
Wheel's library before it searches. A second reader checks the definition
against that source.
The pass checks which words on the rendered page now link to the
definition.

The procedure and the decision it rests on have one copy here.
Sessions that run `glossary-pass` on escapewheel.org read it from a
checkout of this repository. It uses the site's glossary and the
`site` program. It stands outside `skills/` and no circle loads it.

## Editing the site's prose

[`edit-escapewheel-prose`](voice/edit-escapewheel-prose/SKILL.md)
is the skill for editing the site's public prose with its author.
It draws on the site's revisions. Its one copy stands beside the
voice it applies, outside `skills/`. Like the glossary pass, it can
be adapted independently of the circle.

Babbie is the maintainer's main computer. Each repository the
maintainer's agent sessions work in is a *rig*, with a checkout on
Babbie. Codex, OpenAI's agent harness, loads the editor from this
rig's checkout, which follows `main`. A link at
`~/.codex/skills/edit-escapewheel-prose` points to its
`craft/voice/edit-escapewheel-prose/`. A change to the skill is a
patch here and is live in Codex once merged.

## The circle's machinery

The circle runs on Babbie in Antigravity, Google's agent harness,
in the private repository `sigil-workings`. Each *casting* of a
station counts as a working in its own right. Its circles keep what
they make in that working's folder.

The agents use a private tool to read the Wheel. The song's agent
uses a paid Suno plan, Suno's MCP tools, and a private service that
keeps the recording and sends it to the operator's phone.

### Loading the skills

The circle uses a checkout of this repository as a Git submodule
at `.agents/escapewheel.org`. A link for each skill under its
`craft/skills/` goes in the project's `.agents/skills/`. Only
Antigravity sessions started there have the ten skills. On Babbie
the skills are the circle's alone, with no global links or
installations. The opening brings the submodule to this repository's
`main`, so a change here is live in the next circle.

### The plugin manifests

For other harnesses and hosts the manifests describe the whole
circle as one plugin, `sigil-craft`. It covers the ten skills under
`skills/`. The glossary pass and the prose editor stand outside it.

- Claude has [a plugin manifest](.claude-plugin/plugin.json) and
  [a marketplace listing](.claude-plugin/marketplace.json).
- Codex has [a plugin manifest](.codex-plugin/plugin.json).
- Gemini has [an extension manifest](gemini-extension.json).

These paths are relative to `craft/`. Whether a harness installs the
plugin from the manifests in this subdirectory has not been
established.

### The circle's quota

The maintainer runs Gas City, a system for coordinating agents, on
Babbie. The *city*, the sessions it runs, draws on the same Antigravity
quota as the circle. On 19 December 2026 the operator asked for a
record of each circle's cost so that they could follow it as the craft
changed. The cost of the first build on Gemini 4 Carbon could not be
told apart from the city's other use.

[`tools/circle-meter`](tools/circle-meter) takes the readings.
`circle-opening` runs `circle-meter open`, which reads `/usage` in
`agy`, Antigravity's command-line program. The reading starts no turn
and spends no quota. It stays in the project's Git directory until
the closing takes it up. `circle-closing` runs `circle-meter close`
on the casting's `circles.md`. It takes the closing reading and adds
four lines to the entry the closing just wrote.

```markdown
- Model: Gemini Carbon (High)
- Quota open: 2026-12-19T10:29:12Z; Gemini weekly 72.8% used, resets 2026-12-22T04:42Z; Gemini 5h 5.0% used, resets 2026-12-19T13:05Z; Claude and GPT weekly 50.0% used, resets 2026-12-25T14:22Z; Claude and GPT 5h 0.0% used, not begun
- Quota close: 2026-12-19T11:40:03Z; Gemini weekly 88.0% used, resets 2026-12-22T04:42Z; Gemini 5h 66.0% used, resets 2026-12-19T13:05Z; Claude and GPT weekly 50.0% used, resets 2026-12-25T14:22Z; Claude and GPT 5h 0.0% used, not begun
- Quota cost: Gemini weekly 15.2 points; Gemini 5h 61.0 points; Claude and GPT weekly 0.0 points; Claude and GPT 5h 0.0 points
```

- Each reading gives the moment read, the percent used, and the
  reset time for the weekly and five-hour windows of both groups,
  “Gemini Models” and “Claude and GPT models.” The cost in percentage
  points is the closing reading less the opening reading. Where a
  window reset during the circle, part of the use falls outside the
  readings. The cost is then `at least` what they show. The same holds
  for a window that could have begun and ended within a long circle.
- Antigravity's `/usage` serves one of two snapshots about 0.6 points
  apart. `circle-meter` takes up to three reads and keeps the lowest
  use it finds for the newest window of each kind.
- The model is the one `agy` has saved in its settings, on which a
  circle started as `agy --project sigil-workings` runs. The line
  gives an orchestrator with its planner and executor, or
  `agy's default` for one the settings leave unsaved. Where the model
  changed, the line gives both. The meter reads the model at opening
  and closing alone. A change made and undone between them goes unseen.
- The next opening sets aside an opening reading that no closing
  used, as a send alone leaves, so no circle takes another's reading.
- A failed read or one that waits out its 30 seconds never stops the
  circle. A missing reading stands with its reason and the cost as
  unknown. A read that timed out is never tried again.
- The cost includes whatever other work the city did on the same
  quota during the circle.

`circle-meter list` reads the logs back, one row per circle, with
each window's cost. From the root of `sigil-workings` it reads every
casting's `circles.md`. Given a casting's folder, it reads that
casting's log alone. From a checkout of this repository it takes
the path to the `workings` folder of a checkout of `sigil-workings`.
`--json` gives every reading in full. The repository's `bin/check`
runs the meter's [test](tools/test_circle_meter.py).

## Source

The craft is kept under `craft/` in escapewheel.org's public
repository on Radicle at `rad:z3qzBQqJpzAQnQ1NRfUXxUT7eXNb6`.

On 8 December 2026 the operator decided to keep the craft private.
The site was to earn its readers' trust by following its craft
consistently over time. On 9 December 2026 the operator superseded
that decision and placed the craft in this public repository so
that the Escape Wheel would be self-contained and each published
commit would name the rules that checked it.

A change to the craft follows this repository's delivery. It is a
patch to `main`, merged outside the crafting circle's hours.

The dated documents under `craft/docs/` came here with identifiers
withheld where the reading withheld them. The craft's private
archive keeps what the reading held back.

## Further

[The map of the circle](docs/workflows.md) gives each act and the
skills that take part in it. [AGENTS.md](AGENTS.md) gives the rules
for changing a skill.
