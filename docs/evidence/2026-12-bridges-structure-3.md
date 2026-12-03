# Evidence: the look (bridges-structure, Part 2)

## Summary

The `superpowers-build-from-convoy` workflow drained the implementation
convoy "escapewheel.org: the look (bridges-structure)" through Superpowers'
development formulas. It raised every type size, widened the frame to
1280 px, stacked an entry at 1024 px and below, enlarged the door's face and
the small faces and the figure, made the keys grow with their label, and
recorded the scale in the specimen, the design README and the site's design of
25 November. The final review is approved, no repair is needed, and
requirements 1 to 9 are covered.

**Entrypoint.** The run started from an existing convoy, the
`build-from-convoy` entrypoint. The approved requirements, plan and
decomposition already existed, so the upstream stages that produce them were
skipped. The run therefore did no requirements, plan, plan-review or
decomposition stage of its own. No plan-review artifact exists, and none was
required: the plan's own header records it as approved.

## Outcome

- **Status:** approved. The workflow recorded a passing outcome.
- **Convoy:** closed by autoclose with all five tasks closed: Task 2.2 (the
  frame, the navigation and the entry's stacking), Task 2.1 (the tokens),
  Task 2.3 (the door's face, the small faces and the figure), Task 2.4 (the
  keys), and Task 2.5 (the specimen, the documents, the stills and the load).
  No implementation drain failed.
- **Review verdict:** `approved` at attempt 4, by both lanes. The review ran
  four attempts. It found and repaired three defects, and attempt 4 needed no
  edit:
  - attempt 1's repair, `61767fc`, records in the design README and beside
    the phone's sizes why a chord's least face stays 64 px;
  - attempt 2's repair, `153f50f`, keeps a tag's comma on its tag's line,
    with a phone-width test;
  - attempt 3's repair, `cc0a799`, keeps a tag of two words whole on a
    phone, with a test that went red before the fix.
- **Repair status:** not needed. The repair-review step closed on the approved
  verdict without mutating code.
- **Implementation evidence:** the chain `f37eb74..cc0a799` of nine commits,
  detached at `cc0a799` with a clean tree. It changes 15 files (283
  insertions, 48 deletions): `design/tokens.json`, ten files of
  `design/components/`, the specimen, `design/README.md`, the site's design of
  25 November, and `tools/frames/test-site.mjs`. The head and the clean tree
  were confirmed at finalization. `bin/check` was not re-run at
  finalization; it passed in the gap lane's run (below).
- **Test evidence:** the gap-analysis lane ran `bin/check` at `cc0a799` and
  recorded `bin/check: everything passes`, exit 0, 248 `ok`, no `FAIL`. The
  implementation-review lane's own two runs were cut short by a session
  restart and count for nothing either way. `cc0a799` changes no Rust, so the
  Rust half of the check stands on the earlier green runs at `153f50f`.
- **Publish authorization:** the workflow's variables give `push=true` and
  `open_pr=true`. The contract gives no authority to merge, and the build
  stage neither pushed nor opened a patch.

## Artifacts

| Artifact | Name |
| --- | --- |
| Requirements | `requirements.md` |
| Plan | `implementation-plan.md` (the approved spec's plan, Part 2) |
| Plan review | none recorded; not required |
| Decomposition | `tasks.md` |
| Implementation summaries | one per task, `implementation-summary-<task>.md` |
| Task reviews | one directory per task |
| Code-review context | `code-review-context.md` |
| Implementation review | `implementation-review-report.md` (attempt 4, approved) |
| Gap analysis | `gap-analysis-report.md` (attempt 4, approved) |
| Review fix summary | `review-fix-summary.md` (attempt 4, a no-op pass) |
| Faces' load | `faces-load-part2.md` |
| Stills | `stills-part2/` |
| Final report | `final-report.md` |

These are the build's own files; this change commits none of them.

Code: the chain `f37eb74..cc0a799`. At finalization it was not yet on `main`
of the repository (`e002107`), and no Radicle patch existed for it.

## Remaining Risks

- **The patch is not open.** At finalization the work stood only in a detached
  worktree. The publish step must open the Radicle patch to `main` of
  `rad:z3qzBQqJpzAQnQ1NRfUXxUT7eXNb6`. A change is done once its patch is
  merged, and the site changes only when `target/bin/site publish` runs from
  the seed's canonical `main`.
- **The faces' load tables belong in the patch's description.** Task 2.5's
  plan requires Step 4's eight tables to stand there. They are in
  `faces-load-part2.md`, taken at `61767fc`. The review judged that they need
  not be re-taken, because `153f50f` and `cc0a799` change no script and
  `cc0a799` changes no markup. The patch's author must carry them over.
- **Final-tree check not re-run by the finalizing lane.** The 248-`ok` run is
  the gap lane's, on a tree identical to `cc0a799`. The patch's review should
  run `bin/check` again before merge.
- **`main` has moved.** `main` is 12 commits past the chain's base, and the
  rebase conflicts in `design/components/30-well.css` (the `.forms button`
  rules); other overlaps merge cleanly. The push step resolves the conflict
  and reruns `bin/check`.
- **Cosmetic notes, not findings.** The amended header line of
  `tools/frames/test-site.mjs` runs to about 130 characters where its
  neighbors wrap near 80. `white-space: nowrap` makes a tag atomic; a tag
  longer than its row could overflow, as the old `inline-block` could, and no
  tag in the data nears that length.
- **The home page's words are a later change's.** The requirements leave the
  door's sentence and the text that the bridges need to a later change. That
  is by design, not a gap.

## Next Action

Publish: open the Radicle patch for `f37eb74..cc0a799` against `main`, with
the faces' load tables in its description, and carry it through ship's reshape,
review and merge. After the merge, `target/bin/site publish` from the seed's
canonical `main` puts the look on escapewheel.org. The operator disposes of
that last step.
