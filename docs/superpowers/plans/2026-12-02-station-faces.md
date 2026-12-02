# station-faces: implementation plan

Slug: `station-faces`.
Home: escapewheel.org (`rad:z3qzBQqJpzAQnQ1NRfUXxUT7eXNb6`), a Radicle
repository and a rig of the city, default branch `main`. Every part is in
this repository; prayer-wheel and `sigil-workings` have none.

**Spec:** `docs/superpowers/specs/2026-12-02-station-faces-design.md`, cited
as "the spec". Where this plan and the spec differ, the spec governs, and
the difference is a fault of this plan to be raised on the part's bead.

> **For agentic workers:** REQUIRED SUB-SKILL: Use
> superpowers:subagent-driven-development (recommended) or
> superpowers:executing-plans to implement this plan task-by-task. Steps
> are plain list items, since derive leaves a checkbox's line out of a
> task's bead.
>
> **This change is built by a hand, on the branch `station-faces`, and held
> there.** No part reaches `main` before the change is whole: any session's
> `site publish` puts whatever `main` holds live, and the live site keeps
> its chord display until this change lands (the operator's decision of
> 2 December 2026, 15:38Z). So no part is built by a convoy, which merges
> its part to `main`. The six parts are one chain, in order, on one
> branch, and they merge together, once, by [The deploy](#the-deploy).
>
> **The build begins after bridges-structure's build is closed,** on
> `main` as it then stands (the Mayor's order of 2 December 2026). This
> plan was written against `main` at `f37eb74`, before any part of
> bridges-structure had landed, and against that change's plan,
> `docs/superpowers/plans/2026-12-02-bridges-structure.md`. It cites
> functions by name, never by line, and each task that touches what
> bridges-structure rewrites says what to expect there.
>
> The code is the authority on what is built. Each task names its intent,
> its files, the code that fixes its interfaces, and its checks; the files
> themselves hold the rest.

**Goal:** a face of the Wheel is a sibling at its station or has no station
yet; Unison stands apart under the home page's map, with no number and no
home chosen; № 9 holds Perfusion alone; a corrected entry's feed item says
that it changed; and the texts that called Unison Vyāna, or the two faces a
chord, are corrected as the operator approved them.

**Architecture:** `site/wheel/` gains one file, `apart.toml`, which lists
the faces of the Wheel that have no station. `site check` reads it, holds
every entry's face to be named exactly once, by a station or by that file,
and hands the renderer its entries in the Wheel's order with those faces
last, each entry carrying its own record from the file. The renderer shows
a number only where an entry has a station, runs the path of previous and
next through the stationed entries alone, and draws one new section under
the map. `entry.toml` gains `corrected`, which moves a feed item's
`<updated>` and nothing else. The chord's code and tests stand untouched.

**Tech Stack:**

- **Rust:** edition 2024, the toolchain `rust-toolchain.toml` pins, the
  crate `site` in `tools/site`. No new crate.
- **CSS:** one new component in `design/components/`, on the tokens'
  custom properties alone.
- **Node 24 and the pinned Playwright,** for `tools/frames/test-site.mjs`.
- **POSIX `sh`,** for the made-up Wheel's script.

---

## Global constraints

- **Nothing of this change reaches `main` before the deploy.** Push only
  the branch, by its full refspec:
  `git push -o no-sync rad station-faces:refs/heads/station-faces`. Never
  push `main`, never merge the patch, and never run `site publish`, until
  [The deploy](#the-deploy).
- **Every commit passes `bin/check`.** A task's own commands are its quick
  loop; run `bin/check` whole before each commit. On Babbie `cargo` builds
  on the compute host; build the tool with `sh tools/build-tool.sh site`
  and run it from `target/bin/site`. One test runs as
  `cargo test -p site --test render <name>` (or `--test check`, `--lib`).
- **The chord stands as built.** No task changes `chord_nav`,
  `entries_of`, the ledger's unit, the chord's line in the feed, the
  dial's `Tick::Chord`, `72-chord.css`, or a test of them, except to give
  a test's made-up Wheel one more face. The made-up Wheel of
  `tools/test/chord/` keeps its chords.
- **Published addresses and feed ids do not move:** `/entries/9-unison/`,
  `/entries/9-perfusion/`, `/entries/10-diaphane/`, and every other
  entry's; each item's `<id>` and `<published>`.
- **No prayer's bytes or hash change.** `wheel/*.xml` is untouched; only
  the manifest's order changes.
- **A corrected text is applied as the spec gives it,** byte for byte, in
  [The corrections](../specs/2026-12-02-station-faces-design.md#the-corrections).
  No other sentence of a published entry changes, and nothing that a wear
  observed is altered: a correction touches a claim about the Wheel's
  structure and is made only at the operator's word, which for these texts
  is given.
- **No name for the state.** No page, twin, feed, or glossary term names
  the state of a face without a station. The sources' own names
  (`apart.toml`, `Apart`) are the program's and no page shows them.
- **Kept bytes.** `faces/<face>/package.apk`, its `face/`, and
  `vendor/wff_web/` are not touched.
- **Public text names `sigil-workings` and a file's path, and nothing of
  what its files hold.** Nothing of the operator's own record, no
  work-store identifier, no credential, and no private host's address in
  a file, a commit message, or a patch.
- **No reference to E.J. Gold is added** by any part, so the operator's
  rule of 2 December 2026 on such references holds no part back.
- **No bare `git stash`.** The stash is shared with other worktrees; set
  work aside as a commit.
- **The site's English** is American, with the serial comma, in the
  register of ADR 0006. **A commit's subject** is one imperative sentence
  with no prefix; its body gives the reason where the subject cannot.
- **A document that holds a decision of the operator's gives its date and
  reason beside the rule it sets;** a later decision stands beside the
  earlier, saying which it supersedes, and the earlier is kept.

## Decisions this plan makes

1. **Six parts, regrouped from the spec's six.** The spec's parts are the
   model, the pages, the feed, the Escape Wheel, the corrections, and the
   documents. This plan proves Parts 1 to 3 on made-up sources and then
   turns the Wheel's own sources in Part 4, with the Escape Wheel's
   manifest, since `site check` holds the two together: № 9's list,
   `apart.toml`, and the manifest's order change in one commit or the
   check fails. Nothing the spec asks is dropped.
2. **Every part is built by a hand** (see
   [How each part is built](#how-each-part-is-built)).
3. **An entry carries its own record from `apart.toml`.** `source::Entry`
   gains `apart: Option<ApartFace>`, which `check` sets. So a function
   that has an entry knows whether it has a station without a new
   argument, and the spec's "placement as one of two kinds" is
   `place(parts, face)` for a station and `entry.apart` for none. No
   function reads `entry.facts.number` to decide what a page shows:
   `number` and its callers go through `entry.apart`.
4. **The stationed entries are a prefix.** `check` hands the entries in
   the Wheel's order with the faces of `apart.toml` last, so
   `stationed(entries)` is the slice before the first of them. The path of
   previous and next, the frontier, and "Coming soon" read that slice.
5. **`number` returns an `Option`.** `fn number(entry) -> Option<String>`
   is `None` for an entry with no station, and `fn titled(entry) -> String`
   gives "№ 9 Perfusion" or "Unison". Every caller that printed a number
   takes one of the two, so a new page that names an entry cannot print a
   number by oversight.
6. **The note stands last in the entry's head,** inside
   `<header class="entry-head">`, after the day published. The spec puts
   it "directly under the head"; inside the header it keeps the page's
   three blocks (head, face, body) as the stylesheet lays them out, on a
   phone and beside the face on a wide screen.
7. **The section under the map is a component of its own,**
   `design/components/73-apart.css`, on the tokens alone, with the map's
   small face and caption. The specimen shows it.
8. **A tag's page sets a face with no station under its name as the
   link,** then its line: `<a class="entry-link name">Unison</a>` and the
   line, with no second name. A stationed face's item is unchanged.
9. **The sitemap's `<lastmod>` is the `corrected` day where an entry has
   one.** The spec has `corrected` read by the feed; the sitemap's date is
   "an entry's last change", and leaving it at the published day after a
   correction would say otherwise. It is one line, and it is this plan's
   addition.
10. **The feed's order is sorted on its own key:** the published day, then
    the entry's number, stable over the Wheel's order. Today it is a
    stable sort by day over the Wheel's order, which was the same thing
    while every entry's number was its place in that order; a face with no
    station stands last in the Wheel's order and keeps the number it was
    cast at.
11. **An ADR takes the next number free on `main` when the branch is last
    rebased,** as bridges-structure's plan does; this plan writes `NNNN`.
12. **The `corrected` day is set at the deploy,** on the three corrected
    entries, as the day `main` advances. Until then no entry has the
    field, and the tests use made-up entries.
13. **The words this plan adds that are copy** are none: every word a
    reader meets is the spec's, approved by the operator. The component's
    class names and the check's messages are the program's.

## How each part is built

escapewheel.org is a rig, so `gc weforge-method derive` can make each
part's beads; but a convoy's publish merges its part to `main`, and no
part of this change may reach `main` before the others.

| Part | Built by | Why |
|---|---|---|
| 1. The model | hand | Held off `main` with the rest. |
| 2. The pages | hand | The same; and it builds on the entry's page as bridges-structure leaves it. |
| 3. The feed | hand | The same. |
| 4. The Wheel's own sources | hand | It turns the live Wheel's sources, which must go live with the corrections. |
| 5. The corrections | hand | The operator's approved texts, applied by one session that compares each with the spec. |
| 6. The documents and records | hand | The same branch; it opens the patch and holds it. |

One hand builds all six in order, on the branch `station-faces`, in the
worktree that holds this plan.

## File structure

| File | Part | What changes |
|---|---|---|
| `tools/site/src/source.rs` | 1, 3 | `APART`, `Apart`, `ApartFace`, `apart`, `Entry.apart`, `wheel_order` (1); `Facts.corrected` (1) |
| `tools/site/src/check.rs` | 1 | the rules on `apart.toml`, on an entry's one naming, on `corrected`; `Checked.apart` |
| `tools/site/tests/common/mod.rs` | 1, 2 | `apart` (1); the made-up Wheel's stationless face in `chords` (2) |
| `tools/site/tests/check.rs` | 1 | each rule's made-up source |
| `tools/site/src/render.rs` | 2, 3 | `number`, `titled`, `stationed`, `apart_section`, the entry's head and foot, the lists, the twins (2); `updated`, the feed's order, title, and summary, the sitemap's date (3) |
| `tools/site/tests/render.rs` | 2, 3 | the tests of each part |
| `tools/test/chord/apart.toml`, `tools/test/chord/entries.tsv`, `tools/test/chord-site.sh` | 2 | the made-up Wheel gains a face with no station |
| `design/components/73-apart.css` | 2 | create |
| `design/README.md`, `design/specimen/specimen.html` | 2 | the new component |
| `tools/frames/test-site.mjs` | 2 | the browser tests |
| `site/wheel/0-hub.toml`, `site/wheel/apart.toml`, `wheel/manifest` | 4 | № 9's list; create; Unison's line last |
| `wheel/docs/README.md` | 4 | the manifest's order |
| `entries/9-unison/*.md`, `entries/9-unison/entry.toml` | 5 | the corrected sections and tags |
| `entries/9-perfusion/field-notes.md`, `entries/10-diaphane/function.md`, `entries/10-diaphane/field-notes.md` | 5 | the corrected lines |
| `site/tags.toml` | 5 | `vedanta = "Vedānta"` |
| `site/glossary.toml`, `site/glossary-readings.md` | 5 | Chord's sentence; the sheaths' clause, its reading, and its seal |
| `docs/site.md`, `docs/new-entry.md`, `docs/face-code.md`, `README.md` | 6 | what each describes |
| `docs/adr/NNNN-a-face-of-the-wheel-is-a-sibling-at-its-station-or-has-no-station-yet.md`, `docs/adr/NNNN-the-site-keeps-nothing-that-is-no-longer-true.md` | 6 | create |
| `docs/adr/0008-…`, `docs/superpowers/specs/2026-12-01-wheel-chords-design.md`, `docs/superpowers/specs/2026-11-25-sigil-library-design.md` | 6 | the later decisions, beside the rules they replace |

---

### Part 1: escapewheel.org, the model

**Built by:** a hand. **Depends on:** bridges-structure's build closed.

The Wheel's model in the sources and the program: the file of the faces
with no station, an entry's own record from it, the Wheel's order with
those faces last, the check that holds every entry's face to one naming,
and `corrected`. The Wheel's own sources do not change in this part, and
no page changes: the part is complete when `bin/check` passes and the
rendered site is byte for byte what it was.

**Requirements**

1. `site/wheel/apart.toml` is read as `Apart`: a `heading`, and a
   `[[face]]` for each face with no station, with `face`, `at`, `line`,
   `text`, and `note`, and no other field. A Wheel with no such file, or
   one with no `[[face]]`, has no such face. The file is no part of the
   Wheel: `source::parts` passes over it as it passes over `layers.toml`.
2. No face is named twice: not by one station, not by two, not by a
   station and `apart.toml`, and not twice in `apart.toml`.
3. Every name in `apart.toml` is a face's plain name and the face of an
   entry, and that entry's `number` is the face's `at`. `at` is the `seq`
   of a station of the Wheel.
4. Every entry's face is named exactly once, by a station or by
   `apart.toml`. Where a station names it, the entry's `number` is the
   station's, as now.
5. Each face in `apart.toml` has a `line` that is plain, and a `text` and
   a `note` that are Markdown a page can hold, each with at least one
   word; and the file has a plain `heading` whenever it lists a face.
6. `check` hands the entries in the Wheel's order: the station's number,
   then casting order, and after every stationed face, the faces of
   `apart.toml` in its order. Each entry of such a face carries its record
   as `Entry.apart`; every other entry carries none. `Checked.apart` holds
   the file as read.
7. The Escape Wheel's manifest is held to that order, the faces with no
   station last.
8. `entry.toml` may hold `corrected`, a date alone, no earlier than
   `published`. Nothing reads it yet.
9. Each new rule has a made-up source that breaks it, and `bin/check`
   passes with the rendered site byte for byte what it was.

#### Task 1.1: the file of the faces with no station

**Covers:** 1

Of this, it gives the reading.

Verify: `cargo test -p site` passes with Step 1's tests, `bin/check`
passes, and `diff -r target/base target/after` is empty after
`target/bin/site render --preview --out target/after`.

**Files:**
- Modify: `tools/site/src/source.rs`
- Modify: `tools/site/tests/common/mod.rs`
- Test: `tools/site/tests/check.rs`

- **Before Step 1, the base.** See that bridges-structure's build is
  closed, by the Mayor's word on this part's bead and by what `main`
  holds:

  ```sh
  git fetch rad
  git grep -q 'face-small' rad/main -- design/tokens.json && echo part-2
  git grep -q 'pub const PROVENANCE' rad/main -- tools/site/src/source.rs && echo part-3
  git cat-file -e rad/main:site/templates/face.html && echo part-4
  git cat-file -e rad/main:site/copy/approaches.md && echo part-5
  git grep -q 'fn weigh' rad/main -- tools/site/src/render.rs && echo part-6
  ```

  Expected: all five lines. Without any one, stop: the build waits, and
  its bead says which is missing. Then rebase the branch, which holds
  only the spec and this plan, and check:

  ```sh
  git rebase rad/main
  bin/check
  git push -o no-sync --force-with-lease rad station-faces:refs/heads/station-faces
  ```

  Expected: `bin/check: everything passes`. Then keep the base's
  rendering, which later steps compare with:
  `target/bin/site render --preview --out target/base`, and the made-up
  Wheel's: `cp -R target/check-chord target/base-chord`.
- **Step 1: Write the failing tests,** in `tests/check.rs`, on a made-up
  site as its neighbors are, with a new helper
  `common::apart(root, toml)` that writes `site/wheel/apart.toml`:
  - `a_wheel_with_no_apart_file_passes`: `two_entries_pass`'s site, with
    no file, has no problem; and so has the same site with a file that
    holds only `heading = "Apart"`.
  - `the_apart_file_is_no_part_of_the_wheel`: with the file present, no
    problem says `site/wheel/apart: a part is named`.
  - `the_apart_file_holds_only_its_fields`: a `[[face]]` with a field
    `cast = 2026-11-29` gives a problem that names `site/wheel/apart.toml`
    and `cast`; so does a `[[face]]` that lacks `note`.
- **Step 2: Run them.** `cargo test -p site --test check`. Expected: the
  second fails with the part's message, the third with none, and
  `common::apart` is not defined.
- **Step 3: Implement.**

  ```rust
  // source.rs, beside LAYERS
  /// The file of the Wheel's faces that have no station, in `site/wheel/`.
  pub const APART: &str = "apart.toml";

  /// `site/wheel/apart.toml`: the faces of the Wheel that have no station
  /// yet, in the order they are set down (the operator's decision of
  /// 2 December 2026). The site says of each that it is of the Wheel,
  /// where it was cast, and that its station is not known, and no more.
  #[derive(Debug, Clone, Default, Deserialize)]
  #[serde(deny_unknown_fields)]
  pub struct Apart {
      /// The heading over them on the home page, and the place an entry
      /// of one links up to.
      pub heading: Option<String>,
      #[serde(default, rename = "face")]
      pub faces: Vec<ApartFace>,
  }

  /// One face of the Wheel with no station.
  #[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
  #[serde(deny_unknown_fields)]
  pub struct ApartFace {
      /// Its directory under `faces/`.
      pub face: String,
      /// The number of the station it was cast at: its entry's number,
      /// which its address carries. It says nothing of where it stands.
      pub at: u32,
      /// Its own line, as plain text, where a station's line would stand.
      pub line: String,
      /// Its sentence under the home page's map, in Markdown.
      pub text: String,
      /// The note under its entry's head, in Markdown.
      pub note: String,
  }

  /// Reads `site/wheel/apart.toml`, where the Wheel has one.
  ///
  /// # Errors
  ///
  /// Why it cannot be read.
  pub fn apart(root: &Path) -> Result<Option<Apart>, String>;
  ```

  `apart` is written as `layers` is: `Ok(None)` where the file is absent,
  and a problem that opens `site/wheel/apart.toml:` where it does not
  parse, in one line (`one_line`). In `parts`, the loop over
  `site/wheel/` passes over `APART` as it passes over `LAYERS`. In
  `tests/common/mod.rs`:

  ```rust
  /// Writes `site/wheel/apart.toml`.
  pub fn apart(root: &Path, toml: &str) {
      write(root, "site/wheel/apart.toml", toml);
  }
  ```

  `check` calls `source::apart(root)` and pushes its problem; Task 1.2
  uses what it returns.
- **Step 4: Check.** `cargo test -p site`, then `bin/check`, then the
  comparison in Verify. Expected: pass, and no difference.
- **Step 5: Commit.**
  `git commit -am "Read the file of the Wheel's faces that have no station"`

#### Task 1.2: one naming for every face, and the Wheel's order

**Covers:** 2, 3, 4, 5, 6, 7

Verify: `cargo test -p site` passes with Step 1's tests, `bin/check`
passes, and the rendered site is byte for byte the base's.

**Files:**
- Modify: `tools/site/src/source.rs` (`Entry`, `entries`, `wheel_order`)
- Modify: `tools/site/src/check.rs` (`Checked`, `check`, `places`, `sequence`)
- Modify: every place that builds an `Entry` by its fields, in the
  program and its tests (`grep -rn 'Entry {' tools/site`)
- Test: `tools/site/tests/check.rs`

- **Step 1: Write the failing tests,** each on `two_entries_pass`'s
  site with a third entry, `common::entry(root, 1, "tide-basin", "Tide Basin")`,
  whose face no station lists, and with
  `common::apart(root, APART)` where

  ```rust
  const APART: &str = "heading = \"Station not yet known\"\n\n[[face]]\nface = \"tide-basin\"\nat = 1\nline = \"A line.\"\ntext = \"A sentence.\"\nnote = \"A note.\"\n";
  ```

  and its prayer's line last in the manifest:
  - `a_face_with_no_station_is_named_by_the_apart_file`: no problem.
  - `a_face_is_named_once_in_the_whole_wheel`: the face also listed by a
    station gives "which is listed already"; the `[[face]]` written twice
    gives the same, naming `site/wheel/apart.toml`.
  - `an_apart_face_has_an_entry_of_its_number`: `face = "nadir"`, which
    has no entry, gives "has no entry in entries/"; `at = 0` with the
    entry's number 1 gives a problem that names `entries/1-tide-basin`,
    its number 1, and `at` 0.
  - `an_apart_face_was_cast_at_a_station`: `at = 40` and the entry
    renamed to it gives "no station has seq 40".
  - `an_entrys_face_is_named_by_a_station_or_the_apart_file`: without the
    file, the third entry gives today's "no station in site/wheel/ lists
    its face", reworded to name both: "neither a station nor apart.toml
    in site/wheel/ names its face".
  - `an_apart_faces_words_are_there`: `line = " "`, `text = ""`, and
    `note = "\n"` each give a problem naming the field; `text = "<b>x</b>"`
    gives the Markdown's problem; a file with a `[[face]]` and no
    `heading` gives "a heading whenever it lists a face".
  - `the_entries_go_in_the_wheels_order_with_the_apart_faces_last`:
    `check(root).unwrap()` gives the entries' faces as
    `["salt-and-void", "panthera", "tide-basin"]`, the third with
    `apart == Some(..)` whose `at` is 1 and the others with `None`; and
    `apart.unwrap().faces.len() == 1`.
  - `the_manifest_ends_with_the_apart_faces`: the manifest with Tide
    Basin's line second gives "it must list each entry's prayer in the
    Wheel's order".
- **Step 2: Run them.** `cargo test -p site --test check`. Expected:
  FAIL: the fields and the rules are not there.
- **Step 3: Implement.**

  ```rust
  // source.rs
  pub struct Entry {
      pub slug: String,
      pub facts: Facts,
      pub sections: Vec<(&'static str, String)>,
      /// Its face's record in `apart.toml`, where the face has no
      /// station; `check` sets it. An entry read alone has none.
      pub apart: Option<ApartFace>,
  }

  /// Where each named face stands in the Wheel's order: its station's
  /// number, then its place in the station's list, which is the order of
  /// casting; and after every such face, the faces with no station, in
  /// the order `apart` lists them.
  #[must_use]
  pub fn wheel_order<'a>(parts: &'a [Part], apart: Option<&'a Apart>) -> BTreeMap<&'a str, (u32, usize)>;
  ```

  A face of `apart` takes `(u32::MAX, i)`. In `check`: read `apart`
  before the sort; set each ready entry's `apart` to its record, by its
  face; sort by `wheel_order`, an unnamed face keeping
  `(number, usize::MAX)` as now; and return it in `Checked`:

  ```rust
  pub struct Checked {
      // …
      /// The Wheel's faces that have no station, as written.
      pub apart: Option<Apart>,
  }
  ```

  `places` takes `apart: Option<&Apart>`: after the parts, each
  `[[face]]` goes through the same `faces` set (so a second naming is
  refused wherever the first was), the plain-name rule, and the rule that
  it has an entry; its `line` through `plain`; its `text` and `note`
  through `markdown::render` and a test that the rendered text holds a
  word (`text_has_words`, below); and the `heading` through `plain` where
  a face is listed. The last loop refuses an entry whose face is in
  neither.

  ```rust
  /// Whether Markdown `text` renders to at least one word.
  fn text_has_words(text: &str) -> bool;
  ```

  `sequence` takes `apart` too: for each `[[face]]`, `at` is a key of
  `taken`, or "site/wheel/apart.toml: {face} was cast at {at}, and no
  station has seq {at}"; and its entry's `number` is `at`, or
  "entries/{slug}: its number is {n}, and apart.toml gives the station it
  was cast at as {at}". `wheel` needs no change: it compares the manifest
  with the entries in the order `check` gives them.
- **Step 4: Check.** `cargo test -p site`, `bin/check`, and the
  comparison with `target/base`. Expected: pass, and no difference: the
  Wheel's own sources have no `apart.toml` yet.
- **Step 5: Commit.**
  `git commit -am "Hold every entry's face to one naming, by a station or by the file of the faces with none"`

#### Task 1.3: the day an entry was corrected

**Covers:** 8, 9

Verify: `cargo test -p site --test check` passes with Step 1's test, and
`bin/check` passes with the rendered site byte for byte the base's.

**Files:**
- Modify: `tools/site/src/source.rs` (`Facts`)
- Modify: `tools/site/src/check.rs` (`check`)
- Test: `tools/site/tests/check.rs`

- **Step 1: Write the failing test,**
  `the_day_corrected_is_a_date_alone_no_earlier_than_the_day_published`:
  with `common::fact(root, "0-salt-and-void", "corrected = 2026-12-03")`
  the site passes; with `corrected = 2026-12-03T10:00:00Z` it gives
  "corrected must be a date alone"; with a day before `published` it gives
  "corrected is before published". The existing test
  `a_second_date_is_a_field_the_schema_does_not_have` keeps its made-up
  field, which is not `corrected`; if it uses that name, give it another,
  as `revised`.
- **Step 2: Run it.** Expected: FAIL, `corrected` is an unknown field.
- **Step 3: Implement.**

  ```rust
  // source.rs, in Facts, after `published`
  /// The day its text or tags were last corrected, where they have been:
  /// a date alone. The feed's item takes it as its `<updated>`; the
  /// entry's page shows one date, the day published (the operator's
  /// decisions of 2 December 2026).
  pub corrected: Option<toml::value::Datetime>,
  ```

  In `check`, beside the rule on `published`: `date(&c)` is `Some`, and
  the two days as `YYYY-MM-DD` strings compare `corrected >= published`.
- **Step 4: Check.** `cargo test -p site`, then `bin/check` and the
  comparison with `target/base`.
- **Step 5: Commit.**
  `git commit -am "Let an entry record the day it was corrected"`

---

### Part 2: escapewheel.org, the pages

**Built by:** a hand. **Depends on:** Part 1.

Everything a reader sees of a face with no station, proven on the made-up
Wheel: its section under the map, its entry's head, note, and foot, and
its place in every list. The Wheel's own sources still do not change, so
the rendered site is byte for byte what it was and only the made-up
Wheel's differs.

**Requirements**

1. The made-up Wheel of `tools/test/chord/` holds one face with no
   station, cast at a station that holds a chord, and keeps every chord.
2. A page shows an entry's number only where its face has a station. An
   entry with none is named by its name alone wherever an entry is named:
   the map's captions, a tag's page, the Installation page, the door's
   link, a page's title, and whatever bridges-structure added that names
   an entry (the face's own page and the Approaches page's list).
3. The path of previous and next runs through the stationed entries
   alone. The entry of a face with no station has no previous and no
   next, and its foot row leads up to the section on the home page.
4. The frontier, the dial's hand, the key's line on where the Wheel
   stands, and "Coming soon" are found among the stationed entries alone.
   The dial draws nothing for a face with no station.
5. The home page sets, after the map and outside the heading that counts
   the domains, one section: the file's heading, under an anchor of its
   own, and for each face its sentence and its small face over its name,
   leading to its entry. A Wheel with no such face has no such section.
6. The entry of a face with no station: its head links up to that
   section by the heading; it shows no number; its line stands where a
   station's would; its note stands last in the head. Its title and
   shared description name the face alone, its card bears no sign, and
   everything else is as on any entry.
7. A tag's page, the Installation page, `llms.txt`, and the sitemap set
   such a face after the others; a tag's page sets it under its name and
   its line.
8. The twins say the same: the home page's gives the section after the
   domains; the entry's gives the face's name with no number, its line,
   its note, and its place as the section's heading.
9. The station such a face was cast at shows nothing of it.
10. The browser tests prove the section on a wide screen and on a phone,
    and the chord's tests pass unchanged.

#### Task 2.1: a face with no station in the made-up Wheel, named without a number

**Covers:** 1, 2, 9

Verify: `cargo test -p site` and `bin/check` pass; the Wheel's own
rendering is byte for byte `target/base`; and in the made-up Wheel's,
`grep -rl '№ 2 Athanor' target/check-chord` finds nothing.

**Files:**
- Create: `tools/test/chord/apart.toml`
- Modify: `tools/test/chord/entries.tsv`, `tools/test/chord-site.sh`, `tools/site/tests/common/mod.rs` (`chords`)
- Modify: `tools/site/src/render.rs` (`number`, `numbered`, `numbered_at`, `faces_linked_md`, `door`, the entry's title, and each other caller of `number`)
- Test: `tools/site/tests/render.rs`

- **Step 1: Give the made-up Wheel the face.** Athanor is kept in
  `faces/` and the made-up Wheel does not use it. Add the row, last, to
  `entries.tsv` (tabs between fields):

  ```text
  2	athanor	Athanor	2026-11-29
  ```

  and create `tools/test/chord/apart.toml`:

  ```toml
  heading = "Station not yet known"

  [[face]]
  face = "athanor"
  at = 2
  line = "A made-up line of its own."
  text = "Athanor was cast at № 2 and proved to work something other than its station."
  note = "Cast at № 2, for Calcination. Its station in the Wheel is not yet known."
  ```

  In `chord-site.sh`, after the Hub is copied:
  `cp "$chord/apart.toml" "$into/site/wheel/apart.toml"` (the script
  copies the repository's `site/`, which from Part 4 holds the Wheel's
  own `apart.toml`; the made-up Wheel takes its own in its place). In
  `chords`, write the same file with `apart`. The row is last, so both
  write the manifest with its line last.
- **Step 2: Write the failing tests,** on `chords`:
  - `a_face_with_no_station_bears_no_number`: no page of the rendering,
    its twins, `feed.xml`, or `llms.txt` holds `№ 2 Athanor` or
    `№ 2 Calcination · Athanor`; the entry's page holds `<h1>Athanor</h1>`
    and no `class="number"` in its head; its `<title>` is
    `Athanor · escapewheel.org`.
  - `the_station_it_was_cast_at_shows_nothing_of_it`: on `/wheel/hub/`,
    Calcination's turn names Tide Basin, Meniscus, and Nadir and not
    Athanor; and no ledger of the home page names it.
  - `the_door_names_a_face_with_no_station_by_its_name_alone`: with
    Athanor's day set to the latest, the door's link is
    `aria-label="Athanor, the newest entry"`.
- **Step 3: Run them.** Expected: FAIL: the pages print `№ 2`.
- **Step 4: Implement.**

  ```rust
  /// An entry's number as a page shows it: its station's, where its face
  /// has a station. A face with none bears no number (the operator's
  /// decision of 2 December 2026): the number in its address says where
  /// it was cast, and no page reads it as its place.
  fn number(entry: &Entry) -> Option<String> {
      entry.apart.is_none().then(|| format!("№ {}", entry.facts.number))
  }

  /// An entry by its number and name, or by its name alone where it has
  /// no number: `№ 9 Perfusion`, `Unison`.
  fn titled(entry: &Entry) -> String;
  ```

  `numbered` writes the `<span class="number">` only where there is a
  number; `numbered_at` and `faces_linked_md` go through `titled`. Then
  `grep -n 'number(' tools/site/src/render.rs`: every caller takes the
  `Option` or `titled`, the entry's head, its title, the twin's first
  line, and the door's label among them. Where bridges-structure has
  added a caller, it is treated the same: the face's own page (its title
  `<№> <Name> · escapewheel.org` and its `alone-name` link, by that
  plan's Part 4) and the Approaches page's list (through `numbered_at`,
  by its Part 5), with one assertion each added to this step's first
  test: `/faces/athanor/` holds no `№`, and the Approaches list names
  `Athanor` alone. `faces_linked`, which a station's unit uses, is given
  stationed entries only and keeps its number.
- **Step 5: Check.** `cargo test -p site`, `bin/check`, the comparison
  with `target/base`, and the grep in Verify.
- **Step 6: Commit.**
  `git commit -am "Show an entry's number only where its face has a station"`

#### Task 2.2: the path and the frontier

**Covers:** 3, 4

Verify: `cargo test -p site --test render` passes with Step 1's tests;
`bin/check` passes; the Wheel's own rendering is byte for byte
`target/base`.

**Files:**
- Modify: `tools/site/src/render.rs` (`stationed`, `Soon::new`, `stands`, `render`'s loop over the entries)
- Test: `tools/site/tests/render.rs`

- **Step 1: Write the failing tests,** on `chords`:
  - `the_path_runs_through_the_stationed_faces_alone`: Cupel's page, the
    last stationed entry, has no `rel="next"`; Athanor's page has neither
    `rel="prev"` nor `rel="next"`, and one `rel="up"` whose `href` is
    `/#station-not-yet-known` and whose text is `The Wheel`; no page's
    `rel="next"` or `rel="prev"` leads to `/entries/2-athanor/`.
  - `a_face_with_no_station_moves_no_frontier`: with a second file-listed
    face, `at = 3`, of an entry numbered 3 published last, the key's line
    still reads "Where the Wheel stands" at Prāṇa (seq 3) with Cupel
    alone, and "Coming soon" stands where it stands without the face.
    Then with Cupel's entry and listing removed and that face kept, the
    line names Calcination (seq 2): a face cast at № 3 with no station
    does not make № 3 the frontier.
  - `the_dial_draws_nothing_for_a_face_with_no_station`: the figure's SVG
    of `chords` with and without Athanor is the same string.
- **Step 2: Run them.** Expected: FAIL: the path runs through Athanor,
  and the frontier follows the highest entry number.
- **Step 3: Implement.**

  ```rust
  /// The entries whose faces have stations: those before the first face
  /// with none, since the check hands the entries in the Wheel's order
  /// with those faces last. The path, the frontier, and "Coming soon"
  /// read these alone: a face with no station is at no place.
  fn stationed(entries: &[Kept]) -> &[Kept] {
      &entries[..entries.partition_point(|(e, _)| e.apart.is_none())]
  }
  ```

  `Soon::new` and `stands` take `stationed(entries)`. In `render`'s loop
  over the entries, `before` and `after` are taken within
  `stationed(entries)` for a stationed entry and are `None` for the rest.
  In `entry_page` and `twin::entry`, `up` for an entry with `apart` is

  ```rust
  Step { href: format!("/#{}", source::anchor(heading)), name: "The Wheel".to_owned() }
  ```

  where `heading` is `Checked.apart`'s; thread it as
  `apart: Option<&Apart>` beside `parts`, in the tuple that already
  carries the parts and the chord. The home page's own foot row is
  unchanged.
- **Step 4: Check.** `cargo test -p site`, `bin/check`, and the
  comparison with `target/base`.
- **Step 5: Commit.**
  `git commit -am "Run the path and find the frontier among the faces that have stations"`

#### Task 2.3: the section under the map

**Covers:** 5

Verify: `cargo test -p site --test render` passes with Step 1's tests;
`bin/check` passes; the Wheel's own home page is byte for byte the
base's.

**Files:**
- Create: `design/components/73-apart.css`
- Modify: `tools/site/src/render.rs` (`apart_section`, `render`)
- Modify: `design/README.md`, `design/specimen/specimen.html`
- Test: `tools/site/tests/render.rs`

- **Step 1: Write the failing tests:**
  - `the_faces_with_no_station_stand_apart_under_the_map`: on `chords`,
    the home page holds, after `</ol>` of `class="domains"` and before
    the page's foot, one
    `<section class="apart" aria-labelledby="station-not-yet-known">`
    with `<h2 class="label" id="station-not-yet-known">Station not yet known</h2>`,
    then Athanor's sentence as a paragraph, then a
    `<figure class="map-face">` whose link leads to `/entries/2-athanor/`
    and whose caption is `Athanor`, with no `class="number"`. The section
    stands after the heading "The one domains" block and is no child of
    `class="domains"`.
  - `a_wheel_with_every_face_at_a_station_has_no_such_section`: the home
    page of `two_parts`'s site holds no `class="apart"`.
  - `the_apart_sentence_links_as_the_wheels_copy_does`: with a glossary
    term and a station's name in the sentence, each is a link, the term
    by its first use on the page.
- **Step 2: Run them.** Expected: FAIL, no section.
- **Step 3: Implement.**

  ```rust
  /// The Wheel's faces that have no station, under the home page's map
  /// and outside its count of the domains: the heading, and for each
  /// face its sentence and its small face over its name, leading to its
  /// entry. No number stands with the name, and nothing here says where
  /// such a face belongs (the operator's decisions of 2 December 2026).
  /// With no such face there is no section.
  fn apart_section(apart: Option<&Apart>, entries: &[Kept], links: &Links) -> Result<String, String>;
  ```

  The heading's `id` is `source::anchor(heading)`. A face's sentence is
  `markdown::render_linked(&face.text, links)`; its figure is
  `map_faces`'s single-face form with `titled(entry)` as the caption's
  text. `render` appends it to `home` after `domains(parts, entries)`.

  `73-apart.css`, on the tokens alone and adding no color: the section
  takes a section's top margin and hairline, as the map's rows do; the
  sentence is set in the body's measure; the figure is the map's, at
  `--dial-size` of the map's small faces. Read `70-wheel.css` for the
  map's own rules and reuse its custom properties; write no size that a
  token already names. In `design/README.md` add the component to its
  list, in the words the neighbors use, and in the specimen one instance
  with a kept face, as the chord's is shown.
- **Step 4: Check.** `cargo test -p site`, `bin/check`, and the
  comparison of the Wheel's own home page with the base's.
- **Step 5: Commit.**
  `git commit -am "Set the faces that have no station apart, under the map"`

#### Task 2.4: the entry of a face with no station

**Covers:** 6

Verify: `cargo test -p site --test render` passes with Step 1's tests;
`bin/check` passes; the Wheel's own rendering is byte for byte
`target/base`.

**Files:**
- Modify: `tools/site/src/render.rs` (`entry_page`, `introduce`, `describe`, `render`)
- Modify: `design/components/40-entry.css`
- Test: `tools/site/tests/render.rs`

- **Step 1: Write the failing tests,** on `chords`, for
  `/entries/2-athanor/`:
  - `its_head_links_up_to_the_section_and_holds_its_line_and_note`: the
    head opens with
    `<nav class="place" aria-label="Place"><a href="/#station-not-yet-known">Station not yet known</a></nav>`,
    then `<h1>Athanor</h1>`, then
    `<p class="standfirst">A made-up line of its own.</p>`, then the day
    published, then, last in the header,
    `<div class="apart-note">` holding the note as a paragraph. Where the
    entry has a statement (give Athanor's `formulation.md` an opening
    block quote), bridges-structure's `<blockquote class="statement">`
    stands where that plan puts it, after the line and before the day
    published, and the note still stands last.
  - `its_note_links_its_first_uses`: `Calcination` in the note is a link
    to `/wheel/hub/#calcination`, and a section below that names
    Calcination does not link it again in the open page's region.
  - `its_description_is_its_own_line`: the page's
    `<meta name="description">` is the line; the feed's `<summary>` for
    it is the line.
  - `its_card_bears_no_sign`: `Card::Entry` for it has `sign: None`.
  - `a_stationed_entrys_page_is_what_it_was`: Cupel's page in `chords` is
    byte for byte its page in `target/base-chord`, but for links that
    Athanor's presence makes or unmakes; assert the head and the foot row
    by string.
- **Step 2: Run them.** Expected: FAIL.
- **Step 3: Implement.** In `entry_page`, an entry with `apart` takes
  the head from its record: the `place` nav with the one link, by the
  file's heading; no `<div class="number">`; the standfirst from
  `apart.line` through `markdown::link_plain`; and after the day
  published,

  ```rust
  format!("<div class=\"apart-note\">\n{}</div>", markdown::render_linked(&a.note, links)?)
  ```

  The head is rendered before the face's data and the sections, so the
  note's terms and names are the page's first uses.
  `section_links` already leaves out the entry's own station; an entry
  with none leaves out only itself. `introduce` returns `apart.line` for
  such an entry, and `describe` the same line. The card's sign is already
  `None` where `place` finds nothing; the test holds it. In
  `40-entry.css`: `.entry-head .apart-note` takes the body's size and the
  quiet ink of the day published, a top margin of `--space-4`, and no
  rule; it adds no color.
- **Step 4: Check.** `cargo test -p site`, `bin/check`, the comparison
  with `target/base`.
- **Step 5: Commit.**
  `git commit -am "Give the entry of a face with no station its own head, note, and foot"`

#### Task 2.5: the lists

**Covers:** 2, 7

Verify: `cargo test -p site --test render` passes with Step 1's tests,
and `bin/check` passes.

**Files:**
- Modify: `tools/site/src/render.rs` (`tag_page`, `twin::tag`)
- Modify: `tools/site/tests/common/mod.rs` (a tag for the made-up Wheel's test, where the test needs one)
- Test: `tools/site/tests/render.rs`

- **Step 1: Write the failing tests,** on `chords` with the tag
  `state:vitality` given to Cupel's and Athanor's entries
  (`common::fact`):
  - `a_tags_page_sets_a_face_with_no_station_last_under_its_name_and_line`:
    `/tags/state/vitality/` lists Cupel's item, as today, then Athanor's:
    `<a class="entry-link name" href="/entries/2-athanor/">Athanor</a><span class="line">A made-up line of its own.</span>`,
    with no `<span class="name">` of a station and no number.
  - `the_installation_page_heads_it_with_its_name_alone_and_last`: the
    last face's heading on `/install/` is `Athanor`, with no
    `class="number"`.
  - `llms_txt_and_the_sitemap_set_it_last_among_the_entries`: in each,
    `/entries/2-athanor/` follows `/entries/3-cupel/`.
- **Step 2: Run them.** Expected: the first FAILS (the item repeats the
  name, as a station's name and as the link); the others pass already, by
  the order `check` hands over and by Task 2.1, and stay as proofs.
- **Step 3: Implement** Decision 8 in `tag_page`, and the same in
  `twin::tag`: `- [Athanor](…index.md): A made-up line of its own.`
- **Step 4: Check.** `cargo test -p site`, `bin/check`.
- **Step 5: Commit.**
  `git commit -am "List a face with no station last, under its own name and line"`

#### Task 2.6: the twins

**Covers:** 8

Verify: `cargo test -p site --test render` passes with Step 1's tests,
and `bin/check` passes.

**Files:**
- Modify: `tools/site/src/render.rs` (`twin::home`, `twin::entry`)
- Test: `tools/site/tests/render.rs`

- **Step 1: Write the failing tests,** on `chords`:
  - `the_home_twin_gives_the_section_after_the_domains`: `/index.md`
    holds, after the last domain and before the path's line,
    `## Station not yet known`, Athanor's sentence, and
    `- [Athanor](/entries/2-athanor/index.md)`.
  - `the_entrys_twin_says_what_the_page_says`:
    `/entries/2-athanor/index.md` opens `# Athanor`, then the line, then
    the note as a paragraph, and among its facts
    `- Place: [Station not yet known](/index.md)`; it holds no `№` and no
    `- Chord:`; its path's line names the Wheel and no neighbor.
- **Step 2: Run them.** Expected: FAIL.
- **Step 3: Implement,** in the twins' own style: links between twins
  end `index.md`, and a twin links no glossary term. The note and the
  sentence are written as their Markdown source, through
  `ensure_newline`.
- **Step 4: Check.** `cargo test -p site`, `bin/check`.
- **Step 5: Commit.**
  `git commit -am "Say in the twins what the pages say of a face with no station"`

#### Task 2.7: the browser tests

**Covers:** 10

Verify: `bin/check` passes, with the new checks printed `ok` by
`node tools/frames/test-site.mjs`, and every chord check as before.

**Files:**
- Modify: `tools/frames/test-site.mjs`

- **Step 1: Write the checks,** in the block that serves
  `target/check-chord`, at the wide viewport and at the phone's, as its
  neighbors do:
  - the section `.apart` exists on `/`, stands below `.domains`'s bottom
    edge, and lies within the page's width;
  - its face's well has the width of a `.map-face` well of the map on the
    same page;
  - the page does not scroll sideways (`scrollWidth <= clientWidth`) on
    `/` and on `/entries/2-athanor/`;
  - on `/entries/2-athanor/`, `.apart-note` is shown and lies inside
    `.entry-head`;
  - the figure's SVG holds as many elements of class `chord-mark` as it
    held before this change (count them in `target/base-chord` first, and
    write the number), and no element the stylesheet does not already
    name.
- **Step 2: Run them.** `bin/check`. Expected: `ok` for each, and the
  chord's checks unchanged.
- **Step 3: Commit.**
  `git commit -am "Prove the section under the map and its entry in a browser"`
