# Final report: the Wheel's map and its domain pages

## Summary

The run started at the `build-from-convoy` continuation entrypoint
(`superpowers-build-from-convoy`) with the implementation convoy
already in place. The requirements, the plan and the decomposition were
approved artifacts that existed before the run, so the stages upstream of the
convoy (requirements, plan, plan review, decomposition and convoy creation) did
not run. The run drained the convoy's five tasks (2.1 to 2.5) under the
separate drain policy, reviewed the result, and repaired it through three
review attempts until both review lanes approved.

The approved result is the integration candidate
`addd37f9d0e6d12d64cec3a02f08c6ae75de51a4`: the seven convoy commits replayed
onto `main` at `e85c96dbd5b8916943d6c8ea3db80675dacd0bd9`, reachable at
`refs/weforge/integration/wheel-page-attempt-2`. Its tree is
`ee2fa5f5816443b4ef7fc068d0f3496622e2864f`.

## Outcome

**Approved, with a delivery condition.** All six requirements are covered, the
review verdict is approved, `gc.build.repair_status` is `not_needed`, and every
implementation item closed with `gc.outcome=pass`.

| ID | Status |
| --- | --- |
| 1 | covered |
| 2 | covered |
| 3 | covered |
| 4 | covered |
| 5 | covered |
| 6 | covered |

Checks this lane ran against the candidate, not only relied upon:

- The candidate's integration worktree is at `addd37f9` and clean.
- `main` is still `e85c96db`, the tip both reviewers used.
  `git merge-tree --write-tree main refs/weforge/integration/wheel-page-attempt-2`
  exited 0 and gave tree `ee2fa5f5816443b4ef7fc068d0f3496622e2864f`, the tree
  both reviewers reported.
- `git diff --check main HEAD` exited 0 on the candidate.
- `sh tools/test/test-adr-index.sh` passed ("all ok") on the candidate.
- The artifact hashes this report cites match the files on disk.

Evidence this lane read and did not rerun: the integration full-check log
`record-check-integration-attempt-2.log` ends `bin/check: everything passes`
with `exit=0` on the candidate. It covers the Rust tests, token contrast and
ADR checks, the browser layout matrix at 390 px and 1280 px in light and dark,
and the proof page. The two review lanes read the same log.

Delivery condition, from the reviews: delivery must use the candidate's tree or
reproduce it. The convoy member commits still precede the integration, so a
fresh replay needs the `&#47;` decoding edit in `unescaped`
(`tools/site/src/render.rs`) as well as the three conflict resolutions in
`README.md`, `tools/site/src/render.rs` and `tools/site/tests/render.rs`,
recorded in `review-fix-summary.attempt-2.md`. If `main` moves, run the
merge-tree check again first.

## Artifacts

- Requirements: `requirements.md`
- Plan: `implementation-plan.md` (the approved plan's Part 2; no plan-review
  artifact was recorded for this run)
- Decomposition: `tasks.md`
- Implementation convoy: evidence index `implementation-summary.md`
  and per-task `implementation-summary-2.1.md` to `implementation-summary-2.5.md`
- Review context: `code-review-context.md`
- Implementation review (approved, attempt 3): `implementation-review-report.md`
- Gap analysis (approved, attempt 3): `gap-analysis-report.md`
- Review fix summary (attempt 3, no-op pass): `review-fix-summary.md`
- Full check on the candidate: `record-check-integration-attempt-2.log`
- Screenshot pack for the patch's review (28 route, width and theme
  combinations): `screenshots-2.5/`
- Integration candidate: `refs/weforge/integration/wheel-page-attempt-2` at
  `addd37f9d0e6d12d64cec3a02f08c6ae75de51a4`

## Remaining Risks

- **Delivery replay.** The convoy commits alone do not reproduce the approved
  tree. Publishing them without the integration's resolutions would fail to
  merge or drop `main`'s cognitive-instructions behavior. The candidate is the
  safe source.
- **`main` may advance** before delivery. The merge-tree check passes today only
  for `main` at `e85c96db`.
- **This lane did not rerun the full `bin/check`.** It relied on the recorded
  exit-0 run of the same tree, which two reviewers also read, and reran the
  cheaper checks listed above.
- **Optional, not required:** the Wheel search snippet reads "Standing at ·".
  The review lanes found it to be the tested behavior and left it as designed.
- **Publication to the site is separate.** A merged patch changes the site only
  when `target/bin/site publish` runs from the seed's canonical `main`.

## Publish Authorization

The workflow variables set `push=true` and `open_pr=true`, so publication is
authorized by the run. This repository delivers by Radicle patch to `main` of
`rad:z3qzBQqJpzAQnQ1NRfUXxUT7eXNb6` (see `AGENTS.md`), not by a GitHub pull
request. The publish step carries the candidate through that route.

## Next Action

Publish from the integration candidate `addd37f9` by a Radicle patch to `main`,
after the merge-tree check against the then-current `main`. Merging the patch
completes the change. A change to `craft/` is not part of this diff, so the
craft's merge-hours rule does not apply. Putting the change on escapewheel.org
is a separate `target/bin/site publish` from the seed's canonical `main`.
