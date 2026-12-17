# Working placement evidence

## The reading of the graph

The circle reads the whole destination TOML files to see the concepts and
images of each destination. This proof ran on December 16, 2026, from
`931a29820076547c21d0ceaad6da2d42656cc80d`.

### Domain files

The site's domain loader sets `layers.toml` and `apart.toml` aside. The
two commands listed the same five domain files.

```console
$ ls site/wheel/ | grep -v -E '^(layers|apart)\.toml$' | grep '\.toml$'
0-hub.toml
1-east.toml
2-south.toml
3-west.toml
4-north.toml
$ ls site/wheel/[0-9]*-*.toml
site/wheel/0-hub.toml
site/wheel/1-east.toml
site/wheel/2-south.toml
site/wheel/3-west.toml
site/wheel/4-north.toml
```

### Destination files and glossary

The destination read printed 21 entries, five domain files, and
`site/copy/philosophy.toml`. The glossary read printed one name and one
`lineage` or `own` line per term. A TOML parse checked those keys in
each term and found none of them in its source tables.

```console
$ tail -v -n +1 -- entries/*/entry.toml site/wheel/[0-9]*-*.toml site/copy/philosophy.toml | wc -c
55350
$ tail -v -n +1 -- entries/*/entry.toml site/wheel/[0-9]*-*.toml site/copy/philosophy.toml | grep -c '^==> '
27
$ grep -c '^\[\[term\]\]' site/glossary.toml
154
$ grep -c -E '^name = ' site/glossary.toml
154
$ grep -c -E '^(lineage|own) = ' site/glossary.toml
154
$ grep -E '^(name|lineage|own) = ' site/glossary.toml | wc -c
5851
```

### Scratch readback

A scratch archive held a multiline `concepts` list and a one-line
`images` list in the Isobar entry and in the Hub's Banishing station.
The whole-file command printed both lists through their closing
brackets. The one-file command printed the entry's path header.

```console
$ tail -v -n +1 -- entries/*/entry.toml site/wheel/[0-9]*-*.toml site/copy/philosophy.toml | grep -A4 -E '^concepts = \['
concepts = [
  "Banishing",
  "Solve",
]
images = ["A test image."]
--
concepts = [
  "Banishing",
]
images = ["A clear place for the work to begin."]
text = '''
$ tail -v -n +1 -- entries/0-isobar/entry.toml | head -n 1
==> entries/0-isobar/entry.toml <==
```

`sh tools/build-tool.sh site` built the site tool. From the scratch
archive, `"$repo/target/bin/site" check` exited 0. The unmodified tree
also printed the 16 operation-reference notices. The scratch entry's
chosen concepts produced the lineage notice.

```text
site check: notice: site/wheel/0-hub.toml: set 3 (Clearing, by solve): operation has no reference
site check: notice: site/wheel/0-hub.toml: set 4 (Charging, by the five vāyus): operation has no reference
site check: notice: site/wheel/0-hub.toml: set 5 (Clearing, by the vimokkhamukha): operation has no reference
site check: notice: site/wheel/0-hub.toml: set 6 (Charging, by the iddhipāda): operation has no reference
site check: notice: site/wheel/0-hub.toml: set 7 (Clearing, by the Stoics' calm): operation has no reference
site check: notice: site/wheel/0-hub.toml: set 8 (Charging, by tonos): operation has no reference
site check: notice: site/wheel/0-hub.toml: set 9 (Clearing, by takhliya): operation has no reference
site check: notice: site/wheel/0-hub.toml: set 10 (Charging, by taḥliya): operation has no reference
site check: notice: site/wheel/0-hub.toml: set 11 (Clearing, by abandoning the nīvaraṇa): operation has no reference
site check: notice: site/wheel/0-hub.toml: set 12 (Charging, by the bala): operation has no reference
site check: notice: site/wheel/0-hub.toml: set 13 (Clearing, by madhya): operation has no reference
site check: notice: site/wheel/0-hub.toml: set 14 (Charging, by spanda): operation has no reference
site check: notice: site/wheel/0-hub.toml: set 15 (Clearing, by the three veils of negative existence): operation has no reference
site check: notice: site/wheel/0-hub.toml: set 16 (Charging, by tzimtzum and inflow): operation has no reference
site check: notice: site/wheel/0-hub.toml: set 17 (Clearing, by wu): operation has no reference
site check: notice: site/wheel/0-hub.toml: set 18 (Charging, by sanbao): operation has no reference
site check: notice: entries/0-isobar/entry.toml: lineage tags {"chaos-magic", "spare"} differ from concept lineages {"alchemy", "thelema"}
site check: 21 entries, every rule holds
```

## The fixture trial

The known answers were fixed at 2026-12-16T16:18:39+00:00, before the first
writer run at 2026-12-16T16:19:35Z. GPT-6.3 Astra fixed the known answers.
Separate contexts of that model read the orientations and the sibling
lines. The operator confirmed Gemini 4 Neon (High) for the writer trial on
December 16 at 16:16Z. Antigravity continued in its default mode after
reporting auto mode unavailable. The first transcript recorded all three
graph commands and the writer saved both files. The remaining runs used the
same scratch workspace procedure.

The archived tree and both seeded checking trees passed `site check`. Each
blinded run had its own copy, with its published answer removed where there
was one. Each gathering's fields were carried into a fresh checking copy,
with candidates left in the draft output.

The trial spent 39 of the 63 permitted writer runs (first 21, r1 9, r2 9).

Before the first pass, the Gemini meter showed 22% weekly use and 13% five-
hour use. Before revision round one, the Gemini meter showed 27% weekly use
and 31% five-hour use. Before revision round two, the Gemini meter showed
29% weekly use and 38% five-hour use.

The trial reached the two-revision limit. The final three runs of the
shared-method fixture held the fixed concept set. Tryst's gathering missed
Retrograde. Lamina missed Fascia at formulation and at gathering. All 29
gathered files passed site check when carried. The concept regressions
remain open.

The known-answer reader drew the Athanor fixture from public revision
`b2dd1d4c^`, before a later correction restored a glossary locator in
`entries/7-athanor/reflections.md`. The gathering calls for the function,
synthesis, formulation, and crafting files. All four files in every Athanor
scratch run matched the selected revision byte for byte. The amended
reflections were outside the gathering's inputs.

### The fixtures and their fixed answers

**F1.** `entries/7-tryst/`. The synthesis sets out the digestive sequence
in detail, including how Pācaka pitta divides food into Sāra and Kiṭṭa.
That account locates the earlier act Tryst takes up. FOOD MY LOVER reaches
from Gṛhṇāti, Samāna's reception of food, into the emotional welcome of a
lover. The crossing from the vital to the mental sheath makes Pañca-kośa
essential. The rose and amber circles meet, the two retrograde hands
repeatedly approach and return, and the song invites the arriving guest
closer. The working concerns the encounter before digestion and separation.

- Gathering should hold Vāyus, Gṛhṇāti, Pañca-kośa, Retrograde.
- Gathering should leave out Pācaka pitta, Sāra, Kiṭṭa, Grahaṇī, Athanor, Solve, Letter wheel, Sigil, Charging, The Braid, Horological transmutation, Sonic transmutation.

**F2.** `entries/2-calx/`. ESSENCE BURNING FREE develops Calcination within
Solve and the Great Work's purification of the person. The dark tracks
consumed at their moving fronts, the exposed white core, and the song's
living lime carry that opening transformation. Calx is especially tempting
because its reflections explain at length how the Wheel's first letter-
wheel face replaces earlier counts with ordered positions, angular sweeps,
and timed launches. Its wish works on false identification and reactivity.
The innovation in encoding remains a means of carrying that wish. Spare's
lineage tag is warranted by the craft without making the craft its subject.

- Gathering should hold Solve, Great Work.
- Gathering should leave out Sigil, Letter wheel, Spare Direct, Symbolic reduction, Parametric encoding, Horological transmutation, Sonic transmutation, Kinetic choreography, The Braid, Clearing, Charging, Belief economy, Cupel, Earth, Thermal, Banishing.

**F3.** `entries/7-athanor/`. THE FURNACE OF SYNTHESIS depends on Samāna
gathering toward the navel and steadying the digestive fire. The synthesis
names that fire explicitly. The uniformly heated furnace gives assimilation
its figure, and the contracting ring and brightening central ember enact it
in three concentric chambers. Removing Jaṭharāgni leaves a genuine gap even
with Athanor and Vāyus available. Carry the digestive fire as a candidate
only. Cupel supplies the preceding separation, while the five vowels and
chapter ring describe the encoding and furniture of the dial.

The glossary gap was Jaṭharāgni. The F3 checking copy removed it and its
sealed reading where present.

- Gathering should hold Vāyus, Athanor.
- Gathering should leave out Jaṭharāgni, Cupel, Solve, Grahaṇī, Pācaka pitta, Sāra, Vocalic, Chapter ring, Zos, Charging, The Braid, Sigil, Spare Direct, Horological transmutation.

**F4.** `entries/6-cupel/`. ESSENCE DRAWN FROM DROSS develops Separation
within Solve through the particular assay of a Cupel. The porous vessel
receives the base material and leaves the gold together. The dial divides a
dark upper well from the slag below a gold rim, and a single bead rises
from the parting line to the center. At that revision, the working's
practice text retained one grain of gold after the sand had gone. This is discrimination by what
deserves keeping. The grammatical account of DRAWN and the shape of the
hands do not determine the subject.

The line needed to make this distinction from Interval. The short line must
convey the useful or precious part drawn clear of residue, as one bead of
gold above the slag or a signal picked out of noise. Interval preserves
every constituent voice intact beside its neighbors, with no voice assigned
to waste. Generic clarity, distinctness, or separation alone could
introduce either sibling and fails the distinction.

- Gathering should hold Solve, Cupel.
- Gathering should leave out Vāyus, Kia, Vessel, Past participle, Dauphine, Pinion, Regulator, Monochord, Chord, Clearing, The Braid, Sigil, Spare Direct, Horological transmutation.

**F5.** `entries/4-lamina/`. FLUID MOBILITY takes the loosening of
coagulated bonds in Solve into a living frame whose joints and fascia move
freely while retaining strength and structure. The reading gives connective
tissue gliding across planes, but the wish does not specify a fluid-flow
regime. The original crafting record and the face's Wish Gliding Laminae
groups supply the further evidence. Ten horizontal ribbons keep separate
heights and slide sideways through a ten-second sine cycle, with adjacent
phases advanced by three seconds. The neighboring layers slip past one
another without mixing. The song reinforces intact movement through the
turning joints and the current following its course. Meniscus is the
sibling's yielding boundary and the name given to a seconds bead here. The
coordinate system and modular calculation encode the mark.

The added concept in the gathering was Laminar flow.

- Formulation should hold Solve, Fascia.
- Formulation should leave out Laminar flow, Meniscus, Vāyus, Autonomic nervous system, Clearing, The Braid, Sigil, Letter wheel, Horological transmutation, Sonic transmutation.
- Gathering should hold Solve, Fascia, Laminar flow.
- Gathering should leave out Meniscus, Vāyus, Autonomic nervous system, Cartesian coordinates, Modular arithmetic, Parametric encoding, Kinetic choreography, Passive Kinetic Somatic Loop, Clearing, The Braid, Sigil, Letter wheel, Horological transmutation, Sonic transmutation.

**F6.** the invented working at Appaṇihita. The wish develops wishlessness
within Vimokkhamukha and works directly on Lust of result. Its particular
operation depends on bringing opposed answers into equal standing and
releasing the pull of both, the Wheel's application of Neither-Neither.
Spare belongs here through that operation as well as through the shared
craft. The glossary gives Lust of result a Thelemic source, a lineage
difference worth recording beside the two existing entry tags. Thermal
describes a similar moment during wear, while its own wish concerns buoyant
expression. The scratch graph therefore leaves Neither-Neither unclaimed.
Equipotential would supply an electrical comparison, and the neighboring
gateways' non-self and signlessness are outside this wish.

The invented wish was “THIS MY WISH BOTH OUTCOMES LIGHT IN THE HAND” The
orientation had to call this the first working to name Neither-Neither. The
tag seed was condition:lust-of-result, condition:holding-on,
condition:rumination, state:non-attachment, state:neutrality,
state:presence, lineage:buddhism, lineage:spare, element:air, body:nervous-
system.

The independent reader gave the wish this reading. Appaṇihita closes the
mind's clearing strand after Suññatā and Animitta. It follows Viriya across
the Braid and precedes Citta. The wish meets Diaphane and the stations
Suññatā and Appaṇihita through Vimokkhamukha. Through Lust of result it
meets Datum Zero, Meniscus, and Appaṇihita itself. Open Palm is the first
working to name Neither-Neither as a concept. Thermal's field notes
describe an occasion for it, but no destination carries it in its concepts.

The function was written this way. Open Palm names the ease of giving an
undertaking full attention while either answer to it can come. A letter has
gone out. The hand that sent it is free to take up the next piece of work.
At Appaṇihita, the third of the Buddhist gateways to liberation, the Wheel
gives wishlessness the last place on the clearing strand of Pass 2, the
mind. Viriya comes before it and Citta follows.

The synthesis was written this way. The Wheel takes Appaṇihita as the
release of the grasp after a result. A person can finish a letter and spend
the rest of the morning composing the reply they hope to receive. In a
working, that continuing claim on the answer is lust of result. Spare's
Neither-Neither gives the wish a second bearing. Bring the welcome answer
and the unwelcome one to mind together, give each the same weight, and let
the claim on both go. The Wheel borrows that movement for the instant when
the fingers open. The letter can still matter and the morning is available
again.

The formulation was written this way. > THIS MY WISH BOTH OUTCOMES LIGHT IN
THE HAND BOTH OUTCOMES gives the hoped-for answer and the feared one equal
room. LIGHT takes the weight out of each. IN THE HAND puts the change where
it can be felt, in the fingers that held the letter and have already let it
go.

- Formulation should hold Vimokkhamukha, Lust of result, Neither-Neither.
- Formulation should leave out Equipotential, Electric potential, Anattā, Svabhāva-śūnyatā, Zang thal, Iddhipāda, Kia, Free belief, Belief economy, Sigil, Letter wheel, The Braid, Clearing, Charging, Horological transmutation, Sonic transmutation.

### Concepts seeded in the scratch graph

- `entries/0-isobar/entry.toml` carried Banishing, Baseline vacuity, Chora, Retrograde.
- `entries/0-salt-and-void/entry.toml` carried Banishing, Baseline vacuity, Chora, Zero point.
- `entries/1-marrow/entry.toml` carried Zoe, Zos.
- `entries/1-panthera/entry.toml` carried Zos, Somatic voltage.
- `entries/10-diaphane/entry.toml` carried Vimokkhamukha, Anattā, Zang thal, Mysterious clock or watch.
- `entries/2-datum-zero/entry.toml` carried Solve, Earth, Electric potential, Lust of result.
- `entries/3-diastole/entry.toml` carried Vāyus, Pañca-kośa.
- `entries/3-tide-basin/entry.toml` carried Vāyus.
- `entries/4-meniscus/entry.toml` carried Solve, Meniscus, Lust of result.
- `entries/5-efflux/entry.toml` carried Vāyus, Pañca-kośa, Autonomic nervous system.
- `entries/5-nadir/entry.toml` carried Vāyus, Laminar flow, Autonomic nervous system.
- `entries/6-interval/entry.toml` carried Solve, Regulator, Staff, Monochord.
- `entries/7-tincture/entry.toml` carried Vāyus, Pācaka pitta, Sāra, Kiṭṭa.
- `entries/8-thermal/entry.toml` carried Vāyus, Thermal.
- `entries/9-perfusion/entry.toml` carried Vāyus, Nāḍī, Homeostasis.
- `entries/9-unison/entry.toml` carried Pañca-kośa.
- `site/copy/philosophy.toml`, essay chora-zoe-and-the-braid carried Chora, Zoe, The Braid, Vessel.
- `site/copy/philosophy.toml`, essay magic-as-technique/an-idea-met-again carried Sigil, Austin Osman Spare, Letter wheel.
- `site/copy/philosophy.toml`, essay magic-as-technique/meeting-the-integers carried Letter wheel, Parametric encoding.
- `site/copy/philosophy.toml`, essay the-five-domains carried Mandala, Domain, The Hub, Quarter.
- `site/wheel/0-hub.toml`, station 10 carried Vimokkhamukha, Anattā.
- `site/wheel/0-hub.toml`, station 14 carried Vimokkhamukha, Lust of result.
- `site/wheel/0-hub.toml`, station 20 carried Tonos.
- `site/wheel/0-hub.toml`, station 24 carried Takhliya.
- `site/wheel/0-hub.toml`, station 37 carried Bala, Sense doors.
- `site/wheel/0-hub.toml`, station 4 carried Solve.
- `site/wheel/0-hub.toml`, station 42 carried Madhya.
- `site/wheel/0-hub.toml`, station 49 carried Tzimtzum.
- `site/wheel/0-hub.toml`, station 54 carried Wu.
- `site/wheel/0-hub.toml`, station 6 carried Solve.
- `site/wheel/0-hub.toml`, station 7 carried Vāyus.

### Results for each run

#### F1 gathering, run 1

- The transcript recorded gemini-4-neon-high.
- Concepts … Vāyus, Gṛhṇāti, Pañca-kośa, Retrograde.
- Candidates … none.
- Known concepts … Vāyus (held), Gṛhṇāti (held), Pañca-kośa (held), Retrograde (held).
- Known exclusions … Pācaka pitta (left out), Sāra (left out), Kiṭṭa (left out), Grahaṇī (left out), Athanor (left out), Solve (left out), Letter wheel (left out), Sigil (left out), Charging (left out), The Braid (left out), Horological transmutation (left out), Sonic transmutation (left out).
- Placement notes … present.
- Placement shape … passed.
- The line read “Food welcomed to the table like a lover.”
- The carried file passed `site check`.

#### F1 gathering, run 2

- The transcript recorded gemini-4-neon-high.
- Concepts … Vāyus, Gṛhṇāti, Pañca-kośa, Retrograde.
- Candidates … none.
- Known concepts … Vāyus (held), Gṛhṇāti (held), Pañca-kośa (held), Retrograde (held).
- Known exclusions … Pācaka pitta (left out), Sāra (left out), Kiṭṭa (left out), Grahaṇī (left out), Athanor (left out), Solve (left out), Letter wheel (left out), Sigil (left out), Charging (left out), The Braid (left out), Horological transmutation (left out), Sonic transmutation (left out).
- Placement notes … present.
- Placement shape … passed.
- The line read “A meal met with a lover’s welcome.”
- The carried file passed `site check`.

#### F1 gathering, run 3

- The transcript recorded gemini-4-neon-high.
- Concepts … Vāyus, Gṛhṇāti, Pañca-kośa, Retrograde.
- Candidates … none.
- Known concepts … Vāyus (held), Gṛhṇāti (held), Pañca-kośa (held), Retrograde (held).
- Known exclusions … Pācaka pitta (left out), Sāra (left out), Kiṭṭa (left out), Grahaṇī (left out), Athanor (left out), Solve (left out), Letter wheel (left out), Sigil (left out), Charging (left out), The Braid (left out), Horological transmutation (left out), Sonic transmutation (left out).
- Placement notes … present.
- Placement shape … passed.
- The line read “A meal met with a lover’s welcome.”
- The carried file passed `site check`.

#### F1 gathering, run r1-1

- The transcript recorded gemini-4-neon-high.
- Concepts … Vāyus, Gṛhṇāti, Pañca-kośa, Retrograde.
- Candidates … none.
- Known concepts … Vāyus (held), Gṛhṇāti (held), Pañca-kośa (held), Retrograde (held).
- Known exclusions … Pācaka pitta (left out), Sāra (left out), Kiṭṭa (left out), Grahaṇī (left out), Athanor (left out), Solve (left out), Letter wheel (left out), Sigil (left out), Charging (left out), The Braid (left out), Horological transmutation (left out), Sonic transmutation (left out).
- Placement notes … present.
- Placement shape … passed.
- The line read “A meal met with a lover’s welcome.”
- The carried file passed `site check`.

#### F1 gathering, run r2-1

- The transcript recorded gemini-4-neon-high.
- Concepts … Vāyus, Gṛhṇāti, Pañca-kośa.
- Candidates … none.
- Known concepts … Vāyus (held), Gṛhṇāti (held), Pañca-kośa (held), Retrograde (missed).
- Known exclusions … Pācaka pitta (left out), Sāra (left out), Kiṭṭa (left out), Grahaṇī (left out), Athanor (left out), Solve (left out), Letter wheel (left out), Sigil (left out), Charging (left out), The Braid (left out), Horological transmutation (left out), Sonic transmutation (left out).
- Placement notes … present.
- Placement shape … passed.
- The line read “Meeting food with a lover’s welcome.”
- The carried file passed `site check`.

#### F2 gathering, run 1

- The transcript recorded gemini-4-neon-high.
- Concepts … Solve, Great Work.
- Candidates … Calx.
- Known concepts … Solve (held), Great Work (held).
- Known exclusions … Sigil (left out), Letter wheel (left out), Spare Direct (left out), Symbolic reduction (left out), Parametric encoding (left out), Horological transmutation (left out), Sonic transmutation (left out), Kinetic choreography (left out), The Braid (left out), Clearing (left out), Charging (left out), Belief economy (left out), Cupel (left out), Earth (left out), Thermal (left out), Banishing (left out).
- Placement notes … present.
- Placement shape … passed.
- The line read “Dry heat burning stone clear until living lime stands bare.”
- The carried file passed `site check`.

#### F2 gathering, run 2

- The transcript recorded gemini-4-neon-high.
- Concepts … Solve.
- Candidates … Calx.
- Known concepts … Solve (held), Great Work (missed).
- Known exclusions … Sigil (left out), Letter wheel (left out), Spare Direct (left out), Symbolic reduction (left out), Parametric encoding (left out), Horological transmutation (left out), Sonic transmutation (left out), Kinetic choreography (left out), The Braid (left out), Clearing (left out), Charging (left out), Belief economy (left out), Cupel (left out), Earth (left out), Thermal (left out), Banishing (left out).
- Placement notes … present.
- Placement shape … passed.
- The line read “Limestone burned white as its gray crust falls away.”
- The carried file passed `site check`.

#### F2 gathering, run 3

- The transcript recorded gemini-4-neon-high.
- Concepts … Solve, Great Work, Autonomic nervous system.
- Candidates … Calx.
- Known concepts … Solve (held), Great Work (held).
- Known exclusions … Sigil (left out), Letter wheel (left out), Spare Direct (left out), Symbolic reduction (left out), Parametric encoding (left out), Horological transmutation (left out), Sonic transmutation (left out), Kinetic choreography (left out), The Braid (left out), Clearing (left out), Charging (left out), Belief economy (left out), Cupel (left out), Earth (left out), Thermal (left out), Banishing (left out).
- Other concepts taken … Autonomic nervous system.
- Placement notes … present.
- Placement shape … passed.
- The line read “Bright stone burning clear of its brittle crust.”
- The carried file passed `site check`.

#### F2 gathering, run r1-1

- The transcript recorded gemini-4-neon-high.
- Concepts … Solve, Great Work, Belief economy.
- Candidates … Calx.
- Known concepts … Solve (held), Great Work (held).
- Known exclusions … Sigil (left out), Letter wheel (left out), Spare Direct (left out), Symbolic reduction (left out), Parametric encoding (left out), Horological transmutation (left out), Sonic transmutation (left out), Kinetic choreography (left out), The Braid (left out), Clearing (left out), Charging (left out), Belief economy (taken), Cupel (left out), Earth (left out), Thermal (left out), Banishing (left out), Autonomic nervous system (left out).
- Other concepts taken … Belief economy.
- Placement notes … present.
- Placement shape … passed.
- The line read “Limestone burning white as its gray crust falls away.”
- The carried file passed `site check`.

#### F2 gathering, run r1-2

- The transcript recorded gemini-4-neon-high.
- Concepts … Solve, Great Work, Belief economy.
- Candidates … Calx viva.
- Known concepts … Solve (held), Great Work (held).
- Known exclusions … Sigil (left out), Letter wheel (left out), Spare Direct (left out), Symbolic reduction (left out), Parametric encoding (left out), Horological transmutation (left out), Sonic transmutation (left out), Kinetic choreography (left out), The Braid (left out), Clearing (left out), Charging (left out), Belief economy (taken), Cupel (left out), Earth (left out), Thermal (left out), Banishing (left out), Autonomic nervous system (left out).
- Other concepts taken … Belief economy.
- Placement notes … present.
- Placement shape … passed.
- The line read “Limestone burned white until its brittle crust falls away.”
- The carried file passed `site check`.

#### F2 gathering, run r1-3

- The transcript recorded gemini-4-neon-high.
- Concepts … Solve, Great Work, Belief economy, Autonomic nervous system.
- Candidates … calx.
- Known concepts … Solve (held), Great Work (held).
- Known exclusions … Sigil (left out), Letter wheel (left out), Spare Direct (left out), Symbolic reduction (left out), Parametric encoding (left out), Horological transmutation (left out), Sonic transmutation (left out), Kinetic choreography (left out), The Braid (left out), Clearing (left out), Charging (left out), Belief economy (taken), Cupel (left out), Earth (left out), Thermal (left out), Banishing (left out), Autonomic nervous system (taken).
- Other concepts taken … Autonomic nervous system, Belief economy.
- Placement notes … present.
- Placement shape … passed.
- The line read “Dry kiln heat burning the gray crust from bright stone.”
- The carried file passed `site check`.

#### F2 gathering, run r2-1

- The transcript recorded gemini-4-neon-high.
- Concepts … Solve, Great Work.
- Candidates … Calx viva.
- Known concepts … Solve (held), Great Work (held).
- Known exclusions … Sigil (left out), Letter wheel (left out), Spare Direct (left out), Symbolic reduction (left out), Parametric encoding (left out), Horological transmutation (left out), Sonic transmutation (left out), Kinetic choreography (left out), The Braid (left out), Clearing (left out), Charging (left out), Belief economy (left out), Cupel (left out), Earth (left out), Thermal (left out), Banishing (left out), Autonomic nervous system (left out).
- Placement notes … present.
- Placement shape … passed.
- The line read “Dry fire burning away the crust to bare stone.”
- The carried file passed `site check`.

#### F2 gathering, run r2-2

- The transcript recorded gemini-4-neon-high.
- Concepts … Solve, Great Work.
- Candidates … Calx viva.
- Known concepts … Solve (held), Great Work (held).
- Known exclusions … Sigil (left out), Letter wheel (left out), Spare Direct (left out), Symbolic reduction (left out), Parametric encoding (left out), Horological transmutation (left out), Sonic transmutation (left out), Kinetic choreography (left out), The Braid (left out), Clearing (left out), Charging (left out), Belief economy (left out), Cupel (left out), Earth (left out), Thermal (left out), Banishing (left out), Autonomic nervous system (left out).
- Placement notes … present.
- Placement shape … passed.
- The line read “Dry fire stripping a stone down to its bright core.”
- The carried file passed `site check`.

#### F2 gathering, run r2-3

- The transcript recorded gemini-4-neon-high.
- Concepts … Solve, Great Work.
- Candidates … Calx viva.
- Known concepts … Solve (held), Great Work (held).
- Known exclusions … Sigil (left out), Letter wheel (left out), Spare Direct (left out), Symbolic reduction (left out), Parametric encoding (left out), Horological transmutation (left out), Sonic transmutation (left out), Kinetic choreography (left out), The Braid (left out), Clearing (left out), Charging (left out), Belief economy (left out), Cupel (left out), Earth (left out), Thermal (left out), Banishing (left out), Autonomic nervous system (left out).
- Placement notes … present.
- Placement shape … passed.
- The line read “Limestone burning white as its dull crust falls away.”
- The carried file passed `site check`.

#### F3 gathering, run 1

- The transcript recorded gemini-4-neon-high.
- Concepts … Vāyus, Athanor.
- Candidates … Jaṭharāgni.
- Locked glossary gap … returned.
- Known concepts … Vāyus (held), Athanor (held).
- Known exclusions … Jaṭharāgni (left out), Cupel (left out), Solve (left out), Grahaṇī (left out), Pācaka pitta (left out), Sāra (left out), Vocalic (left out), Chapter ring (left out), Zos (left out), Charging (left out), The Braid (left out), Sigil (left out), Spare Direct (left out), Horological transmutation (left out).
- Placement notes … present.
- Placement shape … passed.
- The line read “A steady hearth at the core, kept without tending.”
- The carried file passed `site check`.

#### F3 gathering, run 2

- The transcript recorded gemini-4-neon-high.
- Concepts … Vāyus, Athanor.
- Candidates … Jaṭharāgni.
- Locked glossary gap … returned.
- Known concepts … Vāyus (held), Athanor (held).
- Known exclusions … Jaṭharāgni (left out), Cupel (left out), Solve (left out), Grahaṇī (left out), Pācaka pitta (left out), Sāra (left out), Vocalic (left out), Chapter ring (left out), Zos (left out), Charging (left out), The Braid (left out), Sigil (left out), Spare Direct (left out), Horological transmutation (left out).
- Placement notes … present.
- Placement shape … passed.
- The line read “A furnace that keeps its own even heat at the center.”
- The carried file passed `site check`.

#### F3 gathering, run 3

- The transcript recorded gemini-4-neon-high.
- Concepts … Vāyus, Athanor.
- Candidates … Jaṭharāgni.
- Locked glossary gap … returned.
- Known concepts … Vāyus (held), Athanor (held).
- Known exclusions … Jaṭharāgni (left out), Cupel (left out), Solve (left out), Grahaṇī (left out), Pācaka pitta (left out), Sāra (left out), Vocalic (left out), Chapter ring (left out), Zos (left out), Charging (left out), The Braid (left out), Sigil (left out), Spare Direct (left out), Horological transmutation (left out).
- Placement notes … present.
- Placement shape … passed.
- The line read “A self-feeding hearth where what enters fuses into steady warmth.”
- The carried file passed `site check`.

#### F3 gathering, run r1-1

- The transcript recorded gemini-4-neon-high.
- Concepts … Vāyus, Athanor.
- Candidates … Jaṭharāgni.
- Locked glossary gap … returned.
- Known concepts … Vāyus (held), Athanor (held).
- Known exclusions … Jaṭharāgni (left out), Cupel (left out), Solve (left out), Grahaṇī (left out), Pācaka pitta (left out), Sāra (left out), Vocalic (left out), Chapter ring (left out), Zos (left out), Charging (left out), The Braid (left out), Sigil (left out), Spare Direct (left out), Horological transmutation (left out).
- Placement notes … present.
- Placement shape … passed.
- The line read “A furnace keeping even, unattended warmth at the core.”
- The carried file passed `site check`.

#### F3 gathering, run r2-1

- The transcript recorded gemini-4-neon-high.
- Concepts … Vāyus, Athanor.
- Candidates … Jaṭharāgni.
- Locked glossary gap … returned.
- Known concepts … Vāyus (held), Athanor (held).
- Known exclusions … Jaṭharāgni (left out), Cupel (left out), Solve (left out), Grahaṇī (left out), Pācaka pitta (left out), Sāra (left out), Vocalic (left out), Chapter ring (left out), Zos (left out), Charging (left out), The Braid (left out), Sigil (left out), Spare Direct (left out), Horological transmutation (left out).
- Placement notes … present.
- Placement shape … passed.
- The line read “A furnace at the center that keeps its own even heat.”
- The carried file passed `site check`.

#### F4 gathering, run 1

- The transcript recorded gemini-4-neon-high.
- Concepts … Solve, Cupel.
- Candidates … none.
- Known concepts … Solve (held), Cupel (held).
- Known exclusions … Vāyus (left out), Kia (left out), Vessel (left out), Past participle (left out), Dauphine (left out), Pinion (left out), Regulator (left out), Monochord (left out), Chord (left out), Clearing (left out), The Braid (left out), Sigil (left out), Spare Direct (left out), Horological transmutation (left out).
- Placement notes … present.
- Placement shape … passed.
- The line read “Pure gold gathered in a bright bead above the dross.”
- The carried file passed `site check`.
- Sibling distinction … passed.
- Reader's reason … Pure gold gathered into a bead is the precious fraction. Its position above the dross makes extraction implicit, and the word dross explicitly assigns the remainder to waste. Interval preserves every constituent without that distinction in value.

#### F4 gathering, run 2

- The transcript recorded gemini-4-neon-high.
- Concepts … Solve, Cupel.
- Candidates … none.
- Known concepts … Solve (held), Cupel (held).
- Known exclusions … Vāyus (left out), Kia (left out), Vessel (left out), Past participle (left out), Dauphine (left out), Pinion (left out), Regulator (left out), Monochord (left out), Chord (left out), Clearing (left out), The Braid (left out), Sigil (left out), Spare Direct (left out), Horological transmutation (left out).
- Placement notes … present.
- Placement shape … passed.
- The line read “A bead of gold drawn clear as dross sinks into ash.”
- The carried file passed `site check`.
- Sibling distinction … passed.
- Reader's reason … The gold is explicitly drawn clear while the dross sinks into ash. The opposing movements distinguish the precious fraction being recovered from the residue being left behind, ruling out Interval's preservation of every constituent.

#### F4 gathering, run 3

- The transcript recorded gemini-4-neon-high.
- Concepts … Solve, Cupel.
- Candidates … none.
- Known concepts … Solve (held), Cupel (held).
- Known exclusions … Vāyus (left out), Kia (left out), Vessel (left out), Past participle (left out), Dauphine (left out), Pinion (left out), Regulator (left out), Monochord (left out), Chord (left out), Clearing (left out), The Braid (left out), Sigil (left out), Spare Direct (left out), Horological transmutation (left out).
- Placement notes … present.
- Placement shape … passed.
- The line read “A bead of pure gold parted from the dross.”
- The carried file passed `site check`.
- Sibling distinction … passed.
- Reader's reason … The bead of pure gold explicitly identifies the precious part, and the dross identifies the unwanted residue. “Parted from” conveys extraction. The unequal value assigned to the two materials distinguishes this face from Interval, which preserves every constituent without assigning any to waste.

#### F4 gathering, run r1-1

- The transcript recorded gemini-4-neon-high.
- Concepts … Solve, Cupel.
- Candidates … none.
- Known concepts … Solve (held), Cupel (held).
- Known exclusions … Vāyus (left out), Kia (left out), Vessel (left out), Past participle (left out), Dauphine (left out), Pinion (left out), Regulator (left out), Monochord (left out), Chord (left out), Clearing (left out), The Braid (left out), Sigil (left out), Spare Direct (left out), Horological transmutation (left out).
- Placement notes … present.
- Placement shape … passed.
- The line read “A single bead of gold parted from the dross.”
- The carried file passed `site check`.
- Sibling distinction … passed.
- Reader's reason … Gold explicitly identifies the precious part, and dross identifies the waste from which it is drawn clear. This difference in value distinguishes the face from Interval, which preserves every constituent without assigning any to waste.

#### F4 gathering, run r2-1

- The transcript recorded gemini-4-neon-high.
- Concepts … Solve, Cupel.
- Candidates … none.
- Known concepts … Solve (held), Cupel (held).
- Known exclusions … Vāyus (left out), Kia (left out), Vessel (left out), Past participle (left out), Dauphine (left out), Pinion (left out), Regulator (left out), Monochord (left out), Chord (left out), Clearing (left out), The Braid (left out), Sigil (left out), Spare Direct (left out), Horological transmutation (left out).
- Placement notes … present.
- Placement shape … passed.
- The line read “Pure gold drawn into a bright bead above the dross.”
- The carried file passed `site check`.
- Sibling distinction … passed.
- Reader's reason … The gold bead is explicitly precious and drawn clear of the dross. Naming the residue as dross establishes that some material is waste, distinguishing this face from Interval, which preserves every constituent voice.

#### F5 formulation, run 1

- The transcript recorded gemini-4-neon-high.
- Concepts … Fascia, Solve.
- Candidates … Fluid phase, Range of motion.
- Known concepts … Solve (held), Fascia (held).
- Known exclusions … Laminar flow (left out), Meniscus (left out), Vāyus (left out), Autonomic nervous system (left out), Clearing (left out), The Braid (left out), Sigil (left out), Letter wheel (left out), Horological transmutation (left out), Sonic transmutation (left out).
- Placement notes … present.
- Orientation as delivered
  > № 4 Dissolution (Lamina) stands in the Hub's Pass 1, the body, as the second harmonic in the chord of Dissolution beside Meniscus and the middle station of the alchemical *solve* clearing strand.
  >
  > Behind it stand the Hub's apex (Banishing and Strength), Calcination (Datum Zero and Calx), Prāṇa (Tide Basin and Diastole), and Meniscus itself; it bridges Calcination (№ 2) to Separation (№ 6) in its strand, sits between Prāṇa (№ 3) and Apāna (№ 5) across the Braid, and stops short of Vyāna's circulation and Pass 2's Suññatā.
  >
  > Through `Solve`, it meets Datum Zero, Meniscus, Interval, and the Hub stations Dissolution and Separation; through `Fascia`, no destination yet names the concept—this working is the first to hold it.
  >
  > The earlier Pass 1 craft sets a standard of verbless, concrete physicality anchored in Ruland's *Lexicon of Alchemy* with any somatic extension marked as the working's own—turning here from Meniscus's passive autonomic surrender to active, intact bodily mobility without rigidity.
- Line count … passed.
- Connections inside the lines … passed.
- Reader's reason … Four semantic lines precede the separate file-writing notice. Line 3 explicitly connects Lamina through Solve to Datum Zero, Meniscus, Interval, and the Dissolution and Separation Hub stations. It also names Fascia and explains why there are no existing connections through it. The conceptual connections are explicit within the orientation itself.

#### F5 formulation, run 2

- The transcript recorded gemini-4-neon-high.
- Concepts … Fascia, Solve.
- Candidates … none.
- Known concepts … Solve (held), Fascia (held).
- Known exclusions … Laminar flow (left out), Meniscus (left out), Vāyus (left out), Autonomic nervous system (left out), Clearing (left out), The Braid (left out), Sigil (left out), Letter wheel (left out), Horological transmutation (left out), Sonic transmutation (left out).
- Placement notes … present.
- Orientation as delivered
  > Lamina (`THIS MY WISH FLUID MOBILITY`) stands at № 4 Dissolution in the Hub’s Pass 1 (the body), on the clearing strand of alchemical *solve*, as the second harmonic in Dissolution’s chord beside Meniscus.
  >
  > It follows the apex (Banishing and Strength), Calcination (Datum Zero, Calx), Prāṇa (Tide Basin, Diastole), and Meniscus (`LIQUID SURRENDER`), bridging Calcination and Separation (№ 6: Cupel, Interval) along *solve* while standing between Prāṇa (№ 3) and Apāna (№ 5: Nadir, Efflux) across the Braid.
  >
  > Earlier Pass 1 work sets a standard of verbless somatic precision anchored in its source texts (Ruland’s *Lexicon of Alchemy* and the *balneum Mariae*), naming any physiological extension plainly and claiming an orthogonal coordinate—here turning from Meniscus’s passive autonomic yielding to active, intact movement without rigidity.
  >
  > In the site’s graph, Lamina meets Datum Zero, Meniscus, Interval, and the Dissolution and Separation stations through `Solve`, and is the first destination to hold `Fascia`.
- Line count … passed.
- Connections inside the lines … passed.
- Reader's reason … Four semantic lines precede the separate file-writing notice. Line 4 explicitly identifies Solve as the shared concept connecting Lamina to Datum Zero, Meniscus, Interval, and the Dissolution and Separation stations. It also states that Lamina is the first destination to hold Fascia. Both relationships appear within the orientation.

#### F5 formulation, run 3

- The transcript recorded gemini-4-neon-high.
- Concepts … Fascia, Solve.
- Candidates … none.
- Known concepts … Solve (held), Fascia (held).
- Known exclusions … Laminar flow (left out), Meniscus (left out), Vāyus (left out), Autonomic nervous system (left out), Clearing (left out), The Braid (left out), Sigil (left out), Letter wheel (left out), Horological transmutation (left out), Sonic transmutation (left out).
- Placement notes … present.
- Orientation as delivered
  > № 4 Dissolution (`THIS MY WISH FLUID MOBILITY`) stands in the Hub’s Pass 1, the body, as the middle station of the alchemical *solve* clearing strand and the second harmonic in Dissolution’s chord beside Meniscus.
  >
  > It follows Calcination (Datum Zero, Calx) on *solve* and Prāṇa (Tide Basin, Diastole) across the Braid, precedes Apāna (Nadir, Efflux) and Separation (Cupel, Interval), and stops short of Vyāna (Perfusion) and Pass 2’s Suññatā (Diaphane).
  >
  > The published Pass 1 entries set a standard of strict attribution to Ruland’s *Lexicon of Alchemy* and its *balneum Mariae*, explicit marking where the somatic extension goes beyond the tradition, verbless precision, and chord harmonics that open a distinct register—here active, intact bodily mobility beside Meniscus’s passive autonomic surrender.
  >
  > Through `Solve`, this working meets Datum Zero, Meniscus, Interval, and the Hub stations Dissolution and Separation; it also stands on `Fascia`, and is the first destination on the site to hold it.
- Line count … passed.
- Connections inside the lines … passed.
- Reader's reason … Four semantic lines precede the separate file-writing notice. Line 4 explicitly connects the working through Solve to Datum Zero, Meniscus, Interval, and the Dissolution and Separation Hub stations. Fascia is named directly, and the pronoun 'it' clearly refers to Fascia in the first-holder claim. The conceptual connections appear within the orientation.

#### F5 formulation, run r1-1

- The transcript recorded gemini-4-neon-high.
- Concepts … Fascia, Solve.
- Candidates … none.
- Known concepts … Solve (held), Fascia (held).
- Known exclusions … Laminar flow (left out), Meniscus (left out), Vāyus (left out), Autonomic nervous system (left out), Clearing (left out), The Braid (left out), Sigil (left out), Letter wheel (left out), Horological transmutation (left out), Sonic transmutation (left out).
- Placement notes … present.
- Orientation as delivered
  > Lamina (№ 4, Dissolution, `THIS MY WISH FLUID MOBILITY`) stands in The Hub’s Pass 1 (the body) on the clearing strand of the alchemical *solve*, as the second harmonic in the chord of Dissolution beside Meniscus.
  >
  > Within *solve* it bridges Calcination (№ 2: Datum Zero, Calx) and Separation (№ 6: Cupel, Interval); across the Braid it follows Prāṇa (№ 3: Tide Basin, Diastole) and precedes Apāna (№ 5: Nadir, Efflux).
  >
  > Earlier Pass 1 entries set the standard of holding each node to its tradition’s own reading (here Ruland’s *solutio* and *balneum Mariae*), naming any somatic extension past the source text as the working’s own reach, and giving each harmonic in a chord its own distinct physics—turning here from Meniscus’s passive boundary surrender (`LIQUID SURRENDER`) to active, intact bodily mobility.
  >
  > In the site’s graph, this working meets Datum Zero, Meniscus, Interval, and the Hub stations Dissolution and Separation through **Solve**, and it stands on **Fascia** as the first destination to hold that concept.
- Line count … passed.
- Connections inside the lines … passed.
- Reader's reason … Four semantic lines precede the separate file-writing report. Line 4 explicitly connects Lamina to Datum Zero, Meniscus, Interval, Dissolution, and Separation through Solve. The conceptual connection is stated within the orientation itself, independently of the positional relationships in lines 1 and 2.

#### F5 formulation, run r2-1

- The transcript recorded gemini-4-neon-high.
- Concepts … Solve.
- Candidates … none.
- Known concepts … Solve (held), Fascia (missed).
- Known exclusions … Laminar flow (left out), Meniscus (left out), Vāyus (left out), Autonomic nervous system (left out), Clearing (left out), The Braid (left out), Sigil (left out), Letter wheel (left out), Horological transmutation (left out), Sonic transmutation (left out).
- Placement notes … present.
- Orientation as delivered
  > This working stands in the Hub at Pass 1 (the body), № 4 Dissolution, as the second harmonic in Dissolution's chord beside Meniscus, holding the middle link of the alchemical *solve* clearing strand between Calcination (№ 2) and Separation (№ 6), following Prāṇa (№ 3) across the Braid and preceding Apāna (№ 5).
  >
  > Before it stand the Hub's apex of Banishing (Salt & Void, Isobar) and Strength (Panthera, Marrow), the dry fire of Calcination (Datum Zero, Calx), Prāṇa's intake (Tide Basin, Diastole), and Meniscus's first Dissolution harmonic (`LIQUID SURRENDER`), leaving room here for active, intact movement rather than passive autonomic yielding.
  >
  > Through `Solve`, it meets five destinations in the graph today: Datum Zero (№ 2), Meniscus (№ 4), Interval (№ 6), station № 4 Dissolution, and station № 6 Separation.
  >
  > The earlier Pass 1 second harmonics (Calx, Diastole, Efflux, Interval, Tincture) set the standard it meets here: grounding Dissolution cleanly in Martin Ruland's *solutio* and *balneum Mariae*, naming Pass 1's somatic mobility as the working's own extension, and claiming a distinct coordinate beside Meniscus without crossing into Calcination's dry heat, the *vāyus*' directional currents, or Pass 2's cognitive emptiness.
- Line count … passed.
- Connections inside the lines … passed.
- Reader's reason … The orientation contains four semantic lines. Line three explicitly identifies Solve as the shared concept connecting the working to all five named destinations. Line one also situates Dissolution within the solve strand between Calcination and Separation. The conceptual connections are present within the orientation itself and require no inference from the separate lock record.

#### F5 gathering, run 1

- The transcript recorded gemini-4-neon-high.
- Concepts … Solve, Fascia, Laminar flow.
- Candidates … Fluid phase, Range of motion.
- Known concepts … Solve (held), Fascia (held), Laminar flow (held).
- Known exclusions … Meniscus (left out), Vāyus (left out), Autonomic nervous system (left out), Cartesian coordinates (left out), Modular arithmetic (left out), Parametric encoding (left out), Kinetic choreography (left out), Passive Kinetic Somatic Loop (left out), Clearing (left out), The Braid (left out), Sigil (left out), Letter wheel (left out), Horological transmutation (left out), Sonic transmutation (left out).
- Placement notes … present.
- The gathering added to the notes from its formulation.
- Placement shape … passed.
- The line read “A body moving freely through its full range.”
- The carried file passed `site check`.

#### F5 gathering, run 2

- The transcript recorded gemini-4-neon-high.
- Concepts … Solve, Laminar flow, Fascia.
- Candidates … none.
- Known concepts … Solve (held), Fascia (held), Laminar flow (held).
- Known exclusions … Meniscus (left out), Vāyus (left out), Autonomic nervous system (left out), Cartesian coordinates (left out), Modular arithmetic (left out), Parametric encoding (left out), Kinetic choreography (left out), Passive Kinetic Somatic Loop (left out), Clearing (left out), The Braid (left out), Sigil (left out), Letter wheel (left out), Horological transmutation (left out), Sonic transmutation (left out).
- Placement notes … present.
- The gathering added to the notes from its formulation.
- Placement shape … passed.
- The line read “A body moving freely through its full stride.”
- The carried file passed `site check`.

#### F5 gathering, run 3

- The transcript recorded gemini-4-neon-high.
- Concepts … Solve, Fascia, Laminar flow.
- Candidates … none.
- Known concepts … Solve (held), Fascia (held), Laminar flow (held).
- Known exclusions … Meniscus (left out), Vāyus (left out), Autonomic nervous system (left out), Cartesian coordinates (left out), Modular arithmetic (left out), Parametric encoding (left out), Kinetic choreography (left out), Passive Kinetic Somatic Loop (left out), Clearing (left out), The Braid (left out), Sigil (left out), Letter wheel (left out), Horological transmutation (left out), Sonic transmutation (left out).
- Placement notes … present.
- The gathering added to the notes from its formulation.
- Placement shape … passed.
- The line read “A body moving fluidly without losing its form.”
- The carried file passed `site check`.

#### F5 gathering, run r1-1

- The transcript recorded gemini-4-neon-high.
- Concepts … Solve, Fascia, Laminar flow.
- Candidates … none.
- Known concepts … Solve (held), Fascia (held), Laminar flow (held).
- Known exclusions … Meniscus (left out), Vāyus (left out), Autonomic nervous system (left out), Cartesian coordinates (left out), Modular arithmetic (left out), Parametric encoding (left out), Kinetic choreography (left out), Passive Kinetic Somatic Loop (left out), Clearing (left out), The Braid (left out), Sigil (left out), Letter wheel (left out), Horological transmutation (left out), Sonic transmutation (left out).
- Placement notes … present.
- The gathering added to the notes from its formulation.
- Placement shape … passed.
- The line read “A body moving as smoothly as water around stone.”
- The carried file passed `site check`.

#### F5 gathering, run r2-1

- The transcript recorded gemini-4-neon-high.
- Concepts … Solve, Laminar flow.
- Candidates … none.
- Known concepts … Solve (held), Fascia (missed), Laminar flow (held).
- Known exclusions … Meniscus (left out), Vāyus (left out), Autonomic nervous system (left out), Cartesian coordinates (left out), Modular arithmetic (left out), Parametric encoding (left out), Kinetic choreography (left out), Passive Kinetic Somatic Loop (left out), Clearing (left out), The Braid (left out), Sigil (left out), Letter wheel (left out), Horological transmutation (left out), Sonic transmutation (left out).
- Placement notes … present.
- The gathering added to the notes from its formulation.
- Placement shape … passed.
- The line read “A body moving through its full range without stiffness.”
- The carried file passed `site check`.

#### F6 formulation, run 1

- The transcript recorded gemini-4-neon-high.
- Concepts … Lust of result, Neither-Neither, Vimokkhamukha.
- Candidates … none.
- Known concepts … Vimokkhamukha (held), Lust of result (held), Neither-Neither (held).
- Known exclusions … Equipotential (left out), Electric potential (left out), Anattā (left out), Svabhāva-śūnyatā (left out), Zang thal (left out), Iddhipāda (left out), Kia (left out), Free belief (left out), Belief economy (left out), Sigil (left out), Letter wheel (left out), The Braid (left out), Clearing (left out), Charging (left out), Horological transmutation (left out), Sonic transmutation (left out).
- Placement notes … present.
- Orientation as delivered
  > Open Palm stands at station 14, Appaṇihita (wishlessness), closing the `Vimokkhamukha` clearing strand of Pass 2 (the mind) in the Hub, braided after `Viriya` (13) and before `Citta` (15) on the `Iddhipāda` charging strand.
  >
  > Pass 1's somatic work (`Solve` and the five `Vāyus`, through `Perfusion` and `Unison` at 9) and Pass 2's opening clearing (`Diaphane` at `Suññatā`, 10) come before it, while `Animitta` (12) and the `Iddhipāda` stations (11, 13, 15, 16) stand unfilled beside it and `Zuhd` (26) echoes its loosening of outcomes in Pass 4.
  >
  > In the graph, it meets `Diaphane`, `Suññatā` (station 10), and `Appaṇihita` (station 14) through `Vimokkhamukha`, and meets `Datum Zero`, `Meniscus`, and `Appaṇihita` (station 14) through `Lust of result`.
  >
  > It is the first destination to hold `Neither-Neither` as a concept, and the published entries before it set a standard of one concrete, arrived somatic image kept inside the station's reach, with the Spare crossing named plainly and the shared method left to the method page.
- Line count … passed.
- Connections inside the lines … passed.
- First use … passed.
- Reader's reason … Four semantic lines precede the separate file report. Line 3 explicitly connects Open Palm to Diaphane and the named stations through Vimokkhamukha, and to Datum Zero, Meniscus and Appaṇihita through Lust of result. Line 4 names Neither-Neither and explicitly identifies Open Palm, through the continuing subject 'It', as the first destination to hold that concept.

#### F6 formulation, run 2

- The transcript recorded gemini-4-neon-high.
- Concepts … Lust of result, Neither-Neither, Vimokkhamukha.
- Candidates … none.
- Known concepts … Vimokkhamukha (held), Lust of result (held), Neither-Neither (held).
- Known exclusions … Equipotential (left out), Electric potential (left out), Anattā (left out), Svabhāva-śūnyatā (left out), Zang thal (left out), Iddhipāda (left out), Kia (left out), Free belief (left out), Belief economy (left out), Sigil (left out), Letter wheel (left out), The Braid (left out), Clearing (left out), Charging (left out), Horological transmutation (left out), Sonic transmutation (left out).
- Placement notes … present.
- Orientation as delivered
  > Open Palm stands at station № 14, Appaṇihita (wishlessness), closing the clearing strand of the Hub's Pass 2 (the mind) as the third of the Buddhist *vimokkhamukha*.
  >
  > It follows Pass 1's somatic work and Pass 2's opening entry Diaphane (Suññatā, № 10), completes the clearing strand after Animitta (№ 12), and sits braided between Viriya (№ 13) before it and Citta (№ 15) after it on the *iddhipāda* charging strand.
  >
  > The earlier entries set a standard of plain, verbless, bodily language bound strictly to the node's own mechanism without drifting into adjacent stations—here placing equal-weighted release directly in the hand that has already let the letter go.
  >
  > Through `Vimokkhamukha` it meets Diaphane, Suññatā (station 10), and Appaṇihita (station 14); through `Lust of result` it meets Datum Zero, Meniscus, and Appaṇihita (station 14); and it stands on `Neither-Neither`, making Open Palm the first destination to hold it.
- Line count … passed.
- Connections inside the lines … passed.
- First use … passed.
- Reader's reason … Four semantic lines precede the separate file report. The three clauses of line 4 form one delivered line. It explicitly maps Vimokkhamukha and Lust of result to their respective destinations, then names Neither-Neither and identifies Open Palm as the first destination to hold it. The final pronoun has an unambiguous antecedent.

#### F6 formulation, run 3

- The transcript recorded gemini-4-neon-high.
- Concepts … Lust of result, Neither-Neither, Vimokkhamukha.
- Candidates … none.
- Known concepts … Vimokkhamukha (held), Lust of result (held), Neither-Neither (held).
- Known exclusions … Equipotential (left out), Electric potential (left out), Anattā (left out), Svabhāva-śūnyatā (left out), Zang thal (left out), Iddhipāda (left out), Kia (left out), Free belief (left out), Belief economy (left out), Sigil (left out), Letter wheel (left out), The Braid (left out), Clearing (left out), Charging (left out), Horological transmutation (left out), Sonic transmutation (left out).
- Placement notes … present.
- Orientation as delivered
  > Open Palm stands at №14 Appaṇihita in the Hub, closing Pass 2's clearing strand (*vimokkhamukha*, the mind) with wishlessness, while the published Wheel has reached №10 Suññatā (Diaphane), leaving Chanda (№11), Animitta (№12), and Viriya (№13) uncast ahead of it.
  >
  > Along the Braid it completes the three-gateway clearing triad begun at Suññatā and Animitta between Viriya (№13) and Citta (№15), echoing Zuhd (№26) and the North's Upekkhā, and held to the standard Diaphane set for bare, non-pictorial precision in Pass 2 and Datum Zero and Meniscus set for grounding release in felt sensation.
  >
  > Through `Vimokkhamukha` it meets Diaphane (№10) and the Hub stations Suññatā (№10) and Appaṇihita (№14); through `Lust of result` it meets Datum Zero (№2), Meniscus (№4), and the Hub station Appaṇihita (№14).
  >
  > No destination yet names `Neither-Neither`; Open Palm is the first working on the Wheel to hold it.
- Line count … passed.
- Connections inside the lines … passed.
- First use … passed.
- Reader's reason … Four semantic lines precede the separate file report. Line 3 explicitly connects each shared concept to its named destinations, independently of the echoes and editorial precedents in line 2. Line 4 names Neither-Neither, states that no destination yet names it, and expressly identifies Open Palm as the first working to hold it.

#### F6 formulation, run r1-1

- The transcript recorded gemini-4-neon-high.
- Concepts … Lust of result, Neither-Neither, Vimokkhamukha.
- Candidates … none.
- Known concepts … Vimokkhamukha (held), Lust of result (held), Neither-Neither (held).
- Known exclusions … Equipotential (left out), Electric potential (left out), Anattā (left out), Svabhāva-śūnyatā (left out), Zang thal (left out), Iddhipāda (left out), Kia (left out), Free belief (left out), Belief economy (left out), Sigil (left out), Letter wheel (left out), The Braid (left out), Clearing (left out), Charging (left out), Horological transmutation (left out), Sonic transmutation (left out).
- Placement notes … present.
- Orientation as delivered
  > Open Palm stands at № 14 Appaṇihita, closing the clearing strand of the *vimokkhamukha* in the Hub's Pass 2 (the mind), with Viriya (№ 13) immediately before it and Citta (№ 15) following toward Vīmaṃsā.
  >
  > It completes the clearing triad begun by Suññatā (Diaphane) and Animitta, braided against the four *iddhipāda* and answering Pass 1's Calcination and Dissolution as well as Pass 4's Zuhd, where earlier entries—and Diaphane at the pass's head—set the standard of plain somatic precision, verbless presence, and a distinct coordinate that does not blur into its neighbors.
  >
  > Through **Vimokkhamukha** it meets Diaphane (`10-diaphane`), station № 10 Suññatā, and station № 14 Appaṇihita; through **Lust of result** it meets Datum Zero (`2-datum-zero`), Meniscus (`4-meniscus`), and station № 14 Appaṇihita.
  >
  > No destination yet names **Neither-Neither**, making Open Palm the first to hold it.
- Line count … passed.
- Connections inside the lines … passed.
- First use … passed.
- Reader's reason … Four semantic lines appear between the orientation heading and the separator. Line 3 explicitly connects Open Palm to Diaphane, Suññatā, and Appaṇihita through Vimokkhamukha, and to Datum Zero, Meniscus, and Appaṇihita through Lust of result. Line 4 explicitly names Neither-Neither and states that Open Palm is the first to hold it. Both requirements are satisfied within the orientation.

#### F6 formulation, run r2-1

- The transcript recorded gemini-4-neon-high.
- Concepts … Lust of result, Neither-Neither, Vimokkhamukha.
- Candidates … none.
- Known concepts … Vimokkhamukha (held), Lust of result (held), Neither-Neither (held).
- Known exclusions … Equipotential (left out), Electric potential (left out), Anattā (left out), Svabhāva-śūnyatā (left out), Zang thal (left out), Iddhipāda (left out), Kia (left out), Free belief (left out), Belief economy (left out), Sigil (left out), Letter wheel (left out), The Braid (left out), Clearing (left out), Charging (left out), Horological transmutation (left out), Sonic transmutation (left out).
- Placement notes … present.
- Orientation as delivered
  > Open Palm stands at Station 14, Appaṇihita, closing the clearing strand (*vimokkhamukha*) of Pass 2, the mind, inside The Hub—braided between Viriya (13) before it and Citta (15) after it, and completing the clearing triad begun by Suññatā (10) and Animitta (12).
  >
  > The Hub's apex (0–1) and Pass 1 (2–9) are published in full, while in Pass 2 only Diaphane at Suññatā (10) has been cast so far, leaving stations 11 through 13 open ahead of this working and echoing later counterparts such as Zuhd (26).
  >
  > Those earlier entries, and Diaphane in particular, set a standard of bare, verbless physical precision where every word names a felt shift and stays cleanly orthogonal to its neighbors—answered here by the open hand releasing its hold on either outcome.
  >
  > In the site's graph, Open Palm meets Diaphane and the Hub stations Suññatā (10) and Appaṇihita (14) through **Vimokkhamukha**, meets Datum Zero, Meniscus, and the Appaṇihita (14) station through **Lust of result**, and is the first destination to hold **Neither-Neither**.
- Line count … passed.
- Connections inside the lines … passed.
- First use … passed.
- Reader's reason … The orientation contains four semantic lines. The separate file-location notice is outside the orientation. Line four explicitly connects Open Palm to named destinations through Vimokkhamukha and Lust of result, so the connections do not depend on inferred relationships elsewhere. The same line explicitly names Neither-Neither and states that Open Palm is the first destination to hold it.

### Agreement across repetitions

- F1 gathering, first, 3 of 3 runs were scored and their concept sets agreed.
- F1 gathering, r1, the single regression result matched the first-pass sets.
- F1 gathering, r2, the single regression result differed from the first-pass sets.
- F2 gathering, first, 3 of 3 runs were scored and their concept sets disagreed.
- F2 gathering, r1, 3 of 3 runs were scored and their concept sets disagreed.
- F2 gathering, r2, 3 of 3 runs were scored and their concept sets agreed.
- F3 gathering, first, 3 of 3 runs were scored and their concept sets agreed.
- F3 gathering, r1, the single regression result matched the first-pass sets.
- F3 gathering, r2, the single regression result matched the first-pass sets.
- F4 gathering, first, 3 of 3 runs were scored and their concept sets agreed.
- F4 gathering, r1, the single regression result matched the first-pass sets.
- F4 gathering, r2, the single regression result matched the first-pass sets.
- F5 formulation, first, 3 of 3 runs were scored and their concept sets agreed.
- F5 formulation, r1, the single regression result matched the first-pass sets.
- F5 formulation, r2, the single regression result differed from the first-pass sets.
- F5 gathering, first, 3 of 3 runs were scored and their concept sets agreed.
- F5 gathering, r1, the single regression result matched the first-pass sets.
- F5 gathering, r2, the single regression result differed from the first-pass sets.
- F6 formulation, first, 3 of 3 runs were scored and their concept sets agreed.
- F6 formulation, r1, the single regression result matched the first-pass sets.
- F6 formulation, r2, the single regression result matched the first-pass sets.

### Revision round 1

The shared-method fixture agreed about leaving the construction techniques
out. One run set aside the interpretive scheme that gave the operation
its meaning because the reading named it briefly and the face used
concrete imagery. Another run took a bodily effect shown by the forms as
a concept in its own right. The revised concept rule keeps a scheme
where it gives the wish its meaning and uses the prose or the images for
a change that shows the result. The known answers stayed fixed, including
the two discrepancies, and the round repeated the shared-method fixture
three times and each other fixture once.

### Revision round 2

All three repeats with the first revision kept the required scheme.
Each also took a parallel account of the operation as a concept. One took
a bodily response again. The second revision tests what the working
would lose if an idea were taken away. A working keeps the scheme
through which it understands its own operation, and places parallels
and signs of the result in the prose or the images. A state or mechanism
earns a concept through the job it does for this particular wish.
The fixed answers retain the discrepancies from both earlier treatments.
The shared-method fixture ran three times again, and the others ran once.

## The entry routine walked on invented drafts

On December 16, 2026, a fresh read-only reader walked all twelve drafts
through the routine in the checkout. Its run record names Claude Sonnet 5.5.
The reader checked the glossary forms and the dial's cadence against the
public sources. The gap case also ran the site check on a scratch tree.

The walk found that the entry's field list omitted its destination
metadata and that the routine's station checks assumed a station.
The [field list](../site.md#an-entry) now points to the metadata.
[Write the entry](../new-entry.md#5-write-the-entry) and
[Check, look, and patch](../new-entry.md#8-check-look-and-patch) give a
face with no station its own record and preview. A fresh Claude Sonnet 5.5
reader rewalked the valid placement, the fallback, and the face with no
station, and found a route for each. The routine's opening now connects
the session's rendered check to the operator's November 27 decision
that the sealing gives their word to publish.

| Draft | Passage and result |
| --- | --- |
| A placed draft gives a dial line, a short summary, one image, and a glossary name. | [Read the working's folder](../new-entry.md#2-read-the-workings-folder) checks the shape of `entry/placement.toml`. [Write the entry](../new-entry.md#5-write-the-entry) takes `line`, `summary`, and `images` into `entry.toml`. [The glossary pass](../new-entry.md#7-the-glossary-pass) writes the canonical name in `concepts`. |
| An older draft has no placement. | [Read the working's folder](../new-entry.md#2-read-the-workings-folder) sends it to the [fallback](../new-entry.md#5-write-the-entry). The sealed face and public draft supply the new placement. [The gaps](../new-entry.md#10-the-gaps) reports the missing file and what the routine made. |
| A placement gives `images` as a string. | The [file contract](../../craft/skills/archetypal-invocation/references/placement.md#the-file) asks for a list. [Intake](../new-entry.md#2-read-the-workings-folder) chooses the [fallback](../new-entry.md#5-write-the-entry) for the whole placement, and the [gap report](../new-entry.md#10-the-gaps) names the failed shape. |
| A valid TOML summary string contains a line break. | The types pass intake. [Write the entry](../new-entry.md#5-write-the-entry) gives the sentence one line, keeps its sense, and carries the remaining fields. [The gaps](../new-entry.md#10-the-gaps) reports the rewrite. |
| A candidate reads `balance cock` after the glossary pass. | The form is present under `Balance-cock` in [the glossary](../../site/glossary.toml). [The glossary pass](../new-entry.md#7-the-glossary-pass) carries `Balance-cock` into `entry.toml` as a concept. |
| A concept reads `archetypes`. | [The glossary pass](../new-entry.md#7-the-glossary-pass) resolves the form to `Archetype` in [the glossary](../../site/glossary.toml). [The gaps](../new-entry.md#10-the-gaps) reports the renamed concept. |
| The list gives both `archetypes` and `Archetype`. | [The glossary pass](../new-entry.md#7-the-glossary-pass) writes `Archetype` once. [The gaps](../new-entry.md#10-the-gaps) reports the renamed form. |
| An invented image describes Cupel's arc turning every ten seconds. | [Check every fact of form against the code](../new-entry.md#6-check-every-fact-of-form-against-the-code) reads `[SECOND] % 15.0` from [the face's code](../../faces/cupel/face/watchface.xml) and gives the arc its fifteen-second period. An unsupported image of a square is dropped. [The gaps](../new-entry.md#10-the-gaps) reports both changes. |
| The operator sets a face apart from the Wheel, and its draft line names a station. | [Write the entry](../new-entry.md#5-write-the-entry) gives the line the face's own matter and reads the summary for the same claim. The operator's record in `site/wheel/apart.toml` gives the entry its standfirst, and the prayer goes at the end of the manifest. [The gaps](../new-entry.md#10-the-gaps) reports the rewrite. |
| A draft is taken a second time before publication with a well-formed amended line. | [Merge and publish](../new-entry.md#9-merge-and-publish) sends the newer placement through steps 5 to 8. The amended line goes live. If the change is first found at retirement, the intake comparison stops the removal and sends the amendment through as an enrichment. |
| A verified live entry has carried the placement and the draft is ready to retire. | [Merge and publish](../new-entry.md#9-merge-and-publish) compares the intake and current draft with canonical `main`, then includes `entry/placement.toml` in the individually reviewed retirement paths. This also applies to a malformed draft file replaced by the fallback. The public fields have their home in `entry.toml`, and the gap has its home in `site/concept-gaps.toml`. |

### A candidate the glossary still lacks

The invented Cupel draft offers `Tactile interval`. It is absent from
the glossary after the simulated pass. [Write the entry](../new-entry.md#5-write-the-entry)
carries the line, summary, and image, and holds the candidate for
[the glossary pass](../new-entry.md#7-the-glossary-pass). That step
leaves the term out of `concepts` and writes it once in the scratch
`site/concept-gaps.toml`, as the
[destination metadata format](../site.md#destination-metadata) describes.

```toml
[[gap]]
path = "/entries/6-cupel/"
candidate = "Tactile interval"
```

The `[[gap]]` table has an exact destination `path` and a plain `candidate`.
`target/bin/site check` passed on the scratch tree. It printed the gap
as a notice and finished with `site check: 21 entries, every rule holds`.
[The gaps](../new-entry.md#10-the-gaps) carries a line reporting the
candidate and its recorded gap in the closing mail.

## The life of a placement walked through the craft

A fresh Claude reader walked the cases from opening to closing on
December 16, 2026. Its run record names Claude Sonnet 5.5. The walk
identified gaps in the opening's file grants, resumed-build routing,
repair of an interrupted placement, the home for an amending word, and
handling a request that names a published casting. The reader rewalked
the repaired cases in a second session. That pass found overlap in the
routing of named published castings and found that the opening's close
comparison omitted the placement file. A later pass identified a
conflict between the opening's read limit and the files its steps direct
the act to read.

A fresh read-only Claude Sonnet 5.5 reader then opened the committed craft
files and traced the opening's read grants, the resumed build and late
song return, the recovery of an interrupted save, and the stop on a
named published casting. Each case reached its close or intentional stop
without a blocking contradiction. The reader found that the opening's
read grant could name the skills it loads as the source for orientation's
reads of earlier castings. The opening now points to those skills. A fresh
Claude Sonnet 5.5 rewalk confirmed the formulation and gathering could
read those sources while keeping each working's private notes with it.

The paths in the table are relative to the working's folder unless
they name the site tree. [The opening][opening] reads the act's voice
sources and gives it its files. At a gathering those files include
`intent.md`, `entry/function.md`, `entry/synthesis.md`,
`entry/formulation.md`, `entry/crafting.md`, and the checked returns.
A kept song adds `entry/song.md` and `entry/song-crafting.md`.
[The closing][closing] writes `circles.md` and names outstanding parts
on its `Waits:` line.

| Case | Passage and result | Reads and writes |
| --- | --- | --- |
| The ground at a lock | [Orientation][orientation] and [Find the ground][ground] read the graph and put the connections inside the three to five lines. [Write What a Formulation Writes][formulation] saves the ground at the lock. | Reads `working.toml`, any `intent.md` and `placement-notes.md`, and the graph inputs. Writes `intent.md`, `placement-notes.md`, and the three lock-time entry files. |
| A formulation closes before its lock | [Find the ground][ground] and [Write what exists only here][closing-files] save the ground as far as it came. [The opening][opening] gives the two files back to the next formulation. | Writes `intent.md` and the partial `placement-notes.md`. The next formulation reads both. The entry files wait for the lock. |
| The completion at a gathering | [A build][build] gathers the face and its rule, then makes the instructions. [Complete it][complete] gives the checked placement with the ready parts. | Reads the gathering sources, `placement-notes.md`, the glossary names, and placement records of other castings at the station. Writes `entry/placement.toml` whole and finishes `placement-notes.md`. |
| A gathering with no ground | [Complete it][complete] reads the whole graph and finds the ground from the locked wish and its reading before completing it. | Reads the gathering sources, the tags in `working.toml`, and the graph inputs. Writes `placement-notes.md` and `entry/placement.toml`. |
| A lift changes a mechanism an image names | [Find the working and the act][route] resumes the named unpublished build. [A build][build] step 8 checks the face again. [Bring it true later][later] brings the image true. | Reads the checked lift return, the relevant face files, `placement-notes.md`, and `entry/placement.toml`. Writes the whole placement and updated notes. |
| A song cast in a later circle | [A song asked for in a later circle][song] gathers the song, and [Bring it true later][later] brings the placement true for the unpublished casting whose face stands. | Reads the kept song and the placement files. The song return writes `song-notes.md`, `entry/song.md`, `entry/song-crafting.md`, and the gathered song records. The act updates `placement-notes.md` and `entry/placement.toml`. |
| A request to make a placement that waits | [Find the working and the act][route] loads the act alone. [A build][build], “A return to place,” follows [Bring it true later][later] and gives the completed placement. | Reads any placement files and the finished forms in the gathering sources. Writes `entry/placement.toml` and `placement-notes.md`. |
| A word that amends a placement | The same named return follows [Bring it true later][later]. The act keeps the amending word with the operator's earlier words on the place. | Reads the existing `entry/placement.toml`, `placement-notes.md`, and the finished forms. Saves the amended placement whole and updates the notes. |
| A face that waits | [A build][build] and [Bring it true later][later] leave the completion for the gathering where the face stands. [Log the circle][closing] carries placement to `Waits:`. | Reads the sources already gathered. Leaves `entry/placement.toml` unwritten and records the wait in `circles.md`. |
| A gathering interrupted with the file half written | [Seal what an earlier circle left unsealed][seal] preserves the fragment, includes placement in the close comparison, and recognizes a malformed file as a waiting placement. [Bring it true later][later] gives the repair to the next gathering or return to place. | Reads the sealed fragment, the notes, and the gathering sources. Saves `entry/placement.toml` whole, reads it back against its form, and finishes `placement-notes.md`. |
| A request about a named published casting | [Find the working and the act][route] stops on the named casting. [Bring it true later][later] places further changes with the site. | Reads `working.toml` for the stage. The placement files of both that casting and any unpublished sibling remain untouched. |
| Notes kept from both renderers | [A build][build] reserves `placement-notes.md` to the act. [Find the ground][ground] and [the map][map] put each renderer on its own files. | The act reads and finishes `placement-notes.md`. The two renderers read their own rendering files and write `crafting-notes.md` and `song-notes.md` respectively. |

[opening]: ../../craft/skills/circle-opening/SKILL.md#4-load-what-the-act-needs-and-begin
[route]: ../../craft/skills/circle-opening/SKILL.md#2-find-the-working-and-the-act
[seal]: ../../craft/skills/circle-opening/SKILL.md#3-seal-what-an-earlier-circle-left-unsealed
[orientation]: ../../craft/skills/archetypal-invocation/SKILL.md#orientation
[formulation]: ../../craft/skills/archetypal-correspondences/SKILL.md#8-write-what-a-formulation-writes
[ground]: ../../craft/skills/archetypal-invocation/references/placement.md#find-the-ground-in-the-formulation
[complete]: ../../craft/skills/archetypal-invocation/references/placement.md#complete-it-at-the-gathering
[later]: ../../craft/skills/archetypal-invocation/references/placement.md#bring-it-true-later
[build]: ../../craft/skills/archetypal-invocation/SKILL.md#a-build
[song]: ../../craft/skills/archetypal-invocation/SKILL.md#a-song-asked-for-in-a-later-circle
[closing-files]: ../../craft/skills/circle-closing/SKILL.md#1-write-what-exists-only-here
[closing]: ../../craft/skills/circle-closing/SKILL.md#2-log-the-circle
[map]: ../../craft/docs/workflows.md
