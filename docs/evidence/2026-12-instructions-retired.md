# instructions-retired

## Summary

The change retires the cognitive instructions from the public entry source
and the craft. The build picked up at convoy validation after requirements
and implementation planning had been approved and the work had been broken
into three tasks. The build received no standalone plan-review artifact.
The planning records are `requirements.md`, `implementation-plan.md`, and
`tasks.md`.

## Outcome

All three implementation tasks passed when their separate sessions drained.
The original convoy ran from `bba3cf5a694ee67b55a1ddc883ff24303c8666b1` to
`c6878778ad82e6dc001e0be8636488c44a8ffdf0`. The task results are recorded in
`implementation-summary.md`.

The first review required changes after `main` moved. The repair removed the
retired Sinew instructions and reconciled the Field Notes close checks,
glossary ignore support, formulation-insights route, and maintained guidance
with `main`. On the second attempt, both reviewers approved commit
`f6de3da03c9bc32a1d2f41b82aab3649d885c022`, tree
`80f579be4e1ff0977edeb5f3d85b519dcfa14712`, with no required findings.
The subsequent repair-review stage recorded `not_needed`.
The reviews and repair are recorded in
`implementation-review-report.attempt-1.md`,
`review-fix-summary.attempt-1.md`,
`implementation-review-report.attempt-2.md`, and
`gap-analysis-report.attempt-2.md`.

## Verification

Finalization verified that the convoy worktrees were clean, the reconciled
head descended from the original convoy, and the reviewed base
`216a4bc9874103adefd60c74b2ddd54f850d8114` matched both the local `rad/main`
ref and the configured Radicle remote. `git diff --check` passed. The delta
deletes 22 retired instruction files, removes 19 retired date lines, and
preserves the face and song files. The saved three-commit replay at
`6345686c1391a1bf9c8efd3b66cecd449ab11aef` matches the approved tree.

On the approved commit, fresh runs of `bin/check` and
`sh tools/test/course-db.sh` each exited 0 under the build host's shared
lock. Finalization recorded the revision and the two check logs in
`revision`, `full-check.log`, and `course-db.log`. The final review
confirmed coverage of all three requirements.

## Artifacts

| Artifact | File |
| --- | --- |
| Requirements | `requirements.md` |
| Approved implementation plan | `implementation-plan.md` |
| Standalone plan review | No file supplied |
| Decomposition | `tasks.md` |
| Implementation drain and per-task evidence | `implementation-summary.md` |
| Independent implementation review | `implementation-review-report.attempt-2.md` |
| Independent gap analysis | `gap-analysis-report.attempt-2.md` |
| Review repair and its approval | `review-fix-summary.attempt-1.md`, `review-fix-summary.attempt-2.md` |

## Remaining risks

The publish helper's linear replay drops the reconciliation merges. A fresh
three-way replay of the first convoy commit onto the reviewed base reproduced
the conflict in `tools/test/test-take-entry.sh`. Delivery can use the verified
replay above while preserving the convoy ancestry. If that replay cannot be
used, delivery is blocked by the conflict. If the base advances, repeat drift
and verification checks before delivery. The sole informational review finding
was a minor repetition in `docs/new-entry.md`. The repair and subsequent
review are recorded in `review-fix-summary.attempt-1.md` and
`implementation-review-report.attempt-2.md`.

## Publish authorization and release order

The launch authorized pushing and proposing one Radicle patch. Merge remains
pending the Mayor's confirmation that the crafting circle has closed and
the companion patch is ready. Merge the public patch first and the companion
patch in the same window, before the next circle opening. The finalization
covered implementation and review. [Implementation and release order](../superpowers/plans/2026-12-16-instructions-retired.md#merge-and-release-order).
