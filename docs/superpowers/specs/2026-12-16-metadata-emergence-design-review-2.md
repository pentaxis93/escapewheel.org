Reviewer: Claude Opus 5.5 (claude-opus-5-5)

# Second outside review: metadata-emergence, the revision at 586575c1

This is the second outside review of the
[metadata-emergence design](2026-12-16-metadata-emergence-design.md), kept
beside it as its reviewer wrote it on 2026-12-16, after the
[first](2026-12-16-metadata-emergence-design-review.md). It reviews the
design's first revision, so the passages it quotes are that text's, and
the record it calls ADR 0032 is now ADR 0033. The design's section "Outside
review" gives each finding's disposition.

I read the following whole: the spec, ADR 0032, the first review, the charge, and the commit's README and ADR 0029 diff. I tested them against the worktree at 586575c1 (base 931a2982) and against `main`, which is now at d4899dce. I also read the operator's original `gemini-spec.md` to check that the ten decisions were carried over faithfully, and they were. Read-only throughout; this file is the only thing I wrote.

## The one change

**Make the landing complete for whatever working-placement publishes before it lands, and take that work off the build's hands.** Specifically:

1. The landing patch mechanically strips `summary`, `concepts` and `images` from any `entry.toml` that holds them.
2. It gives every existing gap `kind = "concept"`.
3. The removed values go to the entry routine, or to metadata-population's first batch, which writes those entries' claims under the normal guard.

Why this one: it is the only place where the spec writes data. As written it fails in two ways.

- **It cannot land.** Working-placement's routine writes candidates into `site/concept-gaps.toml` in today's `{path, candidate}` shape, and this spec makes `kind` required "since the file does not exist". Under the Mayor's ordering the file may well exist with entries that have no `kind`.
- **It leaves too much to the planner.** It hands a build implementer the job of authoring public, attributed claims for published entries. It does not say who writes them, which second reader reads them, or that no lens can exist at landing. It also contradicts three other passages of the spec and ADR 0032 (finding 1).

The placement build is already in progress: dangling commit `ae0002d4` (14:12Z) writes `summary`, `concepts`, `images` and `candidates` strings. So the in-between case is real.

## Findings

### 1. The in-between case is incomplete, and it contradicts the rest of the spec

- **Where.** "The patch that lands this change rewrites each such entry's three fields as claims, by the routine's fallback, keeping their sense … Its `takes` claims are read as any are." Also: "The file does not exist yet, so `kind` is required and nothing is migrated."
- **What is wrong.**
  - (a) **Gaps.** The placement design ("The glossary pass (step 7)") has the routine record an unresolved candidate in `site/concept-gaps.toml` "by the destination metadata format", which is today's `Gap { path, candidate }` with `deny_unknown_fields`. Any working published in the interval that had a candidate leaves a gap without a `kind`. The landing patch then fails its own check. The spec covers `entry.toml` and not this file.
  - (b) **Who writes the claims, and under what guard.** "By the routine's fallback" names a method, not a writer. The patch is a build patch, so the plan's reader will have the implementer compose attributed `takes` and `extends` sentences for published entries. That is exactly the authoring the charge kept out of this change ("No authored metadata is populated by this change"). "Read as any are" means the glossary pass's second reader, but the spec does not say whether that reader runs inside the build.
  - (c) **No lenses are possible.** No lens can exist at landing: the file is empty or absent, and every lens needs a sealed carrier. So these claims are lensless. The planner should be told this so nobody seeds a lens to "keep the sense".
  - (d) **Finding the entries.** The set of entries is only known at build time. The spec should say so, for example "every `entry.toml` holding any of the three keys when the build runs".
  - (e) **Contradictions.** Intent says "No destination's metadata is written by this change". The Non-goals say "Writing any destination's claims". "The site's files: none of data." ADR 0032's Consequences say "every destination's claims are written by metadata-population, after this change". None of these admits the exception, which appears only in "The hand's" table and in the placement section.
- **Why it matters.** The landing either breaks the check or puts unguarded claims on the home page through a code patch. That is the hazard finding 1 of the first review closed for every other path.
- **Change.** Prefer the simpler shape. The landing patch strips the three keys from those entries and adds `kind = "concept"` to every existing gap. Both are mechanical edits, not authoring. Each such working's card falls back to its compact phrase, as every other destination's does. The removed values are listed in the patch description and the closing mail. The entry routine writes the claims in a follow-up enrichment patch, or metadata-population does in its first batch, with the glossary pass's reader, and no `corrected` is set.

  If the liaison wants no card to regress, keep the rewrite but say all of the following:
  - the writer is a session running the entry routine, not the build's implementer;
  - its `takes` claims get the pass's second reader before merge;
  - they carry no lens;
  - the set is found at build time.

  Either way, delete "nothing is migrated". Reconcile Intent, Non-goals, "What this change touches" and ADR 0032's Consequences with whichever exception remains.
- **Sure.** High on the gap file and the contradictions. Medium on which remedy to choose.

### 2. ADR 0032 is already taken on `main`

- **Where.** "Its decision record is [ADR 0032](../../adr/0032-a-destination-s-metadata-is-claims-indexed-by-the-wheel-s-own-lenses.md)". The README row and ADR 0029's "Amended 2026-12-16 by ADR 0032".
- **What is wrong.** `main` at d4899dce (13:22Z, an hour before this commit) added `docs/adr/0032-cognitive-instructions-are-removed-from-published-pages.md` with its README row. The branch is cut from 931a2982 and does not see it. `tools/test/test-adr-index.sh` passes on the branch, but the merge will collide on the index and leave two records numbered 32.
- **Why it matters.** Every link to the record is wrong after a rebase.
- **Change.** Renumber to 0033 in the file name, the heading, the spec's links (Status and "Outside review" row 15), ADR 0029's amendment paragraph and the README row. Rebase on `main` before approval.
- **Sure.** High.

### 3. "The tree today" holds one false fact and is stated at a stale base

- **Where.** "`tests/render.rs` depends on none of the three". Also: "its review read the live tree at `931a2982` … as the review found them and this revision confirmed them."
- **What is wrong.**
  - `tools/site/tests/render.rs` depends on all three fields:
    - line 2296 reads `entry.facts.summary`;
    - lines 2478–2534 write `summary`, `images` and `concepts` into fixtures and assert the card's body and touchstones from them;
    - lines 2614–2641 write `summary` into the Hub, a station, a Quarter, a further station and an essay;
    - lines 2130 and 2301 assert `home-card-summary`.

    The revision copied the first review's error and says it confirmed it.
  - The plan's base is `main` at d4899dce, not 931a2982. That commit does not touch the fields; I checked the diff of `render.rs`, `source.rs` and `check.rs`. But the line numbers and `docs/new-entry.md` have moved.
  - Smaller omissions the planner needs:
    - `site seal <name>` in `main.rs` calls `glossary::seal(term)`, which must now read `site/lenses.toml`;
    - `docs/site.md` also describes the card's summary and touchstones at lines 45–55 and enrichment at line 1232, outside "Destination metadata".
- **Why it matters.** A planner told that render tests are untouched will under-scope the work and be surprised by about ten failing assertions.
- **Change.** Correct the Tests row. Restate the base as d4899dce. Add `site seal` to the commands row and the two `docs/site.md` places to the documents row.
- **Sure.** High.

Every other row checks out true against the code:

- the three fields' four declarations and their projection;
- `check::texts()`;
- the card's `page.summary` fallback, `home_touchstones()` and the domain's theme filter;
- the descriptions and `llms.txt`;
- the compact phrases, including the themes and the Hub's line without a stop;
- the seal's fields and its `None` without a lineage;
- the own-term rule;
- the glossary's 154 / 107 / 47 terms and the two forms;
- `Gap` and the absent file;
- the lineage notice's guard;
- `value_plain` and `VALUE_LENGTH`;
- the ADR index test;
- working-placement not on `main`.

### 4. The rule that a claim "reads alone" leaves out the very thing the lead sits beside, and the specimen breaks the rule

- **Where.** "It repeats nothing the card already shows: the title, the number, the strand, the element and hour, the seeds, the faces, or the song's title." The specimen's extends claims: "The working carries that division down to a single morsel." and "The working sets a teaching's figure of food as a lover beside that act…"
- **What is wrong.**
  - The lead claim is printed directly after the compact phrase. The domain's theme and the touchstones are on the same card. None of these is in the list. The failure the change exists to cure, a summary restating the card, is most likely to come back as a lead that restates the `line`. Population step 2 says "repeat nothing the card shows", but the drafting rule is the enumerated list, and a drafter reads the list.
  - The two specimen sentences depend on "that division" and "that act". They cannot read alone. Decision 7 sets any matched claim alone in the lead's place, and `site lenses` prints each claim on its own line, so these sentences will appear without their antecedents. The specimen is the form drafters copy.
- **Change.** Add "the compact phrase, a domain's theme, and the touchstones" to the list. Add: "A claim holds no word that points to another claim ('that', 'this act')." Rewrite the two specimen sentences so each stands alone.
- **Sure.** High on the facts. Medium on how much it matters, since population's reading would catch some of it.

### 5. The seal's byte order is ambiguous

- **Where.** "each of its lenses in the order of their `id`s, as the lens's `id` and then its `line`".
- **What is wrong.** This can be read as sorted by `id` or as the order the claim lists them. The two give different seals, and only one of them is stable when a drafter reorders `lenses`. The spec also does not say what `seal()` and `site seal` do when a claim names a lens the file lacks.
- **Why it matters.** A hash layout is the one thing a capable reader cannot later fix without re-sealing every term with claims.
- **Change.** "Sorted by `id` in byte order" (my preference: reordering is no change of meaning), or "in the claim's listed order". Choose one and pin it with a fixed vector beside Tonos. Add: "`site seal` fails, naming the lens, for a claim whose lens the file lacks."
- **Sure.** High.

### 6. The lens-seal coupling: sound, but the cost and the reading's scope go unsaid (hand's judgment ii)

- **Where.** "every lens is carried by at least one `[[term.claim]]` of a sealed term, and the lens's `id` and `line` are part of that term's seal … A later change to its `line` breaks the seal of every term that carries it".
- **What is right.** It holds the decision of 14:16Z correctly. "A sealed source states it" and "a second reader checks the line" become something `site check` enforces, with no second seal.

  A lens can be added. It arrives in one patch with its grounding term claim: write both, read, run `site seal`, write the seal and the reading. The check is red in the middle of that work, as it already is for a new term. A lens a pass cannot get read by the sealing stays out, and the work goes on with a gap. That matches the pass's "a term still unread stays out".
- **What is wrong or unsaid.**
  - (a) **Every addition to a sealed term reopens the whole term.** The pass replaces a term's reading whole and runs steps 4–9, reopening every source for the definition. Seeding the first lenses on existing terms therefore re-reads each of those terms in full. A one-word fix to a lens's `line` re-reads every carrier in full, all in one patch, because the check refuses any carrier left unread. That is proportionate for a small vocabulary, but the plan's reader must amend the pass knowing it. The spec should say whether such a re-reading may confine its fresh verdicts to the claims and lenses and carry the definition's verdicts forward, or must redo the whole term.
  - (b) **Own-term claims.** A term claim on an own term may carry `lenses` (nothing forbids it). It takes no seal, so a later change to the lens's `line` reaches it unread, and it does not count as a carrier. On the report it would stand among "term claims" as if sourced.
  - (c) **Lens-only terms.** The rule needs a glossary term as ground. Any motif or locus that no existing term's source states therefore needs a new term, and a new term's forms link in prose. The Non-goals say a lens links nothing. The splits are acknowledged as the one mover of links; new terms added only to ground a lens are not.
- **Change.**
  - State what a re-reading prompted only by claims or a lens `line` covers.
  - Refuse `lenses` on an own term's claim.
  - Say in "Splitting a glossary family", or beside it, that a term added only to ground a lens is a glossary pass like any other: its forms link, and the patch names the pages from `diff`.
- **Sure.** Medium.

### 7. An unread or later-edited `takes` claim can publish, and nothing catches it

- **Where.** In "The hand's" table: "The reading of a `takes` claim is reported with its pass and kept in no file." In "Where the step runs", the glossary pass says: "An entry goes up at the sealing with every term that is read by then."
- **What is wrong.** Terms have a tripwire, the seal. A `takes` claim has none. The pass does not gate the sealing, so the spec never says what happens to a `takes` claim that is still unread at the sealing, or to one edited later, for example in a population batch or a correction. The check cannot tell a read claim from an unread one.
- **Why it matters.** The guard on the layer that reaches the home page, which was the first review's first finding, is purely procedural at its two weakest moments.
- **Change.** Two sentences:
  - "A `takes` claim not read by the sealing stays out of `entry.toml` and follows as a quick revision, as an unread term does."
  - "A change to a published `takes` claim's `text` or `terms` runs the pass's reading of it."

  No new file or seal is needed.
- **Sure.** Medium.

### 8. A candidate does not say which claim it is for

- **Where.** "zero or more `[[candidate]]` records, each with a `kind` of the gap queue's three and a `name`". Also: "A candidate the pass resolves is written by its name."
- **What is wrong.** A resolved `concept` maps onto a claim's `terms` only if the routine knows which claim wanted it. A resolved `lens` must go onto a `takes` claim whose term now carries it. A resolved `split` should replace the family term on some claim. "Written by its name" says what to write, not where, and the old contract's guard ("the routine adds no concept by its own judgment") no longer decides it.
- **Change.** Either the candidate names its claim (for example by the claim's position or its text), or say: "a resolved candidate is attached only where exactly one claim can take it; otherwise it waits for population's Attach step."
- **Sure.** Medium.

### 9. "Every connection that emerges is grounded in a source" is overstated

- **Where.** "This is the decision of 12:36Z applied to the layer a reader meets: every connection that emerges is grounded in a source, and stands apart from what the Wheel asserts." Also: "A lens that a destination's `extends`, `sets-aside`, or `figures` claim carries need not be on its terms".
- **What is wrong.** A join made through an `extends` or `figures` claim is the Wheel's own and is read by no one. Interval meets Station 6 on `parting` that way in the specimen. That is legitimate, since it is marked `own`. But the sentence claims more than the rules hold. The "fewer than two destinations" notice can also be silenced by an own claim alone. And which claims "carry" a lens for the notices is unstated; `lenses()` excludes `sets-aside`, but the notices are not tied to it.
- **Change.** "every connection that emerges is either grounded in a source or marked as the Wheel's own". Also state that both lens notices count a destination by `lenses()`.
- **Sure.** Medium on the wording. Low on whether the notice needs more.

### 10. How the card body joins its two parts is unstated

- **Where.** "Body. The destination's compact phrase, then its lead claim". The joining rule ("joined by one space … the composition supplies the full stop") is stated only for descriptions and `llms.txt`.
- **What is wrong.** A planner may render two `<p>` elements on the card, and two lines in the twin, against one sentence-run in the meta. The full stop for a domain's theme or the Hub's line may then be supplied in one place and not the other.
- **Change.** "The card's body is one paragraph composed as the description is."
- **Sure.** Low to medium.

### 11. Smaller points

- **Pageless stations.** Stations without a page have their claims checked, but they have no destination path. A gap cannot name one, and the spec does not say whether they appear in `site lenses` or count in the notices. Say they do neither, or name them by `site/wheel/<file>: station <name>`.
- **Essay ids.** Essay ids such as `magic-as-technique/one-mind` need quoted keys: `[["magic-as-technique/one-mind".claim]]`. The table's `[[<id>.claim]]` should show this in `docs/site.md`.
- **The before-and-after test.** "Every destination of the live tree that held none of the three fields, rendered the same before and after" is a render comparison of `main` against the branch, as `glossary-links.sh diff --against` does, not a unit test. Say so, so it is not attempted in `cargo test`.
- **What a claim rests on.** "What a claim rests on" lists the face, the recording, shown sections, a cited text and a sealed term. It omits the Wheel's own word (`own`), which the stances and ADR 0032 allow. It also omits a station's, a domain's or an essay's own shown text.
- **The charge's item 10.** ADR 0032's Consequences do not list working-placement's plan among the amended documents, as the charge's item 10 asked; the spec's "What this change touches" does list it.
- **The voice reference.** `craft/voice/voice.md`, "What the check holds", enumerates the texts the check reads. After this change it should name lens lines, claim texts and gap candidates. Gap candidates are read today and are already missing from that list.

All low.

## Questions a to d

**a. The charge's 17 items.**

Taken faithfully:

- 1 (the spec also widens the reading to stations, domains and essays, which is sound);
- 2, 3, 4, 5;
- 7 (with the hand's mechanism);
- 8 (made stronger);
- 9, 11, 12, 13, 14, 15, 17.

Not, or only partly:

- **Item 6** was changed knowingly from "fewer than 2 references" to "fewer than two destinations". The change is named, and correct.
- **Item 10** was taken partly: the plan is missing from ADR 0032's Consequences (finding 11).
- **Item 16** was taken, but the ADR number is now wrong (finding 2).
- **"What must not break: No authored metadata is populated by this change"** is departed from by the in-between rewrite. The departure is named for the liaison, but the spec is not made consistent with it, and the gap file is missed (finding 1).

All eleven items marked "(silence)" appear in "Answered from silence".

**b. The hand's judgments.**

| The hand's choice | Verdict |
| --- | --- |
| Lens `id` and `line` in the seal, and every lens carried | Sound. The cost and the reading's scope are unstated (finding 6); the seal's order is ambiguous (finding 5). |
| `takes` names no own term | Sound. An own term has nothing for a `takes` claim to rest on, and `extends` covers developing one. |
| `form` only on a working's `figures` | Sound. |
| A `sets-aside` lens joins nothing | Sound. Tie the notices to `lenses()` (finding 9). |
| The little-used notice counts destinations | Sound, and needed. A count of references would never fire. |
| A gap's `kind` is required, and candidates carry one | Sound only if no gap file exists at landing, which the ordering makes unlikely (finding 1). Candidates also need a pointer to their claim (finding 8). |
| A full stop supplied by the composition | Sound. Extend it to the card's body (finding 10). |
| The `takes` reading kept in no file | Acceptable, if the two sentences of finding 7 are added. |
| The in-between rewrite in the landing patch | Right in motive. Underspecified, and the simpler shape is strip-and-hand-over (finding 1). |
| Field names stand | Sound. |

On (i) specifically: the spec does not say who writes those claims (the build's implementer by default, which is wrong), which reader reads them, that they cannot carry a lens, or how the set is found. It also misses the kind-less gaps.

On (ii) specifically: the coupling holds the 14:16Z decision correctly, and a lens can be added in one patch with its grounding claim. It costs a full re-reading of every carrier when a `line` changes, and of every sealed term that gains a claim. Own-term claims escape the coupling. Grounding a lens can require a new term, and a new term moves prose links.

**c. The tree.** False: the Tests row about `tests/render.rs`, and the implied claim that 931a2982 is the live base. ADR 0032's number is free on the branch and taken on `main`. Everything else checks out (finding 3).

**d. Internal consistency.**

- The no-data passages against the in-between rewrite (finding 1).
- "Reads alone" against the specimen's two extends claims (finding 4).
- "Every connection … grounded" against the stance rules (finding 9).
- "What a claim rests on" against `own` (finding 11).
- "The file does not exist yet" against working-placement's routine (finding 1).

The specimen otherwise obeys its rules: the `takes` lenses are on the named terms' claims, the `figures` claim names no term and has `form` on a working, Unison's `sets-aside` names a term, and the three stated facts follow.

## What is strong and should stay

- **The `takes` guard.** It is stated as two rules, one of which `site check` holds mechanically: the subset rule on lenses. The text rule goes to the existing second reader, with no new gate.
- **The four stances.** Their rules are stated as sentences, not as a matrix. The `own` and `form` rules are unambiguous, and "neither key is ever `false`" matches the glossary's `own`.
- **The seal's extension.** It is a loop after the sources, so every existing seal stands unchanged, and two named regression tests pin that: every live seal, and Tonos.
- **Separating lenses from the glossary and the tags.** That a lens is "a shelf and never a statement" is said plainly and backed by the bucket test.
- **`site lenses` as the one consumer, and the fixture test of the specimen.** The join can be seen and tested without a route.
- **The record of decisions.** The decision record, with times and reasons, and the "Answered from silence" and "The hand's" tables, each choice with its alternative, make every judgment correctable.
- **"The tree today".** Apart from the one row, it is accurate and saves the planner re-verification.
- **Clear boundaries.** The non-goals are tight, the splits are given to population with their link consequences named, and the specimen is marked as no copy.

## What I could not judge

- The Mayor's ordering of the two builds. I saw no record of it, only the dangling placement-build commit `ae0002d4`, which is not on any branch. So I cannot judge how many workings will fall in the interval.
- Whether the voice check's mechanical rules accept the claim sentences of the specimen. I did not run `site check` on a draft.
- Whether the operator would accept a working's card temporarily losing its summary, which is the strip option of finding 1. That is the liaison's call as envoy.
- The library record cited by number. It is private, and I did not open it.
