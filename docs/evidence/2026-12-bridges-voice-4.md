# bridges-voice: the voice

## Summary

This run started at `superpowers-build-from-convoy`, the Superpowers
`build-from-convoy` continuation, with the existing voice implementation
convoy. It covers the voice portion of bridges-voice. Requirements drafting
and approval, implementation-plan drafting and approval, and task decomposition
and convoy creation were skipped because their approved or created artifacts
already existed. The run did execute implementation, review preparation,
two review attempts with one source repair, and repair disposition. No
plan-review artifact or optional context bundle was supplied; neither was
required by this continuation.

The six-task stack adds the voice reference, its prose checker and cases,
site-wide collection, byte-preserving reference serving and discovery, the
approved Function and Method sentences, and the decision record and document
pointers. The review repair includes the faces set apart and domain group
text in the collector. Requirements 1 through 9 are covered in both final
review reports. Other portions of bridges-voice remain outside this run.

## Outcome

**Pass: continuation approved for the configured publish stage.** All required
artifacts exist, implementation evidence is complete, the aggregate drain
passed, both final reviews approve, and repair status is `not_needed`.
No unresolved required finding or finalization blocker remains.

The implementation drain outcome on the workflow root is `pass`. Its
implementation evidence records all six item roots closed with passing
outcomes. Both attempt-2 review reports approve the repaired head
`06e2116c250ec4564c25a76a72bb648a97f0e8c4`, and the processing summary
accepts them. The required code-review and gap-analysis findings, and the
optional code-review finding, are covered.
Attempt 1's repair is documented in `review-fix-summary.attempt-1.md`;
attempt 2 made no source changes. The repair-review stage consequently
records `gc.build.repair_status=not_needed`, an allowed finalization state.
The aggregate implementation index describes the original six commits;
the final reviews and fix summaries supply the seventh, repaired commit.

### Publish authorization and next action

The workflow inputs explicitly authorize `push=true` and `open_pr=true`.
The next action belongs to the existing publish stage: resolve the part and
slug from the input convoy and decomposition, prepare the private handoff,
and launch its configured publish helper. That helper must integrate with
the target branch, run the required checks on the delivery tree, propose the
change, and use its authorized merge gate. This lane performs no forge
operation and records no proposal, merge, or live publication.

Keep the workflow root open for its publish and workflow-finalize stages.
A passing continuation result is a prerequisite for delivery, not evidence
that delivery has occurred. The site's changes reach escapewheel.org only
through `target/bin/site publish` from the seed's canonical `main`, followed
by live verification, including `/voice.md`.

## Artifacts

The following artifacts were available in the build artifacts directory.
Names in code spans identify build files rather than links in the delivered tree.

| Artifact | Record |
| --- | --- |
| Requirements, approved | `requirements.md` |
| Implementation plan, approved | `implementation-plan.md` |
| Plan review | Not supplied; optional for this entrypoint |
| Decomposition, created | `tasks.md` |
| Implementation convoy | The voice implementation convoy |
| Aggregate implementation evidence | The aggregate implementation summary |
| Prose reading and the four refusals | Individual implementation summary |
| Voice reference and its cases | Individual implementation summary |
| Site-wide prose collection and checking | Individual implementation summary |
| Byte-preserving reference serving | Individual implementation summary |
| Four Functions and the Method sentence | Individual implementation summary |
| Decision record and documentation pointers | Individual implementation summary |
| Review setup context | `code-review-context.md` |
| Final implementation review | `implementation-review-report.md` |
| Final gap analysis | `gap-analysis-report.md` |
| Source repair and original full-check evidence | `review-fix-summary.attempt-1.md` |
| Final review processing summary | `review-fix-summary.md` |
| Fresh final full-check log | The fresh final full-check log |
| Final verification record | The final verification record |

### Verification and drift

The finalizer ran the full `bin/check` fresh at the approved head and
observed exit 0 and `bin/check: everything passes`, including the site and
proof-page browser suites. The Rust results total 463 passed and 0 failed
across 26 completed suites. The build report cites the full command log by
hash. The final verification record records its outcome, commit, and clean
post-check worktree; both the HEAD and worktree remained
unchanged after verification.

The finalizer traversed 38 artifact files and verified 98 cited SHA-256
references against readable bytes, allowing the preserved attempt copies
where applicable. There were no mismatches or missing evidence files.
The six task summaries are readable and record covered tasks. Some keep
`status: draft`; their explicit coverage, commits, verification, aggregate
drain outcome, and final independent reviews establish their implementation
evidence. The draft aggregate index is an evidence index, not review approval.

The review worktree is a linked worktree with detached HEAD at the approved
commit; the finalizer found its tracked and untracked status clean and
`git diff --check`
passed. The base is `20146ba62cdc4f4b642a583df34108a1c0f0025e`.
Seven commits change 19 files, with 1,692 insertions and 67 deletions.

The locally recorded `rad/main` is
`581183cfda68ec279a95646eab99b8ba334b890a`, ahead of the common base with
concurrent door and home changes. No remote freshness is claimed. Its ADR
list ends at 0014, so 0015 is free in this local snapshot. These observations
do not replace delivery's fresh target-branch and final-tree checks.

## Remaining Risks

- Integration must retain the concurrent door and home work. Several files
  changed on both branches, including `docs/site.md`, the renderer, and its
  tests. Check `site/voice.md` against the fresh target as well. Recheck ADR
  0015 and run fresh `bin/check` after rebasing. This finalization verifies
  the reviewed commit, not a future integrated tree.
- Decision 7's inch-mark, plural-possessive, and leading-elision quotation
  limits remain accepted and documented. Capitalized `US` or `ME` would be
  refused as pronouns; the reviewer found neither as a place name here.
- The reviewer accepts `Set.sign` as a label pattern outside the prose
  collector and explicitly requires no action. The prior missing apart and
  group sources were repaired; no required finding remains.
- Delivery has not yet run: the forge proposal, merge, canonical-main site
  publication, and live byte verification remain subsequent work. Preserve
  this worktree and its commits for that work.
