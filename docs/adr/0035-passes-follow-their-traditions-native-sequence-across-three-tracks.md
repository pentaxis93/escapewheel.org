# 35. Passes follow their tradition's native sequence across three tracks

Date: 2026-12-16

## Status

Accepted, amended 2026-12-23, 2026-12-25, and 2026-12-26.

Supersedes [ADR 0017](0017-whether-a-working-clears-or-charges-is-said-once-by-the-strand-it-stands-in.md)
as to two-strand braided sets, keeping its rule that a working's force is
declared once on its station in `site/wheel/` and never tagged.
Amends [ADR 0029](0029-every-destination-carries-multi-resolution-metadata-in-toml.md)
as to a pass's `operations` replacing a braided set's `operation`.

## Context

The Hub's original architecture required every pass to split into two headed
sets (Clearing and Charging) interleaved in turns. That binary scaffold
created two structural distortions: Pass 1 combined Western alchemy's
*solve* triad with Yoga's five *vāyus*—omitting alchemy's *coagula*
operations and forcing *Apāna* (downward elimination) onto the Charging
strand—and staged lineages in later passes (such as Kabbalah's Three Veils
before *Tzimtzum* and *Shefa*) were scrambled to satisfy forced alternation.

On 2026-12-16 the operator decided the Hub's nine-pass structure (№ 0–61),
adopted three tracks (Clearing, Charging, Third Force) with provisional
readings refined in wear, reframed the Braid as three strands, and placed
`Third Force` in the glossary as a coinage of the site's own (`own = true`).

## Reason

On 2026-12-16 the operator settled the pass traditions and station order
as the structure the engineering builds on. Track readings remain
provisional because the Map can change and the content matures in wear.
The same reason warrants the change's four sourced alchemy accounts under
the glossary guard, so the redesign can proceed with the Wheel's current
reading. The Braid follows the three tracks replacing forced alternation.

## Decision

1. **The Apex stays a dyad.** Banishing (`clearing`) and Strength
   (`charging`) remain the Hub's unelaborated two-station Apex (`apex = true`).
   Superseded by the operator's decision of 2026-12-23, as the first
   amendment below says. The tracks it names left the stations by the
   decision of 2026-12-25, as the amendment of 2026-12-26 says.
2. **Three tracks with emergent topology.** Every station in a pass declares
   `track = "clearing" | "charging" | "third-force"`. Stations appear in one
   ordered `[[pass.station]]` list per `[[pass]]` in their tradition's
   native sequence. No alternation is required, and no pass need populate
   all three tracks. A station's track is the Wheel's provisional
   operational reading, revised through wear rather than asserted as
   doctrine of the source tradition.
   Amended by the operator's decision of 2026-12-23, as the amendment
   below says: a station may leave its track out. Superseded as to tracks
   by the decision of 2026-12-25, as the amendment of 2026-12-26 says.
3. **Nine single-tradition passes on the Hub (№ 0–61).** Pass 1 holds the
   five *vāyus* whole (№ 2–6); Pass 2 holds full alchemy (*solve et
   coagula*, № 7–13, adding Conjunction, Fermentation, Distillation, and
   Coagulation from cited alchemical sources); Passes 3–9 unscramble Mind
   (Buddhism), Agency (Stoicism), Heart-Will (Sufism), Unshakable Power
   (Buddhism), Pulse (Kashmir Śaivism, keeping native alternation),
   Emergence (Kabbalah), and Bridge (Daoism). The four Quarters inherit
   these rules when reached.
   Superseded as to Pass 2's stations by the operator's decisions of
   2026-12-25, as the second amendment below says.
4. **The Braid reframed and `Third Force` coined.** The Braid is the
   weaving of Clearing (Chora), Charging (Zoe), and Third Force.
   `Third Force` enters `site/glossary.toml` with `own = true`, beside
   `Clearing` and `Charging`.
5. **Declared once.** A working's track is derived solely from its station
   in `site/wheel/`. `site check` refuses tags under `direction`, `strand`,
   and `track`.
   Amended by the operator's decision of 2026-12-25, as the amendment of
   2026-12-26 says: no station or working has a track.
6. **Three-column ledger.** Passes render on desktop (`>= 721px`) as a
   three-column ledger (Clearing · Charging · Third Force) with one station
   per row in Map order so each tradition's trajectory reads visually,
   collapsing below `721px` to one sequential column with inline track marks
   and labels. The Apex renders as a two-column dyad.
   Amended by the operator's decision of 2026-12-23, as the amendment
   below says, and superseded by the decision of 2026-12-25, as the
   amendment of 2026-12-26 says.

## Consequences

- `site/wheel/*.toml` replaces split `[[set]]` tables with `[[pass]]` and
  `[[pass.station]]`. A pass may declare `operations = [...]` referencing
  canonical glossary terms, replacing `Set.operation`.
- *Chora, Zoe, and the Braid* (`site/copy/philosophy.md`), `0-hub.md`,
  `layers.toml`, and `site/glossary.toml` are brought into alignment with
  the three-strand Braid.
- Pass 2 adds the four *coagula* station accounts and the sealed `Coagula`
  glossary term, all sourced to Martin Ruland's *Lexicon of Alchemy* under
  the glossary's guard. The four accounts were withdrawn unpublished by the
  decisions of 2026-12-25, and `Coagula` rests on George Ripley.
- Revising a station's track after wear is a one-line edit in
  `site/wheel/*.toml` with zero URL, directory, or tag churn.

## Amendment of 2026-12-23

Amended 2026-12-23, to record the operator's decision of that day (16:39Z),
which supersedes point 1. An integration of a group of stations is a
station of its own on the Map. The first closes the opening pair, Banishing
and Strength. Each pass may later have one, where it is found helpful.

Reason: such a station exists, or could exist, by structural exigence. It
gathers what is already there, and each group of stations is a complete
small working. It is the Wheel's own to add.

Not chosen: an integration as a working that spans several stations and has
no place on the Map, which would have kept the opening pair a pair and every
station's number where it is. The cost taken: the opening group becomes
three, and the number of every later station moves up by one.

The operator left four things open, to see what the first casting shows:
what such a station is, whether it holds a chord of its own and how large,
its name, and its track. No record, source, check, or page settles one of
them or stands in for it.

The points above are read with the decision as follows. The rest of the
decision of 2026-12-16 stands.

- **Point 1.** `apex = true` marks the Hub's opening group. It opens with
  its pair, Banishing (`clearing`) and Strength (`charging`), and stations
  may follow the pair. `site check` holds the pair, which is the group's
  first two stations, and asks an integration of no pass. No key marks a
  station as one.
- **Point 2.** A station whose track the Wheel has not read leaves `track`
  out. Leaving it out says that and nothing more, and a page states no
  track for that station. `site check` passes it and reports a notice that
  names it.
- **Point 3.** A station is on the Map once `site/wheel/` holds it, which
  takes its name, since its slug is its address. Until the first such
  station is named and written, the Hub is № 0–61. It then stands after
  Strength as № 2, and each number from Prāṇa on moves up by one. No
  address changes.
- **Point 6.** While no station of the Apex is of the third force, the
  Apex keeps two columns, its pair side by side and each later station in
  a row below. Once one is, the Apex is a ledger of three columns like any
  pass, with a row to each station. A station with no track takes a row of
  its own across the columns that stand, with no mark and no track's name.

## Amendment of 2026-12-25

Amended 2026-12-25, to record two decisions of the operator's of that day.
They supersede point 3 as to the stations of Pass 2, and nothing else of it.

**Alchemy's pass follows George Ripley's twelve gates,** from his *Compound
of Alchymy* (1591), in his order: Calcination, Dissolution, Separation,
Conjunction, Putrefaction, Congelation, Cibation, Sublimation, Fermentation,
Exaltation, Multiplication, Projection. Distillation and Coagulation leave
the pass, and Fermentation moves from fifth to ninth.

Reason: the seven names used until then are a modern list, found in no old
text that was checked. Ripley's is a real old sequence, and it keeps the
three published stations and Conjunction where they were.

**Solve and coagula do not divide the pass.** They are two poles that work
through all of it.

Reason: Ripley calls loosing and knitting the art's two poles, at the end of
his fourth gate, and this stays true whatever length the pass has.

The operator left open how many of the twelve the pass keeps. What follows
from the two decisions:

- No sentence about a working's place gives solve or coagula a first
  station, a last, or a count. A station is a work of solve, and one
  station follows another.
- No station's `sign` names a pole. Each takes its pass's, `Alchemy · {}`.
- The pass keeps `operations = ["Solve", "Coagula"]`, which name what the
  whole pass does.
- A station that the operator may still drop gets no account and no casting
  until its place is sure. It has then never had an address, and dropping
  it costs none. The nine stations from Conjunction on have no account, and
  nothing in the source counts on twelve.
- Conjunction keeps its track, and so does Fermentation. The Wheel has read
  no track for the seven gates new to the Map, so each leaves `track` out.
- The Hub's last station is № 66 while the pass holds all twelve. No
  address of a published page changes.

## Amendment of 2026-12-26

Amended 2026-12-26, to record the operator's decision of 2026-12-25 (23:08Z).
It takes the tracks off the stations.

**No station is labeled Clearing, Charging, or Third Force,** in data or in
text, and the lines that leaned on those labels leave the Hub, the Quarters'
layers, and two glossary entries.

Reason: the operator doubts that the assignment holds.

**The Braid stays,** with its glossary terms and the philosophy page. The
decision reaches the stations' labels and the lines that lean on them.

The points and amendments above are read with the decision as follows, and
what they say of tracks is kept as history.

- **Points 2 and 5.** No station states a track, and no working has one
  derived for it. `site/wheel/` has no `track` key, and `site check` refuses
  one. It still refuses a tag under `direction`, `strand`, or `track`.
- **Point 1,** as the first amendment reads it. The apex opens with its pair,
  Banishing and then Strength, by the order of the file. `site check` held
  the pair by its tracks, and holds nothing of it now.
- **Point 6.** A pass, the apex among them, is one list of its stations in
  the Map's order, on a wide screen as on a phone, with no column, mark, or
  name of a track.
- **The second amendment.** Conjunction and Fermentation keep no track.
