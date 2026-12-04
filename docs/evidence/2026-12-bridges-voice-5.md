# Evidence: the entry (bridges-voice), Part 2

## Summary

The continuation of the build started from the implementation convoy, which
already existed. The upstream stages for requirements, plan, and decomposition
were therefore skipped, because their approved artifacts already existed:
`requirements.md`, `implementation-plan.md`, and `tasks.md`. No plan-review
artifact exists for this run; none was required by the entrypoint.

The convoy's six tasks (T2.1 to T2.6) all closed, each drained separately
through the implementer. The stack that results is seven commits,
`7f9a73d..5283f2f`, in the implementation worktree, which is clean at
`5283f2f5d6602131153f1cb27efe90b80d422501` and has no branch checked out
(detached head). Its 24 files change by 1,018 insertions and 1,073 deletions.

What the stack does: an entry's page, its twin, its feed item, and its search
record take the order of the entry's files, from what can be checked to what
was observed (Function and role, the Song where there is one, Operational
synthesis, Formulation, Morphology, Reflections, Field notes), each section
open under its heading and anchor. It removes the Provenance disclosure, the
folds over the Morphology's lists, the Song's closed lyrics, and the script
that opened a disclosure for a link, so that no page renders a `<details>`
element. The check reads a Song's title and credit and passes its lyrics as
verse, unread. The decision is recorded in a new ADR beside the ones it
supersedes in part, and in the site reference, the design documents, and the
specimen.

## Outcome

Status: approved.

- **Entrypoint:** the build from the existing implementation convoy.
- **Implementation:** six of six tasks closed; the convoy auto-closed with all
  children closed. No implementation drain failed. Per-task summaries, red and
  green logs, and spec-compliance, code-quality, and task-review reports exist
  for T2.1 through T2.6.
- **Review verdict:** approved. The implementation review's attempt 2 and the
  gap analysis's attempt 2 both approve `7f9a73d..5283f2f`, with no open
  critical, important, or minor finding. Attempt 1 of each iterated on one
  required finding, a heading left out of view when an address was opened
  while the fonts arrived late (CR-001, GAP-001), and one optional comment fix
  (CR-002). The repair is `5283f2f`: every font face uses
  `font-display: optional`, the page head preloads the five Latin files, and
  the browser test waits for fonts and a stable position. Attempt 2 of the
  review-fix lane was a no-op pass over both approvals.
- **Repair status:** not needed; the review is approved.
- **Coverage:** every requirement (R1 to R11), every task (T2.1 to T2.6), and
  every review finding (CR-001, CR-002, GAP-001) is covered.
- **Drift:** none found. The approved requirements, plan, and decomposition
  match the ones the review reports cite. One departure from the plan is
  recorded and accepted by the review: `Links::close` is kept with
  `Links::within`, because apart sentences still customize their link targets
  and now inherit and return the page's first-use state.
- **Verification:** `bin/check`, run from the implementation worktree at
  `5283f2f`: exit 0, ending `bin/check: everything passes`, with no `FAIL`
  line in its log. Its checks are formatting, Clippy, the Rust tests, the shell
  tests, the ADR index, tokens, source check, icons, deterministic renders, and
  the site and proof-page browser suites. The worktree had no uncommitted
  change before or after the run.
- **Delivery:** the repository's delivery is a Radicle patch to `main` of
  `rad:z3qzBQqJpzAQnQ1NRfUXxUT7eXNb6`. The patch is opened from `5283f2f`,
  rebased on the current `main` if `main` has moved since `7f9a73d`. The change
  reaches escapewheel.org only when `target/bin/site publish` runs from the
  seed's canonical `main`, after the patch is merged.

## Remaining Risks

- **Not yet delivered when this was written.** The stack's value reaches the
  site only through a merged Radicle patch and a later `target/bin/site
  publish`. If `main` has moved since `7f9a73d`, the rebase may conflict in
  `tools/site/tests/render.rs`, `docs/site.md`, or the ADR index.
- **Font strategy tradeoff.** With `font-display: optional`, a font that arrives
  too late can leave that page in fallback type for that view. This favors
  stable fragment navigation with script off, and it is documented in the
  design notes; the review found it acceptable.
- **Saved stills predate the font repair.** The screenshots the review read
  were taken before `5283f2f`. The repaired layout is verified by the browser
  suite (42 fragment arrivals, script off and on, at 1280 and 390 px, and at
  390 px with font responses delayed), not by regenerated stills.
- **Flake seen once.** An earlier run of the whole check (in the repair lane)
  failed once in the sitting test, and a gap-analysis run stopped on an
  artifact copy to `target/bin/site` while another check ran in the same
  worktree. Both were contention between concurrent runs, not code faults;
  later runs passed with no change to the source.
- **Private detail.** The review observed none in the diff or the commit
  messages. The repository and its history are public, so the patch's
  description keeps to that.

## Rollback

The change is seven commits, `2a435d3`, `3a71726`, `c63d748`, `d5b7445`,
`d3a1f44`, `08fba44`, and `5283f2f`, on top of `7f9a73d`. Reverting them
restores the prior page order, the disclosures, and the script; the site
changes only on a later `target/bin/site publish`.
