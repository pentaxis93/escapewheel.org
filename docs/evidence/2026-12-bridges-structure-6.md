# Final report: the song (bridges-structure, part 6)

## Summary

The site's side of a song is built and approved, and proven with a silent
fixture; no entry gains a song. An entry may carry a `[song]` table and a
`song.md`, named by the audio's bytes. Its making is held in the Morphology as
a Sonic Transmutation, a second fold beside the Horological one. The song
shows on the page, in the twin and in the feed. `site song <file>` examines a
bare MP3 by the host's own rule, `site song --served` and `site publish` ask
the live site, the preview serves a draft's audio, and `site render` guards the
site's weight at 112 MiB. Two records, ADR 0011 and ADR 0012, and the
documents record it.

**Entrypoint.** The run started at the `build-from-convoy` continuation
(`superpowers-build-from-convoy`), from the implementation convoy. The
upstream stages were skipped because their approved artifacts already
existed: the requirements (`requirements.md`), the implementation plan
(`implementation-plan.md`) and the decomposition (`tasks.md`). No plan review
artifact exists; none was available.

## Outcome

**Status: approved.** Every gate the finalize stage names holds:

- Review verdict: **approved** (`gc.build.code_review_status=approved`, at
  attempt 3 of the review loop). Both lanes, the implementation review and the
  gap analysis, approved the stack `abfde05..d4719b8`.
- Repair status: `gc.build.repair_status=not_needed`.
- Implementation: all six member tasks of the implementation convoy drained;
  no drain failed, and each has its summary and task review.
- Implementation evidence: present (`implementation-summary.md` and the
  per-task summaries).

**What I checked at the finalize stage**, at `d4719b8` in the build's
worktree (detached, clean):

- `git log abfde05..HEAD` lists the six task commits and the two repair
  commits (`24b9d8b`, `d4719b8`), eight in all; HEAD is
  `d4719b81dd8ac80dec2b5d1ff36118d17abef654`. The stack is 29 files, 2,644
  insertions and 116 deletions.
- `cargo fmt --check`: clean.
- `cargo test -p site`: every suite passes (114, 69, 8, 7, 29, 89, and the
  `song_command` suite's 1; no failures).
- No path under `faces/*/package.apk`, `faces/*/face/` or `vendor/wff_web/` is
  touched. The added lines hold no `sigil-workings/` path, credential marker,
  IP address or `dotflowy` mention.
- I did not rerun `bin/check` or `cargo clippy`. The implementation review
  (attempt 3) ran `bin/check` at `d4719b8` (exit 0, "everything passes"), and
  both lanes ran clippy with `-D warnings`, clean.

**Review-loop history.** Attempt 1 required CR-1 and CR-2; the repair `24b9d8b`
fixed both. Attempt 2 required CR-3 (a doc comment split across two items) and
advised M-4 (an unwrapped paragraph); the repair `d4719b8` fixed both, changing
one doc-comment line and one paragraph's wrapping and nothing else. Attempt 3
approved; attempt 3's fix pass was a no-op and made no commit.

## Artifacts

Code: the stack `abfde05..d4719b8`:

| commit | change |
| --- | --- |
| `2bce3ff` | Examine a song's file before it is placed |
| `c880460` | Let an entry name a song by its bytes and fold its making |
| `6ca66a0` | Set a song on the page, in the twin and in the feed |
| `659f14f` | Refuse to publish a page whose song is not served as its entry says |
| `29bff16` | Serve a draft's song in the preview, and refuse a site above 112 MiB |
| `fa2ceed` | Record the song's audio and the site's hosts in ADR 0011 and 0012 |
| `24b9d8b` | Review repair: oversize refused by size; every render-written top-level name |
| `d4719b8` | Review repair: restore examine's doc comment; rewrap the audio address's paragraph |

The build's own documents, none of them in the delivered tree: the
requirements (`requirements.md`), the plan (`implementation-plan.md`), the
decomposition (`tasks.md`), the implementation summary
(`implementation-summary.md`, the last task's only), the review context
(`code-review-context.md`), the implementation review
(`implementation-review-report.md`, attempt 3), the gap analysis
(`gap-analysis-report.md`) and the review fix summary
(`review-fix-summary.md`).

## Remaining Risks

- **Not yet delivered.** The stack is not a Radicle patch and is not merged.
  The repository's delivery is a Radicle patch to `main`
  (`rad:z3qzBQqJpzAQnQ1NRfUXxUT7eXNb6`), and what the change does on the site
  reaches escapewheel.org only when `target/bin/site publish` runs from the
  seed's canonical `main`. Neither has happened. No entry has a song, so
  nothing audible is at stake.
- **Rebase onto `main`.** The stack's base is `abfde05`. `main` is now at
  `4c7101d`, which gained the Approaches page and
  `docs/evidence/2026-12-bridges-structure-5.md`. The delivery rebases onto it,
  and must renumber ADR 0011 and 0012 and their README index rows if another
  part has taken those numbers meanwhile (`tools/test/test-adr-index.sh` fails
  on a record with no row).
- **Advisory items deferred.** M-1, M-2 and M-3 from the attempt-1 review stay
  open as advisory, as both lanes record. No required finding is open.
- **Reviews cite an earlier fix summary.** The reviews cite the attempt-2
  `review-fix-summary.md`; the file is now attempt 3's, which edits no code.
  Nothing depends on it.
- **Live site not exercised.** The `HEAD` proofs at publish and in
  `site song --served` are proven against a stand-in in the tests, not the
  live host, because no real song is placed. Serving and backing up audio are
  weforge-infra's, out of scope here.
- **`cargo doc` warning.** `cargo doc -p site --no-deps` builds with one
  `rustdoc::private_intra_doc_links` warning, in `served.rs`, which this
  change's repair does not cause.

## Publish Authorization

The workflow's variables set `push=true` and `open_pr=true`, so the publish
step is authorized to push and to open the change for review. The repository's
route is a Radicle patch by the radicle skill, not a GitHub pull request. This
stage opened and pushed nothing, and merges nothing.

## Next Action

Open the stack `abfde05..d4719b8` as a Radicle patch against `main`, rebased
onto `4c7101d`, with ADR numbers checked at the rebase. Then ship it: reshape,
review, merge. Publishing to escapewheel.org (`target/bin/site publish` from
the seed's canonical `main`) follows the merge and is the operator's call.
