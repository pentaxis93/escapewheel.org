# The once-over's candidates

The one table of glossary-pass's once-over: every term of art that the
published pages use and the render leaves bare, with its kind, its
lineage, the forms exactly as the pages write them, and each page and
section that uses it. The later steps of the once-over fill in the last
column: the case each candidate takes (a form for a present term, a
member of a family, a new term, or none), and whether it links or why not.

## How it was gathered

Gathered on 2026-12-01 from `main` at b4c7207, by
[the glossary-pass skill](../../../../skills/glossary-pass/SKILL.md)'s
first step. The link helper listed what the render links now
(`sh tools/glossary-links.sh list`, 640 lines), and every section of
these pages was read whole:

- the ten published entries, each with its head (the package and prayer
  lines), function, synthesis, formulation, crafting, reflections, and
  field notes;
- the home page with the door's sentence, the method page, the Install
  page, and the colophon;
- the Hub, with its telling, its sets' texts and headings and its
  workings' lines, and the four Quarters, with their seeds and lines and
  the four layers.

The table was made again on 2026-12-01, after site-review's changes to the
entries' text and its link-once change reached `main` (bb90f9b): the forms'
counts and places, and the column of what links now, are read from a
render of that commit, where a term links once on each page (503 links).
The candidates and what became of each are unchanged by it.

Each candidate's uses were then located on the rendered pages, section by
section, by the same section ids the helper reports, so that the table
names a section wherever the render would link in it. A section is the
last id before the use: an entry's sections, a Hub working's or a seed's
own place, or `main` for what stands before any id. On a Quarter page the
four layers stand after the last seed and are reported under it.

What was read and not gathered:

- the statements of intent, which stay bare, wherever they stand (the
  formulation's block quote, the crafting section's "Statement of
  intent", the capitals quoted in prose);
- headings, the entries' and the Wheel's heads among them, which the
  render does not link;
- a working's bare name and a face's name, which the Wheel links, and a
  seed's name in its own place;
- the tags, which glossary-pass leaves alone;
- proper names that are no term: the typefaces (Montserrat, DM Mono,
  Cormorant Garamond, Cinzel, Jost, DM Serif Display, Albert Sans, Source
  Serif 4, IBM Plex Mono, Manrope), Pujie, the SIL Open Font License, E. J. Gold's
  book, Plato, and the dial's own names for its parts (Solar Cage Bridge,
  Containment Arc, Widdershins Vortex Arc, Banishing Sweep, Basin Ripple
  Ring, Flowing Current Arc, Node collar);
- the deities among the seeds (Sarasvatī, Hanumān, Mahākāla, Gaṇeśa),
  named in their own places only.

No 10 Diaphane was gathered on 2026-12-01, after its entry reached
`main` (fcf4783, 18:06Z) and the once-over's branch was rebased onto it.
Its sections were read whole as the others were, with what the helper
lists on its page. Its six candidates are rows 117 to 122, its own words
set aside close the next table, and its uses of words the other entries
already brought take the case their rows give: "diamond-lancet" (row 39),
"central boss" (row 42), "opacity envelope" (row 56), "clause" and
"Clauses" (row 99), "Full unique set" and "unique letters" (row 105), and,
among the words set aside, its sine, opacity, hairlines, ticks, gradients
and bevels, faceted blades, consonants and vowels, and the field notes'
"non-dual coherence" (as row 20's). Manrope, the face's numeral's
typeface, joins the proper names below. The rest of its words of art
link now: every one is a present term's form or the once-over's.

The Install page was added to the pages gathered on 2026-12-01: its copy
uses Wear OS and Watch Face Format and sat outside the pages the pass first
named. The Lesser Banishing Ritual of the Pentagram is a candidate though
no gathered page names it: the liaison admitted it on 2026-12-01, since
the Quarter's definition rests on it and the four Quarters stand on it.

The kinds are those the plan names: a tradition's word, the site's own,
horology, science, physiology, and grammar. A science's lineage is one of
the closed list's disciplines where one fits; "none on the list" names
the discipline or teacher a source would come from, and such a candidate
either brings its lineage to the list in the patch or is a gap.

A form's count is its uses on the gathered pages, linked or not. A
candidate's forms are its uses as the term; where the same word also
stands in common English, the note says so, and the guard (the skill's
step 3) decides its forms.

## The candidates

| # | Candidate | Kind | Lineage | Forms as written (uses) | Pages and sections | Links now | Notes | What became of it |
|---|---|---|---|---|---|---|---|---|
| 1 | Vāyu (the vāyus' members by their full names) | a tradition's word | yoga | "vāyu" (2), "Samāna Vāyu" (1), "Udāna Vāyu" (1), "Vyāna Vāyu" (1) | Tide Basin: synthesis, formulation; Athanor: function; Thermal: function; Unison: function | no | Family member: "Samāna Vāyu", "Udāna Vāyu", "Vyāna Vāyu" and "Vāyu" become forms of the vāyus' term, whose definition gives each member a line. Today "Unison is Vyāna Vāyu" links only the bare name, to the Wheel. | A member of the family: "Samāna Vāyu", "Udāna Vāyu" and "Vyāna Vāyu" join the vāyus' term with "Vāyu", and its definition gives each member a line. |
| 2 | The vāyus as winds | a tradition's word | yoga | "wind" (4), "winds" (2) | Athanor: synthesis, reflections; Thermal: synthesis, field-notes; Unison: synthesis, reflections | no | The English of *vāyu*. "wind" is common English; by the guard it likely stays bare, the vāyus' definition saying 'winds'. | None: "wind" and "winds" stay bare. Every use is the vāyus' English, and the Vāyus' definition gives the word as these notes' rendering; on each page the same passage already links the vāyus' term or the working's name, and a term links once on a page. |
| 3 | Prāṇamaya-kośa | a tradition's word | yoga | "prāṇamaya-kośa" (2), "vital layer" (1), "prāṇamaya" (1), "vital sheath" (1) | Unison: synthesis, formulation | no | Within the five sheaths' family; the place of the vāyus (the liaison, 2026-12-01 00:10Z) goes in the vāyus' definition too. | A new term, "Pañca-kośa", whose forms "prāṇamaya-kośa", "prāṇamaya" and "vital sheath" link here (with "pañca-kośa", "kośa", "kośas", "five sheaths", "annamaya", "manomaya", "vijñānamaya" and "ānandamaya"). "Vital layer" stays bare: "layer" is common English, and the Layer term names the Quarters' registers. The vāyus' place within the vital sheath goes into the Vāyus' definition as well. |
| 4 | Pañca-kośa, the five sheaths | a tradition's word | yoga | "sheath" (7), "Sheath" (5), "five sheaths" (3), "Taittirīya" (2), "kośas" (2), "kośa" (2), "vijñānamaya" (1), "ānandamaya" (1), "annamaya" (1), "manomaya" (1), "pañca-kośa" (1), "sheaths" (1) | Unison: synthesis, formulation, crafting | no | A new family (the spec): pañca-kośa with a line for each sheath, from the Taittirīya Upaniṣad. "Sheath 1" to "Sheath 5" in Unison's crafting name the dial's rings; "sheath" bare is to be tested under the guard. | A new term, "Pañca-kośa", with forms "pañca-kośa", "kośa", "kośas", "five sheaths", "prāṇamaya-kośa", "prāṇamaya", "annamaya", "manomaya", "vijñānamaya", "ānandamaya" and "vital sheath". Bare "sheath", "Sheath" and "sheaths" stay bare under the operator's guard: Unison's crafting uses them for the dial's rings ("Sheath 1" to "Sheath 5", "the outermost sheath", "the outer sheath" and "the inner sheath" of its ambient mode), which are not the term. "Taittirīya" is the proper name of the Upaniṣad the definition cites. |
| 5 | Jaṭharāgni | a tradition's word | yoga | "digestive fire" (1), "jaṭharāgni" (1) | Athanor: synthesis | no | New term, or a line within Samāna's. | A new term, "Jaṭharāgni" (sealed): its forms "jaṭharāgni" and "digestive fire" link, in Athanor's synthesis. |
| 6 | Navel center | a tradition's word | yoga | "abdominal center" (2), "navel center" (1), "to the navel" (1) | Athanor: function, synthesis, reflections; Thermal: synthesis | no | Samāna's seat (*nābhi*); likely carried within the vāyus' definition, not a term. | None: carried within another term's definition. The navel is Samāna's seat, which the Vāyus' definition gives in Samāna's line; "abdominal center", "navel center" and "to the navel" stay bare. |
| 7 | Separatio | a tradition's word | alchemy | "Separatio" (3) | Cupel: function, formulation, crafting | no | Latin form of Separation; a form of the solve's family or of Separation's line. | A form of a present term: "Separatio" joins Solve, whose definition names the Latin *separatio* beside Separation. |
| 8 | Calcination, dissolution and separation as the solve's operations | a tradition's word | alchemy | "Dissolution" (20), "Calcination" (18), "Separation" (14), "solve triad" (2), "calcination" (1) | Datum Zero: function, synthesis, field-notes; Tide Basin: function, synthesis; Meniscus: function, synthesis, reflections, field-notes; Nadir: synthesis; Cupel: function, synthesis, reflections, field-notes; Athanor: function, synthesis, formulation, reflections; Home: main; The Hub: calcination, dissolution, separation | "Dissolution" to /wheel/hub/#dissolution; "Separation" to /wheel/hub/#separation; "Calcination" to /wheel/hub/#calcination | Family members: the capitalized names are workings' names, which the Wheel links (no form may be one). The solve's definition gives each a line. "calcination" lowercase (Datum Zero, field notes) and "solve triad" are the only uses the Wheel leaves bare. | A member of a family: the solve's. "calcination" (lowercase) joins Solve, as does "Separatio", and "solve triad" links through Solve's form "solve". "Calcination", "Dissolution" and "Separation" are the workings' names, which the Wheel links and no form may be; Solve's definition gives each a line. |
| 9 | Athanor | a tradition's word | alchemy | "the athanor" (1) | Athanor: crafting | no | "the athanor" (Athanor, crafting), the alchemists' furnace. The capitalized name is the face's. | A form of a present term: "the athanor" links through Athanor's form "athanor"; the capitalized name is the face's. |
| 10 | Cupel and cupellation | a tradition's word | alchemy | "assay" (4), "cupellation" (2), "bone-ash cupel" (1), "the cupel" (1) | Cupel: synthesis, crafting, reflections; Thermal: field-notes | no | Metallurgy's assay, which the alchemists used; lineage to settle (alchemy, or a discipline to add). "assay" also in Thermal, field notes ("an assay vessel"). | A new term, "Cupel" (sealed; named Cupellation until the outside review): its forms "cupellation", "cupel" and "assay vessel" link, which takes "bone-ash cupel", "the cupel" and "assay vessel". Bare "assay" stays bare: it is ordinary English as the pages use it ("Separation is the assay that draws the two apart", "the vertical assay meridian"), not the term. |
| 11 | Dross | a tradition's word | alchemy | "dross" (5) | Cupel: synthesis, crafting, field-notes; Athanor: synthesis | no | Common English; the guard likely keeps it bare, or within the cupellation term's definition. | None, by the operator's guard: "dross" is common English, and its uses on the pages are not the term ("lets dross settle beneath the line", "anything to part from the dross", the dial's "lower dross arc"). Cupellation's definition carries base metal. |
| 12 | Belief economy | a tradition's word | spare | "belief economy" (1) | Datum Zero: synthesis | no | Attributed to Spare in the entry ("Spare's belief economy"); whether the phrase is Spare's or the site's own is for research. | A new term, "Belief economy" (sealed): its form "belief economy" links, in Datum Zero's synthesis. |
| 13 | Subconscious | a tradition's word | spare | "conscious mind" (1), "subconscious" (1) | Method: main | no | Spare's *subconsciousness*, the place a sigil is consigned to; common English, so the guard decides. | None, by the operator's guard: "subconscious" and "conscious mind" are common English, and the method page uses them in the general sense ("The conscious mind sees a watch. The subconscious receives the signal."), not as Spare's *sub-consciousness*, which the Sigil and Austin Osman Spare definitions carry. |
| 14 | Talisman | a tradition's word | chaos-magic | "talisman" (1) | Datum Zero: reflections | no | A charged object; lineage to settle. | None: ordinary English as the page uses it (one use, Datum Zero's reflections: "preserve the talisman at low power", the watch face itself). No term of art is at stake. |
| 15 | Upekkhā | a tradition's word | buddhism | "Upekkhā" (3) | Salt & Void: synthesis; Home: main; North: upekkha | no | Family member of the Brahmavihāras, whose definition names it; also a seed's name on the North. | A member of a family: "Upekkhā" joins the Brahmavihāras, whose definition names it as the fourth. |
| 16 | Sense doors | a tradition's word | buddhism | "sense doors" (1) | The Hub: sati | no | Buddhist *dvāra*; in Sati's line on the Hub. | A new term, "Sense doors" (sealed): its form "sense doors" links. |
| 17 | Mandala | a tradition's word | buddhism | "mandala" (1) | Home: main | no | "It is a mandala of five domains" (home). | A new term, "Mandala" (sealed): its form "mandala" links, in the home page's sentence ("a mandala of five domains"). |
| 18 | Lesser Banishing Ritual of the Pentagram | a tradition's word | hermeticism | (none on the pages) | none of the gathered pages | no | Admitted although no gathered page names it (the liaison, as envoy, 2026-12-01 00:20Z): the Quarter's definition rests on it. Its account (quarters, elements, archangels) is sourced in its own lineage. | A new term, "Lesser Banishing Ritual of the Pentagram" (sealed): its form links wherever a page writes it, though no page gathered does. The Quarter's definition names it. |
| 19 | The four elements of the Quarters | a tradition's word | hermeticism | "Earth" (6), "Water" (5), "Fire" (4), "Air" (4), "Spirit" (1) | Panthera: function, synthesis; Datum Zero: formulation; Home: main; The Hub: shen; East: raphael; South: michael; West: shui, gabriel; North: uriel | no | Each Quarter's element (and the Hub's Spirit) stands in headings, which do not link; in prose "Air", "Fire", "Water", "Earth" mostly name the Quarters' elements (Panthera; home) but "Earth" also names the planet (Datum Zero). Likely within the Lesser Banishing Ritual of the Pentagram's or the Quarter's definition, not a form. | None: carried within other terms' definitions. The Quarter's definition gives each Quarter its element (East in Air, South in Fire, West in Water, North in Earth), and the Lesser Banishing Ritual of the Pentagram's definition the site's placing of them. The bare names stay bare under the operator's guard: they stand in headings, which do not link, and "Earth" also names the planet (Datum Zero), and "Water", "Fire" and "Air" are common English. |
| 20 | Non-dual | a tradition's word | kashmir-shaivism | "Non-dual" (4) | East: sarasvati; South: mahakala; West: mudita; North: upekkha | no | "Non-dual and radiant" names the fourth layer; it stands in the layer's name on every Quarter. | None: a layer's name ("Non-dual and radiant"), standing in the layers' own text on every Quarter, which the Layer term's definition carries. |
| 21 | Assent (Stoic) | a tradition's word | stoicism | "assent" (1) | The Hub: epoche | no | Stoic *synkatathesis*, in Epochē's line. | None: ordinary English as the Hub's line uses it ("Withholding of assent: the reflex to interpret, arrested"), in the working's own gloss; the working's name links on the Wheel. |
| 22 | Passion (Stoic) | a tradition's word | stoicism | "passion" (1) | The Hub: apatheia | no | Stoic *pathos*, in Apatheia's line ("compulsive passion"). | None: ordinary English as the Hub's line uses it ("Freedom from compulsive passion"), in the working's own gloss. |
| 23 | False self (Sufi) | a tradition's word | sufism | "false self" (1) | The Hub: fana | no | The *nafs* in Fanāʼ's line. | None: ordinary English as the Hub's line uses it ("Annihilation: the extinction of the false self"), in the working's own gloss. |
| 24 | Cauldron (neidan) | a tradition's word | daoism | "cauldron" (1) | The Hub: wu | no | The *ding* of inner alchemy, in Wu's line. | None: ordinary English as the Hub's line uses it ("the cauldron's space that holds the current"), in the working's own gloss. |
| 25 | Uncarved block | a tradition's word | daoism | "uncarved block" (1) | North: pu | no | Pu's own gloss; a form for the existing term Pu, in Pu's seed line. | A form of a present term: "uncarved block" joins Pu, whose definition gives the phrase. |
| 26 | Bios | a tradition's word | philosophy | "bios" (1) | Home: main | no | Greek, against *zōē*; in the home page's Zoe sentence. Zoe's source is wanted (site-review, Q10). | A new term, "Bios" (sealed): its form "bios" links, in the home page's Zoe sentence. |
| 27 | Zōē, the written form of Zoe | a tradition's word | philosophy | "zōē" (1) | Home: main | no | A form for the existing term Zoe ("the Greek *zōē*"). Bare life is now linked from nowhere (site-door's input): its case goes with Zoe's. | A form of a present term: "zōē" joins Zoe. |
| 28 | Synchronicity | science | none on the list (Jung's analytical psychology) | "synchronicity" (1) | Nadir: field-notes | no | Jung's term; no lineage on the list holds it. | None: ordinary English as the page uses it (one use, Nadir's field notes: "stood out to me as a synchronicity"), a meaningful coincidence in the writer's own account. |
| 29 | Armor, tissue armor | physiology | none on the list (Reich's body psychotherapy) | "armor" (5) | Datum Zero: synthesis; Meniscus: function, synthesis; The Hub: dissolution | no | Reich's muscular armor; no lineage on the list holds it. "armor" bare is common English. | None, by the operator's guard: "armor" is common English, and the pages use "tissue armor" in the Wheel's own reading of Dissolution in the body, which Meniscus's synthesis says "is not alchemy's own". The word's sense in Reich's work belongs to no lineage on the list, and no source for it was sought in this pass. |
| 30 | Diffused vision | a tradition's word | none on the list (E. J. Gold) | "diffused" (2), "nondimensional vision" (1), "diffusion of vision" (1), "waves of adoration" (1), "diffused vision" (1), "diffuse" (1) | Tide Basin: synthesis, field-notes | no | E. J. Gold's exercise, which the field notes cite with its book; no lineage on the list holds it. Tide Basin's synthesis ("Its attention is diffused") and field notes ("letting the field of vision diffuse") use it bare; "diffused" is common English, so the guard decides. | None, by the operator's guard: "diffused" and "diffuse" are common English ("Its attention is diffused", "letting the field of vision diffuse"). The phrases of E. J. Gold's exercise ("diffused vision", "nondimensional vision", "waves of adoration") stand in Tide Basin's field notes with his book named beside them, which is their source. |
| 31 | Tourbillon | horology | horology | "tourbillon" (3) | Panthera: crafting, reflections | no | Panthera. | A new term, "Tourbillon" (sealed): its form "tourbillon" links. |
| 32 | Dauphine | horology | horology | "dauphine" (3) | Panthera: crafting; Cupel: crafting | no | Hand shape; Panthera and Cupel. | A new term, "Dauphine" (sealed): its form "dauphine" links. |
| 33 | Chapter ring | horology | horology | "chapter ring" (2) | Athanor: crafting, field-notes | no | Athanor. | A new term, "Chapter ring" (sealed): its form "chapter ring" links. |
| 34 | Open-heart | horology | horology | "open-heart" (3) | Panthera: crafting, reflections | no | Panthera. | None: a gap. No institution's source found; the horology sources found were brand or retail only. |
| 35 | Bridge, bridgework | horology | horology | "bridge" (3), "bridgework" (1), "Bridge" (1) | Panthera: crafting; Home: main | no | Horology's bridge, in Panthera. "bridge" bare collides with Pass 8, The bridge, and the home page's Wheel. | A new term, "Bridge" (sealed): its form "bridgework" links. Bare "bridge" and "Bridge" stay bare under the operator's guard: "bridge" is also a verb in the pages ("it bridges", Meniscus and Thermal), and the Hub's Pass 8, "The bridge", is not the term. |
| 36 | Balance-cock | horology | horology | "balance-cock" (1) | Panthera: crafting | no | Panthera. | A new term, "Balance-cock" (sealed): its forms "balance-cock" and "balance cock" link. |
| 37 | Indices | horology | horology | "indices" (4) | Panthera: crafting; Tide Basin: crafting; Athanor: crafting | no | Hour markers. | None: ordinary English as the crafting sections use it. "indices" names the hour markers ("12 hour indices", "fang indices"); the Baton definition gives batons among the dial's indexes. |
| 38 | Baton | horology | horology | "batons" (4), "baton" (2) | Tide Basin: crafting; Athanor: crafting, field-notes; Thermal: crafting | no | Baton hands or indices. | A new term, "Baton" (sealed): its forms "baton indices" and "hour batons" link. Bare "baton" and "batons" stay bare under the operator's guard: the word is common English, and "the 6 o'clock baton" and "rounded silver batons" leave the sense to the context. |
| 39 | Lancet and lance | horology | horology | "lancet" (2), "lances" (1), "lance" (1) | Nadir: crafting; Athanor: crafting | no | Hand shapes. | None: a gap. No institution's source found for the hand shape. |
| 40 | Counterpoise, counterweight | horology | horology | "counterweight" (2), "counterpoise" (1) | Tide Basin: crafting; Athanor: crafting; Thermal: crafting | no | The tail of the seconds hand. | A new term, "Counterpoise" (sealed): its forms "counterpoise" and "circular counterweight" link, which takes both uses of "counterweight". |
| 41 | Pinion cap | horology | horology | "pinion cap" (3) | Cupel: crafting; Athanor: crafting; Thermal: crafting | no | Cupel, Athanor and Thermal. | None: a gap. No institution's source found; brand or retail only, and "pinion cap" is likely the site's own coinage. |
| 42 | Boss | horology | horology | "boss" (2) | Tide Basin: crafting; Meniscus: crafting | no | The center boss, holding the hands. | None: a gap. Berner's boss is a movement part around a hole, not the center hub of the dial the pages mean. |
| 43 | Date aperture, date window | horology | horology | "aperture" (5), "date window" (3), "date pill" (2), "date aperture" (1), "date frame" (1) | Panthera: crafting; Datum Zero: crafting; Tide Basin: synthesis, reflections; Meniscus: crafting, reflections; Nadir: crafting; Cupel: crafting; Athanor: crafting, field-notes; Thermal: crafting | no | "aperture" bare also names the boolean basins (Tide Basin, Meniscus) and Panthera's central opening. | A new term, "Date aperture" (sealed): its forms "date aperture" and "date window" link. Bare "aperture" stays bare under the operator's guard, since it also names the boolean basins (Tide Basin, Meniscus) and Panthera's central opening; "date pill" and "date frame" stay bare, as gaps. |
| 44 | Datum (horological) | horology | horology | "datum" (2) | Datum Zero: crafting; Nadir: reflections | no | "the horological datum at 3 o'clock" (Datum Zero, crafting) and "a Zenith datum at 12 o'clock" (Nadir, reflections); "Datum" capitalized is the face's name, Datum Zero, or a part's ("Datum aperture"). | None: ordinary English as the pages use it ("the horological datum at 3 o'clock", "a Zenith datum at 12 o'clock"), a dial's reference position; "Datum aperture" is a part of Datum Zero's dial, and "Date aperture" links. |
| 45 | Regulator | horology | horology | "regulator" (1) | Datum Zero: reflections | no | A regulator dial; one use. | None: ordinary English as the page uses it (one use, Datum Zero's reflections: "a regulator sector arc"). |
| 46 | Sector | horology | horology | "sector" (2) | Datum Zero: crafting, reflections | no | A sector dial's arc. | None: ordinary English as the crafting sections use it. "sector" names a dial's arc ("an upper copper sector arc"). |
| 47 | Second needle | horology | horology | "second needle" (11), "second filament" (1), "seconds bead" (1) | Salt & Void: crafting; Panthera: crafting; Datum Zero: crafting, reflections; Tide Basin: crafting; Meniscus: crafting; Nadir: crafting; Cupel: crafting; Athanor: crafting; Thermal: crafting; Unison: crafting | no | The site's word for the seconds hand, in every crafting section; whether horology's or the site's own is for the sort. | None: the crafting sections' plain word for the seconds hand (with "second filament" and "seconds bead"), not a term of horology; the Counterpoise definition says "seconds hand". |
| 48 | Cloisonné | horology | horology | "cloisonné" (1) | Athanor: field-notes | no | Enamel dial work. | A new term, "Cloisonné" (sealed): its form "cloisonné" links. |
| 49 | Rosette | horology | horology | "rosette" (2) | Athanor: crafting | no | Athanor's five-lobed center. | None: ordinary English as the crafting section uses it (Athanor's "five-lobed rounded star rosette"). |
| 50 | Volatile, the volatiles | a tradition's word | alchemy | "volatility" (2), "volatiles" (2), "volatile" (2), "Volatile" (1) | Datum Zero: formulation, field-notes; Meniscus: synthesis, field-notes; Cupel: synthesis; Athanor: synthesis | no | The alchemists' volatile, against the fixed; also common English. | None, by the operator's guard: "volatile" and its forms are common English, and the pages' uses are not all the alchemists' term ("volatile surface static", "internal volatility"). Solve's definition gives Calcination. |
| 51 | Gross and subtle | a tradition's word | yoga | "gross to subtle" (4), "most subtle" (1) | The Hub: main; East: sarasvati; South: mahakala; West: mudita; North: upekkha | no | Yogic *sthūla* and *sūkṣma*, or plain English; to test. | None: carried within another term's definition. "from gross to subtle" is in the Layer definition ("from gross to subtle"); "most subtle" is plain English, and bare "gross" and "subtle" are common English. |
| 52 | Referent | grammar | grammar | "referent" (1) | The Hub: main | no | In the Hub's telling ("the referent is invariant"). | A new term, "Referent" (sealed): its form "referent" links, in the Hub's telling. |
| 53 | Monoline | science | none on the list (typography) | "monoline" (2) | Panthera: crafting; Datum Zero: crafting | no | A stroke of one weight. | None: ordinary English as the crafting sections use it. "monoline" names a stroke of one weight ("no raw monoline glyph"). |
| 54 | Cap height | science | none on the list (typography) | "cap height" (1) | Meniscus: reflections | no | Meniscus, reflections. | A new term, "Cap height" (sealed): its form "cap height" links. |
| 55 | Optical centering | science | none on the list (typography) | "optically centered" (5) | Meniscus: crafting, reflections; Nadir: crafting; Cupel: crafting; Thermal: crafting | no | Typography's optical center. | None: ordinary English as the crafting sections use it. "optically centered" describes a drawn numeral ("one pixel above the center of its frame"). |
| 56 | Envelope (of a signal) | science | physics | "envelope" (2) | Athanor: crafting; Unison: crafting | no | "a sine envelope", "a sine-weighted opacity envelope". | None: ordinary English as the crafting sections use it ("a sine-weighted opacity envelope"), among the drawn surfaces' own vocabulary. |
| 57 | A bell's crown, waist and rim | science | none on the list (bell-founding) | "rim, waist, and crown" (1) | Unison: synthesis | no | Bell-founding's names for a bell's parts. | None: ordinary English as the page uses it (one use, Unison's synthesis: "rim, waist, and crown lock into one sustained harmonic"). |
| 58 | Signed (a package) | science | computing | "signed" (1), "Signed by" (1) | Install: main, every_package | no | Code signing, on the Install page. | None: ordinary English as the page uses it ("which Pujie's app built and Pujie signed"); no term of art is at stake. |
| 59 | Meridian | science | none on the list (astronomy) | "meridian" (9) | Nadir: formulation, crafting, reflections; Cupel: crafting, reflections; Athanor: reflections | no | The dial's vertical meridian (Nadir, Cupel, Athanor). | None: ordinary English as the pages use it ("the vertical meridian", "the vertical assay meridian"), the dial's own line. |
| 60 | Chassis ground, bus | science | physics | "Chassis ground" (1), "ground bus" (1), "earth-bus" (1) | Datum Zero: crafting | no | Datum Zero's "Chassis ground bus" and "earth-bus". | A form of a present term: "Chassis ground" joins Earth, whose definition carries "the chassis ground bus is the dial's copper bus at 6 o'clock"; "ground bus" and "earth-bus" stay bare, carried there. |
| 61 | Base metal, slag | a tradition's word | alchemy | "slag" (2), "base metal" (1), "base dross" (1) | Cupel: synthesis, crafting, reflections | no | Within cupellation's account. | None: carried within another term's definition. Cupellation's definition names the parting of pure gold from base metal; "slag" and "base dross" are the dial's material and an image ("a dark iron-slag lower basin"), and "dross" stays bare under the guard (row 11). |
| 62 | Element (of a Quarter) | a tradition's word | hermeticism | "the element" (12) | East: sarasvati; South: mahakala; West: mudita; North: upekkha | no | "the element" in the four layers' lines, the Quarter's element. | None: carried within another term's definition. The Quarter's definition gives each Quarter its element, and "the element" in the layers' lines is plain English. |
| 63 | Voltage, potential | science | physics | "voltage" (6), "potential" (3), "zero-potential" (2), "volts" (1), "ΔV" (1) | Salt & Void: synthesis; Panthera: synthesis; Datum Zero: function, formulation, crafting; The Hub: main, sabr, ain-soph-aur | no | "somatic voltage" is already a term, and "high voltage" in Ṣabr's line and "potential before form" in Ain Soph Aur's are figurative; the physics is Datum Zero's. | A form of a present term: "zero-potential" joins Electric potential, whose definition carries voltage and potential difference. Bare "voltage", "potential", "volts" and "ΔV" stay bare under the operator's guard: "potential" is common English, and "high voltage" (Ṣabr's line) and "potential before form" (Ain Soph Aur's) are figurative; "somatic voltage" is its own term. |
| 64 | Ground, earthing | science | physics | "ground" (15), "earthing" (5), "Ground" (1) | Panthera: function; Datum Zero: formulation, crafting, reflections, field-notes; Tide Basin: synthesis; Athanor: crafting, reflections; Thermal: crafting, reflections; The Hub: strength | no | Electrical ground. "ground" bare is common English everywhere ("open ground", "the ground is warm ivory"); the guard keeps it to its technical phrase. | A new term, "Earth" (sealed): its forms "earthing", "Chassis ground" and "Ground" link. Bare "ground" stays bare under the operator's guard: it is common English everywhere ("open ground", "the ground is warm ivory"). |
| 65 | Capacitive charge | science | physics | "capacitive" (1) | Datum Zero: formulation | no | Datum Zero, formulation. | A form of a new term, "Capacitance" (sealed): its form "capacitive charge" links, in Datum Zero's formulation ("capacitive charge"); the candidate "capacitive" is the first word of that form. |
| 66 | Node | science | physics | "node" (5), "nodes" (3), "Node" (2) | Salt & Void: crafting; Datum Zero: formulation, crafting | no | Datum Zero's electrical node. "nodes" in Salt & Void are sigil nodes, the site's own. | None, by the operator's guard: "node" is common English in many senses ("Node collar", "the practitioner is framed as a node within a greater network"), and not every use is the electrical node. Salt & Void's "nodes" are the sigil nodes, whose own term links "sigil nodes" (row 104). Electric potential's definition carries the node tied to zero potential. |
| 67 | Floating point | science | physics | "floating point" (1) | Datum Zero: formulation | no | A floating node, not computing's floating point. | None: ordinary English as used ("an adjacent floating point", a floating node, not computing's term) in Datum Zero's formulation. |
| 68 | Reference plane, reference sink | science | physics | "reference sink" (1), "reference plane" (1) | Datum Zero: formulation, crafting | no | Datum Zero's physics. | None: carried within another term's definition. Earth's definition carries the planetary reference to which a node is tied; Datum Zero's "reference plane" and "reference sink" are its description of it. |
| 69 | Laminar | science | physics | "laminar" (3) | Nadir: synthesis, crafting | no | Nadir. | A new term, "Laminar flow" (sealed): its form "laminar" links. |
| 70 | Equipotential | science | physics | "equipotential" (1) | Thermal: field-notes | no | Thermal, field notes. | A new term, "Equipotential" (sealed): its form "equipotential" links. |
| 71 | Meniscus (physics) | science | physics | "meniscus" (3), "mēniskos" (1) | Meniscus: synthesis, crafting | no | "meniscus" lowercase and mēniskos (Greek); the capitalized name is the face's. | A new term, "Meniscus" (sealed): its forms "meniscus" and "mēniskos" link; the capitalized name is the face's. |
| 72 | Thermal (meteorology) | science | physics | "thermal" (4), "atmospheric thermal" (1) | Athanor: formulation; Thermal: synthesis, crafting, reflections, field-notes | no | Lowercase uses only; the capitalized name is the face's. "thermal presence" (Athanor, formulation) is the adjective. | A new term, "Thermal" (sealed): its forms "atmospheric thermal", "a thermal" and "rising thermal" link. Bare "thermal" stays bare under the operator's guard: it is also an adjective ("thermal presence"), and the capitalized name is the face's. |
| 73 | Centripetal | science | physics | "centripetal" (3) | Athanor: synthesis, crafting; Thermal: synthesis | no | Athanor and Thermal. | None: ordinary English as the pages use it ("centripetal loop", "that centripetal wind", "centripetal consolidation"), figurative or descriptive. |
| 74 | Thermodynamic | science | physics | "thermodynamic" (1) | Thermal: field-notes | no | Thermal, field notes. | None: ordinary English as the page uses it ("a single thermodynamic circuit", Thermal's field notes), figurative. |
| 75 | Harmonic, unison, sustain | science | physics | "harmonic" (1), "acoustic unison" (1), "sustain" (1) | Unison: synthesis, crafting | no | Acoustics in Unison's synthesis and crafting. | None: ordinary English as the pages use it ("acoustic unison", "one sustained harmonic", "the radial sustain of a struck bell"), among Unison's acoustic images. |
| 76 | Amplitude modulation | science | physics | "amplitude modulation" (1) | Unison: field-notes | no | Unison, field notes. | A new term, "Amplitude modulation" (sealed): its form "amplitude modulation" links. |
| 77 | Fourier transform | science | none on the list (mathematics) | "Fourier transform" (1) | Cupel: field-notes | no | Mathematics; no lineage on the list holds it. | A new term, "Fourier transform" (sealed): its form "Fourier transform" links. |
| 78 | Nadir and zenith | science | none on the list (astronomy) | "nadir" (5), "zenith" (5), "Zenith" (2), "local vertical" (1) | Nadir: crafting, reflections; Thermal: crafting, reflections; Unison: crafting | no | Lowercase uses and "Zenith" (Nadir's date aperture); the capitalized "Nadir" is the face's name. | A new term, "Zenith and nadir" (sealed): its forms "nadir", "zenith" and "Zenith" link; the capitalized "Nadir" is the face's name. "local vertical" stays bare: ordinary English in Nadir's crafting. |
| 79 | Cybernetic | science | computing | "cybernetic" (1), "topology" (1) | Datum Zero: formulation | no | "Its topology is cybernetic and relational" (Datum Zero, formulation). | None: ordinary English as the page uses it ("Its topology is cybernetic and relational"), figurative, in Datum Zero's formulation. |
| 80 | Electrolytic copper | science | none on the list (metallurgy) | "electrolytic" (3) | Datum Zero: crafting, reflections, field-notes | no | Metallurgy; Datum Zero. | None: ordinary English as the pages use it (the dial's copper, "the physical metal of electrical earthing rods"); Earth's definition carries the earthing. |
| 81 | Boolean subtraction | science | computing | "boolean" (2), "Boolean" (1) | Tide Basin: reflections; Meniscus: crafting; Cupel: crafting | no | Geometry's boolean operations. | None: ordinary English of drawn geometry ("carved by boolean subtraction", "an offset boolean aperture"), in the crafting sections' own vocabulary of graphics; no term of art is at stake. |
| 82 | SHA-256 | science | computing | "SHA-256" (12) | Install: main, salt-and-void, panthera, datum-zero, tide-basin, meniscus, nadir, cupel, athanor, thermal, unison; Colophon: main | no | A hash function, by its standard (FIPS 180-4). | A new term, "SHA-256" (sealed): its form "SHA-256" links. |
| 83 | Watch Face Push | science | computing | "Watch Face Push" (1) | Install: main | no | Android's API for installing faces. | A new term, "Watch Face Push" (sealed), its form "Watch Face Push". It links from no page: the Install page's one use is broken across a line of the copy ("Watch Face" / "Push package"), which the render does not match, as with the home page's "the vessel" (below). Found on 2026-12-01, reading the list for the report. |
| 84 | Package (APK) | science | computing | "package.apk" (20), "Package" (10), "package" (4) | Salt & Void: main; Panthera: main; Datum Zero: main; Tide Basin: main; Meniscus: main; Nadir: main; Cupel: main; Athanor: main; Thermal: main; Unison: main; Install: main, salt-and-void, panthera, datum-zero, tide-basin, meniscus, nadir, cupel, athanor, thermal, unison; Colophon: main | no | An Android package; "package.apk" is a file's name and "Package" a label, in the entries' head and on the Install page. | None: a proper name or a label. "package.apk" is a file's name, "Package" a label in the entries' head and on the Install page, and "package" there is ordinary English ("A package is a face and nothing else"). |
| 85 | API level | science | computing | "API level" (1) | Install: every_package | no | Android's API level, on the Install page. | A new term, "API level" (sealed), its form "API level". It links from no page: its one use stands in each package's data list ("Wear OS 6 or later (API level 36)"), which the render never links. Found on 2026-12-01, reading the list for the report. |
| 86 | Permission (Android) | science | computing | "permission" (1), "Permissions" (1) | Install: main, every_package | no | Android's permissions. | None: ordinary English as the page uses it ("it declares no permission"), on the Install page. |
| 87 | Pinned commit | science | computing | "pinned commit" (1) | Colophon: main | no | On the colophon. | None: ordinary English as the colophon uses it ("wff_web at a pinned commit"); the wff_web term carries the renderer. |
| 88 | Parasympathetic, sympathetic | physiology | physiology | "parasympathetic" (2), "sympathetic" (1) | Datum Zero: synthesis, crafting; Nadir: synthesis | no | The autonomic nervous system's two branches. | A form of a present term, "Autonomic nervous system" (sealed): "parasympathetic" links, with "autonomic". Bare "sympathetic" stays bare under the operator's guard: it is common English, and its one use ("the excess sympathetic heat", Datum Zero's synthesis) stands beside the linked term. |
| 89 | Autonomic | physiology | physiology | "autonomic" (4) | Meniscus: formulation; Nadir: function, synthesis; The Hub: pass-1-the-body | no | Meniscus, Nadir, and Pass 1 on the Hub. | A new term, "Autonomic nervous system" (sealed): its form "autonomic" links. |
| 90 | Fascia | physiology | physiology | "fascia" (2) | Meniscus: formulation; Unison: synthesis | no | Meniscus and Unison. | A new term, "Fascia" (sealed): its form "fascia" links. |
| 91 | Homeostasis | physiology | physiology | "homeostasis" (2) | Unison: function; The Hub: vyana | no | Unison, and Vyāna's line on the Hub. | A new term, "Homeostasis" (sealed): its form "homeostasis" links. |
| 92 | Neuromuscular | physiology | physiology | "neuromuscular" (3) | Datum Zero: function, synthesis | no | Datum Zero. | None: ordinary English as the pages use it ("chronic neuromuscular bracing", "neuromuscular release"), anatomy's plain word. |
| 93 | Pharyngeal | physiology | physiology | "pharyngeal" (1) | Thermal: synthesis | no | Thermal. | None: ordinary English as the page uses it (one use, Thermal's synthesis: "opens the pharyngeal channel"), anatomy's plain word. |
| 94 | Pelvic floor | physiology | physiology | "pelvic floor" (2) | Datum Zero: synthesis; Nadir: synthesis | no | Anatomy; plain enough to set aside if the sort finds it so. | None: ordinary English as the pages use it ("jaw, diaphragm, shoulders, and pelvic floor"), anatomy's plain word. |
| 95 | Nerve tone | physiology | physiology | "nerve tone" (1) | Unison: synthesis | no | Likely vagal tone; to settle. | None: ordinary English as the page uses it (one use, Unison's synthesis: "circulation, fascia, nerve tone, and skin surface"). |
| 96 | Postpositive | grammar | grammar | "postpositive" (1) | Salt & Void: formulation | no | Salt & Void, formulation. | A new term, "Postpositive" (sealed): its form "postpositive" links. |
| 97 | Past participle | grammar | grammar | "past participle" (1) | Cupel: formulation | no | Cupel, formulation. | A new term, "Past participle" (sealed): its form "past participle" links. |
| 98 | Preposition | grammar | grammar | "preposition" (1) | Datum Zero: formulation | no | Datum Zero, formulation. | A new term, "Preposition" (sealed): its form "preposition" links. |
| 99 | Clause | grammar | grammar | "Clauses" (9), "clause" (4), "clauses" (1) | Salt & Void: crafting; Panthera: crafting, reflections; Tide Basin: crafting; Meniscus: crafting; Nadir: crafting; Cupel: crafting; Athanor: crafting; Thermal: crafting; Unison: crafting; Method: main | no | Symbolic reduction's own sense: a statement of intent is divided into its clauses. | A new term, "Clause", the site's own by the operator's ruling (2026-12-01): its forms "Clauses", "clause", and "clauses" link, and its definition says that the method uses the word for the verbless parts of a statement of intent, not in grammar's sense, and intends it. |
| 100 | Vocalic | grammar | grammar | "vocalic" (2) | Athanor: formulation; Thermal: formulation | no | Athanor and Thermal, formulation. | A new term, "Vocalic" (sealed): its form "vocalic" links. |
| 101 | Shared spine | the site's own | (own) | "spine" (5), "Shared spine" (1) | Panthera: crafting; Datum Zero: crafting, reflections; Thermal: synthesis | no | Panthera's own label for the recurring radicals. "spine" bare is common ("the vertical spine", "buoys the spine"). | A new term, "Shared spine" (the site's own): its forms "Shared spine" and "shared spine" link. Bare "spine" stays bare under the operator's guard: it is common English ("the vertical spine", "buoys the spine"). |
| 102 | Consonant matrix | the site's own | (own) | "Consonant matrix" (1), "matrix" (1) | Panthera: crafting | no | Panthera's label for its 10 consonants. | A new term, "Consonant matrix" (the site's own): its forms "Consonant matrix" and "consonant matrix" link. Bare "matrix" stays bare: common English. |
| 103 | Radical (a reduced letter) | the site's own | (own) | "radicals" (1), "radical" (1) | Panthera: crafting, reflections | no | "core radicals", "every reduced radical" (Panthera). | A new term, "Radical" (the site's own): its forms "radicals" and "radical" link, in Panthera. |
| 104 | Sigil node | the site's own | (own) | "sigil nodes" (1), "sigil glyphs" (1) | Salt & Void: crafting, field-notes | no | Salt & Void's six; already named in the definitions of Shoal and the Kinetic Watch-Mounted Sweep. | A new term, "Sigil node" (the site's own): its forms "sigil nodes" and "sigil glyphs" link. |
| 105 | Full unique set | the site's own | (own) | "unique letters" (14), "Full unique set" (8) | Salt & Void: crafting; Tide Basin: crafting; Meniscus: crafting; Nadir: crafting; Cupel: crafting; Athanor: formulation, crafting; Thermal: crafting; Unison: formulation, crafting | no | The crafting sections' label. | A new term, "Full unique set" (the site's own): its forms "Full unique set" and "full unique set" link. "unique letters" stays bare: ordinary English as the crafting sections use it. |
| 106 | Letter-space | the site's own | (own) | "letter-space" (3) | Panthera: formulation; Athanor: formulation; Thermal: formulation | no | The letters a statement keeps, as a space. | A new term, "Letter-space" (the site's own): its form "letter-space" links. |
| 107 | Charging tail | the site's own | (own) | "charging tail" (4) | Athanor: function, synthesis; Thermal: function; Unison: function | no | The last three vāyus (Athanor, Thermal, Unison). | A form of Charging (2026-12-01, the audit): "charging tail" links to the Braid's second movement, whose three charges follow one another there. |
| 108 | Strand (clearing, charging) | the site's own | (own) | "strand" (12), "strands" (1) | Tide Basin: function; Cupel: synthesis, reflections; Athanor: reflections; The Hub: main; East: sarasvati; South: mahakala; West: mudita; North: upekkha | no | A pass's clearing or charging strand. | None: carried within other terms' definitions. The Pass definition gives a pass's clearing and charging strands, and Clearing and Charging name the two; "strand" is common English and stays bare under the operator's guard. |
| 109 | Somatic cue, somatic anchor | the site's own | (own) | "somatic cue" (2), "somatic anchor" (1) | Panthera: reflections; Datum Zero: reflections; Nadir: reflections | no | Panthera, Datum Zero and Nadir's reflections. | None: carried within another term's definition. The Kinetic Watch-Mounted Launch's definition carries "a quiet somatic cue"; "somatic anchor" (Panthera's reflections) is ordinary English as used. |
| 110 | The Wheel | the site's own | (own) | "the Wheel" (24), "The Wheel" (4) | Salt & Void: function, synthesis; Panthera: function, formulation; Datum Zero: function, synthesis; Tide Basin: function; Meniscus: function, synthesis; Nadir: function; Cupel: function; Athanor: function; Thermal: function; Unison: function; Home: main; Method: main; Install: main; Colophon: main; The Hub: banishing; East: sarasvati; South: mahakala; West: mudita; North: upekkha | no | The site's own name for the sequence; whether to link it is for the sort. | None: the site's own name for itself, whose pages present it; the Domain, Quarter, and Pass definitions carry its parts. |
| 111 | Face | the site's own | (own) | "face" (26), "faces" (7), "Face" (4) | Datum Zero: crafting; Meniscus: reflections; Cupel: reflections; Athanor: reflections; Thermal: formulation, reflections; Unison: reflections, field-notes; Home: main; Method: main; Install: main, every_package; Colophon: main | no | The site's watch face; whether a term at all is for the sort. | None: ordinary English as the pages use it (a watch's face); each face links by its own name to its place on the Wheel. |
| 112 | Seed | the site's own | (own) | "seed" (1) | Home: main | no | "An anchor seed" (home's Wheel key) already has its term. | A form of a present term: the one use, "An anchor seed" in the home page's Wheel key, links through Anchor seed's form "anchor seed". Bare "seed" stays bare under the operator's guard: it is common English. |
| 113 | Layer (of a Quarter) | the site's own | (own) | "layers" (6), "layer" (3) | Datum Zero: synthesis; Unison: synthesis, crafting; East: sarasvati; South: mahakala; West: mudita; North: upekkha | no | The four layers of a Quarter; Datum Zero's and Unison's "layer" are ordinary ("two layers of the same hardware", "the vital layer"). | A new term, "Layer" (the site's own): its form "four layers" links. Bare "layer" and "layers" stay bare under the operator's guard: Datum Zero's and Unison's uses are ordinary ("two layers of the same hardware", "the vital layer"). |
| 114 | Braided pyramid | the site's own | (own) | "braided pyramid" (4) | East: sarasvati; South: mahakala; West: mudita; North: upekkha | no | The four layers' text. | A form of a present term: "braided" joins The Braid, so that "braided pyramid" links through it. |
| 115 | The Center | the site's own | (own) | "Center" (4) | East: sarasvati; South: mahakala; West: mudita; North: upekkha | no | "back to the Center" (the fourth layer's line) names the Hub. | A form of a present term: "the Center" joins The Hub, so that "back to the Center" (the fourth layer's line) links. |
| 116 | Biometric launch | the site's own | (own) | "Biometric Watch-Mounted Launch" (1), "Biometric" (1) | Panthera: crafting, reflections | no | Panthera's "Kinetic/Passive Biometric Watch-Mounted Launch": Launch links, and Biometric is the variant. | A form of a present term: "Launch" joins the Kinetic Watch-Mounted Launch, so that Panthera's "Kinetic/Passive Biometric Watch-Mounted Launch" links at "Launch", and "Biometric" stays the variant. |
| 117 | Anattā | a tradition's word | buddhism | "anattā" (2) | Diaphane: synthesis, formulation | no | "*suññatā* corresponds to *anattā* (non-self)". | Still to come, with Diaphane's own glossary pass: the entry reached `main` after the outside review had read the once-over's list, so its new terms follow the once-over as the routine's quick revision for the entry, with their own reading, and the word reads bare until then. |
| 118 | Svabhāva-śūnyatā | a tradition's word | buddhism | "svabhāva-śūnyatā" (1) | Diaphane: synthesis | no | Emptiness of own-nature, the Mahāyāna's term, which the entry sets beside the Pāli canon's *suññatā*. | Still to come, with Diaphane's own glossary pass: the entry reached `main` after the outside review had read the once-over's list, so its new terms follow the once-over as the routine's quick revision for the entry, with their own reading, and the word reads bare until then. |
| 119 | Zang thal | a tradition's word | buddhism | "zang thal" (1) | Diaphane: synthesis | no | Dzogchen's term ("unobstructed transparency"). | Still to come, with Diaphane's own glossary pass: the entry reached `main` after the outside review had read the once-over's list, so its new terms follow the once-over as the routine's quick revision for the entry, with their own reading, and the word reads bare until then. |
| 120 | Ākāśa | a tradition's word | to be found: a Sanskrit word in a Buddhist passage | "ākāśa" (1) | Diaphane: formulation | no | "spatial metaphors of open sky (*ākāśa*)". Its lineage is settled with its source. | Still to come, with Diaphane's own glossary pass: the entry reached `main` after the outside review had read the once-over's list, so its new terms follow the once-over as the routine's quick revision for the entry, with their own reading, and the word reads bare until then. |
| 121 | Mystery hands | horology | horology | "mystery hour and minute hands" (1) | Diaphane: crafting | no | Hands that float with no visible link to the movement. The phrase the entry writes splits the term, so its form is chosen with the term. | Still to come, with Diaphane's own glossary pass: the entry reached `main` after the outside review had read the once-over's list, so its new terms follow the once-over as the routine's quick revision for the entry, with their own reading, and the word reads bare until then. |
| 122 | Pinion | horology | horology | "pinion" (2) | Diaphane: crafting, reflections | no | "no central pinion". The other entries' "pinion cap" is row 41's. | Still to come, with Diaphane's own glossary pass: the entry reached `main` after the outside review had read the once-over's list, so its new terms follow the once-over as the routine's quick revision for the entry, with their own reading, and the word reads bare until then. |

## Read and set aside

Words a reader might take for terms of art, read in place and judged not
to be candidates here.

| Word | Where | Why it is not a candidate |
|---|---|---|
| Yogic anatomy | Unison: synthesis, formulation | A descriptive phrase ("classical yogic anatomy"), not a term; the terms it introduces have rows of their own. |
| Crucible | Cupel: crafting, reflections; Thermal: reflections | Ordinary English as used: a vessel of the dial's furnace imagery, not an operation. |
| Distillation | Cupel: crafting | Names the dial's motion ("distillation loop", "distillate bead"), not the operation; ordinary as used. |
| Sigil craft and the forgetting of the encoding | Unison: field-notes | "Traditional sigil craft" (Unison, field notes) is description: Sigil links, and the doctrine it names (that the encoding is forgotten) is Spare's, carried by the Austin Osman Spare and Sigil terms. |
| Formula (Spare's) | Panthera: formulation; Meniscus: field-notes; Thermal: field-notes; Method: main | Ordinary English in every use ("his formula", "a fixed design formula", "an abstract formula", "the opening formula"). |
| Equanimity | Home: main; Method: main | The English gloss of upekkhā in an archetype's example; ordinary English, and the guard keeps it bare. |
| Archangels of the Quarters | Home: main; East: raphael; South: michael; West: gabriel; North: uriel | Seed names (Raphael, Michael, Gabriel, Uriel) standing in their own places on the Quarters and the home page's Wheel; no prose uses them. The Quarter's definition will carry them under the Lesser Banishing Ritual of the Pentagram. |
| Hermetic | East: sarasvati; South: mahakala; West: mudita; North: upekkha | Names a tradition, not a term of art (the Quarters' layers line: "Hermetic, Tantric, or mythic intelligences"). |
| Tantric | East: sarasvati; South: mahakala; West: mudita; North: upekkha | Names a tradition, not a term of art (the Quarters' layers line). |
| Widdershins | Salt & Void: crafting | Already a term, and links where used (Salt & Void, crafting). |
| The Stoics | Home: main; The Hub: epoche, apatheia, ataraxia | Names a school ("the Stoics' calm", a set heading on the Hub, which does not link). |
| Remembrance (dhikr) | The Hub: dhikr | The English gloss in Dhikr's own line; the working's name is the term, and the Wheel links it. |
| Shui | Home: main; West: shui | A seed's name, in its own place on the West and the home page's Wheel. |
| Receptacle (Timaeus) | Home: main | Stands only in Chora's own sentence on the home page, which defines Chora and links it. |
| Obelisks (hour) | Salt & Void: crafting | Description of Salt & Void's indices ("12 radial hour obelisks"), not a term of horology. |
| Phase (of matter) | Meniscus: formulation | Ordinary English as used ("a phase-shift", "a physical phase, LIQUID"). |
| Oxidize | Cupel: synthesis, crafting; Unison: crafting | Ordinary English as used ("base metal oxidizes", "oxidized-bronze", "oxidized verdigris-bronze"). |
| Light mode | Athanor: field-notes; Thermal: crafting | Ordinary English of screens ("light-mode dial", "light-mode ivory chapter ring"). |
| Sine (cycle, wave, pulse, envelope) | Salt & Void: crafting; Panthera: crafting; Tide Basin: crafting, reflections; Meniscus: crafting; Athanor: crafting; Thermal: crafting; Unison: crafting, field-notes | Ordinary mathematics, naming the shape of a dial's motion ("a 10-second sine cycle", "a cosine pulse"); the envelope it shapes has its own row. |
| Opacity | Salt & Void: crafting; Panthera: crafting; Tide Basin: crafting, reflections; Meniscus: crafting; Nadir: crafting, reflections; Thermal: crafting; Unison: crafting | Ordinary English of screens and paint, in the crafting sections' and reflections' descriptions of motion. |
| Syntax | Cupel: formulation; Athanor: formulation | Ordinary English as used ("Its syntax pairs...", "Its syntax holds..."). |
| Hydraulic | Tide Basin: formulation | Figurative and ordinary ("a continuous hydraulic motion"). |
| The graphics of the crafting sections | Meniscus: crafting; Nadir: crafting; Cupel: crafting; Athanor: crafting; Thermal: crafting, reflections; Unison: crafting, reflections | The ordinary vocabulary of drawn surfaces (gradients, inset and drop shadows, bevels) in which the crafting sections describe a dial; no term of art is at stake. |
| Hairline | Panthera: crafting; Datum Zero: crafting, reflections; Tide Basin: crafting; Meniscus: crafting; Nadir: crafting; Cupel: crafting; Unison: crafting | Ordinary English for a thin line, as every use is ("a hairline blue ring", "hairline copper bars"). |
| Ticks | Datum Zero: crafting; Tide Basin: crafting; Nadir: crafting; Athanor: crafting; Thermal: crafting; Unison: crafting | Ordinary English for a dial's small marks ("12 hour ticks", "7 short gold ticks"). |
| Faceted blades | Salt & Void: crafting; Tide Basin: crafting | Description of a hand's surface ("faceted silver blades"); the hands' shapes of horology have rows of their own. |
| Assimilation | Nadir: function; Cupel: synthesis; Athanor: function, synthesis, formulation; Thermal: function; Unison: synthesis; The Hub: samana | Ordinary English as used, the gloss of Samāna's function ("core assimilation"). |
| Tone | Panthera: crafting; Athanor: synthesis; Thermal: field-notes; Unison: synthesis | Ordinary English as used ("balancing heat, tone, and nervous steadiness"); Unison's "nerve tone" has its row. |
| Substrate | Datum Zero: synthesis; Tide Basin: reflections; Athanor: field-notes | Ordinary English as used ("a living substrate", "when code is the substrate"). |
| Metabolic, metabolize | Nadir: synthesis; Cupel: synthesis; Athanor: function, synthesis; Thermal: synthesis; Unison: synthesis | Ordinary English as used ("metabolic warmth", "metabolize cleanly"). |
| Adjective, qualifier | Salt & Void: formulation; Datum Zero: formulation; Nadir: formulation | Ordinary grammar of everyday English. |
| Consonant, vowel | Salt & Void: crafting; Panthera: crafting; Datum Zero: crafting; Tide Basin: crafting; Nadir: crafting; Cupel: crafting; Athanor: formulation, crafting; Thermal: formulation, crafting; Unison: formulation, crafting; Method: main | Ordinary English; the method's counts use the words plainly. |
| Copula | none of the gathered pages | Named by the brainstorm, but on none of the gathered pages; nothing to link. |
| Charging loop | Datum Zero: reflections | "a passive charging loop" (Datum Zero, reflections): Charging links, and the phrase is description, not a term. |
| Kinetic choreography | Salt & Void: crafting; Panthera: crafting; Datum Zero: crafting; Tide Basin: crafting; Meniscus: crafting; Nadir: crafting; Cupel: crafting; Athanor: crafting; Thermal: crafting; Unison: crafting | Already a term, and links where used. |
| Operational field | Salt & Void: synthesis; Panthera: synthesis | Description ("the operational field", "the operational container"), not a term. |
| Dzogchen | Diaphane: synthesis | Names a tradition ("in Dzogchen terms"), not a term of art; its term, *zang thal*, is row 119. |
| Diaphanēs | Diaphane: crafting | The Greek word the entry's name honors, in the crafting section's opening line: an etymology, not a term the page uses. |
| *Suññaṃ attena vā attaniyena vā* | Diaphane: synthesis | A quotation of the canon's Pāli, glossing *suññatā*, not a term. |
| Reticle | Diaphane: crafting | Description of the seconds indicator's shape ("a hollow cobalt-blue diamond reticle"). |
| Aperture | Diaphane: crafting | Ordinary English as used ("the inner aperture rim", "the open 9-segment central aperture"); the Date aperture keeps its own phrase. |
| Transit loop | Diaphane: crafting | Description ("a 17-second continuous transit loop"), as the charging loop is. |

## The present terms and where they link now

From the helper's list before the once-over: each present term that links
from a gathered page, with the forms that link and the pages they link on.
The audit of every present form (the skill's step 3) starts from it. Four
present terms link from no gathered page: Anchor seed (the home page's
Wheel key writes "An anchor seed", in a legend the render does not link),
Bare life (linked from nowhere since site-door, and Zoe's case with it),
Pu (whose one use is the seed's own name), and the glossary's own heading.

| Term | Forms that link, and where |
|---|---|
| ambient-mode | Salt & Void ("ambient mode"); Panthera ("ambient mode"); Datum Zero ("ambient mode"); Tide Basin ("ambient mode"); Meniscus ("ambient mode"); Nadir ("ambient mode"); Cupel ("ambient mode"); Athanor ("ambient mode"); Thermal ("ambient mode"); Unison ("ambient mode"); Method ("ambient mode") |
| apex | Salt & Void ("apex"); Panthera ("apex"); The Hub ("apex") |
| archetype | Salt & Void ("archetypes"); Panthera ("archetype"); Datum Zero ("archetypal"); Tide Basin ("archetypal"); Meniscus ("archetypal"); Nadir ("archetypal"); Cupel ("archetypal"); Athanor ("archetypal"); Thermal ("archetypal"); Unison ("archetypal"); Home ("archetype"); Method ("archetype") |
| austin-osman-spare | Panthera ("Spare"); Datum Zero ("Spare"); Method ("Austin Osman Spare") |
| bala | The Hub ("bala") |
| banishing | Salt & Void ("banishing"); Datum Zero ("banishing") |
| baseline-vacuity | Salt & Void ("baseline vacuity") |
| carrier-seal | Salt & Void ("carrier seal"); Panthera ("carrier seal") |
| charging | Panthera ("charging"); Datum Zero ("charging"); Athanor ("charging"); Thermal ("charging"); Unison ("charging"); Home ("charged"); East ("charging"); The Hub ("charging"); North ("charging"); South ("charging"); West ("charging") |
| chora | Salt & Void ("Chora"); Home ("Chora"); The Hub ("Chora") |
| clearing | Salt & Void ("clearing"); Panthera ("cleared"); Tide Basin ("cleared"); Cupel ("clearing"); Athanor ("clearing"); Unison ("clearing"); Home ("cleared"); East ("clearing"); The Hub ("cleared"); North ("clearing"); South ("clearing"); West ("clearing") |
| core-payload | Salt & Void ("core payload"); Datum Zero ("core payload"); Tide Basin ("core payload"); Nadir ("core payload"); Cupel ("core payload"); Athanor ("core payload"); Thermal ("core payload"); Unison ("core payload") |
| domain | Home ("five domains") |
| engine | Salt & Void ("Engine"); Panthera ("Engine"); Datum Zero ("Engine"); Tide Basin ("Engine"); Meniscus ("Engine"); Nadir ("Engine"); Cupel ("Engine"); Athanor ("Engine"); Thermal ("Engine"); Unison ("Engine") |
| escape-wheel | Colophon ("Escape Wheel"); Salt & Void ("Escape Wheel"); Panthera ("Escape Wheel"); Datum Zero ("Escape Wheel"); Tide Basin ("Escape Wheel"); Meniscus ("Escape Wheel"); Nadir ("Escape Wheel"); Cupel ("Escape Wheel"); Athanor ("Escape Wheel"); Thermal ("Escape Wheel"); Unison ("Escape Wheel") |
| free-belief | Datum Zero ("free belief") |
| glance-test | Panthera ("Glance Test"); Datum Zero ("Glance Test"); Method ("Glance Test") |
| horological-transmutation | Salt & Void ("Horological Transmutation"); Panthera ("Horological Transmutation"); Datum Zero ("Horological Transmutation"); Tide Basin ("Horological Transmutation"); Meniscus ("Horological Transmutation"); Nadir ("Horological Transmutation"); Cupel ("Horological Transmutation"); Athanor ("Horological Transmutation"); Thermal ("Horological Transmutation"); Unison ("Horological Transmutation"); Method ("Horological transmutation") |
| iddhipada | The Hub ("iddhipāda") |
| jhana | The Hub ("jhāna") |
| kia | Panthera ("Kia"); Datum Zero ("Kia"); Meniscus ("Kia"); Cupel ("Kia") |
| kinetic-choreography | Salt & Void ("Kinetic choreography"); Panthera ("kinetic choreography"); Datum Zero ("Kinetic choreography"); Tide Basin ("Kinetic choreography"); Meniscus ("Kinetic choreography"); Nadir ("Kinetic choreography"); Cupel ("Kinetic choreography"); Athanor ("Kinetic choreography"); Thermal ("Kinetic choreography"); Unison ("Kinetic choreography") |
| kinetic-watch-mounted-launch | Panthera ("Launch"); Datum Zero ("Kinetic Watch-Mounted Launch") |
| kinetic-watch-mounted-sweep | Salt & Void ("Kinetic Watch-Mounted Sweep") |
| lust-of-result | Datum Zero ("lust of result"); Meniscus ("lust of result"); Thermal ("lust of result"); Unison ("lust of result"); The Hub ("lust of result") |
| madhya | The Hub ("madhya") |
| morphology | Salt & Void ("Morphology"); Panthera ("Morphology"); Datum Zero ("Morphology"); Tide Basin ("Morphology"); Meniscus ("Morphology"); Nadir ("Morphology"); Cupel ("Morphology"); Athanor ("Morphology"); Thermal ("Morphology"); Unison ("Morphology") |
| neither-neither | Thermal ("Neither-Neither") |
| nivarana | The Hub ("nīvaraṇa") |
| oled | Salt & Void ("OLED"); Panthera ("OLED"); Datum Zero ("OLED"); Meniscus ("OLED"); Nadir ("OLED"); Cupel ("OLED"); Athanor ("OLED"); Thermal ("OLED"); Unison ("OLED") |
| parametric-encoding | Datum Zero ("Parametric encoding"); Meniscus ("parametric encoding"); Nadir ("parametric encoding"); Cupel ("Parametric encoding"); Athanor ("Parametric encoding"); Thermal ("Parametric encoding"); Unison ("Parametric encoding") |
| parampara | Home ("paramparā") |
| pass | Panthera ("Pass"); Datum Zero ("Pass"); Tide Basin ("Pass"); Meniscus ("Pass"); Nadir ("Pass"); Cupel ("Pass"); Athanor ("Pass"); Thermal ("Pass"); Unison ("Pass"); East ("Its passes"); The Hub ("Its passes"); North ("Its passes"); South ("Its passes"); West ("Its passes") |
| passive-kinetic-somatic-loop | Tide Basin ("Passive Kinetic Somatic Loop"); Meniscus ("Passive Kinetic Somatic Loop"); Nadir ("Passive Kinetic Somatic Loop"); Cupel ("Passive Kinetic Somatic Loop"); Athanor ("Passive Kinetic Somatic Loop"); Thermal ("Passive Kinetic Somatic Loop"); Unison ("Passive Kinetic Somatic Loop") |
| prayer | Colophon ("prayer"); Salt & Void ("Prayer"); Panthera ("Prayer"); Datum Zero ("Prayer"); Tide Basin ("Prayer"); Meniscus ("Prayer"); Nadir ("Prayer"); Cupel ("Prayer"); Athanor ("Prayer"); Thermal ("Prayer"); Unison ("Prayer") |
| prayer-wheel | Colophon ("prayer wheel") |
| psychic-censor | Datum Zero ("conscious censor") |
| quarter | Panthera ("Quarters"); Home ("Quarters"); East ("Quarter"); The Hub ("Quarters"); North ("Quarter"); South ("Quarter"); West ("Quarter") |
| sanbao | The Hub ("sanbao") |
| shoal | Salt & Void ("shoal") |
| sigil | Salt & Void ("sigil"); Panthera ("sigil"); Datum Zero ("sigil"); Tide Basin ("sigil"); Meniscus ("sigil"); Nadir ("sigil"); Cupel ("sigil"); Athanor ("sigil"); Thermal ("sigil"); Unison ("sigil"); Method ("sigil") |
| silsila | Home ("silsila") |
| solve | Datum Zero ("solve"); Tide Basin ("solve"); Meniscus ("solve"); Cupel ("solve"); Athanor ("solve"); The Hub ("solve") |
| somatic-voltage | Salt & Void ("somatic voltage"); Panthera ("somatic voltage"); The Hub ("somatic voltage") |
| spanda | The Hub ("spanda") |
| spare-direct | Salt & Void ("Spare Direct"); Panthera ("Spare Direct"); Datum Zero ("Spare Direct"); Tide Basin ("Spare Direct"); Meniscus ("Spare Direct"); Nadir ("Spare Direct"); Cupel ("Spare Direct"); Athanor ("Spare Direct"); Thermal ("Spare Direct"); Unison ("Spare Direct") |
| statement-of-intent | Salt & Void ("Statement of intent"); Panthera ("Statement of intent"); Datum Zero ("statement of intent"); Tide Basin ("statement of intent"); Meniscus ("statement of intent"); Nadir ("statement of intent"); Cupel ("Statement of intent"); Athanor ("Statement of intent"); Thermal ("Statement of intent"); Unison ("Statement of intent"); Method ("statement of intent") |
| stealth | Salt & Void ("Stealth"); Panthera ("Stealth"); Datum Zero ("Stealth"); Tide Basin ("Stealth"); Meniscus ("Stealth"); Nadir ("Stealth"); Cupel ("Stealth"); Athanor ("Stealth"); Thermal ("Stealth"); Unison ("Stealth") |
| symbolic-reduction | Salt & Void ("Symbolic Reduction"); Panthera ("Symbolic Reduction"); Datum Zero ("Symbolic Reduction"); Tide Basin ("Symbolic Reduction"); Meniscus ("Symbolic Reduction"); Nadir ("Symbolic Reduction"); Cupel ("Symbolic Reduction"); Athanor ("Symbolic Reduction"); Thermal ("Symbolic Reduction"); Unison ("Symbolic Reduction"); Method ("Symbolic reduction") |
| tahliya | The Hub ("taḥliya") |
| takhliya | The Hub ("takhliya") |
| the-brahmaviharas | Salt & Void ("Brahmavihāras") |
| the-braid | Panthera ("braided"); Tide Basin ("braided"); Nadir ("the Braid"); Cupel ("the Braid"); Athanor ("the Braid"); Unison ("the Braid"); Home ("The Braid"); East ("braided"); The Hub ("braided"); North ("braided"); South ("braided"); West ("braided") |
| the-hub | Salt & Void ("Hub"); Panthera ("Hub"); Unison ("Hub"); Home ("Hub"); East ("Hub"); The Hub ("Hub"); North ("Hub"); South ("Hub"); West ("Hub") |
| three-veils-of-negative-existence | The Hub ("three veils of negative existence") |
| tonos | The Hub ("tonos") |
| tzimtzum | The Hub ("tzimtzum and inflow") |
| vayus | Datum Zero ("five vāyus"); Tide Basin ("five vāyus"); Nadir ("five vāyus"); Cupel ("five vāyus"); Athanor ("five vāyus"); Thermal ("five vāyus"); Unison ("five vāyus"); The Hub ("five vāyus") |
| verbless | Salt & Void ("verbless"); Method ("verbless") |
| vessel | Salt & Void ("the vessel"); Panthera ("the vessel"); Datum Zero ("ritual vessel"); Cupel ("the vessel"); The Hub ("the vessel") |
| vimokkhamukha | The Hub ("vimokkhamukha") |
| ward-geometry | Salt & Void ("ward geometry") |
| watch-face-format | Colophon ("Watch Face Format"); Install ("Watch Face Format") |
| wear-os | Home ("Wear OS"); Install ("Wear OS") |
| wff-web | Colophon ("wff_web") |
| widdershins | Salt & Void ("Widdershins") |
| working | Salt & Void ("working"); Panthera ("working"); Datum Zero ("working"); Tide Basin ("working"); Meniscus ("working"); Nadir ("working"); Cupel ("working"); Athanor ("working"); Thermal ("working"); Unison ("working"); Home ("workings"); Method ("working"); The Hub ("workings") |
| wu | The Hub ("wu") |
| wu-wei | Home ("wu wei") |
| zero-point | Salt & Void ("zero point"); Home ("zero point"); The Hub ("zero point") |
| zoe | Home ("Zoe"); The Hub ("Zoe") |
| zos | Panthera ("Zos"); Tide Basin ("Zos"); Meniscus ("Zos"); Athanor ("Zos"); Thermal ("Zos"); Unison ("Zos") |

## Uses the present forms leave bare

Found in the gathering, for the audit of every present form (the skill's
step 3) to settle:

- **Vessel** links only "the vessel", "The vessel", and "ritual vessel".
  Athanor writes "the self-sustaining vessel" (formulation) and "The
  cleared vessel" (reflections), and Unison "a unified, pervaded somatic
  vessel" (function) and "a single coherent vessel" (synthesis), which may
  be the term and do not link. "the vessel" also links where it is no
  term: Cupel's synthesis and reflections ("in the vessel", the cupel), and
  Meniscus's synthesis writes "the rigid wall of a vessel", a physical
  one.
- **A form broken across a line of the source does not link.** The home
  page's copy writes "The vessel is cleared, then charged" and "the vessel
  is cleared, and the body is charged" with the line ending between "the"
  and "vessel", and the render leaves both bare. No other multi-word form
  of the present glossary is broken so in `entries/`, `site/copy/`, or
  `site/wheel/`. The render's rules of linking are not glossary-pass's to
  change; the finding goes in the once-over's report.

## The present terms of the site's own

Marked `own = true` on 2026-12-01, each read against the method page, the
Wheel's files, and the entries' use. A term is the site's own when it is a
coinage or a tool of the site's, or when its definition gives only the
site's own sense of a word and claims nothing of a tradition: Apex, Anchor
seed, Archetype, Baseline vacuity, The Braid, Carrier seal, Charging,
Clearing, Core payload, Domain, Engine, Escape Wheel, Glance Test,
Horological transmutation, The Hub, Kinetic choreography, Kinetic
Watch-Mounted Launch, Kinetic Watch-Mounted Sweep, Parametric encoding,
Pass, Passive Kinetic Somatic Loop, Prayer, Quarter, Shoal, Somatic
voltage, Spare Direct, Statement of intent, Stealth, Symbolic reduction,
Verbless, Ward geometry, wff_web, Working, and Zero point (34). None links
an outside page; Horological transmutation and Symbolic reduction link the
method page.

Four more are the site's own by the operator's ruling of 2026-12-01, which
the liaison brought (no reason was given; a sourced definition may replace
any of them later). Spanda, Madhya, and Psychic censor are present terms for
which no source was found that opens at the passage in their own tradition:
the one copy that did, for each, was an unauthorized copy of a book in
copyright. Each definition now gives the site's sense and says it is the
site's own. Clause, a new term, names the parts into which the method
divides a statement of intent; its definition says the method uses the word
for these verbless parts, not in grammar's sense, and intends it.

Left to their lineages, since each definition gives a tradition's or a
discipline's account: Banishing ("the classical preliminary operation"),
Sigil, Vessel (with alchemy's vessel of the work), Kia and Zos (Spare's, with
the site's own sentence), Morphology (the study of form), Widdershins,
Ambient mode, OLED, Wear OS, Watch Face Format, Lust of result (from
*Liber AL vel Legis*), Free belief, Neither-Neither, Psychic censor (since
the site's own, above), and Austin Osman Spare, with every term that already names a tradition.
Morphology was later made the site's own as well: its definition now names
only the heading of an entry's section, and no longer the study of form.

Two readings to note. Spare Direct is the site's name for its engine, and
its definition's account of Spare's method rests on the Austin Osman Spare
term, which its form links. The Hub's "in Spirit, or Aether" and Zero
point's "full at the close" are the site's own glosses, which the Wheel's
files do not state in those words. Quarter's definition now reads
"traveled", in the repository's American spelling.

## The audit of the present forms

Every form of every present term was searched for as the render matches it
(whole words, case and all, a phrase across any spacing) in `entries/`,
`site/copy/`, `site/wheel/`, and the glossary's own definitions, and each
use was read, on 2026-12-01. A form stays only where every use is the
term. No form is a working's bare name.

Narrowed:

- **"charging"** (Charging). Two of its nine uses are not the Braid's
  second movement but the charge of a sigil: Panthera's reflections ("an
  automatic cue for charging") and Datum Zero's ("a passive charging
  loop"), a clearing working's. The form becomes its technical phrases:
  "charging tail" (Athanor's, Thermal's, and Unison's functions and
  Athanor's synthesis), "for the charging" (the Hub's telling), and "a charging
  one" (the four layers and the definition of Pass). "Charging" and
  "charged" stay: every use is the term. The link helper's diff against
  the commit before (22 lines) was read whole: each link unmade is one of
  the two sigil uses or is made again by its phrase, on the same page and
  in the same section.

Kept, with the uses read:

- **"working"** and "workings": all 100 uses name a station of the Wheel,
  "three-working charging tail" among them.
- **"clearing"**, "Clearing", and "cleared": every use is the Braid's first
  movement, Tide Basin's "after Datum Zero has cleared the ground" and
  Athanor's "The cleared vessel" among them.
- **"the vessel"**: every use is the vessel the Braid clears and charges,
  or alchemy's vessel of the work. Cupel's reflections ("the metal that
  cupellation leaves in the vessel") is read as the second: the vessel
  that holds the clearing strand's three operations, as the Vessel
  definition's Vase of the Philosophers holds the whole of the work.
- **"solve"**, "transmutation", "braided", "domain" and "domains", "apex",
  "prayer" and "prayers", "Launch", "a pass", "Pass", and "its passes":
  every use is the term. "Transmute" and "braids" are used nowhere.
- **"Hub"**, "Quarter" and "Quarters", "archetype", "archetypes" and
  "archetypal", "sigil", "Spare", "Stealth" and "stealth", "Engine",
  "banishing", "ambient mode", "Kia", "Zos", "Zoe", "Chora", "bala", "wu",
  "vāyu", "zero point" and "zero-point": every use is the term.
  "Zos" also links in the title *Anathema of Zos*, within Austin Osman
  Spare's definition, where it is Spare's own word.
- The other forms are technical phrases or a tradition's words, and every
  use is the term. "Pu" and "Wu Wei" stand only as seeds' names in their
  own places, which do not link.

## The links the once-over makes and unmakes

Read on 2026-12-01, line by line: `sh tools/glossary-links.sh diff
--rendering` against a render of `main` at bb90f9b, made by the site tool
of the commit before the shape rule was switched on, since the present
check refuses `main`'s shapeless glossary (225 lines).

- **Made (191).** Each is a use of a term the once-over wrote or a form it
  added, at the page's first use of it: the new terms of the table, the
  vāyus' members by their full names, the forms of the site's own terms
  ("Clauses", "Full unique set", "four layers", "a charging one", "charging
  tail", "The zero point"), and, in the glossary's own definitions, the
  terms each definition now uses. "Ground" in Datum Zero's formulation and
  "referent" in the Hub's telling were read in place and are the terms.
- **Unmade (34).** Each is made again on the same page by a longer form or
  a member that now comes first ("Vyāna Vāyu" before "five vāyus",
  "Upekkhā" before "Brahmavihāras", "The zero point" before "zero point",
  "charging tail" and "a charging one" before "charging", "Separatio"
  before "solve", "Austin Osman Spare" before "Spare"), or it is one the
  once-over meant to unmake: the two uses of "charging" in Panthera's and
  Datum Zero's reflections, which are a sigil's charge (the audit, above);
  Salt & Void's bare "sigil", which stands only inside "sigil glyphs", now
  the Sigil node's form; and five links in glossary definitions whose
  words those definitions, rewritten, no longer use.

Read again on 2026-12-01 after the rebase onto `main` at fcf4783, which
brought Diaphane, the fold of each entry's Horological Transmutation, and
the face beside the door: against a render of that commit, made by its own
site tool, the diff has 230 lines, 196 made and 34 unmade. Outside
Diaphane's page they are the lines read above. Diaphane's five are made by
the once-over's terms and forms and were read in place: "Full unique set"
(crafting), "clause" ("a symmetric 7 · 9 · 7 clause structure"),
"letter-space", and "referent" ("Shifting the referent from perceptual
awareness to impersonal BEING", the dictionary's sense, which the term's
first sentence gives), in the formulation; and "prāṇamaya" in the field
notes, the vital sheath, a member of Pañca-kośa's family. Each is the term.

Against the published site the diff had 369 lines before the rebase; the
rest of the difference was site-review's link-once change, then merged on
`main` and not yet published, which unmakes every later use of a term on a
page. Main was published again at 7e005fa (18:49Z), with Diaphane and
the colophon's last change, and against the site as published then the
diff is the same 230 lines as against `main`, read above.

Read once more after the rebase onto `main` at 8bbc8ba, published at once,
which lets a fold link its own first uses apart from the page's open prose
(the operator's decision of 2026-12-01): against the published site the
diff has 242 lines, 207 made and 35 unmade. The twelve not read above are
the fold's rule meeting the once-over's terms, and each was read in place
and is the term: in the folds, Panthera's "clause" (each clause's letter
count), Datum Zero's "earthing" (the earthing rods and bars), Meniscus's
"meniscus" (its meniscus rim), Nadir's "laminar" and "nadir" (the laminar
release at the nadir throat, the dial's lower nadir arc), and Unison's
"five sheaths"; in the open prose, now linked since the fold no longer
takes the page's first use, Panthera's "tourbillon" (reflections),
Athanor's "chapter ring" and "date window" (field notes), and Thermal's
"zenith" (reflections); and on Salt & Void, "sigil glyphs" in the field
notes, now the Sigil node's, where the bare "sigil" inside it is unmade,
as above.

