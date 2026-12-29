# Final report: The record and its checks (formulation-insights-shown, part 1)

## Summary

The site tool now reads an insight's record, works out its standing and home,
and refuses the faults the spec gives it. A page with one `id` twice fails the
render, the voice reads an insight's words, and ADR 0048 records the decision.
No record is in the tree and no page shows one.

The run started at the `build-from-convoy` continuation
(`superpowers-build-from-convoy`). Requirements, planning, and decomposition
were skipped because their approved artifacts already existed. No plan-review
artifact was given.

| ID | Status |
| --- | --- |
| 1.1 | covered |
| 1.2 | covered |
| 1.3 | covered |
| 1.4 | covered |
| 1.5 | covered |
| 1.6 | covered |
| 1.7 | covered |

## Outcome

Passed. All seven implementation items closed with `gc.outcome=pass`. Code
review and gap analysis approved on attempt 1 with no required finding, and the
elegance gate asked for no cut. Both reviewers ran on a Gemini model, another
family than the implementers'. Repair status is `not_needed`.

- Diff base: `ebdaf23aa4d685e83f6e3333c8107397e48c1cbc`
- Head: `6bc7656f951ece980a88f0a124ac57885021c7ea` (seven commits, clean, not pushed)

Fresh verification at finalize, on a temporary merge of the head into `main`
at `1cd02cf3adf060ce62f7ec3a0bb63bbbd5a1ee29` (no conflict):

| Check | Result |
| --- | --- |
| `cargo fmt --check` | passed |
| `cargo clippy -p site --all-targets -- -D warnings` | passed |
| `cargo test -p site --no-fail-fast` | 545 passed, 0 failed |
| `site check` | 28 entries, every rule holds (with notices) |
| `sh tools/test/test-adr-index.sh` | all ok |

Publish authorization: `push=true`, `open_pr=true`.

Next action: the publish step proposes the head on the forge and merges it.

## Artifacts

The build's own files are not committed with this evidence.

- Requirements: `requirements.md`
- Plan: `implementation-plan.md`
- Plan review: none
- Decomposition: `tasks.md`
- Implementation evidence: `implementation-summary.md`, and one summary for
  each of the seven tasks
- Code review: `implementation-review-report.md`
- Gap analysis: `gap-analysis-report.md`
- Review fixes (no-op): `review-fix-summary.md`
- Finalize verification log: `final-verify.log`
- Spec and plan, read at the head (the paths in `requirements.md` are gone):
  `docs/superpowers/specs/2026-12-23-formulation-insights-shown-design.md`,
  `docs/superpowers/plans/2026-12-23-formulation-insights-shown.md`, both as
  they stand at commit `1cd02cf3adf0`

## Remaining Risks

- The whole of `bin/check` has not been run on this stack. The plan has it run
  once, on the head that is merged.
- The head was on no branch at finalize.
- ADR number 0048 was free at review (last on `main` was 0047, no open patch).
  Check it again if `main` moves before the merge.
- `borne_out = []` on a record that did not hold passes; standing and output
  are unaffected.
- The one-paragraph rule for `test` and `not_held.text` looks only for blank
  lines, so a list or quote without one passes.
- No test row names a song that answers a face; `Entry::face()` excludes it.
- An id on an element whose name has a hyphen or colon is not seen by the
  duplicate-id check. An id is held to ASCII lower-case letters.
- A face whose code fails to load may draw a second, misleading problem.
- No real insight record has been read yet.
