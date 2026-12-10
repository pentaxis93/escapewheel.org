# Evidence: bridges-voice, the craft's matching change

## Summary

The craft's half of the change `bridges-voice` is built and reviewed. The
skills and documents the spec names now read the site's voice from its one
home. At the time of the final report nothing was pushed, proposed or merged;
that belongs to the publish step.

- The build continued from the existing implementation convoy, with its three
  tasks.
- Upstream stages skipped because their approved artifacts already existed:
  requirements, implementation plan, plan review (none was recorded; the
  plan-review path is empty) and decomposition. The run began at the
  implementation drain.
- Subject: the implementation worktree, detached head
  `7ac9b76fb30b334246d1326b6f4ad1e2240b956c`, over base
  `92fbe9e243e383193f8be9d06d09140681449f7f` (which was `main` and `rad/main`
  at the time of the report). Ten files changed, 235 insertions and 75
  deletions.

## Outcome

`gc.outcome=pass`. Every condition for a passing terminal outcome held:

| Condition | State |
| --- | --- |
| Prerequisite artifacts exist | requirements, plan, decomposition, evidence, both review reports and the fix summary all present |
| Implementation drain | passed; the three item roots each closed `gc.outcome=pass` |
| Implementation evidence | present: `implementation-evidence.md` and one summary per task |
| Review verdict | `approved`, from both lanes, at attempt 2 |
| Repair status | `gc.build.repair_status=not_needed` |

Review history: attempt 1 returned `iterate` on one gap, GA-001 (the task
6.3 result note was not yet on the part's bead). Attempt 1's fix lane
recorded the note, an evidence-only repair with no source change. Attempt 2
approved in both lanes and found GA-001 resolved, and its fix lane was a
no-op.

Requirements coverage: REQ-1 to REQ-9 and tasks 6.1 to 6.3 are all covered.

Checks run afresh at finalize, in the implementation worktree:

- `git rev-parse HEAD` returned `7ac9b76fb30b334246d1326b6f4ad1e2240b956c`, the
  head both reviews recorded, and the worktree was clean.
- `git diff --check 92fbe9e..HEAD` printed nothing and exited 0.
- `git diff --stat 92fbe9e..HEAD` listed ten files.
- The K1, K2 and K3 check scripts each exited 0.
- `git rev-parse rad/main` in the rig checkout returned `92fbe9e`, which was
  then still the base.

The checks are mechanical assertions plus a static review of Markdown
instructions. No hosted circle, live renderer session or operator trial was
run.

## Artifacts

The build's own files, named here and not linked:

- Requirements: `requirements.md`
- Plan: `implementation-plan.md`
- Plan review: none recorded
- Decomposition: `tasks.md`
- Implementation evidence: `implementation-evidence.md`, with one
  implementation summary per task
- Review: `implementation-review-report.md` (verdict approve) and
  `gap-analysis-report.md` (approve, GA-001 resolved)
- Fix summary: `review-fix-summary.md` (done, no-op at attempt 2)
- Part result note: on the part's bead, dated 2026-12-04, by the eight numbers

Changed files, as paths only:

- `AGENTS.md`
- `docs/workflows.md`
- `skills/archetypal-correspondences/SKILL.md`
- `skills/archetypal-invocation/SKILL.md`
- `skills/archetypal-invocation/references/site_entry_standard.md`
- `skills/circle-closing/SKILL.md`
- `skills/circle-opening/SKILL.md`
- `skills/field-notes/SKILL.md`
- `skills/suno-sigils/SKILL.md`
- `skills/wear-interview/SKILL.md`

The plan counted nine files. The tenth, `skills/suno-sigils/SKILL.md`, was
touched when the mending of requirements 2 and 6 reached the song's renderer
(a renderer reads the reference in its own orientation, by the spec's
Decision 11). Both reviews accepted it and the part-bead note records it.

## Coverage

| ID | Status |
| --- | --- |
| REQ-1 | covered |
| REQ-2 | covered |
| REQ-3 | covered |
| REQ-4 | covered |
| REQ-5 | covered |
| REQ-6 | covered |
| REQ-7 | covered |
| REQ-8 | covered |
| REQ-9 | covered |
| 6.1 | covered |
| 6.2 | covered |
| 6.3 | covered |
| GA-001 | covered |

## Remaining Risks

- **Publication.** The change is delivered to the private Radicle repository
  by a patch to `main`, and the GitHub mirror is written by the mirror alone.
  Publish must not push or propose anywhere else.
- **Base may move.** The head was on `92fbe9e`. Publish checks the target base
  afresh and rebases if it moved, then reruns the repository's checks before
  landing.
- **The re-pass is untried.** The first operator trial of the re-pass of a
  published entry's Field notes is post-merge and outside this change's
  acceptance. Review accepted this and no blocker follows.
- **The skills' text is private.** This record and the commit messages name
  paths only. Nothing from a skill is quoted here.
- **Only static review and mechanical checks stand behind the change.** No
  rehearsal build has exercised the reading of the reference by a live circle.
