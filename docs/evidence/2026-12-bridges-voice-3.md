# Evidence: bridges-voice, the door

## Summary

The door implementation is approved at `b7185514dffb06299270d8592837fa130380ad8a`.
It gives the home page its approved three paragraphs and three routes, opens
the text beneath it on the three ideas, takes the share card's words from the
door, and sets the eight domain lines through the design system's component.
The browser checks cover desktop and phone layouts, and the reference records
the resulting behavior.

This continuation began at `build-from-convoy`, through
`superpowers-build-from-convoy`. Requirements, implementation planning, and
decomposition were already approved or created, so the run skipped authoring
those artifacts and creating the implementation convoy. No separate
plan-review artifact was supplied; the approved implementation plan was the
existing prerequisite. Implementation, aggregate review, and repair were
executed in this continuation.

## Outcome

Finalization passes. The implementation drain passed, all three task summaries
and their review reports exist, both current aggregate review lanes approve
the exact worktree HEAD, and no required finding remains. Requirements R1-R9
and tasks 3.1-3.3 are covered by the approved review and gap analysis.

The first aggregate review found one required documentation correction:
GAP-001, the publishing reference's description of the home card's source.
Commit `b718551` corrected it. The second review and gap analysis independently
confirmed the correction and approved the result. The subsequent repair stage
recorded `not_needed`, since that final review required no further repair.

A fresh `bin/check` completed with exit 0 and ended
`bin/check: everything passes`. This covers formatting, lints, Rust tests,
script tests, source and contrast checks, icons, reproducible rendering,
browser tests, and proof tests. The browser suite includes the three routes
and eight domain lines at 1280, 390, and 360 px. The worktree remains clean at
the reviewed commit, and the committed-range diff check passes.

Eleven prerequisite artifacts were checked for availability and consistency;
all 39 recorded upstream SHA-256 references matched. The initial implementation
summary names the baseline head `6168729`; the current review reports and this
report name the repaired head `b718551`, whose only additional change is the
required documentation correction. The baseline summary is preserved as the
record of implementation before review.

The final coverage dispositions are:

| ID | Status |
| --- | --- |
| R1 | covered |
| R2 | covered |
| R3 | covered |
| R4 | covered |
| R5 | covered |
| R6 | covered |
| R7 | covered |
| R8 | covered |
| R9 | covered |
| 3.1 | covered |
| 3.2 | covered |
| 3.3 | covered |
| GAP-001 | covered |
| M1 | deferred |
| M2 | deferred |

## Artifacts

The approved public specification and plan are
`docs/superpowers/specs/2026-12-03-bridges-voice-design.md` and
`docs/superpowers/plans/2026-12-03-bridges-voice.md`, Part 3. The implementation
evidence includes each task's summary, specification review, code-quality
review, task-review summary, and successful full-check log.

The stills folder that the eventual patch description must name is
`bridges-voice-part-3-stills`.
The four home captures at 1280 and 390 px, light and dark, exist. The recorded
visual inspection covers these home captures and the named detail captures;
the review reports retain that evidence. Finalization verified their
availability and did not generate replacement images.

## Remaining Risks

The repair summary declares the review schema but uses "Findings and
dispositions" instead of its exact required headings and has no separate
"Verdict" heading. A direct schema check reports the missing Verdict section.
Its approval, dispositions, and verification remain explicit. This formatting
limitation is retained as a follow-up; final approval rests on the two current
review reports, both of which pass the declared schema. The untyped review
context is supporting input and was checked for availability and hashes.

Two optional suggestions remain deferred: adding explicit nowrap styling to
the door's routes, and making the block-of-lines description more precise.
Both reviewers approve the current behavior, and the required layout tests
pass. Neither suggestion is an unresolved acceptance criterion.

The checked source is a detached, preserved worktree. Local `rad/main` is
`20146ba62cdc4f4b642a583df34108a1c0f0025e`; it has 29 commits beyond the shared
base, while the implementation has four. The fresh check verifies the reviewed
source; integration onto the current canonical target still requires the
plan's rebase, full check, and delivery review. The downstream publish helper
must fetch that target and preserve both changes during integration. Any
conflict or failed check must block delivery until resolved and verified.

The workflow explicitly authorizes `push=true` and `open_pr=true`. The next
action is the downstream publish stage's forge delivery: integrate, verify,
open the Radicle proposal with the stills folder in its description, and carry
it through the authorized merge process. Finalization created no proposal,
merged no change, and performed no site publication. Part 3 is complete only
after merge, `site publish` from canonical main, and live verification that
the home page shows the door's three paragraphs and three routes.

If integration fails, retain the approved source and its evidence for repair.
Any rollback after publication follows the repository's canonical-main and
publish procedure and must be checked before being delivered.
