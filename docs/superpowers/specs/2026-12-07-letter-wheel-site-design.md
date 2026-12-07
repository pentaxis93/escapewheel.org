# The letter wheel on the site

Date: 2026-12-07

## Intent

The site must explain the letter wheel before the first entry made by it
is published. Earlier entries keep their text and reduction. The site
adds a method link to each Engine item without rewriting an entry's files.

## Decisions and reasons

The operator's decisions of 2026-12-07, both at 04:52Z:

- Entries made under the mark name `Spare Direct, letter wheel`; earlier
  entries keep `Spare Direct`. The wording was proposed for the operator
  and is open to later correction. Reason: the names distinguish the
  transformations. With this, each method has its own section on the
  Method page, and the Engine item links to it.
- A wordless song publishes its vocalise as its lyric, the open-vowel
  lines as sent, line by line and stanza by stanza. Reason: wordless
  songs remain, and every song carries the whole wish; listening cannot
  establish the lines on which its rule rests. The accepted cost is a
  page showing vowels. This supersedes the requirement that a wordless
  song omit `song.md`; earlier entries keep their existing files.

[ADR 0022](../../adr/0022-each-method-has-a-section-and-an-entrys-engine-links-to-it.md)
records the sections and Engine links as a decision of published form.
[ADR 0018](../../adr/0018-an-entry-leads-with-its-art-and-its-text-opens-with-the-lyrics.md)
keeps its earlier decision and gains the lyric amendment.

## Published form

The Method page keeps the shared rule and the two operations once, then
Spare Direct at `#spare-direct` and The letter wheel at
`#the-letter-wheel`. Spare Direct explains counts as its own method. The
new section gives A to Z at positions 0 to 25, forward across Z to A,
and the four steps from the locked statement to the mark. The two clauses
are the formula and the whole wish, each with letters kept once in first
appearance order and paired with their positions. The mark is the two
position sequences alone.

The second operation gives each rendering a rule, joining a reading to a
carrier. Every wish position is taken in order, and the formula is carried
whole, in a stated part, or by its count. The rule fixes every value and
can be worked again from the published mark without requiring recovery of
the letters. Each Transmutation's Parametric encoding states its own rule.
A song's rule is given as made, with departures of the recording named.
Other facts of sound remain the recording's.

The lineage is told on the page in quotations from the supplied public
sources, each linked to its address: Manuscript F, the Adeptus Minor
ritual, and Agrippa II.xxii. The comparison distinguishes the rose's
attributed letters and the planetary squares from the Wheel's plain
alphabetical order. Agrippa is given no tracing procedure. No new sourced
glossary term or private saying is introduced.

The renderer inserts a Markdown link around the method's name in a
top-level Engine item, matching the longer name first. The page and feed
render it as an ordinary link. The twin keeps it and rewrites its target
to the Method twin. Glossary linking skips the label without consuming
first use. The Engine label, launch, and surrounding text retain their
normal glossary behavior. The shared mapping also checks that a named
method is supported and has its level-2 heading; unknown or authored
links fail. Missing Engine items do not become a new failure.

The glossary defines both methods as its own, links to the sections,
and updates the common reduction and rendering terms. The full new name
is one form, ahead of the shorter name. No bare `mark` or `the mark` form
is added, since those also name the site's logo. Earlier-only count terms
remain intact. The glossary pass reads the site's own definitions against
the page and public entries.

A supplied vowel lyric follows the existing lyric path through page,
twin, feed, and search, preserving lines and stanzas. Empty rendered
lyrics still fail. The voice reference admits a wordless vocalise and the
voice check admits `I 8` as a letter-position pair while retaining its
pronoun refusals.

## Verification and bounds

Tests cover both anchored sections, source destinations, each Engine link
on the page, twin, and feed, glossary first use, both method forms, unknown
Engine names and missing sections, old and new reductions in the voice
check, and vowel lyrics on every surface. Every earlier Morphology's
source is compared with the generated form, differing by its method link
alone. Existing expectations change for the Method description and llms
line, which now encompass both methods and the sigil, and for the empty-lyric
diagnostic, from words to verse. Existing wordless songs without lyric
files remain covered.

No entry source, kept face, pinned renderer, or icon changes. No commit,
patch, merge, or publication is made in this task, by the build brief.
`bin/check` is run by the hand after the build, and its output is recorded on the bead.

## Library

The need: which published books or primary texts give the lineage of the two
methods, the Golden Dawn's rose and Agrippa's planetary tables, in their own
words and with their sources, so that the Method page may quote them.

No coverage. The library holds no text on the occult, hermetic or sigil
lineages that the page quotes; the record lists the terms and books searched.
`pentaxis93-library: citations/escapewheel.org/2026-12-07-letter-wheel-site-design.md`
lists no corrections to the catalogue.

## References

- `sigil-craft: docs/superpowers/specs/2026-12-07-letter-wheel-mark-design.md`
- `sigil-craft: skills/archetypal-invocation/SKILL.md`
- `sigil-craft: skills/pujie-sigils/SKILL.md`
- `sigil-craft: skills/suno-sigils/SKILL.md`
