# Placement

The placement is what this working states, by the glossary's terms and the
Wheel's lenses, as claims, with the phrase that introduces it. Through what
its claims name, the working meets every other destination that shares a
term or a lens. The working's place on the Wheel, its station's number,
track, and neighbors, comes from the published Wheel. The placement is the
circle's to find. Its ground is found in the formulation, while the wish is
shaped, and it is completed at the build's gathering from the finished forms.

## Read the graph

From the root of `sigil-workings`, use Bash to read the graph.

```bash
(cd .agents/escapewheel.org && tail -v -n +1 -- entries/*/entry.toml site/wheel/[0-9]*-*.toml site/copy/philosophy.toml)
tail -v -n +1 -- workings/*/entry/placement.toml
(cd .agents/escapewheel.org && tail -v -n +1 -- site/glossary.toml site/lenses.toml)
```

The first prints, whole, the files that hold every destination of
escapewheel.org. Each working is an `entries/<entry>/entry.toml`, with its
`thread`, `name`, and `line`. Each domain is a file under `site/wheel/`,
with its `name` and its `line`, or its `theme` where it has no line. Its
passes are its `[[pass]]` tables, each with its `name` and, where it has
them, its `tradition` and `operations`. A pass's stations are its
`[[pass.station]]` tables in the Map's order, each with its `name`, its
`track` where the Wheel has read one, its `caption` and `line`, and the
`faces` cast there. A station's slug is its
`slug`, or, where it gives none, its name in lowercase kebab case with
diacritics dropped. Each Philosophy essay is a table of
`site/copy/philosophy.toml`, with its `line`. Any of them can carry claims:
`[[claim]]` in a working's or a domain's file, `[[pass.station.claim]]`
under a station, and `[["<id>".claim]]` for an essay. The second prints the
placement so far of each working here that has one. A working's placement
retires when it is published. The third prints the glossary and the lenses
whole: each term with its `name`, its `lineage` or `own = true`, its
definition, and its `[[term.claim]]` records with the lenses each names, and
each lens with its `kind` and `line`. Hold all three whole. An empty match
for the second command means the workings have yet to yield any placements.
Where a read fails otherwise, say so in one line, carry the placement to the
closing's `Waits:` line, and go on with the act.

## What a claim says

A claim is one statement the working makes, or one touchstone of it, under
its stance: `takes`, `extends`, `sets-aside`, or `figures`.
`.agents/escapewheel.org/docs/site.md` gives under "Claims" what each states
and rests on, and how one is drafted. Write a `sets-aside` claim where a
section the entry shows refuses or distinguishes itself from the term or the
comparison.

A term earns its place in a claim when this working develops, embodies, or
depends on it, and it is written by its canonical `name` as the glossary
gives it. Take the terms the wish and its reading stand on, such as the
operation the working performs, the state it names, or the scheme it works
within. A term the working names on the way to its own point belongs to the
prose that names it. In Unison, the synthesis discusses the vāyus in order to
reach beyond them: that is a `sets-aside` claim, and the terms it reaches are
the ones it takes and extends.

The shared method and the Wheel's own structure, the sigil, the letter
wheel, the braid, its three tracks, and the transmutations, are the
ground every working stands on alike. Such a term joins this working's
claims where this working develops it in particular, where the wish works on
that term itself.

Read the wish and the account of the operation with the proposed idea taken
away. Keep it where the wish would lose something it works on or the
operation would lose a part of how it works. Keep the scheme that gives the
operation its meaning, even where one line carries that reading. Give
parallel accounts and signs of the operation taking hold to the prose or the
touchstones. A state or a mechanism is named in a claim when this working
gives it a job in the operation specific to this wish.

A term the glossary lacks (`concept`), a lens the file lacks (`lens`), and a
member of a family that needs a term of its own (`split`) are candidates,
each named in plain words for the city's glossary pass to take up. The pass
is where terms and lenses are written.

## Find the ground, in the formulation

After the orientation's reading of the Wheel, read the graph.

1. List the terms the working could stand on, from the wish, the reading,
   and the glossary.
2. Take each in turn. Keep it, with one line saying whether the working
   develops, embodies, or depends on it, the lenses of its sealed claims that
   the working takes, and which destinations name it today, or set it aside
   with why. Carry what the glossary or the lenses lack as a candidate, with
   its kind.
3. In the orientation's three to five lines, say which destinations the
   working meets and through which term or lens, as part of where it stands.
   Where no destination yet names a term it stands on, name the term and say
   that this working is the first to hold it. The lines stay as few as they
   were.
4. Let the operator's words on the place steer the formulation as their
   words on the wording do. Lock the statement as usual.
5. With the tag seed, read the kept terms' lineages beside the `lineage:`
   tags. Where they differ, weigh both again. The shared method's tags
   normally stand as a difference, since its terms join the claims only by
   the rule above. Record a difference that stands, with its reason.
6. At the lock, write the ground into `placement-notes.md` in this
   working's folder in this form.

   ```markdown
   # Placement notes

   ## Concepts

   - <canonical name>: develops | embodies | depends on. <one line of reason>. Lenses taken: <ids, or none>. Named today by: <destinations, or none yet>.

   ## Candidates

   - <concept | lens | split>: <name>: <what the working takes it to be>

   ## Set aside

   - <term>: <why>

   ## Lineage

   <each difference between the terms' lineages and the `lineage:` tags that stands, with its reason>

   ## What the operator said of the place

   <their words, as they said them>
   ```

`placement-notes.md` is this working's own record, which its formulation
writes and its build's act finishes. Each renderer keeps to its own
rendering's root.

A formulation that closes before its lock writes the notes as far as they
came, with what the operator said of the place, and the next formulation
reads them with `intent.md`. A term this working is the first to name stays
in the ground. Its edge appears when another destination names it.

## Complete it, at the gathering

At the first gathering where the validated face and its rule check out,
read the locked line from `intent.md`, `placement-notes.md`,
`entry/function.md`, `entry/synthesis.md`, `entry/formulation.md`,
`entry/crafting.md`, and the checked returns. Where a song is kept,
also read `entry/song.md` and `entry/song-crafting.md` where they stand.
Read the glossary and the lenses again by the third command above. Read the
other workings at this station, both published and unpublished. The
published are the station's `faces` in its domain's file under
`site/wheel/`, and each entry whose `answers` names one of those faces: name
each one's directory in the first command. In the second, `<station>` is the
station's slug, and the two patterns are its first casting's folder and its
later ones'. A casting whose station has no name yet has no other working at
its station to read.

```bash
(cd .agents/escapewheel.org && tail -v -n +1 -- entries/<entry>/entry.toml entries/<entry>/entry.toml)
tail -v -n +1 -- workings/<station>/entry/placement.toml workings/<station>-[0-9]*/entry/placement.toml
```

A station with no `faces`, or an empty match, means that group has yet to
yield a working at this station. Treat other read failures as above. Where
no notes stand, read the whole graph first. Weigh the terms and candidates
from the locked wish and its reading, check the lineages against the
recorded tags, and write the ground before completing it.

For a working that answers, the gathering is the first that finds its song
kept, and this list stands in place of the first paragraph's: the locked
line from `intent.md`; `placement-notes.md`, once a gathering has written
it; `entry/song.md` and `entry/song-crafting.md`; the checked return; in
the published entry of the face it answers, Function, Synthesis,
Formulation, and that entry's own `line` and any claims; and the glossary
and the lenses. Its forms are the song's, so a touchstone marked
`form = true` is drawn from the kept song and checked against it. Its own
page shows the song and the statement of intent, so its claims rest on
those, on sealed terms and cited text, and on the Wheel's own word. What
the face's sections say informs the choice of terms and stays on the face's
page. `entry/song-crafting.md` is this entry's Morphology, outside every
claim as `crafting.md` is. Its line sets it apart from the face it answers
and, where that face has a station, from the station's other workings, read
as above.

1. Read the terms again against what the face and any kept song embody. Keep
   each that the forms bear out, add one a finished form embodies, and let one
   go that the forms leave behind.
2. Write the compact line that introduces the working and sets it apart from
   the other workings at its station.
3. Write the claims the work supports, typically one to six, with the one
   that should lead first, each by the drafting rules of `docs/site.md`.
4. Write up to three touchstones as `figures` claims: short noun phrases,
   aiming at two to eight words. Mark each drawn from the face or the kept
   song `form = true`, and check it against the validated face or that song.
5. Rest each claim on what the work holds, by the same rules, in its own
   words. `crafting.md`, the field notes, and the former instructions' text
   kept in Git history stay outside every claim, in wording and in substance.
6. Name each term by its canonical `name` and each lens by its `id`. Carry
   what still stands wanted as `candidate` tables, in plain words.
7. Save `entry/placement.toml` whole, by the form below, and read it back
   against that form.
8. Finish `placement-notes.md` with what in the forms bears out each term and
   each touchstone.
9. Give the placement in full with the ready parts, with one line on what
   the working meets.

The line, each claim's text, and each candidate are site prose, written by
the voice reference the opening read, and hold the working's matter alone,
as the entry standard's privacy rule keeps it. A claim source's `cite` and
`at` are the source's own words. The line and the claims speak of the working itself:
it meets another destination through a term or a lens they share. The site
draws its station, number, and track from its own record of the Wheel.

## The file

`entry/placement.toml` holds `line`, then any number of `[[claim]]` and
`[[candidate]]` tables, and no other key.

```toml
line = "…"

[[claim]]
stance = "takes"
terms = ["…"]
lenses = ["…"]
text = "…"

[[claim]]
stance = "figures"
form = true
text = "…"

[[candidate]]
kind = "concept"
name = "…"
```

`line` stands always. Each claim takes the keys and the rules that
`.agents/escapewheel.org/docs/site.md` gives under "Destination metadata". A
candidate's `kind` is `concept`, `lens`, or `split`, and its `name` says what
is wanted in plain words. A file with no claim is whole while the judgment is
unsettled. A draft is placed once this file keeps its form. The city's entry
routine has each `takes` claim read against its terms before the entry
publishes it.

## Bring it true later

- **A later gathering** after a lift or a late return reads the placement
  again against what changed and saves it whole.
- **A song asked for in a later circle** does the same once the song is
  gathered, for an unpublished casting whose face stands, or for one that
  answers.
- **A return to place**, a request to make or repair a placement that
  waits or a word of the operator's that amends one, takes the act alone
  for a casting still in draft. It reads the notes, any `entry/placement.toml`,
  and the files of the gathering, takes the finished forms from the entry
  files, completes or amends the placement as above, and keeps the stage
  as it stands. Keep a word that amends the placement with what the
  operator said of the place in `placement-notes.md`.
- **A file of an earlier form**, one with `summary`, `concepts`, or
  `images`, is written whole in the form above, from the ground and the
  finished forms, through the same review and saving, at the next gathering,
  late song, or return to place that meets it.
- **A file that needs repair**, such as one an interrupted gathering
  left, is made whole at the next gathering or return to place. Finish
  the notes with the placement.
- **A face that waits** leaves the placement for its gathering, even
  on a return to place. Name it on the closing's `Waits:` line. For a
  working that answers, it is the song still to be kept that the placement
  waits for.
- **A published casting's placement** is the site's, and the circle
  leaves it as published.
