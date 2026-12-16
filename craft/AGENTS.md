# sigil-craft

The craft of the Wheel's archetypal invocation: ten skills at
`craft/skills/<name>/SKILL.md`. Four are the craft (`archetypal-invocation`,
`archetypal-correspondences`, `pujie-sigils`, `suno-sigils`), and six are
the crafting circle (`circle-opening`, `circle-closing`, `working-note`,
`wear-interview`, `field-notes`, `field-notes-voice`). A circle reads them
and never writes them; the city changes them.

- The craft is `craft/` of escapewheel.org. The section "Everything
  committed is public" in that repository's root `AGENTS.md` holds here.
- A skill is changed by a patch to this repository's `main`, by this
  repository's delivery, and the change is done once its patch is merged.
  A patch that changes the craft is merged outside the crafting circle's
  hours; the circle reads it from `.agents/escapewheel.org`.
- A commit message says what changed in the craft and why, in words that
  hold nothing private, since a message can be quoted anywhere.
- A skill's `name` in its frontmatter is its directory's name. Its
  `description` says what the skill is for and what calls it, such as a
  phrase that begins a prompt, since a harness reads only the description to
  decide when to load the skill.
- A file a skill draws on is in its `references/` directory and is named in
  its text by that path. The skills name each other by name.
- The skills are written in American English.
- A skill never names the operator's own record. The Wheel's Architecture
  is read from `escapewheel.org`, and a working's notes are written in its
  folder in `sigil-workings`.

Checks: `python3 craft/bin/check`, run from the repository's root; it
needs Python 3 and git. It tests the tracked tree against what of the rules
above, the README and
`.gitignore` a program can read: each skill's frontmatter and that it parses
as YAML, its `references/` named and present, every skill named here, in the
README and in `craft/docs/workflows.md`, the plugin manifests, that the documents'
relative links reach a file or directory, British spellings in the skills from
a list, the letter wheel as the skills print it (its table, the formula's
clause, and the ring's stations), and nothing tracked from a session's own
folders.

## The test for any change to a skill

- **What the skills are.** The craft of the Wheel's archetypal invocation:
  single archetypal marks, for the Wheel only. A working of another kind
  gets a craft of its own when it comes, so no room is kept for one here.
- **What a line must do to stay.** It changes one of the circle's own
  acts: orienting to the published Wheel, formulating and locking the
  wish, reducing it to a mark, building and delivering the face, casting
  the song, keeping its audio, composing and delivering the cognitive
  instructions, placing the working in the Wheel's graph, sending the
  ready parts to the operator's phone, tagging and writing the notes and
  the entry, interviewing, and reading
  the wear back. The line is drawn by actor, not by word. Doctrine that
  tells the practitioner how to conduct a rite or manage their own
  attention goes. Mechanics built into the wish, the face or the song
  stay, though they share that vocabulary: a kinetic loop by which
  checking the time charges, an ambient release on wake and sleep, a mark
  transmuted so a glance does not wake the censor, the polarity of a
  parting operation. So does doctrine that is the reason for a craft
  decision, stated beside it. Without this test, a skill fills again with
  what the circle never does.
- **One home for each rule.** A rule is stated once, across the skills,
  their references, this repository's documents, and the circle's charter
  in `sigil-workings`, and is pointed to everywhere else. The homes: the
  statement's form, in `archetypal-correspondences`; the rule of one sigil,
  the mark and what a rendering's rule must be, the working's place on the
  Wheel and the tagging rules, in `archetypal-invocation`; the entry's
  common rules, in `archetypal-invocation`'s
  `references/site_entry_standard.md`;
  the site's voice, in this repository's `craft/voice/voice.md`, its one copy,
  which a circle reads from its checkout of this repository, at
  `.agents/escapewheel.org/craft/voice/voice.md`, and of which a skill names
  a clause and says what its act does with it, and restates none; its companion of
  model passages, `craft/voice/voice-passages.md`, is read with it and restated
  nowhere;
  the act of voicing the Field notes and its filter, in
  `field-notes-voice`, with its book;
  and each section's own rule, in the
  skill that writes it (see `craft/docs/workflows.md`). The rule for
  composing and saving cognitive instructions is in
  `archetypal-invocation`'s `references/cognitive-instructions.md`.
  The rule for placing a working, from reading the graph to saving its
  placement, is in `archetypal-invocation`'s `references/placement.md`.
  Two copies of a rule drift apart, and a model follows whichever it
  reads.
- **A skill encourages.** Each line names the act or the quality it means
  to call up, and a line that would forbid an act states the quality
  wanted in its place: in magic, as in hypnotism, there are really no
  negatives (the operator's decision of 8 December 2026). A guard on one
  of the operator's decisions, the notes' privacy, no claim of cause or of
  medicine, or the care for the people whose traditions the craft borrows
  from, keeps the whole of its line in the positive form, as firmly as
  before.
- **No rule against what would not be done anyway.** Neither is there a
  rule that exists only because of the road taken to it. Such a rule goes,
  and nothing is said in its place. A guardrail against a mistake the
  model, the Pujie bridge, Suno, or the watch-face format will make again
  stays.
  A rule against a mistake nobody makes teaches the mistake.
- **The map moves with the skills.** A change to a skill's trigger, or to
  what it writes, changes `craft/docs/workflows.md` in the same commit.
- **The book is the voice's standing test.** A change to
  `field-notes-voice`, or to the reference's section on the Field notes,
  renders the book again, as `craft/docs/evidence/field-notes-voice/README.md`
  says, before its patch.
