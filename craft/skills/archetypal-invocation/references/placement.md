# Placement

The placement is what this working is about, by the glossary's terms,
with the phrase, the summary, and the touchstones that introduce it.
Through its concepts the working meets every other destination that
names one of them. The working's place on the Wheel, its number, strand,
and neighbors, comes from the published Wheel. The placement is the
circle's to find. Its ground is found in the formulation, while the wish
is shaped, and it is completed at the build's gathering from the
finished forms.

## Read the graph

From the root of `sigil-workings`, use Bash to read the graph.

```bash
(cd .agents/escapewheel.org && tail -v -n +1 -- entries/*/entry.toml site/wheel/[0-9]*-*.toml site/copy/philosophy.toml)
tail -v -n +1 -- workings/*/entry/placement.toml
grep -E '^(name|lineage|own) = ' .agents/escapewheel.org/site/glossary.toml
```

The first prints, whole, the files that hold every destination of
escapewheel.org. Each working is an `entries/<n>-<face>/entry.toml`, with
its `number`, `name`, and `line`. Each domain is a file under
`site/wheel/`, with its `name` and its `line`, or its `theme` where it has
no line. Its stations are its `[[set.station]]` tables, each with its
`seq`, `name`, `caption`, and `line`. Each Philosophy essay is a table of
`site/copy/philosophy.toml`, with its `line`. Any of them can carry
`summary`, `concepts`, and `images`. The second prints the placement so
far of each working here that has one. A working's placement retires
when it is published. The third gives each glossary term's canonical
`name` with its `lineage`, or `own = true` for a term of the site's own.
Hold all three whole. An empty match for the second command means the
workings have yet to yield any placements. Where a read fails otherwise,
say so in one line, carry the placement to the closing's `Waits:` line,
and go on with the act.

## What earns a concept its place

A concept is a glossary term this working develops, embodies, or depends
on, written by its canonical `name` as the glossary gives it. Take
the terms the wish and its reading stand on, such as the operation the
working performs, the state it names, or the scheme it works within. A
term the working reaches beyond, sets beside itself, or names on the way
to its own point belongs to the prose that names it. In Unison, the
synthesis discusses the vāyus in order to reach beyond them, so its
concepts are the terms it reaches.

The shared method and the Wheel's own structure, the sigil, the letter
wheel, the braid, clearing and charging, and the transmutations, are the
ground every working stands on alike. Such a term joins this working's
concepts where this working develops it in particular, where the wish
works on that term itself.

Read the wish and the account of the operation with the proposed idea
taken away. Keep it where the wish would lose something it works on or
the operation would lose a part of how it works. Keep the scheme that
gives the operation its meaning, even where one line carries that
reading. Give parallel accounts and signs of the operation taking hold
to the prose or the images. A state or a mechanism joins the concepts
when this working gives it a job in the operation specific to this wish.

Take up to four concepts. The list may stay empty while the judgment is
unsettled. A term this working rests on that the glossary lacks is a
candidate. Name it in plain words for the city's glossary pass to take
up.

## Find the ground, in the formulation

After the orientation's reading of the Wheel, read the graph.

1. List the terms the working could stand on, from the wish, the reading,
   and the glossary's names.
2. Take each in turn. Keep it, with one line saying whether the working
   develops, embodies, or depends on it and which destinations name it
   today, or set it aside with why. Carry a term the working rests on as
   a candidate when the glossary lacks it.
3. In the orientation's three to five lines, say which destinations the
   working meets and through which concept, as part of where it stands.
   Where no destination yet names a concept it stands on, name the
   concept and say that this working is the first to hold it. The lines
   stay as few as they were.
4. Let the operator's words on the place steer the formulation as their
   words on the wording do. Lock the statement as usual.
5. With the tag seed, read the concepts' lineages beside the `lineage:`
   tags. Where they differ, weigh both again. The shared method's tags
   normally stand as a difference, since its terms join the concepts only
   by the rule above. Record a difference that stands, with its reason.
6. At the lock, write the ground into `placement-notes.md` in this
   working's folder in this form.

   ```markdown
   # Placement notes

   ## Concepts

   - <canonical name>: develops | embodies | depends on. <one line of reason>. Named today by: <destinations, or none yet>.

   ## Candidates

   - <term>: <what the working takes it to be>

   ## Set aside

   - <term>: <why>

   ## Lineage

   <each difference between the concepts' lineages and the `lineage:` tags that stands, with its reason>

   ## What the operator said of the place

   <their words, as they said them>
   ```

`placement-notes.md` is this working's own record, which its formulation
writes and its build's act finishes. Each renderer keeps to its own
rendering's root.

A formulation that closes before its lock writes the notes as far as they
came, with what the operator said of the place, and the next formulation
reads them with `intent.md`. A concept this working is the first to name
stays in the ground. Its edge appears when another destination names it.

## Complete it, at the gathering

At the first gathering where the validated face and its rule check out,
read the locked line from `intent.md`, `placement-notes.md`,
`entry/function.md`, `entry/synthesis.md`, `entry/formulation.md`,
`entry/crafting.md`, and the checked returns. Where a song is kept,
also read `entry/song.md` and `entry/song-crafting.md` where they stand.
Read the glossary's names again by the third command above. Read the
other workings at this station, both published and unpublished.
Substitute the station's number for `<n>` in both commands.

```bash
(cd .agents/escapewheel.org && tail -v -n +1 -- entries/<n>-*/entry.toml)
tail -v -n +1 -- workings/<n>-*/entry/placement.toml
```

An empty match here means that group has yet to yield a working at this
station. Treat other read failures as above. Where no notes stand, read
the whole graph first. Weigh the concepts and candidates from the
locked wish and its reading, check the lineages against the recorded
tags, and write the ground before completing it.

1. Read the concepts again against what the face and any kept song
   embody. Keep each that the forms bear out, add one a finished form
   embodies, and let one go that the forms leave behind.
2. Write up to three concrete images, such as a figure, a scene, or a
   mechanism of the dial. Check each against the validated face or the
   kept song.
3. Write the compact line that introduces the working and sets it apart
   from the other workings at its station.
4. Give a visitor approaching the entry a summary of one or two concrete
   sentences, 80 to 240 characters.
5. Save `entry/placement.toml` whole, by the form below, and read it back
   against that form. Carry any terms that still stand as candidates
   into `candidates` in plain words.
6. Finish `placement-notes.md` with what in the forms bears out each
   concept and each image.
7. Give the placement in full with the ready parts, with one line on what
   the working meets.

Every string in the file is site prose, written by the voice reference
the opening read, and holds the working's matter alone, as the entry
standard's privacy rule keeps it. The line and the summary speak of the
working itself. The site draws its station, number, and strand from its
own record of the Wheel.

## The file

Use only these five keys in `entry/placement.toml`.

```toml
line = "…"
summary = "…"
concepts = ["…"]
images = ["…"]
candidates = ["…"]
```

`line` and `summary` are strings, and both stand. `concepts` and `images`
are lists of strings, and both stand, empty where nothing is settled.
Include `candidates` as a list of strings where candidates stand. Each
string takes the form the site's check holds, which
`.agents/escapewheel.org/docs/site.md` gives under "Destination
metadata". Each concept is a canonical `name` from the glossary. A draft
is placed once this file keeps its form.

## Bring it true later

- **A later gathering** after a lift or a late return reads the placement
  again against what changed and saves it whole.
- **A song asked for in a later circle** does the same once the song is
  gathered, for an unpublished casting whose face stands.
- **A return to place**, a request to make or repair a placement that
  waits or a word of the operator's that amends one, takes the act alone
  for a casting still in draft. It reads the notes, any `entry/placement.toml`,
  and the files of the gathering, takes the finished forms from the entry
  files, completes or amends the placement as above, and keeps the stage
  as it stands. Keep a word that amends the placement with what the
  operator said of the place in `placement-notes.md`.
- **A file that needs repair**, such as one an interrupted gathering
  left, is made whole at the next gathering or return to place. Finish
  the notes with the placement.
- **A face that waits** leaves the placement for its gathering, even
  on a return to place. Name it on the closing's `Waits:` line.
- **A published casting's placement** is the site's, and the circle
  leaves it as published.
