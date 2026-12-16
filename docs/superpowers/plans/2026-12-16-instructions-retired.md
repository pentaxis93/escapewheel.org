# Instructions Retirement Implementation Plan

> **For agentic workers:** Use superpowers:executing-plans for the tasks
> in order, or superpowers:subagent-driven-development for the rig's tasks.
> Steps use checkbox (`- [ ]`) syntax. Each part lands as one patch.

**Goal:** Carry each working through the circle, entry intake, and course
with its face and song, and remove the former cognitive instructions from
the source and from the acts that produced and used them.

**Architecture:** The public reader migration is live. Remove the site's
strict entry schema fields with their tracked inputs, and remove the craft's
writer and delivery routes before clearing the private store at the same
circle boundary.

**Tech Stack:** Rust for the site reader, Markdown and TOML for source
and the circle's rules, shell for intake checks, and Node for browser and
keeper checks.

---

Slug: `instructions-retired`

Home: escapewheel.org

Date: 2026-12-16

**Spec:** `docs/superpowers/plans/2026-12-16-instructions-retired.md`

The December 16, 2026, 13:11 UTC decision is the brief for this plan.
The self-reference supplies derive with this plan's Intent and Non-goals.

## Intent

The second step of `instructions-off-pages` retires the instructions from
the circle, the entry source, and the requirements and checks that used
them. Git history supplies the former source, per [ADR 0014](../../adr/0014-the-site-keeps-nothing-that-is-no-longer-true.md).
A guided-practice edition carries the face and song for each casting.
Each member lesson keeps its own activity, journal prompt, and teaching.

## Non-goals

Preserve the face and song files, public addresses, and the rest of each
entry. Preserve placement, the working's other records, the course's
membership and progress contracts, and the site publication already
delivered by `instructions-off-pages`. The current practice can use the
existing course service, packaging, intake transport, and site publisher.

## Merge and release order

1. **instructions-off-pages is live.** It merged as `d4899dce` and
   published as `318765da`. No published surface or course authoring
   requirement still depends on the retired part. The public source
   contracts that remain are the site schema, intake routine, and craft.
2. **working-placement Part 2 merges before Part 1 below starts.** The
   private placement part has merged. The public part has built the graph
   reading and the placement rule. Its next tasks still edit the gather,
   opening, closing, and entry routine and use the outgoing reference as a
   model. Let its trial and merge finish. Use the resulting
   `craft/skills/archetypal-invocation/references/placement.md` and the
   merged code as the base. Keep the placement's lock, gathering, return,
   handoff, seal, and entry metadata checks. Working-placement's live
   deployment can be proved by the same circle when it exercises those acts.
3. **guided-practice continues.** Its Part 1 merged at `6856a07b`, then
   `d4899dce` changed `tools/course/src/author.rs`,
   `tools/course/templates/station.md`, `tools/course/tests/author.rs`,
   and `docs/course.md` to match the live two-part practice. The queued
   weforge-infra part packages the service and operates it. Its hand can
   proceed independently on that contract. The Mayor gives its build and
   deployment owners the two-part edition rule now and has them use the
   amended D2, D3, D6, and D8 checks before launch. The course author and
   the private edition must each verify against one matching, clean
   checkout of the live Pages source. Build the author from that same
   revision so its strict site reader accepts the checkout even during
   the interval between a source merge and the next Pages publication.
   The starter kit builder also uses the strict reader. Keep its tested
   tool revision through the publication boundary when rebuilding kits. Pack or re-pack any prepared,
   unactivated edition with an obsolete link using the ordinary
   `course-author` review and immutable promotion. An already activated
   edition, if found, is corrected as a new edition under the existing
   procedure, preserving the released prefix and member progress.
4. **Stage both parts for one circle boundary.** Let entry hands finish
   any intake or retirement already in progress, or pause and re-take
   from the new heads afterwards. Refresh the public patch after
   morphology-followups or any other overlapping merge. Give the
   private hand time to prepare and review Part 2 in a private checkout
   before Part 1 merges. The Mayor confirms the circle has closed and
   holds the next opening until both patches have merged. The public
   craft and intake consumer land first, then the private keeper and
   data. Both merges are outside the circle's hours. If the private
   merge fails, keep the opening on hold, reconcile to private main,
   and verify the resulting revision before releasing the circle.
5. **The next build in the circle proves deployment.** The normal
   circle opening updates the craft checkout. Use D1 to confirm the
   revisions and the actual build, gather, seal, and song handoff.

Retirements from the source do not need a second public rollout to
remove the section. The ordinary next publication will derive Atom and
sitemap change days from publication and genuine corrections.

## Parts

### Part 1: escapewheel.org, remove the entry source and the craft that makes it

This is the rig part. Start from working-placement Part 2's merge. The
site's strict schema and the tracked entry files change together. Remove
the links from the maintained documents before removing the craft
reference. Done when all three tasks are reviewed and merged together,
`bin/check` is green on the final head, and the Mayor has confirmed a
window outside the circle's hours with the private patch ready to land.

**Requirements**

1. Remove the tracked entry files, dates, reader, and checks for them.
   Preserve entry identity, ordering, face, song, and other content
   across HTML, Markdown, Atom, and search.
2. Remove the retired requirements from intake, the course contract,
   the working-placement documents, and the rest of the maintained
   public tree. Retire the obsolete implementation documents and keep
   the technical architectural decisions in their dated ADRs.
3. Remove the craft's writer, state, recovery, lookup, and delivery
   routes. Keep face and song gathering, returning, sealing, placement,
   and song delivery.

#### Task 1.1: Withdraw the strict source fields and align the checks

**Covers:** 1

- [ ] Inventory the tracked inputs and the consumers. Run
  `git ls-files 'entries/*/instructions.md'` and
  `git grep -lE '^(instructions_added|instructions_written)[[:space:]]*=' -- entries`.
  The December 16 base holds 20 files and 19 entries with dates. Recompute
  on the new base. Keep `Facts`'s `deny_unknown_fields` and the existing
  entry file allowlist. Remove the retired file and key exceptions.
- [ ] Keep source, constructors, dates, fixtures, and tests in this commit.
  In `tools/site/src/source.rs`, remove `INSTRUCTIONS`, the two fields
  on `Facts`, `Entry::instructions`, the optional read from
  `source::entries`, the allowlist exception, and the initializer fields.
  Check all `Entry {` and `Facts {` constructors in the workspace,
  including the test helpers in `tools/site/src/render.rs` and
  `tools/site/src/song.rs`. In `tools/site/src/check.rs`, remove the
  `check_instruction_dates` invocation and helper. Remove
  `instructions_are_optional_and_named_exactly` and
  `instructions_dates_distinguish_an_addition_from_its_writing` in
  `tools/site/tests/check.rs`. Keep the generic tests for unknown
  entry keys and files. In a disposable clean source checkout, try adding
  the retired file and each former key in three independent cases.
  `target/bin/site check` must refuse each case through those generic
  guards. Keep the probes in scratch. In `tools/site/src/render.rs`, make
  `changed_day` read only surviving source dates:

  ```rust
  fn changed_day(entry: &Entry) -> String {
      let f = &entry.facts;
      f.corrected
          .iter()
          .map(day)
          .fold(day(&f.published), String::max)
  }
  ```

  Keep Atom IDs, publication-based order, and published instants.
  The feed's updated value and sitemap lastmod can fall back to
  publication or the existing correction where the retired date had
  been the latest. Keep the ordinary correction tests in
  `tools/site/tests/render.rs`. Remove
  `kept_instructions_do_not_change_any_reader_surface`,
  `instructions_and_corrections_move_only_the_later_change_day`, and the
  obsolete specimen and Method assertions, preserving positive coverage.
- [ ] Delete each tracked `entries/*/instructions.md` and just the two
  retired keys in the corresponding TOML. Check the staged source diff
  for only those deletions. Drop the prepared set in
  `tools/test/chord-site.sh` and its no-script assertion block in
  `tools/frames/test-site.mjs`, keeping the subsequent player and layout
  checks. In `tools/test/test-take-entry.sh`, replace the withheld-set
  cases with a draft holding `function.md` and `formulation.md`:
  retire just the reviewed Function, retain Formulation, and use it to
  exercise the dirty, staged, and moved-head refusals. Keep the sparse
  intake privacy and casting selection assertions and the published
  stage/address check. `tools/take-entry.sh` transports `working.toml`
  and the reviewed draft directory generically. Keep that contract.
- [ ] In `tools/course/tests/author.rs`, use the existing
  `the_approved_seven_and_one_invented_lesson_follow_station_sequence`
  and `new_and_preview_use_the_actual_local_command` cases to assert
  the face link, song link, and Activity, Journal, and Teaching.
  Remove the retired anchor probe. Keep the refusal cases for the
  wrong sibling, absent face or song, missing live song anchor, and
  a mismatched audio digest. The production author and station template
  already implement the two-part contract. Keep their live revision and
  audio verification.
- [ ] Stage the file deletions, key deletions, Rust, and fixture changes
  together. Run the tests and commit with
  `git commit -m 'Remove cognitive instructions from the entry source'`.

Verify: `cargo test -p site`, `cargo test -p course --features author --test author`, and `sh tools/test/test-take-entry.sh` pass. Use the heavy-run lock for commands that need it. Render the parent and candidate the same way using the public site tool's `target/bin/site render --out <dir>` command in `docs/site.md`, with the same fonts, configuration, and input assets. Compare the entries' HTML and Markdown and their records in the search index. In the Atom entries and sitemap URLs, compare IDs, content, order, and dates. Only the derived dates described above may differ.

#### Task 1.2: Bring the public documents to the surviving contract

**Covers:** 2

- [ ] Edit `docs/new-entry.md` under “What holds for every entry,”
  sections 2 and 5–10 as applicable, and remove “Adding cognitive
  instructions.” Remove the finished/withheld/recovery branch, its
  file checks and comparisons, former file and date inputs, and
  instructions-specific gap reporting. Keep the retake guard against
  remote, local, and staged changes. Once canonical `main` and the live
  entry match the reviewed intake and its publication transformations,
  explicitly retire every reviewed path taken from `$w/entry/`.
  Include `placement.toml` when its data or fallback has been verified
  in the live entry. Keep the other draft files, and set stage and
  entry address at the first retirement. Keep the merged placement
  procedure and the other gaps and review checks. Update
  `docs/site.md`'s schema, file list, and feed/sitemap date rule.
- [ ] Update `docs/superpowers/specs/2026-12-12-guided-practice-design.md`
  and `docs/superpowers/plans/2026-12-12-guided-practice.md`: use the
  face and song for readiness, links, first-week supply, and live
  proof. Replace the Isobar example's retired link and the example
  invitation to return to a named occasion with an activity that
  uses the face and song. Keep each member page's own three prose
  sections. Bring Task 1.2's source inputs and tests, 1.11, and
  D2, D3, D6, D8 in line with `docs/course.md` and current code.
  Verify the guide's already updated face, song, live revision, and
  audio digest requirements. In `docs/course.md`, build the author
  from the source revision named by live Pages. In `docs/starter-kit.md`,
  keep the rule to select a merged tool revision that understands the
  published format, and make the merge-to-publication interval explicit.
  During that interval the previous compatible kit tool remains usable.
  Use the checked reader for the new source after publication. Preserve
  membership, pacing, edition promotion, and the service boundary.
- [ ] Update the working-placement spec and plan under
  `docs/superpowers/{specs,plans}/2026-12-16-working-placement*`.
  Describe the independent `references/placement.md` contract and
  anchor its examples to the formulation, gathering, return, and
  file-seal paragraphs that land. Drop the old analogy, file model,
  and directions to insert after outgoing paragraphs. Keep the
  graph read and the trial. Update the destination-metadata-schema
  spec and the wheel-page implementation plan's task text at their
  mentions of the outgoing component. Keep the dated revision
  notes and the wheel-page and wheel-revenue evidence of the already
  observed merge and reader behavior. Re-scan on the merge
  base for new working-placement evidence and for metadata-emergence
  if its texts land. If metadata-emergence is still in flight, its
  owner removes the obsolete dependency when rebasing before merge.
- [ ] Delete
  `docs/superpowers/specs/2026-12-12-cognitive-instructions-design.md`,
  `docs/superpowers/plans/2026-12-12-cognitive-instructions.md`, and
  `docs/evidence/2026-12-cognitive-instructions.md`. Remove inbound
  links. Amend ADR 0032 with the dated second decision and the
  technical consequences for schema, input, and date derivation,
  preserving the December 16 publication decision and marking
  retention as superseded. Make ADRs 0014, 0018, and 0030 point to
  the current ADR without linking deleted designs or restating
  defunct instructions. Keep each dated amendment paragraph named in
  its Status, including December 12 in ADRs 0014 and 0018. Change ADR
  0032's Status to `Accepted, amended 2026-12-16.` and the row in
  `README.md` to `Accepted, amended`. Update the applied-decision
  note in `design/README.md`. Keep implementation recipes and example
  text out of the dated record.
- [ ] Review each changed document from the point of view of someone
  following it from a new checkout. Commit with
  `git commit -m 'Align the entry and course references with the rendered working'`.

Verify: From the staged tree, follow each changed relative Markdown link. Run `git diff --cached --check` and `sh tools/test/test-adr-index.sh`. Inspect the matching paths from `git grep --cached -ilE 'cognitive[ -]instructions|instructions[.]md|instructions_(added|written)|Entry[.]instructions' -- docs design README.md`. Expected matches are ADR 0032 and its cross-references, this plan, and the dated wheel-page plan revision note and evidence in `docs/evidence/2026-12-wheel-page-2.md` and `docs/evidence/2026-12-wheel-revenue.md`. Current procedure and design text describe the surviving contract.

#### Task 1.3: Close the craft routes and verify the patch

**Covers:** 2, 3

- [ ] In `craft/skills/archetypal-invocation/SKILL.md`, remove the
  reference load, return classification, pending and saved state,
  writing and delivery, and the return and recovery table. Check
  the initial face gather, song-first and song-later gathers, and
  return after an interview. A gathered face still updates the
  existing build fields. In step 7, complete placement by
  `references/placement.md` from its own gathering inputs and
  deliver the resulting placement with the ready parts. Keep the
  step 8 check against any changed form. A late song checks and saves
  its own artifacts and follows the merged placement rule for a return.
- [ ] Put the explicit gathering inputs in the surviving
  `craft/skills/archetypal-invocation/references/placement.md`. In
  “Complete it, at the gathering,” start at the first validated face and
  rule. Read the locked line from `intent.md`, `placement-notes.md`,
  `entry/function.md`, `entry/synthesis.md`, `entry/formulation.md`,
  `entry/crafting.md`, the checked returns, and the kept song's
  `entry/song.md` and `entry/song-crafting.md` where present.
  Keep the graph and glossary reads and the return to place. In
  `circle-opening/SKILL.md` step 4, point the build and placement return
  rows to these inputs, with any existing `entry/placement.toml` read
  according to the placement rule. Replace the former joint gathering
  paragraph with this handoff. State the placement fallback in the
  entry standard as its own rule: when placement is missing, hand on
  the entry and the city's routine makes the placement.
- [ ] Remove the instructions-only send, authoring return, published
  lookup, and file seal/recovery paths in
  `craft/skills/circle-opening/SKILL.md` and
  `craft/skills/circle-closing/SKILL.md`, including frontmatter and
  preload tables. In opening step 3, keep the unclosed-save comparison
  of `circles.md` with the commit history of `working.toml` and
  `entry/song.md` and the merged placement seal. Keep ordinary song send and repeat for a named
  working. Point the keeper call in closing at its existing
  `send_song(working)` tool, which is available across the merge
  boundary. Keep the names and bytes of the MP3 and lyrics, keep
  closing a circle and its placement seal, and keep the song's
  explicit send and repeat paths.
- [ ] Delete
  `craft/skills/archetypal-invocation/references/cognitive-instructions.md`.
  Update `craft/skills/archetypal-invocation/references/site_entry_standard.md`,
  `craft/AGENTS.md`, `craft/README.md`, `craft/docs/workflows.md`, and
  `craft/voice/voice.md` with the acts and files that still exist.
  Check the invocation's sibling references, including the merged
  placement, and leave the Field notes voice section and Morphology
  contract intact.
- [ ] Walk the working-placement fixture for a fresh gather and a
  song-later return using synthetic working files. The expected
  outputs are the same face and song, placement where due, the
  ordinary stage and tags, and the unchanged song send. Walk an
  interviewed return and the opening's seal, and read the course
  edition check against the live contract. Keep private evidence
  in the appropriate private store. Run the craft and full checks
  after staging. Commit with
  `git commit -m 'Retire the cognitive instructions from the craft'`.

Verify: `python3 craft/bin/check`, `flock /var/mnt/scratch/heavy-run.lock bin/check`, and `flock /var/mnt/scratch/heavy-run.lock sh tools/test/course-db.sh` pass on the candidate. `git ls-files 'entries/*/instructions.md'` emits no paths. Inspect a tracked-tree search for the filename, state/date keys, the retired anchor, selector names, and the retired keeper call. Also read every match from `git grep --cached -niw instructions -- craft` to catch bare references to the retired act. The dated matches listed in Task 1.2 and this plan account for the surviving references to the change. Confirm via diff that `faces/`, song metadata, and the surviving entry content stayed intact. Rebase, repeat checks for any moved base, and merge one reviewed Radicle patch outside the circle's hours.

### Part 2: sigil-workings, remove the retired working paths and keeper route

The Mayor charges a private hand for this part. Prepare and review
before the public merge, then land after Part 1 in the same window.
Private paths, review details, and evidence stay in the private work.
Done when private main implements the matching keeper and working-folder
contract and the Mayor has confirmation of the reviewed merge.

**Requirements**

1. Retire the working-folder file and state, leaving the other working
   data and its history available.
2. Retire the private keeper's obsolete send route and checks. Preserve
   the song send called by the new craft.

#### Task 2.1: Retire private storage and the outgoing delivery route

**Covers:** 1, 2

- [ ] In a fresh private clone, inspect `AGENTS.md`, `README.md`,
  `.agents/plugins/keeper/`, and `workings/`. Put the inventory and
  implementation steps in the private hand's brief. Update the rules
  and active checks, remove each tracked `workings/<working>/entry/instructions.md`
  and its top-level state/date keys in `workings/<working>/working.toml`,
  and preserve the other keys and files. Include unfinished, interviewed,
  and published workings in the inventory. Keep unrelated historical
  conversation records and Git history.
- [ ] Remove the retired keeper interface, tool registration, validation,
  fixture, and tests from `.agents/plugins/keeper/`. Verify the
  `send_song(working)` contract through the registered tool and
  synthetic transport tests, including names, bytes, optional lyrics
  where supported, and failures. Exercise explicit send and repeat.
  Keep changes involving private data, config, or evidence in the
  private repository or private scratch.
- [ ] Review the selected file and TOML diffs on current private main.
  Run its own checks, review outside the author's model family, and
  commit with `git commit -m 'Retire the working instructions and keep song delivery'`.
  Merge after Part 1 and before the next circle opens. Recheck a moved
  head before integrating.

Verify: The private hand verifies the exact keeper song path, the absence of the retired live inputs and routes, and the compatibility with the merged public craft. The public handoff gives the repository, part, and merge state.

## Deploy task

### D1 · escapewheel.org · deploy · Verify the next circle builds without instructions

The Mayor creates or briefs the task with the `deploy` label under the
city change, after both parts have merged and before the circle opens.
Record the first opening's public craft merge and private activation
state. Observe the first build through gathering and closing, including
the face and song handoff and any placement due. The working's folder
shows the normal new files and stage, and no new instructions file or
state/date keys. The song sends its usual package when ready. An
opening without a build keeps this task open until the build occurs.
Record the completed act and check result on the deploy task. Keep
personal working details, artifacts, and send contents private. This
is a verification task and needs no repository commit.

## Library

The release question was how to withdraw a field across distinct readers
and writers once the public reader had migrated. The sequencing follows
the remaining consumers and puts the schema and public data in one change
(library record, 1). The circle boundary supplies the cutoff, and Git
retains history. The citation is in
`pentaxis93-library: citations/escapewheel.org/2026-12-16-instructions-retired.md`.
The record lists no corrections.
