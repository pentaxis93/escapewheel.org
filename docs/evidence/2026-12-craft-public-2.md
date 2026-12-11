# craft-public

## Summary

The five-commit implementation brings the cleared craft into `craft/` and makes
the site check and publish commands read their voice rules from their own tree.
The implementation and gap reviews approve all eight requirements. No required
repair remains. The fresh full repository check passes. Finalization is approved for the
downstream publish stage.

## Outcome

Continuation entrypoint: `superpowers-build-from-convoy`, from the existing implementation convoy, with `drain_policy=separate`. Requirements writing, planning, and
decomposition/convoy creation were skipped because the approved requirements
and implementation plan and the created decomposition/convoy already existed.
Implementation, whole-part review, repair gating, and this finalization were
performed by this continuation.

The optional context bundle and plan-review artifact were not supplied. No
plan-review approval is inferred. The implementation drain records `pass`, and
all five item summaries record closed, passing results. Both authoritative
review reports are approved, with no critical or important findings. Review
attempt 1's repair processing was a no-op; `gc.build.repair_status=not_needed`.
No code repair, repair commit, or further fix-loop attempt was necessary.

The final reviewed implementation worktree is detached and managed by the workflow. Base: `9a5af7d99ac7528c3ef605280076463b81a8cdd1`.
Head: `e6fd85f311edba7cc234c284f77ec16e3575e68a`. Fresh source verification
confirms the clean worktree, all five expected commits in order, unchanged
protected paths, and an empty whitespace check. Local `main` still equals the
review base. Publication must recheck its own target and final delivery tree.

### Requirements coverage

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

## Artifacts

The build artifacts are named below; they are retained outside the delivered tree.

| Artifact | Path |
| --- | --- |
| Approved requirements | `requirements.md` |
| Approved implementation plan | `implementation-plan.md` |
| Plan review | Not supplied; optional. |
| Context bundle | Not supplied; optional. |
| Created decomposition | `tasks.md` |
| Implementation convoy | The existing implementation convoy |
| Aggregate implementation evidence | `implementation-summary.md` |
| Five task summaries | The five implementation task summaries |
| Code-review context | `code-review-context.md` |
| Implementation review | `implementation-review-report.md` |
| Gap review | `gap-analysis-report.md` |
| Review processing, attempt 1 | `review-fix-summary.md`, identical to `review-fix-summary.attempt-1.md` |
| Prior review-input validation | The review-input validation record |
| Fresh hash verification | `finalize-artifact-verification.json` |
| Fresh source-state verification | `finalize-source-verification.json` |
| Fresh schema verification | `finalize-schema-verification.json` |
| Fresh full repository check | `finalize-check.log` |

Fresh finalization checks recomputed 35 upstream SHA-256 references across the
implementation and review trail, verified all five item-summary hashes and the
saved full-check log hash, and confirmed requirement coverage 1 through 8 in
both authoritative reports. All matched. The implementation summary and both
authoritative review reports pass their declared schema validators.

Fresh finalization verification ran `env -u SIGIL_CRAFT bin/check` in the exact
reviewed worktree and completed with exit 0. Its 678 Rust tests passed with
zero failures across 38 result groups. The shell checks, pinned media
proof, craft checker, ADR index, tokens, site source check, tracked-files
regression with empty environment and home, icon check, deterministic dual
renders, and both browser suites passed. The log ends with
`bin/check: everything passes`. `finalize-test-results.json` records the
command, exact head, counts, log hash, and timestamp. A post-suite check
confirmed the worktree remains clean at the approved head and local `main`
remains at the reviewed base. The current workflow metadata still records
approved review, a passing implementation drain, and repair `not_needed`.

## Remaining Risks

No required implementation or review finding remains. The optional comments
about the circle-opening fallback naming GitHub and the long `bin/check`
header line remain unchanged and do not block the reviewers' approval.

An auxiliary evidence-format limitation remains: `review-fix-summary.md`
declares `gc.build.review.v1` but lacks the exact `Verdict` and `Findings`
section headings. The validator reports the missing `Verdict` heading; an
in-memory heading-only normalization validates successfully. Its substantive
no-op result, coverage, hashes, and repair disposition were verified, and its
upstream bytes were preserved. This auxiliary summary is not the authoritative
review artifact recorded at `gc.build.review_report_path`; that artifact and
the independent gap report both validate and approve. The continuation result
therefore relies on those valid reports and the no-repair-needed root state.

Radicle delivery, merge, website publication, and deployment proof are pending.
This finalizer creates no patch or PR and performs no push, merge, or site
publication. The requirements' complete-change condition is reached only after
its patch is merged; this report certifies the build continuation's readiness
for its downstream delivery stage. The import evidence's proof section remains
for deployment. Remote forge state, credentials, collisions, and the final
integrated delivery tree must be verified by that stage.

## Publish Authorization and Next Action

The workflow launch explicitly records `push=true` and `open_pr=true` in both
its runtime variables and root metadata. The next action is the existing
publish stage: consume this final report and carry the change through the
configured Radicle delivery helper, its checks, proposal, and merge gates.
Preserve the externally managed worktree. This finalization does not itself
authorize or execute a merge. Website publication remains a separate operation
from the seed's canonical `main`, as the project's delivery instructions say.

### Skill-change accounting for the eventual patch description

The downstream combined patch description must carry the following accounting,
preserved from the skill-edit implementation summary:

These location, checkout, and attribution edits preserve the skills' Wheel-only
purpose. Each changed skill line still serves the circle's own orientation,
writing, or opening and closing acts; no doctrine is added. Existing rules
retain one home, with the public-content rule pointed to in the root
`AGENTS.md`. Positive wording and existing guards remain, with no new redundant
guardrails. No trigger or written output changes, so the workflow map is
unchanged. Neither `field-notes-voice` nor the voice reference's Field notes
section changed, so no book rerender is required. The standing runner received
static syntax verification and was not executed against live model sessions.
