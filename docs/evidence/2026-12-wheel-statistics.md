# Final Report: the colophon's sentence (Wheel statistics, Part 1)

Change: `wheel-statistics`.

## Summary

The run started at the `build-from-convoy` entrypoint
(`superpowers-build-from-convoy`) with an existing implementation convoy. The
requirements, plan, and decomposition were already approved, so the
requirements, plan, plan-review, and decomposition stages were skipped. The
convoy held one task, Task 1.1, "the sentence leaves the colophon". It was
implemented, reviewed twice, and approved with no required findings.

Commit `20c18b16bd399822c11a803611106a9c83ecd561` ("Take the sentence on
hosts, cookies, and analytics out of the colophon") sits on base `6cc145b2`.
It changes two files:

- `site/copy/colophon.md`: the sentence "The site loads nothing from another
  host, sets no cookies, and runs no analytics." is removed whole, and the
  font-license sentence stands as the paragraph, rewrapped. Nothing replaces
  it.
- `docs/site.md`: one paragraph is added at the end of "The colophon". It
  gives the date of the operator's approval (12 December 2026, 07:51Z) and the
  reason for the removal, and it names the design by its path. It says that
  the decision records are amended in part 4, with ADR 0026.

## Outcome

Status: approved.

| ID | Status | Evidence |
| --- | --- | --- |
| 1 | covered | The diff removes the second sentence whole from `site/copy/colophon.md`. |
| 2 | covered | `docs/site.md:965` records the removal with its date and reason. |

- Review verdict: approved, by both lanes (the implementation review and the
  gap analysis). The review-fix pass was a no-op, and the repair status is
  `not_needed`.
- Implementation drain: the convoy's drain passed (1 of 1 item roots passed).
- Verification run again at finalization, in the task worktree: the working
  tree is clean and its HEAD is `20c18b16`. `git diff --check 6cc145b2 HEAD`
  exits 0. `grep -rn 'runs no analytics' site tools` prints nothing (exit 1).
  The diff holds exactly the two files above and the changes described.
- Verification recorded by the implementation and review lanes, not run again
  at finalization: `cargo test -p site` passes; `target/bin/site check`
  reports 17 entries with every rule holding; the full `bin/check` ends with
  `bin/check: everything passes` (exit 0).
- Publish authorization: the run's variables are `push=true` and
  `open_pr=true`. The repository's delivery is a Radicle patch to `main` of
  `rad:z3qzBQqJpzAQnQ1NRfUXxUT7eXNb6`, by the radicle skill. At finalization
  the commit was not yet pushed or opened as a patch. No merge was authorized
  there.
- Next action: the publish step opens the Radicle patch for `20c18b16`. After
  the patch is merged, deploy step D1 runs `target/bin/site publish` from the
  seed's canonical `main`, which carries the change to escapewheel.org.

## Artifacts

The build's own files, kept outside the delivered tree: `requirements.md`,
`implementation-plan.md`, `tasks.md`, `implementation-summary.md`, the task
review summary, `code-review-context.md`, `implementation-review-report.md`,
`gap-analysis-report.md`, `review-fix-summary.md`, and the final report. The
plan review is none, since the plan was approved before the run.

## Remaining Risks

- The commit existed only in the task worktree. Until the patch is opened and
  merged, the change reaches neither `main` nor the site.
- The full `bin/check` run was made without the heavy-run lock, by the
  Mayor's word, as a systemd user unit. Two earlier attempts were cut off for
  causes outside the change: one when the Mayor ended the locked run, and one
  at `python3: command not found` because the unit's PATH was thin. The last
  run passed. Finalization did not run `bin/check` again.
- The colophon's sentence is gone while the Statistics page does not yet
  exist. That is as the plan orders it: the later parts add the counting and
  the page, and part 4 amends ADR 0012's neighbors and adds ADR 0026.
- No drift from the approved artifacts and no open ambiguity were found.

## Rollback

Revert the commit `20c18b16`, which restores the colophon's sentence and
removes the paragraph added to `docs/site.md`.
