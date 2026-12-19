# 35. Passes follow their tradition's native sequence across three tracks

Date: 2026-12-16

## Status

Accepted.

As of 19 December 2026, this decision is not yet carried out in the tree.
`site/wheel/0-hub.toml` still holds the earlier Hub of 58 stations braided
in two strands.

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
2. **Three tracks with emergent topology.** Every station in a pass declares
   `track = "clearing" | "charging" | "third-force"`. Stations appear in one
   ordered `[[pass.station]]` list per `[[pass]]` in their tradition's
   native sequence. No alternation is required, and no pass need populate
   all three tracks. A station's track is the Wheel's provisional
   operational reading, revised through wear rather than asserted as
   doctrine of the source tradition.
3. **Nine single-tradition passes on the Hub (№ 0–61).** Pass 1 holds the
   five *vāyus* whole (№ 2–6); Pass 2 holds full alchemy (*solve et
   coagula*, № 7–13, adding Conjunction, Fermentation, Distillation, and
   Coagulation from cited alchemical sources); Passes 3–9 unscramble Mind
   (Buddhism), Agency (Stoicism), Heart-Will (Sufism), Unshakable Power
   (Buddhism), Pulse (Kashmir Śaivism, keeping native alternation),
   Emergence (Kabbalah), and Bridge (Daoism). The four Quarters inherit
   these rules when reached.
4. **The Braid reframed and `Third Force` coined.** The Braid is the
   weaving of Clearing (Chora), Charging (Zoe), and Third Force.
   `Third Force` enters `site/glossary.toml` with `own = true`, beside
   `Clearing` and `Charging`.
5. **Declared once.** A working's track is derived solely from its station
   in `site/wheel/`. `site check` refuses tags under `direction`, `strand`,
   and `track`.
6. **Three-column ledger.** Passes render on desktop (`>= 721px`) as a
   three-column ledger (Clearing · Charging · Third Force) with one station
   per row in Map order so each tradition's trajectory reads visually,
   collapsing below `721px` to one sequential column with inline track marks
   and labels. The Apex renders as a two-column dyad.

## Consequences

- `site/wheel/*.toml` replaces split `[[set]]` tables with `[[pass]]` and
  `[[pass.station]]`. A pass may declare `operations = [...]` referencing
  canonical glossary terms, replacing `Set.operation`.
- *Chora, Zoe, and the Braid* (`site/copy/philosophy.md`), `0-hub.md`,
  `layers.toml`, and `site/glossary.toml` are brought into alignment with
  the three-strand Braid.
- Pass 2 adds the four *coagula* station accounts and the sealed `Coagula`
  glossary term, all sourced to Martin Ruland's *Lexicon of Alchemy* under
  the glossary's guard.
- Revising a station's track after wear is a one-line edit in
  `site/wheel/*.toml` with zero URL, directory, or tag churn.
