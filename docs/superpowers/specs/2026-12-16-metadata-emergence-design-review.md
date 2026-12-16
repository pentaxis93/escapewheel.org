# Review: "Yes, and yes." (metadata-emergence spec and draft ADR)

This is the outside review of the
[metadata-emergence design](2026-12-16-metadata-emergence-design.md), kept
beside it as its reviewer wrote it on 2026-12-16. It reviews the design as
the operator brought it back, before the revision, so the passages it
quotes are the earlier text's. One line under "Files opened" gave a private
document's address and now describes the document instead. The design's
section "Outside review" gives each finding's disposition.

Reviewed against escapewheel.org-fresh-root at 931a2982. Reviewer: Claude (Sonnet 5.5), outside eye. Read-only; nothing written except this file.

## The one change I would make

Bring the destination's `takes` claim under the glossary's guard, and bound its lenses by it.

The brief says the glossary is the guard and a design "strengthens it and never routes around it". The spec guards the term-claim layer well: it is sealed and second-read. It then lets the layer that actually reaches the home page, a destination `[[claim]]`, say what a tradition says in free text, and name any lens it likes, with no seal, no second reader and no tie to the terms it cites. That is the plausible-correspondence hazard the brief names.

Two small rules close it:

1. A `takes` claim's `lenses` must be a subset of the lenses carried by the sealed `[[term.claim]]`s of the terms it names. `site check` can do this mechanically. It replaces "no blind inheritance" with "subset inheritance". It still keeps Tryst from colliding with `parting`, because the claim lists only the lens it takes. Only `extends`, `sets-aside` and `figures` (the Wheel's own, `own = true`) may introduce a lens the cited terms lack.
2. The glossary pass (`craft/glossary/glossary-pass/SKILL.md`, which the entry routine already runs per entry) also has its second reader check each `takes` claim of that entry against the cited terms' sources. It adds no new gate.

Without these, the card's lead sentence and every lens join rest on the drafter's unchecked word.

## Findings

**1. Destination `takes` text is unguarded and the example already mixes the tradition with the Wheel.**
- Where: "`text` ... required plain NFC one-line string, ≤ 280 chars"; Section 3; the Tincture example "Takes the Aṣṭāṅga Hṛdaya's division of digested food into nourishing essence (sāra) and waste (kiṭṭa) at the scale of a single morsel."
- What is wrong: the sentence has two parts. The division into sāra and kiṭṭa is the source's. "At the scale of a single morsel" is the Wheel's reading. One unsealed, un-second-read sentence carries both, and the stance table forbids `own` on `takes`. This breaks voice clause 5 and the brief's "what a source says stays apart from what the Wheel asserts". The only checks on destination claim text are mechanical ones and the voice check (`check::texts()` as `Elsewhere`).
- Why it matters: this is the front-door text, and the brief's one hard "must hold".
- Change: the one-change rule above. Add that a `takes` text says only what the cited terms' sealed claims say, and the Wheel's addition is a separate `extends` claim with `own = true`. Add the second-reader step to the glossary pass for the entry's `takes` claims.
- Sure: high.

**2. The spec does not say how anyone sees emergence, so it cannot be tested.**
- Where: Non-goals ("Building discovery views, lens pages"); Section 4 ("Computed `lenses()`"); Validation.
- What is wrong: the change builds the lens graph and no consumer. Cards read `figures` and `concepts()`, never `lenses()`. Validation has no test that the Separation, Tincture and Interval specimen actually meets on `parting`. Population drafters and the operator have nothing to read to see whether a lens joined anything. The `< 2 references` notice would fire on almost every lens at first.
- Change: add one read-only report, shaped like the existing `site sources` (`tools/site/src/main.rs:36`, `glossary::sources`), such as `site lenses [<id>]`. It lists each lens, its kind, its line, and each destination and term on it with the claim text and stance. Add one fixture test that the Section 6 cluster joins on `parting`, that Tryst does not, and that `sets-aside` stays out of `concepts()` and `lineages()`. This needs no routes or pages.
- Sure: high.

**3. The spec never mentions tags, and tags already are a populated, cross-tradition index with pages.**
- Where: the whole spec. The brief's packet includes the entries' `tags`.
- What is wrong: entries carry five facets (`condition`, `state`, `lineage`, `element`, `body`; `tools/site/src/source.rs:158-194`) with a page per value (`/tags/<facet>/<value>/`, `check.rs:1284`, `render.rs:1547`). `body:digestive` already joins Tincture and Tryst (`entries/7-tincture/entry.toml`, `entries/7-tryst/entry.toml`). The lens kind `locus` (`navel`, `heart`, `throat`) is the `body` facet at finer grain. The slug rule is the same (`VALUE_LENGTH` 40 and `value_plain`, `check.rs:1199-1211`). Two parallel unconnected vocabularies for the same shelf will drift.
- Change: say what lenses are to tags. The least costly answer is that tags stay as they are, `locus` lenses may refine `body:` and are not required to match, and a later change may merge them. A simpler shape worth the operator's thought is to add `operation` and `motif` as tag facets for workings, which gets pages free. It would not cover stations, domains or essays, and it carries no provenance, so I would not make it the main route.
- Sure: high that the silence is a defect. Low to medium that merging is better.

**4. Operator-gated lens growth is not "mirroring the glossary guard".** See answer (e).
- Where: "Operator-gated growth ... mirroring the glossary guard"; Population step 3 "Vocabulary & glossary pass (operator-gated)".
- What is wrong: the glossary guard is a source and a fresh second reader (`craft/glossary/glossary-pass/SKILL.md:14-18`, readings by a subagent, `site/glossary-readings.md`) and waits on the operator only for gaps (SKILL.md:196, 409). The lens gate sends every new lens to the operator in person. In daily crafting, every working that needs a lens it lacks goes to the queue.
- Change: let a session add a lens when a sealed `[[term.claim]]` or a cited source passage states the operation, checked by the same second reader that the `line` is literal and not a doctrinal bucket. The operator sees additions as a `site check` notice and rules only on contested ones. If the operator wants the personal gate, the spec should say that it is deliberately stricter than the glossary and why. It should not claim to mirror it.
- Sure: high that the two descriptions disagree. Medium on the fix.

**5. Lead-claim selection works against the stated purpose, which is understanding for a newcomer.**
- Where: Section 5, "selecting the first `extends` claim ..., or else the first `takes` ..., or else the first `sets-aside`".
- What is wrong: `extends` is the Wheel's own crossing between traditions, the most jargon-dense claim (the Tryst example: "Crosses from the vital sheath to the mental sheath ..."). The rule puts it first on the home page, before the plain account. Nothing in "Standalone readability" requires that a claim be intelligible to someone who knows none of the traditions. It only forbids repeating card chrome.
- Change: the lead is the first substantive claim in authored order, so the author decides what leads. Add to the standalone rule that the claim names the thing in plain words first, with the tradition's term in parentheses (as the spec's own `(sāra)` does). This drops a rule and serves the brief.
- Sure: medium.

**6. Claim text can surface the Morphology.**
- Where: Section 3 rules; only `field-notes.md` is fenced ("no `[[claim]]` may quote, paraphrase, or rest on `field-notes.md`").
- What is wrong: ADR 0031 keeps `crafting.md` off every surface, and instructions-retired is retiring `instructions.md`. The spec fences neither. The Tincture figures "A low simmering pot over steady hearth embers" and "Twelve pulsing saffron cells" are phrased from `entries/7-tincture/crafting.md:3,13`, the Morphology. The facts may be verifiable from the face, but the wording is the Morphology's. A drafter who holds `crafting.md` (the circle does) will paraphrase it. `form = true` is checked against face XML and the recording, which does not catch borrowed prose.
- Change: one sentence. A claim states only what the face, the recording, the entry's shown sections or a sealed term say, and never quotes or paraphrases `crafting.md`, `instructions.md` or `field-notes.md`. Also drop "after the instructions are made" from the placement amendment.
- Sure: high.

**7. The stance-to-provenance matrix is self-contradictory in the `figures` row.**
- Where: "Exactly one of `form = true`, `own = true`, `source`, or non-empty `terms` (with optional `terms` alongside `form = true` ...)".
- What is wrong: "exactly one" and "terms alongside form" cannot both hold. "Proposal note below" points to nothing. A hand will guess.
- Change: `figures` forbids `terms` (this answers the second Proposed item), and rests on exactly one of `form`, `own` or `source`. A term-bearing touchstone is a `takes` claim. Say in one sentence that `own` is required exactly on `extends` and optional on `sets-aside`, forbidden on `takes`, and nothing else.
- Sure: high.

**8. Umbrella splits are larger than "as population passes need them", and they change prose links.**
- Where: Section 2 "Umbrella splits"; Population step 5 ("splitting `Solve` (at minimum `Separatio`) and `Vāyus` (`Apāna`, `Samāna`)" before Batch 1).
- What is wrong: `Separatio` and `Samāna` are not terms today. They are forms of `Solve` and `Vāyus` (`site/glossary.toml:1455` lists "Separatio", "separatio", "segregatio" as `Solve` forms; `1671` lists "Samāna Vāyu"). `check.rs:1809-1850` makes each form belong to one term. A split moves forms, so the auto-links in prose (site/wheel/0-hub.md links `/glossary/#solve` and `#vayus`) move to new anchors. First-use accounting and glossary locators change. That contradicts "never touch first-use accounting or glossary locators" and the unchanged-moved-fragment non-goal. Each new term needs sources, a second reading and a seal. The first batch is therefore gated on a sizeable glossary job the spec calls "as needed".
- Change: say that a split moves the forms it names, keeps the family term's anchor, and that the hand must list every page whose link changes target. State that the first batch's splits are a separate, named job and a prerequisite. The specimen's `terms = ["Separatio"]` names a term that does not exist, so say so.
- Sure: high on the facts. Medium on the remedy.

**9. Working-placement is not built, and the spec amends it as if it were.**
- Where: "Amends ... `2026-12-16-working-placement-design.md`"; Section 7; Population step 4; "Unverified" table row on `placement.md`.
- What is wrong: see answer (c). Only the design and plan are on main. There is no `references/placement.md` and no `entry/placement.toml` anywhere in `craft/` or `docs/new-entry.md`. The consequences list omits `docs/superpowers/plans/2026-12-16-working-placement.md`. The amendment could race a build of the old contract, which writes `summary`, `concepts` and `images`.
- Change: state the order. Either this change lands first and the placement build reads the amended contract, or the placement plan is rewritten here. List the plan in Consequences.
- Sure: high on the facts. Medium on which order.

**10. Existing seals are safe, but the spec does not pin the regression, and one concrete trap remains.**
- Where: "a term with zero `[[term.claim]]` entries appends zero bytes".
- What is wrong: this is true of `seal()` (`glossary.rs:58-75`). It writes fixed fields, then loops over sources, then returns the hash. A loop over claims after the source loop adds nothing when empty. It is true only if the hand writes it as a loop. A single unconditional field (for example a joined lens string for the whole term) would change every seal. The lens `line` text is not in any seal, so changing a lens's meaning changes no seal and triggers no re-read. The 4-field source record and the 2-field claim record share one flat stream, which is unambiguous for any real input.
- Change: state the regression test as "every existing term's `seal()` is unchanged", with the fixed vector in `craft/glossary/glossary-pass/SKILL.md` (Tonos, `92e4626f94fa`) as one case. Say that a change to a lens's `line` is a content change reviewed like a definition change, or accept the gap knowingly.
- Sure: high on the seal. Medium on the lens-definition gap.

**11. The change bundles too much for one build, with no phasing.**
- Where: the whole spec.
- What is wrong: it retires three fields, builds claims, lenses and term claims with a seal change, splits glossary terms, composes cards, descriptions and `llms.txt`, extends the gap queue, adds three notices, and amends six docs plus craft skills. The retirement is code-only, since no destination is populated (answer (d)), and moderate. The glossary splits and seals are content work.
- Change: tell the hand its order. First retire the old fields, add `[[claim]]` (stance, text, terms, source, form, own, lenses as an unchecked-against-file id) and the card, description and `llms.txt` composition. Second add `site/lenses.toml`, `[[term.claim]]`, the seal change and the lens report. Third, as a separate job, the glossary splits and Batch 1. Each stage should leave `site check` green.
- Sure: medium.

**12. Apparatus beyond the outcome: the TypeDB section, the 25% notice, and the `<2` notice.** See answer (g).
- Change: cut the TypeDB subsection to one sentence ("claims carry no ids and are flat rows, so any later graph store can load them"). Replace the two lens-health notices with the report from finding 2. Keep the source-recurrence notice, which is cheap and enforces the one-off `source` rule.
- Sure: medium-high.

**13. Seeds are existing sourced units on domains, and the spec ignores them.**
- Where: Section 4 TypeDB bullet ("Quarter `[[seed.source]]`"); the schema and domain claim rules.
- What is wrong: a Quarter's `[[seed]]` already holds a name, a one-line `line`, and a `source` (`source.rs:729-770`). It is a sourced claim in a different shape, and the specimen's "sun at each Quarter's hour" motif lives there. `[[seed.source]]` is a single optional `{cite, url}` table, with no `at`, so the "unified source entity" does not fit. Two shapes of sourced unit would sit on one domain.
- Change: one sentence saying seeds stay as they are and are not claims in this change, and that the domain's `figures` and `takes` do not duplicate them. Drop the "unified source" talk.
- Sure: medium.

**14. A smaller smaller-shape option for term claims.**
- What is wrong: a `[[term.claim]]` with `text` often restates the term's already-sealed, already-read `definition`. The example's text repeats what the Kiṭṭa definition already says (`site/glossary.toml:881`).
- Change: if a term's lenses are all that is needed, a `lenses = [...]` list on the term, folded into the seal, gives the same join with no new sentences to second-read. Keep `[[term.claim]]` only where one term carries several operations that each need a sentence. Decide this before the build, since it changes the seal layout. Do not leave it to the hand.
- Sure: low to medium.

**15. Smaller points.**
- Population is called "a strict four-step cycle" and lists five items.
- `lineage_notice` today returns early unless `destination.concepts.len() == entry.facts.concepts.len()` (`destination.rs:389-391`), a guard that detects unresolved names. "Continues comparing" is only partly true. The guard needs rewriting once `entry.facts.concepts` is gone.
- Station claims are written `[[set.station.claim]]`, so the source sub-table is `[set.station.claim.source]`, not `[claim.source]` as the shared block shows.
- The specimen's Interval figure "Three separated regulator axles" does not match Interval ("Hearing both voices in a duet", two voices; `entries/6-interval/entry.toml`, `crafting.md:13`). It is marked illustrative, but a hand may copy it. Mark the specimen text "not to be copied" clearly, or use true text.
- The "Unverified claims" table should not reach the hand. Replace it with the verified facts in (a) so the hand does not re-verify.
- The ADR draft lacks the house ADR sections (0031 has Status, Context, Decision, Reason, Consequences) and does not follow the amend-in-place habit. See (b).

## Answers

### (a) Every "Unverified" item and code claim, at 931a2982

| Claim | Verdict | Evidence |
| --- | --- | --- |
| `render.rs`: meta description, `llms.txt`, cards, `introduce()` | True | `introduce` is `render.rs:4880-4888`: the apart line, else the station `line`, else `settings.summary`. It is used for entry pages at `render.rs:5703`. Station, domain and essay meta use `page.summary` (`5358`, `5395`, `5479`). `llms.txt` uses `page.summary` at `4436`, `4452`, `4465`, `4477`. The card summary is `2336` and `2525`. |
| `door.rs`, `voice.rs`, `main.rs` | Exist | Notices print in `main.rs:35`. `Place` has `Door`, `Witness`, `Elsewhere` (`voice.rs:10-17`). |
| `tests/render.rs` and tests depending on summary, concepts, images | Partly true | The dependence is in `tools/site/tests/check.rs` (about lines 788-841, 2520, 3200-3373). `tests/render.rs` has no `summary`, `concepts` or `images` field dependence. A card test may assert text from fixtures. |
| `docs/adr/README.md` | False | There is no such file. The index is the root `README.md` (rows at lines 80-82). |
| `docs/new-entry.md` | Exists | It writes `summary` and `images` at 506-514 and `concepts` at 672-684. |
| `glossary-pass/SKILL.md`, `site/glossary-readings.md` | Exist | Reading headings are `## Name (seal)`. |
| `references/placement.md` | False | The directory holds `cognitive-instructions.md`, `site_entry_standard.md`, `youtube-package.md` only. |
| `design/components/60-home.css`, `specimen.html` | Exist | `.home-card-summary` is at `60-home.css:83`, and `specimen.html:54` uses it. |
| `glossary::seal()` and its serialization | True | `glossary.rs:58-75`. It writes name, definition, lineage, then per source cite, url, at, rung, each LF-normalized and terminated by U+001F. It returns `None` without a lineage. A claims loop after the sources appends nothing when empty. See finding 10. |
| Tag-slug rule in `check.rs` | True | `value_plain` (`check.rs:1203-1211`), `VALUE_LENGTH = 40` (`1199`). A lens id can reuse both. |
| `check::texts()` and `Place::Elsewhere` | True | `check.rs:31-`. Glossary definitions are added as `Elsewhere` Markdown (`238-246`), gaps' `candidate` too (`72-81`). |
| `compact()` and the line, caption, theme fallbacks | True | Working `facts.line` (`destination.rs:456`), essay `facts.line` (`476`), station caption then line (`585`), domain line then theme (`629`). Today's summary falls back to compact (`312`). |
| Domain card hides a summary equal to `theme` | True | `render.rs:2410-2412`. |
| `LINEAGES` and `lineage_notice()` | Partly true | `LINEAGES` at `glossary.rs:15`. `lineage_notice` (`destination.rs:389`) has the guard in finding 15. |
| `llms.txt` | True | `render.rs:4436-4477`. |
| `concept-gaps.toml`'s shape | Partly true | The file does not exist. `GAPS = "site/concept-gaps.toml"`, `Gap { path, candidate }`, `deny_unknown_fields` (`destination.rs:637-651`). A valid gap is a notice (`699`). Adding `kind` means changing the struct. |
| `Term`'s `own` | True | `own: Option<bool>` (`source.rs:1366`). Rules at `glossary.rs:144-153`: `own = false` is refused, and an own term with lineage, source or seal is refused. So claims on own terms are unsealed by construction. |
| `[[seed.source]]` | Partly true | It is `[seed.source]`, a single optional `{cite, url}` table with no `at` (`source.rs:755-770`). |
| Existing seals stay valid when `[[term.claim]]` is absent | True | See finding 10. It is true only if the claims are folded in as a loop after the sources. |

### (b) Next free ADR number

0032. 0030 is "guided-practice has a separate member service and one public practice" and 0031 is the Morphology ADR (`docs/adr/`). Numbers 0007, 0012 and 0015 are absent (retired or moved), so the next number after the highest is 0032. The house habit is a new ADR plus an `Amended <date>` line in the Status of each amended ADR (see ADR 0018, whose Status lists its amendments). The hand should add that line to ADR 0029 and a row to the root `README.md` index.

### (c) Has working-placement merged?

Only the specification and its plan are on main (commits `46280657`, `7f4f1128`, `ba01f4a1`, `aa6f5ef6`, `3f7a13c6`, `989ab75d`). The build is not on main. There is no `entry/placement.toml` in any entry. There is no placement reference in `craft/skills/archetypal-invocation/references/` and none in `docs/new-entry.md` or `SKILL.md`. The spec's design names what the circle writes (a private placement notes file and an `entry/placement.toml` with `line`, `summary`, `concepts`, `images`). The spec's amendment fits that design on paper: it swaps the three fields for `[[claim]]` and leaves `line` and `candidates`. It fits no code. The amended placement also still reads "after the instructions are made", which instructions-retired makes stale. See finding 9.

### (d) Where `summary`, `concepts`, `images` exist, and the size of retiring them

- Structs: `source.rs:121-125` (Facts), `736-740` (PartFacts), `913-917` (Station), `1055-1059` (philosophy facts).
- Projection: `destination.rs` `Destination` (28-30), `Authored` (177-192), `descriptions` (258-298), `page` (300-318), the call sites (448-452, 481-493, 576-581, 610-614).
- Check: `check.rs:63-65`, `102-104`, `144-146`, `250-252` (the voice texts).
- Render: the card (`2276`, `2300-2304`, `2336`, `2410`, `2525`), `home_touchstones`, `llms.txt` (`4436-4477`), the meta descriptions (`5358`, `5395`, `5479`).
- Tests: `tools/site/tests/check.rs` (about 15 cases).
- Docs: `docs/site.md` 1006-1050 and 1232, `docs/new-entry.md` 506-514 and 672-684, `craft/skills/archetypal-invocation/SKILL.md`, the schema and cards specs and plans, the placement spec and plan, `design/specimen/specimen.html:54`.
- Data: none. No TOML in `entries/`, `site/wheel/` or `site/copy/philosophy.toml` holds `summary`, `concepts`, `images` or any claim (a grep finds none). The held 14 are not in the tree.
- Size: moderate and mostly mechanical. It is code and docs only, with no data migration. It is larger than "drops three fields" because the card, `llms.txt` and meta composition are rewritten.

### (e) How the glossary is guarded, and whether anything waits on the operator

- Seal: a 12-hex SHA-256 prefix over name, definition, lineage and sources (`glossary.rs:58-75`). `site check` refuses a term whose seal does not match its text (`glossary.rs:198-215`: "was changed after its reading").
- Readings: `site/glossary-readings.md` must hold a `## Name (seal)` reading for each sealed term, and each heading must answer a sealed term (`glossary.rs:222-236`).
- Rules: sources are required, lineage is from a closed list, own terms take no seal (`glossary.rs:141-171`).
- Glossary pass: `craft/glossary/glossary-pass/SKILL.md`. A fresh session or subagent is the second reader, and it checks each definition against its source (lines 14-18, 330-385). The pass runs in `docs/new-entry.md` step 7, and "the pass adds no gate" to the operator's sealing (SKILL.md:428).
- Operator's part: the standing rule (decided 2026-11-30) and the gaps. A term with no rung found, a source that cannot be opened, and a word used against its source go to the liaison and then to the operator (SKILL.md:196, 409-416). Nothing about a normal term waits on the operator personally.
- Do the two descriptions agree? No. The glossary guard is source plus second reader, with the operator for gaps. The lens gate sends each new lens to the operator. Only the "non-blocking gap queue" resembles the glossary's gap reporting. See finding 4.

### (f) Does anything let a claim, card or description surface Morphology or Cognitive instructions?

The spec does not do it by design, but it does not forbid it. Only `field-notes.md` is fenced. The Tincture figures are phrased from `crafting.md` (finding 6). The cards compose from `[[claim]]` text only, so the risk is in what the circle writes. The `[claim.source]` rule ("already cited in the destination's prose") helps only for sources, and nothing checks it. The cognitive-instructions retirement removes a section but adds nothing to this spec. The placement amendment still says "after the instructions are made".

### (g) Do the four stances, the matrix, the notices, and the TypeDB section earn their place?

- Four stances: three do. `takes` (rests on a source), `extends` (the Wheel's crossing, marked own) and `figures` (a touchstone) each drive different rules and a different place on the card. `sets-aside` is the weakest. It has no consumer in this change (the Unison case is already handled by the existing "not a concept" rule), but it is cheap, it keeps a contrast the operator decided, and it also separates concepts from lineages. Keep it, and state its one effect on `concepts()` and `lineages()`.
- Matrix: collapse it to the three sentences in finding 7. It is not a matrix; it is one rule on `own`.
- Notices: strike the `> 25% at ≥ 20 destinations` rule (an arbitrary threshold with no data behind it). Strike `< 2 references` as a notice, because it fires on nearly every lens early. Replace both with the `site lenses` report. Keep the source-recurrence notice.
- TypeDB section: apparatus. It sits inside a stated non-goal. The operator's decisions it records (plural `terms`, structured `source`, no ids) stand without it. Cut to one sentence.
- Smaller shape for the same emergence and provenance: lenses and `[[claim]]` (stance, text, terms, lenses, source, form, own), the `site lenses` report, the subset rule from the one-change section, and one gap kind. That is the spec without the TypeDB section, the health notices, and the field-by-field drafting targets.

### (h) The Proposed items

| Item | Verdict | Reason |
| --- | --- | --- |
| Field names and shapes | Accept with adjustments | Names are fine. Make `figures` forbid `terms` (finding 7). Decide term-level `lenses` against `[[term.claim]]` before the build (finding 14). |
| Stance matrix, and `figures` with `terms` | Adjust | `figures` forbids `terms`. Reduce to the three sentences in finding 7. |
| Backward-compatible `seal()` | Accept | True of the current code. Add the regression test and the Tonos vector (finding 10). |
| Bounds (280, 40, 2-8 words, 1-6 claims, up to 3 figures) | Accept 280 and 40, strike the rest | 280 equals today's summary cap (`destination.rs:265`). 40 equals `VALUE_LENGTH`. Word and count targets are craft guidance, not checks, so put them in the craft skill. |
| Lead-claim selection and `<compact> <lead-claim>` | Adjust | Author order, not stance priority (finding 5). The concatenation is fine. Check that the compact phrase ends in a stop. |
| Notice thresholds | Strike the two lens thresholds, accept the recurrence notice | See (g). |
| `concept-gaps.toml` `kind` | Accept | One file is simpler than two. `Gap` needs a `kind` field. Note that a `lens` or `split` gap has no natural single destination path, so say which destination it names. |
| Updating `entry/placement.toml` | Accept, with the sequencing in finding 9 | |
| ADR number 0030 | Strike | It is 0032 (b). |

## What is strong and should stay

- The diagnosis of Batch 1 and the decision to put structure before population. Retiring `summary` is right: it was the field that invited restating the card.
- "Rule of first home": a reusable tradition claim lives on a sealed term before any destination takes it. This is the right use of the glossary guard, and the seal change is safe and small.
- Lenses as an own-marked index that is "never an assertion of equivalence", limited to literal operations, bodily sites and concrete motifs, and kept out of `/glossary/` and prose linking.
- One uniform `[[claim]]` unit across terms and destinations, with `stance` and structured `source`, and no hand-wired cross-destination edges.
- Computed `concepts()` and `lineages()` from `takes` and `extends`, with `sets-aside` excluded. This keeps the lineage notice honest.
- The "unknown is allowed" line: empty arrays are valid and a gap is a notice, never an error. It follows the brief's rule against inventing facts to satisfy a check.
- Not touching URLs, feeds, instants and prose linking. The zero-auto-link and zero-feed-drift invariants are the right tests.
- The Samāna, Separation, Tincture, Tryst and Interval specimen. It is a good demonstration, as long as its text is not copied (finding 15).

## What I could not judge

- Whether the voice check's mechanical rules (`craft/voice/voice.md` "What the check holds", rules block) would reject the "Takes ..." and "Extends ..." sentence shape. I did not run `site check` on a draft.
- Whether `entries/7-tryst` publicly cites Gold's *The Deathbed Perspective* in a shown section. `entries/7-tryst/synthesis.md:5` cites it. I did not render the page to confirm it is a shown section after ADR 0031.
- The state of the working-placement build. `worktrees/weforge-build.working-placement.2` holds only notes and no git state, and no branch for it appears in `git branch -a`.
- The wheel-architecture design (Gemini, 2026-12-16), the whole-site wayfinding design, and the instructions-retired change. None is in the repository, so I cannot say how they interact with `[[set.station.claim]]` or with the placement amendment.
- Whether the operator wants lens growth gated personally, or only wants to see it. That is theirs to say.
- The 13,063-line packet, which I did not read. I opened it only by grep (for `tag`). The packet's entry text for the held batch was not consulted.

## Files opened

- `/var/mnt/scratch/metadata-emergence/brief.md` (whole)
- `/var/mnt/scratch/metadata-emergence/metadata-emergence-packet.md` (grep only)
- The design's document, as the operator shared it (whole)
- In `/var/home/pentaxis93/src/escapewheel.org-fresh-root`:
  - `tools/site/src/glossary.rs`, `check.rs`, `destination.rs`, `source.rs`, `render.rs`, `voice.rs`, `main.rs` (excerpts)
  - `tools/site/tests/check.rs`, `tests/render.rs` (grep)
  - `site/glossary.toml` (grep and excerpts), `site/glossary-readings.md` (head), `site/tags.toml` (head)
  - `site/wheel/0-hub.toml` (excerpts), `site/wheel/0-hub.md`
  - `entries/6-interval/entry.toml`, `entries/7-tincture/entry.toml`, `entries/7-tryst/entry.toml`, and grep over `entries/*/crafting.md`, `synthesis.md`, `field-notes.md`
  - `craft/glossary/glossary-pass/SKILL.md`, `craft/voice/voice.md` (clauses 5-9 and the glossary surface)
  - `craft/skills/archetypal-invocation/` listing and grep
  - `docs/adr/0029-*.md` (head), `0031-*.md`, `0018-*.md` (head), the ADR listing
  - `README.md` (ADR rows)
  - `docs/site.md` (1006-1050), `docs/new-entry.md` (496-520, 672-684)
  - `docs/superpowers/specs/2026-12-15-destination-metadata-schema-design.md`, `2026-12-15-home-page-cards-design.md` (head), `2026-12-16-working-placement-design.md`
  - `design/components/60-home.css` and `design/specimen/specimen.html` (grep)
  - `git log` and `git branch` output
