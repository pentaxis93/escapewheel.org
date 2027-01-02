---
name: suno-sigils
description: Render a locked working's statement as a song through Suno, choose its keeper, keep its audio and cover, and write its private notes, its entry's Song and the Sonic Transmutation of its Morphology. Loaded by the song's renderer, a subagent of a build or of a later request about a working's song, with archetypal-invocation.
---
# Suno Sigils

`archetypal-invocation` gives the song its root, and, for a song that
answers a closed face, what it may draw on and what stays private.

Every file is read and written by its absolute path, in the folders the act
gave: `intent.md` and the song's three files, `song-notes.md`,
`entry/song.md` and `entry/song-crafting.md`, in this working's folder.

## Reference Library

- `references/sound_atlas.md`: load it whole in Step 3 (*Concept, Name &
  Transmute*).
- `archetypal-invocation`'s `references/site_entry_standard.md`: the entry's
  common rules. Load it in Step 7, before writing the entry's two texts.

## Core Mandate: A Song to Be Sung

The song is a living thing to be sung, not a recitation set to music. Craft
it with the same adoration as the face: aesthetic resonance is
load-bearing.

- **Semantics dictate medium.** The archetype gives the song its sound.
- **Every song has a voice.** Words are the usual case. A voice without
  words, a vocalise or a held tone, is chosen where the archetype is
  contradicted by statement, and the reason is recorded. Every song is made
  with a voice.
- **The voice is one of Suno's, chosen for this working.** The call draws
  its sound from this working's own request alone, since a voice of the
  operator's library (`voice_id`), a custom model (`custom_model_id`) or an
  earlier song as a reference would carry one song's sound into the next.

## The Transmutation Gate

The statement is sung only transmuted, as the bare trace is drawn only
transmuted: a statement sung outright wakes the censor at every hearing.

- **Naming.** The title is drawn from the archetype's own physical or
  poetic essence, and is a name of its own, apart from the raw statement and
  from the face's name.
- **YouTube's tags.** Choose three to eight words or short phrases a
  listener would search for the song by, of its form, its instruments, and
  its mood, with the title. They pass the title's gate: each names the
  song's sound in a listener's plain words, its matter is the song's form,
  instruments and mood alone, and every name among them, the title's
  aside, is the name of a sound. Each is 2 to 100 characters, each
  different from the rest, and each written in any characters but `<` and
  `>`. Together they are under 500 characters, counting one between each two and two more for
  each that holds a space, so the publishing job can take them.
- **The lyric.** The archetype is carried as image, motion and refrain. The
  lyric has a grammar of its own, apart from the statement's, and may have
  verbs. Its diction is the plain diction of material and bodily experience, and every line shows what
  is seen, heard or done, as an image or a motion: the lyric speaks in
  images alone, and what the song may do for anyone stays unsaid,
  unpromised and unaffirmed.
- **Lineage as semantics.** The musical grammar, the voice and the room are
  chosen because they are the archetype, before a line is written.
- **Parametric encoding.** Every song carries the mark by a rule, as
  `archetypal-invocation` asks of one. The rule rests on the lyric as it
  is sent, in what two readers cannot count differently: its sections, its
  lines, their words, and what returns. Syllables carry a row only in a
  line where no word's count is in doubt (*fire*, *hour*, *every* and
  their like are in doubt). Who sings a line and where a rest falls
  stay outside the rule's rows, free to the song's art, since the audit
  does not hear them. Tempo
  and meter may take a value from the mark too, while the rule rests on
  the lyric alone.
  Choose the rule so that the atlas's craft standards hold: a reading that
  would give answering lines very unlike lengths is folded, or given
  another carrier.
- **Words of a watch from the statement alone.** The lyric and the title hold a word of a watch or
  of telling time (a dial, a rim, a hand, a sweep, a tick) only where the
  statement itself holds it.
- **Words and melody made new.** Every word and melody is made new for the song, and
  a call names a sound by its genre, tradition, form and instruments alone,
  in every field of the call.

**The Listening Test:** *Does this sound like a song someone would choose to
hear again and hum through a day, at home in a good record collection,
rather than an incantation set to music?* A line that still sounds like a
spell is transmuted one layer deeper, before the cast.

### What a Voice May Sing

A lyric is in English. A wordless voice sings open vowels or syllables of no
language. These two are the whole of what is sung: every other language
stays with its own speakers, and the sacred syllables and texts of living
traditions stay with those traditions, since a sacred syllable is another tradition's sigil, already
made, and singing it would pass the gate by. A lineage is taken from the
atlas as a form alone, and this is where the form ends and its words begin.

## The standard of craft

Read earlier songs through the orientation in `archetypal-invocation`. Use
each published entry's Song and its *Sonic Transmutation* in
`.agents/escapewheel.org/entries/<entry>/crafting.md`, or its
`entry/song.md` and `entry/song-crafting.md` for an unpublished song.
These are the standard of craft this song must meet. Each working's
private notes stay with that working.

## Suno's Degrees of Freedom

Read the live catalog when connected, as each tool's schema gives it,
rather than guessing a parameter. A cast is `audio-create` in custom mode,
whose song is given by `lyrics`, `style` and `title`; `description` belongs
to the other mode. Set the parameters by the rules below, and record each
value with its reason in the plan:

- `model`, by *Model Selection* below.
- `lyrics`: written in full, with section tags such as `[Verse]` and
  `[Chorus]`; a wordless song's open-vowel line goes here too.
- `style` and `negative_style`: at every notch of the ladder, by
  *Writing the Two Fields* below.
- `controls`: `style_influence`, `weirdness`, and `variety`,
  which is 0, and above 0 only where this song's concept asks for
  exploration, with the reason recorded.
- `vocal_gender`: `male`, `female`, or omitted for the model to choose.
- `duration` and `duration_strict`, left unset, below.
- `title`, through the gate.
- `max_mode`, below.

The length and the keys follow these rules:

- **The song's length is the lyric's.** Every call leaves `duration` and
  `duration_strict` unset, and the song runs as long as its lyric and its
  arc carry it. A length the concept wants, such as a long build, is
  written into the lyric's sections and the arc in Step 3. A call sent
  again under its recorded key is sent as recorded; every call with a new
  key leaves both unset, whatever a plan written before this rule holds.
  The operator
  set this rule on December 19, 2026: a set duration serves no purpose,
  and, acting as a ceiling whether strict or not, it cut that day's song
  short of its lyric (the atlas's idiom of the ceiling).
- **The idempotency key.** Every call sends a new `idempotency_key`, the
  name of the casting's folder with the moment in UTC. The same key is sent
  again only when a call's transport failed or timed out, when Suno
  answered it with a wait (*Suno Gotchas*), or when Step 2
  takes up a call the notes record with no outcome, so that a retry cannot
  make a second pair. Every further call of a cast carries a new key, since
  an old one would return its pair.

A cast is made by generation calls alone, as the failure rule allows them.
Extending, replacing a section, covering, remastering, splitting stems,
mashups, uploads and visuals belong to other work.

### Model Selection

Plan each new cast with the highest Suno model in the account's
`allowed_models`, returned by `account-usage` in Step 1. Send that model's
wild variant when the list offers one. For example, when `v6.1` is the
highest model and the list includes `v6.1-wild`, send `v6.1-wild`.

The operator set this rule on December 17, 2026, to keep casts current
and give the circle room to explore. Explore new models and options as
Suno offers them.

### Max Mode

Send `max_mode: true` on every call of every cast, by the operator's
standing instruction.

### Writing the Two Fields

`style` and `negative_style` are written by these rules at every notch of
the ladder (*The Ladder*, below), and the atlas's recipes are read by
them. The atlas's Suno idioms hold the hypothesis behind each reason
given here, and how far it is from established.

**Three kinds of word.** The rules turn on what kind of word `style`
holds. The table classes the words the atlas's recipes use. A word it does
not hold goes in the row whose description fits it, and where that is in
doubt, in the lower of the two rows.

| Kind | What it is | The atlas's words of this kind |
| --- | --- | --- |
| Plain | A sound, as a listener names it | A genre's or a tradition's name; a cappella, unaccompanied; a key, major, minor; a meter by its count or its common name (3/4, 6/8, 4/4, a waltz); a tempo, as a word or as beats a minute; twelve-bar blues; call and response; unison; close harmony; a drone; falsetto, vibrato, melisma; free rhythm |
| A light term of analysis | It names one property of the music | A mode's name (modal, Dorian, Phrygian, Mixolydian); a word for the form (strophic, through-composed); ostinato; rubato; unmetered |
| A dense term of analysis | It says how the parts are built | An interval or its resolution (seconds, open fifths); polyphony, counterpoint, canon, staggered or fuguing entries, heterophony, hocket, antiphonal, monophonic; a cycle by its count and accents (a twelve-beat cycle, three against two); polyrhythmic; an additive process |

**At the first notch, `style` is the concept in its own words.** It names
the sound as the concept has it, the most distinctive first: the lineage,
the voices, the instruments or that there are none, the pulse, the room.
It keeps its terms of analysis, light and dense, on the working
hypothesis that a woven texture comes only under such terms. At every notch every name
in it is the name of a sound, and what is wanted is said by naming it
("no X" can summon X).

**`negative_style` holds at most four plain words, and is empty beside a
dense term of analysis.**

- A word of it names a neighboring genre the style could drift into
  (disco beside funk, pop beside folk), a habit of production
  (autotune), or an instrument of another kind of band (drums or a
  synthesizer, in an acoustic song).
- A voice-only song's accompaniment and a dry room are said in `style`, as
  voices alone and a dry room, on the working hypothesis that an
  exclusion does not keep an instrument or a room out.
- Beside a dense term of analysis it is empty. This is a working
  hypothesis, and the least certain of them: that exclusions beside such
  wording cost a clip its length. A light term does not empty it.
- Down the ladder, a notch keeps the exclusions of the notch above. At
  the notch where dense terms leave `style`, up to four may enter.

The limit of four is a convention, not a measure of what Suno will
carry.

**Plain words**, the rule of the second notch. Every term of analysis,
light or dense, is said as its sound in a listener's words where there are
any, and held in the plan alone, as the concept's, where there are none.
So: a round, for a canon; several lines of voices
weaving, for polyphony; voices a note apart, hard-edged and ringing, for
seconds; one tune for every verse, for strophic; a short figure that
repeats, for an ostinato; unhurried, flexible time, for rubato. A mode is
carried by a genre that implies it, or held in the plan alone.

The song's movement or ending may be named in `style` at any notch above
the core.

## Execution Workflow

1. **Verify the Connection, the Plan and the Credits:** If Suno's tools are not
   among your tools, or Suno does not answer, return saying which. Call
   `account-usage`: a song is cast only on a paid plan, and on the free plan, or
   where the plan cannot be read, return saying so. Keep the plan's name,
   `credits_remaining` and `download_credits_remaining` for the notes.
2. **Begin from the Statement:** The act gives the working's name and its
   station's slug, where the station has a name. When `song-notes.md` exists,
   inspect the latest cast's call and ending records first. The call
   commits its plan.

   - A cast without a recorded call starts from the statement. Set any
     uncast plan aside. After a finished cast, start from the statement
     when the act brings the operator's word for a new cast.
   - The last call has a key and no outcome: send it again, with that key
     and the request the plan holds for its notch, so that a call already
     made returns its pair, and record it as Step 4 does.
   - The last call has its outcome and no audit: audit it by Step 5,
     after Step 4's wait where it returned clips.
   - The last call's audit ended with both clips misfired: send the call
     the failure rule allows, from the ladder in the plan, or, where it
     allows none, go on to Step 7: the song waits.
   - The last cast says how it ended: the cast is done, and a keeper whose
     audio or cover is yet to be kept is kept by *A request in a later
     circle*.

   To begin from the statement, read `intent.md` whole. For a working that
   answers, read what the operator has said of the face in the files the act
   named, by *A song that answers a closed face*, and the reading of the wish in the
   published entry it answers. Work the mark again and compare it with the
   mark in `intent.md`, as `archetypal-invocation` says. Orient in the
   published Wheel by that skill.
3. **Concept, Name & Transmute:** Once the mark is settled, open
   `skills/palate/SKILL.md`. Draw on its pages and these files as the
   concept calls for:

   - `skills/suno-sigils/references/sound_atlas.md`
   - `skills/suno-sigils/references/voice-and-words.md`
   - `skills/suno-sigils/references/melody-rhythm-harmony.md`
   - `skills/suno-sigils/references/instruments-and-room.md`

   On a computer, use absolute paths from the craft root given by the
   act. Begin the concept from the wish, the mark, and the archetype.
   State the mark's rule by `archetypal-invocation`'s five requirements and
   write to it the lyric in full, or a wordless song's vowel lines in full.
   Choose the title, YouTube's tags, every setting, the arc section by
   section, and the ladder by *The Ladder*. Pass them through the gate and
   the listening test.

   Open `skills/palate/references/what-it-is-made-of.md` and write its section
   in `song-notes.md` with the plan. For an authorized new cast, read the
   earlier notes now, record what sets the request apart and why, and add
   the record below the earlier cast. Finish the plan before the cast so
   a session that ends during the cast loses nothing. Return the rule and
   lyric to the act as they will be sent, with the title and YouTube's tags
   where the working answers a face. Go on at the act's word.

   Where the act returns a differing row, mend the lyric or show your
   arithmetic by `archetypal-invocation`'s rule for a row that differs. Bring
   the plan and the section true to every pre-cast correction. A cast
   recovered from the notes sends what they hold.
4. **Cast**, at the act's word: the first notch's `audio-create`. Before
   each call, write its notch and its key into `song-notes.md`. As soon
   as it returns, record its outcome: its moment, both `clip_ids` and the
   credits `account-usage` gives after it, or that it returned none. Then
   call `audio-wait` with both in `ids` and `until: complete`, again while
   either is pending.
5. **Audit Both Clips** by the audit below, and choose the keeper. If the
   listening tools cannot be reached, leave the audit open as the audit says.
   Where
   both clips misfired, the failure rule says what is sent next, from the
   ladder in the plan, and each further call is made and audited by Steps
   4 and 5; its lyric is the one the act checked, so it waits for no new
   word. Write each call's audit into `song-notes.md` before anything
   further is sent or kept; the audit that ends the cast is written with
   the line that says how it ended. At that audit, bring the section from
   palate true to the keeper if this cast has the section. Keep every
   request as sent. Where the song waits, leave its choices as planned and
   go on to Step 7.
6. **Keep the Keeper's Audio and Cover**, by their section below. The keeper's is the
   one clip fetched. For a film build the nominated film still is the cover;
   skip Suno's cover fetch, including on a later repair.
7. **Write & Return:** Complete `song-notes.md` with the cast as it
   happened. YouTube's tags are held to the recording: where the keeper
   departs from the sound they were chosen for, at any notch, choose them
   again from the recording, through their gate, and write the final tags
   under the keeper. Correct any further departure in the choices you find
   while aligning the tags. Load the entry's common rules, and write
   `entry/song.md` and `entry/song-crafting.md` by their rules below.
   Return the call notches, their outcomes, and the keeper's notch. Give
   the title, credit, `song_url`, rule and departing rows, reservation,
   what carries the statement, and any watched habits or work that waits.
   Include the kept MP3, master, and cover hashes and sizes when kept, final
   YouTube tags, and the lyric's BCP-47 language code or that it is wordless.
   In chat return the selected recording reference as soon as the keeper is
   chosen for the act to keep while its address works; return the text files separately. The act
   pairs the clip ID with the keeper's receipt, so the maker needs no digests
   in chat. A missing hearing returns to its maker, even after chat; use the
   already kept take on retry.

   The reservation is one plain line, and holds every one that applies:
   each row in which the keeper departs from its rule, a listening test it
   did not pass, an accompaniment or a room not asked for, and, where it
   came from a notch below the first, that notch and what it gave up.

   Where the song waits, the entry texts wait with it, and the return is the
   one the failure rule gives for a song that waits.

**A request in a later circle.** Take up a cast by Step 2. To keep audio
or a cover alone, use Step 6 on the keeper named in `song-notes.md`. Make
only calls that keep or read. Return the kept parts, title, credit, language,
and tags by Step 7, choosing missing tags from the recording through their
gate. Record what you kept or chose in `song-notes.md` and leave a retired
draft as received.

For an authorized new cast, begin from the statement by Step 2. Replace
the two entry texts once the new song is kept.

## The Ladder

A cast's request is written at four notches, each plainer than the last.
The first notch is sent first, and the failure rule steps down the rest.
Each notch gives up one kind of thing. The lyric and every setting but
`style` and `negative_style` are the same at all four.

1. **The concept in its own words**, by *Writing the Two Fields*.
2. **Plain words.** Every term of analysis is said as its sound or held
   in the plan alone, by the rule of plain words, and all else in `style`
   stays as it was.
3. **The texture filled.** Whatever in the concept is thin is filled, and
   all else stays as it was. The words that asked for the thinness are
   replaced by the fill: a bed takes the place of "a cappella".
   - Voices alone, or voices with percussion alone, get one sustained or
     steadily played pitched instrument under them: the bed the grammar's
     recipe names, where it names one.
   - An instrument asked to be sparse, or to come and go, is asked to
     play steadily throughout.
   - A rhythm asked to be free gets a steady pulse, named.
4. **The core.** `style` holds only a common genre's name, the voice, the
   instruments by their names alone and the pulse, with "English vocals"
   for a lyric. The song's manner, how its voice sings and how its
   instruments are played among it, its room and its lineage's name are
   given up together. This is the plainest notch.

A notch that would change nothing in the request is passed over: a
concept with no term of analysis has no second notch, and one with
nothing thin in it has no third.

The order gives up the least first, toward a plain style, the one taken
to be least likely to stop short. The third notch is a fallback whose
effect is not known, kept so that a song gives
up its thinness before its manner and its name, and it is the one
concession the atlas's first craft standard makes to what Suno will
carry. Since each step changes one kind of thing, the notch at which a
clip comes back whole says what Suno would not carry.

The ladder is written whole in Step 3, every notch's `style` and
`negative_style` in full, from this song's own concept alone. A
descent sends what the plan holds, so the concept stands as planned under a
failure.

## The Audit

Two of Suno's tools hear for you, and neither spends a credit:
`audio-analysis`, which measures a clip, and `audio-listen`, which answers
a question about it, read with `audio-listen-wait`.

**When listening is unavailable.** If Suno's listening tools cannot be
reached, the audit is unfinished and neither clip counts as misfired. Choose
no keeper, send no further call, and fetch no recording. Return both clip IDs
with the audit open; Step 2 resumes it when the tools return. An ending the
tools answered about but did not confirm remains a misfire.

**Stage one, what the analysis measures.** For each clip, call
`audio-analysis` until it leaves `processing`, and read: its duration,
for the notes; its `key` against the concept's mode; its `bpm`, and
the tempo as felt; its `time_signature`; its sections against the lyric's
structure; the instruments and voice its `terms` and `labels` hear, against
the concept's; any flag on the mix's polish; any genre it reports that the
concept did not ask for; and how it ends. A slow song is often measured at
twice its pulse, so a measured tempo near double the intended one is held
against the sections' lengths before it is called a departure, and both
figures are recorded.

**Stage two, the listening rubric.** Put the same questions to both clips,
with the lyric's lines numbered, and ask for the answers as named fields in
a closing JSON block:

- *The words:* which lines, by number, are not sung as written, and how
  each departs.
- For *Movement and ending*, describe how the arrangement unfolds and
  ends, and where it departs from the concept's choices about either.
- *The listening test:* a line a listener could hum after one hearing; and
  anything theatrical, ceremonial or like a spell.
- *The fit:* what in the recording departs from the concept: an
  instrument, the room, the voice.

A listening answer quotes at most two lines of a lyric, so a departure is
asked for and recorded by its line's number alone. Where a recipe's ⚑ says to listen for words, ask too for any
word or syllable of another language, or of worship, that the lyric did not
hold.

**The whole lyric, from the closing span.** Where a clip's singing ended is
read from its closing span. Ask `audio-listen` about the clip's last forty
seconds, the question naming their start and end times and holding no word
of the lyric, for the last lines sung in them, two at most, word for word,
a line broken off given as far as it was sung, and the time each begins.
Find them in the lyric, in order: they give the last line the clip sang,
and whether it broke off inside it. Where they could stand at more than one
place in the lyric, as a returning refrain's lines can, ask the same of the
twenty seconds that end where the first of them begins, and go on back
until a line the lyric holds once is heard: the lines heard after it are
placed by it. Where a span holds no singing, ask of the forty seconds
before it, back as far as the clip's start. Where no answer places them,
the ending is not confirmed. `audio-lyrics-alignment` places the lyric's
words on the audio as best it can, and it has placed a closing stanza a
clip never reached, so where it and the closing span differ, the closing
span decides. The closing span gives where the singing ended; the rubric's
question on the words gives any line dropped on the way.

**A wordless song** has only its vowel lines, which no listening gives back
line by line. Check instead
that a voice is present in every section meant to have one, that all it
sings is open vowels or syllables of no language, and that its line has a contour that returns, a
phrase heard at least twice. Hold stage one's sections, and how it ends,
against the plan's arc.

**A short clip gets a short audit.** Number the lyric's sections as
written, in order, a refrain once for each time it comes. Where the closing
span places the line a clip sang last in a section numbered below half
their count, stage two asks it, in place of the rubric, one further
question, on what of the concept's sound it held: the voices, the
instruments, the room; the answer is kept with its readouts. A wordless
song numbers the plan's sections, and finds the last one reached from stage
one's sections, held against the plan's arc. Every other clip gets the
whole of stage two. A descent multiplies audits, and they spend the
circle's time.

**A clip misfires** when the call returned none, when it stops short,
when a section is missing, when the words sung are materially not the
words written: a line dropped or replaced, or, in a wordless song, words
sung or no voice; or when its ending is not confirmed, since a clip is
counted whole only on an ending heard. A word slurred or a syllable
stretched is not a misfire.

**A clip stops short** when it ends before its lyric does: before its last
section, or inside it, its singing cut off by the clip's end. It has
stopped short whatever else it did: a clip that also dropped or changed
words on its way has stopped short, and one that sang its last line through
has not, whatever it dropped on the way. A clip whose singing broke off
while the clip ran on misfires on its words, and has not stopped short. For
a wordless song, the last section reached is read from stage one, and
whether its voice was cut off by the clip's end is asked of `audio-listen`.
Stopping short is a misfire, named apart because it is the one the request
can cause, and a fault in the request is answered with a request corrected.

**The choice.** A clip that misfired is out. Between whole clips, the one
that sounds nearer to what was asked for is the keeper, even where a row of
the rule fails in it and holds in the other. How near a clip sounds is
judged by whether it passes the listening test and how closely it holds the
concept, from stage one's measures and stage two's answers on the listening
test, on movement and ending, and on the fit. Read each whole clip's
departures against the rule's derivation as well: between two that stand
alike in sound, the rule decides, and the one that departs from it in fewer
rows is kept. Record why one was kept, with both clips' readouts. A keeper
that departs from the rule in a row cannot be mended, since a new cast is
the operator's alone: the departure is its reservation, by Step 7, and the
notes name the row. The operator set this rule on December 24, 2026: the
mark is already whole in the lyric as it is sent, and the ear that counts a
row off a recording is unreliable.

**The hearing.** Once the selected take has been heard, before leaving,
write exactly one `## Hearing` in `song-notes.md` with one JSON object in a
fence opened by `` ```json `` for the current kept take, replacing an
earlier hearing when a new take is kept.
Give `clip_id`, `heard_ms`, `precision_ms`, and ordered `parts`. Each part
has `id`, `letter`, `start_ms`, `end_ms`, `precision_ms`, and `mood`; use a
unique `id` of `p` followed by ASCII digits (such as `p1`) for each span.
Give `letter` as a single uppercase letter, the same for recurring music, or
explicit `null` when unknown, and give a mood from `palate`'s
`references/mood.md` for each known part. Times start at zero and precision is uncertainty on either side.
Include other timed observations as available, with their uncertainty, using
the hearing fields in `tools/song-map/README.md`. Unknown and observed absence
are distinct.

**The failure rule.** It is read after each call's audit, where both clips
misfired:

- **Both stopped short at the first notch, for the first time:** send the
  first notch once more, unchanged but for a new key, since a double
  stop-short there can be chance.
- **Both stopped short otherwise:** send the next notch down. Where the
  plainest notch has stopped short, the song waits.
- **Both misfired, and not both by stopping short** (none returned, a
  section missing in the middle, words replaced, an ending not confirmed):
  send the same request once more, once in a cast. Where that pair both
  stop short, the two rules above apply to it. Where it misfires
  otherwise, or the cast has had this repeat already, the song waits.

The first call that returns a clip that did not misfire ends the cast, and
the keeper is chosen from that pair as from any. A clip that came back
whole is whole whatever accompanies it: a request for voices alone
answered at full length with instruments does not step down, and its
reservation names the accompaniment. So a cast is at most six calls: four
notches, the first notch's repeat, and one repeat of another misfire.
Every further call carries a new key and Max Mode.

Where the song waits, the return carries what a reading outside the
circle needs, so that nobody casts again to learn what the circle already
saw:

- the descent's table, from the notes;
- what was the same in every call: the lyric and its section tags, the
  model, Max Mode, the sliders, and the voice's gender. Where the plainest notch was sent and failed with
  them, these and Suno's own state on the day are what is left to look
  at;
- for each clip, what of the request it held, from the listening answers,
  since a clip can hold the sound and lose only the length;
- where the notes are.

The renderer stops at what was seen: the song waits for the operator's
word, and the record stands as the whole account.

Where no whole clip passes the listening test, the keeper is still chosen
by *The choice*, above, and its reservation says that it did not pass.

## The Entry's Two Texts

**Song** (`entry/song.md`): the words as the keeper sings them, and these
alone. Each sung line is a line, and a blank line parts two stanzas; the
title is the site's to draw from the working's record, the credit belongs
to the package, and section tags and directions stay in the call. A wordless song's `song.md` holds its vowel
lines as sent, set as a lyric is: they are its lyric, which its rule rests
on, and the one thing the entry's common rules let an entry give as sent.

For a song with words, the text is the lyric as written, corrected line by
line for the departures the audit reported. Where several lines depart and
their sung wording is needed exactly, call `audio-lyrics-alignment` for the
keeper until it
leaves `processing`; it can take ten minutes, and `unavailable` is final.
Where it gives nothing, the page carries the written lyric corrected as far
as the listening answers gave the sung words, `song-notes.md` names the
lines whose sung words are not confirmed, and the return says so.

**Sonic Transmutation** (`entry/song-crafting.md`): Morphology's third group,
the song's, kept in a file of its own. One sentence on the title's
referent, then a list whose one top-level item is `Sonic Transmutation`, in
exact title case, with four items beneath it:

- *Lineage and voice:* the grammar the song stands in, its form, its voice,
  and what accompanies the voice.
  Where the audited keeper makes its genre or form clear, name what is
  heard in this item so the entry assembler can give the recording its
  short genre label.
- *Parametric encoding:* the mark's rule, in the terms of the published
  lyric: its reading, its carrier, and the form the formula takes, so that
  a reader holding the mark from the `Symbolic Reduction` can work it
  again and count it in the Song. Where the keeper departs from the rule
  in a row, state the rule and name the row, and the rule stays as
  planned, the recording's departure named beside it. Where the entry's `Symbolic Reduction` holds no mark, as
  in a working whose face was built before the mark, or the entry has none,
  as in a working that answers, give the mark first:
  both clauses, each with its letters and their positions.
- *Tempo, meter, and key:* as measured, with the pulse as felt where the
  two differ.
- Under *Arc and ending*, describe how the arrangement unfolds and ends in
  the keeper.

The whole group is held true to the recording by the entry's common rules.

**The credit line.** One line that names the song's style or form, as a
listener would name it, such as a round for three voices over a drone,
held to the recording by the entry's common rules as the entry is. Return
it; the act writes it.

## Keeping the Keeper's Audio and Cover

The keeper's audio is kept at once, outside every repository: its WAV,
kept whole as the song's master, and the MP3 the site serves, which the
keeper's tool makes from the master. The keeper is downloaded once, as WAV
alone: a download credit is a work the site can use, so each song spends one.

In harnesses that reach MCP tools through an explicit dispatch call, use
the circle's configured Suno and keeper MCP servers for `audio-download`,
`audio-retrieve`, `keep_song`, and `keep_cover` (see the circle's own
instructions for their server names).

1. **Fetch.** Call `audio-download` with the keeper's `id` and `format:
   wav`, without `confirm`. When Suno answers `requires_credit`, call again
   at once with `confirm: true` and proceed automatically. By standing
   decision, every song's one WAV is downloaded without a separate
   confirmation, since every song's master spends one download credit anyway.
   This standing authorization covers that one download per song alone. Where
   it answers `processing`, call `audio-download` again, since
   `audio-wait` waits on a generation. Where it answers with a wait, such
   as `rate_limited`, *Suno Gotchas* says when it is sent again.
2. **Keep.** Its `url` expires within about an hour: hand it at once, as
   `address`, to the keeper's tool, `keep_song`. It fetches the file from
   Suno's own hosts alone, refuses one that is not a WAV, keeps it whole as
   the master, makes the MP3 from it, and stores both in the keepers' store,
   each under its SHA-256. It answers the MP3's hash and size, then the
   master's under `[song.master]`.
3. **The cover.** For a film build, leave this step to the film
   keeper, which keeps the maker's nominated still, even on repair. For an
   ordinary song, once the audio is kept, call Suno's `audio-retrieve`
   with the keeper's `id`. It is read-only and spends no credit. Hand its
   `cover_image_large_url` at once, as `address`, to the keeper's
   `keep_cover`, reached as `keep_song` is. It fetches from Suno's own
   CDN alone and keeps a JPEG of at most 10 MiB, returning its hash and
   size. For a later request whose audio is already kept, begin here.
4. **Record.** Write the MP3's, the master's, and the cover's hashes and
   sizes in the keeper's record in `song-notes.md` and return them.

Where Suno refuses the download, or the keeper refuses the file, the song
stands: the notes say that its audio is not yet kept, and the return says
so. Where the keeper answers that the master is kept and its MP3 not made,
hand it the same `url` once more while it holds; where that fails too, the notes and the return give the master's hash and
size and the keeper's answer whole.

Where the cover cannot be kept, the song stands: the notes say that its
cover is not yet kept, and the return names the step that failed,
`audio-retrieve` or `keep_cover`, with what it answered. Each step is tried
once, with the repeats named above, and those for an answer that names a
wait (*Suno Gotchas*), as its only repeats.

## Watched, and Not Yet Rules

Two habits of Suno's are watched, not ruled on:

- **Added reverberation:** a room added to a sparse acoustic song that asked
  for a dry one.
- **The double pulse:** a slow song measured at twice its pulse.

Record in `song-notes.md` whether each appeared in this cast, and say so in
the return.

## Suno Gotchas

- **Two clips a call:** every `audio-create` returns two, and both are
  charged in the one call.
- **Variety rewrites the style:** a `variety` above 0 reinterprets the
  `style` for each clip.
- **A set duration is a ceiling,** strict or not: see *The song's length
  is the lyric's*, and the atlas's idiom of the ceiling.
- **The voice is kept:** `instrumental` belongs to songs without a voice, and
  every song has one.
- **The advanced controls:** `style_influence`, `weirdness`,
  `negative_style` and `vocal_gender` need the plan's advanced-controls
  grant. A 403 on them is a failure: return it, and cast again only with
  them.
- **Listening has limits:** five questions unanswered at once, and 200 in a
  day. Read each answer before asking past five.
- **Analysis arrives in parts:** the beats, the sections and the
  description are separate runs, and a part can come minutes later.
- **An answer that names a wait:** Suno can answer any call with a time
  to try again rather than an outcome, such as `rate_limited` with
  `retry_after_seconds` ("too many downloads at once"). Such an answer
  makes nothing and spends no credit, so the call has no outcome yet:
  where the notes record the call, they record it so, for Step 2 to take
  up. Wait the seconds it names, with the shell's `sleep`, and send the
  same call again, with its key where it carries one. A generation sent
  again stays one call of the cast, and a download sent again is the same
  one download under its standing authorization. Within one step, a call is sent again
  in this way at most four times, each after a wait of five minutes or
  less; the repeats for `requires_credit` and `processing` are counted
  apart. Where Suno names a longer wait, or answers with a wait a fifth
  time, the step has failed, and `song-notes.md` and the return give
  Suno's last answer whole. The notes record how many times the call was
  sent.

## The Notes

`song-notes.md` is private, and holds, in this order:

- **The plan,** written before the cast: the section from palate, each
  setting with its reason, the arc section by section, the mark's rule
  and its derivation counted from the lyric, the lyric to send, the title
  and YouTube's tags as planned, the lyric's language, and the ladder
  with the request at each notch in full.
- **The cast** as it happened: the plan the account was on (the record
  that the song is the operator's) and the credits before it; then every
  call: before it is sent, its notch and its key; when it returns, its
  moment, both clips' identifiers and the credits after it, or that it
  returned none.
- **The audit:** each clip's readouts, the choice and its reason, each row
  in which the keeper departs from the rule, and its reservation. Where
  there was more than one call, the descent, as a table: a row for each
  call, with its notch, what that notch gave up against the one before,
  and for each clip its length; its sections against the lyric's; and the
  last line it sang and whether it broke off inside a line, or that its
  ending was not confirmed, or, for a wordless song, the last section it
  reached and whether its voice was cut off there.
- **The hearing,** under exactly `## Hearing`, as the audit specifies.
- **How the cast ended,** in one line: the keeper and the notch it came
  from, or that the song waits.
- **The keeper:** its identifier, where the operator hears it, YouTube's
  tags as finally chosen, and the hashes and sizes of its MP3, its master,
  and its cover, or what is not yet kept; and the lines whose sung words
  are not confirmed.
- **The watched habits,** and what in the song carries the statement.

The notes say what was seen. A guess at a cause is marked as a guess and
kept apart from the readouts.

A new cast adds its record below the earlier one, which stays. The
operator's first reaction to the song, in their words, is added at the
closing, by the act.
