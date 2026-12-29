# Final report: The page (formulation-insights-shown, part 2)

## Summary

A station's page, a pass's section, a domain's page, and the Wheel's page now
tell the insights whose home they are, in HTML and in the twin. `site check`
holds an insight's texts to the one form both tell alike, and the design system
sets the section and its specimen shows it. No insight record is in the tree,
so no published page gains a section until one lands.

The run started at the `build-from-convoy` continuation
(`superpowers-build-from-convoy`). Requirements, planning, and decomposition
were skipped because their approved artifacts already existed. No plan-review
artifact was given.

| ID | Status |
| --- | --- |
| REQ-001 | covered |
| REQ-002 | covered |
| REQ-003 | covered |
| REQ-004 | covered |

## Outcome

Passed. Both implementation items (tasks 2.1 and 2.2 of the build's convoy) closed
with `gc.outcome=pass`. Code review and gap analysis approve on attempt 2 with
no required finding. Attempt 1 required two repairs: a query in a link to a
page of the site is now refused (`cfc78627`), and a long word now wraps in the
section (`94cc15c3`). Repair status is `not_needed`: the review loop had already
approved before the repair-review step ran.

- Diff base: `5fb8a4660355db9e1db2498ae988144c80c580b3`
- Head: `94cc15c37e7103b450ea581bc3c9732c13058a91` (eleven commits, 12 files,
  clean, detached in the build's worktree, not pushed)
- Canonical `main` at finalize: `ba879dff59dfd03b94c9dd7da9bad034ec84d9ee`,
  past the diff base

Checks run at finalize:

| Check | Result |
| --- | --- |
| `pool-cargo test -p site --no-fail-fast` on the head | 568 passed, 0 failed |
| The same on a temporary merge of the head into `main` | 569 passed, 0 failed |
| `git merge-tree --write-tree main HEAD` | no conflict |
| `git diff --check` over the change | clean |
| Added lines and commit messages, searched for host paths, work-store ids, and private names | no match |

Reported by the review lanes on the same head and not rerun here: the pinned
Chromium suite `tools/frames/test-site.mjs` (940 assertions), and two renders of
each fixture compared alike.

Publish authorization: `push=true`, `open_pr=true`.

Next action: the publish step proposes the head as a Radicle patch. The full
`bin/check` runs once, on the patch head that will merge.

## Artifacts

All are in the build's artifact directory, outside this repository.

- Requirements: `requirements.md`
- Plan: `implementation-plan.md`
- Plan review: none
- Decomposition: `tasks.md`
- Implementation convoy: the build's convoy of two tasks
- Implementation evidence: `implementation-summary.md`, `item-2.1-summary.md`,
  `item-2.2-summary.md`
- Code review: `implementation-review-report.md`
- Gap analysis: `gap-analysis-report.md`
- Review fixes: `review-fix-summary.attempt-1.md` (the repairs),
  `review-fix-summary.md` (attempt 2, no-op)
- Finalize test logs: `finalize-test-head.log`, `finalize-test-merged.log`

## Remaining Risks

- The whole of `bin/check` has not been run on this change. The merged-tree run
  above covers the `site` tests only.
- The head is on no branch. Publish needs a local branch at it before pushing.
- The merged-tree result holds for `main` at `ba879dff`. Check again if `main`
  moves before the merge.
- Strong emphasis is accepted as a kind of emphasis. The spec
  (`docs/superpowers/specs/2026-12-23-formulation-insights-shown-design.md` at
  commit `d28b90a2be73`, section 2.2) says "emphasis" and does not name it.
- No real insight record has been rendered; every case is a made-up fixture.
