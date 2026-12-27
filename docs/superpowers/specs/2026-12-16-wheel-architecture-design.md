# The Wheel's structural architecture

Slug: wheel-architecture

Home: escapewheel.org

Date: 2026-12-16

Status: Approved on December 16, 2026, after outside review and the liaison's
triage. This is the amended design.

Leveled on December 23, 2026, with the site at `69ed7fd1`. The design stands
as approved. Six workings published since are entered in its tables, the
circle's next casting follows the operator's decision of December 20, 2026,
and [Readers since the approval](#readers-since-the-approval) names what
came to read the Map after it was approved. Each dated note stands beside
the text it brings level.

[ADR 0034](../../adr/0034-the-map-and-the-thread-are-separate.md),
[ADR 0035](../../adr/0035-passes-follow-their-traditions-native-sequence-across-three-tracks.md),
and [ADR 0036](../../adr/0036-published-entries-are-revised-under-change-warrant.md)
record the decisions and their dated amendments.

Amended on December 23, 2026, by the operator's decision of that day: an
integration of a group of stations is a station of its own on the Map, and
the first closes the opening pair. [The integration station](#the-integration-station)
gives the decision, what it leaves open, and what it changes in this
design. A dated note stands beside each rule it supersedes.

Amended on December 24, 2026, to carry
[ADR 0047](../../adr/0047-a-song-may-answer-a-closed-face-as-a-working-of-its-own.md):
a working may be a song that answers a closed face, and has no face of its
own. [A working that answers a face](#a-working-that-answers-a-face) gives
its contract on the new Map and Thread.

Amended on December 25, 2026, by two decisions of the operator's of that
day: alchemy's pass follows George Ripley's twelve gates, and solve and
coagula are two poles that work through the whole pass and do not divide it.
[Alchemy's pass in twelve gates](#alchemys-pass-in-twelve-gates) gives them
and what they change in this design.

Amended on December 26, 2026: the operator's decision of December 25 takes
the three tracks off the stations. No station states a `track`, and each pass
is one list in the Map's order. It supersedes what this design says of a station's
track, which is kept as history
([ADR 0035](../../adr/0035-passes-follow-their-traditions-native-sequence-across-three-tracks.md#amendment-of-2026-12-26)).

## Intent

Separate the Escape Wheel's evolving **Map** (stations in a mutable traversal order,
addressed by stable slugs) from its immutable chronological **Thread** (cast workings,
each carrying a permanent 1-indexed integer `#k` and living at `/entries/<face>/`).
Replace forced two-strand binary alternation inside passes with single-tradition passes
in each tradition's native sequence across three tracks (**Clearing**, **Charging**, and
**Third Force**), keeping the Hub's Apex as a two-station dyad. Restructure the Hub into
the Apex plus nine single-tradition passes (№ 0–61), placing the five *vāyus* whole as
Pass 1 and full alchemy (*solve et coagula*) whole as Pass 2. Reframe **the Braid** as
three strands, publish a chronological Thread index at `/wheel/thread/`, replace
ADR 0014's per-entry operator gate and observation freeze with change-warranted editing
under one empirical guard, and migrate private `sigil-workings` folders to unnumbered
station-slug directories carrying immutable `thread` numbers in `working.toml`.

*Amended on December 23, 2026: the Apex no longer stays a dyad. It opens
with its pair, and a station may follow it, as
[The integration station](#the-integration-station) says.*

Done when the live site renders the new Map and Thread, every old entry and station URL
still reaches its page, `bin/check` and `python3 craft/bin/check` pass, and private
`sigil-workings` and the craft's skills follow the new contract.

## Non-goals

- Revising any station's track reading beyond shipping the concept's readings (with
  provisional choices where the concept left two candidates open) as the Wheel's current
  reading; wear revises them later.
- Designing the Wheel page's visual redesign (Decision 5; it follows this change).
- Designing Guided Practice. The December 16, 16:28 UTC deferral superseded
  the earlier hold for a design session. The course author and released lessons
  keep working through the cutover.
- The circle's next publication, wear, or casting. Camber can publish before the cutover.
- Authoring destination claims or lenses (`metadata-population` and `metadata-emergence`).
- Changing the Watch Face Format packages, kept faces under `faces/`, audio hosting under
  `/audio`, or the statistics collector contract in `weforge-infra`.

## Architectural overview

### 1. The Map and the Thread

Two independent integer domains replace the single overloaded `number` / `seq` axis:

- **The Map (Stations, 0-indexed `№ n`, mutable).** Every station holds a globally
  unique, URL-safe **slug** (`banishing`, `prana`, `calcination`, `viriya`, `viriya-bala`).
  Its canonical address is `/wheel/stations/<slug>/`, and its ledger anchor on its domain
  page is `/wheel/<domain>/#<slug>`. Its structural coordinate `№ n` (`0..61` on the
  current Hub) is **derived directly from document order** across `site/wheel/<n>-<part>.toml`,
  `[[pass]]`, and `[[pass.station]]`, rather than hand-typed on each station. Reordering
  or inserting a station shifts derived `№ n` coordinates without changing any URL or
  directory name.
- **The Thread (Workings, 1-indexed `#k`, immutable).** Every working receives a
  permanent chronological integer `thread` (`1, 2, 3, …`) in casting order once cast
  (past stage `forming`). That integer never changes, even for unstationed faces like
  Unison (`#10`), and even when passes or stations move beneath it. Every entry lives at
  `entries/<face>/` on disk and `/entries/<face>/` on the site, matching `/faces/<face>/`.
- **Two distinct prefixes in prose and UI.** `№ <n>` attaches exclusively to a station;
  `#<k>` attaches exclusively to a working. Neither prefix ever stands on the other axis.

### 2. Three tracks, three-strand Braid, and single-tradition passes

- **The Apex stays a dyad.** `№ 0 Banishing` (`clearing`) and `№ 1 Strength` (`charging`)
  remain the unelaborated vessel and engine (`apex = true`). `site check` refuses
  `third-force` inside an apex pass.
  *Superseded on December 23, 2026, by the operator's decision of that day:
  the Apex opens with this pair, stations may follow it, and the check holds
  the pair alone. See [The integration station](#the-integration-station).*
- **Three tracks inside every pass.** Every station in a pass declares one `track`:
  `clearing`, `charging`, or `third-force` (rendered as **Clearing**, **Charging**, and
  **Third Force**). Stations stand in their tradition's native sequence with no forced
  alternation and no requirement that a pass populate all three tracks. A station's track
  is the Wheel's operational reading of its dominant force, provisional and open to wear.
  *Amended on December 23, 2026: a station whose track the Wheel has not
  read leaves `track` out.*
- **The Braid reframed.** Two strands twist; three strands braid. **The Braid** is
  reframed across `site/copy/philosophy.md` (*Chora, Zoe, and the Braid*),
  `site/wheel/0-hub.md`, `site/wheel/layers.toml`, and `site/glossary.toml` as the
  weaving of Clearing (Chora), Charging (Zoe), and Third Force across each pass's native
  sequence. **Third Force** enters `site/glossary.toml` as a coinage of the site's own
  (`own = true`), alongside `Clearing` and `Charging`.
- **The four Quarters** inherit single-tradition passes, native sequence, and three-track
  emergent topology when the Wheel reaches them (`site/wheel/layers.toml` is updated to
  state this).

### 3. The Hub's nine passes (№ 0–61)

*Superseded on December 25, 2026, as to Pass 2 from № 10 on, and as to each
number after it: the pass has twelve stations, and Suññatā is № 19. See
[Alchemy's pass in twelve gates](#alchemys-pass-in-twelve-gates).*

| Pass | Derived № | Slug | Station | Track | Published faces (casting order) |
| --- | :-: | --- | --- | --- | --- |
| **The apex** | 0 | `banishing` | Banishing | `clearing` | `salt-and-void` (`#1`), `isobar` (`#13`), `azimuth` (`#24`) |
| | 1 | `strength` | Strength | `charging` | `panthera` (`#2`), `marrow` (`#14`), `quick` (`#25`) |
| **Pass 1 · The vāyus** | 2 | `prana` | Prāṇa | `charging` | `tide-basin` (`#4`), `diastole` (`#16`), `gossamer` (`#26`) |
| | 3 | `apana` | Apāna | `clearing` | `nadir` (`#6`), `efflux` (`#18`), `cradle` (`#28`) |
| | 4 | `samana` | Samāna | `third-force` | `athanor` (`#8`), `tincture` (`#20`), `tryst` (`#21`) |
| | 5 | `udana` | Udāna | `charging` | `thermal` (`#9`), `camber` (`#22`), `tact` (`#29`) |
| | 6 | `vyana` | Vyāna | `third-force` | `perfusion` (`#12`), `sinew` (`#23`) |
| **Pass 2 · Alchemy** | 7 | `calcination` | Calcination | `clearing` | `datum-zero` (`#3`), `calx` (`#15`) |
| | 8 | `dissolution` | Dissolution | `clearing` | `meniscus` (`#5`), `lamina` (`#17`) |
| | 9 | `separation` | Separation | `clearing` | `cupel` (`#7`), `interval` (`#19`) |
| | 10 | `conjunction` | Conjunction | `third-force` | *(new)* |
| | 11 | `fermentation` | Fermentation | `charging` | *(new)* |
| | 12 | `distillation` | Distillation | `third-force` | *(new)* |
| | 13 | `coagulation` | Coagulation | `charging`* | *(new)* |
| **Pass 3 · The mind** | 14 | `sunnata` | Suññatā | `clearing` | `diaphane` (`#11`) |
| | 15 | `animitta` | Animitta | `clearing` | |
| | 16 | `appanihita` | Appaṇihita | `clearing` | |
| | 17 | `chanda` | Chanda | `charging` | |
| | 18 | `viriya` | Viriya | `charging` | |
| | 19 | `citta` | Citta | `third-force` | |
| | 20 | `vimamsa` | Vīmaṃsā | `charging` | |
| **Pass 4 · Agency** | 21 | `epoche` | Epochē | `clearing` | |
| | 22 | `apatheia` | Apatheia | `clearing` | |
| | 23 | `ataraxia` | Ataraxia | `clearing` | |
| | 24 | `prohairesis` | Prohairesis | `charging` | |
| | 25 | `tonos` | Tonos | `third-force` | |
| | 26 | `prosoche` | Prosochē | `third-force` | |
| | 27 | `andreia` | Andreia | `charging` | |
| **Pass 5 · The heart-will** | 28 | `tawba` | Tawba | `clearing` | |
| | 29 | `zuhd` | Zuhd | `clearing` | |
| | 30 | `samt` | Ṣamt | `clearing` | |
| | 31 | `fana` | Fanāʼ | `clearing` | |
| | 32 | `himma` | Himma | `charging` | |
| | 33 | `dhikr` | Dhikr | `charging` | |
| | 34 | `sabr` | Ṣabr | `charging` | |
| | 35 | `yaqin` | Yaqīn | `charging` | |
| **Pass 6 · Unshakable power** | 36 | `kamacchanda` | Kāmacchanda | `clearing` | |
| | 37 | `byapada` | Byāpāda | `clearing` | |
| | 38 | `thina-middha` | Thīna-middha | `clearing` | |
| | 39 | `uddhacca-kukkucca` | Uddhacca-kukkucca | `clearing` | |
| | 40 | `vicikiccha` | Vicikicchā | `clearing` | |
| | 41 | `saddha` | Saddhā | `charging` | |
| | 42 | `viriya-bala` | Viriya | `charging` | *(explicit `slug = "viriya-bala"`)* |
| | 43 | `sati` | Sati | `third-force` | |
| | 44 | `samadhi` | Samādhi | `charging` | |
| | 45 | `panna` | Paññā | `third-force` | |
| **Pass 7 · The pulse** | 46 | `the-gap-between-breaths` | The gap between breaths | `clearing` | |
| | 47 | `iccha` | Icchā | `charging` | |
| | 48 | `the-gap-between-thoughts` | The gap between thoughts | `clearing` | |
| | 49 | `jnana` | Jñāna | `third-force` | |
| | 50 | `the-gap-between-actions` | The gap between actions | `clearing` | |
| | 51 | `kriya` | Kriyā | `charging` | |
| **Pass 8 · Emergence** | 52 | `ain` | Ain | `clearing` | |
| | 53 | `ain-soph` | Ain Soph | `clearing` | |
| | 54 | `ain-soph-aur` | Ain Soph Aur | `clearing` | |
| | 55 | `tzimtzum` | Tzimtzum | `clearing`\\* | |
| | 56 | `shefa` | Shefa | `charging` | |
| | 57 | `yesod` | Yesod | `third-force` | |
| **Pass 9 · The bridge** | 58 | `wu` | Wu | `clearing` | |
| | 59 | `jing` | Jing | `charging` | |
| | 60 | `qi` | Qi | `third-force` | |
| | 61 | `shen` | Shen | `third-force`* | |

*An asterisk marks a track chosen where the concept left alternatives. See [Answered from silence](#answered-from-silence).

Unstationed working (`site/wheel/apart.toml`): `unison` (`#10`), cast for `vyana`.

*Amended on December 23, 2026.* The table is the Map that the cutover
builds. The first integration station closes the opening pair. It has no
name yet, and a station is written under its name, so the table has no row
for it. Once it is named and written, with its track or without, it stands
after Strength as № 2, and each number from Prāṇa on moves up by one.

### 4. Chronological Thread assignment

The first six workings follow ADR 0005 and the public founding commit
`4f60a1f5`. Cupel enters at `2bbce089`, and the public and private
histories settle the subsequent order, including Lamina before Efflux.
These published assignments describe the design baseline, `#1` to `#21`,
and the six workings published from December 17 to December 23, 2026,
`#22` to `#26` and `#28`, entered on December 23, 2026. *Corrected on
December 24, 2026: Cradle was entered as `#27`, from the order of
publication. The Thread is the order of casting, which makes it `#28`, and
the site reports `#27` as a gap.* Tact, `#29`, published on December 24,
2026, was added with that number from the private record. The private hand
carries the settled assignments of cast workings awaiting publication and
reconciles all later castings in casting order at the cutover.

| Thread | Face | Station (new Map) | Legacy entry slug | Status | Evidence |
| :-: | --- | --- | --- | --- | --- |
| `#1` | Salt & Void (`salt-and-void`) | № 0 Banishing | `0-salt-and-void` | published 2026-11-27 | Original № 0 |
| `#2` | Panthera (`panthera`) | № 1 Strength | `1-panthera` | published 2026-11-27 | Original № 1 |
| `#3` | Datum Zero (`datum-zero`) | № 7 Calcination | `2-datum-zero` | published 2026-11-27 | Original № 2 |
| `#4` | Tide Basin (`tide-basin`) | № 2 Prāṇa | `3-tide-basin` | published 2026-11-27 | Original № 3 |
| `#5` | Meniscus (`meniscus`) | № 8 Dissolution | `4-meniscus` | published 2026-11-27 | Original № 4 |
| `#6` | Nadir (`nadir`) | № 3 Apāna | `5-nadir` | published 2026-11-27 | Original № 5 |
| `#7` | Cupel (`cupel`) | № 9 Separation | `6-cupel` | published 2026-11-27 | Original № 6 |
| `#8` | Athanor (`athanor`) | № 4 Samāna | `7-athanor` | published 2026-11-28 | `published = 2026-11-28` |
| `#9` | Thermal (`thermal`) | № 5 Udāna | `8-thermal` | published 2026-11-29 | `published = 2026-11-29` |
| `#10` | Unison (`unison`) | *(apart; cast for `vyana`)* | `9-unison` | published 2026-11-30 | Public entry and Map record |
| `#11` | Diaphane (`diaphane`) | № 14 Suññatā | `10-diaphane` | published 2026-12-01 | Public entry and Map record |
| `#12` | Perfusion (`perfusion`) | № 6 Vyāna | `9-perfusion` | published 2026-12-02 | ADR 0008 and public entry |
| `#13` | Isobar (`isobar`) | № 0 Banishing | `0-isobar` | published 2026-12-06 | Public entry and Map record |
| `#14` | Marrow (`marrow`) | № 1 Strength | `1-marrow` | published 2026-12-07 | Public entry and Map record |
| `#15` | Calx (`calx`) | № 7 Calcination | `2-calx` | published 2026-12-08 | Public entry and Map record |
| `#16` | Diastole (`diastole`) | № 2 Prāṇa | `3-diastole` | published 2026-12-09 | Public entry and Map record |
| `#17` | Lamina (`lamina`) | № 8 Dissolution | `4-lamina` | published 2026-12-10 | Public entry and Map record |
| `#18` | Efflux (`efflux`) | № 3 Apāna | `5-efflux` | published 2026-12-12 | Public entry and Map record |
| `#19` | Interval (`interval`) | № 9 Separation | `6-interval` | published 2026-12-12 | Public entry and Map record |
| `#20` | Tincture (`tincture`) | № 4 Samāna | `7-tincture` | published 2026-12-13 | Public entry and Map record |
| `#21` | Tryst (`tryst`) | № 4 Samāna | `7-tryst` | published 2026-12-14 | Public entry and Map record |
| `#22` | Camber (`camber`) | № 5 Udāna | `8-camber` | published 2026-12-17 | Public entry and Map record |
| `#23` | Sinew (`sinew`) | № 6 Vyāna | `9-sinew` | published 2026-12-17 | Public entry and Map record |
| `#24` | Azimuth (`azimuth`) | № 0 Banishing | `0-azimuth` | published 2026-12-18 | Public entry and Map record |
| `#25` | Quick (`quick`) | № 1 Strength | `1-quick` | published 2026-12-19 | Public entry and Map record |
| `#26` | Gossamer (`gossamer`) | № 2 Prāṇa | `3-gossamer` | published 2026-12-20 | Public entry and Map record |
| `#28` | Cradle (`cradle`) | № 3 Apāna | `5-cradle` | published 2026-12-23 | Public entry and Map record |
| `#29` | Tact (`tact`) | № 5 Udāna | `8-tact` | published 2026-12-24 | Public entry and Map record |

## Data model and source schemas

### 1. Domain files (`site/wheel/<n>-<part>.toml`)

`[[set]]` is replaced by `[[pass]]`, and `[[set.station]]` by `[[pass.station]]`.
`PartFacts.sets: Vec<Set>` in `tools/site/src/source.rs` becomes `passes: Vec<Pass>`.

```toml
[[pass]]
name = "Pass 2 · Alchemy"          # required: pass heading (anchored by source::anchor(name))
apex = false                       # optional (default false); true only for the two-station Apex
tradition = "Solve et coagula"     # optional plain label rendered beneath the pass heading
text = "Transformation of the body’s material ground, from dissolution to durable form."
operations = ["Solve", "Coagula"]  # optional: canonical glossary names (replaces Set.operation)
sign = "Alchemy · {}"              # optional: default card sign for stations in this pass

[[pass.station]]
name = "Calcination"
# slug = "calcination"             # optional override; defaults to source::anchor(name)
track = "clearing"                 # required: "clearing" | "charging" | "third-force"
sign = "Solve · {}"                # optional override of pass.sign
line = "Burning off excess heat, friction, and presiding obsession."
caption = "The heat that burns through a fixation."
text = '''...'''
faces = ["datum-zero", "calx"]
```

*Amended on December 23, 2026, for the example above: `apex = true` marks
the Hub's opening group, which opens with its pair and is no longer two
stations and no more, and `track` is no longer required, since a station
may leave it out. See
[The integration station](#the-integration-station).*

Struct changes in `tools/site/src/source.rs`:

- Add `#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)] #[serde(rename_all = "kebab-case")] pub enum Track { Clearing, Charging, ThirdForce }`, with methods `label(&self) -> &'static str` (`"Clearing"`, `"Charging"`, `"Third Force"`) and `class(&self) -> &'static str` (`"clearing"`, `"charging"`, `"third-force"`).
- Replace `Set` with `Pass`:
  - `name: String`
  - `#[serde(default)] apex: bool`
  - `tradition: Option<String>`
  - `text: Option<String>`
  - `#[serde(default)] operations: Vec<String>`
  - `sign: Option<String>`
  - `#[serde(default, rename = "station")] stations: Vec<Station>`
- Update `Station`:
  - Remove `seq: Option<u32>` (derived from traversal order).
  - Rename `anchor: Option<String>` to `slug: Option<String>`, with `pub fn slug(&self) -> String { self.slug.clone().unwrap_or_else(|| anchor(&self.name)) }`.
  - Add required `pub track: Track`.
    *Superseded on December 23, 2026: `pub track: Option<Track>`, absent
    where the station leaves `track` out.*
  - Add optional `pub sign: Option<String>`.
  - Keep `name`, `line`, `caption`, `text`, `faces`, and ADR 0029 metadata fields (or `claims` once `metadata-emergence` lands; see [Coordination with in-flight changes](#coordination-with-in-flight-changes)).
- Remove `source::braids` and `Part::groups` (every pass is already a single `Pass` struct).
- Add `pub fn station_seqs(parts: &[Part]) -> BTreeMap<String, u32>` deriving `0..` in part → pass → station order.
- Update `source::wheel_order` to map each face to `(derived_seq, casting_index)` for stationed faces and `(u32::MAX, apart_index)` for unstationed faces.

Pass metadata for `site/wheel/0-hub.toml`:

- **The apex** (`apex = true`, `sign = "Spare · {}"`, `operations = []`)
- **Pass 1 · The vāyus** (`tradition = "Yogic vital winds"`, `text = "Vital flow, and the body’s autonomic homeostasis."`, `operations = ["Vāyus"]`, `sign = "{} vāyu"`)
- *(The line, the station signs, and the last three names superseded on
  December 25, 2026: see
  [Alchemy's pass in twelve gates](#alchemys-pass-in-twelve-gates).)*
  **Pass 2 · Alchemy** (`tradition = "Solve et coagula"`, `text = "Dissolving what has hardened, and fixing what has been refined."`, `operations = ["Solve", "Coagula"]`, `sign = "Alchemy · {}"`, with station-level `sign = "Solve · {}"` on Calcination, Dissolution, and Separation and `sign = "Coagula · {}"` on Conjunction, Fermentation, Distillation, and Coagulation)
- **Pass 3 · The mind** (`tradition = "Buddhism"`, `text = "Attention, without lust of result."`, `operations = ["Vimokkhamukha", "Iddhipāda"]`)
- **Pass 4 · Agency** (`tradition = "Stoicism"`, `text = "Sovereignty, and nerve that holds under load."`, `operations = ["Tonos"]`)
- **Pass 5 · The heart-will** (`tradition = "Sufism"`, `text = "Warm, certain will, and endurance."`, `operations = ["Takhliya", "Taḥliya"]`)
- **Pass 6 · Unshakable power** (`tradition = "Buddhism"`, `text = "The faculties made unshakable, at the threshold of jhāna."`, `operations = ["Nīvaraṇa", "Bala"]`)
- **Pass 7 · The pulse** (`tradition = "Kashmir Śaivism"`, `text = "The interval, and the instant at which stillness pulses into movement."`, `operations = ["Madhya", "Spanda"]`)
- **Pass 8 · Emergence** (`tradition = "Kabbalah"`, `text = "The emergence of form from the limitless."`, `operations = ["Three veils of negative existence", "Tzimtzum"]`)
- **Pass 9 · The bridge** (`tradition = "Daoism"`, `text = "The vessel and the three treasures joined in one continuous current, passing into the East."`, `operations = ["Wu", "Sanbao"]`)

### 2. Entries (`entries/<face>/entry.toml`)

Every published entry directory is renamed via `git mv` from `entries/<old-seq>-<face>/`
to `entries/<face>/` at cutover.

```toml
thread = 14                # required: immutable 1-indexed casting integer (replaces `number`)
name = "Marrow"
line = "The sheer animal pleasure of being alive."
face = "marrow"
published = 2026-12-07
# Other entry fields follow.
```

- `Facts.number: u32` becomes `Facts.thread: u32`.
- `entry.slug` must equal `entry.facts.face`.
- Station membership is never typed in `entry.toml`; it is derived solely from
  `site/wheel/*.toml` (or `site/wheel/apart.toml`).

### 3. Faces with no station (`site/wheel/apart.toml`)

```toml
heading = "Station not yet known"

[[face]]
face = "unison"
cast_at = "vyana"          # stable station slug (replaces `at = 9`)
line = "The five sheaths ringing as one bell."
text = "Unison was cast for Vyāna and proved to work something other than its station. It is of the Wheel, and where it stands in the Wheel is still open."
note = "Cast on 29 November 2026 for Vyāna (then № 9). What it works is not Vyāna: its statement rings all five *kośas*, where Vyāna moves within one. Its station in the Wheel is not yet known."
```

- `ApartFace.at: u32` becomes `ApartFace.cast_at: String`.
- `site check` requires `cast_at` to match the slug of an existing station in
  `site/wheel/*.toml`.

### 4. Permanent redirects (`site/redirects.toml`)

One checked file records the retired entry and station addresses:

```toml
[[entry]]
from = "0-salt-and-void"
entry = "salt-and-void"
legacy_seq = 0
card = "card-f6495cc8326b.png"   # the share card it had there

[[station]]
from = 0
station = "banishing"
```

The key `entry` was `face` until December 24, 2026. It names the entry's
directory, which for a working that answers is not a face's.

Every address retired at the cutover has a direct static redirect to the
same working or station at its canonical address. The renderer follows
its Philosophy alias precedent with a canonical link, meta refresh,
`noindex`, and a visible fallback link. The Markdown twin contains a link
to the canonical route, as the existing alias twin does. A content-hashed
redirect script preserves inbound fragments such as `#song` and
`#formulation`. Keep old domain fragments reaching the relevant pass or
station. In particular, `#pass-1-the-body` leads to the first of the two
replacement passes, the vāyus. Redirects stay out of search, the sitemap,
the generated Statistics list, and `llms.txt`.

A page shared before the cutover names its share card at the old address, so
the entry's present card is served there too, under the old name (entered on
December 23, 2026, from the outside review of the build).

Each canonical entry row claims the former address alongside its own, and
keeps the id of its old row, which a bookmark may name.
Station rows also claim the old station addresses. The renderer and
`site/statistics.js` distinguish former addresses from the kept face in
the address list. The Statistics collector keeps counting as before.

### 5. Door card rows (`site/copy/door.md` and `tools/site/src/door.rs`)

`tools/site/src/door.rs` `` updates its token
grammar to match slug-based destinations:

| Row kind | Old token | New token |
| --- | --- | --- |
| `station` | Station integer (`1 6 7`) | Station slug (`strength separation samana`) |
| `working` | Numbered entry slug (`6-interval`) | Unnumbered face slug (`interval`) |
| `quarter`, `domain`, `philosophy`, `mix` | Unchanged | Same, with `station:<slug>` and `working:<face>` inside `mix` |

In `site/copy/door.md`:

- `{{cards: station 1 6 7}}` becomes `{{cards: station strength separation samana}}`.
- `[In your headphones](/entries/0-isobar/#song)` becomes
  `[In your headphones](/entries/isobar/#song)`.

### A working that answers a face

Entered on December 24, 2026. The design is
[the answering song's](2026-12-23-answering-song-design.md), and this is
what it comes to here:

- Its directory is `entries/<name>/`, by the rule that makes a face's
  directory from its name (`source::directory_name`), applied to its own.
  It is no face's directory.
- Its `entry.toml` holds `answers`, the directory of the face it answers,
  and no `face`. It holds its own `thread`, which is above the answered
  working's.
- Its station, track, and place in the Map's order are the answered face's.
  It counts toward no chord, and is on neither the path between entries nor
  the walk of songs.
- The Thread lists it in its own row, placed by the face it answers, and
  the dial's hand follows it to that face's station.
- Its feed item's ID and second are a new entry's, from its directory and
  its `thread`. One published before the cutover takes an `[[entry]]` in
  `site/redirects.toml`, as every other published entry does.

### 6. Destination projection (`tools/site/src/destination.rs`)

- `DestinationId::Station(u32)` becomes `DestinationId::Station(String)` (station slug).
- `DestinationId::Working(String)` holds the unnumbered `face` slug.
- `StationKey` simplifies to `String` (the globally unique station slug; domain lives on
  `StationFacts.domain: String`).
- `StationFacts` drops `strand: Option<StrandKey>` and `strand_position: Option<StrandPosition>`,
  and carries:
  - `domain: String`
  - `slug: String`
  - `name: String`
  - `seq: u32` (derived)
  - `pass: PassKey` (`{ domain: String, index: usize }`)
  - `track: Track` *(superseded on December 23, 2026: `track: Option<Track>`)*
  - `line`, `caption`, `faces` (as today)
- `StrandKey`, `StrandPosition`, and `Strand` are replaced by `PassKey` and
  `PassFacts { name: String, apex: bool, tradition: Option<String>, operations: Vec<TermReference> }`.
- `DestinationKind::Working` gains `thread: u32`.
- `station_path(station: &Station)` returns `Some(format!("{STATION_INDEX}{}/", station.slug()))`
  whenever `station.text.is_some()`.
- `operation()` check simplifies: for every non-apex pass, validate each term in
  `pass.operations` against `site/glossary.toml`, accepting sealed lineage terms and
  own terms. Emit a notice if a non-apex pass has an empty operations list. Remove `heading_agrees()` and
  `numbered()`.

## Notation, rendering, navigation, and feeds

### 1. Notation across surfaces

| Surface | Stationed working | Unstationed working | Station alone |
| --- | --- | --- | --- |
| Map-ordered listings (tags, Installation, Approaches, `<title>`, search title, full-screen page, feed `<title>`, `llms.txt` Entries) | `№ <n> <Station> · #<k> <Face>` | `#<k> <Face>` | `№ <n> <Station>` |
| Thread-ordered index (`/wheel/thread/`) | `#<k> <Face> · № <n> <Station>` | `#<k> <Face> · Station not yet known` | — |
| Entry page head (`entry_page`) | Breadcrumb `<Domain> / <Pass> / <Track>`; `.station-id` `№ <n> · <Station>`; `.working-id` `#<k>`; `<h1><Face></h1>` | Breadcrumb `Station not yet known`; `.working-id` `#<k>`; `<h1><Face></h1>` | — |
| Entry Markdown twin (`twin::entry`) | `# <Face>` + `- Thread: #<k>` + `- Place: <Domain> / <Pass> / <Track>: № <n> <Station>` | `# <Face>` + `- Thread: #<k>` + `- Place: [Station not yet known](/wheel/index.md)` | — |
| Domain page station cell (`cell`) | Head: `№ <n> <Station>` + track mark/label; each face caption: `#<k> <Face>` | — | Head: `№ <n> <Station>` + track mark/label (shown even when unpopulated) |
| Home card kicker (`HomeCards`) | `#<k> · № <n> <Station> · <Track>` (with track mark) | `#<k>` | `№ <n> · <Pass short> · <Track>` (with track mark) |
| Entry share title (`og:title`) | `<Face>, a horological sigil for <state>` (unchanged) | Unchanged | — |

In `text_of()` (`render.rs`), exclude `<div class="working-id">` and `<span class="track-of">`
from search body text (matching `.station-id` and `.strand-of`).

*Amended on December 23, 2026: where a station has no track, each surface
above leaves the track's term out, with its mark and its separator.*

### 2. Three-column ledger and mobile collapse

- **Track marks (`.track-mark`, replacing `.breath`):**
  - `clearing`: open circle (Chora, existing visual weight).
  - `charging`: closed/filled circle (Zoe, existing visual weight).
  - `third-force`: ringed dot — an open circle containing a centered dot (visually
    joining Chora's rim and Zoe's point, distinct from the diamond `.seed-mark`).
- **Apex (`apex = true`):** renders as a two-column dyad ledger (`Clearing` | `Charging`)
  with class `ledger ledger--dyad`.
  *Amended on December 23, 2026: a station may follow the pair. While no
  station of the Apex is of the third force, the Apex keeps its two columns,
  the pair side by side and each later station in a row below. Once one is,
  the Apex is a ledger of three columns like any pass, with a row to each
  station. A station with no track takes a row of its own across the columns
  that stand. See [The integration station](#the-integration-station).*
- **Passes (`apex = false`):** render as a three-column ledger (`Clearing` | `Charging` |
  `Third Force`) with class `ledger ledger--triad`:
  - Row 1 holds three column headings (`<h3 class="track-head clearing">`,
    `<h3 class="track-head charging">`, `<h3 class="track-head third-force">`), each
    preceded by its `.track-mark`. Even when a pass leaves one column empty (such as
    Pass 5, which has no Third Force stations), all three column headers stand so every
    pass aligns on the same three-track grid and the empty column stays visible.
  - Below them stands one `<ol class="turns">` in native Map order (`№ n` ascending).
  - On desktop (`>= 721px`), **each station occupies its own row** and is placed in
    `grid-column: 1` (`clearing`), `grid-column: 2` (`charging`), or `grid-column: 3`
    (`third-force`), with subtle vertical track rules. Strict downward progression lets
    the reader trace every tradition's emergent path through the three forces without
    ambiguity.
  - Below `721px`, the three column headers hide, `.turns` collapses to one sequential
    column in DOM (Map) order, and each station's `.track-of` shows its track mark and
    label (`Clearing`, `Charging`, `Third Force`) in text.
- The pass heading is followed by its tradition when supplied, then its
  introductory text. Each station in the domain Markdown twin links its
  slug-addressed station page so readers distinguish stations of the same name.
- Every station cell displays its derived `№ <n>` in `.station-head` whether populated or
  unpopulated, so the Map's numbering (`№ 0–61`) is legible across unpopulated passes
  (including Pass 2's coagula stations).
- Update `design/components/` ledger/genesis CSS and `design/specimen/specimen.html`
  ``.

### 3. The Wheel page (`/wheel/`), the dial (`dial.rs`), and the Thread index (`/wheel/thread/`)

- **Map coverage on the dial (`dial.rs`).** `dial::Domain.passes` maps directly to
  `PartFacts.passes` (10 groups on the Hub, 62 ticks). `Tick::Coming`, `Tick::Made`, and
  `Tick::Chord` remain unchanged. Published coverage lights № 0–9 and № 14, visibly
  leaving № 10–13 open for coagula.
- **Dial hand (`Stand`) follows the live Thread.** Instead of pointing at the
  highest-numbered populated station (`max seq`), `dial::Dial` receives the target
  station coordinate (`hand: Option<(usize, usize, usize)>` or a `Tick` flag / target
  pass+station index) of the **latest published stationed working by `thread`**.
  - On `/wheel/`'s dial key, `"Where the Wheel stands: …"` becomes:
    - when the latest published working is stationed:
      `"Latest working: #<k> <Face>, at № <n> <Station> (in <Domain> · <Pass>)"`;
    - when the latest published working has no station:
      `"Latest working: #<k> <Face> (station not yet known)"`, while the dial hand stays
      on the latest stationed working.
  - On `/wheel/`'s zone directory, `"Standing at …"` becomes `"Latest working: #<k> <Face>
    at № <n> <Station> · <Pass>"` on the domain holding the latest stationed working.
- **"Coming soon" removed.** Delete `SOON` and `soon_station()` from `render.rs`. No
  domain page renders a "Coming soon" badge.
- **New `/wheel/thread/` route.**
  - HTML at `/wheel/thread/index.html`, Markdown twin at `/wheel/thread/index.md`.
  - Modeled on `/wheel/stations/` (`station_index()`), titled `The Thread · escapewheel.org`,
    heading `The Thread`, theme `"Every published working of the Wheel in casting order."`
  - `<ol class="stations telling" role="list">` lists every published entry in ascending
    `thread` order:
    - Stationed: `#<k> <Face>` (linked to `/entries/<face>/`) · `№ <n> <Station>` (linked
      to `/wheel/stations/<slug>/` or ledger anchor) · `<published>`.
    - Unstationed: `#<k> <Face>` (linked to `/entries/<face>/`) · `Station not yet known`
      (linked to `/wheel/#station-not-yet-known`) · `<published>`.
  - Navigation: linked from `/wheel/` alongside `Stations` (`Stations` and `The Thread`),
    from the footer's `Wheel` section immediately under `Stations`, and included in
    `sitemap.xml`, `assets/search.json`, `llms.txt` (new `## The Thread` or bullet under
    `## The Wheel`), and `/statistics/` (`#page-wheel-thread`). Header marks `The Wheel`
    `aria-current="true"` on `/wheel/thread/`.
- **Previous / Next path and `wheel/manifest`.**
  - Entry `prev`/`next` navigation and `wheel/manifest` keep **the Wheel's order** (Map
    order: derived station `seq`, then casting order within a chord; unstationed faces
    after all stationed faces in `wheel/manifest`, and off entry `prev`/`next`).
  - Note: separating the vāyus and alchemy changes `wheel/manifest` order (the five *vāyus*
    move ahead of *solve*): regenerate `wheel/manifest` in the new Map order during the
    migration commit.

### 4. Publication order and Atom feed stability

- **Publication order** (`publication_order()`): sort by `(day(&e.facts.published),
  e.facts.thread)` descending. Because `thread` is unique, same-day ordering is strictly
  deterministic and matches casting order.
- **Atom feed backward compatibility (ADR 0014):**
  - Every entry listed in `site/redirects.toml` (`[[entry]]`) keeps its original
    `<id>{origin}/entries/{from}/</id>` and uses `legacy_seq` as its second offset in
    `<published>` and `<updated>` so already-syndicated items neither duplicate nor shift
    timestamps in feed readers. Its `<link rel="alternate">` and `<link type="text/markdown">`
    point to `/entries/<face>/` and `/entries/<face>/index.md`.
  - Every new entry not in `site/redirects.toml` (first published after the cutover) uses
    `<id>{origin}/entries/<face>/</id>` and `entry.facts.thread` as its second offset.
  - Updating published entries during the structural alignment pass sets `corrected =
    <cutover merge date>` on each edited entry, updating `<updated>` and sitemap
    `<lastmod>` per ADR 0014 / ADR 0036.

### 5. `site check` updates (`tools/site/src/check.rs`)

- **Pass & station checks:**
  - Every `[[pass]]` has a nonempty plain `name`; if `apex == true`, every station's
    `track` must be `Clearing` or `Charging` (refuse `ThirdForce`).
    *Superseded on December 23, 2026: if `apex == true`, the first two
    stations are one `Clearing` and one `Charging`, and the check asks nothing
    of the tracks of the stations after them. See
    [The integration station](#the-integration-station).*
  - Every station's `slug` (explicit or derived) is plain anchor form, nonempty, not
    `"main"` or `"index"`, and **globally unique** across all parts in `site/wheel/`.
  - No station `slug`, pass anchor, or seed anchor collides on the same domain page.
  - Reserve both `"stations"` and `"thread"` as forbidden domain slugs.
  - Validate every canonical term in `pass.operations` against `site/glossary.toml`.
- **Entry & Thread checks:**
  - `entry.slug == entry.facts.face`. *(Amended on December 24, 2026: a
    working that answers has its own name's directory instead.)*
  - `entry.facts.thread >= 1` and unique across all entries.
  - Emit a **notice** (not an error) if any integer `1..max_thread` is absent among
    published entries (so an unpublished earlier casting never blocks a
    later casting from publishing).
  - Tag check keeps refusing `direction:` and `strand:` (and adds `track:` to
    `STRANDS_OWN`, updating the error message to say the station's track in `site/wheel/`
    states it).
- **Apart check:**
  - `apart.face.cast_at` must resolve to an existing station slug in `site/wheel/`.
- **Redirect checks (`site/redirects.toml`):**
  - Every `[[entry]]` has a unique `from` (valid path segment, not equal to any live entry
    slug) and an `entry` matching a published entry.
  - Every `[[station]]` has a unique `from` integer and a `station` slug matching a
    station that has a station page (`text.is_some()`).
  - No redirect path collides with any live rendered route.
- **Voice checks (`check::texts()`):**
  - Update `texts()` to traverse `part.facts.passes` (`pass.name`, `pass.tradition`,
    `pass.text`, `pass.operations`, and each station's `line`, `caption`, `text`, and
    metadata).

## Alchemy's pass in twelve gates

The operator decided on December 25, 2026, that alchemy's pass follows the
twelve gates of George Ripley's *Compound of Alchymy* (1591), in his order:

| № | Slug | Station | Track |
| :-: | --- | --- | --- |
| 7 | `calcination` | Calcination | `clearing` |
| 8 | `dissolution` | Dissolution | `clearing` |
| 9 | `separation` | Separation | `clearing` |
| 10 | `conjunction` | Conjunction | `third-force` |
| 11 | `putrefaction` | Putrefaction | |
| 12 | `congelation` | Congelation | |
| 13 | `cibation` | Cibation | |
| 14 | `sublimation` | Sublimation | |
| 15 | `fermentation` | Fermentation | `charging` |
| 16 | `exaltation` | Exaltation | |
| 17 | `multiplication` | Multiplication | |
| 18 | `projection` | Projection | |

Reason: the seven names this design took are a modern list, found in no old
text that was checked. Ripley's is a real old sequence, and it keeps the
three published stations and Conjunction where they were.

The operator decided the same day that solve and coagula are two poles that
work through the whole pass, and do not divide it. Reason: Ripley calls
loosing and knitting the art's two poles, at the end of his fourth gate, and
this stays true whatever length the pass has.

Each number after the pass moves up by five. No slug, address, or Thread
number changes, since the four stations this design added had no page yet.

- **The length is open.** How many of the twelve the pass keeps is not
  decided. So the nine stations from Conjunction on have a name and a slug
  and no account, line, or caption. A station with no account has no page,
  and dropping one costs no address. No check, test, or page counts on
  twelve.
- **The tracks.** Conjunction and Fermentation keep the tracks this design
  read for them. The Wheel has read none for the seven gates new to the
  Map, and each leaves `track` out, which `site check` reports as a notice.
- **The signs.** No station names a pole on its card. Each takes the pass's
  sign, `Alchemy · {}`.
- **The words.** The operator approved the pass's line, the accounts of the
  three published stations, the glossary's Solve and Coagula, and the
  Library's shelf. They stand in `site/`. The four coagula accounts and the
  Coagula entry drafted below fall away.
- **The entries.** No sentence about a working's place gives solve or
  coagula a first station, a last, or a count.

## The four coagula station accounts

*Withdrawn on December 25, 2026, before any was published, with the
companion glossary entry below. See
[Alchemy's pass in twelve gates](#alchemys-pass-in-twelve-gates).*

Written in the Wheel's voice (`craft/voice/voice.md`), in American English with the
serial comma (ADR 0006), citing Martin Ruland's *Lexicon of Alchemy* (trans. A. E. Waite,
1893)—a rung-1 primary source already sealed in `site/glossary.toml` and cited by Pass 2's
*solve* stations. The filing checked each headword against the live text.
The glossary pass still calls for its own second reading and seal.

```toml
[[pass.station]]
name = "Conjunction"
track = "third-force"
sign = "Coagula · {}"
line = "Bringing the parted elements into one working union."
caption = "The separated parts joined into one whole."
text = '''
In Martin Ruland’s [*Lexicon of Alchemy*,
‘Coadunatio’](https://archive.org/stream/a-lexicon-of-alchemy-martin-rulandus/A%20Lexicon%20of%20Alchemy%20%28%20PDFDrive%20%29_djvu.txt#:~:text=Elaboration%2C%20by%20which%20things),
elaboration unites things that have been separated, and Ruland traces to it
the philosophers’ dogma that the art consists in solution and coagulation.

The Wheel borrows that joining to open the [coagula](/glossary/#coagula)
half of alchemy’s pass. Conjunction names the meeting of what Separation
parted, held in a new relation without collapsing either side back into the
old mixture.
'''

[[pass.station]]
name = "Fermentation"
track = "charging"
sign = "Coagula · {}"
line = "Introducing a living catalyst that works through the whole mass."
caption = "A leaven working through the whole mass."
text = '''
Martin Ruland’s [*Lexicon of Alchemy*, ‘Fermentatio’ and
‘Fermentum’](https://archive.org/stream/a-lexicon-of-alchemy-martin-rulandus/A%20Lexicon%20of%20Alchemy%20%28%20PDFDrive%20%29_djvu.txt#:~:text=The%20Exaltation%20of%20a%20Matter)
defines fermentation as the exaltation of a matter into its essential part
by a ferment that penetrates the entire mass, and calls the ferment a
leaven that makes the body spongy.

In the [coagula](/glossary/#coagula) sequence of the Hub, the Wheel borrows
that leavening as the pass’s catalytic charge. Fermentation names the entry
of a fresh impulse that reorganizes the joined substance from within.
'''

[[pass.station]]
name = "Distillation"
track = "third-force"
sign = "Coagula · {}"
line = "Raising the subtler essence in repeated cycles until what remains runs clear."
caption = "Repeated elevation that refines the essence."
text = '''
Martin Ruland’s [‘Destillatio’](https://archive.org/stream/a-lexicon-of-alchemy-martin-rulandus/A%20Lexicon%20of%20Alchemy%20%28%20PDFDrive%20%29_djvu.txt#:~:text=the%20essence%20is%20extracted)
describes the extraction of an essence in liquid form. His
[‘Distillatio’](https://archive.org/stream/a-lexicon-of-alchemy-martin-rulandus/A%20Lexicon%20of%20Alchemy%20%28%20PDFDrive%20%29_djvu.txt#:~:text=Distilling%2C%20Humid%20Elevation)
describes subtler parts rising, condensing, and passing in drops into
another vessel.

The Wheel reads that ascent and return as a cycle in the third station
of [coagula](/glossary/#coagula). Distillation names the repeated
refining that clarifies a rising charge while keeping its body.
'''

[[pass.station]]
name = "Coagulation"
track = "charging"
sign = "Coagula · {}"
line = "Fixing volatile insight into a durable, embodied form."
caption = "What was fluid settled into durable form."
text = '''
Martin Ruland’s [‘Coagulation’](https://archive.org/stream/a-lexicon-of-alchemy-martin-rulandus/A%20Lexicon%20of%20Alchemy%20%28%20PDFDrive%20%29_djvu.txt#:~:text=the%20condensation%20from%20a%20tenuous)
describes matter changing from a fluid consistency to a solid state.

Coagulation closes Pass 2 and its [coagula](/glossary/#coagula) sequence in
the Wheel. The station names the settling of what was dissolved, joined,
leavened, and refined into a structure that holds its shape.
'''
```

### Companion `Coagula` glossary entry (for `glossary-pass`)

To satisfy the `[coagula](/glossary/#coagula)` link and Pass 2's `operations = ["Solve",
"Coagula"]`, the build runs `craft/glossary/glossary-pass/SKILL.md` (with a fresh second
reader opening Ruland's live Archive.org stream and recording the reading in
`site/glossary-readings.md` before sealing):

```toml
[[term]]
name = "Coagula"
forms = ["coagula", "Coagula", "coagulatio", "coadunatio", "fermentatio", "distillatio", "destillatio"]
definition = """In these notes *coagula*, from the Latin phrase *solve et coagula*, 'dissolve and coagulate', is the site's name for the second half of Pass 2, Alchemy. In [Ruland’s *Lexicon of Alchemy*](https://archive.org/stream/a-lexicon-of-alchemy-martin-rulandus/A%20Lexicon%20of%20Alchemy%20%28%20PDFDrive%20%29_djvu.txt), *coadunatio* is 'Elaboration, by which things that are separated may be united'. The ferment in *fermentatio* 'penetrates the entire mass'. In *destillatio* 'the essence is extracted', and in *distillatio* the raised parts 'pass off in drops'. Coagulation is their 'reduction into a solid state'. Here the four stations are Conjunction, Fermentation, Distillation, and Coagulation."""
lineage = "alchemy"
# sealed = "<computed via site seal after fresh second-reader pass>"

[[term.source]]
cite = "Martin Ruland, *A Lexicon of Alchemy*, trans. A. E. Waite (1893)"
url = "https://archive.org/stream/a-lexicon-of-alchemy-martin-rulandus/A%20Lexicon%20of%20Alchemy%20%28%20PDFDrive%20%29_djvu.txt"
at = "s.vv. COADUNATIO, FERMENTATIO, FERMENTUM, DESTILLATIO, DISTILLATIO, and COAGULATION"
rung = 1
```

## Public prose, glossary, and published entry alignment

### 1. Site copy and domain prose

- **`site/wheel/0-hub.md`:** Rewrite the second and third paragraphs to describe nine
  single-tradition passes elaborating the Apex across three tracks—Clearing, Charging,
  and Third Force—in each tradition's native sequence (a three-strand braid rather than
  alternating exhalation and inhalation).
- **`site/wheel/0-hub.toml` (existing station accounts):** Update every station account
  whose prose names an old pass number or old binary strand so all 62 station accounts match the
  new nine-pass Map and three tracks (specifically: Prāṇa, Apāna, Samāna, Udāna, Vyāna,
  Calcination, Dissolution, Separation, Suññatā–Vīmaṃsā, Epochē–Andreia, Tawba–Yaqīn
  including Himma which now follows Fanāʼ rather than Tawba, Kāmacchanda–Paññā including
  Viriya-bala's reference to Pass 3 and Sati's Third Force placement, and Pass 7–9
  accounts).
- **`site/wheel/layers.toml`:** Update `text` and layer 3 (`Archetypal and executive`) to
  replace paired clearing/charging binary wording with three-track native-sequence
  passes.
- **`site/copy/philosophy.md`:**
  - In *Chora, Zoe, and the Braid* (`#chora-zoe-and-the-braid`), keep `/philosophy/chora-zoe-and-the-braid/`
    and the three-bold-paragraph opening shape (`source::opening()` checks `[true, true,
    true, false]`). Reframe **The Braid** (paragraph 3) as the weaving of three
    strands—Clearing (Chora), Charging (Zoe), and Third Force (the reconciling, relational
    force)—moving in each tradition's native sequence, noting that two strands twist
    while three braid. Update the `.genesis` figure in `render.rs` (`lead()`) to show
    three marks (open, closed, ringed-dot) along the third paragraph's braid rule.
  - Update internal entry links in *Chora, Zoe, and the Braid* and *Magic as technique*
    child essays from `/entries/<old-seq>-<face>/` to `/entries/<face>/`.
- **`site/copy/approaches.md`:**
  - Update the Calx, Isobar, and Marrow song links to face-slug addresses.
  - Update The First Turn's description from `"the songs of the first seven stations in
    Wheel order"` to `"the seven songs of the Wheel's initial opening sequence"` (honest
    alignment now that Calx, Lamina, and Interval sit in Pass 2).
- **`site/copy/door.md`:** Update card tokens and `/entries/isobar/#song` as above.

### 2. Glossary updates (`site/glossary.toml`)

- **New `own = true` terms:**
  - **`Third Force`** (`forms = ["Third Force", "third force"]`): `"The Braid's third track, beside Clearing and Charging. It names the relation through which a cleared vessel and an active charge meet and hold. The account is the site's own."`
  - **`The Thread`** (`forms = ["the Thread", "The Thread"]`): `"The chronological sequence of cast workings (#1, #2, …), fixed in casting order and independent of the Map's mutable station numbers."`
- **Updated `own = true` terms (no seal needed):**
  - **`The Braid`**: three-strand weaving of Clearing, Charging, and Third Force in native sequence.
  - **`Clearing`**, **`Charging`**: name them as tracks of the three-strand Braid. Use “clearing track” and
    “charging track” as forms in place of the old strand and tail forms.
  - **`The Hub`**: remove binary-alternation wording; note nine passes elaborating the Apex.
  - **`Pass`**: single-tradition elaboration in native sequence across Clearing, Charging, and Third Force.
  - **`Quarter`**: three-track passes in four layers.
  - **`Station`**: add that its `№ n` coordinate is derived from the Map's current order and its address is its slug.
  - **`Working`**: add that each cast working carries an immutable chronological number (`#k`) on the Thread, and may include a song.
  - **`Zero point`**: Banishing (rather than Salt & Void alone, since Banishing holds a chord).
  - **`Madhya`**, **`Spanda`**: update `"sixth pass"` to `"seventh pass"`.
- **New / updated sealed lineage terms (run `glossary-pass` with fresh second reader before merge):**
  - **`Coagula`** (new, `lineage = "alchemy"`, drafted above).
  - **`Solve`**: update closing site-voice sentence from `"Hub's clearing strand of Pass 1"` to `"clearing opening of Pass 2, Alchemy"`.
  - **`Vāyus`**: update closing site-voice sentence (`Pass 1, the vāyus`).
  - **`Iddhipāda`**, **`Vimokkhamukha`**: update `Pass 2` → `Pass 3`.
  - **`Taḥliya`**, **`Takhliya`**: update `Pass 4` to `Pass 5` and describe the relevant tracks.
  - **`Bala`**: update `Pass 2` → `Pass 3` and `Pass 5` → `Pass 6`.
  - **`Three veils of negative existence`**: update `Pass 7` → `Pass 8`.
  - **`Vessel`** (found on December 23, 2026): its opening site-voice sentence
    says that the Braid clears the vessel and then charges it, which the three
    tracks change.

### 3. Structural alignment pass over the published entries at cutover (under ADR 0036)

Authorized by ADR 0036 (derived from the operator's decision of 2026-12-16):

- Read the shown sections of every entry published by the cutover (`function.md`, `synthesis.md`,
  `formulation.md`, `reflections.md`, `field-notes.md`) ``.
- Read structural claims in `function.md`, `synthesis.md`, `formulation.md`,
  `reflections.md`, and `field-notes.md` against the new Map:
  - Remove hardcoded mutable `№ n` station numbers and pass numbers from `function.md` so
    the page chrome carries live Map coordinates and future Map revisions do not stale
    entry prose.
  - Correct superseded strand/track claims (especially Apāna's Nadir and Efflux moving
    from Charging to Clearing, Samāna's chord and Vyāna's Perfusion sitting in Third
    Force, Calcination/Dissolution/Separation moving to Pass 2 · Alchemy, and Diaphane
    moving to Pass 3 · The mind).
  - Change a first-person wear observation only to match the raw record or at the
    operator’s word. Apply the structural warrant to other text in Field notes.
  - Set `corrected = <merge date>` in `entry.toml` on every entry whose prose changes.
  - Have a second reader compare old and new text for every modified entry to verify
    voice compliance and the empirical guard.
- Update `craft/voice/voice.md`'s *Function and role* guidance so new entries state their
  station, track, and pass relationship without hardcoding mutable station numbers (`№ n`)
  or pass numbers, and update *What the check holds* to name `pass` fields in place of
  `set` fields.

## Cutover

The public implementation and the `sigil-workings` hand's part form one
cutover. The planner inventories every reader of numbered working folders,
`number`, `seq`, `[[set]]`, strands, and retired entry, station, and pass
addresses. The inventory includes writers, templates, and tests. For each
reader, give the replacement or record why the old form is retained.
Refresh the inventory and generate the redirects from the actual heads at
the cutover. Camber's normal publication proceeds. Any entry it adds
before cutover is legacy under the same rule as every earlier entry.

- **Public source and intake.** Move entries to `entries/<face>/`. Change
  `tools/take-entry.sh`, its test and fixtures, and `docs/new-entry.md` to
  accept a working folder named `<slug>` or `<slug>-<k>`. The stage's
  metadata supplies the cast working's Thread number and station slug.
  Update the glossary-pass example, entry routine, and the craft's entry
  and crafting links. Preserve historical prose and fixture data where it
  deliberately exercises compatibility.
- **Craft.** A working's number in each skill and renderer handoff is
  `#k`. Read `№ n` live from the Map. Update Map orientation and the
  Braid's vocabulary for three tracks throughout invocation,
  correspondences, and the renderer handoffs. Carry forward
  generation-by-choice's separation of Map readings from choices of song
  and face structure. Update the YouTube package reference and remaining
  path references against the craft after instructions-retired.
- **Circle sequence.** The highest Thread number past `forming` supplies
  the station last cast. Match its slug via the links in the published
  domain twins and follow their current Map order, wrapping to Banishing.
  The operator's discernment may depart, then sequence resumes from the
  station actually cast. After Vyāna in this Map comes Calcination.

  *Superseded on December 20, 2026, by the operator's decision, which
  `craft/skills/circle-opening/SKILL.md` records with its reason.* The circle
  first brings the five vāyus to three castings each, in the Wheel's order:
  the next casting is at the first vāyu that holds fewer than three. A
  casting counts once it is past `forming` and its station is known. With
  all five at three the rule names no station, and the operator names the
  casting. Their discernment may choose another at any time. The cutover
  carries this rule onto the new contract: a vāyu's castings are the folders
  whose `station` is its slug, and the vāyus are № 2 to № 6. The Thread then
  numbers a casting and has no part in naming the next one.
- **Private hand.** Prepare the folder rename, working schema, renderer
  briefs, keeper implementation and tests, and package reconciliation in
  `sigil-workings`. Its working metadata records the stable station slug
  and, once cast, the Thread number. An act making the first transition
  out of `forming` writes `thread = max + 1` if absent, whichever act
  makes that transition. The keeper reads `station` and `thread` and
  leads the phone label with `#<k> <Face>`, with the station's name.
  The private rename lands beside the public merge between circles, with
  no circle open on a renamed working. The public craft merges outside
  circle hours. Keep private details in the hand's private record.
- **Songs.** The feed ID remains the release ledger and channel matching
  key. Resolve the actual Markdown twin from the feed's Markdown alternate,
  keeping the old ID for package validation on legacy items. Check the
  ledger before release and prove every due legacy song reaches its twin.
  Prepare unpublished packages to use the closing line that matches the
  entry's feed ID, which is the face-slug URL for first publication after
  the cutover. Already released descriptions reach their entries through
  redirects. The release tool matches working packages by MP3 hash.
- **Starter kit and course.** The starter kit keys its tracks by face.
  The released First Turn guide stays at its kept bytes under ADR 0026,
  and redirects carry its links. The course author uses a legacy slug and
  station-number map for released lesson sources. The member service,
  released lessons, and practice keep working. Verify the course's
  workspace and database checks.
- **Tests and live checks.** Update the chord fixture, Rust site tests,
  browser tests, course and starter-kit tests, and statistics fixtures.
  Exercise a publication before the cutover and a first publication
  after it, both with songs. Compare all baseline entry URLs, station URLs,
  and domain fragments, and prove all legacy feed IDs and publication
  instants survive. Run `bin/check`, `python3 craft/bin/check`, and
  `sh tools/test/course-db.sh`. Publish from canonical main and repeat
  the address and feed checks against the live site.

## Coordination with in-flight changes

- **`working-placement`:** Its `placement.md` listing reads `site/wheel/*.toml` and
  `entries/*/entry.toml`. Whichever change merges second updates the listing command from
  `[[set]]` / `number` to `[[pass]]` / `thread` and re-proves it. Its deferred operation references are fulfilled by `pass.operations`.
  Read the craft and intake left by working-placement and instructions-retired.
- **`metadata-emergence`:**
  - Station claims stand at `[[pass.station.claim]]` (replacing `[[set.station.claim]]`).
  - Working claims stand in `entries/<face>/entry.toml`.
  - `site/concept-gaps.toml` paths use `/entries/<face>/` and `/wheel/stations/<slug>/`.
  - `DestinationId::Station(String)` and `DestinationKind::Working` (`thread`) align with
    both changes.
  - Build from the merged destination-claims implementation.
- **`metadata-population`:** Waits on `metadata-emergence` and `wheel-architecture`; begins
  Batch 1 directly against `[[pass]]` and slug paths.

On December 23, 2026, `working-placement` and `instructions-retired` are on
main, and `metadata-emergence` alone is awaited.

### Readers since the approval

Read on December 23, 2026, at `69ed7fd1`:

- **The source library.** `tools/site/src/library.rs` resolves a passage's
  `at_station` by its domain and station anchor, and a shelf's `pass` by a
  set's `group`, leaving out the group named "The apex". It takes the station's
  slug and the pass's `name`, and leaves out the pass whose `apex` is true.
  By the library's design
  (`docs/superpowers/specs/2026-12-22-source-library-design.md`
  at commit `08f6996b3f9d`), whichever of the two changes lands second edits
  the `pass` value of each shelf that exists and adds the refusal of two
  shelves on one pass.
- **The kept faces' manifests.** Each `faces/<face>/manifest.toml` holds the
  station's number of its day in `[person].number`. No tool reads it to find
  a station or an entry. These kept records stay byte for byte, and
  `docs/face-code.md` says that the number is the old Map's. A face kept after
  the cutover records `thread` in its place.
- **The link from each song to the next.** The song player leads to the next
  entry with a song, by the entry's address, and takes the face's address.
- **The deployed song reader.** `weforge-infra` now pins this repository
  itself, and its `pentaxis93-nix-config` input follows that pin. The pin in
  `weforge-infra` decides which song reader Babbie runs.

## Operator decisions

On December 16, 2026, the operator chose the structural principles, the
nine-pass order, and the provisional track readings as the basis for the
engineering. Wear revises the readings. The circle follows the Map's
sequence by default because sequence is the practice, and can depart
when discernment calls for it. The four sourced alchemical accounts ship
as the Wheel's current reading, under the same rule as the track readings.

On December 20, 2026, the operator superseded the sequence default with the
vāyus-first rule, given under [Cutover](#cutover). With all five vāyus at
three castings, Pass 1 is the first pass whose every station holds three,
which is the ground for testing a pass cast as one whole.

The operator placed this structure ahead of the Wheel page redesign so
its later parts build on the new Map. Guided Practice was deferred for
a later stage of the Wheel. Its existing service and released lessons
are kept working. The operator approved the empirical guard, the
three-strand Braid, the Thread index and dial changes, and the private
folder migration. ADRs 0034–0036 give their reasons and the resulting rules.

On December 16, 2026, at 20:33 UTC, the operator superseded the open
question about a Third Force song arc and retired the previous arc rule
for Clearing and Charging. Structure comes from the chosen style and the
evocation of the archetype, so the working's category sets neither song
nor face structure. Released songs stand as cast. Generation-by-choice
landed this rule at `8442954b`. The Map keeps its track readings.

On December 23, 2026, at 16:39 UTC, the operator decided that an
integration of a group of stations is a station of its own on the Map, and
that the first closes the opening pair. This replaces one point of the
decision of December 16, that the Apex stays a dyad, and the rest of that
decision stands. [The integration station](#the-integration-station) gives
it whole.

## The integration station

Entered on December 23, 2026. [ADR 0035](../../adr/0035-passes-follow-their-traditions-native-sequence-across-three-tracks.md)
records the decision in its amendment of that day.

### The decision

An integration of a group of stations is a station of its own on the Map.
The first closes the opening pair, Banishing and Strength. Each pass may
later have one, where it is found helpful.

Reason: such a station exists, or could exist, by structural exigence. It
gathers what is already there, and each group of stations is a complete
small working. It is the Wheel's own to add.

Not chosen: an integration as a working that spans several stations and has
no place on the Map. That would have kept the opening pair a pair and every
station's number where it is. The cost taken: the opening group becomes
three, and the number of every later station moves up by one.

### What stays open

The operator left four things open, to see what the first casting shows:

- what such a station is;
- whether it holds a chord of its own, and how large;
- its name;
- its track.

This design settles none of them, and neither the source, the check, nor a
page stands in for one. No session chooses a name or a track for the
station. Each is the operator's to give.

### What the design takes from it

- **The opening group.** `apex = true` marks the Hub's opening group. It
  opens with its pair, one `clearing` station and one `charging` station,
  and stations may follow the pair. `site check` holds the pair: the first
  two stations of the group are one of each, so a station with no track is
  refused among those two. It asks nothing of the tracks of the stations
  after them.
- **A station with no track.** A station may leave `track` out. Leaving it
  out says that the Wheel has not read the station's track, and nothing
  more. There is no fourth value and no word for the absence, since either
  would be a name the operator has not given. `Station.track` and
  `StationFacts.track` are `Option<Track>`. `site check` passes such a
  station and reports a notice that names its domain's file and the
  station, so that a track left out by mistake is still seen. A misspelled
  key or value is refused as before.
- **What a page shows of it.** Where a station has no track, a page states
  none. Its cell in the ledger has no track mark, no track class, and no
  `.track-of` label, and takes a row of its own across the ledger's
  columns. An entry's breadcrumb is `<Domain> / <Pass>`, its twin's place
  line is `- Place: <Domain> / <Pass>: № <n> <Station>`, a card's kicker
  ends at the station or the pass, and the domain's twin gives
  `№ <n> <Station>` alone.
- **The Apex's ledger.** The track of the station that follows the pair is
  open, so the ledger is designed for each case. While no station of the
  Apex is of the third force, the Apex has two columns: the pair stands
  side by side, and a later station takes a row below, in its track's
  column or, with no track, across both. Once a station of the Apex is of
  the third force, the Apex is a ledger of three columns like any pass,
  with a row to each station.
- **No pass must have one.** The check asks an integration station of no
  pass, and no key in the source marks a station as one. What it is, is
  open, so the source says only what is decided: it is a station, and it
  stands in its group. A later pass takes one with no change to the check,
  which holds no order in a pass but the Apex's pair. Where an integration
  stands in a later pass is not decided. The stations of a pass keep their
  tradition's native sequence, which the writer holds and the check does
  not.
- **A chord and an account.** The source already takes a station with no
  working and no account: `faces`, `line`, `caption`, and `text` are each
  optional. Nothing changes for them.
- **The craft.** A skill that reads a station's track from the published
  Map reads none where the Map gives none, and states none for the working.

### When the first one is written

A station is on the Map once `site/wheel/` holds it. That takes its name,
since its slug is its address, and nothing in the source stands for a
station that has no name. So the Map that the cutover builds is the table
under *The Hub's nine passes*, with 62 stations (67 since December 25,
2026), and the station joins it
in a change of its own once it is named. The numbers this document gives,
`№ 0–61` and 62 ticks among them, are the cutover's Map.

The change that writes the first integration station sets it after
Strength, where it is № 2. Each number from Prāṇa on moves up by one, the
vāyus becoming № 3 to № 7. No slug, address, folder, or Thread number
changes. That change also brings level what tells the opening group as two
stations, or every station as standing on a track: the Hub's telling
(`site/wheel/0-hub.md`), the glossary's Apex, the Philosophy page's opening
of the Hub, the library's account of the Apex shelf, and any craft text
that gives the vāyus their numbers.

Two facts for whoever writes it, which decide nothing:

- **Its sign.** A station that gives no `sign` takes its pass's, and the
  Apex's is `Spare · {}`, so its cards would name Spare as its lineage.
  `sign = "{}"` leaves its name alone. What its card names is part of what
  the station is, which is open.
- **Its page.** A station has a page of its own, at
  `/wheel/stations/<slug>/`, only where it has an account (`text`). Without
  one its place is its cell on the Hub's page, under its slug as the
  anchor, and the Hub's twin names it, with no link, under the same anchor.

### A casting at a station not yet named

A working's private folder takes its station's slug when the folder is
formed, before the working is cast
([Cutover](#cutover), *Private hand*). The operator names an integration
station only after its casting has shown what the station is. On December
23, 2026, the liaison settled how such a casting is held, for the first
integration casting and any later one whose station has no name yet:

- The operator is not asked for the station's name before the casting has
  shown them what the station is.
- The casting opens and runs in the private workshop under a neutral handle
  that nobody can take for a name, with the station recorded as not yet
  named.
- The folder and its record take the station's slug once the operator has
  named it, which is before the station is written into the Map.

Reason: the operator decided that the name waits for what the casting
shows, so asking at the opening would ask again what they have answered. A
slug is permanent to keep public addresses stable, and a private folder has
no public address before its station is on the Map, so one rename there
costs no address.

The working takes its Thread number when it is cast, as any working does,
and keeps it through the rename. Until its station is named, the casting
counts toward no station, and nothing the site publishes reads its handle:
its entry is taken in once its station is on the Map. The handle's form and
the way its record says that the station is not yet named are the private
part's to set.

## Answered from silence

The design settles these implementation choices, subject to revision as the Wheel evolves.

| Choice | Reason |
| --- | --- |
| Derive station `seq` (`0..61`) from document order instead of storing `seq` in TOML. | Hand-typed `seq` existed only to interleave split `[[set]]` tables. In single ordered `[[pass.station]]` lists, a stored number can only agree with array order or drift out of sync. |
| Unify station `anchor` and URL slug into one globally unique `slug` field (defaulting to `source::anchor(name)`). | Eliminates two parallel identifiers per station and guarantees `/wheel/stations/<slug>/` and `/wheel/<domain>/#<slug>` always agree. |
| Read Coagulation as `charging`, Tzimtzum as `clearing`, and Shen as `third-force`. | Durable fixation gives Coagulation its charge, withdrawal gives Tzimtzum its clearing, and luminous relation gives Shen its Third Force. Wear can revise these readings. |
| Replace `Set.operation: Option<String>` with `Pass.operations: Vec<String>` and drop `heading_agrees()`. | Single-tradition passes often pair two glossary operations (e.g., `Solve` and `Coagula`, `Vimokkhamukha` and `Iddhipāda`, `Takhliya` and `Taḥliya`) and no longer use `"Clearing, by …"` headings. |
| Preserve legacy Atom IDs and publication instants through the cutover snapshot. | Feed readers retain the same item, and song-release retains the same ledger key. First publications after the cutover use the face address and Thread offset. |
| Emit static redirect pages (HTML `<meta http-equiv="refresh">` + canonical + `noindex` + Markdown twin + tiny fragment-preserving `/assets/redirect.js`) from `site/redirects.toml`, with `uncounted: true`. | Matches `render.rs`'s existing `PHILOSOPHY_ALIASES` mechanism on static WeForge Pages, preserves `#song`/`#lyrics` anchors, and keeps redirect stubs out of search, the sitemap, `llms.txt`, and separate Statistics rows. |
| Place one station per vertical row in the three-column desktop ledger, keeping all three column headers visible even when a pass leaves a column empty. | Packing two stations onto one row would obscure native sequence whenever tracks move right-to-left (e.g., Conjunction in column 3 followed by Fermentation in column 2). Fixed three-column geometry lets every pass's silhouette compare cleanly down the Hub page. |
| Use a concentric ringed-dot mark for Third Force (beside Clearing's open circle and Charging's closed circle). | Visually expresses the reconciliation of Chora's rim and Zoe's point in the same circular grammar, staying distinct from the Quarter's diamond seed mark. |
| Display derived `№ <n>` on unpopulated station cells as well as populated ones. | Under the Map/Thread split, `№ n` is a station coordinate, not a working badge; showing it on unpopulated stations makes Pass 2's coagula stations and Passes 3–9 immediately legible. |
| Keep entry `prev`/`next` navigation and `wheel/manifest` in Map order (station `seq`, then casting order; unstationed faces last in `wheel/manifest` and off `prev`/`next`). | Preserves ADR 0008 and ADR 0013 chord adjacency on the prayer wheel while `/wheel/thread/` serves chronological browsing. |
| Use `№ <n> <Station> · #<k> <Face>` in Map-ordered listings and `#<k> <Face> · № <n> <Station>` on `/wheel/thread/`. | Preserves ADR 0008's rule that `№ <n>` attaches to the station while attaching `#<k>` unambiguously to the working and leading with each listing's primary axis. |
| Assign `thread` when the stage first leaves `forming`, and report gaps in the public Thread as notices. | Forming folders reserve no number. A working whose publication is delayed leaves later castings free to publish. |
| Add `The Thread` to `site/glossary.toml` (`own = true`) alongside `Third Force`, and add `track` to `STRANDS_OWN` in `check.rs`. | Keeps the glossary complete for the new primary concept and preserves ADR 0017's single-source-of-truth guard under the new field name. |
| Cite Martin Ruland's *Lexicon of Alchemy* (trans. Waite, 1893) for all four coagula accounts (`Coadunatio`, `Fermentatio`/`Fermentum`, `Destillatio`/`Distillatio`, `Coagulation`) and for the new `Coagula` glossary entry. | Uses the exact rung-1, open-access primary source already sealed in `site/glossary.toml` and cited by Pass 2's *solve* stations, avoiding Jungian psychologizing and pop-alchemy sources refused by `sources.md`. |
| Split the decision record into three ADRs (0034 Map/Thread/URLs, 0035 Three tracks/Native sequence/Braid, 0036 Living records/Empirical guard). | Each ADR records one cohesive architectural axis and amends a distinct set of prior records without entangling unrelated lifecycles. |
| Keep the dial hand on the latest stationed working when the latest published working overall is unstationed, while naming the unstationed working in the dial key. | Honors ADR 0013's rule that the dial draws no position for an unstationed face while keeping the key truthful. |
| Accept own glossary terms as pass operations, including Madhya and Spanda in Pass 7. | The Wheel names these operations in its own account, so a valid reference need not carry lineage metadata. |
| Refer Zero point to Banishing. | The station holds a chord. Salt & Void is one of its workings. |
| Show the pass tradition below the pass heading. | The ledger makes the lineage of each native sequence visible. |

## Library

The library was consulted on how a single source cutover can preserve the
identities used by independent readers. The design keeps existing public
addresses resolvable and keeps the feed ID as the ledger's identity while
moving the twin link (library record, 1).

Private record: `pentaxis93-library: citations/escapewheel.org/2026-12-16-wheel-architecture-design.md`.
It lists no catalogue corrections.
