# Final report: Approaches (bridges-structure part 5)

## Summary

The workflow `superpowers-build-from-convoy` built Part 5 of the
bridges-structure plan: a short page, Approaches, at `/approaches/`. It
carries the spec's draft copy with its one guarded quotation, then every kept
face's own address in the Wheel's order, and the door's line of links now
leads to it.

**Entrypoint.** The run started from an existing implementation convoy,
through `superpowers-build-from-convoy`. The requirements, the approved plan,
and the task decomposition already existed as approved artifacts, and the
convoy's three tasks were drained by the implementation formulas. So the run
did not write requirements, plan, or decomposition, and it did not run a plan
review (`plan_review_path` is empty; none was available). Its own stages were:
validate the convoy, the Superpowers code review (implementation review and
gap analysis, both approved on attempt 1), the repair stage, and this
finalize.

**Range.** Branch `bridges-5-approaches`, `e002107..5f8f67a`, three commits:
`7db5eda`, `9915821`, `5f8f67a`. 14 files changed, 499 insertions and 33
deletions. The branch is not pushed or delivered as a patch yet.

## Outcome

**Approved.** All the conditions for a passing finalize hold:

- Every prerequisite artifact exists (listed under Artifacts).
- The implementation drain succeeded: all three items closed with a passing
  outcome, and no implementation-drain failure outcome is set.
- Review verdict: approved, by both lanes, with no Required finding. The
  review-fix pass was a no-op, with nothing to fix.
- The repair status is `not_needed`.
- Requirements 1 to 6 and Tasks 5.1 to 5.3 are all covered.

**Verification run by this lane**, in the worktree that holds the branch,
HEAD `5f8f67a9e1015a4dfe4649ebede74c47ae702200`, a clean tree (no uncommitted
change): `bin/check` exited 0 and ended "bin/check: everything passes", with
345 Rust tests passed and none failed, and no `FAILED`, `not ok` or `panicked`
line. Among its output:

- `the_approaches_copy_holds_the_sentence_checked ... ok`;
- `approaches_has_a_twin_and_is_listed`, `approaches_names_no_maker`,
  `approaches_lists_every_face_by_its_own_address`, and
  `approaches_takes_a_new_entry_unasked_and_heads_a_chords_face_as_installation_does`,
  all `ok`;
- the browser tests, which read the door's two links in order, `/approaches/`
  fitting at 360 px, and the 12 face links each answering 200;
- `site check: 12 entries, every rule holds`.

Two earlier runs of this lane's `bin/check` were cut short when the session
was restarted, and the browser closed under them ("Target page, context or
browser has been closed"). Neither was a test failure. The third ran as its
own service, apart from the session, and completed.

**Coverage.**

| id | status |
| --- | --- |
| REQ-1 | covered |
| REQ-2 | covered |
| REQ-3 | covered |
| REQ-4 | covered |
| REQ-5 | covered |
| REQ-6 | covered |
| TASK-5.1 | covered |
| TASK-5.2 | covered |
| TASK-5.3 | covered |
| M1 | deferred |
| M2 | deferred |
| M3 | deferred |
| M4 | deferred |
| G1 | deferred |

The deferred items, with their reasons:

- M1: optional Minor finding of the implementation review (the quotation
  guard compares words, not markup); left to the operator.
- M2: optional Minor finding (the 390 px sweep omits `/approaches/`, which the
  new block checks at 360 px); left to the operator.
- M3: optional Minor finding (the kept-faces filter is written twice more);
  left to the operator.
- M4: optional Minor finding (no test renders an empty face list); left to the
  operator.
- G1: advisory finding of the gap analysis (`design/README.md` does not name
  `88-approaches.css`); outside the approved requirements; left to the
  operator.

**Publish authorization.** The workflow's variables set `push=true` and
`open_pr=true`, so publishing is authorized. This stage published nothing. The
delivery is a Radicle patch to `main` of the project's repository, by the
project's own instructions. The publish stage and the delivery that follows
belong to later steps.

**Next action.** The publish step runs, then the patch is carried through
rebase, review and merge. What the page changes on the site reaches
escapewheel.org only when `target/bin/site publish` runs from the seed's
canonical `main`.

## Artifacts

All files are in the build's worktree.

- Requirements: `requirements.md`.
- Plan: `implementation-plan.md` (the approved plan itself is
  `docs/superpowers/plans/2026-12-02-bridges-structure.md` at commit `fe313b54bcf9`, Part 5).
- Plan review: none available.
- Decomposition: `tasks.md`.
- Implementation convoy: the convoy the run started from.
- Implementation evidence: `implementation-summary.md`; one implementation
  summary for each of the three tasks; the implementer's `bin/check` log;
  per-task spec-compliance and code-quality reviews and review summaries
  (`spec-compliance-*`, `code-quality-review-*`, `task-review-summary-*`).
- Review: `implementation-review-report.md` (approved),
  `gap-analysis-report.md` (approved), `review-fix-summary.md` (no-op),
  `code-review-context.md`.
- This report: `final-report.md`.

## Remaining Risks

None blocks. Each is left for the operator or a later step.

- **Rebase before the patch lands.** The default branch has moved past the
  diff base (Part 2 landed). `git merge-tree` shows one additive conflict, in
  `tools/frames/test-site.mjs` (the header comment and one adjacent block);
  both sides are kept. This lane did not rebase. After it, a fresh
  `bin/check` must pass.
- **After `site publish`.** Open the quotation's link and the Prayer Wheel
  link by hand on the live page, and write the result on the part's bead.
  `bin/check` does not fetch them.
- **Deferred, optional findings** (none is Required): M1 to M4 and G1, as
  listed under Coverage.
- **Browser tests are sensitive to restarts.** A session restart during
  `bin/check` closes the browser under the test, which reads as a crash and
  not as a failure. A rerun apart from the session is the remedy.
