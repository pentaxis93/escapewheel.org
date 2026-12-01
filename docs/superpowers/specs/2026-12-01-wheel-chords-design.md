# Chords on the Wheel: design

Slug: wheel-chords
Home: escapewheel.org (`rad:z3qzBQqJpzAQnQ1NRfUXxUT7eXNb6`).

Status: written on 2026-12-01 by the hand wheel-chords, from a brainstorm in
which the liaison sat as the operator's envoy and carried two questions to
the operator; awaiting the outside review (Gemini) and the liaison's
approval.

## Intent

Until now one place of the Wheel held one watch face. The site, its checks,
and the Escape Wheel were all built on that: a place's number was also its
face's number, its entry's number, and the first part of the entry's
address.

On 1 December 2026 the operator cast a second face at No 9, where Unison
already stands, and decided that this is how the Wheel is shaped: a station
of the Wheel holds one or more faces, in the order they were cast, sounding
together as one chord, with no root and no rank among them. The operator
expects to return to other stations and add a face there, as one returns to
a textbook for a deeper understanding.

This design gives that shape one form in three places: the Wheel's model in
this repository's sources, the Escape Wheel, and the site, which shows it.
No 9 is the first chord: Unison, then Perfusion. A reader who comes to No 9
sees both faces together wherever the station stands, and reads each on its
own page.

## The operator's decisions

All are the operator's, of 1 December 2026, with the time and the reason
they gave. Where they gave none, this says so.

- **A station holds one or more faces, arranged in the order they were
  cast and sounding together as one chord, with no root and no rank among
  them (17:24Z).** No 9 holds Unison, then Perfusion. Their reason: the two
  faces at No 9 are harmonics of one station, and the order of casting is
  part of how the working is woven. "Chord" is the operator's word.
- **What the structure shows is that a station's faces are there together,
  in the order they were cast (17:20Z).** It need not show how one face
  stands to another, such as a descent of one from the other: that is one
  way of conceptualizing it.
- **This goes to a brainstorm (17:14Z).** It adds a structural
  feature to the Wheel, which the operator wants represented the right way,
  carried into the prayer wheel, and shown visually on the site so that the
  relationship is clear. Their reason: going back over stations already
  crafted is like returning to a textbook for a deeper understanding, and
  seeing the relationship helps.
- **The brainstorm is an envoy's (17:24Z),** with the liaison in the
  operator's chair, on four principles the operator agreed as stated: a
  station holds from one to several faces, added as the spirit moves; they
  are arranged in the order they were cast and sound together as one chord;
  the chord has the same shape in the Wheel's model, the prayer wheel, and
  the site; and the site shows this.
- **Perfusion is published on 2 December, and the site's changes for chords
  go live then, with it, and not before (17:31Z).** Their reason: Perfusion
  is the first face that is part of a chord.
- **If the site's changes are not ready that day, Perfusion waits for them
  (17:33Z).** It goes up only as part of the chord. The operator gave no
  reason of their own; they took the liaison's recommendation, whose reason
  was that they have said there is no rush, and that Perfusion's meaning on
  the site is being part of a chord.
- **In this change the prayer wheel carries a chord by arrangement
  (17:50Z).** The Escape Wheel's manifest follows the Wheel's order, and a
  station's faces stand on adjacent lines in casting order. Prayer Wheel
  itself takes no change now; teaching the tool a chord is a later change
  of its own, after its 0.1.0 field test, and nothing here may make that
  change harder. The operator took the liaison's recommendation, whose
  reason was that the date of 2 December holds, and that a change to a
  public tool's format, on which other keepers' wheels depend, gets a
  design of its own and not a rushed one.
- **The vocabulary (17:54Z),** as [The words](#the-words) sets it out:
  station, face, working, entry, chord, and casting; a chord's members are
  simply its faces; going back to a station is a return, and the face it
  brings a later casting. The operator took the liaison's recommendation,
  whose reason had two parts. "Face" is the site's concrete word, while
  "note" collides with the site's field notes and lab notes, "harmonic"
  names the prayer wheel's stacking, and "octave" names an interval with a
  higher and a lower, which is a rank. And "return" is the operator's own
  image, of returning to a textbook, and collides with none of pass,
  harmonic, revolution, or circuit, where "another pass" would collide
  with the Hub's passes.

Three earlier decisions bear on these:

- **One face per number (30 November 2026).** The operator decided that
  the Wheel's sequence keeps one face per number, with Unison named as
  No 9's first casting. The first decision above replaces that rule. What
  stands of the decision of 30 November: Unison keeps its page and its
  address, it is linked both ways with the other face of No 9, and it is
  never named superseded. The concern behind the replaced rule, that
  Unison's joining of two classical schemes not be presented as Vyāna's
  classical reach, is met on Unison's own page, which carries the
  correction and an erratum, and not by rank.
- **Entries are numbered in the Wheel's order from zero (24 November
  2026).** It stands; what the number belongs to is now the station.
- **The face beside the home page's door is the newest published working
  (1 December 2026).** It stands, and this design keeps it.

## The envoy's answers

These the liaison gave as the operator's envoy, each from the decisions and
principles above. What no decision or principle covers is listed apart,
under [Answered from silence](#answered-from-silence).

- **A chord is seen together and read apart.** Wherever a station stands,
  its faces are drawn live together; each face keeps its own page and its
  own notes, with the other faces of its chord beside it. A chord shown
  only as links would not show the faces sounding together, and one
  document for the whole station would read sovereign workings as sections
  of one. Nothing drawn or written between the faces reads as a relation.
- **A face bears its station's number, and no mark of its casting.**
  Casting order lives in position, wherever a station's faces are set
  down. A mark on the later faces alone would leave the first bare and
  make it the root; a mark on every face would rewrite what Unison has
  said of itself since it was published.
- **The station lists its faces.** The chord has one home, in the Wheel's
  topology, and a face carries nothing about it.
- **A face is placed by casting order, not by publication.** The two
  usually agree, but a later casting can be published before an earlier
  one's wear has closed, and the list must still read first cast first.

## What the site holds today

Checked on 2026-12-01 against `main` at `bb90f9b`:

- **One name does four jobs.** A working in `site/wheel/` has a `seq` and
  names one `face`. An entry's `number` is that `seq`, and its directory
  and address are `<number>-<face>`. The glossary defines a working as
  "one station of the Wheel". `site check` refuses two entries with one
  number and a face named by two workings.
- **Three marks follow "the highest number."** The dial's hand, the key's
  line on where the Wheel stands, and the map's one "Coming soon" are all
  placed by the entry with the highest number. The feed lists the entries
  in number order, reversed, as its newest first.
- **The feed breaks a tie with the number.** An item's time of day holds
  its entry's number as seconds, so Unison's instant is
  `2026-11-30T00:00:09Z`. A second face at one station has no place in
  that scheme.
- **The door** shows the first entry's face on `main`. The patch of the
  change link-once, open today, makes it the newest published entry: the
  latest published day, and of several on one day the highest number.
- **The Escape Wheel's manifest** lists ten prayers, one to an entry, in
  entry order, and `site check` holds it to that.
- **"Station" names something else in the sources.** There, and in the
  stylesheet, a domain's element and hour are called its station. No page
  shows the word.
- **Diaphane's entry (No 10) is not yet on `main`.** It goes up on
  1 December under the present model.
- **A later casting already has its folder.** `tools/take-entry.sh`
  accepts the name of a later casting's folder in `sigil-workings`.

## The words

One thing has one name, on the site and in the sources alike.

- **A station** is one place in the Wheel's sequence. It has the number,
  the domain, the pass, the strand, and the archetype, under its
  tradition's own name, as Vyāna. The Hub's 58 places are 58 stations. The
  Braid, and the rule that no two taxonomies of a domain stand back to
  back as near-synonyms, govern stations: a chord takes one beat of the
  Braid, however many faces it holds.
- **A face** is a watch face cast at a station. It has its name, its
  statement, its code, its release, its prayer and the prayer's hash, its
  published day, and its notes.
- **A working** is the whole act of one face, from formulation to
  publication. Each face is a working of its own. A station is no longer
  called a working.
- **An entry** is a face's page on the site.
- **A chord** is a station's faces together, in the order they were cast.
  Every station with a face has a chord; the site says the word only where
  a station holds more than one face.
- **Casting** is the act of making a face at a station, and casting order
  is the order of those acts at one station. A face cast at a station that
  already holds one is a later casting, and going back to a station to
  cast it is a return. The site shows chords and does not name the act.

A chord's members have no noun of their own: they are its faces. No face
of a chord is called a revision, a correction, a fix, or an update of
another, anywhere.

## The model and its sources

**The station.** `site/wheel/` stays the one home of the Wheel's topology.
A station is a table there with `name` and `seq`, and where it has them
`line`, `anchor`, and `faces`:

```toml
[[set.station]]
name = "Vyāna"
seq = 9
line = "Unobstructed pervasive circulation, whole-body coherence, and sustained homeostasis."
faces = ["unison", "perfusion"]
```

`seq` is the station's number in the Wheel's sequence, exactly as today.
The numbers, the passes, the strands, and every check on them are
unchanged. `faces` lists the directory names of the faces cast at the
station, first cast first. It takes the place of today's single `face`. A
face is named by one station, and once.

**The face and its entry.** A kept face is `faces/<face>/`, as now, and
the `number` its manifest records is its station's. An entry is
`entries/<number>-<face>/`, and `entry.toml` is unchanged in every field:
`number` is the `seq` of the station that lists the entry's face. Two
entries share a number only by being faces of one station.

**The chord.** It is written nowhere of its own. A station's chord is
those faces of its list that have an entry, in the list's order. A face
with no entry is not shown, drawn, linked, or counted as present, so a
chord never shows a face that is still being worn. A station with one
face is shown as every station is today.

**Joining a station.** A station gains a face's name in the change that
publishes the face's entry, and never before, so that no name reaches
these public sources ahead of its wear's close. The name is placed by
casting order: after the faces of earlier castings and before those of
later ones. The record of a casting is its working's folder in
`sigil-workings`, which the entry routine already takes from: the first
casting's folder bears the station's number and name, and a later one
adds its casting's number. The site reads no such suffix and derives no
order; the list is the record here, settled at the operator's word as
`seq` is. A face's published day need not follow casting order, and
nothing checks that it does.

**No relation.** No source has a field that says how one face of a
station stands to another.

**`sigil-workings` takes no change.** A folder there is one casting,
which is one face and one working, and its `number` is the station's.

**No 9.** `faces/perfusion/`, `entries/9-perfusion/`, and Vyāna's
`faces = ["unison", "perfusion"]`. Unison's directory, entry, number, and
address do not move.

**Two renames.** So that the words mean in the sources what they mean on
the site, a station's table and the program's type for it are named
station where they are named working today. The domain's element and
hour, which the sources and the stylesheet alone call its station, take
another name there, which the plan chooses.

## The two orders

Two orders are named, and each is used for nothing else.

**The Wheel's order** is the station's number, then casting order. It
orders the map and every ledger, a domain's page, a tag's page, the
Installation page, an entry's previous and next, the twins, `llms.txt`,
the sitemap, and the Escape Wheel's manifest. The path through No 9 runs
Thermal, Unison, Perfusion, Diaphane. Casting order is never sorted away
by name or by day.

**Publication's order** is the published day, then the station's number,
then casting order. It orders the feed, newest first, and picks the
door's face.

## What each page shows

One rule runs through every page. Wherever a station stands, its faces
stand together as one unit: in casting order by position, each at the size
every small face has there, none larger and none set apart. Nothing is
drawn or written between them but the separator the site already sets
between the items of a list. The site states no count of a chord's faces.
A station with one face is shown exactly as today, so the pages of Nos 0
to 8 and 10 do not change.

**The station's place.** A pass is set as a ledger on the map and on its
domain's page, as `/wheel/hub/#vyana`. A station's turn there holds its
faces in one row, first cast first, each a pointer's link to its own
entry. Under them stand the station's mark and name, and on the domain's
page its line. Then the number, once, and each face's name, as
`№ 9 Unison · Perfusion`; each name is the link a keyboard and a screen
reader meet. The station's name stays in line with the other names of its
column. Where a column is too narrow for the row at full size, a chord's
faces shrink together, and wrap only where they must. A domain set as
plain lists, and a group's grid of faces on the map, follow the same
rule: one unit to a station.

**A face's own page.** Its head already says where it stands (the domain,
the pass, the station), its number, its name, and the station's line.
Where the station holds more than one face, the head gains the chord,
after the line and before the day published: the label Chord, linked to
the glossary's term, over the station's faces, small and live, in casting
order, each over its name. The page's own face stands in its place among
them, drawn as the others are. It alone is no link, and it is marked as
the current page for a screen reader; that is the only mark it bears. The
others lead to their entries, so the faces of a chord are linked both
ways. The small faces carry no control of their forms. The large face and
everything below it are as now: each face keeps its own sections, tags,
code, prayer, package, card, and shared title. Two faces of a station
share the station's line, and so their shared description.

**The foot row.** Previous and next run in the Wheel's order, so
Perfusion's reads `← Unison   The Hub · Pass 1   Diaphane →`.

**Tags and search match faces, not stations.** A tag's page lists each
face that carries the tag, in the Wheel's order, each as it is listed
today. A face of a chord is not gathered there with the others, which may
not carry the tag. The chord in an entry's head is left out of the
entry's search text, as its data list is, so that a search for one face
finds that face.

**The Installation page** lists each face under its number and name, in
the Wheel's order, so No 9's two stand one after the other.

**The feed.** Each face is its own item. A face of a chord opens its
content with one line that names its station and the chord's faces, each
linked, so that a reader who meets No 9 after No 10 in a feed sees why.
Unison's item gains that line; its id and its dates do not move.

**The twins and `llms.txt`.** A domain's twin lists a station's faces
after its line, in casting order. An entry's twin gives the chord among
its facts. `llms.txt` lists the entries in the Wheel's order.

**The cards** show no chord, and **the door** shows one face.

**Links by name** work as they do: the first use on a page of a station's
name leads to the station's place, and of a face's name to its entry, so
a face's notes that name another face of its chord link to it. An entry
links neither its own station nor itself.

## The feed

The feed lists its items by publication's order, the newest first. Today
the program lists them by number, which was the same order while the
newest entry always had the highest number. On 2 December the feed reads
Perfusion, Diaphane, Unison.

An item's `<published>` and `<updated>` still come from `published`
alone, never from the time of the build. The time of day carries only the
tie. Its seconds are the station's number, as today, so every instant
already syndicated stands, Unison's `2026-11-30T00:00:09Z` among them. A
later face of a station adds its place in the station's list as
thousandths of that second, which the feed's date form (RFC 3339) allows:
the second face adds one thousandth, so Perfusion is
`2026-12-02T00:00:09.001Z`. Two faces of one station published on one day
therefore still have an order. The feed's own `<updated>` is the latest
instant.

One edge is accepted. If an earlier casting's entry goes up after a later
one's, the later face's place in the list moves by one, and with it the
fraction in its instant. Its id and its day do not move.

## The door, the dial, and "Coming soon"

Three things on the home page pointed at "the latest" and agreed, because
the newest entry always had the highest number. They now say two things.

**The door says what was cast last.** Its face is the newest published
face by publication's order: the latest published day, and on one day the
highest station, then the later casting. It shows that one face, linked
to its entry and named as link-once's patch names it. This change alters
nothing of the door's copy, its links, or its check. On 2 December it is
Perfusion.

**The dial says how far the Wheel has come.** A station is one tick, made
once it holds a face, however many it holds; the dial marks no chord and
draws no face. The hand stands on the frontier: the highest-numbered
station that holds a face. The map's one "Coming soon" stands at the
first place after the frontier. A face cast at an earlier station moves
neither. The key's two lines read "A station with a face" and "A station
still to come", and its line on where the Wheel stands names the frontier
station, linked to its place, and each face it holds, in casting order,
linked to its entry. The home page's twin says the same in its line. On
2 December the hand stays on No 10, and "Coming soon" at No 11.

## The Escape Wheel

Each face has its own prayer: the bytes of its own `watchface.xml`, under
their own hash. A chord never merges, changes, or replaces a prayer. The
grouping lives in the manifest's order and nowhere else.

The manifest follows the Wheel's order, each line under its face's name,
with one line for each face that has an entry and nothing else. A
station's faces therefore stand on adjacent lines, first cast first, and
pass on consecutive beats of a circuit. A later casting's line is placed
after its station's earlier faces, not appended: Perfusion's goes after
Unison's and before Diaphane's. Prayer Wheel's `add` appends, and its
README gives the edit of the manifest by hand as the way to reorder.

Every later prayer's number in Prayer Wheel's sense, its line's position,
moves by one when a line goes in. Nothing reads that number but the
tool's own log.

`site check` holds the manifest to this order. It asks no more of the
manifest's form than Prayer Wheel 0.1.0 itself does, so that a later
change which teaches the tool a chord is not made harder by this one.
`wheel/docs/README.md` and the recipe in `docs/site.md` say where a later
casting's line goes.

## What `site check` proves

Every rule on a station's number stands as it is: each station has a
`seq`, no two share one, and the numbers run from 0 with no gap through
the parts, their groups, and a pass's two strands.

The rules on faces become:

- each name in a station's `faces` is a face's plain name;
- no face is named twice in the Wheel, by one station or by two;
- every entry's face is named by exactly one station, and the entry's
  `number` is that station's `seq`;
- an entry's directory is its `number` and `face`, as now.

The rule that no two entries share a number goes: the rules above allow a
shared number only among the faces of one station.

The Escape Wheel's rules stand, with entry order read as the Wheel's
order. The door's check stays as link-once's patch leaves it.

## The glossary and the site's words

The glossary gains two terms of the site's own, **Chord** and
**Station**, and **Working** is rewritten, also as a term of the site's
own. They are written on top of the glossary pass's once-over, which
seals every present term on its own branch and is published first, and by
the once-over's rule for such a term. The drafts, which are copy and the
operator's to change:

- Chord: "The faces cast at one station of the Wheel, taken together in
  the order they were cast. No face of a chord is its root, and none
  ranks above another."
- Station: "One place in the Wheel's sequence. It holds one archetype,
  under its tradition's name, and the faces cast there."
- Working: "The whole act of one face at a station of the Wheel: a single
  archetype, formulated as a verbless statement of intent and transmuted
  into the geometry of a watch dial by [the method](/method/)."

Station's forms are chosen so that no present text links to it wrongly:
Salt & Void's entry speaks of a dial's "odd-hour stations". The link
helper's diff shows every link the three terms make or unmake, and the
patch lists them.

Where the site's own text says "working" of a place in the Wheel, it now
says "station". In the program's words that is the dial's key, as above,
and the heading over a domain's passes, which reads "Workings" today and
becomes "Stations". In the glossary it is the definitions that use the
word so, as those of Apex and Anchor seed do. In the copy, which is the
operator's, the build reads every use and lists each rewording it
proposes in the patch; the Hub's telling calls its apex a "pair of
workings". The home copy's "a sequence of workings" stays true as
written.

The published entries are not reworded. An entry is the record of its
own working, written when it was made; the word "working" in it now
leads to the rewritten term.

## The look

The chord is a component of the design system, built on the tokens
alone, and it adds no color. The specimen shows it, with its two kept
faces standing in for a station's.

Its styling within the structural rules above is taste: the row of small
faces at the size the page's other small faces have; the label Chord set
as the site's labels are, in small tracked capitals; the names under the
faces as a face's caption is set on the map; and the page's own face
distinguished only by not being a link.

## The documents that change

- **This spec,** beside the site's design.
- **`docs/site.md`:** what an entry and a station are, the Wheel's
  domains with the `faces` list, the two orders, and where a later
  casting's prayer goes in the manifest.
- **`docs/new-entry.md`:** the liaison's mail names the station and, for
  a later casting, the casting; the face's name is placed in the
  station's list by casting order, and its prayer's line in the manifest
  likewise.
- **`README.md`, `docs/face-code.md`, and `wheel/docs/README.md`:** the
  words, and the Escape Wheel's order.
- **The site's design of 25 November** keeps its rules. Beside each rule
  this change supersedes stands the later decision, with its date and
  reason, saying which it supersedes.

## How it is proven

- **`site check`:** each rule has a made-up source that breaks it: a
  face named twice, an entry whose face no station names, an entry whose
  number is not its station's, and a manifest out of the Wheel's order.
  Two entries of one number at one station pass.
- **`site render`:** made-up sources with a chord prove the chord's unit
  in the ledger on the map and on the domain's page, in a plain list, and
  in a group's grid; the chord in an entry's head, with the page's own
  face unlinked and marked current; the foot row's order; the feed's
  order and instants, with a first casting's instant unchanged; the
  feed's line for a face of a chord; the door's pick, with each step of
  its tie; the hand and "Coming soon" at the frontier with a later
  casting behind it; a tag's page listing faces; the search text without
  the chord; the twins; the Installation page's order; and a face named
  in a station's list with no entry shown nowhere. Sources with no chord
  render as before, apart from the reworded lines, and two renders of one
  commit are byte for byte the same.
- **The browser tests:** on the rendered site with a chord, at a wide
  screen and at a phone's width, a chord's faces are equal in size and
  stand in casting order; the names of a ledger's column line up; a face
  fetched for two wells is fetched once; and no page scrolls sideways.
- **The look,** before Perfusion exists: the review stills are shot from
  a scratch copy of the tree, outside the repository, in which a second
  kept face stands at a station. Nothing of that copy is committed.
- **The faces' load:** `tools/frames/measure-faces.mjs` on the home page
  and on a chord's entry, both profiles, before and after.
- **`bin/check`** passes at every commit.

## Going live

The operator's decisions set the day and the order; how the patches meet
them is this design's.

1. This change is built on `main` after Diaphane's entry and link-once's
   patch have landed there. If link-once's patch were not merged by then,
   the hand would say so to the liaison before carrying the door's rule
   in this change.
2. The change's patch is brought to ready and held unmerged. Any publish
   from `main` would otherwise put the reworded lines live before
   2 December.
3. Perfusion's entry is drafted on top of it, by the entry routine, and
   adds Perfusion to Vyāna's list and its prayer to the manifest.
4. On the day both merge, with no publish between them, and one publish
   puts the chord, the words, and Perfusion live together.
5. If the site work is not ready, Perfusion waits with it.

## Non-goals

- **Prayer Wheel learning a chord itself.** A later change of its own,
  by the operator's decision above. The repository prayer-wheel takes no
  patch from this change.
- The operator's own wheel and its install.
- Perfusion's entry text, which is the entry routine's, and the prose of
  any published entry.
- The glossary pass's once-over.
- Casting any face, and the Hub's planned passes.
- Any relation between faces in the sources or on a page.
- A page of a station's own: the station's place on its domain's page is
  where it stands.
- A mark for a chord on the dial.
- Any change to `sigil-workings`.

## The parts a plan should have

All in escapewheel.org; prayer-wheel and `sigil-workings` take none.

1. **The model.** The `faces` list in `site/wheel/` and the program's
   reading of it; the two renames; the rules of `site check` on faces,
   each with its made-up source. At the end of this part the site renders
   as before.
2. **The two orders.** The Wheel's order wherever entries are listed; the
   feed by publication, with its instants; the door's tie; the hand, the
   key's line, and "Coming soon" at the frontier.
3. **The chord on the pages.** The station's unit in the ledger, the
   lists, and the grid; the chord in an entry's head; the feed's line;
   the twins; the search text; the component, the specimen, and the
   browser tests.
4. **The Escape Wheel.** The manifest held to the Wheel's order, and its
   two documents.
5. **The words.** On top of the once-over: Chord, Station, and Working in
   the glossary, the definitions and the program's words that say
   "working" of a place, and the list of rewordings proposed for the
   copy.
6. **The documents,** and the later decisions recorded in the site's
   design.
7. **The look and the load:** the stills from a scratch copy, and the
   faces' measures.

Going live is the deploy's, with Perfusion's entry.

## Answered from silence

Answers the liaison gave as envoy, and choices the design made, that no
decision, standing decision, or principle of the operator's covers. Each
gives what was chosen, what it rests on, and what was set aside.

- **The dial's hand and "Coming soon" keep to the frontier.** The hand,
  the key's line on where the Wheel stands, and the map's "Coming soon"
  follow the furthest station that holds a face, and a face cast at an
  earlier station moves none of them. It rests on the dial being the
  drawing of the Wheel's course, and on the operator's own figure:
  returning to a chapter does not move how far one has read. Set aside:
  the hand following the newest casting, back to No 9 on 2 December,
  which would make the dial say the Wheel had gone backward; and a second
  mark on the dial for the newest casting, which spends a mark on a
  figure meant to stay a clean drawing of the stations.
- **The door's tie.** The door's face is the newest published working, by
  the operator's decision. For several faces published on one day, the
  liaison's rule gave the highest number; this design extends it by one
  step, by the liaison's judgment: the highest station, then the later
  casting.
- **The dial marks no chord.** A station is one tick, made once it holds
  any face. It rests on the dial drawing stations and no faces, and on a
  chord taking one beat of the Braid; the chord is shown where faces are
  drawn, on the map directly under the dial, on the domain's page, and on
  each face's page. Set aside: a tick of its own form for a station that
  holds more than one face, such as a doubled tick, with a line in the
  key. That would show at a glance where the Wheel's chords are, which
  the operator may want; it costs a fifth mark on a figure whose inner
  track holds 58 ticks at a phone's width.
- **The key's two lines** read "A station with a face" and "A station
  still to come", where they read "A working whose face is made" and "A
  working still to come".
- **Station is a term in the glossary,** of the site's own, since the
  dial's key and the other two definitions use it. Its draft, with
  Chord's and Working's, is in
  [The glossary and the site's words](#the-glossary-and-the-sites-words).
- **A domain's page heads its passes "Stations",** where it reads
  "Workings".
- **"Working" said of a place becomes "station" across the site's own
  text.** The glossary's definitions and the program's words change in
  this change; each rewording of the copy is proposed in the patch, for
  the operator. The published entries are not reworded.
- **The styling of the chord:** small faces in one row at the size of the
  page's other small faces, shrinking together where a column is narrow;
  the label Chord set as the site's labels are; a face's name under it;
  the page's own face marked only by not being a link. All of it is
  taste, within the rule that a chord's faces are equal and unranked.
- **Where the chord stands on a face's page:** in the head, after the
  station's line and before the day published, so that a reader on a
  phone meets it before the large face. Set aside: under the face's data
  list, where a phone's reader would meet it only after scrolling past
  the face.
- **A face of a chord says so in the feed,** in one line at the head of
  its content. It rests on a feed's reader otherwise meeting No 9 after
  No 10 with no word of why. Set aside: leaving the feed's items as they
  are.
- **The feed's tie within one station is a fraction of a second.** It
  keeps every instant already syndicated and keeps the tie's order the
  same as the door's. Set aside: letting two faces of one station
  published on one day share an instant.
- **The chord is left out of an entry's search text,** so that a search
  for one face's name does not find the other's page by it.
- **A face's published day need not follow casting order,** and no check
  holds it to. It rests on the liaison's point that a later casting may
  be published before an earlier one's wear has closed.
- **The patch is held unmerged until the day.** The operator decided the
  day and that nothing of the change goes live before it; holding the
  patch, with Perfusion's entry drafted on top, is how this design keeps
  that. Set aside: merging early and trusting that nothing is published
  from `main` in between.
- **The two renames in the sources,** station for a station's table and
  type, and another name for a domain's element and hour. They are
  choices of how the work is done, and the hand's.
