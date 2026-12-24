# Final report: bridges-structure, Part 4 (the face at its own address)

## Summary

Entrypoint: `superpowers-build-from-convoy`, started from an implementation
convoy that already existed. The run began at the convoy's drain. The stages
upstream of it were skipped because their approved artifacts were already in
place: requirements, the implementation plan, and the decomposition into
tasks. No plan-review artifact exists for this run, and none was needed.

The convoy's four tasks (4.1 to 4.4) all closed `gc.outcome=pass`. They left a
linear chain of four commits on the base `f37eb74`: `ee11d21`, `fd53a9a`,
`78756b6` and `328622d`, tip `328622d`. The chain changes 16 files, 658
insertions and 30 deletions. It gives each kept face a page of its own at
`/faces/<face>/`, a Full screen key and a hold on the screen's sleep, a theme
applied by its class, a contrast pair that can hold in one theme, and an
amended ADR 0004 with its documents and specimen.

## Outcome

Status: approved. `gc.outcome=pass`.

- **Requirements.** All eight are covered, each pinned by a Rust test, a
  browser test or a check that `bin/check` runs (the table below and the two
  review reports).
- **Implementation drain.** The convoy's drain closed `pass`, and each of the
  four item roots closed `pass`. No drain failed.
- **Review.** The implementation review and the gap-analysis review both
  approved, with no Critical, no Important and no required finding. The fix
  lane ran once as a no-op, since nothing required repair, and made no commit.
  `gc.build.repair_status` is `not_needed`.
- **Fresh verification, in this lane.** `bin/check` was run again at the tip
  `328622d`, in the worktree of the last task, a clean tree, in this session.
  It ended "bin/check: everything passes", exit 0, with 231 `ok` lines and no
  `FAIL`.
- **Merge readiness.** `main` and `rad/main` have moved from `f37eb74` to
  `63e18b4`. A dry-run `git merge-tree` of `328622d` onto `rad/main` produced a
  tree with no conflict. `bin/check` was not run on that merged result; it
  belongs to the delivery's rebase (see Next action).
- **Publish authorization.** `push=true` and `open_pr=true` on the workflow
  root. The publish stage may proceed.

| ID | Status |
| --- | --- |
| 1 | covered |
| 2 | covered |
| 3 | covered |
| 4 | covered |
| 5 | covered |
| 6 | covered |
| 7 | covered |
| 8 | covered |

Next action: the publish stage rebases the chain onto `rad/main` and runs
`bin/check` again before the patch lands, as Task 4.4's closing step says. It
then delivers the change as a Radicle patch to `main`. What the change alters
on the site reaches escapewheel.org only when `target/bin/site publish` runs
from the seed's canonical `main`.

## Artifacts

All sit in the build's worktree.

- Requirements: `requirements.md`.
- Plan: `implementation-plan.md`. The approved plan it comes from is Part 4 of
  `docs/superpowers/plans/2026-12-02-bridges-structure.md` at commit `fe313b54bcf9` in the repository.
- Plan review: none.
- Decomposition: `tasks.md`.
- Implementation convoy: four members, one for each of Tasks 4.1, 4.2, 4.3 and
  4.4.
- Implementation evidence: `implementation-summary.md`, an index of the four
  task summaries, each with its spec-compliance review, spec fix, code-quality
  review and task review summary.
- Review: `code-review-context.md`, `implementation-review-report.md`
  (approve), `gap-analysis-report.md` (approve), `review-fix-summary.md`
  (no-op, approved).
- Code: the four-commit chain, tip `328622d`, in the worktree of Task 4.4. The
  branch `bridges-4-face` still points at `ee11d21`, so the chain is to be
  taken by its tip hash, not by that branch's name.

## Remaining Risks

None blocks the merge. They are kept here so the next stage and the operator
can see them.

1. **Rebase not yet verified.** The chain sits on `f37eb74`; `rad/main` is at
   `63e18b4`. Both `README.md` and `tools/site/tests/render.rs` changed on
   both sides. The dry-run merge shows no conflict, but `bin/check` has not
   run on the rebased result. After the rebase, `tools/test/test-adr-index.sh`
   will also check ADR 0009's row, which is "Accepted" in both places.
2. **The by-hand device check is not done.** A face's address opened
   full-screen on a phone and a tablet and left past the device's sleep, with
   what was seen written on the part's record, completes Part 4. It follows
   publishing. Headless Chromium covers full-screen and the wake lock only
   with stubs.
3. **Line height of the face's page.** The line's height is a fixed estimate
   (`design/components/89-alone.css:7`), so a line that wraps can make the page
   scroll in a window both narrow and short (about 480 × 520 or smaller).
   Minor.
4. **`og:description` on the face's page** is the page's own description, not
   the entry's; requirement 3's wording supports either reading. The operator
   may want the entry's. Minor.
5. **ADR 0004's README row** does not carry the amendment's date in its Date
   column. Both review lanes judged this correct, by the README's definition of
   the column and the rows of ADRs 0002, 0003 and 0005. It departs from the
   plan's literal wording. Minor.
6. **Carried Minor findings, none applied:** the "N pairs pass in every theme"
   message of `tools/tokens`; a line in `design/README.md` on the theme class's
   root; the face path written by hand near `render.rs:3610`; `face.html`
   repeating `page.html`'s head without a comment; the header comment and the
   unguarded click at `tools/frames/test-site.mjs`; no test of the refused
   paths of `site/alone.js`; and the British "colour" at
   `tools/tokens/src/lib.rs:374`, which is older than this change.
