# Evidence: the agents' record (bridges-structure, Part 1)

## Summary

The build continuation `superpowers-build-from-convoy` carried an existing
implementation convoy to a reviewed result. The convoy held two tasks, and
both are closed:

- Task 1.1, "the twin holds every section": commit `ef342c8` adds
  `an_entrys_twin_holds_every_section_it_holds` to
  `tools/site/tests/render.rs`.
- Task 1.2, "the record": commit `892e1e7` adds ADR 0009,
  `docs/adr/0009-agents-are-first-class-visitors-and-the-site-serves-them-at-full-depth.md`,
  and its row at the top of the README's index.

The change is three files, 95 insertions, no deletions. No production source
and no page changes.

**Entrypoint.** The run started at `build-from-convoy`, with the convoy
already built. The upstream stages of the full build were skipped because
their approved artifacts already existed: requirements, the implementation
plan, and the decomposition (`tasks.md`). Convoy creation was skipped too,
since the convoy already stood. No plan review was provided, so the
plan-review path is empty.

## Outcome

**Approved.** Every condition for a passing terminal outcome holds:

- Requirements, plan, and decomposition artifacts exist on disk, and their
  hashes match those recorded by the reviewers.
- Implementation evidence is present: the implementation summary for Task 1.2
  and the earlier Task 1.1 summaries are on disk, and the convoy is closed
  with both members closed. Its drain bead records the one row of the second
  drain as succeeded. No drain failed.
- Review verdict: **approved** by both lanes, `request-code-review` and
  `gap-analysis-review`, with no Critical or Important finding. The
  `process-code-review` lane recorded its code-review status as approved at
  2026-12-03T01:15:52Z, as a no-op pass (no code was edited).
- Repair status: `not_needed`, recorded by the repair-review stage.
- Publish authorization: the workflow's variables are `push=true` and
  `open_pr=true`. This stage publishes nothing.

| ID | Status |
| --- | --- |
| REQ-1 | covered |
| REQ-2 | covered |
| REQ-3 | covered |

- REQ-1, the ADR by ADR 0001's form: covered by `892e1e7`. It names the
  decision as the operator's with their reason, and gives the rule, the
  scope, and the consequence.
- REQ-2, the README's index row: covered by `892e1e7`.
- REQ-3, the test that an entry's twin holds every section under its label as
  a heading with every line of its text: covered by `ef342c8`.

## Artifacts

The build's own files, none of them committed:

- requirements: `requirements.md`
- plan: `implementation-plan.md`
- plan review: not provided
- decomposition: `tasks.md`
- implementation summaries: one for Task 1.2 and one for Task 1.1
- review lanes that ran: `request-code-review`
  (`implementation-review-report.md`), `gap-analysis-review`
  (`gap-analysis-report.md`), and `process-code-review`
  (`review-fix-summary.md`); per task, a spec-compliance review and a
  code-quality review
- code-review context: `code-review-context.md`
- the final report

Code state. Review range `f37eb74..892e1e7`. The commits are held by a ref of
the build under `refs/weforge/committed/` at
`892e1e7aa22de5e13d7b2cac085897e9c340201f` and by the branch
`bridges-1-record` (`ef342c8`, Task 1.1's commit, which `892e1e7` stacks on).
The Task 1.2 worktree is clean at `892e1e7`. At the time of the final report
nothing was pushed and no patch was open.

Proof recorded:

- `cargo test -p site --test render an_entrys_twin_holds_every_section_it_holds`:
  1 passed, 0 failed (run by both reviewers).
- `bin/check` at `892e1e7`: exit 0, ending `bin/check: everything passes`, as
  run by the implementer of each task and by both reviewers.
- Task 1.1's test fails when the twin drops a section, as demonstrated once
  and then restored.
- Finalize re-verification, run fresh in the Task 1.2 worktree at
  `892e1e7aa22de5e13d7b2cac085897e9c340201f` with a clean tree: `bin/check`
  exit 0, ending `bin/check: everything passes`, with
  `an_entrys_twin_holds_every_section_it_holds ... ok` in the run.

## Remaining Risks

- **ADR number.** `rad/main` ends at ADR 0008 today, and no other branch
  commits a 0009. If another part lands first, the delivery step rebases onto
  `rad/main` and renumbers the file, its title line, and its README row. Task
  1.2's Decision 4 provides for it.
- **Test strength (Minor, non-blocking, left as written).** The test checks
  that each heading and each line of a section's text are in the twin, but not
  that the lines sit under their own heading. A later renderer change that
  moved one section's text under another's heading would pass it. The
  reviewer proposed a slice from the heading to the next `\n## `, and the
  review-fix lane left it as a possible later tightening.
- **Three optional prose points** from Task 1.2's task review were left as
  written.
- **Nothing is delivered.** No patch exists. The change reaches `main` of
  `rad:z3qzBQqJpzAQnQ1NRfUXxUT7eXNb6` only when a Radicle patch is opened and
  merged by the radicle skill, and reaches escapewheel.org only when
  `target/bin/site publish` runs from the seed's canonical `main`. This change
  alters no page, so the second has no visible effect.

Next action: the publish step opens a Radicle patch for `f37eb74..892e1e7`
(`push=true`, `open_pr=true`), rebasing and renumbering ADR 0009 first if
`rad/main` has moved to include a 0009.
