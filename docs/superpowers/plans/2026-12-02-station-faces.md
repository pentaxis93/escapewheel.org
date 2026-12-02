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
   addition, put to the operator with the plan. Two more choices go past
   the spec's letter and are put with it: the note's place (Decision 6),
   and that the feed's summary of a face with no station is its own line,
   where the spec names its title and categories alone; the summary is
   written from the face's place and would otherwise read "№ 9 Unison.".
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
| `docs/adr/0005-…`, `docs/adr/0008-…`, `docs/superpowers/specs/2026-12-01-wheel-chords-design.md`, `docs/superpowers/specs/2026-11-25-sigil-library-design.md` | 6 | the later decisions, beside the rules they replace |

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
   a `note` that are Markdown a page can hold; the file has a plain
   `heading` whenever it lists a face; and each of the four holds at
   least one word.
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
  /// Writes `site/wheel/apart.toml`. Call it after `parts`, which
  /// replaces the whole of `site/wheel/`, and before the `entry` of a
  /// face it names, which `cast` then leaves at no station.
  pub fn apart(root: &Path, toml: &str) {
      write(root, "site/wheel/apart.toml", toml);
  }
  ```

  Two more changes there keep every made-up site sound once the
  repository has an `apart.toml` of its own (Part 4). `site_in` copies
  the repository's `site/`, so it removes the copied file, as it removes
  `tags.toml` and the door:
  `let _ = fs::remove_file(dir.join("site/wheel/apart.toml"));`, with a
  comment that the repository's file names a face a made-up site lacks.
  And `cast` returns early for a face that `apart.toml` names (a line
  `face = "<face>"` in that file), as it does for a face a station
  already lists; without that, `entry` would list the face at the station
  of its number.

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
  site with a third entry whose face no station lists. Build it in this
  order, so that `cast` leaves the face at no station:
  `keep(root, "tide-basin")`, then `apart(root, APART)`, then
  `entry(root, 1, "tide-basin", "Tide Basin")`, where

  ```rust
  const APART: &str = "heading = \"Station not yet known\"\n\n[[face]]\nface = \"tide-basin\"\nat = 1\nline = \"A line.\"\ntext = \"A sentence.\"\nnote = \"A note.\"\n";
  ```

  `entry` appends each prayer's line as it is called, so the third
  entry's line is last in the manifest:
  - `a_face_with_no_station_is_named_by_the_apart_file`: no problem.
  - `a_face_is_named_once_in_the_whole_wheel`: the face also listed by a
    station gives "which is listed already" (write the station's
    `faces = ["tide-basin"]` into its file by hand, since `cast` leaves a
    face the file names alone); the `[[face]]` written twice gives the
    same, naming `site/wheel/apart.toml`.
  - `an_apart_face_has_an_entry_of_its_number`: `face = "nadir"`, which
    has no entry, gives "has no entry in entries/"; `at = 0` with the
    entry's number 1 gives a problem that names `entries/1-tide-basin`,
    its number 1, and `at` 0.
  - `an_apart_face_was_cast_at_a_station`: `at = 40` and the entry
    renamed to it gives "no station has seq 40".
  - `an_entrys_face_is_named_by_a_station_or_the_apart_file`: without the
    file, the third entry gives today's "no station in site/wheel/ lists
    its face", reworded to name both: "neither a station nor apart.toml
    in site/wheel/ names its face". The existing test
    `every_entry_has_its_place_in_the_wheel` asserts the old words and
    takes the new ones in this commit.
  - `an_apart_faces_words_are_there`: `line = " "`, `line = "!!!"`,
    `text = ""`, `note = "\n"`, and `heading = "…"` each give a problem
    naming the field; `text = "<b>x</b>"`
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
  through `markdown::render`; the `heading` through `plain` where a face
  is listed; and all four through `worded`, below. The last loop refuses an entry
  whose face is in neither.

  ```rust
  /// Whether `text` holds a word: at least one letter or digit.
  fn worded(text: &str) -> bool {
      text.chars().any(char::is_alphanumeric)
  }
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
the rendered site is byte for byte what it was, but for `assets/site.css`
once a task adds to the stylesheet, and only the made-up Wheel's differs.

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
- Test: `tools/site/tests/render.rs` (the new tests; and `CHORD_ORDER` and the feed's test, which count the made-up Wheel's entries)

- **Step 1: Give the made-up Wheel the face.** Athanor is kept in
  `faces/` and the made-up Wheel does not use it. Add the row, last, to
  `entries.tsv` (tabs between fields):

  ```text
  2	athanor	Athanor	2026-11-25
  ```

  Its day is earlier than every other row's, so that it is the newest
  of nothing and the door's and the feed's existing tests keep their
  faces. Create `tools/test/chord/apart.toml`:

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
  `chords`, write the same file with `apart` after `parts` and before the
  loop over the rows, so that `entry` leaves Athanor at no station. The
  row is last, so both write the manifest with its line last.
  Three existing tests count the made-up Wheel's entries, and take the
  eighth in this step, which is the one change this plan makes to a test
  of the chord's: `CHORD_ORDER` gains `"2-athanor"`, last, and its
  length; `the_feed_lists_its_items_by_publication_newest_first` expects
  eight ids, Athanor's last, as the oldest; and
  `the_doors_face_is_the_newest_by_day_then_station_then_casting` is read
  to see that it still holds, as it does with Athanor the oldest. Where
  bridges-structure has changed `chord-site.sh` or the rows' form (its
  Part 6 gives the made-up Wheel a song), keep its changes and add the
  row and the copy beside them; `chords` reads the day as the row's
  fourth field, and must still.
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
  `grep -n 'number(\|facts\.number\|№' tools/site/src/render.rs`: every
  caller of `number` takes the `Option` or `titled`, and every other line
  that prints a number or reads `facts.number` for what a page shows is
  brought to them, the entry's head, its title, the twin's first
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

#### Task 2.2: the section under the map

**Covers:** 5

Verify: `cargo test -p site --test render` passes with Step 1's tests;
`bin/check` passes; the Wheel's own rendering is byte for byte
`target/base` but for `assets/site.css`, which gains the component.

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
    is no child of `class="domains"`.
  - `a_wheel_with_every_face_at_a_station_has_no_such_section`: the home
    page of `two_parts`'s site holds no `class="apart"`.
  - `the_apart_sentence_links_as_the_wheels_copy_does`: with a glossary
    term and a station's name in the sentence, each is a link; and the
    glossary's locators for the home page hold that term.
  - `two_faces_cast_at_one_station_stand_each_alone`: with a second
    file-listed face, Thermal (`keep` it), also `at = 2`, the section
    holds two `<figure class="map-face">`, each with one face and its own
    name, no `class="map-face chord"`, and no `class="number"`.
- **Step 2: Run them.** Expected: FAIL, no section.
- **Step 3: Implement.**

  ```rust
  /// The Wheel's faces that have no station, under the home page's map
  /// and outside its count of the domains: the heading, and for each
  /// face its sentence and its small face over its name, leading to its
  /// entry. No number stands with the name, and nothing here says where
  /// such a face belongs (the operator's decisions of 2 December 2026).
  /// With no such face there is no section.
  fn apart_section(apart: Option<&Apart>, parts: &[Part], entries: &[Kept], links: &Links) -> Result<String, String>;
  ```

  The heading's `id` is `source::anchor(heading)`. The section links as
  a region of its own that also knows the Wheel's names, which the home
  page's own links do not:
  `let named = links.with_names(&wheel_names(parts, entries));`, each
  sentence through `markdown::render_linked(&face.text, &named)`, and
  then `links.close(named)`, bridges-structure's `Links::close`, so that
  the glossary's locators count what it linked. A term the page linked
  above the map may so link once more here, as it does in a fold. Each
  face's figure is written here, one to a face,
  `<figure class="map-face">` with `small_linked` and a caption that
  links `titled(entry)`: never through `map_faces`, which gathers faces
  of one number into a station's unit. `render` appends the section to
  `home` after `domains(parts, entries)`, and gives the function the
  parts for the names.

  `73-apart.css`, on the tokens alone and adding no color: the section
  takes a section's top margin and hairline, as the map's rows do; the
  sentence is set in the body's measure; the figure is the map's, at
  `--dial-size` of the map's small faces. Read `70-wheel.css` for the
  map's own rules and reuse its custom properties; write no size that a
  token already names. In `design/README.md` add the component to its
  list, in the words the neighbors use, and in the specimen one instance
  with a kept face, as the chord's is shown.
- **Step 4: Check.** `cargo test -p site`, `bin/check`, and
  `diff -r target/base target/after`, which names `assets/site.css`
  alone.
- **Step 5: Commit.**
  `git commit -am "Set the faces that have no station apart, under the map"`

#### Task 2.3: the path and the frontier

**Covers:** 3, 4

Verify: `cargo test -p site --test render` passes with Step 1's tests;
`bin/check` passes; the Wheel's own rendering is byte for byte
`target/base` but for `assets/site.css`.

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
    face, Thermal (`keep` it), `at = 3`, of an entry numbered 3 published
    last, the key's line
    still reads "Where the Wheel stands" at Prāṇa (seq 3) with Cupel
    alone, and "Coming soon" stands where it stands without the face.
    Then with Cupel's entry and listing removed and that face kept, the
    line names Calcination (seq 2): a face cast at № 3 with no station
    does not make № 3 the frontier.
  - `the_dial_draws_nothing_for_a_face_with_no_station`: the figure's SVG
    of `chords` with and without Athanor is the same string. This one is
    a guard and passes today, since the dial reads a station's list; it
    holds the behavior against a later change.
- **Step 2: Run them.** Expected: the first two FAIL: the path runs
  through Athanor, and the frontier follows the highest entry number.
  The second test edits the manifest by hand where it removes Cupel, as
  its neighbors do with `manifest`.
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
  comparison with `target/base`, which names `assets/site.css` alone.
- **Step 5: Commit.**
  `git commit -am "Run the path and find the frontier among the faces that have stations"`

#### Task 2.4: the entry of a face with no station

**Covers:** 6

Verify: `cargo test -p site --test render` passes with Step 1's tests;
`bin/check` passes; the Wheel's own rendering is byte for byte
`target/base` but for `assets/site.css`.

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
    to `/wheel/hub/#calcination`, and an open section below it that names
    Calcination (give the entry a `function.md` that does) does not link
    it again.
  - `its_description_is_its_own_line`: the page's
    `<meta name="description">` is the line; the feed's `<summary>` for
    it is the line.
  - `its_card_bears_no_sign`: `Card::Entry` for it has `sign: None`. This
    one is a guard and passes today, since the sign is taken from the
    face's place; it holds the behavior against a later change.
  - `a_stationed_entrys_head_and_foot_are_what_they_were`: Cupel's page
    in `chords` holds its head as today's, by string (its `place` nav to
    the Hub, the pass, and Prāṇa, its `<div class="number">№ 3</div>`, and
    its line), and no `class="apart-note"`.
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
    holds, last, after the last domain,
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
  `target/check-chord`, at 1280 px and at 390 px, the widths the chord's
  checks there use:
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

---

### Part 3: escapewheel.org, the feed

**Built by:** a hand. **Depends on:** Part 2.

An item follows its own entry, and nothing else moves it: a correction
moves its `<updated>`, and the item of a face with no station is named and
ordered as the spec gives. Proven on made-up entries; no entry of the
Wheel's own has `corrected` until the deploy, so `feed.xml` is byte for
byte the base's.

**Requirements**

1. An item's `<id>` and `<published>` are as now. Its `<updated>` is its
   published instant, or, where its entry has `corrected`, that day's
   instant, made as every instant is: the day, with the entry's number
   counted as seconds from midnight.
2. The feed's own `<updated>` is the latest instant any item bears,
   published or updated.
3. The feed's order is publication's: the published day, then the
   entry's number, then the Wheel's order, the newest first. It never
   reads `<updated>`.
4. The item of a face with no station has the face's name alone as its
   title, its tags as its categories with no domain among them, and its
   own line as its summary.
5. The chord's line is as it was: only in the item of a face published at
   a station that already held one.
6. The sitemap's `<lastmod>` for an entry is its `corrected` day where it
   has one.
7. Three cases are proven apart: an item with no `corrected` is byte for
   byte the base's; a corrected item of a stationed face differs only in
   `<updated>` and its content; the item of a face with no station
   differs also in its title, its categories, and its summary.
8. Two items may bear one `<updated>`, and the feed renders them in
   publication's order all the same.

#### Task 3.1: a correction moves an item's updated date

**Covers:** 1, 2, 6, 8

Verify: `cargo test -p site --test render` passes with Step 1's tests;
`bin/check` passes; `cmp target/base/feed.xml target/after/feed.xml` and
the same for `sitemap.xml` report no difference after
`target/bin/site render --preview --out target/after`.

**Files:**
- Modify: `tools/site/src/render.rs` (`instant`, `feed`, `sitemap`)
- Test: `tools/site/tests/render.rs`

- **Step 1: Write the failing tests,** on `chords`:
  - `a_correction_moves_an_items_updated_and_nothing_else_of_its_dates`:
    render once; set `corrected = 2026-12-05` on Cupel's entry (number
    3); render again. Cupel's item has
    `<published>2026-11-27T00:00:03Z</published>` in both and
    `<updated>2026-12-05T00:00:03Z</updated>` in the second; its `<id>` is
    the same; every other item is byte for byte the same; and the feed's
    own `<updated>` is `2026-12-05T00:00:03Z`.
  - `two_corrected_items_may_bear_one_instant`: with the same `corrected`
    day on Tide Basin's and Meniscus's entries (both number 2), both
    items bear `<updated>2026-12-05T00:00:02Z</updated>`, and the feed's
    order of items is what it was.
  - `the_sitemap_dates_a_corrected_entry_by_its_correction`: Cupel's
    `<lastmod>` is `2026-12-05`, and every other entry's is its published
    day.
- **Step 2: Run them.** Expected: FAIL.
- **Step 3: Implement.**

  ```rust
  /// An instant of `day` for the entry numbered `n`: the day, with the
  /// number counted as seconds from midnight, so that it is a valid date
  /// for every number the Wheel can reach and never comes from the time
  /// of the build.
  fn instant_of(day: &str, n: u32) -> String;

  /// The instant an entry was published.
  fn instant(entry: &Entry) -> String;

  /// The instant an entry's item was last changed: the day it was
  /// corrected, where it has been, and else the instant it was published.
  /// A correction is meant to be seen, so it moves this and nothing else
  /// (the operator's decisions of 2 December 2026).
  fn updated(entry: &Entry) -> String;
  ```

  `feed` writes `<published>` from `instant` and `<updated>` from
  `updated`, and takes its own `<updated>` as the maximum of `updated`
  over the entries. `sitemap` gives
  `entry.facts.corrected.as_ref().map_or_else(|| day(&published), day)`.
  Then search the tests bridges-structure added for one that holds an
  item's `<updated>` equal to its `<published>`
  (`grep -n 'updated' tools/site/tests/render.rs`): where one does, it
  holds for an entry with no `corrected`, and says so in its name or its
  comment; change no assertion on an uncorrected entry.
- **Step 4: Check.** `cargo test -p site`, `bin/check`, and the two
  comparisons in Verify.
- **Step 5: Commit.**
  `git commit -am "Move a feed item's updated date when its entry is corrected"`

#### Task 3.2: the item of a face with no station, and the feed's own order

**Covers:** 3, 4, 5, 7

Verify: `cargo test -p site --test render` passes with Step 1's tests;
`bin/check` passes; `cmp target/base/feed.xml target/after/feed.xml`
reports no difference.

**Files:**
- Modify: `tools/site/src/render.rs` (`feed`)
- Test: `tools/site/tests/render.rs`

- **Step 1: Write the failing tests,** on `chords`:
  - `the_item_of_a_face_with_no_station_is_named_and_filed_by_itself`:
    Athanor's item has `<title>Athanor</title>`, no `<category>` whose
    term is a part's label, and
    `<summary>A made-up line of its own.</summary>`; given a tag, it has
    that tag's category. Its content opens with no "Chord at" line.
  - `the_feed_keeps_publications_order_with_a_face_at_no_station`: with
    Athanor's day set to 2026-11-27, the day of Datum Zero (number 1) and
    Cupel (number 3), the feed sets Cupel's item, then Athanor's (number
    2), then Datum Zero's: by number within the day, though Athanor
    stands last in the Wheel's order. With Athanor's day set to Nadir's
    (number 2, 2026-11-30) the two are alike in day and number, and
    Athanor's item comes first: of two alike it is second in
    publication's order, and the feed runs newest first.
  - `the_three_cases_of_a_changed_item`: against a first rendering, (a)
    an entry untouched gives the same bytes; (b) Cupel with `corrected`
    and one changed sentence differs only in `<updated>` and `<content>`;
    (c) Tide Basin moved from its station's list to `apart.toml` (a
    second `[[face]]`, `at = 2`, and the manifest written again with its
    line among the last, as the check then wants), with `corrected`,
    differs in `<title>`, `<category>`, `<summary>`,
    `<updated>`, and `<content>`, and in nothing else; and Nadir's item,
    published into that chord on a later day, then differs in its "Chord
    at" line alone, which names Meniscus and Nadir and no longer Tide
    Basin.
- **Step 2: Run them.** Expected: FAIL.
- **Step 3: Implement.** The title is `titled(entry)`. The sort becomes

  ```rust
  // Publication's order, the newest first: the day, then the number, and
  // of entries alike in both the Wheel's order, in which they already
  // stand, so a stable sort is enough. A face with no station keeps the
  // number it was cast at and stands last in the Wheel's order.
  by_day.sort_by_key(|(e, _)| (day(&e.facts.published), e.facts.number));
  ```

  The summary is `describe`, which Task 2.4 gave the line; the category
  of the part is already written only where `place` finds one.
  `chord_line` is not changed. `newest` is not changed: its key is the
  same, and of equal keys it takes the last, which is the face with no
  station.
- **Step 4: Check.** `cargo test -p site`, `bin/check`, and the
  comparison in Verify.
- **Step 5: Commit.**
  `git commit -am "Name the feed's item of a face with no station by the face alone, and sort the feed on its own key"`

---

### Part 4: escapewheel.org, the Wheel's own sources

**Built by:** a hand. **Depends on:** Part 3.

The Wheel's own sources take the shape: № 9 lists Perfusion alone, Unison
is the one face of `apart.toml`, and the Escape Wheel's manifest sets its
prayer last. From here the rendered site differs from the base: this part
ends with a reading of what changed.

**Requirements**

1. In `site/wheel/0-hub.toml` Vyāna's `faces` is `["perfusion"]`.
2. `site/wheel/apart.toml` is the spec's, word for word: the heading, and
   Unison with `at = 9`, its line, its sentence, and its note.
3. `wheel/manifest` holds the same twelve lines, Unison's last, and no
   file under `wheel/` but the manifest changes.
4. `wheel/docs/README.md` says where the line of a face with no station
   goes.
5. `bin/check` passes, and the rendered site differs from the base only
   as the spec gives.

#### Task 4.1: № 9, the file, and the manifest

**Covers:** 1, 2, 3, 5

Verify: `bin/check` passes; `git diff --stat HEAD~1 -- wheel` names
`wheel/manifest` alone; and each point of Step 3 is read true in
`target/after`.

**Files:**
- Modify: `site/wheel/0-hub.toml`, `wheel/manifest`
- Create: `site/wheel/apart.toml`

- **Step 1: Turn the sources,** in one commit, since the check holds
  them together. In `0-hub.toml`, under Vyāna:
  `faces = ["perfusion"]`. Create `site/wheel/apart.toml` from the spec's
  [The sources](../specs/2026-12-02-station-faces-design.md#the-sources),
  copying the block there exactly:

  ```toml
  heading = "Station not yet known"

  [[face]]
  face = "unison"
  at = 9
  line = "The five sheaths ringing as one bell."
  text = "Unison was cast at № 9 and proved to work something other than its station. It is of the Wheel, and where it stands in the Wheel is still open."
  note = "Cast on 29 November 2026 at № 9, for Vyāna. What it works is not Vyāna: its statement rings all five *kośas*, where Vyāna moves within one. Its station in the Wheel is not yet known."
  ```

  In `wheel/manifest`, move Unison's line, whole, from its place after
  Thermal's to the end of the file, keeping the final line feed.
- **Step 2: Check.** `target/bin/site check`, then `bin/check`.
  Expected: pass. A refusal that names the manifest prints the order it
  wants; set the lines so.
- **Step 3: Read what changed.**
  `target/bin/site render --preview --out target/after`, and read, in
  `target/after`:
  - `/index.html`: the section under the map, with Unison's sentence and
    its face; the key holds no line "A station holding a chord"; the hand
    stands on № 10.
  - `/wheel/hub/index.html`: Vyāna's turn shows Perfusion alone, as
    `№ 9 Perfusion`.
  - `/entries/9-unison/index.html`: the head links up to the section,
    bears no number, and holds the line and the note, with *kośas* and
    Vyāna linked in the note; no chord; the foot row leads to the Wheel
    alone.
  - `/entries/9-perfusion/index.html`: no chord; its foot row reads
    Thermal before it and Diaphane after.
  - `/entries/8-thermal/` leads on to Perfusion, and `/entries/10-diaphane/`
    back to it.
  - `/install/`: Unison last, headed by its name alone.
  - `feed.xml`: Perfusion's item opens with no "Chord at" line; Unison's
    title is `Unison`, and it has no category `The Hub`; every item's
    `<id>`, `<published>`, and `<updated>` are the base's.
  - `grep -c 'chord-mark' target/base/index.html` and the same of
    `target/after/index.html` show that the dial lost its one chord mark
    and its line in the key.

  Any other difference in `diff -r target/base target/after`, outside
  these pages, their twins, the search index, `llms.txt`, and the
  sitemap's order, is read and explained in the commit's body, or is a
  fault to mend.
- **Step 4: Commit.**
  `git commit -am "Set Unison apart from the stations, and leave № 9 to Perfusion"`,
  with the body naming the operator's decisions of 2 December 2026
  (16:15Z and 16:29Z) and what the reading of Step 3 found.

#### Task 4.2: the Escape Wheel's own document

**Covers:** 4

Verify: `wheel/docs/README.md` says the three things of Step 1, and
`bin/check` passes.

**Files:**
- Modify: `wheel/docs/README.md`

- **Step 1: Say the order whole.** Where the document gives the
  manifest's order (the station's number, and at one station the order
  its faces were cast), add: that the prayers of the faces with no
  station come after all of those, in the order `site/wheel/apart.toml`
  lists them, so that such a prayer is the last of a circuit; that
  `site check` holds the manifest to this; and that every prayer turns,
  an earlier sibling's as well as a later one's, so a station that holds
  more faces sounds more often in a circuit, which the operator holds
  true to the work (2 December 2026). Write it in the document's own
  words and tense, and name no state.
- **Step 2: Commit.**
  `git commit -am "Say where the prayer of a face with no station turns"`

---

### Part 5: escapewheel.org, the corrections

**Built by:** a hand. **Depends on:** Part 4.

The operator's rule of 2 December 2026 (16:34Z): the site keeps nothing
that is no longer true. Every text the spec's
[The corrections](../specs/2026-12-02-station-faces-design.md#the-corrections)
names is replaced by the wording given there, which the operator approved
at 16:48Z and 17:23Z. This part writes no sentence of its own.

**Requirements**

1. Unison's `function.md`, `synthesis.md`, `reflections.md`, the
   paragraph of its `formulation.md` under the statement, and the
   statement's line of its `crafting.md` are the spec's, byte for byte.
   Its `field-notes.md` and the statement itself are untouched.
2. Unison's tags are the spec's ten, in the spec's order, and
   `site/tags.toml` shows `vedanta` as "Vedānta".
3. The second paragraph of Perfusion's `field-notes.md`, the phrase in
   Diaphane's `function.md`, and the phrase in Diaphane's
   `field-notes.md` are the spec's.
4. The glossary's Chord ends with the spec's sentence. The term for the
   five sheaths holds the spec's clause, with a second reading recorded
   and a new seal.
5. No other sentence of any entry, and no other definition, changes.
6. Every fact of form Unison's entry states is still true of its kept
   code.
7. The patch lists every term link the corrections make or unmake.
8. No entry has `corrected` yet: the deploy sets it.

#### Task 5.1: Unison's sections and tags

**Covers:** 1, 2, 5, 6

Verify: for each of the five files, the text between its markers in the
spec, with the block quote's `> ` taken off each line, is the file,
compared by `diff`; `git diff --stat` names those five files,
`entries/9-unison/entry.toml`, and `site/tags.toml` alone; and
`bin/check` passes.

**Files:**
- Modify: `entries/9-unison/function.md`, `synthesis.md`, `formulation.md`, `crafting.md`, `reflections.md`, `entry.toml`
- Modify: `site/tags.toml`

- **Step 1: Replace the texts.** For `function.md`, `synthesis.md`, and
  `reflections.md` the file is the spec's block for it, whole: each
  paragraph on one line, a blank line between paragraphs, one line feed
  at the end. In `formulation.md` the first block, the statement
  `> THIS MY WISH FIVE SHEATHS ONE BELL`, stays exactly, and the
  paragraph under it is replaced by the spec's. In `crafting.md` one line
  changes: `  - Statement of intent: THIS MY WISH FIVE SHEATHS ONE BELL, Vyāna.`
  becomes `  - Statement of intent: THIS MY WISH FIVE SHEATHS ONE BELL.`,
  with its indentation kept. Unison's entry writes its Sanskrit terms
  without emphasis, and the spec's texts keep that.
- **Step 2: Prove each is the spec's.** For each file, cut its block
  from the spec and compare:

  ```sh
  spec=docs/superpowers/specs/2026-12-02-station-faces-design.md
  awk '/^\*\*`function.md`,\*\*/{on=1;next} on&&/^\*\*`/{exit} on&&/^>/{sub(/^> ?/,"");print}' "$spec" \
    | diff - entries/9-unison/function.md
  ```

  and the same with `synthesis.md` and `reflections.md` in the pattern
  and the path. Expected: no difference. For `formulation.md` compare the
  spec's paragraph with the file's third line onward; for `crafting.md`
  read the one line.
- **Step 3: Set the tags,** in `entry.toml`, as the spec's line:

  ```toml
  tags = ["direction:charging", "condition:bracing", "condition:fragmentation", "state:coherence", "state:diffused-awareness", "lineage:vedanta", "lineage:spare", "lineage:chaos-magic", "element:void", "body:nervous-system"]
  ```

  and in `site/tags.toml`, under `[shown]`: `vedanta = "Vedānta"`.
  `site check` refuses a shown word no tag holds, and a tag whose word
  needs one is not refused for lacking it, so read `/tags/lineage/vedanta/`
  in a rendering and see the page's heading read `Vedānta`.
- **Step 4: Check the facts of form.** The corrected texts state no new
  fact of form: Reflections keeps its hands, numerals, bead, and rings,
  and Morphology changes one line that states none. Read
  `docs/new-entry.md`'s section 6 and confirm against
  `faces/unison/face/watchface.xml` the facts Reflections still states:
  the time as numerals at the center, a seconds bead on the outermost
  ring, and five rings that expand outward.
- **Step 5: Check.** `target/bin/site check`, then `bin/check`.
  `site check` may refuse a glossary term whose only use the corrections
  removed, or report nothing: read what it says, and where a term's last
  use on the site is gone, name the term in the commit's body and on the
  part's bead for the liaison, and change no definition for it here.
- **Step 6: Commit.**
  `git commit -am "Correct Unison's entry: it is not Vyāna, and its station is not yet known"`,
  with the body naming the operator's rule of 16:34Z and approval of
  16:48Z and 17:23Z on 2 December 2026.

#### Task 5.2: the lines in Perfusion's and Diaphane's entries

**Covers:** 3, 5

Verify: `git diff --stat HEAD~1` names the three files alone, with one
paragraph changed in the first and one phrase in each of the others, and
`bin/check` passes.

**Files:**
- Modify: `entries/9-perfusion/field-notes.md`, `entries/10-diaphane/function.md`, `entries/10-diaphane/field-notes.md`

- **Step 1: Replace.** In Perfusion's `field-notes.md` the second
  paragraph, which opens "Standing beside Unison at the same station",
  becomes the spec's, whole:

  > Coming after Unison, Perfusion first registered as a descent, and then as a return: the turn resembled going back to the opening chapters of a textbook after realizing that a whole foundational dimension had been passed over on the first read.

  In Diaphane's `function.md`, "following Unison (Vyāna) across the
  Braid" becomes "following Vyāna across the Braid". In Diaphane's
  `field-notes.md`, "allowing Unison to remain as an alternate form"
  becomes "allowing Unison to stand as a working of its own". Nothing
  else in either file changes: every other sentence of the notes says
  what was seen, felt, or done, and stands.
- **Step 2: Check.** `git diff` shows exactly those changes; `bin/check`.
- **Step 3: Commit.**
  `git commit -am "Take out of two entries the claims that Unison is Vyāna and that № 9 holds a chord"`

#### Task 5.3: the glossary's two changes

**Covers:** 4, 5

Verify: `target/bin/site check` passes; `site/glossary-readings.md`
holds a reading under the sheaths' term with its new seal; `git diff`
of `site/glossary.toml` shows two definitions and one seal changed.

**Files:**
- Modify: `site/glossary.toml`, `site/glossary-readings.md`

- **Step 1: Chord.** It is a term of the site's own (`own = true`) and
  takes no seal. Its definition gains, at its end, after "and none ranks
  above another.", the spec's sentence:

  > All of them hold that one archetype, so that to wear any one is to wear the station.

- **Step 2: The five sheaths.** Find the term whose definition holds
  "joins them to the five vāyus" (`grep -n 'joins them to the five' site/glossary.toml`).
  In it, "Here Unison's five concentric rings are its five sheaths, and
  its statement FIVE SHEATHS ONE BELL joins them to the five vāyus;"
  becomes "Here Unison's five concentric rings are its five sheaths,
  which its statement FIVE SHEATHS ONE BELL has ring as one;". No other
  word of it changes.
- **Step 3: The second reading.** The term is sealed, and
  `target/bin/site check` now refuses it as changed after its reading.
  Run `skills/glossary-pass/SKILL.md` for this one term, as the skill
  gives for a term changed: a second reader, which did not write the
  change, reads the definition as it now stands against its cited
  sources; its verdict on each sentence, with the words it quotes,
  replaces the term's reading in `site/glossary-readings.md` under the
  new seal; and the term's `sealed` takes `target/bin/site seal <name>`.
  The changed clause speaks of Unison's face and statement and cites no
  source of a lineage; the reading says so of that sentence. If the
  second reader finds any other sentence at fault, stop and mail the
  liaison: that is outside this change.
- **Step 4: Check.** `target/bin/site check`, then `bin/check`.
- **Step 5: Commit.**
  `git commit -am "Give Chord its test, and say truly what Unison's statement does with the five sheaths"`

#### Task 5.4: the links made and unmade

**Covers:** 7, 8

Verify: the file of Step 1 exists in the scratch directory, its lines
are accounted for in the part's note, and
`grep -rn '^corrected' entries/` finds nothing.

**Files:** none in the repository.

- **Step 1: List them.** From the branch's head:

  ```sh
  sh tools/glossary-links.sh diff --against rad/main > "$scratch/links.txt"; echo "exit $?"
  ```

  where `$scratch` is the change's scratch directory, by
  `gc weforge-method close --help`. Expected: exit 1, links differ. Read
  every line. A `-` for a link from Unison's entry to Vyāna's term, to a
  word the corrected text no longer uses, or to Chord from Perfusion's
  notes is the corrections' doing; a `+` for *kośas* or Vyāna in Unison's
  note, or for a station's name Unison's entry may now link, is too. A
  line none of the corrections explains is a fault to find before going
  on.
- **Step 2: Note them** on the part's bead, in a few lines by kind, and
  keep the file for Task 6.3, whose patch description carries the list.
- **Step 3: See that no entry is dated corrected.** The grep in Verify.
  The deploy sets the day.

---

### Part 6: escapewheel.org, the documents and records

**Built by:** a hand. **Depends on:** Part 5.

The documents say what the sources and the program now do, the two
decisions of architecture are recorded, and the later decisions stand
beside the rules they replace. Then the patch is opened and held.

**Requirements**

1. `docs/site.md` gives the faces with no station and their file, the
   Wheel's order with them last, the path, the feed's rule with
   `corrected`, and the sitemap's date; and no longer gives № 9 as its
   example of a chord.
2. `docs/new-entry.md` gives, among what holds for every entry, the rule
   that the site keeps nothing no longer true, with the operator's reason,
   its limit, and its date; and how a published entry is corrected. Its
   example of a later casting no longer names Unison and Perfusion.
3. `docs/face-code.md` and `README.md` say nothing untrue of № 9.
4. Two records are in `docs/adr/`, indexed in the README.
5. ADRs 0005 and 0008, the spec of Chords on the Wheel, and the site's
   design of 25 November keep their text, with the later decision beside each rule
   this change replaces.
6. A patch holds the whole change, open and unmerged, with `bin/check`
   passing on its head.

#### Task 6.1: the reference and the routine

**Covers:** 1, 2, 3

Verify: `grep -n 'Unison · Perfusion\|"unison", "perfusion"' docs/site.md docs/new-entry.md README.md`
finds nothing; each point of Step 1 and Step 2 is in its document; and
`bin/check` passes.

**Files:**
- Modify: `docs/site.md`, `docs/new-entry.md`, `docs/face-code.md`, `README.md`

- **Step 1: `docs/site.md`.**
  - Under "The Wheel's domains", after "A station's faces", a new
    section, "A face with no station": the file `site/wheel/apart.toml`
    and its fields, as the spec's
    [The sources](../specs/2026-12-02-station-faces-design.md#the-sources)
    gives them; what the site states of such a face and what it does not;
    that the state has no name on the site; where it stands on each page,
    in a paragraph; and that finding it a station later is a change of
    its own, under which its address stays.
  - In "A station's faces": the rule that the lists and the entries
    agree becomes that every entry's face is named exactly once, by a
    station or by that file; the example `№ 9 Unison · Perfusion` becomes
    one that names no real face, as `№ 3 First · Second`; and a sentence
    gives the test: a face belongs at a station when to wear it is to
    wear the station.
  - In "The two orders": the Wheel's order ends with the faces with no
    station; the path of previous and next runs through the stationed
    faces alone; publication's order is the day, then the number, then
    the Wheel's order; the frontier is found among the stationed faces.
  - The paragraph on a feed item's instant becomes the feed's rule of the
    spec's [The feed](../specs/2026-12-02-station-faces-design.md#the-feed):
    an item follows its own entry, `corrected` moves its `<updated>`, two
    items may bear one instant, and the sitemap dates a corrected entry
    by its correction.
  - Under "An entry", `corrected` joins the fields of `entry.toml`, with
    what it is and that no page shows it.
- **Step 2: `docs/new-entry.md`.**
  - Among "What holds for every entry", a new item, in the list's form:
    **Nothing no longer true stays.** The site keeps no note or line that
    is no longer true, even one that was true when it was written; the
    operator's decision of 2 December 2026, and their reason: it
    confuses, and it serves no purpose to propagate something that was
    never correct. Its limit, of the same day: a correction removes or
    rewords a claim about the Wheel's structure (a station, a place, a
    relation between faces) and never alters what was seen, felt, or done
    in a wear; and a correction is made only at the operator's word.
  - A short section, "Correcting a published entry": the operator's word
    names the text; the change edits `entries/<n>-<face>/` and nothing in
    `sigil-workings`, whose drafts are not the published text; it sets
    `corrected` to the day the correction goes live; it runs the link
    helper's diff and lists the links made and unmade; a change to a
    sealed glossary term takes its second reading; and where a face
    leaves a station, each entry whose feed item named it in its chord's
    line takes `corrected` too, since its item changes with it.
  - In step 5's list, the example "Perfusion, cast at Vyāna after Unison,
    makes it `faces = ["unison", "perfusion"]`" becomes one with made-up
    names, as "a second face, cast there later, makes it
    `faces = ["first", "second"]`".
  - Where the routine places a prayer's line in the manifest: a face with
    no station, should the operator ever say a new face is one, takes its
    line at the end, and its record in `apart.toml`, at the operator's
    word alone; the routine never puts a face there by its own judgment.
- **Step 3: `docs/face-code.md` and `README.md`.** In `face-code.md`'s
  table of kept faces, Unison's row keeps its `9` under a column that is
  the number in the face's address; read the column's heading and the
  sentence over the table, and where they call it the station's number,
  say "the number in its entry's address, which for a face at a station
  is the station's". In `README.md`, read every sentence that names a
  chord or № 9 and make it true; change nothing else.
- **Step 4: Check.** The grep in Verify, then `bin/check`.
- **Step 5: Commit.**
  `git commit -am "Document a face with no station, the corrected date, and the rule on what is no longer true"`

#### Task 6.2: the records

**Covers:** 4, 5

Verify: `ls docs/adr/` shows the two new records under the next two
numbers free on `rad/main`; the README's index holds a row for each;
`git diff` of ADRs 0005 and 0008 and of the two older specs shows
additions alone;
and `bin/check` passes.

**Files:**
- Create: `docs/adr/NNNN-a-face-of-the-wheel-is-a-sibling-at-its-station-or-has-no-station-yet.md`
- Create: `docs/adr/NNNN-the-site-keeps-nothing-that-is-no-longer-true.md`
- Modify: `docs/adr/0005-entries-are-numbered-in-the-wheel-s-order-from-zero.md`, `docs/adr/0008-a-station-of-the-wheel-holds-its-faces-as-a-chord.md`, `README.md`
- Modify: `docs/superpowers/specs/2026-12-01-wheel-chords-design.md`, `docs/superpowers/specs/2026-11-25-sigil-library-design.md`

- **Step 1: Write the two records,** in the form of ADR 0008 (Date,
  Status, Context, Decision, Consequences), each from the spec and
  linking to it, each decision with the operator's reason and its time on
  2 December 2026.
  - *A face of the Wheel is a sibling at its station, or has no station
    yet.* Context: № 9, and that the chord's first instance was not one.
    Decision: the two states, with nothing between; the test (to wear the
    face is to wear the station); that no face is superseded and an
    earlier sibling loses nothing; that a face with no station is of the
    Wheel, is placed in no domain, is given no home and no name, and is
    shown apart; that its address and the number in it say where it was
    cast. Consequences: № 9 holds Perfusion alone and no station holds a
    chord yet; `apart.toml`; the orders; that finding a home later is a
    change of its own under which the address stays; amends ADR 0005 and
    ADR 0008, each named.
  - *The site keeps nothing that is no longer true.* Context: the texts
    that called Unison Vyāna and the two faces a chord. Decision: the
    rule, with the operator's reason; its limit, that a correction touches
    a claim about the Wheel's structure and never what a wear observed,
    and is made only at the operator's word; and the feed's rule that
    follows, an item follows its own entry and a correction moves its
    `<updated>`. Consequences: `corrected`; that the repository's records
    of decisions are not the site and keep an earlier decision beside the
    later; that Chords on the Wheel's rule that an item once syndicated
    does not change is replaced.
- **Step 2: The later decisions, beside the earlier.** Each is an
  addition in parentheses or a dated note, in the form the site's design
  already uses for Chords on the Wheel, and removes no word:
  - ADR 0005: under Status, "Amended by" the first new record; and a
    dated note that the entry of a face with no station keeps the number
    of the station it was cast at, in its address alone, and that no page
    shows it as the face's place.
  - ADR 0008: under Status, "Amended by" the first new record; and a
    dated note after its Decision that its first instance, № 9, proved
    not to be a chord (2 December 2026), that the decision stands for
    siblings, and that the test is in the later record.
  - Chords on the Wheel's spec, beside each of: "No 9 is the first
    chord"; the rule that every entry's face is listed by exactly one
    station; "An item, once syndicated, does not change"; and the rule
    that the feed is ordered by the day and then the Wheel's order.
  - The site's design of 25 November, beside its parenthesis on the
    feed's order and the item's instant.
- **Step 3: The index.** A row for each new record in `README.md`'s
  table, newest first, as its neighbors.
- **Step 4: Check.** `bin/check`.
- **Step 5: Commit.**
  `git commit -am "Record the two states of a face and the rule on what is no longer true"`

#### Task 6.3: open the patch, and hold it

**Covers:** 6

Verify: `rad patch show <patch> -v` shows the patch open on the branch's
head, and `bin/check` passed on that head.

**Files:** none.

- **Step 1: Rebase and check.** `git fetch rad && git rebase rad/main`,
  renumber the two records if another change took their numbers
  (Decision 11), and run `bin/check`. Expected:
  `bin/check: everything passes`.
- **Step 2: Push the branch and open the patch,** by the radicle skill,
  with every variable braced: the base is `rad/main`'s commit and the
  head the branch's.

  ```sh
  BASE=$(git rev-parse rad/main)
  HEAD_ID=$(git rev-parse station-faces)
  git push -o no-sync --force-with-lease rad "${HEAD_ID}:refs/heads/station-faces"
  git push -o no-sync -o "patch.base=${BASE}" \
    -o "patch.message=Hold a station's faces as siblings, and set Unison apart with no station yet" \
    -o "patch.message=${PARAGRAPH}" \
    rad "${HEAD_ID}:refs/patches"
  ```

  `PARAGRAPH` is one line of printable ASCII with no double quote and no
  backslash: what the change does, that it is held unmerged until its
  deploy, and that its description's next paragraphs list the links made
  and unmade. Add those as further `patch.message` options, one line
  each, from Task 5.4's file, written in ASCII (name a term by its anchor
  where its name has a diacritic).
- **Step 3: Read back.** `rad patch show <patch> -v`. Note the patch's
  id and head on the part's bead. Do not merge it.

---

## The deploy

The deploy is the hand's, after Part 6, and it is these steps in this
order. Until step 4 nothing here touches `main`.

1. **Ready.** The patch of Task 6.3 is open on the branch's head, with
   `bin/check` passing there. The review of the patch happens now.
2. **The last look.** On the branch's head,
   `target/bin/site render --preview --out target/last`, and read again
   every point of Task 4.1's Step 3, and in addition: Unison's page reads
   as the spec's corrected texts, with its ten tags; Perfusion's Field
   notes and Diaphane's Function and Field notes hold the corrected
   lines; `/glossary/#chord` ends with the new sentence; and
   `grep -rl 'chord at Vyāna\|Unison is Vyāna\|following Unison (Vyāna)' target/last`
   finds nothing.
3. **The day.** At the liaison's word that the day has come, set
   `corrected` to that day, in UTC, in three files, after `published`:
   `entries/9-unison/entry.toml`, `entries/9-perfusion/entry.toml`, and
   `entries/10-diaphane/entry.toml`. Run `bin/check`, commit
   (`git commit -am "Date the three corrected entries"`), and read in a
   fresh rendering's `feed.xml` that those three items, and no other,
   bear the day in `<updated>`, each with its own `<published>` as it
   was; compare every item's `<id>` and `<published>` with the live
   feed's (`curl -s https://escapewheel.org/feed.xml`). A difference
   there stops the deploy: tell the liaison what differs and wait.
4. **`main` advances once.** First `git fetch rad`: if `rad/main` has
   moved, rebase the branch onto it, run `bin/check`, and take step 2
   again. Publish the head to the patch (`weforge-forge propose --id`, by
   the radicle skill). Then merge by fast-forwarding `main` to the
   patch's head, with the commit set and proven set first:

   ```sh
   HEAD_ID=$(git rev-parse station-faces)
   test -n "${HEAD_ID}" && git merge-base --is-ancestor rad/main "${HEAD_ID}"
   git push -o no-sync rad "${HEAD_ID}:refs/heads/main"
   rad sync --announce --replicas 1
   ```

   Never write that refspec with a variable that may be empty: a push of
   `:refs/heads/main` deletes `main`. Confirm with
   `rad patch show <patch> -v` that the patch is merged.
5. **One publish.** From a clean checkout of the seed's canonical
   `main`, as `docs/site.md` gives it:
   `sh tools/build-tool.sh site && target/bin/site publish`.
6. **Live.** Confirm on `https://escapewheel.org/` what step 2 read, and
   mail the liaison and the Mayor (`--notify`) what is live, with the
   merged commit.

If a step fails, none of the later steps is taken, and the live site
keeps its chord display, as the operator decided.

## Notes for the Mayor

- **The build waits for bridges-structure's build to be closed,** and
  Task 1.1 holds that stop itself, by five signs on `main`.
- **One hand builds all six parts,** in the worktree and on the branch
  that hold this plan, in order; no part is slung to a convoy. `derive`'s
  dry run on each part is recorded on the plan's bead.
- **Between Part 6 and the deploy, `main` may move:** the daily entry,
  or a later change. The deploy's step 4 rebases. A new entry published
  in between needs no step of this change's, since a new face joins its
  station as before.
- **The glossary's second reading** (Task 5.3) needs a reader that did
  not write the change, by the glossary-pass skill.
- **From the operator, through the liaison, the build needs one thing:**
  the word that the day has come (the deploy's step 3). Every text is
  already approved.
- **The three new tags need no carrying elsewhere:** the liaison's
  answer of 2 December 2026 is that the routine rule already allows a
  new tag and the operator decided these.
