# bridges-structure: implementation plan

Slug: `bridges-structure`.
Home: escapewheel.org (`rad:z3qzBQqJpzAQnQ1NRfUXxUT7eXNb6`), a Radicle
repository and a rig of the city, default branch `main`; and `sigil-craft`
(private) for one matching change, Part 7, which is specified there.

**Spec:** `docs/superpowers/specs/2026-12-02-bridges-structure-design.md`,
cited as "the spec". Where this plan and the spec differ, the spec governs,
and the difference is a fault of this plan to be raised on the part's bead.

Revised on 2026-12-02 to the form `gc weforge-method derive` reads, so that
the Mayor derives Parts 1 to 6 into the rig's beads and convoys: each part
is headed with its repository, each task names its `Verify:` paragraph, and
each part carries the base of Task 0.1 in its first and last tasks. What the
plan builds is unchanged; the one addition is the constraint on a reference
to E.J. Gold, the operator's decision of 05:00Z that day, which the fifth
revision withdraws.

Revised again on 2026-12-02, for the operator's decision of 05:39Z that an
entry with a song says how the song was made: its Morphology holds three
groups, the Symbolic Reduction, the Horological Transmutation (the face),
and a new Sonic Transmutation (the song). Part 6 carries it
([Decision 17](#decisions-this-plan-makes)); its Requirement 12 and Tasks
6.2, 6.3, and 6.6 are what changed, and no other part's text did.

Revised a third time on 2026-12-02, so that `site song` holds the rule for
a bare MP3 exactly as WeForge's server holds it: clause 3 of the contract
between this change and weforge-infra's song-hosting, every frame walked to
the file's end. The spec's lines on the rule changed with it. Part 6's
Requirement 3 and Task 6.1 are what changed, and no other part's text did.

Revised a fourth time on 2026-12-03, to the operator's correction of 03:32Z
that logging has not been designed and that this does not mean nothing will
ever be collected. The spec's fifth record now states only what is settled,
and this plan follows it: the Global Constraint on other hosts, the record's
file name, and Task 6.6's Step 2 are what changed, and no other part's text
did.

Revised a fifth time on 2026-12-03, for the liaison's correction of 23:19Z
to 23:25Z on 2 December that withdrew the constraint on a reference to E.J.
Gold, which the first revision added: no part names a list of such
references or holds its deploy for the operator's approval of one, and the
operator reads the E.J. Gold links on the live pages instead. The note
below on going live and the Global Constraints are what changed, the
withdrawn constraint kept beside the one that supersedes it, and no part's
text did. The spec never held the constraint and is unchanged.

> **For agentic workers:** REQUIRED SUB-SKILL: Use
> superpowers:subagent-driven-development (recommended) or
> superpowers:executing-plans to implement this plan task-by-task. Steps
> are plain list items, since derive leaves a checkbox's line out of a
> task's bead; a convoy tracks a task by its bead.
>
> **Each part is a patch of its own that lands on `main` and goes live by
> the next `site publish`.** That is the operator's decision of 2 December
> 2026 (02:14Z): each part goes live as it lands, with no separate
> approval, and the operator judges it on the live site. A part's patch is
> merged only after its review passes, and nothing of this change lands
> before `wheel-chords` is live. A part that adds a reference to E.J. Gold
> goes live as it lands like any other, by the constraint below that
> supersedes the exception this note first named.
>
> The code is the authority on what is built. Each task names its intent,
> its files, the code that fixes its interfaces, and its checks; the files
> themselves hold the rest.

**Goal:** escapewheel.org is easy to enter without ceasing to be what it is:
every entry leads with the experience and folds its provenance; each face
has an address where it stands alone and live; one page, Approaches,
gathers the ways to have a face; an entry may carry a song; the site reads
larger; and five decisions of architecture are recorded.

**Architecture:** the work is in the program `site` (Rust, `tools/site`),
the design system (`design/`), the page template and scripts (`site/`), the
browser tests (`tools/frames/`), and the documents. The renderer keeps the
entry's files in their list and gains a second order, the page's: the open
sections, then one `<details>` that holds the rest. A face's page is a
second template beside the page template. A song is a table in
`entry.toml`, proven by `site check`, by a new `site song`, and by
`site publish` against the live site; its audio is never in the repository.
The look changes in the tokens, and every component follows.

**Tech Stack:**

- **Rust:** edition 2024, the toolchain `rust-toolchain.toml` pins, the
  crates `site` (`tools/site`) and `tokens` (`tools/tokens`). No new crate.
  The live site is asked over HTTP by `curl`, as `git` and `rad` are run
  today.
- **CSS:** components in `design/components/`, on the tokens' custom
  properties alone.
- **Browser JavaScript:** two small modules in `site/`, each an enhancement
  a page works without.
- **Node 24 and the pinned Playwright,** for `tools/frames/test-site.mjs`,
  `pack.mjs`, and `measure-faces.mjs`; the pinned `ffmpeg-static` once, to
  make the silent fixture.

---

## Global constraints

- **Nothing lands before `wheel-chords` is live.** Every part starts from
  `main` once `wheel-chords` is merged there (Task 0.1). This plan was
  written against the branch `wheel-chords` at `5841c5b`, on which
  `render.rs` has `chord_nav`, `entries_of`, and `numbered_at`; it cites
  functions by name, never by line.
- **Every commit passes `bin/check`.** A task's own commands are its quick
  loop; run `bin/check` whole before each commit. On Babbie `cargo` builds
  on the compute host; build the tool with `sh tools/build-tool.sh site`
  and run it from `target/bin/site`. One test runs as
  `cargo test -p site --test render <name>` (or `--test check`,
  `--test publish`, `--lib`).
- **An entry written to today's standard builds and renders at every
  commit.** No part requires a new file or field of an entry.
- **Existing links to an entry's sections keep arriving:** every section
  keeps its heading's `id`, named by its file, as `#crafting`.
- **Every feed item's `<id>`, `<published>`, and `<updated>` stay exactly
  as they are on `main`.** Part 3 rewrites the items' content once, by the
  spec's [The twins and the feed](../specs/2026-12-02-bridges-structure-design.md#the-twins-and-the-feed),
  and proves the three unchanged.
- **The Installation page, its copy, and its proofs are unchanged.** So are
  the colophon's copy, the door's sentence, and `/install/`'s address. The
  page that names the maker of the faces' app stays the Installation page
  alone.
- **Nothing loads from another host, and no cookie is set,** as the
  colophon promises. No new script fetches anything but the site's own
  files, and no part adds a consent or privacy banner (the operator's
  decision of 03:32Z on 3 December 2026). This change decides nothing
  about what the site keeps about a visitor, which belongs to the design
  of the site's statistics and of its logging.
- **No still of a face** anywhere but an entry's share card.
- **No field note is lifted** into anything this change makes: an entry's
  head, its share card, its description, a tag's page, or the Approaches
  page. The statement in the head is never drawn from them.
- **The operator's copy is not reworded:** `site/copy/` keeps its words but
  for the door's line of links (Part 5) and the new
  `site/copy/approaches.md`, whose draft the spec gives. No published
  entry's prose changes.
- **No public text names an audience** (the operator's decision of
  01:50Z): no commit message, document, record, or page says whom a bridge
  is for. Each stands on its own reason.
- **Public text names `sigil-craft` and a file's path, and nothing of what
  its files hold.** Nothing of the operator's own record, no work-store
  identifier, no credential, and no private host's address in a file, a
  commit message, or a patch.
- **Withdrawn: a reference to E.J. Gold waits for the operator's approval
  of its list.** The operator decided at 05:00Z on 2 December 2026 that a
  part that adds a reference to E.J. Gold to the site names its list of
  those references, page by page, and that its deploy waits until the
  operator has approved that list, through the liaison; unlike the site's
  other changes, such a part does not go live as it lands. No reason was
  recorded. Whether the rule holds for every later reference is still to be
  asked of the operator. **No part of this plan adds such a reference:**
  the spec leaves the lineage reference to another change, and Part 6
  places no song, so no credit line is written, and no Sonic
  Transmutation but one made up for the tests, the chord's fixture, and
  the specimen, in words of their own.

  **Withdrawn, and superseded by the constraint that follows:** the
  liaison's correction of 23:19Z to 23:25Z on 2 December 2026 found that
  the decision of 05:00Z misstated the operator. It is kept here as it
  was first written.
- **A reference to E.J. Gold goes live as the rest of the site does.** No
  part names a list of its references to E.J. Gold, and no part's merge or
  deploy waits on one or on the operator's approval of it. The operator's
  purpose in asking for such a list was to check that the auto-linking
  glossary is calibrated, not to approve references, and the cheapest way
  to serve that is the live site: nothing is prepared, nothing waits, the
  work publishes as it would, and the operator reads the E.J. Gold links
  on the live pages. That reading is done once and is no process for later
  references. This is the liaison's correction of 23:19Z to 23:25Z on 2
  December 2026; the operator had asked the liaison to choose the cheaper
  way.
- **No bare `git stash`.** The stash is shared with other worktrees; set
  work aside as a commit.
- **The site's English** is American, with the serial comma, in the
  register of ADR 0006. **A commit's subject** is one imperative sentence
  with no prefix; its body gives the reason where the subject cannot.
- **A document that holds a decision of the operator's gives its date and
  reason beside the rule it sets;** a later decision stands beside the
  earlier, saying which it supersedes, and the earlier is kept.

## Decisions this plan makes

1. **Seven parts, as the spec gives them.** Parts 1 to 6 are each one
   patch to escapewheel.org's `main`; Part 7 is a change of `sigil-craft`'s
   own.
2. **The order of building.** The spec orders two pairs: Part 5 follows
   Part 4, and Part 7 follows Part 3. This plan adds one: **Part 6 follows
   Part 3.** Both rewrite the entry's section loop, its twin, and its feed
   item, and the song's place is "after Function and role and before
   Provenance", which Part 3 builds; building Part 6 on Part 3's structure
   writes that place once. The spec lets the rest land in any order;
   this narrows that permission for Part 6 alone, and the plan's mail to
   the Mayor names it. Parts 1, 2, 3, and 4 may be built at once;
   whichever lands second rebases onto the first (Task 0.1, Step 3).
3. **Convoy or hand, per part** (see [How each part is built](#how-each-part-is-built)):
   Parts 1 to 6 by convoy, Part 7 by a hand.
4. **An ADR takes the next number free on `main` when its part lands.**
   `wheel-chords` adds 0008. A part that writes a new record names it
   `NNNN-<slug>.md` with the next number free on `main` at its last rebase,
   and its README row with it; if another part's record took that number
   first, the rebase renumbers the later one, file, title line, and row.
5. **The page's order is a second list beside the files' list.**
   `source::SECTIONS` stays the list of an entry's files and their labels.
   `source::OPEN` and `source::PROVENANCE` give the page's order by file.
6. **A region of links is `Links::region`, closed by `Links::close`.** It is
   what a fold already does inside `render_events`, made callable, so that
   Provenance links on its own and the Morphology's inner fold is a region
   within it.
7. **The stacking point of an entry is 1024 px.** Measured on 2026-12-02 in
   the pinned Chromium: Source Serif 4 at the new body size, 21 px, sets
   running prose (an entry's Field notes and Function) at 9.91 px a
   character on average, so a 45-character line is about 446 px. The page's
   side padding (2 × 24 px), the face's column (460 px), and the gap
   (64 px) leave 446 px for the text at 1018 px; the next round width is
   1024. So an entry stacks at `max-width: 1024px` and sets its face beside
   its text from 1025 px, where the text has 453 px, about 45.7 characters.
   At the frame's full 1280 px the text column is 756 px, which holds the
   measure's 66ch (726 px at 21 px).
8. **The navigation's tracking on a phone is .1em, and its gap
   `--space-2`, spread across the row.** Measured the same day: at the new
   phone label size, 13 px, the four words at .16em with the 24 px gap are
   385 px wide, over the 328 px a 360 px screen leaves; at .1em with an
   8 px gap they are 312 px. The row is spread with
   `justify-content: space-between`, so the slack falls between the words.
   The labels' tracking under 720 px goes from .16em to .12em.
9. **A theme can be applied by a class.** `tokens::css` writes, after each
   theme's media block, the same declarations under `.theme-<name>`, so
   that the face's page takes the dark inks by `<html class="theme-dark">`
   whatever the viewer prefers. A contrast pair may name the one theme it
   holds in, `"theme": "dark"`, since the line's ink on the dial's black is
   drawn in the dark theme alone.
10. **The small faces' size is a token,** `geometry.face-small` (112 px;
    88 px under 720 px, set where `00-base.css` sets the phone's type), and
    the Five Domains figure's is `geometry.figure` (560 px). A chord's
    least size, `geometry.face-least`, rises in proportion from 64 to
    75 px.
11. **The door's face is drawn in the large well's bezel and with no minute
    track:** the markup stays `small()`'s, a well without `well-large`, so
    `face.js` draws no track, and `60-home.css` gives it
    `--dial-size: calc(var(--geometry-dial) / 2)` and the 8 px ring.
12. **The face's page is `site/templates/face.html`,** a second template,
    filled by the same `fill`. Its scripts are `face.js` and
    `site/alone.js`; its stylesheet is the site's.
13. **The script that opens Provenance for a link is `site/unfold.js`,**
    a module of a dozen lines, loaded by an entry's page alone.
14. **The live site is asked through a trait, `Served`,** as the forge is
    through `Radicle`: its live form runs `curl`, and the tests a stand-in
    that records each request.
15. **The site's weight is measured by `render::weigh(out, ceiling)`,**
    which `render` calls with `CEILING` (112 MiB) when not a preview, and
    which the test calls on a made-up directory with a small ceiling.
16. **The words this plan adds that are copy** are drafts for the
    operator to change on the live site: the colophon's line for
    Approaches, its line in `llms.txt`, and the Approaches page's
    description and its links (Part 5); the face's page's title and
    description (Part 4); and the Song's label "The audio, as MP3" in the
    twin (Part 6). Each is marked where it is written.
17. **The Sonic Transmutation folds as the Horological does, and Part 6
    carries it.** By the operator's decision of 05:39Z on 2 December 2026,
    an entry with a song holds in its Morphology three groups: the
    Symbolic Reduction, which the face and the song share; the Horological
    Transmutation, the face's making; and the Sonic Transmutation, the
    song's. The operator's reason: the face and the song are two sigils from
    one reduction, so the record shows both makings side by side, and later
    songs read the earlier songs' sound from the published entries. An
    entry without a song is unchanged, and the Song section stays as the
    spec has it.
    - **It folds.** The two makings are siblings, so they are set alike:
      the list under "Sonic Transmutation" is closed under a line of its
      items' leads, as the list under "Horological Transmutation" is. The
      reason for the first fold, of 1 December 2026, holds for the second
      as it does for the first: the prose after it comes closer on a phone,
      and the record stays whole on the page. Left open, the song's making
      would stand forward of the face's, which is the opposite of side by
      side.
    - **Each fold links on its own.** `render_events` begins a region of
      links at each fold, so each of the two links a term at its first use
      within it, as Part 3 has every fold do within Provenance. Part 3's
      text needs no change for a second fold.
    - **`markdown::FOLD` becomes `markdown::FOLDS`,** the two labels, and
      `render_linked_folding` takes a list of labels. What a fold sets is
      named by its label alone; what the Sonic Transmutation lists is
      `suno-sigils`' to define, and its line names whatever items it has.
    - **`site check` pairs the group with the song.** An entry with a
      `[song]` holds a Sonic Transmutation with its list, once, and an
      entry without one holds none, so that every published song says how
      it was made, as the operator's reason needs. This is new: an entry
      may otherwise leave its Morphology out, and one with a song may not.
      The group's place among the three is the text's, and the check does
      not hold it.
    - **The spec stands as approved.** Its account of the site as it
      stood says "One fold exists", and its design speaks of the
      Morphology's inner fold, in the singular. For an entry with a song
      there are two, by the later decision; each is set, linked, and
      searched as the spec sets the one, and each is a region within
      Provenance as the spec has the one be. So the spec is read fold by
      fold, and is not edited.
    - **Part 6, not Part 3.** The group exists only beside a song, and
      Part 6 is where a song first can be; Part 6 follows Part 3, whose
      regions take a second fold as they take the first. So the rule, the
      check, and the rendering land together, and only Part 6 is derived
      again.

## How each part is built

The Mayor's facts: escapewheel.org is a rig, and its parts may be built by
convoy through the city's pool, whose implement route is Sonnet and whose
review is Opus; `sigil-craft` is not a rig, so its part is worked by a hand
from the escapewheel.org rig.

| Part | Built by | Why |
|---|---|---|
| 1. The agents' record | convoy | One record and one test, whose words and assertions this plan gives. Merging to `main` and going live when it lands is what the spec wants. |
| 2. The look | convoy | Every number is fixed by the spec's table and by Decisions 7, 8, and 10; the stills and the faces' load are artifacts the review reads. It goes live as it lands. |
| 3. The entry | convoy | Every interface and test is fixed here, and the one rewrite of the feed is proven by a comparison with the base. It goes live as it lands. |
| 4. The face at its own address | convoy | A new template and two small modules, fixed here, with browser tests; it goes live as it lands. |
| 5. Approaches | convoy, after Part 4 is merged | Its copy is the spec's draft and its list is computed; the quotation is guarded byte for byte. |
| 6. The song | convoy, after Part 3 is merged | The site's side alone: the format, its proofs, and its rendering, with a silent fixture; no real song is placed. |
| 7. The entry standard | hand | `sigil-craft` is private and not a rig; its change is specified inside it, after Part 3 is live. |

A convoy's patch merges to `main` after its review passes; then
`site publish` runs from a clean checkout of the seed's canonical `main`
([docs/site.md](../../site.md#publishing)), and the part is live. The daily
entry goes up between parts as it does now.

## File structure

| File | Part | What changes |
|---|---|---|
| `docs/adr/NNNN-agents-are-first-class-visitors-served-at-full-depth.md` | 1 | create |
| `tools/site/tests/render.rs` | 1–6 | the tests of each part |
| `design/tokens.json` | 2 | the type scale, `geometry.face-small`, `geometry.figure`, `geometry.face-least` |
| `design/components/00-base.css` | 2 | the phone's sizes; the labels' tracking |
| `design/components/10-frame.css` | 2 | the frame's 1280; the navigation on a phone |
| `design/components/30-well.css`, `50-data.css` | 2 | the keys grow with their label |
| `design/components/40-entry.css` | 2, 3 | the stacking point (2); the statement in the head, Provenance (3) |
| `design/components/60-home.css` | 2 | the door's face |
| `design/components/70-wheel.css`, `72-chord.css`, `85-tags.css` | 2 | the small faces and the figure by their tokens |
| `design/README.md`, `design/specimen/specimen.html` | 2–6 | the scale (2); each new component in the part that adds it |
| `tools/frames/test-site.mjs` | 2–6 | the browser tests of each part |
| `tools/site/src/source.rs` | 3, 6 | `OPEN`, `PROVENANCE`, `Entry::open`, `Entry::provenance`, `Entry::statement` (3); `Song`, `Entry::lyrics`, `Settings::audio` (6) |
| `tools/site/src/markdown.rs` | 3, 5, 6 | `opening_quote`, `Links::region`, `Links::close` (3); `quotes` (5); `FOLDS` in place of `FOLD`, `SONIC`, `folded` (6) |
| `tools/site/src/render.rs` | 3–6 | the entry's page, twin, feed, and search text (3); the face's page and the entry's row (4); Approaches (5); the song and the weight (6) |
| `site/unfold.js` | 3 | create |
| `docs/adr/NNNN-an-entry-leads-with-the-experience-and-folds-its-provenance.md` | 3 | create |
| `site/templates/face.html`, `site/alone.js`, `design/components/89-alone.css` | 4 | create |
| `tools/tokens/src/lib.rs`, `design/contrast.json` | 4 | the class theme; a pair's theme |
| `docs/adr/0004-…` | 4 | amended in place |
| `site/copy/approaches.md`, `design/components/88-approaches.css` | 5 | create |
| `site/copy/door.md` | 5 | the line of links repointed |
| `tools/site/src/check.rs` | 5, 6 | the copy's page and its quotation (5); the song's rules, the Sonic Transmutation beside a song alone, and audio under `entries/` (6) |
| `tools/site/src/song.rs` | 6 | create: what `site song` examines, the trait `Served`, and its live form |
| `tools/site/src/main.rs`, `publish.rs`, `preview.rs` | 6 | `site song`; the publish's proof; the preview's `--audio` |
| `site/site.toml` | 6 | `audio = "/audio"` |
| `design/components/42-song.css` | 6 | create |
| `tools/test/song/silence.mp3` | 6 | create: the silent fixture |
| `tools/test/chord-site.sh`, `tools/frames/serve.mjs` | 6 | a song in the made-up Wheel, with its Morphology's three groups; `.mp3`'s type |
| `docs/adr/NNNN-a-song-s-audio-is-kept-outside-the-repository-and-named-by-its-bytes.md`, `docs/adr/NNNN-the-site-loads-nothing-from-another-host-and-sets-no-cookies.md` | 6 | create |
| `docs/site.md`, `docs/new-entry.md`, `README.md`, `docs/superpowers/specs/2026-11-25-sigil-library-design.md` | 2–6 | each in the part that changes what it describes |

## Before every part

Each part's first task carries Steps 1 and 2 below, and its last task
Step 3, so that a convoy's first step holds the stop.

#### Task 0.1: the base

**Files:** none.

- **Step 1: See that `wheel-chords` is live.**

  ```sh
  git fetch rad
  git grep -q 'fn chord_nav' rad/main -- tools/site/src/render.rs && echo chords-landed
  ```

  Expected: `chords-landed`. Without it, stop: the part waits, and its
  bead says so.
- **Step 2: Branch from `main`** as `bridges-<n>-<word>` (as
  `bridges-3-entry`), and run `bin/check`. Expected:
  `bin/check: everything passes`. Then keep the base's rendering, which
  later steps compare with: `target/bin/site render --preview --out target/base`.
- **Step 3: Before the patch lands,** rebase onto `rad/main` again and
  run `bin/check`. Where another part of this change landed first,
  resolve with both kept, renumber an ADR by Decision 4, and run
  `bin/check` once more.

---

### Part 1: escapewheel.org, the agents' record

**Built by:** convoy. **Depends on:** `wheel-chords` live.

The record that agents are first-class visitors, served at full depth, and
the test that holds an entry's twin to every section the entry holds. No
page changes.

**Requirements**

1. An ADR, by ADR 0001's form, records the decision with the operator's
   reason, its rule, its scope, and its consequence, by the spec's
   [The records](../specs/2026-12-02-bridges-structure-design.md#the-records),
   item 2.
2. The README's index gains its row.
3. A test holds that an entry's twin carries every section the entry holds,
   each under its label as a heading, with every line of its text.

#### Task 1.1: the twin holds every section

**Covers:** 3

Verify:
`cargo test -p site --test render an_entrys_twin_holds_every_section_it_holds`
passes, and `bin/check` passes.

**Files:**
- Test: `tools/site/tests/render.rs`

- **Before Step 1, the base (Task 0.1, Steps 1 and 2).** See that
  `wheel-chords` is live:

  ```sh
  git fetch rad
  git grep -q 'fn chord_nav' rad/main -- tools/site/src/render.rs && echo chords-landed
  ```

  Expected: `chords-landed`. Without it, stop: the part waits, and its
  bead says so. Then branch from `main` as `bridges-1-record`, and run
  `bin/check`. Expected: `bin/check: everything passes`. Then keep the
  base's rendering, which later steps compare with:
  `target/bin/site render --preview --out target/base`.
- **Step 1: Write the test.**

  ```rust
  /// Agents are first-class visitors (the operator's decision of
  /// 2026-12-02): an entry's twin carries every section it holds, each
  /// under its label, whole, whatever the page folds.
  #[test]
  fn an_entrys_twin_holds_every_section_it_holds() {
      let s = site();
      common::two_parts(s.path());
      entry(s.path(), 0, "salt-and-void", "Salt & Void");
      for (file, _) in site::source::SECTIONS {
          common::write(
              s.path(),
              &format!("entries/0-salt-and-void/{file}"),
              &format!("The {file} section's first line.\n\nIts second paragraph, of {file}.\n"),
          );
      }
      let out = s.path().join("out");
      rendered(s.path(), &out, true);
      let twin = fs::read_to_string(out.join("entries/0-salt-and-void/index.md")).unwrap();
      for (file, label) in site::source::SECTIONS {
          assert!(twin.contains(&format!("\n## {label}\n")), "{label} is a heading: {twin}");
          for line in [
              format!("The {file} section's first line."),
              format!("Its second paragraph, of {file}."),
          ] {
              assert!(twin.contains(&line), "{line} is in the twin: {twin}");
          }
      }
  }
  ```

- **Step 2: Run it.** `cargo test -p site --test render an_entrys_twin_holds_every_section_it_holds`.
  Expected: PASS, since the twin carries every section today. The test
  holds the rule from here on; Parts 3 and 6 keep it passing.
- **Step 3: Commit.**
  `git commit -am "Hold an entry's twin to every section the entry holds"`

#### Task 1.2: the record

**Covers:** 1, 2

Verify: `bin/check` passes, and the record's row stands at the top of the
README's index.

**Files:**
- Create: `docs/adr/NNNN-agents-are-first-class-visitors-served-at-full-depth.md`
- Modify: `README.md` (the index)

- **Step 1: Write the record,** in the form of `docs/adr/0008-…`:
  the title "Agents are first-class visitors, and the site serves them at
  full depth"; Date 2026-12-02; Status Accepted, recorded from the spec;
  **Context:** the site already serves a Markdown twin of every page of
  text, `llms.txt`, and a search index that can be read whole, and no
  record says why or binds what follows; this change folds sections and
  adds controls and scripts. **Decision:** the operator's, about 01:32Z on
  2 December 2026, with its reason as the spec gives it ("agents read the
  site, and it serves every reader fully"); the rule (every page of text
  has a twin from the same sources; `llms.txt` lists them; the twins link
  one another; the search index can be read whole; a fold, a control, or a
  script never takes text or a link out of a twin); and its scope (pages of
  text; a view that holds no text of the site's, as a face's own address,
  names its entry as canonical and the entry's twin as its text
  alternate, and the search page and the page for a missing address have
  none). **Consequences:** a change that adds a page of text, or a section
  to one, adds its twin and its lines in `llms.txt` and the sitemap in the
  same change; the test of Task 1.1 holds every section of an entry to be
  in its twin. The record names no audience but agents, which the
  decision itself names.
- **Step 2: Add its row** at the top of the README's table, with the
  date 2026-12-02 and status Accepted.
- **Step 3: Check and commit.** `bin/check`, then
  `git add docs/adr README.md && git commit -m "Record that agents are first-class visitors, served at full depth"`

- **Before the patch lands (Task 0.1, Step 3),** rebase onto `rad/main`
  again and run `bin/check`. Where another part of this change landed
  first, resolve with both kept, renumber a record of `docs/adr/` whose
  number that part took, its file, title line, and README row (Decision 4),
  and run `bin/check` once more.

**Part 1 is complete when** its patch is merged to `main`, `site publish`
has run from canonical `main`, and the record is in the README's index.

---

### Part 2: escapewheel.org, the look

**Built by:** convoy. **Depends on:** `wheel-chords` live.

Every size rises, the frame widens, the door's face is larger, and the
small faces and the figure follow, all in the design system's tokens.

**Requirements**

1. The type tokens take the spec's values, wide and under 720 px:
   label 14/13, note 15/14, data 16/15, number 17/16, body 21/19, lead
   26/22, part 32/27, opening 34/28, title 46/38.
2. The frame is 1280 px wide and centered; the measure stays 66ch.
3. An entry stacks at 1024 px and below (Decision 7); its face stays
   sticky beside the text from 1025 px where the window is 760 px tall.
4. The door's face is 213 px, half `geometry.dial`, in the 8 px bezel,
   with no minute track; beside the door's text on a wide screen, above it
   under 720 px.
5. The small faces are `geometry.face-small`, 112 px, and 88 px under
   720 px; `geometry.face-least` is 75 px; the Five Domains figure is
   `geometry.figure`, 560 px.
6. The forms' control, the share key, and (from Part 4) the Full screen key
   grow with their label.
7. Under 720 px the navigation's four words hold one row at 360 px
   (Decision 8), and the labels' tracking is .12em.
8. Nothing else changes: the palette, the families, the space scale, the
   measure's 66, the beat, and the dial's 426.
9. `design/README.md` and the specimen show the scale; the site's design
   of 25 November records beside its sizes the later decision.

#### Task 2.1: the tokens

**Covers:** 1, 5, 8

Verify:
`sh tools/build-tool.sh tokens && target/bin/tokens check design/tokens.json --dark design/tokens.dark.json --pairs design/contrast.json`
exits 0, and `bin/check` passes.

**Files:**
- Modify: `design/tokens.json`
- Modify: `design/components/00-base.css` (the block `@media (max-width: 720px)`)

- **Before Step 1, the base (Task 0.1, Steps 1 and 2).** See that
  `wheel-chords` is live:

  ```sh
  git fetch rad
  git grep -q 'fn chord_nav' rad/main -- tools/site/src/render.rs && echo chords-landed
  ```

  Expected: `chords-landed`. Without it, stop: the part waits, and its
  bead says so. Then branch from `main` as `bridges-2-look`, and run
  `bin/check`. Expected: `bin/check: everything passes`. Then keep the
  base's rendering, which later steps compare with:
  `target/bin/site render --preview --out target/base`.
- **Step 1: Set the type tokens** to the wide values of Requirement 1,
  each `$value.value`, in `design/tokens.json`. Add, under `geometry`:

  ```json
  "face-small": {
    "$type": "dimension",
    "$description": "A small face: the map's, a ledger's, a chord's, and a tag's page's.",
    "$value": { "value": 112, "unit": "px" }
  },
  "figure": {
    "$type": "dimension",
    "$description": "The Five Domains figure's widest, which its lettering, drawn in its own units, follows.",
    "$value": { "value": 560, "unit": "px" }
  }
  ```

  and set `face-least` to 75.
- **Step 2: Set the phone's sizes** in `00-base.css`'s block, every one
  of Requirement 1's narrow values, and `--geometry-face-small: 88px`:

  ```css
  body { padding-inline: var(--space-4); --type-label: 13px; --type-note: 14px; --type-data: 15px; --type-number: 16px; --type-body: 19px; --type-lead: 22px; --type-part: 27px; --type-opening: 28px; --type-title: 38px; --geometry-face-small: 88px; }
  ```
- **Step 3: Check.**

  ```sh
  sh tools/build-tool.sh tokens
  target/bin/tokens check design/tokens.json --dark design/tokens.dark.json --pairs design/contrast.json
  ```

  Expected: exit 0.
- **Step 4: Commit.**
  `git commit -am "Raise every type size, the smallest most, and give the small faces and the figure tokens"`

#### Task 2.2: the frame, the navigation, and the entry's stacking

**Covers:** 2, 3, 7

Verify: `bin/check` passes, with Step 1's browser tests of the navigation's
row, the frame's width, and the stacking point among its tests.

**Files:**
- Modify: `design/components/10-frame.css`, `00-base.css`, `40-entry.css`
- Test: `tools/frames/test-site.mjs`

- **Step 1: Write the browser tests,** in `test-site.mjs`, on
  `target/check-a`, after the frame's existing tests:
  - at 360 × 740 and at 390 × 844, on `/`, an entry, `/glossary/`, and
    `/install/`: the four links of `.frame-head nav` share one
    `getBoundingClientRect().top`, and
    `document.documentElement.scrollWidth <= innerWidth`;
  - at 1280 × 900, `.frame`'s width is 1232 (1280 less the body's 2 × 24),
    and at 1600 × 900 it is 1280 and centered (its left equals its right
    margin, within a pixel);
  - on `/entries/9-unison/` at 1025 × 900 the `.entry-face` and the
    `.entry-body` share a row (the face's right edge is left of the body's
    left edge), and at 1024 × 900 the body stands below the face.
- **Step 2: Run them.** `bin/check` (the browser tests read its
  rendering). Expected: FAIL at the frame's width and the stacking point.
- **Step 3: Implement.** `.frame { max-width: 1280px; }`. In
  `10-frame.css`'s `@media (max-width: 720px)`:

  ```css
  .frame-head nav { justify-content: space-between; gap: var(--space-2); }
  .frame-head nav a { letter-spacing: .1em; }
  ```

  The labels' tracking on a phone: each rule that sets `.16em` on a
  label's mono sets `.12em` in its own component's `@media (max-width: 720px)`
  block, since a rule in `00-base.css` cannot reach a selector that sets
  its own. They are `.label` (`00-base.css`), `.foot-path`, `.foot-line .feed`,
  and `.skip` (`10-frame.css`), `.tags dt` (`40-entry.css`), `.forms button`
  (`30-well.css`), and `.method h2` where it sets one;
  `grep -n 'letter-spacing: .16em' design/components/*.css` finds any
  other, and each found takes the same. In `40-entry.css`, every
  `961px` becomes `1025px` and `max-width: 960px` becomes
  `max-width: 1024px`; the comment over it becomes "Below 1025px the text
  column beside a 460px face would fall under about 45 characters of the
  body's size, so the entry stacks (Decision 7 of the bridges-structure
  plan)." Search the other components for the old point:
  `grep -rn '96[01]px' design/components`, and move each that belongs to
  the entry's stacking, among them `72-chord.css`'s
  `@media (max-width: 960px)`.
- **Step 4: Check.** `bin/check`. Expected: pass.
- **Step 5: Commit.**
  `git commit -am "Widen the frame to 1280 and stack an entry where its text would fall under 45 characters"`

#### Task 2.3: the door's face, the small faces, and the figure

**Covers:** 4, 5

Verify: `bin/check` passes, with Step 1's browser tests of the door's face,
the small faces, and the figure, and the chord's existing test on
`target/check-chord`.

**Files:**
- Modify: `design/components/60-home.css`, `70-wheel.css`, `72-chord.css`, `85-tags.css`
- Test: `tools/frames/test-site.mjs`

- **Step 1: Write the browser tests,** on `target/check-a`:
  - at 1280 × 900 on `/`, `.door .dial` is 213 × 213 and stands left of
    `.door-copy`, whose top is within the dial's height; at 390 × 844 the
    dial is 213 wide and stands above `.door-copy`;
  - `.door .dial .ticks` does not exist once the door's well is
    `data-state="drawn"`;
  - at 1280 × 900 every `.domains .dial` on `/` is 112 wide, and at
    390 × 844 it is 88;
  - at 1280 × 900 `.wheel-figure .dial-figure` is 560 wide;
  - the chord's existing test, a chord of two in one row on a phone, still
    passes on `target/check-chord`.
- **Step 2: Run them.** Expected: FAIL at each size.
- **Step 3: Implement.** In `60-home.css`:

  ```css
  .door { --dial-size: calc(var(--geometry-dial) / 2); --dial-ring: 8px; display: flex; align-items: center; gap: var(--space-8); margin-top: var(--space-6); }
  ```

  dropping the door's `max-width` to the measure only on `.door-copy`, so
  that the copy keeps its 66ch and the face stands outside it; and under
  720 px `.door { flex-direction: column; align-items: flex-start; gap: var(--space-6); }`.
  In `70-wheel.css` and `72-chord.css`, each `--dial-size: 96px` becomes
  `--dial-size: var(--geometry-face-small)`, and the phone's
  `--dial-size: 80px` lines go, since the token's phone value stands in
  `00-base.css`. `.dial-figure`'s `max-width: 460px` and
  `.wheel-figure`'s `minmax(0, 460px)` become `var(--geometry-figure)`.
  `85-tags.css` follows where it sets a small face's size.
- **Step 4: Check.** `bin/check`. Expected: pass.
- **Step 5: Commit.**
  `git commit -am "Draw the door's face at half the dial, and the small faces and the figure by their tokens"`

#### Task 2.4: the keys

**Covers:** 6

Verify: `bin/check` passes, with the forms' test reading the keys' height
from the label's size.

**Files:**
- Modify: `design/components/30-well.css` (`.forms button`), `50-data.css` (`.share`)

- **Step 1: Size each key by its label:** `.forms button` takes
  `min-height: calc(var(--type-label) * 2.5); padding: 0 calc(var(--type-label) * 1.25);`
  and under a coarse pointer `min-height: max(40px, calc(var(--type-label) * 3));`;
  `.share`'s `min-height: 30px` becomes
  `min-height: calc(var(--type-data) * 2.25)`, and its button's padding
  follows the same rule.
- **Step 2: Update the forms' test.** `test-site.mjs` asserts that
  under a fine pointer the forms' keys are exactly 28 px
  (`keys.every(h => h === 28)`); the keys are now the label's size times
  2.5, 35 px at the wide label's 14 px, so the assertion reads the
  label's size from `getComputedStyle` and expects that times 2.5, within
  half a pixel. The coarse pointer's test (`>= 40`) stands.
- **Step 3: Check.** `bin/check`. Expected: pass.
- **Step 4: Commit.** `git commit -am "Let the keys grow with their label"`

#### Task 2.5: the specimen, the documents, the stills, and the load

**Covers:** 9

It carries the spec's proofs of the look as well.

Verify: `bin/check` passes; Step 3's stills have been read and what they
showed fixed; and Step 4's eight tables of the faces' load stand in the
patch's description.

**Files:**
- Modify: `design/README.md`, `design/specimen/specimen.html`
- Modify: `docs/superpowers/specs/2026-11-25-sigil-library-design.md`
- Modify: `docs/site.md` where it gives a size

- **Step 1: The specimen** shows the type scale at its new values and
  the door's face at its size; `design/README.md` names the two new
  geometry tokens in its table's words, and says the phone's sizes stand
  in `00-base.css`.
- **Step 2: The site's design of 25 November** keeps its sizes; beside
  them stands the later decision: "Superseded on 1 December 2026 by the
  operator's decision that the home page's face is clearly larger than
  then, and smaller than on its own entry page, and that the whole site
  reads larger, since at 100% zoom it looked small, the header and the
  links most of all; the sizes are those of
  [bridges-structure](2026-12-02-bridges-structure-design.md#the-look)."
  The same note stands beside the door's 96 px. Find them with
  `grep -n '96 *px\|1120\|11 *px\|18 *px' docs/superpowers/specs/2026-11-25-sigil-library-design.md`.
- **Step 3: The stills.** `bin/check`, then
  `node tools/frames/pack.mjs target/check-a <a folder outside the repository>`.
  Read the stills of the home page, an entry, a domain's page, the
  glossary, and the Installation page, wide and narrow, light and dark;
  note any text that wraps badly, a label that collides, or a page that
  scrolls sideways, and fix it in the component before going on.
- **Step 4: The faces' load,** before and after:

  ```sh
  target/bin/site preview --port 8461 &   # once on the base branch, once on this
  node tools/frames/measure-faces.mjs http://127.0.0.1:8461/ wide 5
  node tools/frames/measure-faces.mjs http://127.0.0.1:8461/ phone 5
  node tools/frames/measure-faces.mjs http://127.0.0.1:8461/entries/9-unison/ wide 5
  node tools/frames/measure-faces.mjs http://127.0.0.1:8461/entries/9-unison/ phone 5
  ```

  Put the eight tables in the patch's description. A face drawn later
  after than before by more than the spread of its own loads is named
  there, for the review.
- **Step 5: Commit.**
  `git commit -am "Show the new scale in the specimen, and record beside the site's design the decision that supersedes its sizes"`

- **Before the patch lands (Task 0.1, Step 3),** rebase onto `rad/main`
  again and run `bin/check`. Where another part of this change landed
  first, resolve with both kept, renumber a record of `docs/adr/` whose
  number that part took, its file, title line, and README row (Decision 4),
  and run `bin/check` once more.

**Part 2 is complete when** its patch is merged after its review, which
has read the stills and the load; `site publish` has run; and the live
home page's door shows its face at 213 px.

---

### Part 3: escapewheel.org, the entry

**Built by:** convoy. **Depends on:** `wheel-chords` live.

Every entry meets its reader with the experience first: the head with the
working's statement, the face, the Field notes, then the Function; the
rest in one closed disclosure, Provenance. The twin and the feed take the
same order, whole and open.

**Requirements**

1. **The statement.** Where an entry's `formulation.md` opens with a block
   quote, the head sets that quote, verbatim and whole, between two fine
   rules, as `.section blockquote` sets it, after the station's line and
   before the day published. A block quote later in the file is never
   taken. With no `formulation.md`, or one that opens otherwise, the head
   is today's. The statement links no term and is left out of the search
   text.
2. **The order.** After the face and its data, the chord, and the tags:
   Field notes, then Function and role, each open, under its heading and
   anchor as today.
3. **Provenance.** Then one `<details class="provenance">`, closed, whose
   `<summary>` reads "Provenance · " and then the labels of the sections it
   holds, in order; it holds Operational synthesis, Formulation, Morphology,
   and Reflections, those the entry has, each set exactly as today, the
   Morphology with its inner fold. An entry that holds none of the four has
   no disclosure.
4. **Links into it.** `site/unfold.js`, loaded by an entry's page: on
   arrival and on each `hashchange`, where the address names an element
   inside a closed `<details>`, it opens every closed `<details>` that
   holds the element, from the outside in, and brings the element into
   view. The disclosure opens with no script.
5. **Terms.** The open page is one region; Provenance is a region of its
   own (`Links::region`); the Morphology's inner fold is a region within
   Provenance. A term links at its first use in each.
6. **Search.** An entry stays one record whose text holds every word of
   every section; the disclosures' lines and the head's statement are
   left out.
7. **The twin.** Its facts; then the statement, as the block quote it is;
   then Field notes and Function and role, each under `## <label>`; then a
   line, the same as the disclosure's line; then the four, each under
   `## <label>`. Nothing is folded.
8. **The feed.** Each item's content takes the twin's order: the chord's
   line where it has one, the statement, the two open sections, the
   Provenance line as a paragraph, and the four. Every item's `<id>`,
   `<published>`, and `<updated>` are as on `main`.
9. **The record** of experience first, and the documents: `docs/site.md`,
   `docs/new-entry.md`, the site's design of 25 November, the README's
   index.

#### Task 3.1: the page's order and the statement, in the sources

**Covers:** 1, 2, 3

Of these, it gives the model.

Verify: `cargo test -p site --lib` passes, with Step 1's tests, and
`bin/check` passes.

**Files:**
- Modify: `tools/site/src/source.rs`, `tools/site/src/markdown.rs`
- Test: `tools/site/src/markdown.rs` (its `tests` module), `tools/site/src/source.rs` (its `tests` module, or `tools/site/tests/check.rs` where the module has none)

- **Before Step 1, the base (Task 0.1, Steps 1 and 2).** See that
  `wheel-chords` is live:

  ```sh
  git fetch rad
  git grep -q 'fn chord_nav' rad/main -- tools/site/src/render.rs && echo chords-landed
  ```

  Expected: `chords-landed`. Without it, stop: the part waits, and its
  bead says so. Then branch from `main` as `bridges-3-entry`, and run
  `bin/check`. Expected: `bin/check: everything passes`. Then keep the
  base's rendering, which later steps compare with:
  `target/bin/site render --preview --out target/base`.
- **Step 1: Write the failing tests.**

  ```rust
  // markdown.rs
  #[test]
  fn the_quote_that_opens_a_text_is_its_first_block() {
      assert_eq!(
          opening_quote("> THIS MY WISH\n> ONE BELL\n\nThe prose.\n"),
          Some("> THIS MY WISH\n> ONE BELL\n")
      );
      assert_eq!(opening_quote("The prose.\n\n> A later quote\n"), None);
      assert_eq!(opening_quote(""), None);
  }
  ```

  ```rust
  // source.rs
  #[test]
  fn the_page_order_is_open_then_provenance() {
      assert_eq!(OPEN, ["field-notes.md", "function.md"]);
      assert_eq!(PROVENANCE, ["synthesis.md", "formulation.md", "crafting.md", "reflections.md"]);
      // every file of SECTIONS is in exactly one of the two
      for (file, _) in SECTIONS {
          assert_eq!(OPEN.contains(&file) as u8 + PROVENANCE.contains(&file) as u8, 1, "{file}");
      }
  }
  ```

  and one that builds an `Entry` with `sections` in the files' order
  (Function, Formulation, Field notes) and asserts `open()` gives
  `[("Field notes", …), ("Function and role", …)]`, `provenance()` gives
  `[("Formulation", …)]`, and `statement()` gives the quote's Markdown
  where the formulation opens with one and `None` where it does not.
- **Step 2: Run them.** `cargo test -p site --lib`. Expected: FAIL, the
  items are not defined.
- **Step 3: Implement.**

  ```rust
  // source.rs, after SECTIONS
  /// An entry's page, in its order (the operator's decision of 2 December
  /// 2026): the sections that stand open, by file, the experience first.
  pub const OPEN: [&str; 2] = ["field-notes.md", "function.md"];

  /// The sections its Provenance holds, folded, by file, in their order.
  pub const PROVENANCE: [&str; 4] =
      ["synthesis.md", "formulation.md", "crafting.md", "reflections.md"];

  impl Entry {
      /// The sections it holds of `files`, in that order: label and text.
      fn of(&self, files: &[&str]) -> Vec<(&'static str, &str)>;
      /// Those that stand open on its page, in the page's order.
      pub fn open(&self) -> Vec<(&'static str, &str)>;
      /// Those its Provenance folds, in the page's order.
      pub fn provenance(&self) -> Vec<(&'static str, &str)>;
      /// The working's statement of intent: the block quote that opens its
      /// Formulation, as Markdown, where the Formulation opens with one.
      pub fn statement(&self) -> Option<&str>;
  }
  ```

  ```rust
  // markdown.rs
  /// The block quote that opens `text`, as its Markdown source, where
  /// `text`'s first block is one: an entry's statement of intent.
  #[must_use]
  pub fn opening_quote(text: &str) -> Option<&str>;
  ```

  `opening_quote` walks `Parser::new(text).into_offset_iter()`: where the
  first event is `Start(Tag::BlockQuote(_))`, it returns `&text[range]`
  of that event's range; otherwise `None`. Whether the range holds the
  quote's last newline is pulldown-cmark's; the test compares with
  `trim_end()` on both sides, and the twin writes the statement with
  `ensure_newline`.
- **Step 4: Check.** `cargo test -p site --lib`. Expected: PASS.
- **Step 5: Commit.**
  `git commit -am "Give an entry's page its own order beside its files' list, and find its statement"`

#### Task 3.2: regions of links

**Covers:** 5

Of this, it gives the means.

Verify: `cargo test -p site` passes, every fold test as before, and
`bin/check` passes.

**Files:**
- Modify: `tools/site/src/markdown.rs` (`Links`, `render_events`)

- **Step 1: Write the failing test,** in markdown.rs's tests: with a
  `Links` of one term, render "the term" through `links`, then open
  `let r = links.region()`, render "the term" through `r`, and
  `links.close(r)`; then render "the term" through `links` again. The
  first and the second rendering link it; the third does not; and
  `links.taken()` holds its anchor once.
- **Step 2: Run it.** Expected: FAIL, `region` is not defined.
- **Step 3: Implement.**

  ```rust
  impl Links {
      /// A region of this page that links on its own, as a fold does: at
      /// the first use of each term within it, counting for no first use
      /// outside it, since a reader who leaves it closed never meets what
      /// it holds (the operator's decision of 2026-12-01).
      #[must_use]
      pub fn region(&self) -> Self { self.page() }

      /// Ends `region`: what it linked is still the page's use, for the
      /// glossary's locators.
      pub fn close(&self, region: Self) {
          self.linked.borrow_mut().extend(region.linked.take());
      }
  }
  ```

  In `render_events`, the fold's own region becomes `links.region()` and
  its end `links.close(fold)`, with no change of behavior.
- **Step 4: Check.** `cargo test -p site`. Expected: PASS, every fold
  test as before.
- **Step 5: Commit.** `git commit -am "Make a region of links callable, as a fold's"`

#### Task 3.3: the entry's page

**Covers:** 1, 2, 3, 5, 6

Verify: `cargo test -p site` and `bin/check` pass, with Step 1's six tests,
and each existing test updated to the new order is named in the commit's
body.

**Files:**
- Modify: `tools/site/src/render.rs` (`entry_page`, `text_of`)
- Modify: `design/components/40-entry.css`
- Test: `tools/site/tests/render.rs`

- **Step 1: Write the failing tests,** each on a made-up site as the
  neighbors are:
  - `the_head_sets_the_statement_beside_the_stations_line`: `entry` writes
    `formulation.md` as "Made up for the tests.\n\n> A statement\n", which
    opens otherwise, so the head holds no `class="statement"`; rewrite it
    as "> THIS MY WISH ONE BELL\n\nThe derivation.\n" and the head holds
    `<blockquote class="statement">\n<p>THIS MY WISH ONE BELL</p>\n</blockquote>`
    after the `standfirst` and before `class="published"`; a Formulation
    whose second block is a quote gives none.
  - `the_experience_comes_first_and_provenance_is_folded`: an entry with
    all six sections renders, in this order, `id="field-notes"`,
    `id="function"`, then `<details class="provenance"><summary>Provenance · Operational synthesis · Formulation · Morphology · Reflections</summary>`,
    then `id="synthesis"`, `id="formulation"`, `id="crafting"`,
    `id="reflections"`, then `</details>`; each section's markup inside is
    byte for byte what it was (compare one section's `<section …>…</section>`
    with the base's rendering of the same source).
  - `provenance_names_only_what_it_holds`: an entry with Function,
    Formulation, and Field notes alone gives the line
    `Provenance · Formulation`; one with only Function and Field notes has
    no `class="provenance"`.
  - `the_morphologys_fold_stays_within_provenance`: the existing fold test's
    crafting source renders its `<details class="fold">` inside the
    provenance disclosure.
  - `provenance_links_its_own_first_uses`: with `TWO_TERMS`, a term used in
    Field notes and again in Operational synthesis links in both; one used
    in Operational synthesis and again in Reflections links once, in
    Operational synthesis; one used in Field notes, Morphology's open
    prose, and its fold links in all three. The glossary's locators for
    the entry hold each term once.
  - `an_entrys_search_text_keeps_every_word_but_the_lines_and_the_statement`:
    the entry's record in `assets/search.json` holds a word from each of
    the six sections and from the Morphology's fold; it holds neither
    "Provenance" nor the statement's words where only the head and the
    Formulation hold them, and holds the statement's words once, from the
    Formulation.
- **Step 2: Run them.** `cargo test -p site --test render`. Expected:
  the new tests FAIL; the existing ones that read the order of sections
  fail too, and are updated in Step 3 to the new order, each named in the
  commit's body.
- **Step 3: Implement.** In `entry_page`:

  ```rust
  /// The disclosure's label, and its line: the label, then the labels of
  /// the sections it holds, as the Morphology's fold names its items.
  const PROVENANCE: &str = "Provenance";
  fn provenance_line(labels: &[&str]) -> String; // "Provenance · Formulation · …"

  /// One section of an entry, under its heading and anchor, as today.
  fn section(entry: &Entry, label: &str, text: &str, links: &Links) -> Result<String, String>;

  /// The statement in the head, where the entry has one: its quote, set
  /// as the Formulation sets it, with no term linked.
  fn statement(entry: &Entry) -> Result<Option<String>, String>;
  ```

  `section` is the present loop's body, moved. `statement` renders
  `entry.statement()` with `markdown::render` and opens it as
  `<blockquote class="statement">`. The head writes it after the
  `standfirst`. The body is the chord, the tags, then
  `entry.open()` through `links`, then, where `entry.provenance()` is not
  empty:

  ```rust
  let region = links.region();
  // … each of entry.provenance() through `section(…, &region)` …
  links.close(region);
  format!("<details class=\"provenance\"><summary>{}</summary>\n{inner}</details>\n", escape(&provenance_line(&labels)))
  ```

  In `text_of`, add `("<blockquote class=\"statement\"", "</blockquote>")`
  to the spans left out, and say so in its comment; the disclosure's line
  is a `<summary>`, which it leaves out already. In `40-entry.css`: the
  rule `.section blockquote` becomes `.section blockquote, .entry-head .statement`
  (the statement's margin taken from the head's rhythm: `margin: 0 0 var(--space-6)`),
  and the phone's `.section blockquote { letter-spacing: .14em; }` becomes
  `.section blockquote, .entry-head .statement { letter-spacing: .14em; }`,
  and `.provenance` is set as a section's top is set (its
  `margin-top: var(--space-12)`, its hairline), with its `summary` in the
  label's mono and ink-quiet, the browser's own marker, a focus ring as
  `.fold`'s, and its sections' first `margin-top` as within the page.
- **Step 4: Check.** `cargo test -p site`, then `bin/check`. Expected:
  pass.
- **Step 5: Commit.**
  `git commit -am "Lead an entry with the experience and fold its provenance"`

#### Task 3.4: links into Provenance

**Covers:** 4

Verify: `bin/check` passes, with Step 1's browser tests, with script and
without.

**Files:**
- Create: `site/unfold.js`
- Modify: `tools/site/src/render.rs` (the entry's page loads it; `render` writes it to `assets/`)
- Test: `tools/frames/test-site.mjs`

- **Step 1: Write the browser tests,** on `target/check-a`, at 1280 ×
  900 and 390 × 844, each in a context with script and in one with
  `javaScriptEnabled: false`:
  - opening `/entries/9-unison/#crafting` leaves
    `details.provenance` open and `#crafting`'s top within the window;
  - opening it at `#function` leaves the disclosure closed;
  - a link to something inside the Morphology's inner fold opens both.
    No element there has an `id` of its own, so the test, with script,
    closes both disclosures, gives the inner fold's first item the `id`
    `probe` by `evaluate`, and sets `location.hash` to `#probe`: both
    disclosures are then open and the item is in view. This case runs
    with script alone, since without script the test cannot give the
    item an `id`;
  - by the keyboard alone, Tab reaches the disclosure's `summary`, Enter
    opens it and Enter again closes it.
- **Step 2: Run them.** `bin/check`. Expected: FAIL until the script
  and its load are in.
- **Step 3: Implement.**

  ```js
  // Opens Provenance, and any fold within it, for a link to what it
  // holds: on arrival and whenever the address changes. The HTML standard
  // has the browser do this itself, and not every browser does yet. A
  // page works without it: the disclosure is one press away.
  function unfold() {
    let id;
    try { id = decodeURIComponent(location.hash.slice(1)); } catch { return; }
    const target = id && document.getElementById(id);
    if (!target) return;
    for (let d = target.closest("details:not([open])"); d; d = d.parentElement?.closest("details:not([open])")) d.open = true;
    target.scrollIntoView();
  }
  unfold();
  addEventListener("hashchange", unfold);
  ```

  `render` copies `site/unfold.js` to `assets/unfold.js` as it copies the
  others; `entry_page` ends with
  `<script type="module" src="/assets/unfold.js"></script>` after the
  article, and `text_of` already leaves a `<script>` out.
- **Step 4: Check.** `bin/check`. Expected: pass.
- **Step 5: Commit.** `git commit -am "Open Provenance for a link to what it holds"`

#### Task 3.5: the twin and the feed

**Covers:** 7, 8

Verify: `cargo test -p site` and `bin/check` pass, with Step 1's tests, and
Step 4's comparison of the feed with the base prints `dates-unchanged`.

**Files:**
- Modify: `tools/site/src/render.rs` (`twin::entry`, `feed_content`)
- Test: `tools/site/tests/render.rs`

- **Step 1: Write the failing tests.**
  - `the_twin_takes_the_pages_order_whole`: for an entry with all six
    sections and a statement, the twin holds, in order, the facts' last
    line, the statement's `> THIS MY WISH…`, `## Field notes`,
    `## Function and role`, the line
    `Provenance · Operational synthesis · Formulation · Morphology · Reflections`,
    `## Operational synthesis`, `## Formulation`, `## Morphology`,
    `## Reflections`, and holds no `details`. Task 1.1's test still
    passes.
  - `the_feed_takes_the_same_order_and_keeps_each_items_id_and_dates`: the
    item's content holds, in order, the statement's `<blockquote>`,
    `<h2>Field notes</h2>`, `<h2>Function and role</h2>`,
    `<p>Provenance · …</p>`, then the four `<h2>`s; and its `<id>`,
    `<published>`, and `<updated>` are those the same source gives on the
    base (the test writes them out: `https://escapewheel.org/entries/0-salt-and-void/`,
    `2026-11-26T00:00:00Z`, `2026-11-26T00:00:00Z`).
- **Step 2: Run them.** Expected: FAIL on the order.
- **Step 3: Implement.** `twin::entry` writes, after the facts, the
  statement where there is one (`entry.statement()`, as written), then
  `entry.open()`, then `provenance_line` as its own paragraph and
  `entry.provenance()`, each section as now. `feed_content` takes the same
  order, the statement rendered by `markdown::render`, the line as
  `<p>…</p>`, in one region as today.
- **Step 4: Prove the feed's ids and dates against the base,** on the
  repository's own entries:

  ```sh
  target/bin/site render --preview --out target/new
  for f in target/base target/new; do
    grep -E '<(id|published|updated)>' "$f/feed.xml" > "$f.dates"
  done
  diff target/base.dates target/new.dates && echo dates-unchanged
  ```

  Expected: `dates-unchanged`. Keep the output for the patch's description.
- **Step 5: Commit.**
  `git commit -am "Give the twin and the feed the page's order, whole and open, with every item's id and dates as they went out"`

#### Task 3.6: the record and the documents

**Covers:** 9

Verify: `bin/check` passes; the record's row is in the README's index; and
an entry's stills have been read.

**Files:**
- Create: `docs/adr/NNNN-an-entry-leads-with-the-experience-and-folds-its-provenance.md`
- Modify: `README.md`, `docs/site.md`, `docs/new-entry.md`, `docs/superpowers/specs/2026-11-25-sigil-library-design.md`, `design/README.md`, `design/specimen/specimen.html`

- **Step 1: The record,** by the spec's
  [The records](../specs/2026-12-02-bridges-structure-design.md#the-records),
  item 3: the operator's decision (approved before 00:02Z and confirmed at
  02:07Z on 2 December 2026) with their reason, that the site is dense and
  hard to enter because it leads with mechanism, and the bridges are
  built by its architecture, never by simplifying its language; the order;
  the one disclosure, labeled Provenance; that nothing is removed; that
  links and search reach every section; and, beside it, the words of
  1 December 2026 it supersedes ("and nothing is moved or raised"), with
  the fold itself and the reason's last clause standing. Its README row.
- **Step 2: `docs/site.md`:** under "An entry", the page's order given
  apart from the list of its files; the statement's place in the head and
  its source, the block quote that opens `formulation.md`; Provenance and
  its line; the script for links; the regions of term links.
- **Step 3: `docs/new-entry.md`:** the routine's checks gain one, that
  the Formulation opens with the statement as a block quote, since the
  head now rests on it; a draft without one is reported among the gaps,
  and the entry is not held.
- **Step 4: The site's design of 25 November:** beside "the sections'
  one order" (`grep -n 'fixed order' …`) and beside "nothing is moved or
  raised", the later decision with its date and reason, saying which it
  supersedes; the first words are kept.
- **Step 5: The specimen and `design/README.md`** show the head's
  statement and the Provenance disclosure, closed and open.
- **Step 6: The stills.** `node tools/frames/pack.mjs target/check-a <a folder outside the repository>`;
  read an entry's stills, wide and narrow, light and dark, with
  Provenance closed as rendered, and fix in the component what reads
  badly. The review reads them too.
- **Step 7: Check and commit.** `bin/check`, then
  `git commit -am "Record that an entry leads with the experience, and bring the reference, the routine, and the site's design into line"`

- **Before the patch lands (Task 0.1, Step 3),** rebase onto `rad/main`
  again and run `bin/check`. Where another part of this change landed
  first, resolve with both kept, renumber a record of `docs/adr/` whose
  number that part took, its file, title line, and README row (Decision 4),
  and run `bin/check` once more.

**Part 3 is complete when** its patch is merged after its review, with
Task 3.5's `dates-unchanged` in its description; `site publish` has run;
and on the live site `/entries/9-unison/#crafting` opens at the Morphology
with Provenance open.

---

### Part 4: escapewheel.org, the face at its own address

**Built by:** convoy. **Depends on:** `wheel-chords` live.

Each face with a published entry has a page at `/faces/<face>/`: the face
alone on the dial's black, live, as large as the window's shorter side
allows, with one quiet line under it; a Full screen key; and a hold on the
screen's sleep. The entry's data list gains the row Full screen.

**Requirements**

1. `out/faces/<face>/index.html` is written for each entry whose face is
   kept, beside the face's tree. No other file of the tree changes.
2. The page: `<html lang="en" class="theme-dark alone">`; its ground the
   dial's black to the window's edges; one well, not `well-large`, so that
   no minute track is drawn, with no bezel, its `--dial-size`
   `min(100vw, 100dvh - <the line's height>)`, and `min(100vw, 100dvh)` in
   full-screen. Inside the well, after `.dial`, stands `.alone-line`, since
   `face.js` finds the forms' control within the well
   (`well.querySelector(".forms")`): the page's one `<h1 class="alone-name">`,
   which holds the entry's number and name as a link to its entry, since
   the render's output check refuses a page without exactly one `<h1>`;
   the forms' control, `FORMS`; and
   `<button type="button" class="full" hidden>Full screen</button>`. No
   header, footer, or frame.
3. Its head: the title `<№> <Name> · escapewheel.org`; a description
   (Decision 16's draft: "<Name>, alone and live, drawn from its code.");
   `rel="canonical"` to the entry; `rel="alternate" type="text/markdown"` to
   the entry's twin; `og:*` and `twitter:card` as the entry's, its card the
   entry's card; `<meta name="robots" content="noindex">`. It is in neither
   the sitemap nor the search index, and has no twin.
4. `site/alone.js`: shows the Full screen key where
   `document.fullscreenEnabled`, and on a press calls
   `document.documentElement.requestFullscreen()`; asks
   `navigator.wakeLock.request("screen")` where it exists, unprompted, and
   again on each `visibilitychange` to visible; says nothing and changes
   nothing where either is absent or refused.
5. In full-screen the line is hidden by the stylesheet alone:
   `:root:fullscreen .alone-line` and `@media (display-mode: fullscreen)`.
6. The entry's data list gains `<dt>Full screen</dt><dd><a href="/faces/<face>/">escapewheel.org/faces/<face>/</a></dd>`,
   the origin shown as typed, without its scheme; the twin gains the row.
7. `tokens::css` writes each theme under `.theme-<name>` too (Decision 9);
   `contrast.json` gains the line's ink on the dial's black, in the dark
   theme.
8. ADR 0004 is amended in place, by the spec's item 1.

#### Task 4.1: a theme by its class, and a pair in one theme

**Covers:** 7

Verify: `cargo test -p tokens` passes, and
`sh tools/build-tool.sh tokens && target/bin/tokens check design/tokens.json --dark design/tokens.dark.json --pairs design/contrast.json`
exits 0, the dark quiet ink on black meeting 4.5.

**Files:**
- Modify: `tools/tokens/src/lib.rs` (`css`, `Pair`, the check)
- Modify: `design/contrast.json`
- Test: `tools/tokens/src/lib.rs` (its tests)

- **Before Step 1, the base (Task 0.1, Steps 1 and 2).** See that
  `wheel-chords` is live:

  ```sh
  git fetch rad
  git grep -q 'fn chord_nav' rad/main -- tools/site/src/render.rs && echo chords-landed
  ```

  Expected: `chords-landed`. Without it, stop: the part waits, and its
  bead says so. Then branch from `main` as `bridges-4-face`, and run
  `bin/check`. Expected: `bin/check: everything passes`. Then keep the
  base's rendering, which later steps compare with:
  `target/bin/site render --preview --out target/base`.
- **Step 1: Write the failing tests:** `css` of a base and a theme
  `dark` holds, after the `@media` block, `.theme-dark {` with the same
  declarations; a pair with `"theme": "dark"` is checked in the dark theme
  alone, and a pair with no theme in both, as today; an unknown theme's
  name is refused by `parse_pairs`'s caller with a message naming it.
- **Step 2: Run them.** `cargo test -p tokens`. Expected: FAIL.
- **Step 3: Implement.** In `css`, after each theme's media block:

  ```rust
  let _ = write!(out, ".theme-{} {{\n", theme.name);
  out.push_str(&declarations(theme.tokens, "  "));
  out.push_str("}\n");
  ```

  `writeln!` writes the class's line, since `write!` with a trailing
  `\n` fails clippy's `write_with_newline`. `Pair` is parsed by hand in
  `parse_pairs` from a `serde_json::Value`: it gains
  `pub theme: Option<String>`, read there with `p.get("theme")` (a
  string or absent; any other value refused), and the tests' `Pair`
  literals gain `theme: None`. The contrast check, which is given the
  themes, skips the base where `theme` is `Some`, skips every theme but
  the one named, and refuses a pair whose theme is none of those it was
  given, as `pair 9: theme night is not a theme of this check`. Add to
  `design/contrast.json`:
  `{ "ink": "color.ink-quiet", "ground": "color.dial", "minimum": 4.5, "theme": "dark" }`.
  Update `design/README.md`'s words on `contrast.json` and on themes.
- **Step 4: Check.** `cargo test -p tokens`, then
  `sh tools/build-tool.sh tokens && target/bin/tokens check design/tokens.json --dark design/tokens.dark.json --pairs design/contrast.json`.
  Expected: pass; the dark quiet ink on black meets 4.5.
- **Step 5: Commit.**
  `git commit -am "Let a theme apply by its class, and a contrast pair hold in one theme"`

#### Task 4.2: the face's page

**Covers:** 1, 2, 3, 6

Verify: `cargo test -p site` and `bin/check` pass, with Step 1's four tests.

**Files:**
- Create: `site/templates/face.html`, `design/components/89-alone.css`
- Modify: `tools/site/src/render.rs`
- Test: `tools/site/tests/render.rs`

- **Step 1: Write the failing tests.**
  - `a_kept_face_has_a_page_of_its_own`: with an entry for Salt & Void,
    `out/faces/salt-and-void/index.html` exists; it holds
    `class="theme-dark alone"`, one `<canvas data-face="/faces/salt-and-void/"`,
    no `well-large`, exactly one `<h1`, which holds the link
    `href="/entries/0-salt-and-void/"`, and inside the `.well` after
    `.dial` the `.alone-line` with the forms' control and the `Full screen`
    key `hidden`,
    `<link rel="canonical" href="https://escapewheel.org/entries/0-salt-and-void/">`,
    `<link rel="alternate" type="text/markdown" href="/entries/0-salt-and-void/index.md">`,
    `content="noindex"`, the entry's card as `og:image`, and no
    `<header`, `<footer`, or `<nav`. The face's `resources.json` and XML
    are as before.
  - `a_face_without_a_kept_code_has_no_page`: an `unkept_entry` gives no
    `faces/<face>/index.html` in a preview.
  - `the_faces_page_is_in_no_index`: `sitemap.xml`, `llms.txt`, and
    `assets/search.json` hold no `/faces/`; no `faces/<face>/index.md`.
  - `an_entry_names_its_faces_address_as_typed`: the entry's data list
    holds `<dt>Full screen</dt><dd><a href="/faces/salt-and-void/">escapewheel.org/faces/salt-and-void/</a></dd>`,
    and its twin `- Full screen: [escapewheel.org/faces/salt-and-void/](/faces/salt-and-void/)`.
- **Step 2: Run them.** Expected: FAIL.
- **Step 3: Implement.**

  ```rust
  /// The address under which a face's code is served, and its page.
  const FACES: &str = "/faces/";
  fn face_path(face: &Face) -> String; // "/faces/<name>/"
  /// An address as a reader types it: the origin's host, then the path.
  fn as_typed(settings: &Settings, path: &str) -> String; // "escapewheel.org/faces/x/"

  /// A face's own page: the face alone and live, its line, and a head
  /// that points to its entry, where its text is. (Spec: The face at its
  /// own address.)
  fn alone_page(
      template: &str,
      entry: &Entry,
      face: &Face,
      settings: &Settings,
      card: &str,
  ) -> Result<String, String>;
  ```

  `alone_page` builds the well as `dial(face, false)` does, so that no
  track is drawn, and writes `.alone-line` inside it after `.dial`:
  `<div class="alone-line"><h1 class="alone-name"><a href="…">№ n Name</a></h1>{FORMS}<button type="button" class="full" hidden>Full screen</button></div>`.
  A helper shared with `dial` keeps the canvas's markup in one place.

  `render` reads `site/templates/face.html` beside the page template, and
  for each kept entry writes `faces/<face>/index.html` after `copy_face`,
  once the entry's card is named. The template is the page template's head,
  less the feed's link and the frame's body, plus
  `<meta name="robots" content="noindex">`, `<meta name="theme-color" content="#000000">`,
  and `<html lang="en" class="theme-dark alone">`; its body is
  `<main class="alone">{{content}}</main>` and the two scripts. The data
  list's new row stands after `Code`. `twin::entry` gains the row in the
  same place.

  `89-alone.css`:

  ```css
  /* A face alone: the dial's black to the window's edges, the face as
     large as the shorter side allows, and one quiet line under it, which
     full-screen hides. It takes the dark theme's inks by its class. */
  .alone, .alone body { background: var(--color-dial); }
  .alone body { padding: 0; }
  .alone main { min-height: 100dvh; display: grid; place-items: center; }
  .alone .well { --line: calc(var(--type-label) * 2.5 + var(--space-6)); --dial-size: min(100vw, 100dvh - var(--line)); gap: 0; }
  .alone .dial { box-shadow: none; }
  .alone-line { display: flex; flex-wrap: wrap; align-items: center; justify-content: center; gap: var(--space-3) var(--space-6); min-height: var(--line); font: var(--font-weight-medium) var(--type-label)/1.3 var(--font-data); letter-spacing: .12em; text-transform: uppercase; color: var(--color-ink-quiet); }
  .alone-line a { color: inherit; text-decoration: none; }
  .alone-line .alone-name { font: inherit; margin: 0; letter-spacing: inherit; }
  .alone-line .forms { margin: 0; }
  :root:fullscreen .alone-line { display: none; }
  :root:fullscreen .well { --dial-size: min(100vw, 100dvh); }
  @media (display-mode: fullscreen) { .alone-line { display: none; } .alone .well { --dial-size: min(100vw, 100dvh); } }
  ```

  The Full screen key takes the forms' keys' look and size: in
  `30-well.css` the rules on `.forms button` (its font, its ink, its
  height by its label from Task 2.4, its hover) become
  `.forms button, .alone-line .full`, and `.alone-line .full` alone
  gains the control's frame, `border: 1px solid var(--color-ink-quiet); border-radius: 999px;`.
- **Step 4: Check.** `cargo test -p site`, then `bin/check`. Expected:
  pass.
- **Step 5: Commit.**
  `git commit -am "Give each face a page of its own, where it stands alone and live"`

#### Task 4.3: the Full screen key and the hold on sleep

**Covers:** 4, 5

Verify: `bin/check` passes, with Step 1's browser tests on
`/faces/salt-and-void/`.

**Files:**
- Create: `site/alone.js`
- Modify: `tools/site/src/render.rs` (the script's copy to `assets/`)
- Test: `tools/frames/test-site.mjs`

- **Step 1: Write the browser tests,** on `target/check-a`'s
  `/faces/salt-and-void/`:
  - at 1280 × 800 and 390 × 844, once drawn, the dial's width equals
    `min(innerWidth, innerHeight - line)` within a pixel, where `line` is
    `.alone-line`'s height plus its margin, and the page does not scroll
    either way;
  - the key is shown, and a press puts `document.fullscreenElement` on
    the root; then `.alone-line` is not shown, and the dial's width is
    `min(innerWidth, innerHeight)`; `document.exitFullscreen()` brings the
    line back;
  - once drawn, the forms' control is shown inside the well, and a press
    on Ambient sets its `aria-pressed` to `true` and Active's to `false`;
  - with `navigator.wakeLock` stubbed by an init script that records each
    request, the page asks once on load, and once more after the test
    dispatches `visibilitychange` with `document.visibilityState`
    stubbed to `hidden` and then to `visible`;
  - with `document.fullscreenEnabled` stubbed to `false` and
    `navigator.wakeLock` deleted, the key stays hidden and no error is
    thrown (the page's `pageerror` list is empty).
- **Step 2: Run them.** Expected: FAIL.
- **Step 3: Implement.**

  ```js
  // A face's own page: the browser's full-screen at a press, and the
  // screen held awake while the page is shown, asked again each time it
  // is shown again, since a browser drops the hold when the page is
  // hidden. Where the browser has neither, nothing is said or changed.
  const key = document.querySelector(".alone-line .full");
  if (key && document.fullscreenEnabled) {
    key.hidden = false;
    key.addEventListener("click", () => document.documentElement.requestFullscreen().catch(() => {}));
  }
  async function hold() {
    if (!("wakeLock" in navigator) || document.visibilityState !== "visible") return;
    try { await navigator.wakeLock.request("screen"); } catch {}
  }
  hold();
  document.addEventListener("visibilitychange", hold);
  ```
- **Step 4: Check.** `bin/check`. Expected: pass.
- **Step 5: Commit.**
  `git commit -am "Offer the browser's full-screen on a face's page, and keep its screen awake"`

#### Task 4.4: ADR 0004, the documents, and the specimen

**Covers:** 8

Verify: `bin/check` passes; ADR 0004's row in the README reads "Accepted,
amended" with its date; and a face's own page's stills have been read, the
same in both themes.

**Files:**
- Modify: `docs/adr/0004-a-face-is-kept-as-its-code-and-an-entry-draws-it-live-from-that-code.md`, `README.md` (its row's status), `docs/site.md`, `design/specimen/specimen.html`, `design/README.md`

- **Step 1: Amend ADR 0004 in place:** its Status notes "Amended on
  2026-12-02"; its Decision gains the spec's words: a face is shown live
  wherever it is shown to be looked at (an entry, the door, the map, a
  chord, and the face's own address); a share card is a still, and that is
  right there, since an app that shows a shared link runs no script; its
  Consequences gain the page at `/faces/<face>/`. The README's row reads
  "Accepted, amended" with the date added.
- **Step 2: `docs/site.md`** describes the page at `/faces/<face>/`,
  what it holds, its head, and the entry's row.
- **Step 3: The specimen** shows the alone line on black, and
  `design/README.md` names the component.
- **Step 4: The stills.** `pack.mjs` shoots every page of the
  rendering; read a face's own page, wide and narrow, in the light and the
  dark theme, where it must be the same: black, the face, and the line in
  the dark theme's quiet ink.
- **Step 5: Check and commit.** `bin/check`, then
  `git commit -am "Amend ADR 0004: a face is shown live wherever it is shown to be looked at"`

- **Before the patch lands (Task 0.1, Step 3),** rebase onto `rad/main`
  again and run `bin/check`. Where another part of this change landed
  first, resolve with both kept, renumber a record of `docs/adr/` whose
  number that part took, its file, title line, and README row (Decision 4),
  and run `bin/check` once more.

**Part 4 is complete when** its patch is merged after its review;
`site publish` has run; and, by hand, a face's own address has been opened
on a phone and on a tablet, full-screen, and left standing for longer than
the device's sleep, with what was seen written on the part's bead.

---

### Part 5: escapewheel.org, Approaches

**Built by:** convoy. **Depends on:** Part 4 merged.

A short page, Approaches, at `/approaches/`: its copy, the spec's draft;
then, computed, every published face's own address. The door's line of
links is repointed to it.

**Requirements**

1. `site/copy/approaches.md` holds the spec's draft, with three links:
   "Prayer Wheel" to its repository on the forge
   (`https://weforge.build/nodes/seed.weforge.build/rad:z3V6mdzcLjXgLXF8PJ9e7HXZFkLJw`,
   as the README links it), the citation to
   `https://www.lamayeshe.com/advice/benefits-prayer-wheels`, and
   "Installation" to `/install/`. It holds one block quote.
2. `site check` holds it as the other pages' copy is held, and holds its
   one block quote to the sentence checked on 2026-12-02, refusing any
   other with:
   `site/copy/approaches.md: its quotation is not the sentence checked against its source on 2026-12-02; read https://www.lamayeshe.com/advice/benefits-prayer-wheels again, and change the check with the copy`.
3. The page: `<article class="approaches"><h1>Approaches</h1>`, the copy
   with terms linked, then `<h2 class="label">The faces</h2>` and a list
   of every kept, published face in the Wheel's order, each
   `numbered_at`'s HTML as a link to `/faces/<face>/`.
4. Its twin: the copy, `## The faces`, then each face as a Markdown item
   `- [<numbered_at's Markdown>](/faces/<face>/)`.
5. It is in the sitemap after Installation, in `llms.txt` beside
   Installation, in the search index, and in the colophon's list; not in
   the top navigation.
6. `site/copy/door.md`'s line of links reads
   `[The first entry](/entries/0-salt-and-void/) · [Approaches](/approaches/)`;
   the door's sentence is untouched.

#### Task 5.1: the copy and its guard

**Covers:** 1, 2

Verify: `cargo test -p site` passes, with Step 1's tests, and
`target/bin/site check` passes on the repository's copy.

**Files:**
- Create: `site/copy/approaches.md`
- Modify: `tools/site/src/check.rs`, `tools/site/src/markdown.rs` (`quotes`)
- Test: `tools/site/tests/check.rs`, `markdown.rs`'s tests

- **Before Step 1, the base (Task 0.1, Steps 1 and 2).** See that
  `wheel-chords` is live:

  ```sh
  git fetch rad
  git grep -q 'fn chord_nav' rad/main -- tools/site/src/render.rs && echo chords-landed
  ```

  Expected: `chords-landed`. Without it, stop: the part waits, and its
  bead says so. Then branch from `main` as `bridges-5-approaches`, and run
  `bin/check`. Expected: `bin/check: everything passes`. Then keep the
  base's rendering, which later steps compare with:
  `target/bin/site render --preview --out target/base`.
- **Step 1: Write the failing tests.**
  - markdown: `quotes("Intro.\n\n> One line\n> and the next.\n\nAfter.\n")`
    is `["One line and the next."]`.
  - check: `the_approaches_copy_holds_the_sentence_checked`: the
    repository's copy passes; one whose quote reads "A prayer wheel blesses
    all the insects on the ground." gives the message of Requirement 2;
    one with two quotes, or none, gives the same message; a level-1
    heading, or the heading "Approaches", is refused as the others' copy
    is.
- **Step 2: Run them.** Expected: FAIL.
- **Step 3: Implement.** Write `site/copy/approaches.md` from the
  spec's draft, word for word, with the three links of Requirement 1 and
  the quotation as one block quote:

  ```markdown
  > A prayer wheel blesses all the insects on the ground and in the area,
  > besides all the people who turn it.
  ```

  In `check.rs`, `("approaches", "Approaches")` joins the pages whose copy
  is held, and after that loop:

  ```rust
  /// The sentence the Approaches page quotes, as it was checked against
  /// its source on 2026-12-02, and that source.
  const QUOTATION: &str = "A prayer wheel blesses all the insects on the ground and in the area, besides all the people who turn it.";
  const QUOTED: &str = "https://www.lamayeshe.com/advice/benefits-prayer-wheels";
  ```

  refusing unless `markdown::quotes(&copy) == [QUOTATION]`.

  ```rust
  /// The words of each block quote in `text`, a soft break as a space.
  #[must_use]
  pub fn quotes(text: &str) -> Vec<String>;
  ```
- **Step 4: Check.** `cargo test -p site`, `target/bin/site check`.
  Expected: pass.
- **Step 5: Commit.**
  `git commit -am "Write the Approaches page's copy, and guard its quotation word for word"`

#### Task 5.2: the page, its twin, and where it is listed

**Covers:** 3, 4, 5

Verify: `cargo test -p site` and `bin/check` pass, with Step 1's tests.

**Files:**
- Create: `design/components/88-approaches.css`
- Modify: `tools/site/src/render.rs`
- Test: `tools/site/tests/render.rs`

- **Step 1: Write the failing tests.**
  - `approaches_lists_every_face_by_its_own_address`: with entries for
    Salt & Void and Panthera, `/approaches/index.html` holds the copy's
    first sentence, then `<h2 class="label">The faces</h2>`, then two
    items in the Wheel's order linking `/faces/salt-and-void/` and
    `/faces/panthera/`; a new entry joins it with no other change. On the
    chord's fixture a face of a chord is headed `№ 9 Vyāna · Perfusion`
    as on the Installation page.
  - `approaches_has_a_twin_and_is_listed`: `/approaches/index.md` is the
    copy, `## The faces`, and the items; `llms.txt` holds
    `- [Approaches](https://escapewheel.org/approaches/index.md): ` after
    Installation's line; `sitemap.xml` holds `/approaches/`; the search
    index holds a record with path `/approaches/`; the colophon holds
    `href="/approaches/"`; the top navigation does not.
  - The test that the page names no maker: `!page.contains("Pujie")`
    in the page and in its twin; the name is the one
    `site/copy/install.md` gives the app's maker, and is in the
    repository already.
- **Step 2: Run them.** Expected: FAIL.
- **Step 3: Implement.**

  ```rust
  /// The page that gathers the ways to have a face.
  const APPROACHES: (&str, &str) = ("/approaches/", "Approaches");

  /// Approaches: its copy, then every published face's own address, in
  /// the Wheel's order, computed so that a new entry joins it unasked.
  fn approaches_page(copy: &str, parts: &[Part], entries: &[Kept]) -> String;
  ```

  and `twin::approaches(copy, parts, entries)`. `render` emits it after the
  Installation page, with the description (Decision 16's draft): "The
  ways to have a face of the Wheel: on any screen, as a prayer wheel, and
  on a watch."; `Frame::twins` gains its path; `sitemap` lists it after
  `INSTALL`; `twin::llms` gains, after Installation's line,
  `- [Approaches]({origin}/approaches/index.md): each face's own address, the prayer wheel, and the route to a watch`;
  `uses` gains the page's `Use` as `install_use` is made, so that its
  terms reach the glossary's locators; the search index takes its record
  from `emit`, as every page's; the colophon's list gains, after
  Installation's row,
  `<dt>Approaches</dt><dd><a href="/approaches/">Each face on any screen, as a prayer wheel, and on a watch</a></dd>`
  and its twin the same line. `88-approaches.css` sets the article as
  `.method`'s and the list as the Installation page's computed list.
- **Step 4: Check.** `cargo test -p site`, `bin/check`. Expected: pass.
- **Step 5: Commit.**
  `git commit -am "Gather the ways to have a face on one page, Approaches"`

#### Task 5.3: the door's line, the documents, and the specimen

**Covers:** 6

Verify: `bin/check` passes, with Step 2's browser test, and the Approaches
page's and the home page's stills have been read.

**Files:**
- Modify: `site/copy/door.md`, `docs/site.md`, `docs/superpowers/specs/2026-11-25-sigil-library-design.md`, `design/specimen/specimen.html`
- Test: `tools/frames/test-site.mjs`

- **Step 1: The door's line** reads
  `[The first entry](/entries/0-salt-and-void/) · [Approaches](/approaches/)`.
  `site check`'s rule that it links the first entry still holds.
- **Step 2: The browser test:** on `/`, the door's second line's links
  are, in order, `/entries/0-salt-and-void/` and `/approaches/`; on
  `/approaches/` at 360 px nothing scrolls sideways, and every face's link
  is a `/faces/…/` address that answers 200.
- **Step 3: The documents:** `docs/site.md` describes the page and its
  copy, the guard, and where it is listed; the site's design of
  25 November keeps the door's "The first entry · Installation", and beside
  it stands the operator's decision of 03:31Z on 2 December 2026, with the
  reason they took and that they gave none of their own, as the spec gives
  it. The specimen shows the list.
- **Step 4: The stills.** `pack.mjs` as in Task 2.5; read the
  Approaches page and the home page, wide and narrow, light and dark.
- **Step 5: Check and commit.** `bin/check`, then
  `git commit -am "Repoint the door's line of links to Approaches"`

- **Before the patch lands (Task 0.1, Step 3),** rebase onto `rad/main`
  again and run `bin/check`. Where another part of this change landed
  first, resolve with both kept, renumber a record of `docs/adr/` whose
  number that part took, its file, title line, and README row (Decision 4),
  and run `bin/check` once more.

**Part 5 is complete when** its patch is merged after its review;
`site publish` has run; and, by hand, the quotation's link and Prayer
Wheel's link on the live page have been opened and answer, with that
written on the part's bead.

---

### Part 6: escapewheel.org, the song

**Built by:** convoy. **Depends on:** Part 3 merged (Decision 2).

The site's side of a song, built and proven with a silent fixture; no
entry gains a song. An entry with a song holds how it was made in its
Morphology, as a Sonic Transmutation, which folds as the Horological does
(Decision 17).

**Requirements**

1. **The format.** `entry.toml` may hold a `[song]` table: `title`
   (required), `credit` (optional), `sha256`, `bytes`; `song.md` beside it
   holds the lyrics. An entry with neither is today's.
2. **The audio setting.** `site/site.toml` gains `audio = "/audio"`, a path
   under the site's origin: it begins with one `/`, has no `/` at its end,
   holds no `..`, `?`, `#`, or `:`, and names no path the render writes.
   The render writes nothing under it.
3. **`site song <file>`** holds the rule for a bare MP3 that the host
   holds at its own door, clause 3 of song-hosting's contract (the spec's
   How the tie is proven), to the letter, so that a file the site passes
   is one the host takes. It refuses, each with its reason:
   - a file larger than 20 MiB, 20,971,520 bytes, before anything else is
     read;
   - a file that carries an ID3 tag (`ID3` at its start, an ID3v2 header;
     `TAG` at the start of its last 128 bytes, an ID3v1 tag; or `3DI` at
     the start of its last 10 bytes, an ID3v2 footer) or an APE tag
     (`APETAGEX` anywhere), naming the tag and how it is stripped:
     `ffmpeg -i <in> -map_metadata -1 -id3v2_version 0 -write_id3v1 0 -c:a copy <out>`;
   - any other file that is not a bare MP3, as not an MP3. A bare MP3 is
     MPEG audio Layer III frames from its first byte to its last, and
     nothing else:
     - Each frame begins with a four-byte header: eleven set sync bits; a
       version of MPEG 1, 2, or 2.5, the reserved value refused; layer
       III; a bitrate index of 1 to 14; and a sample-rate index of 0 to 2.
       The header's other bits are not examined, as the contract examines
       none of them.
     - A frame's length in bytes is `floor(144 × bitrate / rate) + padding`
       for MPEG 1 and `floor(72 × bitrate / rate) + padding` for MPEG 2 and
       2.5, with the bitrate in bits a second and the sample rate in hertz,
       both from the standard's tables, and the padding the header's bit.
     - The first frame begins at the file's first byte. Each later frame
       begins where the last ended, and its header meets the same rule.
       The last frame ends at the file's last byte. So a frame that is not
       valid, a last frame cut short, any byte after the last frame, and an
       empty file are each refused.

   It accepts any other, and prints:

   ```text
   sha256 = "<64 hex digits>"
   bytes = <n>
   place it at /audio/<sha256>.mp3, under the site's origin
   ```
4. **`site song --served <entry>`** fetches the entry's song from the live
   site and compares its SHA-256 and size with the entry's, saying which
   differs.
5. **`site check`** refuses: a `[song]` with an empty title; a credit of
   more than one line; a hash that is not 64 lowercase hex digits; a size
   of 0 or above 20 MiB; a `song.md` with no `[song]`; an audio file
   anywhere under `entries/` (by its extension, `.mp3`, `.m4a`, `.aac`,
   `.ogg`, `.oga`, `.opus`, `.flac`, `.wav`, `.aif`, `.aiff`, or by an MP3
   or ID3 start); and the audio setting of Requirement 2.
6. **`site publish`** asks, for each entry with a song, one `HEAD` of
   `<origin><audio>/<sha256>.mp3`, and refuses to publish unless each
   answers 200 with `Content-Length` equal to `bytes`; with no song it asks
   nothing.
7. **The page.** `<section class="section song" aria-labelledby="song">`,
   after Function and role and before Provenance, under the heading Song
   with its anchor `#song`: the title in `<p class="song-title">`;
   `<audio controls preload="none" src="<audio>/<sha256>.mp3"></audio>`;
   the credit in `<p class="song-credit">`, set in the note's type, where given; and the lyrics in
   `<details class="lyrics"><summary>Lyrics</summary>…</details>`, each
   stanza a `<p>` and each line of a stanza but its last ended by
   pulldown-cmark's hard break, `<br />`. The lyrics
   link no term; the title and the lyrics are in the search text.
8. **The twin** carries `## Song`, the title, the credit, a link
   `[The audio, as MP3](/audio/<sha256>.mp3)` (Decision 16's draft), and
   the lyrics as written, open. **The feed's item** carries the same with
   the audio control and an enclosure:
   `<link rel="enclosure" type="audio/mpeg" length="<bytes>" href="<origin><audio>/<sha256>.mp3"/>`.
9. **The preview** takes `--audio <dir>` and serves `<dir>/<name>.mp3` at
   `<audio>/<name>.mp3`, as `audio/mpeg`.
10. **The weight.** `site render`, not as a preview, refuses a site whose
    files come to more than 112 MiB, naming its five heaviest files.
11. **Two records,** by the spec's items 4 and 5, and the documents.
12. **The song's making** (Decision 17). An entry's Morphology may hold, as
    a top-level item of its list, "Sonic Transmutation" with a list under
    it, beside "Horological Transmutation"; `site check` refuses an entry
    with a `[song]` whose Morphology holds none, and an entry without a
    `[song]` whose Morphology holds one. On the page the list under each
    of the two is closed in its own `<details class="fold">`, under a line
    of its own items' leads, each in the text's order and each a region of
    links within Provenance. The twin and the feed carry it whole and
    open, and the search text keeps its words and leaves its line out, as
    for the Horological's. An entry without a song renders byte for byte
    as before.

#### Task 6.1: the silent fixture, and what `site song` examines

**Covers:** 3

Verify: `cargo test -p site --lib song` passes, and the fixture's first
bytes are `ff fb` or `ff f3`.

**Files:**
- Create: `tools/test/song/silence.mp3`, `tools/site/src/song.rs`
- Modify: `tools/site/src/lib.rs`

- **Before Step 1, the base (Task 0.1, Steps 1 and 2).** See that
  `wheel-chords` is live:

  ```sh
  git fetch rad
  git grep -q 'fn chord_nav' rad/main -- tools/site/src/render.rs && echo chords-landed
  ```

  Expected: `chords-landed`. Without it, stop: the part waits, and its
  bead says so. Then branch from `main` as `bridges-6-song`, and run
  `bin/check`. Expected: `bin/check: everything passes`. Then keep the
  base's rendering, which later steps compare with:
  `target/bin/site render --preview --out target/base`.
- **Step 1: Make the fixture, once,** with the pinned ffmpeg, and
  commit it:

  ```sh
  (cd tools/frames && corepack pnpm install --frozen-lockfile)
  ff=$(node tools/frames/ffmpeg-path.mjs)
  mkdir -p tools/test/song
  "$ff" -f lavfi -i anullsrc=r=44100:cl=mono -t 2 -c:a libmp3lame -b:a 32k \
    -map_metadata -1 -id3v2_version 0 -write_id3v1 0 tools/test/song/silence.mp3
  ```

  Expected: a file of about 8 KB whose first bytes are `ff fb` or `ff f3`
  (`head -c 4 tools/test/song/silence.mp3 | od -An -tx1`).
- **Step 2: Write the failing tests,** in `song.rs`'s tests, reading
  the fixture from the repository:
  - `examine(&silence)` is `Ok(())`;
  - the fixture with `b"ID3\x04\x00\x00\x00\x00\x00\x00"` before it, with
    `TAG` and 125 zero bytes after it, with `3DI` and seven bytes after it,
    and with `APETAGEX` and 24 bytes after it, are each refused with a
    message that names the tag and holds `-map_metadata -1`;
  - `b"RIFF…"` and a text file are refused as "not an MP3";
  - two valid frames followed by other bytes are refused as "not an MP3".
    These and the cases before them are the contract's eight, which the
    host's tests hold too;
  - with a helper of the tests that makes one frame, its header and then
    zero bytes to its length: a file of three frames of MPEG 1 at 44,100
    Hz and 128 kbit/s, unpadded (417 bytes each) and padded (418), of MPEG
    2 at 22,050 Hz and 64 kbit/s (208 bytes), and of MPEG 2.5 at 8,000 Hz
    and 8 kbit/s (72 bytes), each passes; the MPEG 2 file with each frame
    made as long as MPEG 1's formula would make it (417 bytes) is refused
    as "not an MP3";
  - a file of two frames whose second header has the reserved version
    `01`, a layer other than III, a bitrate index of 0 or of 15, or a
    sample-rate index of 3, each refused as "not an MP3"; and the fixture
    with its last byte cut, and an empty file, each refused as "not an
    MP3";
  - at the edges, so that the site is no stricter than the host: a single
    valid frame passes, as do frames with the protection bit clear (a CRC,
    which is not checked) and frames with the reserved emphasis `10`;
    inputs of one, two, and three bytes, `TAG` with fewer than 125 bytes
    after it alone, and `3DI` with fewer than seven bytes after it alone,
    each shorter than the tag it would mark, are refused as "not an MP3",
    with no tag named;
  - a buffer of `CEILING + 1` bytes is refused as "larger than 20 MiB",
    before anything else is read;
  - `lines(&silence, "/audio")` is the three lines of Requirement 3, with
    the fixture's own hash and size.
- **Step 3: Implement.**

  ```rust
  //! A song's audio, as the site names and proves it: what `site song`
  //! examines, and the live site asked for a song's address.

  /// The largest a song's file may be, 20 MiB, 20,971,520 bytes: eight
  /// minutes at an MP3's highest rate, 320 kbit/s, is about 18.3 MiB.
  pub const CEILING: u64 = 20 * 1024 * 1024;

  /// Whether `bytes` are an MP3 the site may serve, by clause 3 of
  /// song-hosting's contract as the host holds it: within the ceiling,
  /// with no ID3 or APE tag, and MPEG audio Layer III frames from its first
  /// byte to its last, each frame's length leading to the next.
  ///
  /// # Errors
  ///
  /// Why the file is refused, with how to strip a tag.
  pub fn examine(bytes: &[u8]) -> Result<(), String>;

  /// The lines `site song` prints for an accepted file: its hash and size
  /// for `entry.toml`, and where to place it.
  #[must_use]
  pub fn lines(bytes: &[u8], audio: &str) -> Vec<String>;
  ```

  `examine` refuses in Requirement 3's order: the ceiling, then the four
  tags' marks, then the walk. The walk starts at offset 0 and, while bytes
  remain, reads a header there, refuses unless it is valid and its whole
  frame lies within the file, and moves to the frame's end; it passes
  where a frame ends exactly at the file's end, and refuses an empty file.
  A frame's header is four bytes: 11 sync bits set; the version
  (`00` MPEG 2.5, `10` MPEG 2, `11` MPEG 1; `01` refused); layer III
  (`01`); a bitrate index of 1 to 14; a sample-rate index of 0 to 2; the
  padding bit; and the rest unexamined. Its length is
  `floor(144 × bitrate / rate) + padding` for MPEG 1 and
  `floor(72 × bitrate / rate) + padding` for MPEG 2 and 2.5, in integer
  arithmetic, with the standard's tables for Layer III:

  | | Bitrates by index 1 to 14, kbit/s | Sample rates by index 0 to 2, Hz |
  |---|---|---|
  | MPEG 1 | 32 40 48 56 64 80 96 112 128 160 192 224 256 320 | 44,100 48,000 32,000 |
  | MPEG 2 | 8 16 24 32 40 48 56 64 80 96 112 128 144 160 | 22,050 24,000 16,000 |
  | MPEG 2.5 | as MPEG 2 | 11,025 12,000 8,000 |

  The command that runs it is wired in Task 6.2, once the settings hold
  the audio path.
- **Step 4: Check.** `cargo test -p site --lib song`. Expected: PASS.
- **Step 5: Commit.**
  `git commit -am "Examine a song's file before it is placed: a bare MP3 frame by frame, untagged, and within 20 MiB"`

#### Task 6.2: the format, the song's making, and the check

**Covers:** 1, 2, 5, 12

Verify: `cargo test -p site` and `target/bin/site check` pass, with Step 1's
tests of the two folds and of the check, and
`target/bin/site song tools/test/song/silence.mp3` prints the three lines of
Requirement 3 for the fixture.

**Files:**
- Modify: `tools/site/src/source.rs` (`Facts`, `Song`, `Entry`, `Settings`, the listing), `tools/site/src/markdown.rs` (`FOLDS`, `SONIC`, `fold`, `render_events`, `render_linked_folding`, `folded`), `tools/site/src/render.rs` (the Morphology's call), `tools/site/src/check.rs`, `tools/site/src/main.rs`, `site/site.toml`
- Test: `tools/site/tests/check.rs`, `tools/site/tests/common/mod.rs`, `markdown.rs`'s tests

- **Step 1: Write the failing tests,** with a helper in `common`:

  ```rust
  /// Gives an entry the silent fixture as its song, with these lyrics
  /// where given: its `[song]` table and its `song.md`, and its
  /// Morphology's Sonic Transmutation, made up, after its other groups.
  pub fn song(root: &Path, entry: &str, lyrics: Option<&str>);
  ```

  The helper appends to the entry's `crafting.md`, or writes it where the
  entry has none as
  `"- Symbolic Reduction\n  - Clauses: made up.\n- Horological Transmutation\n  - Palette: made up.\n"`,
  the group
  `"- Sonic Transmutation\n  - Made up: for the tests.\n"`. Its words are
  the tests' own; what the group lists is `suno-sigils`' to define.

  - In `markdown.rs`'s tests,
    `two_sibling_makings_fold_each_under_its_own_line`: a text of
    "Reduction", "Transmutation" and "Sonic", each with a list of two
    items, rendered with `&["Transmutation", "Sonic"]`, holds two
    `<details class="fold">`, the first after `<li>Transmutation` and the
    second after `<li>Sonic`, each with a summary of its own items' leads;
    the Reduction's list stands open; a term used in the first fold and
    again in the second links in both, and a use in either is no first use
    for the open prose after them; and `folded` of the text gives
    `["Transmutation", "Sonic"]`, of a text whose "Sonic" item has no list
    `["Transmutation"]`, and of a text with neither `[]`.
  - The existing fold tests pass `&["Transmutation"]` where they passed
    `"Transmutation"`, and `every_entrys_morphology_folds_its_transmutation`
    passes `&FOLDS` and asserts, for each entry of the repository, that
    `folded(&text, &FOLDS)` holds `FOLDS[0]`; whether it holds `SONIC` is
    the check's to hold, since it follows the entry's `[song]`.
  - `an_entry_may_have_a_song`: `song(…, Some("One line\nand another\n\nA second stanza\n"))`
    passes `site check`; an entry with no song still passes.
  - `a_songs_making_stands_beside_its_song_alone`: each case gives the
    entry its song with `common::song` and then breaks what it tests by
    rewriting or removing `crafting.md`. An entry whose `crafting.md`
    holds no Sonic Transmutation, or holds the item with no list under it,
    or holds it twice, or which has no `crafting.md`, is refused with
    `entries/0-salt-and-void/crafting.md: an entry with a song says how it was made, once, in its Morphology's Sonic Transmutation with its list`;
    an entry with no `[song]` whose `crafting.md` (written by the test)
    holds the group is refused with
    `entries/0-salt-and-void/crafting.md: a Sonic Transmutation stands beside a [song] in entry.toml, and this entry has none`.
  - one test for each refusal of Requirement 5, each by a made-up source
    that breaks it, asserting its message:
    `entries/0-salt-and-void: a song's title is not empty`;
    `… a song's credit is one line`;
    `… a song's sha256 is 64 lowercase hex digits, the SHA-256 of its file`;
    `… a song's bytes are its file's size, above nothing and at most 20 MiB`;
    `entries/0-salt-and-void/song.md: lyrics stand beside a [song] in entry.toml, and this entry has none`;
    `entries/0-salt-and-void/song.mp3: audio is never kept in the repository; a song's file is placed on WeForge's own server and named in entry.toml by its hash`
    (and the same for a `.wav`, and for an `.bin` that starts `ID3`);
    `site/site.toml: audio is a path under the site's origin, as /audio, which the site writes nothing under`
    (for `https://x/audio`, `audio/`, `/audio/`, `/a/../b`, and `/entries`).
- **Step 2: Run them.** Expected: FAIL; `[song]` is an unknown field.
- **Step 3: Implement.**

  ```rust
  /// An entry's song: its title and credit as shown, and its audio named by
  /// its bytes. The file is never in the repository.
  #[derive(Debug, Clone, Deserialize)]
  #[serde(deny_unknown_fields)]
  pub struct Song {
      pub title: String,
      pub credit: Option<String>,
      pub sha256: String,
      pub bytes: u64,
  }
  // in Facts:
      /// Its song, where it has one.
      pub song: Option<Song>,
  // in Entry:
      /// Its song's lyrics, `song.md`, where it has them.
      pub lyrics: Option<String>,
  // in Settings:
      /// The path under the origin at which a song's audio is served, as
      /// `/audio`; a song's address is this, its hash, and `.mp3`.
      pub audio: String,
  ```

  ```rust
  // markdown.rs, in place of FOLD
  /// The items of an entry's Morphology whose lists are folded, each a
  /// making's specification: the face's, by the operator's decision of
  /// 2026-12-01, and the song's, its sibling from the same reduction, set
  /// alike beside it by the operator's decision of 2026-12-02.
  pub const FOLDS: [&str; 2] = ["Horological Transmutation", "Sonic Transmutation"];

  /// The song's making, which an entry's Morphology holds exactly when the
  /// entry has a song.
  pub const SONIC: &str = FOLDS[1];

  /// `text` as HTML, linked, with the list under each top-level item named
  /// by one of `folds` set in a fold of its own.
  pub fn render_linked_folding(text: &str, links: &Links, folds: &[&str]) -> Result<String, String>;

  /// The labels of `folds` whose lists `text` folds, in the text's order:
  /// each a top-level item so named with a list under it.
  #[must_use]
  pub fn folded<'a>(text: &str, folds: &[&'a str]) -> Vec<&'a str>;
  ```

  `fold` takes the list of labels, keeps which label is armed
  (`armed: Option<&str>`, where it keeps a bool today), and returns with
  its events the label of each fold it opened, in order
  (`(Vec<Event>, Vec<&str>)`). Since it arms afresh at each top-level
  item once a fold is closed, a second label folds as the first does.
  `render_events` takes `fold_at: &[&str]` in place of `Option<&str>`
  (`render_linked_blocks` passes `&[]`), and, as it begins a region at
  each fold, links each on its own. `folded` runs `checked` and `fold` on
  the text and returns the labels `fold` opened, `[]` where `checked`
  refuses the text, whose error the render reports; so the check and the
  page never disagree on what is folded. `render.rs`'s Morphology passes
  `&markdown::FOLDS`, and its comment there names both makings.

  `source::entries` reads `song.md` into `lyrics` and accepts it in the
  listing. `check` walks `entries/` whole for audio, holds each song's
  table, the lyrics' place, and `markdown::render` of the lyrics, holds
  that `folded(crafting, &FOLDS)` holds `SONIC` once where the entry has
  a `[song]` and not at all where it has none (an absent `crafting.md`
  read as empty), and holds the setting, where "names no path the render writes" is that its first
  segment is none of `entries`, `faces`, `wheel`, `assets`, `glossary`,
  `colophon`, `install`, `approaches`, `method`, `tags`, `search`,
  `design`. `site/site.toml` gains, with its comment:

  ```toml
  # Where a song's audio is served, under the origin: an entry's song is
  # <audio>/<its sha256>.mp3. WeForge's own server places, serves, and
  # backs up the files; the repository never holds one.
  audio = "/audio"
  ```

  `main.rs` gains `["song", file]`, which reads the file, runs
  `song::examine`, reads the settings' `audio`, and prints `song::lines`;
  `USAGE` and the module comment gain `site song <file>`.
- **Step 4: Check.** `cargo test -p site`, `target/bin/site check`, then
  `sh tools/build-tool.sh site && target/bin/site song tools/test/song/silence.mp3`.
  Expected: pass, and the three lines of Requirement 3 for the fixture.
- **Step 5: Commit.**
  `git commit -am "Let an entry name a song by its bytes and fold its making beside the face's, and hold the table and the audio's path"`

#### Task 6.3: the song on the page, in the twin, and in the feed

**Covers:** 7, 8, 12

Verify: `cargo test -p site` and `bin/check` pass, with Step 1's tests, the
browser's among them.

**Files:**
- Create: `design/components/42-song.css`
- Modify: `tools/site/src/render.rs`, `tools/site/src/output.rs`, `tools/frames/serve.mjs`, `tools/test/chord-site.sh`
- Test: `tools/site/tests/render.rs`, `output.rs`'s tests, `tools/frames/test-site.mjs`

- **Step 1: Write the failing tests.**
  - `a_song_stands_after_the_function_and_before_provenance`: with
    `common::song` and lyrics of two stanzas, the page holds, in order,
    `id="function"`, `<section class="section song" aria-labelledby="song">`,
    `id="song"`, the title, `<audio controls preload="none" src="/audio/<hash>.mp3"></audio>`,
    the credit where given, `<details class="lyrics"><summary>Lyrics</summary>`,
    `<p>One line<br />\nand another</p>`, the second stanza, then
    `class="provenance"`; a term in the lyrics is not linked; the
    record in `search.json` holds the title and a lyric.
  - `an_entry_without_a_song_is_unchanged`: the page of an entry with no
    song, its Morphology with the Horological's fold among it, is byte for
    byte what it was before this task.
  - `a_songs_making_folds_beside_the_faces`: with `common::song`, the
    Morphology's section, inside `class="provenance"`, holds two
    `<details class="fold">`, the Horological Transmutation's and then the
    Sonic Transmutation's, the second's summary `Made up`; the Symbolic
    Reduction's list stands open; and the entry's record in `search.json`
    holds the Sonic group's words. Then, with `TWO_TERMS`, the test
    rewrites `crafting.md` as the three groups with a term in the
    Reduction's list, in the Horological's, and in the Sonic's: it links
    in all three, once in each.
  - `a_songs_making_is_whole_in_the_twin_and_the_feed`: the twin holds
    `- Sonic Transmutation` with its item under it, and no `details`; the
    feed's item holds the group's list, open.
  - `a_songs_twin_and_feed_item_carry_it`: the twin holds `## Song`, the
    title, `[The audio, as MP3](/audio/<hash>.mp3)`, and the lyrics as
    written; the feed's item holds the enclosure of Requirement 8 and the
    `<audio controls` with the whole address.
  - `the_render_writes_nothing_under_the_audio_path`: no file of the
    render's `out` is under `audio/`.
  - `the_output_check_leaves_the_audio_path_to_the_host`: the render's
    output check passes a page whose `<audio src>` and a twin whose link
    are under the audio path, though no such file is in `out`, and still
    refuses any other internal address that does not resolve.
  - In `test-site.mjs`, on `target/check-chord`, whose first entry
    `chord-site.sh` now gives the fixture as its song: `/audio/<hash>.mp3`
    is mounted to `tools/test/song/silence.mp3` (the hash computed with
    `node:crypto`); the song's `audio`, muted, plays (its `play()` resolves
    and its `currentTime` passes 0.1 within two seconds); the Lyrics
    disclosure opens by the keyboard; and nothing scrolls sideways at
    360 px. On that entry, with script, the Morphology holds two closed
    folds; the test gives the Sonic fold's first item the `id` `probe` by
    `evaluate` and sets `location.hash` to `#probe`, and then Provenance
    and the Sonic fold are open, the item is in view, and the Horological
    fold is still closed.
- **Step 2: Run them.** Expected: FAIL.
- **Step 3: Implement.**

  ```rust
  /// A song's address under the origin: the audio path, its hash, `.mp3`.
  fn song_path(settings: &Settings, song: &Song) -> String;
  /// The Song's section: its title, the audio's plain control, the credit,
  /// and the lyrics folded, each line a line and each blank line a stanza.
  fn song_section(settings: &Settings, song: &Song, lyrics: Option<&str>) -> Result<String, String>;
  ```

  The lyrics render stanza by stanza: each stanza's lines are joined with
  two spaces and a newline, a hard break, and rendered by
  `markdown::render`, which links nothing. `entry_page` sets the section
  after `entry.open()` and before Provenance; `twin::entry` and
  `feed_content` set the song in the same place; `feed` writes the
  enclosure after the item's `alternate` links. `render`, after writing,
  refuses an `out` that holds `settings.audio`'s path. The render's
  output check (`output::check`, which requires every internal `src`,
  `href`, and twin link to resolve to a file of `out`) is given the
  audio path, `pub fn check(out: &Path, origin: &str, cards: bool, audio: &str)`,
  and leaves an address under it unresolved, since the host serves it;
  every caller passes `settings.audio`. `serve.mjs` gains
  `".mp3": "audio/mpeg"`. `chord-site.sh` writes, for the made-up Wheel's
  first entry, a `[song]` with the fixture's hash and size, the title
  "Silence", a `song.md` of two short stanzas, and, since its entries have
  no `crafting.md`, a `crafting.md` of the three groups as `common::song`
  writes them, so that `site check` passes it (Task 6.2). The Morphology's two folds
  need nothing of the page's code beyond Task 6.2's `FOLDS`, nor of
  `unfold.js`, which opens every closed `<details>` that holds its
  target. `42-song.css` sets the
  title as the lead, the control at the measure's width, and the lyrics
  as the fold is set.
- **Step 4: Check.** `cargo test -p site`, `bin/check`. Expected: pass.
- **Step 5: Commit.**
  `git commit -am "Set a song after the function, with its audio, its credit, and its lyrics folded, and carry it in the twin and the feed"`

#### Task 6.4: the live site asked, at publish and when placing

**Covers:** 4, 6

Verify: `cargo test -p site` and `bin/check` pass, with Step 1's tests on
the stand-in.

**Files:**
- Modify: `tools/site/src/song.rs` (`Served`, `Curl`, `proven`), `tools/site/src/publish.rs` (`Options`, `publish`), `tools/site/src/main.rs`
- Test: `tools/site/tests/publish.rs`, `song.rs`'s tests

- **Step 1: Write the failing tests.**
  - In `publish.rs`'s tests, with a stand-in `Served` that answers from a
    map and records each URL: a song whose address answers 200 with its
    size publishes; one that answers 404, or 200 with another size, stops
    the publish with
    `entries/<slug>: its song is not served at <url> as <bytes> bytes (<what was answered>); place it, then publish`,
    and nothing is pushed; with no song in any entry the stand-in records
    no request.
  - In `song.rs`: `served(entry, settings, &stand_in)` with the stand-in
    serving the fixture's bytes says the hash and size match; with other
    bytes, it says which differs.
- **Step 2: Run them.** Expected: FAIL.
- **Step 3: Implement.**

  ```rust
  /// The live site, asked for a song's address.
  pub trait Served {
      /// A `HEAD` of `url`: its status and its `Content-Length`.
      fn head(&self, url: &str) -> Result<(u16, Option<u64>), String>;
      /// A `GET` of `url`: its body.
      fn get(&self, url: &str) -> Result<Vec<u8>, String>;
  }

  /// The live site, by `curl`.
  pub struct Curl;
  // head: curl --silent --show-error --head --max-time 30 --output /dev/null
  //       --write-out '%{http_code} %header{content-length}' <url>
  // get:  curl --silent --show-error --fail --max-time 300 <url>

  /// Every song of `entries` served as its entry says, by one `HEAD`
  /// each; none asked where no entry has a song.
  pub fn proven(entries: &[Entry], settings: &Settings, served: &dyn Served) -> Result<(), Vec<String>>;

  /// One entry's song fetched whole and compared with its entry.
  pub fn served(entry: &Entry, settings: &Settings, served: &dyn Served) -> Result<String, String>;
  ```

  `publish::Options` gains `pub served: Box<dyn Served>` (`Curl` in
  `live`); `publish` calls `proven` on the exported commit's entries and
  settings (`dir/source`) after the render and before anything is
  pushed. `main.rs` gains `["song", "--served", entry]`.
- **Step 4: Check.** `cargo test -p site`, `bin/check`. Expected: pass.
- **Step 5: Commit.**
  `git commit -am "Refuse to publish a page whose song is not served as its entry says"`

#### Task 6.5: the preview's audio, and the site's weight

**Covers:** 9, 10

Verify: `cargo test -p site` and `bin/check` pass, with Step 1's tests of
the preview and of `weigh`.

**Files:**
- Modify: `tools/site/src/preview.rs`, `tools/site/src/main.rs`, `tools/site/src/render.rs` (`CEILING`, `weigh`)
- Test: `preview.rs`'s tests, `tools/site/tests/render.rs`

- **Step 1: Write the failing tests.**
  - preview: with `--audio` given a folder holding `x.mp3`, `GET /audio/x.mp3`
    answers 200, `audio/mpeg`, and its bytes; `/audio/../site.toml`
    answers 404; without `--audio` `/audio/x.mp3` answers the site's 404.
  - render: `weigh` on a made-up directory of three files of 400, 300, and
    200 bytes with a ceiling of 800 refuses with
    `the site comes to 900 bytes, above its ceiling of 800; its heaviest files: a (400), b (300), c (200)`;
    with a ceiling of 900 it passes.
- **Step 2: Run them.** Expected: FAIL.
- **Step 3: Implement.**

  ```rust
  /// The most the published site may weigh: WeForge Pages refuses a site
  /// above 128 MiB, and this meets that at home, with a message.
  pub const CEILING: u64 = 112 * 1024 * 1024;

  /// Refuses a rendering at `out` above `ceiling` bytes, naming its five
  /// heaviest files.
  pub fn weigh(out: &Path, ceiling: u64) -> Result<(), String>;
  ```

  `render` calls `weigh(out, CEILING)` last, when not a preview. The
  preview's `State` gains `audio: Option<PathBuf>` and the setting's path;
  `respond` serves a file by name from it, refusing a name with `/` or
  `..`; `content_type` gains `mp3`. `main.rs`'s `preview` takes
  `[--port <n>] [--audio <dir>]`.
- **Step 4: Check.** `cargo test -p site`, `bin/check`. Expected: pass.
- **Step 5: Commit.**
  `git commit -am "Serve a draft's song in the preview, and refuse a site above 112 MiB"`

#### Task 6.6: the records and the documents

**Covers:** 11, 12

Verify: `bin/check` passes, and both records' rows are in the README's
index.

**Files:**
- Create: `docs/adr/NNNN-a-song-s-audio-is-kept-outside-the-repository-and-named-by-its-bytes.md`, `docs/adr/NNNN-the-site-loads-nothing-from-another-host-and-sets-no-cookies.md`
- Modify: `README.md`, `docs/site.md`, `docs/new-entry.md`, `docs/superpowers/specs/2026-11-25-sigil-library-design.md`, `design/specimen/specimen.html`, `design/README.md`

- **Step 1: The song's record,** by the spec's item 4: the operator's
  decision of 02:58Z on 2 December 2026, with its reason as the spec gives
  it, and the site's half: the entry's hash and size, the derived address
  under the site's own origin, placing before publishing, and the three
  proofs. Serving and backing up are weforge-infra's. Its consequences
  name the operator's decision of 05:39Z that day, that an entry with a
  song holds its making in its Morphology as a Sonic Transmutation, with
  its reason (Decision 17), and that `site check` holds the two together.
- **Step 2: The other hosts' record,** by the spec's item 5: recorded
  after the fact, since this change rests on it and no record states it;
  set in the site's design of 25 November 2026, which the operator
  approved, and quoted in that design's words; no reason of theirs is
  recorded, and the record supplies none. Beside it, the operator's
  decision of 03:32Z on 3 December 2026 that the site never shows a
  consent or privacy banner, with its reason as the spec gives it. The
  record decides nothing about what the site, or the server that serves
  it, keeps about a visitor, and says that this belongs to the design of
  the site's statistics and of its logging, neither yet designed. Its
  consequences say that the colophon's words "runs no analytics" are the
  operator's to revisit when the site's statistics are designed, and the
  record rules on nothing more of them.
- **Step 3: The README:** both rows, and the commands' block gains
  `target/bin/site song <file>`, `target/bin/site song --served <entry>`,
  and `site preview [--audio <dir>]`.
- **Step 4: `docs/site.md`:** the `[song]` table and `song.md`,
  `site song` and its two forms, the audio setting, the preview's folder,
  the publish's proof and the weight's guard; and, beside the Morphology's
  fold, the Sonic Transmutation: the three groups of an entry with a song,
  the second fold, the paragraph on term links, where "A fold, as the
  Morphology's Horological Transmutation" gains the Sonic Transmutation
  beside it, and the check that pairs the group with the song and so
  requires the Morphology of an entry with a song, with the operator's
  decision of 05:39Z on 2 December 2026 and its reason, as Decision 17
  gives them. `docs/new-entry.md`: one sentence, that where a working's
  folder supplies a song it joins the entry by the format in
  `docs/site.md`, its making as the Morphology's Sonic Transmutation, and
  is placed before the entry is published, and that how the folder
  carries it is set with the craft's rule for a song when that rule is
  written; and the form of `crafting.md` it gives, "a list whose groups
  are named Symbolic Reduction and Horological Transmutation", gains
  "and, where the draft has a song, Sonic Transmutation". The site's design of
  25 November: beside `entry.toml`'s closed list of fields, the later
  decision.
- **Step 5: The specimen** shows the Song's section with the fixture's
  title and no audio file, and a Morphology with its two folds, closed;
  `design/README.md` names the component.
- **Step 6: Check and commit.** `bin/check`, then
  `git commit -am "Record that a song's audio is kept outside the repository, and that the site loads nothing from another host"`

- **Before the patch lands (Task 0.1, Step 3),** rebase onto `rad/main`
  again and run `bin/check`. Where another part of this change landed
  first, resolve with both kept, renumber a record of `docs/adr/` whose
  number that part took, its file, title line, and README row (Decision 4),
  and run `bin/check` once more.

**Part 6 is complete when** its patch is merged after its review;
`site publish` has run and, with no song in any entry, asked the live site
nothing; and the live site shows no change, since no entry has a song.

---

### Part 7: sigil-craft, the entry standard

**Built by:** a hand from the escapewheel.org rig. **Depends on:** Part 3
live.

`sigil-craft`'s `skills/archetypal-invocation/references/site_entry_standard.md`
is brought into agreement with `docs/site.md` as it stands once Part 3 is
live: the page's order, the statement's place and its source, and
Provenance. The change is specified inside `sigil-craft`, by that
repository's own routine for a change to the craft's skills, and made
there by the city; this repository holds none of its text.

**Requirements**

1. The hand reads `docs/site.md` on `main`, and the live page of an entry,
   before it reads the standard.
2. The standard and `docs/site.md` agree on what an entry's page shows and
   in what order, and on what an entry's files must hold for it (the
   Formulation opening with the statement as a block quote).
3. The song's format joins the standard with the craft's rule for a song,
   which is outside this change; until then the standard says nothing of a
   song.
4. Public text of the change names `sigil-craft` and the file's path, and
   nothing of what its files hold.

**Part 7 is complete when** the change is merged in `sigil-craft` and the
hand has noted on its bead that the standard agrees with `docs/site.md`.

---

## The spec's proofs, by task

| The spec's proof | Where |
|---|---|
| `site check`: each new refusal, and an entry with no song and no statement passes | 5.1, 6.2 |
| `site song`: each refusal and the lines printed | 6.1 |
| `site render`: the head's statement and its absence | 3.3 |
| the sections' order; the disclosure's contents and line, with four, some, and none | 3.3 |
| the three regions of term links | 3.2, 3.3 |
| the search text | 3.3, 6.3 |
| the twin and the feed in the new order, ids and dates as before | 3.5 |
| the song's section, twin, enclosure, and address | 6.3 |
| the song's making: two folds, each its own region, and its check (Decision 17) | 6.2, 6.3 |
| the full-screen page and its head | 4.2 |
| the Approaches page with its list; the door's line | 5.2, 5.3 |
| the publish guard on a made-up site above it | 6.5 |
| two renders byte for byte | `bin/check`, every commit |
| `site publish` on a stand-in | 6.4 |
| browser: links into the disclosure, with and without script, and into the inner fold | 3.4 |
| browser: the disclosure by the keyboard | 3.4 |
| browser: the full-screen page's dial and its line | 4.3 |
| browser: the song's control plays the fixture | 6.3 |
| browser: no sideways scroll at 360 and 390; the navigation in one row; a chord of two in one row on a phone | 2.2, 2.3 |
| the contrast check | 2.1, 4.1 |
| the review stills | 2.5, 3.6, 4.4, 5.3 |
| the faces' load | 2.5 |
| by hand, once live: the quotation's and Prayer Wheel's links | Part 5's completion |
| by hand, once live: a face's address on a phone and a tablet, left standing | Part 4's completion |
| `bin/check` at every commit; an entry to today's standard builds | Global constraints |
