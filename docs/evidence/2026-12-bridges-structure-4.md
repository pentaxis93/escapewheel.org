# Final report: the entry (bridges-structure, Part 3)

## Summary

Every entry's page now leads with the experience: the head with the working's
statement, the face, Field notes, and Function and role, then one closed
`<details class="provenance">` that holds the sections on how the working came
to its form. The markdown twin and the feed take the same order, whole and
open. ADR 0010 records the decision, and the reference, the routine, and the
site's design are brought into line.

The work is a stack of six commits (Tasks 3.1 to 3.6) on top of the base
`f37eb74`, ending at `5ee687e`, in 14 files (1051 insertions, 59 deletions).

The build continued from the existing implementation convoy. The
requirements, the plan, and the decomposition already existed as approved
artifacts, so the stages that produce them were skipped. No plan review was
provided, and the approved plan stands as the plan.

## Outcome

**Pass.** All prerequisites hold:

- All prerequisite artifacts exist (below).
- The implementation drain of the convoy closed passing, with its three
  manifest rows each `succeeded` and each item root closed passing. Tasks 3.1
  to 3.3 have their own per-task summaries and reviews, and their commits are
  in the stack.
- Review verdict: **approved**. The implementation review and the
  gap-analysis review each approved at attempt 1 with no Critical or Important
  finding. The review-fix lane made no code change.
- Repair status: `not_needed`.
- Verification run by the final lane on 2026-12-03, in the implementation
  worktree (HEAD `5ee687e97cdd989239d8c16e877e3793e5706de5`, clean tree):
  `bin/check` exited 0 and its last line was `bin/check: everything passes`.
  No line of its log matches `not ok`, `FAILED`, or `panicked`. Two reviewers
  had run the same check at the same tip with the same result.

Publish authorization: the workflow's variables set `push=true` and
`open_pr=true`. In this repository delivery is a Radicle patch to `main`, by
the radicle skill, and it is the publish step's. Nothing was pushed or opened
by the final lane.

Next action: the publish step. It must do the three things below before the
patch lands, each carried from the reviews.

1. **Move the branch to the tip.** `bridges-3-entry` resolves to `ea0bebc`
   (Task 3.1), while the tip `5ee687e` is detached in the implementation
   worktree. Push `5ee687e`, or move the branch there first, or the patch
   carries Task 3.1 alone (gap-analysis N1).
2. **Rebase onto `rad/main`, then run `bin/check` again.** ADR 0010 links ADR
   0009, which is not at the stack's base but is on `main` (`e002107`). The
   README's ADR index will conflict there, and its 0010 row must sit above
   0009's (review M4, gap-analysis N2; plan Decision 4 and Task 0.1, Step 3).
3. **Rerun Task 3.5's `dates-unchanged` comparison on the rebased tree** and
   put its output in the patch's description. The implementer's recorded run
   printed `dates-unchanged` (38 lines, 12 items) against `main` at
   `e002107`, not against the stack's base (review M5, gap-analysis N3).

## Artifacts

All of these are files of the build, kept in its working directory and not
part of the delivered tree.

- Requirements: `requirements.md`
- Plan: `implementation-plan.md` (the approved plan it follows is
  `docs/superpowers/plans/2026-12-02-bridges-structure.md` at commit `fe313b54bcf9`, Part 3)
- Plan review: not provided
- Decomposition: `tasks.md`
- Implementation evidence: `implementation-summary.md` (index), with one
  per-task and one per-item summary, and the per-task review-context,
  spec-compliance review, code-quality review, review-summary, and spec-fix
  files
- Code-review context: `code-review-context.md`
- Implementation review: `implementation-review-report.md` (also recorded as
  `review-report.md`), verdict approved
- Gap-analysis review: `gap-analysis-report.md`, verdict approve
- Review-fix summary: `review-fix-summary.md`, a no-op pass
- The final report: `final-report.md`

Commits, in order (base `f37eb74`):

| Task | Commit | Subject |
| --- | --- | --- |
| 3.1 | `ea0bebc` | Give an entry's page its own order beside its files' list, and find its statement |
| 3.2 | `feb63f1` | Make a region of links callable, as a fold's |
| 3.3 | `e8ffc09` | Lead an entry with the experience and fold its provenance |
| 3.4 | `4482024` | Open Provenance for a link to what it holds |
| 3.5 | `7f9ce8e` | Give the twin and the feed the page's order, whole and open, with every item's id and dates as they went out |
| 3.6 | `5ee687e` | Record that an entry leads with the experience, and bring the reference, the routine, and the site's design into line |

## Remaining Risks

None blocks the merge. No kept or pinned bytes are touched (`faces/`,
`vendor/wff_web/`, the icons), and no credential, private host, or work-store
identifier is added.

- **Rebase conflict (medium likelihood, low cost).** The README's ADR index
  and ADR 0010's link to ADR 0009 resolve only after the rebase onto
  `rad/main` (publish items 1 and 2).
- **Wrong patch contents (low likelihood, high cost).** If the branch is
  pushed as it stands, the patch carries Task 3.1 alone (publish item 1).
- **Date stability of the feed.** The `dates-unchanged` evidence was taken
  against `main`, not the merge base, and must be rerun on the rebased tree
  (publish item 3). The diff touches nothing that writes `<id>`,
  `<published>`, or `<updated>`.
- **Minor, unchanged by decision** (review M1 to M3, gap-analysis N4):
  `site/unfold.js` opens the disclosures from the inside out where the
  requirement says outside in, with the same result; it scrolls even when it
  opened nothing; `Entry::statement` finds the Formulation by its label
  string; and no test asserts that the head's statement links no term.
- **Compute-client flake.** One earlier `bin/check` run failed once in
  `tools/build-tool.sh site` with "could not copy the artifact to
  `target/bin/site`", in the compute client's fetch, which the diff does not
  touch. It passed on a rerun, and the final lane's run passed.
- **Not re-run by the final lane:** the red runs of each task, Task 3.5's
  `dates-unchanged` comparison, and Task 3.6's reading of the stills. They
  stand on the implementers' and reviewers' records.
