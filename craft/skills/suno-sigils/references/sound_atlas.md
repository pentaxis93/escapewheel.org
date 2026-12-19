# Sound Atlas

A palette that widens a song's reach, the style atlas's twin for the song:
an open range to draw from, as wide as the song calls for. Loaded whole in
`suno-sigils`' Step 3. Breadth is the distance between grammars, not their
number.

## The Axes

The seven dimensions of `suno-sigils`, each with the range a song may take
along it. A song stands at one point on each, chosen for its archetype and
in contrast to the songs before it.

1. **Lineage:** the grammars below, grouped by how the voice stands in
   them: a voice alone, a leader and many, voices woven, a voice inside a
   cycle, time unfolding, and music made in the mix.
2. **Form:** strophic, the same tune for each verse; a refrain that returns;
   call and response; a round or canon; a litany, one line returning with
   its changes; a cycle the voice rides; through-composed, nothing
   returning. The grammars also offer ways to unfold and end a form.
3. **Voice:** one voice or many; in unison, in harmony, or interlocking;
   sung, chanted, spoken, or between; close to the ear or far off; low to
   high; plain to ornamented; with words, or wordless on open vowels or a
   held tone.
4. **Rhythm, meter and tempo:** from free and unmetered, through a slow
   walking pulse, to a driving groove; duple, triple, compound, or additive
   and uneven meters; slow, moderate or fast, as felt.
5. **Harmony and mode:** a drone alone; a mode and its final; major or
   minor; open fifths and seconds; a short cycle of chords; a harmony that
   moves away and returns home.
6. **Room and production:** dry and close; a small wooden room; a stone
   hall; open air with its echo; an electric wash; the voice near or far in
   the mix; and how much is left silent.
7. **The mark's rendering:** the rule by which the lyric carries the mark,
   a reading and a carrier, as `archetypal-invocation` asks of one.
   Readings, as material to work from: the positions as places on a scale
   of 26; the steps forward from each to the next, 1 to
   25; their order in time; each one's rank among its clause's own; a
   remainder that folds them into a singable range. Carriers, each a
   hypothesis until a cast has used it: sections (a clause as a section or
   a group of them); lines (their number in a section, and their order);
   words (how many a line holds); returns (which line or word comes back,
   and when); and syllables, where `suno-sigils`' gate admits them.

## The Grammars

A grammar is a distinct way music is organized. **Essence** says what it
is and where it comes from. **Grammar** gives its form, vocal posture,
rhythm, meter, harmony, mode, and room. **Movement** gives examples of how
a song in the grammar can unfold or end. Follow the examples where they
fit the song, vary them, or draw other possibilities from the grammar.
**Suno recipe** gives the call settings that should call up the grammar.

Every recipe here stands as a *hypothesis*. What casts have shown is in
the Suno idioms, not in the recipe; which working cast a recipe, and from
which notch its keeper came, is kept in the circle's own notes. A recipe
gives the cast's settings in the terms of Suno's live tool:

- The quoted words are the first notch's `style`, the grammar in its own
  words. The lower notches are the renderer's, written from the song's
  concept by `suno-sigils`' ladder.
- A grammar whose voices are alone, or have percussion alone under them,
  names on a line of its own, **Bed**, the instrument its third notch puts
  under the voices, in six words at most.
- `style_influence` and `weirdness` go inside `controls`, each a fraction
  from 0 to 1.
- `vocal_gender` is `male` or `female`. A recipe that names neither omits it,
  and the model chooses.
- A recipe leaves `duration` unset: the song's length is the lyric's, by
  `suno-sigils`. A length a recipe names belongs to the grammar's form,
  and the lyric's sections and the arc are written to carry it.
- A wordless recipe sends its open-vowel lines in `lyrics`.
- Section tags such as `[Verse]` and `[Key Change]` belong in `lyrics`
  alone; `style` holds the grammar's words.

⚑ marks what the run doubts Suno will render as asked, which the audit
listens for.

### A voice alone

#### Chant
- **Essence**: One unaccompanied line in free, speech-shaped rhythm, sung alone or in unison. Western plainchant and Byzantine chant with its held ison; form only.
- **Grammar**: Anonymous unison in free, speech-shaped rhythm; phrases rise to a reciting tone and settle on the mode's final. Modal, stepwise, perhaps one low tone held beneath. Stone room, long decay.
- **Movement.** Each phrase can fall to the final, with the held tone outlasting the line before silence. The reciting tone can climb with each verse as voices join.
- **Suno recipe** (*hypothesis*): "unaccompanied monophonic male unison chant, free rhythm, modal, low sustained vocal ison drone, stone church reverb, English vocals"; style_influence 0.75, weirdness 0.25; vocal_gender male. ⚑ Suno may add harmony or a beat; listen for Latin.
- **Bed**: a soft low organ drone.

#### The call across distance
- **Essence**: A lone voice thrown across open land, a signal before a song. The field holler of Black Southern labor and the Scandinavian herding call.
- **Grammar**: One voice, unaccompanied, free rhythm; breath-long phrases parted by silence. The holler bends its pitches through falsetto breaks; the herding call is very high and straight. Open air, the echo answering.
- **Movement.** Calls can climb in pitch and urgency until a distant voice answers. A call can fall in a long tail into silence.
- **Suno recipe** (*hypothesis*): "solo unaccompanied voice calling across a valley, free rhythm, long falling phrases, falsetto breaks, distant echo"; style_influence 0.70, weirdness 0.45. ⚑ Suno may add an instrument.
- **Bed**: a soft low string drone.

#### Long song
- **Essence**: Few words stretched over long, ornamented, free phrases across a very wide range. The long song of the Mongolian steppe and the Japanese oiwake.
- **Grammar**: Solo voice; syllables held for seconds; slow rising lines, ornamented falls, head voice at the top. Phrase lengths follow the breath freely. A fiddle or bamboo flute echoes the phrase ends. Open space, long breath.
- **Movement.** Phrases can descend into held vowels, leaving the instrument to linger alone. Each phrase can climb past the last, widening the range.
- **Suno recipe** (*hypothesis*): "solo voice, very long sustained notes, wide range, free rhythm, ornamented melisma, high head voice, sparse bowed fiddle, vast open space"; style_influence 0.70, weirdness 0.40. Few words, vowels stretched. ⚑ Free rhythm is untested.

#### The modal path
- **Essence**: A free vocal journey through a mode's regions and home. The Arabic maqam, sung as layali and mawwal, and the Persian avaz within its dastgah.
- **Grammar**: Solo voice, a lute or fiddle answering each phrase; unmetered; in the Arabic forms a rhythmic cycle may enter late. The mode is a path, not a chord loop: from the tonic, ascend, turn, return. Trills, neutral intervals.
- **Movement.** The register can climb region by region until the cycle enters. The voice can return to the tonic as ornament falls away.
- **Suno recipe** (*hypothesis*): "unmetered solo vocal improvisation, modal, trills and melisma, oud answering each phrase, English vocals"; style_influence 0.65, weirdness 0.45. ⚑ Quarter tones will likely be tempered.

#### Unaccompanied ballad
- **Essence**: A story told in many verses to one modal tune by a single plain voice. The ballad of Britain, Ireland and the Appalachians; Irish sean-nós adds free rhythm and dense ornament.
- **Grammar**: Strophic, one tune for every verse; plain delivery, narrow range, little vibrato, the words leading. Steady or rubato; Dorian, Mixolydian or pentatonic. A close, dry kitchen.
- **Movement.** Across the unchanging tune, incident can accumulate and ornament can thicken. The verses can also grow sparer until the last ends on the final.
- **Suno recipe** (*hypothesis*): "unaccompanied solo folk ballad, modal melody, plain storytelling voice, ornamented, strophic, dry close room"; style_influence 0.75, weirdness 0.30. The lyric in `[Verse]` tags alone. ⚑ Suno may add a guitar.
- **Bed**: a droning mountain dulcimer.

#### Lament
- **Essence**: Sung grief built from formulas: lines that fall, repeat and restate each other. Women's laments of the Karelian, Baltic, Slavic and Balkan worlds; form only, the most careful entry.
- **Grammar**: One voice, free meter; each line a descending formula, the next restating it in other words. Breath catches and sobbed inflections, true to the moment. A close room among mourners.
- **Movement.** The lines traditionally descend, lower and shorter, until the voice stops. Each repeated line can press higher before it falls.
- **Suno recipe** (*hypothesis*): "solo unaccompanied voice, free rhythm, descending repeated phrases, restrained grief, hushed close room"; style_influence 0.70, weirdness 0.35; vocal_gender female. ⚑ Suno may turn theatrical.
- **Bed**: a low bowed string drone.

#### Lullaby
- **Essence**: A quiet, repeated song to bring sleep, with a rocking pulse and a small, smooth melody. Sung close, to one listener.
- **Grammar**: One close voice, sometimes humming; short verses, narrow range, small smooth intervals. Often a rocking 6/8 or 3/4, slow; one or two chords. The closest room of all.
- **Movement.** Each verse can rock slower, softer, and thinner, to a hum and then silence. A warmer returning refrain can bring in a second voice.
- **Suno recipe** (*hypothesis*): "lullaby, soft close voice, rocking 6/8, gentle melody in small steps, humming, nylon guitar, very intimate quiet room"; style_influence 0.70, weirdness 0.25. A few short verses.

#### Art song
- **Essence**: Voice and piano as equals, the music following a poem line by line without simply repeating. The European art song of the nineteenth century and its heirs.
- **Grammar**: One trained voice; the piano paints each image and mood. Through-composed or modified strophic: new music as the text turns, rubato. Recital room.
- **Movement.** Each stanza can rise in register and density toward one late climax. After the voice stops, the piano can carry the last image, thinning to one chord.
- **Suno recipe** (*hypothesis*): "classical art song, trained voice, expressive classical piano accompaniment, through-composed, rubato, recital hall"; style_influence 0.70, weirdness 0.35. The lyric in numbered `[Verse]` tags alone. ⚑ Suno may fall back into verse and chorus.

#### One voice, one drum
- **Essence**: Long musical storytelling by one singer and one drummer, moving between song and stylized speech. Korean pansori.
- **Grammar**: The singer stands; the drummer keeps the rhythmic cycles and shouts encouragement. A hoarse, weathered chest voice; song alternates with narration. Bare stage.
- **Movement.** The cycles can quicken as the voice roughens and climbs and the shouts multiply. The song can also slow into speech, the drum leaving gaps before one last sung line.
- **Suno recipe** (*hypothesis*): "solo storyteller, hoarse weathered chest voice, single barrel drum with shouted encouragement, alternating singing and spoken narration, English vocals"; style_influence 0.65, weirdness 0.50. Song under `[Verse]` tags, narration under `[Spoken Word]`. ⚑ The language may drift.
- **Bed**: a low bowed zither drone.

#### Overtone voice
- **Essence**: One singer sounds a drone and, above it, a whistling melody made of its own harmonics. The throat singing of Tuva and Mongolia, with spiritual ties: the shape only.
- **Grammar**: Solo or a few; a low or middle drone held through each breath, a high flute-like line floating above; free or lightly metered; perhaps a plucked lute. Windswept space.
- **Movement.** The harmonic line can climb and brighten against the drone. The harmonics can drop away until the bare drone fades.
- **Suno recipe** (*hypothesis*): "throat singing, low vocal drone with a high whistling overtone melody, wordless, two-string lute, spacious, windswept"; style_influence 0.70, weirdness 0.50; vocal_gender male. Open vowels in lyrics. ⚑ Suno may give only an approximation.

### A leader and many

#### Lined out
- **Essence**: A leader gives out a line and the gathering sings it back slowly, each voice ornamenting at its own pace. Gaelic psalm singing and Black American lined-out hymnody; form only.
- **Grammar**: The leader chants or sings the line; the many answer in loose heterophony: one tune in unison, each voice in its own timing. Very slow, modal, bent pitches. A plain room, bodies close.
- **Movement.** More voices can answer each line until the cloud swells. Each line can settle into a long last tone.
- **Suno recipe** (*hypothesis*): "slow unaccompanied congregation, leader sings each line and the crowd sings it back, heterophony, ornamented unison, unmetered, free rhythm"; style_influence 0.70, weirdness 0.40. ⚑ Suno may lock the voices to a beat.
- **Bed**: a soft reed organ drone.

#### Work song
- **Essence**: A leader's call, the crew's answer, and the stroke of the task between them. Black American gang songs, Hebridean waulking, sea shanties, Japanese hauling chants.
- **Grammar**: The leader varies the lines; the crew returns a fixed refrain or vocables. The work is the pulse, landing on the answer. A short cycle, modal, unison. Outdoors, breath audible.
- **Movement.** The tempo can tighten and the answer grow louder. As the work ends, the answer can thin to a hum.
- **Suno recipe** (*hypothesis*): "a cappella work song, leader calls and crew answers, rhythmic metallic work-beat clangs, rough group voices"; style_influence 0.70, weirdness 0.35. The crew's answer in parentheses after each line. ⚑ Suno's reading of parentheses rests on one report.
- **Bed**: a steady low concertina drone.

#### The quickening circle
- **Essence**: Call and response repeated until it quickens and swells. The ring shout of the Gullah Geechee coast and Vaishnava kirtan; form only.
- **Grammar**: A leader and a circle answering; short phrases cycle. Feet, hands and a stick on a wooden floor, or hand drum and cymbals over a reed-organ drone. Small resonant room.
- **Movement.** Tempo, volume, and density rise over a long stretch in the grammar's characteristic movement. The leader can let the line fall and the answer fade.
- **Suno recipe** (*hypothesis*): "call and response chant in a circle, handclaps and stomping on a wooden floor, steadily accelerating tempo, communal swell, English vocals"; style_influence 0.70, weirdness 0.40. ⚑ In-clip acceleration is untested; listen for devotional or Sanskrit words.
- **Bed**: a sustained reed-organ drone.

#### Gospel vamp
- **Essence**: A soloist and a choir lift a short repeated vamp until it breaks open. Black American gospel, taken as form alone: its sacred words stay with the churches that sing them, and the song's words are its own.
- **Grammar**: A lead over a choir that answers or holds a tag; piano, organ, drums. 4/4 or 12/8; major, blue thirds and sevenths; the key steps up. Resonant hall.
- **Movement.** In the characteristic build, the vamp repeats, the lead pushes, and the key rises. The choir can drop to a hum under the lead's last spoken line.
- **Suno recipe** (*hypothesis*): "choir and soloist over a repeating vamp, call and response, organ swell, piano, handclaps, hall reverb"; style_influence 0.65, weirdness 0.35. `[Key Change]` in lyrics before the last vamp. ⚑ Listen for words of worship, such as "Hallelujah".

#### Montuno
- **Essence**: A short verse opens onto a long montuno, where the chorus repeats a refrain and the lead improvises answers. From Cuban son.
- **Grammar**: Lead and chorus over tres, bass, bongo and claves. A two-bar clave timeline under a short looping chord pattern. Bright, warm dance hall.
- **Movement.** The refrain holds while the lead's answers rise and the percussion thickens. It can repeat softer and sparser, to a pause and one last hit.
- **Suno recipe** (*hypothesis*): "Cuban son, clave rhythm, tres guitar riff, bongo, upright bass, chorus refrain answered by improvising lead, warm, English vocals"; style_influence 0.70, weirdness 0.30. ⚑ The language may drift.

#### Roda
- **Essence**: A fixed sequence sung around a ring: a solo litany, a call-and-response greeting, then short refrains on the moment. The capoeira roda of Afro-Brazilian communities; form only.
- **Grammar**: The solo voice alone, then a unison chorus answering. A musical bow sets the tempo, with hand drum and tambourine. Open ring, outdoors.
- **Movement.** The lead bow can change its rhythm and quicken the game. It can slow again as a solo voice gives the closing call.
- **Suno recipe** (*hypothesis*): "berimbau musical bow, hand drum, tambourine, solo litany then group call and response, short refrains, outdoor ring, English vocals"; style_influence 0.70, weirdness 0.40. Lyrics in three tags: `[Solo Litany]`, `[Call and Response]`, `[Refrain]`. ⚑ The language may drift.

### Voices woven

#### Close harmony
- **Essence**: Unaccompanied voices as the whole band: a lead over close harmony, the bass beneath. Doo-wop, barbershop, and the hushed isicathamiya of Zulu migrant workers.
- **Grammar**: Four or five voices, or a leader and a male choir. Syllables as rhythm over a bass ostinato; a chord for each melody note, sevenths tuned to ring; falsetto, soft stepping. Stairwell echo.
- **Movement.** The syllables can thicken and the last chorus step up a key. The voices can leave a ringing chord to die or sink to a whisper.
- **Suno recipe** (*hypothesis*): "a cappella vocal group, close four-part harmony, bass voice ostinato, falsetto lead, ringing chords, stairwell echo"; style_influence 0.70, weirdness 0.30; vocal_gender male. For the soft-stepping sound of isicathamiya, add "hushed, soft foot stepping".
- **Bed**: a soft upright bass line.

#### Seconds and fifths
- **Essence**: Folk polyphony whose sound is the rub of a second, resolving to unison or a fifth. Bulgarian women's two-part singing and Georgian three-part polyphony; their ritual songs, form only.
- **Grammar**: Bulgarian: the tune and a voice held a second beside it, groups trading phrases. Georgian: three independent lines over a drone bass, a falsetto yodel crowning them. Outdoors or at table.
- **Movement.** Voices can enter one by one as the yodel climbs. The parts can converge on unison or a fifth and hold.
- **Suno recipe** (*hypothesis*): "folk polyphony, tight dissonant seconds resolving to open fifths, drone voice, bright open chest voice, straight-tone, antiphonal"; style_influence 0.75, weirdness 0.50; vocal_gender female, or male. ⚑ Suno may smooth the dissonance.
- **Bed**: a low bowed drone.

#### Fuguing tune
- **Essence**: Four parts sung loud in a hollow square, faces inward, with a half where the parts enter one after another. American shape-note singing, from the New England singing schools; form only.
- **Grammar**: Block harmony, then staggered entries on the same words. Open fifths and octaves, thirds often left out; modal, raw, full-throated. A steady beat the leader's arm keeps. Plain wooden hall.
- **Movement.** The entries can pile up until all four sing the line together, louder each time. The tune can land on a bare open fifth, held and let go.
- **Suno recipe** (*hypothesis*): "four-part shape-note singing, full-throated unaccompanied choir, open fifths, staggered fuguing entries, modal, raw bright tone, wooden hall"; style_influence 0.75, weirdness 0.35.
- **Bed**: a plain pump organ.

#### Three-layer choir
- **Essence**: Choral polyphony remade from missionary hymns into an architecture of its own. The himene tarava of Tahiti; hymn-derived, so form only.
- **Grammar**: Three layers: a deep male drone, middle voices carrying the words, high soloists sliding above. Grunted rhythmic bass syllables; phrase ends drop in pitch. Staggered entries. Open air.
- **Movement.** The layers can enter in turn until the soloists soar over the full choir. The phrases can drop away until the drone alone ends the song.
- **Suno recipe** (*hypothesis*): "a cappella mixed choir, deep bass drone, middle voices singing words, high gliding descant, grunted rhythmic bass syllables, English vocals"; style_influence 0.70, weirdness 0.50. Bass syllables of no language in lyrics. ⚑ Untested; listen for words of another language.
- **Bed**: a soft low organ drone.

#### Interlocking voices
- **Essence**: Many equal voices, each repeating a short cell that interlocks with the others, with yodeled leaps. The polyphony of the Aka of the Central African forest; form only.
- **Grammar**: Equal voices and interlocking cells make the whole; the cells hocket against each other and vary as they repeat. A steady cycle, handclaps. Wordless vowels. An open clearing.
- **Movement.** Voices can enter in succession until the full web stands. They can drop out one by one, leaving one cell, then silence.
- **Suno recipe** (*hypothesis*): "group vocal polyphony, interlocking repeating wordless lines, yodeling leaps, hocket, handclaps, many equal voices, open air"; style_influence 0.70, weirdness 0.55. Open-vowel cells in lyrics. ⚑ Untested.
- **Bed**: a steady plucked harp cycle.

#### Round
- **Essence**: One melody sung against itself, voices entering at fixed delays so the tune makes its own harmony. An old English form, the rota, and a children's form across the West.
- **Grammar**: Equal voices at one pitch, entering in turn; the tune falls into blocks that fit one chord loop. Steady simple meter. A bright circle of voices.
- **Movement.** Each entry can add a layer until the full round repeats. Voices can drop out one at a time until the last finishes alone.
- **Suno recipe** (*hypothesis*): "choral canon, staggered vocal entries, overlapping counterpoint, the same melody, unaccompanied, bright live room"; style_influence 0.75, weirdness 0.30. The stanza written out for each entry. ⚑ A strict canon is untested.
- **Bed**: a soft sustained organ drone.

#### Loop choir
- **Essence**: One singer records a phrase, plays it back and sings over it, building a choir of themselves. A solo form grown from the loop pedal and the sampler.
- **Grammar**: A base loop of hummed bass or beatbox, then harmony layers, then the lead. The first loop fixes the meter; stacked layers make the few chords; parts enter one at a time and repeat exactly. Close, dry mic.
- **Movement.** The loop choir grows layer on layer. Muting the loops one by one can bring it back to the single voice.
- **Suno recipe** (*hypothesis*): "one voice multi-tracked, layered vocal loops, hummed bass and beatbox loop, builds layer by layer, a cappella, close dry mic"; style_influence 0.70, weirdness 0.40.
- **Bed**: a sustained synth pad.

### A voice inside a cycle

#### Twelve-bar blues
- **Essence**: A three-line stanza, the first line sung twice and the third answering, over a twelve-bar cycle of three chords. From the rural Black South.
- **Grammar**: One singer who plays: the voice sings two bars, the guitar answers two. I, IV and V in slack time; bent thirds and sevenths over major chords. A porch, close and dry.
- **Movement.** Each stanza can come back a little harder as the guitar's answers grow. The last stanza can resolve home with a short guitar tag.
- **Suno recipe** (*hypothesis*): "solo acoustic Delta blues, slide guitar answering the voice, twelve-bar, bent notes, close dry room"; style_influence 0.70, weirdness 0.30. The lyric in AAB stanzas: a line, the line again, the answering line.

#### Plucked cycle
- **Essence**: A free voice over a short plucked cycle that never stops. The Shona mbira, sacred and taken as form only, and the Mande griot's harp-lute ostinato.
- **Grammar**: A fixed cycle: the mbira's two interlocking parts, three against two, buzzing, with a shaker; or the kora's rolling arpeggios. The voice declaims or yodels freely, its phrases ending off the cycle's. Close room.
- **Movement.** The cycle can gather variation and density as the voice calls harder. The voice can withdraw as the cycle thins to a stop.
- **Suno recipe** (*hypothesis*): "interlocking thumb piano cycle, buzzing metallic tone, shaker, free floating vocal over the loop", or "rolling harp-lute arpeggio ostinato, declaimed vocal"; style_influence 0.65, weirdness 0.40.

#### Gong cycle
- **Essence**: Time as nested cycles marked by gongs, the voice inside them. Javanese gamelan, with its female soloist and male chorus; its ritual pieces, form only.
- **Grammar**: The great gong closes each cycle; smaller gongs divide it. Bronze metallophones in layered melody; five- and seven-tone tunings. A slow breathing pulse whose density can double or halve; the voice floats loosely against it.
- **Movement.** Tempo and density can rise. The texture can also broaden and the pulse feel slower, with the great gong ending the piece.
- **Suno recipe** (*hypothesis*): "gamelan, shimmering bronze gongs and metallophones, cyclic gong-marked time, a lone female voice among the bells, English vocals"; style_influence 0.65, weirdness 0.45; vocal_gender female. ⚑ The tunings will be approximate.

#### Compás
- **Essence**: Song over a twelve-count cycle of uneven accents, a cry at its heart. The deep song of flamenco, from Andalusia and its Romani communities.
- **Grammar**: Solo voice, guitar and handclaps. Twelve counts, in the soleá family accented on 3, 6, 8, 10 and 12; Phrygian, closing on a major chord. Tense, ornamented lines; an opening cry on a vowel.
- **Movement.** The claps can intensify as the voice rises and the tempo quickens. The song can slow into a Phrygian close or stop dead on the cycle's last count.
- **Suno recipe** (*hypothesis*): "raw Andalusian flamenco vocal, flamenco guitar in a twelve-beat cycle, handclaps, Phrygian, ornamented cries, English vocals"; style_influence 0.70, weirdness 0.40. ⚑ A strong pull toward Spanish; the accents are untested.

#### Hand-drum song
- **Essence**: A high voice on very few notes, breaking into falsetto, over a hand drum's steady beat. The baguala and vidala of Argentina's Andean northwest; its ritual songs, form only.
- **Grammar**: Solo or unison; three notes in the baguala, a few more in the vidala; short verses; glides and falsetto breaks. Duple or triple pulse. A thin voice against a dry drum.
- **Movement.** The verses can repeat as the voice climbs. The falsetto line can drop back to the tonic as the drum stops.
- **Suno recipe** (*hypothesis*): "sparse three-note melody, hand drum pulse, high plaintive solo voice with falsetto breaks and glides, dry open hillside, English vocals"; style_influence 0.70, weirdness 0.45. ⚑ The language may drift.
- **Bed**: a steady strummed nylon guitar.

#### Blossoming refrain
- **Essence**: A composed song in one mode and one rhythmic cycle whose refrain returns more ornate each time. The South Indian kriti, devotional in its texts, so form only.
- **Grammar**: Solo voice with violin, drone and barrel drum. The refrain, a higher section developing it, the long verse, the refrain again; each repeat of a line a richer variation. Metered in one cycle.
- **Movement.** The characteristic refrain returns richer each time. Ornament can also fall away until the refrain is sung plain.
- **Suno recipe** (*hypothesis*): "South Indian classical song, solo voice, violin shadowing, tanpura drone, barrel drum, refrain returning richer, English vocals"; style_influence 0.65, weirdness 0.40. ⚑ The language may drift; listen for devotional words.

#### Riff and break
- **Essence**: Interlocking parts, mostly on a sixteenth-note grid, weight on the downbeat, hard stops. Funk, from 1960s Black American soul.
- **Grammar**: A one- or two-chord vamp, Dorian or blues. Chopped guitar, the hook in the bass, horn stabs. The voice is a percussive part: shouts, answers to the band. Dry; the rests audible.
- **Movement.** Parts layer in and each stop makes the return hit harder. A breakdown can leave drums and bass.
- **Suno recipe** (*hypothesis*): "soul funk, 104 BPM, syncopated drums, muted bass groove, chicken-scratch guitar, punchy horn stabs, shouted call-and-response vocals, dry live mix, English vocals"; style_influence 0.75, weirdness 0.35. `[Break]` in lyrics. ⚑ Suno may drift to disco or smooth the stops.

#### Turnaround
- **Essence**: Functional harmony carries the song: chords move by fifths toward home, each section's end turning back to its start. The Tin Pan Alley and Broadway standard, taken up by jazz.
- **Grammar**: Thirty-two bars, AABA; the bridge often ends on the dominant. ii–V–I as tension and release; the melody outlines the changes. Medium swing or a slow ballad. Warm room, voice in front.
- **Movement.** Each chorus resolves, and the last can settle with a tag. A shout chorus or a last chorus a key higher can make the final return stand out.
- **Suno recipe** (*hypothesis*): "vocal swing standard, jazz vocal, walking upright bass, brushed swung drums, English vocals"; style_influence 0.75, weirdness 0.30. The bridge under `[Bridge]`. ⚑ Suno may lose the form and changes.

### Time unfolding

#### From stillness
- **Essence**: A mode introduced note by note over a drone, without pulse; then a pulse; then speed. The opening of a Hindustani raga, sung on open vowels; form only.
- **Grammar**: Solo voice over a tanpura. First unmetered, each phrase reaching one note further; then a steady pulse; then the tempo climbs until rhythm overtakes melody.
- **Movement.** Stillness gives way to a pulse and then acceleration. The stillness can also carry through to an ending on the tonic over the drone.
- **Suno recipe** (*hypothesis*): "unmetered vocal improvisation on open vowels, tanpura drone, gradually accelerating"; style_influence 0.70, weirdness 0.40. The unfolding is long, five minutes or so, and each of the three sections is given lines enough to carry its part. Open-vowel lines under `[Unmetered]`, `[Steady Pulse]`, `[Accelerating]`. ⚑ In-clip acceleration is untested; listen for sargam or mantra syllables.

#### Process
- **Essence**: Music made by one audible rule applied slowly: two identical patterns drift out of step, or a figure grows a note at a time. The minimalism of the 1960s and after.
- **Grammar**: A short repeating cell sung on vowels, or a looped spoken fragment; mallets or keyboard. A steady quick pulse, static consonant harmony; accents shift as the rule works. Bright, dry room.
- **Movement.** The drift or growth is itself the movement as the patterns thicken. The rule can run backward, shedding notes until the cell is bare.
- **Suno recipe** (*hypothesis*): "minimalist, drifting polyrhythmic patterns, interlocking wordless vocal ostinato, mallet percussion, electric piano, steady pulse, gradual additive process"; style_influence 0.70, weirdness 0.45. Open vowels in lyrics.

#### Drone
- **Essence**: A sustained tone or chord as the whole ground, a wordless voice laid over it, changing very slowly. Drone and ambient music, from held-tone organum to the sustained-tone experiments of the 1960s.
- **Grammar**: A drone on root and fifth; the voice in long breaths on open vowels, close intervals beating against it; free-floating time and slight melodic movement. Static harmony. A vast, soft, enveloping room.
- **Movement.** As voices join, the beating can deepen and overtones can surface. The voice can drop out first, leaving the drone to fade.
- **Suno recipe** (*hypothesis*): "ambient drone, sustained wordless voice, slowly evolving texture, beatless, unpulsed, vast soft reverb, meditative"; style_influence 0.70, weirdness 0.45. Open vowels in lyrics.

#### Crescendo
- **Essence**: A quiet cycling figure to which layers are added over minutes, rising to one great peak. The post-rock of guitar bands, from the 1990s on.
- **Grammar**: Clean, delayed guitars on an ostinato; bass, then drums, entering in stages; two to four chords, often minor. The voice as distant wordless texture, or a few late lines.
- **Movement.** One long dynamic curve can reach a full-band peak. After the peak, the sound can collapse to the opening figure and ring out.
- **Suno recipe** (*hypothesis*): "slow build from near silence, clean delayed guitar ostinato, bass then drums entering in stages, full-band climax, wordless vocal texture"; style_influence 0.70, weirdness 0.40. The build is long, five minutes or more, and the lyric's sections carry its stages. Open vowels in lyrics.

### Made in the mix

#### Motorik
- **Essence**: A rigid, unchanging beat at a moderate tempo carries the whole song like a road. From German experimental rock of the early 1970s.
- **Grammar**: Straight 4/4, the same pattern through every transition; a bass ostinato on one or two chords; guitars and synthesizers layered above. A sparse voice placed low, as texture. A tight, dry band.
- **Movement.** Layers can accumulate over an unchanging beat, thickening the texture. Instruments can leave one by one until the beat fades still moving.
- **Suno recipe** (*hypothesis*): "motorik, unbroken 4/4 drum groove, repetitive bass ostinato, droning guitars, sparse detached vocal, forward motion, English vocals"; style_influence 0.70, weirdness 0.40.

#### Dub
- **Essence**: A song remade at the mixing desk: parts dropped out and thrown into echo, drum and bass left with ghosts. From Jamaican studios of the 1960s and 1970s.
- **Grammar**: A slow one-drop pulse, heavy bass, off-beat chops; one or two chords. The voice comes in fragments, a phrase repeated into delay. The echo is the room; the space between hits is the form.
- **Movement.** Parts can return on the downbeat as the echo swells. Everything can mute but drum and bass, then the echo can trail off alone.
- **Suno recipe** (*hypothesis*): "dub, deep sub bass, one-drop drums, tape echo, spring reverb, sparse dubwise mix, sudden instrument mutes, vocal fragments with delay trails"; style_influence 0.70, weirdness 0.50.

#### Guitar wash
- **Essence**: Many layers of guitar piled into one blur, with a soft voice mixed into it as one more texture. The shoegaze of British indie rock, late 1980s and early 1990s.
- **Grammar**: Wide, heavily effected guitar layers; drums compressed and low; a breathy doubled voice with a plain, sweet melody inside the wash. Steady 4/4, few chords. No real room: an artificial wash.
- **Movement.** Layers can accumulate until voice and guitars blend into one sound. The wash can strip back to one bare chord and decay into feedback.
- **Suno recipe** (*hypothesis*): "shoegaze, wall of distorted guitars, washed-out reverb, breathy buried vocals, dreamy, swirling, melody inside noise"; style_influence 0.70, weirdness 0.45.

#### Chant hook
- **Essence**: A kick on every beat and a very short vocal phrase repeated as the hook. House music, from the Chicago clubs of the early 1980s.
- **Grammar**: 4/4 at 120 to 130 BPM; off-beat hats, claps; one or two chords. A hook of one to five syllables, chopped and repeated on an 8- or 16-bar grid. A breakdown without the kick, then the return.
- **Movement.** The filter can open and the phrase repeat faster before the drop restores the groove. The kick can drop away, leaving pad and voice to hold alone and then stop.
- **Suno recipe** (*hypothesis*): "four-on-the-floor house, 124 BPM, repeated vocal chant hook, offbeat hi-hats, filtered build, breakdown and drop, warm pads"; style_influence 0.70, weirdness 0.35.

#### Flow over a beat
- **Essence**: A voice organized by syllable, stress and rhyme on a drum grid, not by melody. Hip-hop MCing, from 1970s Bronx parties.
- **Grammar**: Spoken verses, usually sixteen bars, around a short chanted or sung hook. About four stresses a line, internal rhyme; the flow sits in the grid or pushes against it. A short loop; dry, forward drums; the voice close.
- **Movement.** Rhyme and syllables can thicken bar by bar. The flow can thin to rests as the beat sheds parts.
- **Suno recipe** (*hypothesis*): "rap vocals, spoken flow, internal multisyllabic rhyme, dusty drum break, boom bap, English vocals"; style_influence 0.75, weirdness 0.35. `[Verse]` and `[Hook]` tags; clean lyrics. ⚑ Suno may sing, and rhyme only at line ends.
- **Bed**: a dusty sampled piano loop.

## Craft Standards

What turns a grammar into a good song. They hold for every song; where a grammar's own rule differs, as a buried voice in a guitar wash, the grammar's rule stands and the rest still hold.

1. **Commit to the grammar's own rules, above all its economy.** A form announces itself by its conventions. Do what this grammar does and only that: a ballad with no bridge runs verse to verse, a chant stands on the voice and its held tone, and a song's hook, where it has one, is a single hook. This holds for the concept and for the first two notches of `suno-sigils`' ladder; the third notch is the one concession to what Suno will carry.
2. **One melodic idea, and room around it.** One motif simple enough to hum, returned to and varied. Rests, sparse accompaniment and unfilled bars let it be heard.
3. **The voice on the clearest tier.** The arrangement leaves the voice its register and its moments, and the clarity comes from that room. The line sits where its vowels stay clear.
4. **Proportion over ornament.** Decide how long each part is and what returns before adding texture. A return is earned by a departure, and the ending is chosen and arrived at.
5. **Prosody.** The lyric sets how the words will sing. Put stressed syllables and the weightiest words where the line's beats fall, keep lines that answer each other of like length, end a phrase on an open vowel that can be held, and let punctuation mark the breaths. A wordless line gives its longest, most open vowels to its weight.
6. **Judge the recording alone.** What the song is, is what is heard. The concept is the yardstick and the recording is the thing measured.

## Suno Idioms

The circles drew these working hypotheses from a few casts on `v6` in
Max Mode with `variety` at 0, and the idiom of the ceiling from one cast
on `v6.1-wild`.
Weigh them as findings about the model that produced them, and test them
afresh on a new model. Choose the model for
the cast by *Model Selection* in `suno-sigils`. The circles keep the
casts in their own notes and add findings here. "Short" is a clip that
stops short, by *The Audit* in `suno-sigils`.

- **The style as written.** A `variety` above 0 lets Suno rewrite the
  hand-written `style` for each clip; at 0 the style is sent as written.
- **A set duration is a ceiling, strict or not.** A strict duration cuts
  off a clip that overruns and cannot lengthen one, by Suno's own
  description. `duration_strict: false` was taken to make it a soft
  target, and a cast of December 19, 2026, on `v6.1-wild` in Max Mode
  showed otherwise: its five calls were sent with a `duration` of 150 and
  `duration_strict: false`, and all ten clips ended between 149.56 and
  150.00 seconds, short of their lyric's end. The ladder changes only the
  style, so its descent could not reach the cause. This is the observed
  reason `suno-sigils` leaves the duration unset, a rule of the
  operator's that holds on every model.
- **Dense wording beside exclusions.** Dense terms of analysis beside many
  exclusions are taken to cost a clip its length. This is the least
  certain of the idioms: what stands behind it is within chance, and
  confounded.
- **Lighter wording,** a mode, or a mode and a word for the form, is not
  taken to cost the length beside exclusions.
- **A plain style** is taken to come back whole, whatever its exclusions.
- **Voices alone** are taken to come only from the concept's own wording;
  asked for in plain words, they are taken to come back accompanied.
  Whether the concept's own wording gives them at full length is not known.
- **What is not taken to cure a stop-short while the exclusions stand:**
  taking the arc's wording out of `style`, Suno's standard section tags,
  and a repeat.
- **An exclusion by name** cannot be relied on to keep an instrument or a
  room out. Whether an exclusion ever keeps something out is not known
  either way: no call has compared a style with and without one.
- **An instrument named** may not be given.
- **A mode asked for by name** may or may not be heard.
- **A tempo as a number** is taken to be met within about one beat a
  minute.
- **An arc from the lyric alone.** Section tags are taken to be able to
  carry a song's arc with no word of it in `style`, a hypothesis that
  stands on a single case.
- **Watched:** the added reverberation and the double pulse, as
  `suno-sigils` records them. A dry room, asked for, may not be given.
