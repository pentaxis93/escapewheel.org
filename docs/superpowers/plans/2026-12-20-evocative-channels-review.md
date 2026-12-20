# Evocative channels plan: the outside review

Date: 2026-12-20
Slug: evocative-channels

The plan, `docs/superpowers/plans/2026-12-20-evocative-channels.md` at
`3c46fcf3`, was reviewed read-only by Codex, with `codex exec -s read-only`
and its stdin from `/dev/null`. The run's record names the model
`gpt-6.2-sol`, reasoning effort high, sandbox read-only. It read the plan
against the approved design, the live tree at that commit, and `wff_web`'s
source at the pinned commit. The plan's author is of another family
(Claude). The review returned 13 findings, 3 of them blocking, with the
verdict "approvable after the listed changes". The review's text follows
whole, its links to local paths cut to the paths themselves, and then the
triage.

## The review

I reviewed the plan against `evocative-channels` at `3c46fcf3` and the pinned `wff_web` source. The craft and capture-check tasks have the right overall scope. The moon task changes an approved condition and overstates the accuracy of its calculation.

The checkout stayed clean. The craft and ADR-index checks passed. I evaluated the lunar calculation and the fixture’s scene preparation in memory. The Rust build and Chromium screenshot checks require writes and were outside this review.

### Findings

**F1 · Blocking · What the plan settles #1 and Task 1.3 — the unconditional patch departs from the approved design.** The design delegates finding what Pujie exports. It prescribes the patch for `MOON_PHASE_*` and specifies that a time expression needs no patch. The plan leaves the export unknown and builds the patch either way. That changes both the implementation condition and the completion test. Keep Task 1.3 behind the export finding and carry that condition into Tasks 1.6 and 1.7. If export evidence is unavailable, record that completion item as unresolved. [Plan § What the plan settles] (`docs/superpowers/plans/2026-12-20-evocative-channels.md#what-the-plan-settles`) · [Design §3.4] (`docs/superpowers/specs/2026-12-18-evocative-channels-design.md:366`) · [Design completion] (`docs/superpowers/specs/2026-12-18-evocative-channels-design.md:520`)

**F2 · Blocking · Task 1.3, lunar calculation — the mean month can report the wrong day and phase.** At the July 5, 2024 new moon at 22:57 UTC, the formula puts the mean rollover about 13 hours 44 minutes later and still returns position `28`. At the June 22 full moon at 01:08 UTC, it returns type `5`, Waning Gibbous. The proposed half-day accuracy statement therefore fails. If the patch applies, require a calculation that resolves the most recent new moon with adequate accuracy, and add independent references across multiple lunations before claiming the renderer follows the format. The WFF reference defines the output values and bands and leaves the watch’s internal calculation unspecified. [Plan calculation] (`docs/superpowers/plans/2026-12-20-evocative-channels.md:409`) · [WFF source reference](https://developer.android.com/reference/wear-os/wff/common/attributes/source-type) · [Griffith Observatory’s 2024 phase table](https://griffithobservatory.lacity.gov/explore/observing-the-sky/whats-in-the-sky/the-moon/2024-phases-of-the-moon/)

**F3 · Should-fix · Task 1.3, lunar bands and tests — specify the boundary behavior.** The six date tuples agree with the proposed mean calculation, and the labels and type codes agree with WFF. The clamp supplies the required `0–28` range. The double modulo loses precision at some exact day boundaries. At `2000-01-13T18:14:00Z`, seven days after the chosen epoch, it rounds just below `7` before flooring and returns `6`. WFF’s wording also leaves exactly `27.5` days unassigned, while the code chooses New Moon. Document that tie choice, avoid the precision loss for nonnegative remainders, and add cases for exact day boundaries, rollover, and types `2`, `5`, and `6`. The localized correction is in the right place. Its Kiritimati case gives position `0` from the true instant and would give `1` from the shifted wall time. Both clocks are on January 12 in that case, so revise the test comment. [Plan tests and implementation] (`docs/superpowers/plans/2026-12-20-evocative-channels.md:373`) · [Pinned `localizedDataSources`] (`wff_web/src/expressions.ts:789`) · [WFF source reference](https://developer.android.com/reference/wear-os/wff/common/attributes/source-type)

**F4 · Blocking · Task 1.3, coverage regeneration — the stated diff and count are wrong.** `face-check coverage` scans non-test TypeScript into both `names` and `identifiers`. With the proposed source, `grep -c MOON_PHASE` prints **8**. Four tokens, including `MOON_PHASE_NAMES`, appear in both arrays. Other constants and words also enter the generated inventory, and `gap` accepts uppercase names in that inventory as covered sources. Use lower camel case for internal constants. Check the three actual source keys in the JSON `names` array, inspect the generated diff, and confirm the fixture lists all three in `used_sources` with an empty `sources` gap list. [Plan regeneration command] (`docs/superpowers/plans/2026-12-20-evocative-channels.md:478`) · [Coverage scanner] (`tools/check/src/coverage.rs:47`) · [Coverage CLI] (`tools/check/src/main.rs:62`) · [Gap classification] (`tools/check/src/gap.rs:93`)

**F5 · Should-fix · Task 1.3, proof fixture — retain the string branch and accept only the new baselines.** The pinned renderer evaluates the CDATA expression and resolves the named `Compare`. With the proposed calculation, the scene produces `0°/0°` with an outline, `120°/135°` with an outline, and `168°/180°` with a filled disc. Delete the fallback that removes `Condition` because it would drop the design’s required browser proof of the string source. The runner compares PNG bytes and ignores `threshold` and `maxDiffPixelPercent`. Its `--accept` rewrites every fixture baseline. Generate only the new fixture’s PNGs, compare the existing baselines, and stage the intended files. Set up `tools/frames` and pinned Chromium before this task, since the first dependency install currently comes later through `bin/check`. [Plan proof step] (`docs/superpowers/plans/2026-12-20-evocative-channels.md:549`) · [Pinned scene selection] (`wff_web/src/scene.ts:34`) · [Proof runner] (`tools/frames/test-proof.mjs:40`) · [Build prerequisites] (`AGENTS.md:21`)

**F6 · Should-fix · Task 1.3, vendoring — preserve the scratch checkout and prove the final artifacts can be rebuilt.** The first block deletes the supplied clone and defines `$w` and `$r` for later blocks. Running those blocks in fresh shells loses the variables. The task rebuilds the old bundle for comparison, then generates the final artifacts from the edited clone, leaving the kept 0002 patch unapplied in any clean-checkout test. Use a fresh scratch directory, make paths explicit wherever a command needs them, and put the clean rebuild behind a fail-fast check. Apply 0001 and the saved 0002 at `COMMIT`, then compare the rebuilt bundle, declarations, and generated coverage against the proposed vendor files. The existing 0001 patch applies to the pin. [Plan scratch commands] (`docs/superpowers/plans/2026-12-20-evocative-channels.md:335`) · [Vendoring procedure] (`vendor/wff_web/README.md:7`)

**F7 · Should-fix · Tasks 1.4 and 1.5, craft rules — give discovery and the boundary one home.** The anchors for the skill and atlas edits match the tree, and the Step 6 substitution is correctly scoped. The task directions nevertheless repeat live discovery and the received-data binding rule in the new section, toolkit, workflow, atlas note, and idioms. Put the judgment and the full positive boundary with its reasons in the new skill section. Point to it from the toolkit, Step 3, and the atlas, where each location can state its own action or example. Verify the four guards by meaning, including target-derived percentages, the watch’s system formats, and the reasons that message counts belong on the watch’s own surfaces. The deliverables stay in their existing files, but Step 7 adds required content to the notes and Morphology. Update the workflow map’s build row with a pointer to Step 7 in the same commit. [Plan craft tasks] (`docs/superpowers/plans/2026-12-20-evocative-channels.md:602`) · [One home and positive guards] (`craft/AGENTS.md:61`) · [Workflow-map rule] (`craft/AGENTS.md:97`) · [Build row] (`craft/docs/workflows.md:9`)

**F8 · Should-fix · Task 1.5, atlas — make the recipes usable and verify every named tag.** The checks miss time tags such as `[day_in_year]`, `[h24]`, and `[unix_ms]`. Make the atlas-wide note explicitly cover time tags as examples confirmed in `listDataTags`, and review all bracketed examples. Make the first grep case-insensitive if its expected output includes the heading `Complications`. The live-expression bezel needs an animatable carrier, since the atlas places automations in `dynamicElement` and says its `index` rings stay still. Keep the 60-minute geometry and give the moving version a `dynamicElement` carrier. For seasonal plates, use a daylight Boolean for a day/night choice and use catalog values with suitable units when calculating sunrise and sunset angles. [Plan atlas instructions] (`docs/superpowers/plans/2026-12-20-evocative-channels.md:706`) · [Atlas index behavior] (`craft/skills/pujie-sigils/references/style_atlas.md:310`) · [Atlas tag and automation idioms] (`craft/skills/pujie-sigils/references/style_atlas.md:460`)

**F9 · Should-fix · Task 1.6, readers — distinguish the capture check from the other gates.** The ten-face count and Tincture addition are correct at HEAD. Scope “kept with no flag” to the personal-source flag. `SENSOR_*` still lacks an Installation-page word, and text in a carried font still has to pass the served-font check, including lunar text. In the entry routine beside `[person]`, record the existing neutral-sample procedure from the design, including quoted dotted keys and the computed moon’s place outside samples if the patch applies. Also triage grep hits by meaning. The current case-insensitive search matches the `personal_sources` field in `main.rs` and a still-accurate comment in `test-site.mjs`, and the pattern omits `tapAction` and complication slots. [Plan reader search and edits] (`docs/superpowers/plans/2026-12-20-evocative-channels.md:763`) · [Installation-page reader] (`tools/site/src/package.rs:347`) · [Served-font rules] (`tools/site/src/served.rs:305`) · [Entry manifest routine] (`docs/new-entry.md:387`)

**F10 · Should-fix · Tasks 1.6 and 1.7, neighbors and ADR — recheck the record against the merge base.** `ls docs/adr` reads the topic checkout, while `git log main -1` reports one commit from a local ref. The ADR-index script can pass with two files sharing a numeric prefix. Check names against refreshed canonical `main` and in-flight reservations at filing and again after the final rebase. The current `face-packages-off` branch claims 0043, moves certificate code, and retains `faces/<face>/face` with the same `face-check face` and `gap` commands. Preserve that branch’s package and manifest edits. For wheel-architecture, verify the rotation instruction against the resulting source path for `crafting.md`, the Installation page’s reads line, and the renderer handoff. ADR 0031 already puts Morphology in the public repository’s source, outside the rendered entry. Repeat affected checks and review if the reviewed tree changes before merge. [Plan rebase and ADR selection] (`docs/superpowers/plans/2026-12-20-evocative-channels.md:795`) · [ADR-index checker] (`tools/test/test-adr-index.sh:16`) · [Wheel-architecture Task 1.5] (`docs/superpowers/plans/2026-12-16-wheel-architecture.md:341`) · [ADR 0031] (`docs/adr/0031-an-entry-s-morphology-stays-in-its-source-and-no-surface-shows-it.md:35`)

**F11 · Should-fix · Task 1.7, final verification — propagate failures and include the separate check.** Each `|| echo` makes a failed per-face check successful at the shell level. A later successful `bin/check` can leave a zero status for the whole block after a per-face failure. Aggregate and return a nonzero status, or exit at the first failing face. `bin/check` does run `target/bin/site check`, so that design requirement is covered. Add the separate `sh tools/test/course-db.sh` named in the repository instructions. [Plan verification block] (`docs/superpowers/plans/2026-12-20-evocative-channels.md:833`) · [`bin/check`] (`bin/check:45`) · [Repository check instructions] (`AGENTS.md:21`)

**F12 · Minor · Tasks 1.1 and 1.3, expected red output — name the assertion that prints.** The Rust test first panics at the explicit `STEP_PERCENT` assertion and prints its custom message. It never reaches the assertion that dumps `personal_sources`. Task 1.2’s gap test should pass immediately as stated. In the seven proposed Vitest cases, the first position assertion encounters `undefined` at the pin. The later type and name assertions are unreached. State those expected outputs so the implementer can distinguish the intended red from a setup failure. [Rust red step] (`docs/superpowers/plans/2026-12-20-evocative-channels.md:188`) · [Live personal classification] (`tools/check/src/personal.rs:8`) · [Vitest red step] (`docs/superpowers/plans/2026-12-20-evocative-channels.md:376`)

**F13 · Minor · Part 1 completion, publication — say which output changes.** If the renderer patch applies, the next render contains a different `assets/wff_web.js`. The merge and first-circle verification still satisfy the design’s completion requirements. Say that the next canonical publication deploys the new asset. [Plan completion summary] (`docs/superpowers/plans/2026-12-20-evocative-channels.md:124`) · [Asset output] (`tools/site/src/render.rs:4953`) · [Publishing procedure] (`docs/site.md:1872`)

Verdict: approvable after the listed changes.
## The triage

Each finding was checked against the tree before it was decided.

- **F1 (blocking): put to the liaison, and taken another way by its word.**
  The finding is right that building the moon's patch whatever Pujie's
  export proves to be departed from the design's condition (T6), which was
  the approver's. The hand's mail put it to the liaison with three options:
  build it unconditionally; gate it on a probe of Pujie's export by the
  operator's hand; or leave the moon to the first face that binds it. The
  liaison chose the first on 2026-12-20, computing the true new moon and
  tested against a published phase table as F2 asks, and amended the
  design's T6 and its Answered from silence #17 as approver; the moon's
  completion item became that a face reading the format's `MOON_PHASE_*`
  sources passes the keep gate and is drawn from the date on the site. Its
  reason: the format's only moon sources are computed from the date, so the
  patch keeps the renderer true to the format under ADR 0004 whatever the
  export is, costs nothing if Pujie uses a time expression, and keeps the
  first moon face from being held at its keep gate; the condition first set
  cannot be settled from the city, and a probe by the operator's hand would
  gate the build for a fact that no longer changes the work. The design
  carries the amendment, and the plan's "What the plan settles" records it.
- **F2 (blocking): taken.** The mean month misses the day near a new moon by
  up to about fourteen hours. Task 1.3 now finds the true new moon by the
  largest terms of Meeus's series and tests against published 2024 phase
  times, which the build confirms in a published table first. The finding's
  full-moon case is the format's own definition, not an error: the format
  names a phase by its age, and the full moon of 2024-06-22 came 15.5 days
  after its new moon, in the waning band; the tests now say so.
- **F3: taken.** The age is counted in whole milliseconds, so a whole day
  counts exactly; the 27.5-day tie goes to the new moon and is documented;
  cases for the exact day, the rollover, and types 2, 5, and 6 are added; the
  Kiritimati case and its comment are remade.
- **F4 (blocking): taken.** The patch's constants and comments use no
  upper-case word but the three source keys, and the step checks that the
  coverage list's names gain exactly those three, that its elements and
  words do not change, and reads the identifiers it gains.
- **F5: taken.** The fallback that dropped the string's proof is gone; the
  step takes only the new fixture's baselines and stops if an existing one
  changes; the frames tools and Chromium are set up at the task's start.
- **F6: taken.** The task uses a fresh scratch directory, leaves the review's
  clone alone, names its paths in every block, stops at a block's first
  failure, and builds the vendored files from a clean clone with both kept
  patches applied.
- **F7: taken.** The new section is the one home of the judgment and the
  boundary; the toolkit, Step 3, and the atlas point to it; the four guards
  are checked by meaning; the workflow map's build row names the channels
  among the face's notes.
- **F8: taken.** The atlas's note covers every bracketed tag, time tags
  included; the grep is case-insensitive; a turning bezel is drawn in a
  `dynamicElement`; the seasonal plates take sunrise and sunset tags for
  angles and the daylight Boolean for the day-or-night choice.
- **F9: taken.** The face-code text scopes "no flag" to the personal-data
  check and names the gates that stand; the entry routine records the
  sample data's rule beside `[person]`; the reader grep is widened and read
  by meaning.
- **F10: taken.** The ADR's number is read against canonical `main` and the
  numbers changes in flight claim, at filing and after the rebase; a
  duplicate prefix is checked directly; the rebase keeps `face-packages-off`'s
  edits whole and reads Dimension 6's rotation against the wheel-architecture
  tree where it has landed.
- **F11: taken.** The final block stops at its first failure, the per-face
  loop fails the block, and `tools/test/course-db.sh` is added.
- **F12: taken.** Each red step names the assertion or load failure it
  expects.
- **F13: taken.** The part says the next canonical publication deploys the
  new renderer asset, and that completion waits on no publication.
