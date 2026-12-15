# How a working moves through the circle

A working's stage, in its `working.toml`: `forming` → `built` → `wearing` →
`interviewed` → `published`.

| Act | Begun by | Skills | Reads | Writes in the working's folder | Stage it leaves |
| --- | --- | --- | --- | --- | --- |
| a formulation | a statement to work on; a bare wish that is no working's locked statement; "formulate" | `archetypal-correspondences`, `archetypal-invocation` | the published Wheel, its method, glossary, and tag index, the earlier entries, and the site's voice reference and its companion; `research/`; `intent.md` | `intent.md`; at the lock, `entry/function.md`, `entry/synthesis.md`, `entry/formulation.md` | `forming` |
| a build | the bare locked wish of the working at `forming`, "build," or "the face" | `archetypal-invocation` (the act), `face-renderer` with `pujie-sigils`, and `song-renderer` with `suno-sigils` | The act reads the site's voice reference and its companion, `intent.md`, and the sources below at gathering. Each renderer takes its orientation, the voice and companion, `intent.md`, and its rendering's files. | The act writes the mark in `intent.md`, any missing sections from the lock, `face`, `tags`, `stage`, `[song]`, `[song.cover]`, and `[song.youtube]` in `working.toml`, `release/youtube.json`, and the instructions as below. Each renderer records its rule and derivation. The face's renderer writes `crafting-notes.md`, `entry/crafting.md`, and `entry/reflections.md` where the craft shifted. The song's writes `song-notes.md`, `entry/song.md`, and `entry/song-crafting.md`. | `built` when the validated face and its rule check out |
| a return to finish the instructions | a request to finish the outstanding set for an unpublished casting | `archetypal-invocation`, the act alone | as at gathering below, even after an interview | `entry/instructions.md` and its keys in `working.toml` | unchanged |
| an observation | an observation that does not ask what it is; "note", "jot" | `working-note` | nothing | `notes/<moment>.md` | `wearing` |
| a reading | an observation that asks what it is | `working-note`, `archetypal-invocation` | `intent.md`, `entry/function.md`, `entry/synthesis.md`, or the published entry; the working's line on the Wheel | `notes/<moment>.md`, then `notes/<moment>-reading.md` | `wearing` |
| an interview | "interview"; "field notes", naming no published working | `wear-interview`, then `field-notes`, which words the public text by `field-notes-voice` | the site's voice reference and its companion; `intent.md`, `notes/`, `crafting-notes.md`, `song-notes.md`, `interviews/`; of a published working, also its Field notes as they stand, and, where it has no `notes/`, `private-field-notes.md` | `interviews/<date>.md`, `private-field-notes.md`, `entry/field-notes.md`; `wear_closed` in `working.toml`, where it is missing; of a published working, `interviews/<date>.md` and `entry/field-notes.md` alone | `interviewed`, the wear closed; unchanged where the working is published |
| the re-pass | "field notes" naming a published working; the re-pass named | `field-notes`, with `field-notes-voice`; `wear-interview` where the operator asks for an interview within it | the site's voice reference and its companion; `intent.md`, `crafting-notes.md`, `song-notes.md`; `notes/` and `interviews/`, or, where the folder has no `notes/`, `private-field-notes.md` with `interviews/` | `entry/field-notes.md`; `interviews/<date>.md`, where the operator adds to the wear, or releases what was held back, at the showing | unchanged |
| a request about a song | a request to cast a working's song that waits, to keep its audio, to keep its cover and gather its package, or to cast it anew; of these requests, only keeping the cover and gathering the package is admitted on a published working | `archetypal-invocation` (the act); then `song-renderer` alone, with `suno-sigils` | as a build's song's renderer; where the draft is retired, the published entry for its song's title, credit, and lyrics | `song-notes.md`; on a cast, `entry/song.md` and `entry/song-crafting.md` (the song's renderer); the mark in `intent.md`, where a song is cast on a working that has none, `[song]`, `[song.cover]`, and `[song.youtube]` in `working.toml`, and `release/youtube.json` (the act) | unchanged |
| a send | a request to send or repeat the song, instructions, or both for a named casting | `circle-closing`, step 4 alone | the keeper reads just the requested parts | nothing | unchanged |
| a published lookup | any request for a published casting's instructions, including a send | `circle-opening` | the published entry for the link to `#cognitive-instructions` or word they are still due | nothing | unchanged |
| a return | anything else, naming a working | whichever the request calls for | what it calls for and the state below | what it calls for | unchanged |

`published` is set by the city's entry routine, which carries `entry/` to
escapewheel.org.

**The opening.** `circle-opening` begins every circle: it brings the
repository and the craft current, finds the working and the act, and seals
what an earlier circle left unsealed. Then it loads the act's skills and
files, and for a formulation it orients the circle in the published
Wheel. A build's renderers orient themselves, each in its own context.
Resolve an ambiguous casting first. A combined request for published
work keeps the usual song act alongside the lookup. A lookup or send
alone ends with the answer. For an unpublished casting, compare the
commits that saved the parts with the logged close, even on a clean
checkout.

**The research.** A formulation also reads `research/`, the circle's
research into the Wheel's structure, and adds to it, by
`archetypal-invocation`.

**The instructions.** At gathering and on every return the act checks
`working.toml` against any `entry/instructions.md` for state. At the first
successful gathering of the face it sets `instructions` to `pending`.
To write or finish the set it takes only the locked line from `intent.md`,
`entry/function.md`, `entry/synthesis.md`, `entry/formulation.md`,
`entry/crafting.md`, and the checked returns, with `entry/song.md` and
`entry/song-crafting.md` for a kept song. Following the
[rule for the instructions](../skills/archetypal-invocation/references/cognitive-instructions.md),
it saves `entry/instructions.md`, checks it, sets `instructions` to
`saved` with `instructions_written` in `working.toml`, and gives the
full text with the other ready parts. Each part can finish in its own
time.

**The closing.** `circle-closing` writes into the folder what exists
only in the conversation, brings the stage true, records
a wear the operator says closed where no interview recorded it, and logs
the circle in `circles.md`, naming outstanding parts on `Waits:`. Then
it commits and pushes the folder and sends just the newly ready song
and lyrics, instructions, or both to the operator's phone by step 4.
A push that still waits leaves the send in place.

## The entry's sections

| Section | File in `entry/` | Written by |
| --- | --- | --- |
| Cognitive instructions | `instructions.md` | `archetypal-invocation`, at gathering or on a return to finish the set |
| Function | `function.md` | `archetypal-correspondences`, at the lock |
| Synthesis | `synthesis.md` | `archetypal-correspondences`, at the lock |
| Formulation | `formulation.md` | `archetypal-correspondences`, at the lock |
| Morphology: the face's groups | `crafting.md` | `pujie-sigils`, step 7 |
| Morphology: `Sonic Transmutation` | `song-crafting.md` | `suno-sigils`, Step 7 |
| Reflections | `reflections.md` | `pujie-sigils`, step 7 |
| Song | `song.md` | `suno-sigils`, Step 7 |
| Field notes | `field-notes.md` | `field-notes-voice`, for `field-notes`, in the interview |

The rules every section shares are in `archetypal-invocation`'s
`references/site_entry_standard.md`, and the tagging rules in
`archetypal-invocation`. `archetypal-correspondences` seeds the tags,
`pujie-sigils` refines them, and the build's act writes them. The city's
entry routine sets the song's group of Morphology after the face's.

The song's *Lineage and voice* handoff names the genre or form heard in
the audited keeper when it is clear. The city reads that handoff and
the keeper's credit when it assembles the entry's short genre label.
