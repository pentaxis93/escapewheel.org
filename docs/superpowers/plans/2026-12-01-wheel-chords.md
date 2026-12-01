# wheel-chords: implementation plan

Slug: `wheel-chords`.
Home: escapewheel.org (`rad:z3qzBQqJpzAQnQ1NRfUXxUT7eXNb6`), a Radicle
repository and a rig of the city, default branch `main`. Every part is in
this repository; prayer-wheel and `sigil-workings` have none.

**Spec:** `docs/superpowers/specs/2026-12-01-wheel-chords-design.md`, cited
as "the spec".

> **For agentic workers:** REQUIRED SUB-SKILL: Use
> superpowers:subagent-driven-development (recommended) or
> superpowers:executing-plans to implement this plan task-by-task. Steps use
> checkbox (`- [ ]`) syntax for tracking.
>
> **This change is built by a hand, on the branch `wheel-chords`, and held
> there.** No part reaches `main` before the day: any session's
> `site publish` puts whatever `main` holds live. So no part is built by a
> convoy, which merges each part to `main`. The seven parts are one chain,
> in order, on one branch, and they merge together, once, by
> [The deploy](#the-deploy).
>
> The code is the authority on what is built. Each task names its intent,
> its files, the code that fixes its interfaces, and its checks; the files
> themselves hold the rest.

**Goal:** a station of the Wheel holds one or more faces in the order they
were cast, and where it holds more than one they are shown as a chord:
together and equal wherever the station stands, each face on its own page,
in the Wheel's model, the Escape Wheel, and the site, ready to go live with
Perfusion's entry on 2 December 2026.

**Architecture:** in `site/wheel/` a station lists its faces, in place of
one face, and `site check` holds that list and the entries one to one. The
check hands the renderer its entries in the Wheel's order (the station's
number, then casting order), so every list that follows the entries
follows that order; the feed and the door alone follow publication. The
renderer draws a station's faces as one unit in the ledger and sets the
chord on each face's page, and the dial gains one mark. The words follow:
three terms in the glossary and two lines of the program's own.

**Tech Stack:**

- **Rust:** edition 2024, the toolchain `rust-toolchain.toml` pins, the
  crate `site` in `tools/site`. No new crate.
- **CSS:** one new component in `design/components/`, on the tokens'
  custom properties alone.
- **Node 24 and the pinned Playwright,** for `tools/frames/test-site.mjs`.
- **POSIX `sh`,** for the fixture's script and `tools/take-entry.sh`'s
  test.

---

## Global Constraints

- **Nothing of this change reaches `main` before the day.** Push only the
  branch, by its full refspec:
  `git push -o no-sync rad wheel-chords:refs/heads/wheel-chords`. Never
  push `main`, never merge the patch, and never run `site publish`, until
  [The deploy](#the-deploy).
- **Every commit passes `bin/check`.** A task's own commands are its
  quick loop; run `bin/check` whole before each commit. On Babbie `cargo`
  builds on the compute host; build the tool with
  `sh tools/build-tool.sh site` and run it from `target/bin/site`. One
  test runs as `cargo test -p site --test check <name>`,
  `--test render <name>`, or `cargo test -p site --lib dial::tests`.
- **No bare `git stash`.** The stash is shared with other worktrees. Set
  work aside as a commit.
- **A station with one face renders as it does today.** Its markup is
  byte for byte the present markup, apart from the class names Part 1
  renames and the lines Part 5 rewords.
- **No published address, Atom id, or syndicated feed item changes by
  this change's doing.** `/entries/9-unison/` keeps its address, and its
  item in `feed.xml` is what it is on `main` at the same glossary (Task
  2.2 and Task 3.5 prove it). A term the glossary newly links inside an
  old item's text is the glossary's doing, as at every change of the
  glossary, and the deploy's step 3 tells the two apart.
- **The operator's own copy is not reworded:** `site/copy/`, a domain's
  telling, the lines of `site/wheel/`, and every glossary definition but
  Chord, Station, and Working. Part 5 lists what it proposes and changes
  none of it. No published entry's prose changes.
- **No relation between faces** is written or drawn anywhere: no field,
  no connector, no arrow, no label that reads as one. A list's separator,
  ` · `, is the only thing between two faces' names.
- **The site states no count** of a chord's faces.
- **The repository's history is public.** Nothing of `sigil-workings`
  beyond a file's name or path, nothing of the operator's own record, no
  work-store identifier in a file or a commit message. Public text names
  the change by its slug.
- **The site's English** is American, with the serial comma.
- **A commit's subject** is one imperative sentence with no prefix, and
  its body gives the reason where the subject cannot.

## Decisions this plan makes

1. **Seven parts, one chain, one patch.** The parts are the spec's seven.
   They are built in order on one branch and merge once, with Perfusion's
   entry. A part is done when its last task's commit passes `bin/check`
   and is pushed to the branch.
2. **The base moves under the build.** Three changes land on `main` while
   this one is built: Diaphane's entry, the door's rule (the change
   link-once), and the glossary's once-over (the change glossary-pass).
   The build does not wait for them. Task 0.1 rebases onto `main` as it
   is; Task 2.3 needs the door's rule and Part 5 needs the once-over, and
   each rebases again before it starts. Where its prerequisite has not
   landed, that task alone waits and the chain goes on with the next that
   does not need it. A change that lands on `main` after Part 1 is written
   in the old words: after every rebase run `target/bin/site check` and
   `cargo test -p site`, and where `main` brought a `[[set.working]]`, a
   `face = "…"`, or a fixture by `two_parts`, carry it into the new form
   in a commit of its own, as "Carry Diaphane's face into its station's
   list".
3. **A domain's element and hour are its `aspect`** in the sources and
   the stylesheet, where they are its `station` today. The spec leaves the
   name to the plan.
4. **The class names follow the words.** `working` and `workings` become
   `station` and `stations` in the markup and the stylesheet, after Task
   1.1 frees `station`. No reader sees a class name.
5. **Part 1 keeps `entry_of`,** which then means a station's first face,
   so that Part 1 changes the model and the check and nothing drawn. Parts
   2 and 3 replace each call with `entries_of`, and Task 3.6 deletes
   `entry_of`.
6. **A fixture lists the faces it publishes, and `common::entry` does
   it.** The check now refuses a listed face with no entry, and most of
   the 110 tests run on the real Hub, which `site_in` copies and which
   lists every published face. So `site_in` strips every `faces` line
   from the wheel it copies, and `entry` and `unkept_entry` list the face
   they publish at the station of their number. A test that writes its
   own wheel writes it before its entries, or lists its faces in it.
7. **One made-up Wheel with chords serves every test of a chord.** Its
   files are `tools/test/chord/`, read by the Rust tests and by the script
   that makes the browser tests' site, so the two cannot drift apart. It
   holds a chord of two at the apex, a chord of three in a pass, and a
   frontier behind which a chord stands.
8. **The chord on a face's page is a `nav`.** The search text already
   leaves out every `<nav>`, so the chord is left out with no new rule.
9. **The dial's mark for a chord stands outside the track's circle,** on
   the side away from the tick. The tick runs inward from the circle and
   the hand's tip stands just inside the tick, so only the outer side is
   clear of the hand.
10. **The least size of a chord's face is a token,** `geometry.face-least`
    (64 px), which the component reads as `--geometry-face-least`.
11. **Three lines of copy are this plan's drafts,** for the liaison's
    reading with the plan, and the operator's to change afterward: the
    feed's line, `Chord at Vyāna: Unison · Perfusion`; the key's line on
    where the Wheel stands, `Where the Wheel stands: Suññatā, in The Hub ·
    Pass 2 · № 10 Diaphane`; and the Installation page's heading for a
    face of a chord, `№ 9 Vyāna · Perfusion`.
12. **The patch is opened when Part 7 is done, and not merged.** An open
    patch touches nothing of `main`, and lets the review happen before
    the day.

## File structure

| File | What changes |
|---|---|
| `site/wheel/0-hub.toml` | `[[set.working]]` becomes `[[set.station]]`, and `face = "x"` becomes `faces = ["x"]` |
| `tools/site/src/source.rs` | `Working` becomes `Station` with `faces`; `PartFacts::aspect`; `wheel_order` |
| `tools/site/src/check.rs` | the rules on faces; the entries sorted into the Wheel's order; the messages' words |
| `tools/site/src/render.rs` | `entries_of`, `faces_linked`, `chord_nav`; the ledger's unit; the feed; the frontier; the Installation page; the twins |
| `tools/site/src/dial.rs` | `Tick`, and the chord's mark |
| `tools/site/tests/common/mod.rs` | `site_in` and `entry` by Decision 6; `keep`, `published`, `manifest`, `chords` |
| `tools/site/tests/check.rs`, `tools/site/tests/render.rs` | the fixtures by Decision 6; the new tests |
| `tools/test/chord/0-hub.toml`, `tools/test/chord/entries.tsv` | create: the made-up Wheel with chords |
| `tools/test/chord-site.sh` | create: makes that Wheel's source tree for the browser tests |
| `tools/test/test-take-entry.sh` | a later casting's folder |
| `tools/frames/test-site.mjs` | the chord's browser tests, on `target/check-chord` |
| `bin/check` | makes and renders the chord's site before the browser tests |
| `design/components/72-chord.css` | create: the chord's row in a turn, and the chord on a face's page |
| `design/components/70-wheel.css` | the renamed classes; the dial's mark |
| `design/tokens.json` | `geometry.face-least` |
| `design/specimen/specimen.html` | the chord, with the specimen's two faces |
| `site/glossary.toml` | Chord, Station, Working |
| `docs/site.md`, `docs/new-entry.md`, `docs/face-code.md`, `README.md`, `wheel/docs/README.md` | the model, the routine, the words |
| `docs/superpowers/specs/2026-11-25-sigil-library-design.md` | the later decisions beside the rules they supersede |

## Parts, in order

### Before Part 1: the base

#### Task 0.1: rebase onto `main`

**Files:** none.

- [ ] **Step 1: See what `main` holds.**

  ```sh
  git fetch rad
  git log --oneline -5 rad/main
  git ls-tree --name-only rad/main entries/ | tail -3
  git grep -c 'fn newest' rad/main -- tools/site/src/render.rs
  git grep -c 'own = true' rad/main -- site/glossary.toml
  ```

  Diaphane's entry is on `main` when `entries/10-*` is listed. The door's
  rule is there when `fn newest` is found. The once-over is there when
  `own = true` is counted in the glossary.
- [ ] **Step 2: Rebase and check.**

  ```sh
  git rebase rad/main
  bin/check
  ```

  Expected: `bin/check: everything passes`. The branch holds only the
  spec and this plan, so the rebase has nothing to resolve. Then keep
  the base's rendering, which Task 1.3 compares with:
  `target/bin/site render --preview --out target/base`.
- [ ] **Step 3: Push the branch,** with a lease, since the rebase rewrote
  it: `git push -o no-sync --force-with-lease rad wheel-chords:refs/heads/wheel-chords`.
- [ ] **Step 4: Note on the build's bead** which of the three `main`
  holds, by the outputs of Step 1.

### Part 1: escapewheel.org, the model

The Wheel's model in the sources and the program: a station, with its
list of faces, and the check that holds the list and the entries one to
one. Nothing drawn changes. The part is complete when `bin/check` passes
and the rendered site's text is what it was.

**Requirements**

1. A domain's element and hour are its `aspect` in `tools/site` and the
   stylesheet; `station` there names a station of the Wheel and nothing
   else.
2. A station is `[[set.station]]` in `site/wheel/`, read as `Station`,
   with `name`, `seq`, and where it has them `line`, `anchor`, and
   `faces`; `face` is no field, and `site check` refuses it as an unknown
   field.
3. Each name in `faces` is a face's plain name; no face is listed twice
   in the Wheel, by one station or by two.
4. Every listed face is the face of an entry, and every entry's face is
   listed by exactly one station, whose `seq` is the entry's `number`.
5. Two entries of one number pass where one station lists both; the rule
   that no two entries share a number is gone.
6. `site check`'s messages say "station" where they said "working".
7. `tools/take-entry.sh` takes a later casting's folder, proven by its
   test.
8. Each rule has a made-up source that breaks it; `bin/check` passes; the
   rendered site's twins, feed, sitemap, `llms.txt`, and search index are
   byte for byte what they were.

#### Task 1.1: a domain's aspect

**Covers:** 1

**Files:**
- Modify: `tools/site/src/source.rs:570-580` (`PartFacts::station`)
- Modify: `tools/site/src/dial.rs:48-56,244-250,355` (`Domain.station`)
- Modify: `tools/site/src/render.rs:1255-1262,1356,1731,2057-2060,2100,2195`
- Modify: `design/components/70-wheel.css:48-54` and its `dial-station` rule
- Test: `tools/site/tests/render.rs:241`, `tools/frames/test-site.mjs`

- [ ] **Step 1: Find every use.**
  `grep -rn -E 'station|stationed' tools/site/src tools/site/tests tools/frames/test-site.mjs design/components`.
  Every hit today means a domain's element and hour.
- [ ] **Step 2: Rename.** `PartFacts::station` becomes `aspect`, with its
  comment ("Its aspect: its element and its hour, those it has, as
  `Air · Dawn`"); `dial::Domain.station` becomes `aspect`; `twin`'s
  `stationed` becomes `aspected`; the classes `station` and `dial-station`
  become `aspect` and `dial-aspect`, in the markup, the stylesheet, and
  the tests that assert them.
- [ ] **Step 3: Check.** `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -p site`.
  Expected: all pass. The grep of Step 1 now finds nothing.
- [ ] **Step 4: Commit.**
  `git commit -am "Call a domain's element and hour its aspect, so that station can name a station"`

#### Task 1.2: a station, by name

**Covers:** 2, 6

**Files:**
- Modify: `tools/site/src/source.rs:635-730` (`Set`, `Working`, `braids`, `Part`)
- Modify: `tools/site/src/check.rs:488-750` (`places`, `sequence`, `order`)
- Modify: `tools/site/src/render.rs` (`Place`, `working_item`, `workings`, `woven`, `made`, the twins)
- Modify: `site/wheel/0-hub.toml`
- Modify: `design/components/70-wheel.css` (`.working`, `.workings`)
- Test: `tools/site/tests/common/mod.rs`, `tools/site/tests/check.rs`, `tools/site/tests/render.rs`, `tools/frames/test-site.mjs`

- [ ] **Step 1: Rename in the program.**

  ```rust
  /// One station of the Wheel: a place in its sequence.
  #[derive(Debug, Clone, Deserialize)]
  #[serde(deny_unknown_fields)]
  pub struct Station {
      pub name: String,
      pub anchor: Option<String>,
      pub seq: Option<u32>,
      pub line: Option<String>,
      pub face: Option<String>, // Task 1.3 replaces it
  }
  ```

  In `Set`: `#[serde(default, rename = "station")] pub stations: Vec<Station>`.
  `Place.working` becomes `Place.station`; `working_item` and `workings`
  become `station_item` and `stations`. In the markup and the stylesheet
  the classes `working` and `workings` become `station` and `stations`.
- [ ] **Step 2: Rename in the sources and the fixtures.**
  `sed -i 's/^\[\[set\.working\]\]$/[[set.station]]/' site/wheel/*.toml`,
  and the same key in every made-up part of `tools/site/tests/` (it is
  written inside Rust strings, as `[[set.working]]\n`).
- [ ] **Step 3: Reword the check's messages,** each "working" of a place
  to "station", in `check.rs`: the ten at its present lines 569, 575, 587,
  603, 654, 661, 688, 704, 729, and 737, as "no two stations share a
  number" and "an entry takes its station's number". Update the tests
  that assert them, as `no_two_workings_share_a_number`, and rename those
  tests to say station.
- [ ] **Step 4: Check.** `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -p site`,
  then `sh tools/build-tool.sh site && target/bin/site check`.
  Expected: all pass, and `grep -rn -i 'working' tools/site/src/check.rs`
  finds only what speaks of the git working tree.
- [ ] **Step 5: Commit.**
  `git commit -am "Name a place of the Wheel a station in the sources and the program"`

#### Task 1.3: a station lists its faces

**Covers:** 2, 3, 4, 5, 8

**Files:**
- Modify: `tools/site/src/source.rs` (`Station`)
- Modify: `tools/site/src/check.rs:96-115` (the numbers), `places`, `sequence`
- Modify: `tools/site/src/render.rs:649-701` (`entry_of`, `place`)
- Modify: `site/wheel/0-hub.toml`
- Test: `tools/site/tests/common/mod.rs`, `tools/site/tests/check.rs`, `tools/site/tests/render.rs`

- [ ] **Step 1: Write the failing tests,** in `tools/site/tests/check.rs`,
  each with `has` or `problems`, as its neighbors do. First the helpers,
  in `tools/site/tests/common/mod.rs`:

  ```rust
  /// As now, and then: strips every `faces` line from the wheel it
  /// copied, so that a made-up site's stations list only what its test
  /// publishes.
  pub fn site_in(dir: &Path);

  /// As now, and then: lists the face at the station whose `seq` is `n`,
  /// at the end of its list, where the wheel holds such a station and no
  /// station lists the face yet. `unkept_entry` does the same.
  pub fn entry(root: &Path, n: u32, face: &str, name: &str);

  /// Lists a face at the station of this `seq`, at the end of its list:
  /// what `entry` does, for a test that needs it apart.
  pub fn cast(root: &Path, seq: u32, face: &str);

  /// Keeps one more of the repository's faces in a made-up site, as
  /// `site_in` keeps Salt & Void and Panthera.
  pub fn keep(root: &Path, face: &str);
  ```

  `cast` edits the wheel's text: it finds the one `seq = <n>` line among
  `site/wheel/*.toml` and, in that station's table, adds the face to its
  `faces` line or writes one. `two_parts` stays, and lists no face: its
  24 uses then pass wherever the wheel is written before the entries, and
  a test that writes the wheel after its entries is turned about. A
  station's `face = \"x\"` written inside a test's own hub becomes
  `faces = [\"x\"]`, by hand, in the 15 or so hubs of `check.rs` and
  `render.rs` that hold one; an entry's own `face = ` field, in the same
  files, is not a station's and stays. `publish.rs`'s fixture runs the
  check through `site_in` and `entry`, and needs no change of its own.
  The tests:

  - `a_station_lists_its_faces_in_casting_order`: `two_parts`, then
    entries `0-salt-and-void` and `0-panthera`, both `number = 0`, which
    `entry` lists at Clearing in that order, passes.
  - `a_face_is_cast_at_one_station_once` (replaces
    `a_face_has_one_working`): a face listed by two stations, and a face
    twice in one list, each give
    `site/wheel/0-hub.toml: Strength lists panthera, which is listed already; a face is cast at one station, once`.
  - `a_listed_face_has_an_entry`: `two_parts`, the entry
    `0-salt-and-void`, and `cast(root, 0, "panthera")` give
    `site/wheel/0-hub.toml: Clearing lists panthera, which has no entry in entries/; a station lists a face in the change that publishes its entry`.
  - `an_entrys_face_is_listed_by_a_station`: gives
    `entries/1-panthera: no station in site/wheel/ lists its face, panthera`.
  - `an_entrys_number_is_its_stations` (replaces
    `an_entrys_number_is_its_workings`): gives the message of Task 1.2
    with "its station".
  - `a_station_lists_a_face_plainly` (replaces
    `a_working_names_a_face_plainly`).
  - `numbers_are_unique` is deleted, and
    `a_part_is_its_toml...` gains the case that `face = "x"` on a station
    is refused as an unknown field.
- [ ] **Step 2: Run them.** `cargo test -p site --test check`.
  Expected: the new tests fail, since `faces` is an unknown field.
  After Step 3, run the whole of `cargo test -p site`: every test that
  ran on the real Hub with fewer entries than it lists must still pass,
  by Decision 6.
- [ ] **Step 3: Implement.** In `Station`, `face` gives way to:

  ```rust
      /// The faces cast here, by their directories under `faces/`, first
      /// cast first. A station holds a chord where it lists more than one.
      #[serde(default)]
      pub faces: Vec<String>,
  ```

  In `check.rs`: delete the `numbers` set and its message; in `places`,
  walk `station.faces` for the first two rules and, after the parts, hold
  the lists and the entries one to one, both ways; in `sequence`, find an
  entry's station by `s.faces.iter().any(|f| f == face)`. In
  `render.rs`, until Task 3.6:

  ```rust
  /// The entry of the first face a station lists. Parts 2 and 3 replace
  /// each use with `entries_of`.
  fn entry_of<'a>(station: &Station, entries: &'a [Kept]) -> Option<&'a Kept> {
      let face = station.faces.first()?;
      entries.iter().find(|(e, _)| e.facts.face == *face)
  }
  ```

  and `place` finds the station whose `faces` hold the face. In the
  sources, each `face = "x"` becomes `faces = ["x"]`:
  `sed -i -E 's/^face = "(.*)"$/faces = ["\1"]/' site/wheel/*.toml`.
- [ ] **Step 4: Check.** `cargo test -p site`, then
  `sh tools/build-tool.sh site && target/bin/site check`. Expected: pass.
- [ ] **Step 5: Prove the text unchanged,** against the rendering Task
  0.1 kept:

  ```sh
  rm -rf target/after
  sh tools/build-tool.sh site && target/bin/site render --preview --out target/after
  diff -r -x '*.html' -x 'site.css' target/base target/after
  ```

  Expected: no output. (The HTML and the stylesheet differ only in the
  class names of Tasks 1.1 and 1.2; read one page's diff to confirm.)
- [ ] **Step 6: Commit.**
  `git commit -am "Let a station list its faces, and hold the list and the entries one to one"`

#### Task 1.4: a later casting's folder

**Covers:** 7

**Files:**
- Modify: `tools/test/test-take-entry.sh`
- Read: `tools/take-entry.sh`

- [ ] **Step 1: Read `tools/take-entry.sh` against the renames.** It
  reads nothing of `site/wheel/` and names no working, so it needs no
  change; confirm with `grep -n -i -E 'working|station|face' tools/take-entry.sh`
  (the hits are `working.toml` and `workings/`, which are
  `sigil-workings`' own names).
- [ ] **Step 2: Add the case.** In the made-up repository the test
  commits, add `workings/5-trial-2/working.toml` and
  `workings/5-trial-2/entry/function.md`. Then:

  ```sh
  sh "$here/take-entry.sh" 5-trial-2 "$t/later" "file://$t/src"
  test -f "$t/later/workings/5-trial-2/working.toml"
  test -f "$t/later/workings/5-trial-2/entry/function.md"
  test ! -e "$t/later/workings/5-trial"
  ```

- [ ] **Step 3: Run.** `sh tools/test/test-take-entry.sh`. Expected:
  exit 0.
- [ ] **Step 4: Commit and push.**
  `git commit -am "Prove that an entry is taken from a later casting's folder"`,
  then push the branch.

### Part 2: escapewheel.org, the two orders

The Wheel's order wherever entries are listed, publication's order for
the feed and the door, the frontier, and the dial's mark. The part is
complete when `bin/check` passes and a made-up Wheel with a chord behind
its frontier shows the hand, "Coming soon", the door, and the feed as the
spec gives them.

**Requirements**

1. `site check` hands on its entries in the Wheel's order: the station's
   `seq`, then the face's place in the station's list.
2. The feed lists its items by publication's order, newest first; an
   item's instant is its own `published` day and its station's number as
   seconds from midnight, in whole seconds.
3. An item's bytes do not change when another face is published.
4. The door's face is the newest by the published day, then the station,
   then the later casting.
5. The dial's hand, the key's line, the twin's line, and the map's
   "Coming soon" keep to the frontier: the highest-numbered station that
   holds a face.
6. The key's line names the frontier station, linked to its place, and
   each face it holds, linked to its entry.
7. A station that holds a chord has one mark beside its tick, outside the
   track's circle, and the key has a line for it only then.

#### Task 2.1: the Wheel's order

**Covers:** 1

**Files:**
- Modify: `tools/site/src/source.rs` (new `wheel_order`)
- Modify: `tools/site/src/check.rs:174-190` (the order of the calls)
- Test: `tools/site/tests/common/mod.rs`, `tools/site/tests/render.rs`

- [ ] **Step 1: Write the fixture.** Create `tools/test/chord/0-hub.toml`:

  ```toml
  label = "The Hub"
  name = "The vessel and the engine"
  element = "Spirit"
  theme = "Clearing and ignition"

  [[set]]
  group = "The apex"
  heading = "Clearing"

  [[set.station]]
  name = "Banishing"
  seq = 0
  line = "A made-up line."
  faces = ["salt-and-void", "panthera"]

  [[set]]
  group = "The apex"
  heading = "Charging"

  [[set.station]]
  name = "Strength"
  seq = 1
  faces = ["datum-zero"]

  [[set]]
  group = "Pass 1 · The body"
  heading = "Clearing, by solve"

  [[set.station]]
  name = "Calcination"
  seq = 2
  faces = ["tide-basin", "meniscus", "nadir"]

  [[set.station]]
  name = "Dissolution"
  seq = 4

  [[set]]
  group = "Pass 1 · The body"
  heading = "Charging, by the five vāyus"

  [[set.station]]
  name = "Prāṇa"
  seq = 3
  faces = ["cupel"]
  ```

  and `tools/test/chord/entries.tsv`, a number, a face, its name, and its
  published day to a line, tab-separated, in the Wheel's order:

  ```text
  0	salt-and-void	Salt & Void	2026-11-26
  0	panthera	Panthera	2026-11-29
  1	datum-zero	Datum Zero	2026-11-27
  2	tide-basin	Tide Basin	2026-11-28
  2	meniscus	Meniscus	2026-11-28
  2	nadir	Nadir	2026-11-30
  3	cupel	Cupel	2026-11-27
  ```

  It holds a chord of two at the apex, whose second face is published
  after two higher stations'; a chord of three, two of them published on
  one day; and its frontier at No 3, behind which No 0's and No 2's
  chords stand.
- [ ] **Step 2: Write the helpers,** in `tools/site/tests/common/mod.rs`:

  ```rust
  /// Sets an entry's published day.
  pub fn published(root: &Path, entry: &str, day: &str);

  /// Writes the Escape Wheel's manifest for these faces, in this order,
  /// each under its name, with each prayer's file.
  pub fn manifest(root: &Path, faces: &[(&str, &str)]);

  /// The made-up Wheel with chords, `tools/test/chord/`: its hub, its
  /// seven entries with their days, their faces kept, and its manifest
  /// in the Wheel's order.
  pub fn chords(root: &Path);
  ```

  `chords` reads the two files from `repo().join("tools/test/chord")`,
  calls `keep` for the five faces `site_in` does not keep, replaces the
  hub with the made-up one, writes each entry with one made-up section,
  writes the manifest with `manifest`, and writes `site/copy/door.md`,
  which `site_in` removes, as the site's own is:
  `The Wheel is a sequence of watch faces.\n\n[The first entry](/entries/0-salt-and-void/)\n`.
- [ ] **Step 3: Write the failing test,** in `tools/site/tests/render.rs`:
  `the_wheels_order_is_the_stations_number_then_casting_order`. It
  renders `chords`, and asserts that `llms.txt` lists the entries'
  addresses in the order of `entries.tsv`; that the sitemap does; and
  that `entries/0-panthera/index.html` holds
  `rel="prev" href="/entries/0-salt-and-void/"` and
  `rel="next" href="/entries/1-datum-zero/"` (take the exact attributes
  from `path_nav`).
- [ ] **Step 4: Run it.** `cargo test -p site --test render the_wheels_order`.
  Expected: fail, on `0-panthera` standing before `0-salt-and-void`,
  since the entries are sorted by number and then by directory name.
- [ ] **Step 5: Implement.**

  ```rust
  /// Where each listed face stands in the Wheel's order: its station's
  /// number, then its place in the station's list.
  #[must_use]
  pub fn wheel_order(parts: &[Part]) -> BTreeMap<&str, (u32, usize)>;
  ```

  In `check::check`, read the parts before `wheel(root, &ready)`, and
  before either sort `ready`:

  ```rust
  let order = source::wheel_order(&parts);
  ready.sort_by_key(|(e, _)| {
      order
          .get(e.facts.face.as_str())
          .copied()
          .unwrap_or((e.facts.number, usize::MAX))
  });
  ```

  `wheel`'s message becomes "it must list each entry's prayer in the
  Wheel's order, under the entry's name".
- [ ] **Step 6: Check.** `cargo test -p site`. Expected: pass.
- [ ] **Step 7: Commit.**
  `git commit -am "Hand the renderer its entries in the Wheel's order: the station, then the casting"`

#### Task 2.2: the feed by publication

**Covers:** 2, 3

**Files:**
- Modify: `tools/site/src/render.rs:2560-2655` (`instant`, `feed`)
- Test: `tools/site/tests/render.rs`

- [ ] **Step 1: Write the failing tests.**
  - `the_feed_lists_its_items_by_publication_newest_first`: on `chords`,
    the `<id>`s of `feed.xml` stand in this order: `2-nadir`,
    `0-panthera`, `2-meniscus`, `2-tide-basin`, `3-cupel`,
    `1-datum-zero`, `0-salt-and-void`. Nadir's
    `<published>` is `2026-11-30T00:00:02Z`; Meniscus's and Tide Basin's
    are both `2026-11-28T00:00:02Z`, the later casting first; the feed's
    own `<updated>` is `2026-11-30T00:00:02Z`.
  - `a_feed_item_does_not_change_when_another_face_is_published`: render
    `two_parts` with the one entry `0-salt-and-void` and keep its
    `<entry>…</entry>`; then add `0-panthera`, which `entry` lists after
    it, with a later day, render again, and assert the same
    `<entry>…</entry>` byte for byte.
- [ ] **Step 2: Run them.** Expected: the first fails on the order (the
  feed runs by number, reversed); the second passes already, and is kept
  to hold Task 3.5 to it.
- [ ] **Step 3: Implement.** `instant` is unchanged. In `feed`, in place
  of `entries.iter().rev()`:

  ```rust
  // Publication's order: the day, then the Wheel's order, which the
  // entries already stand in; so a stable sort by day is enough.
  let mut by_day: Vec<&Kept> = entries.iter().collect();
  by_day.sort_by_key(|(e, _)| day(&e.facts.published));
  for (entry, _) in by_day.into_iter().rev() {
  ```

- [ ] **Step 4: Check.** `cargo test -p site --test render feed`.
  Expected: pass.
- [ ] **Step 5: Commit.**
  `git commit -am "List the feed by publication, since the newest face is no longer the highest number"`

#### Task 2.3: the door's tie

**Covers:** 4

**Needs:** the door's rule on `main` (`fn newest` in `render.rs`).
Rebase onto `rad/main` first, as Task 0.1 does. If `git grep 'fn newest' rad/main`
finds nothing, mail the liaison (`gc mail send liaison --notify`) that
the door's rule has not landed and that this change would carry it, and
go on to Task 2.4 while the answer comes.

**Files:**
- Modify: `tools/site/src/render.rs` (`newest`'s comment)
- Test: `tools/site/tests/render.rs`

- [ ] **Step 1: Write the test,**
  `the_doors_face_is_the_newest_by_day_then_station_then_casting`. On
  `chords` the door's face leads to `/entries/2-nadir/`, the latest day.
  With Nadir's day set to `2026-11-28` by `published`, it leads to
  `/entries/0-panthera/`, whose `2026-11-29` is then the latest. With
  Panthera's day also `2026-11-28`, four faces share the latest day, and
  it leads to `/entries/2-nadir/`: of one day the highest station, and of
  one station the later casting.
- [ ] **Step 2: Run it.** `newest` takes the last of the greatest by
  `(day, number)`, and the entries stand in the Wheel's order, so the
  last of one station is its later casting: expected to pass with no
  change. If it fails, give `max_by_key` the key
  `(day, number, the face's place in its station's list)`.
- [ ] **Step 3: Say so in `newest`'s comment:** "…and of several
  published that day the highest station, and of one station the later
  casting: the entries stand in the Wheel's order, and the last of the
  greatest is taken."
- [ ] **Step 4: Commit.**
  `git commit -am "Prove the door's tie: the day, then the station, then the later casting"`

#### Task 2.4: the frontier

**Covers:** 5, 6

**Files:**
- Modify: `tools/site/src/render.rs:1185-1252,1323-1335` (`Soon`, `stands`, `made`, the key), `twin::home` at its present line 2080
- Test: `tools/site/tests/render.rs`

- [ ] **Step 1: Write the failing test,**
  `a_face_cast_behind_the_frontier_moves_neither_the_hand_nor_coming_soon`.
  On `chords`: the home page's key holds
  `Where the Wheel stands: <a href="/wheel/hub/#prana">Prāṇa</a>, in The Hub · Pass 1 · <span class="entry-link"><span class="number">№ 3</span> <a href="/entries/3-cupel/">Cupel</a></span>`;
  "Coming soon" stands once, in Dissolution's turn; and the home page's
  twin holds `The Wheel stands at Prāṇa, in The Hub · Pass 1: [№ 3 Cupel](/entries/3-cupel/index.md).`
  Then add nothing and change Nadir's day to `2026-12-05`: the three
  assertions hold unchanged.
- [ ] **Step 2: Run it.** Expected: fail, on the key's present form.
- [ ] **Step 3: Implement.**

  ```rust
  /// The entries of the faces a station lists, in casting order.
  fn entries_of<'a>(station: &Station, entries: &'a [Kept]) -> Vec<&'a Kept>;

  /// A station's faces by name after their one number, each name a link
  /// to its entry: `№ 9 Unison · Perfusion`.
  fn faces_linked(of: &[&Kept]) -> String;
  // <span class="entry-link"><span class="number">№ 9</span> <a href="/entries/9-unison/">Unison</a> · <a href="/entries/9-perfusion/">Perfusion</a></span>

  /// Where the Wheel stands: the frontier, the highest-numbered station
  /// that holds a face, with its place and its faces' entries.
  fn stands<'a>(parts: &'a [Part], entries: &'a [Kept]) -> Option<(Place<'a>, Vec<&'a Kept>)>;
  ```

  `Soon` keeps its rule; `Soon::after` is given every entry of a station
  at once. `made` uses `!entries_of(s, entries).is_empty()`.
- [ ] **Step 4: Check.** `cargo test -p site`. Update the tests that
  assert the key's old line, as
  `the_map_sets_a_pass_with_a_face_as_a_ledger_and_marks_where_the_faces_end`.
- [ ] **Step 5: Commit.**
  `git commit -am "Keep the hand and Coming soon to the frontier, and name its station in the key"`

#### Task 2.5: the dial's mark for a chord

**Covers:** 7

**Files:**
- Modify: `tools/site/src/dial.rs:48-61,150-195` (`Domain`, `track`), and its tests
- Modify: `tools/site/src/render.rs:1240-1262,1296-1312` (`made`, the key)
- Modify: `design/components/70-wheel.css` (beside `.tick`)
- Test: `tools/site/src/dial.rs` (unit), `tools/site/tests/render.rs`

- [ ] **Step 1: Write the failing tests.** In `dial.rs`:
  `a_station_holding_a_chord_has_one_mark_outside_its_tick`: a center
  with `[[Tick::Chord, Tick::Made, Tick::Coming]]` draws two
  `class="tick made"`, one `class="tick"`, and one `class="chord-mark"`,
  whose two ends lie further from the center than `RIM`. In
  `tests/render.rs`: `the_dial_marks_a_chord_and_its_key_says_so_only_then`:
  on `chords`, the figure holds two `chord-mark`s and the key holds "A
  station holding a chord"; on `two_parts` with one entry, neither.
- [ ] **Step 2: Run them.** Expected: fail to compile, `Tick` unknown.
- [ ] **Step 3: Implement.**

  ```rust
  /// What a station's tick shows.
  #[derive(Debug, Clone, Copy, PartialEq, Eq)]
  pub enum Tick {
      /// Still to come.
      Coming,
      /// Made: it holds a face.
      Made,
      /// Made, and it holds a chord.
      Chord,
  }
  ```

  `Domain.passes` is `Vec<Vec<Tick>>`. In `track`, a tick is made unless
  `Tick::Coming`, and a `Tick::Chord` also draws

  ```rust
  let (a, b) = (at(r + 3.0, deg), at(r + 7.0, deg));
  // <line class="chord-mark" x1 y1 x2 y2/>
  ```

  which lies inside the view for the ring too (`RING + 7.0 < VIEW`). In
  `render.rs`, `made` gives `Tick::Chord` where `entries_of` holds more
  than one. The key gains, after the made tick's line and only where any
  tick is a chord:

  ```rust
  keys.push_str(&key(
      "<line class=\"tick made\" x1=\"10\" y1=\"5\" x2=\"10\" y2=\"13\"/><line class=\"chord-mark\" x1=\"10\" y1=\"0\" x2=\"10\" y2=\"3\"/>",
      "A station holding a chord",
  ));
  ```

  In `70-wheel.css`, `.chord-mark` takes the stroke of a made tick,
  under the same scope as that rule, so that the key's swatch is inked
  too: `:is(.dial-figure, .key-mark) .chord-mark`.
- [ ] **Step 4: Check.** `cargo test -p site`. Expected: pass.
- [ ] **Step 5: Commit and push.**
  `git commit -am "Mark a station that holds a chord on the dial, outside its tick"`

### Part 3: escapewheel.org, the chord on the pages

The station's unit wherever a station stands, the chord on a face's page,
and the same in the feed, the Installation page, and the twins. The part
is complete when `bin/check` passes with the browser tests of the chord.

**Requirements**

1. In a ledger, on the map and on a domain's page, a station that holds a
   chord shows its faces in one row, in casting order, each a pointer's
   link to its entry, and under them its mark, its name, its line on the
   domain's page, and `№ n` once with each face's name a link.
2. A turn with one face has today's markup, byte for byte.
3. A plain list and a group's grid of faces set one unit to a station by
   the same rule.
4. A chord's faces are of one size; they shrink together to
   `--geometry-face-least` and then wrap; a turn keeps one grid, and the
   names of a column stay in line.
5. A face's page shows its chord after the face's data and before its
   tags: the label Chord, linked to the glossary, over the station's
   faces small, in casting order, each over its name; the page's own face
   is no link and is marked `aria-current="page"`. The page of a
   station's only face shows none.
6. The chord is left out of an entry's search text.
7. The feed's item of a face published at a station that already held
   one opens with one line on its chord; no other item changes.
8. The Installation page heads a face of a chord with its station's name.
9. A domain's twin lists a station's faces after its line; an entry's
   twin gives its chord among its facts.
10. The chord is a component of the design system, on the tokens alone,
    and the specimen shows it.
11. The browser tests prove the layout on the made-up Wheel with chords.

#### Task 3.1: the browser tests' site

**Covers:** 11

**Files:**
- Create: `tools/test/chord-site.sh`
- Modify: `bin/check`

- [ ] **Step 1: Write the script.** `sh tools/test/chord-site.sh <dir>`
  makes, in an empty `<dir>`, the source tree of the made-up Wheel with
  chords: it copies `site/`, `design/`, `vendor/wff_web/COMMIT`,
  `vendor/wff_web/dist/`, and the seven faces of
  `tools/test/chord/entries.tsv` from the repository; removes
  `site/tags.toml`; replaces `site/wheel/0-hub.toml` with
  `tools/test/chord/0-hub.toml`; and, for each line of `entries.tsv`,
  writes `entries/<n>-<face>/entry.toml` and a one-paragraph
  `formulation.md`, copies the face's `watchface.xml` to
  `wheel/<sha256>.xml`, and appends its line to `wheel/manifest`. It
  exits 2 with a usage line for no argument or a directory that is not
  empty.
- [ ] **Step 2: Run it, and render.**

  ```sh
  rm -rf target/chord-src target/check-chord target/check-chord-b
  sh tools/test/chord-site.sh target/chord-src
  (cd target/chord-src && ../../target/bin/site render --preview --out ../check-chord)
  (cd target/chord-src && ../../target/bin/site render --preview --out ../check-chord-b)
  diff -r target/check-chord target/check-chord-b
  ```

  Expected: no problem printed, no difference, and
  `target/check-chord/index.html` exists.
- [ ] **Step 3: Put it in `bin/check`,** after the two renders are
  compared and before `node tools/frames/test-site.mjs`: the five lines
  of Step 2, so that two renders of a Wheel with chords are also held
  byte for byte alike. Say so in the file's opening comment.
- [ ] **Step 4: Commit.**
  `git commit -am "Render a made-up Wheel with chords for the browser tests"`

#### Task 3.2: the station's unit in the ledger

**Covers:** 1, 2, 4

**Files:**
- Modify: `tools/site/src/render.rs:1492-1578` (`ledger`), `twin::home` and `twin::part` at their `entry_of` calls
- Create: `design/components/72-chord.css`
- Modify: `design/tokens.json` (`geometry.face-least`)
- Test: `tools/site/tests/render.rs`

- [ ] **Step 1: Write the failing test,**
  `a_station_that_holds_a_chord_shows_its_faces_as_one_unit`. On
  `chords`, the hub's page holds, for Calcination,

  ```html
  <li class="turn a made chord" id="calcination"><span class="breath a" aria-hidden="true"></span><div class="faces">
  ```

  then three `class="face-link"` links, to `/entries/2-tide-basin/`,
  `/entries/2-meniscus/`, and `/entries/2-nadir/` in that order, then
  `</div><div class="what">`, the strand's hidden text, the name, the
  line where there is one, and
  `<span class="entry-link"><span class="number">№ 2</span> <a href="/entries/2-tide-basin/">Tide Basin</a> · <a href="/entries/2-meniscus/">Meniscus</a> · <a href="/entries/2-nadir/">Nadir</a></span>`.
  Prāṇa's turn, with one face, is the present markup:
  `<li class="turn b made" id="prana">` and
  `<a class="entry-link" href="/entries/3-cupel/"><span class="number">№ 3</span> Cupel</a>`.
  The home page's map holds the same two forms. The apex's Banishing is
  a chord of two.
- [ ] **Step 2: Run it.** Expected: fail; Calcination shows Tide Basin
  alone.
- [ ] **Step 3: Implement in `ledger`.** Take
  `let of = entries_of(station, entries);`. For one face, write exactly
  what is written today. For more, write the class `chord` on the turn,
  the faces in `<div class="faces">`, each by `small_linked`, and
  `faces_linked(&of)` in place of the one link. `faced` and
  `soon.after` read `of`. The twins' lines follow in Task 3.6.
- [ ] **Step 4: Write the component,** `design/components/72-chord.css`,
  with the token `geometry.face-least` of 64 px in `design/tokens.json`:

  ```css
  /* A chord: a station's faces together, in the order they were cast,
     all of one size. In a turn they take a row of their own across the
     turn's width, above the station's mark and name, which keep their
     columns, so that no single station moves and a column's names stay
     in line. They shrink together to the least size, then wrap. */
  .faces { display: flex; flex-wrap: wrap; gap: var(--space-2); min-width: 0; }
  .faces > .face-link { flex: 0 1 var(--well-size); min-width: calc(var(--geometry-face-least) + 2 * var(--dial-ring)); }
  .faces .well { width: 100%; }
  .turn.chord > .faces { grid-area: 1 / 1 / 2 / -1; }
  .turn.chord > .breath { grid-area: 2 / 1; }
  .turn.chord > .what { grid-area: 2 / 2; }
  @media (min-width: 721px) {
    .ledger.faced .turn.chord > .faces { grid-area: 1 / 2 / 2 / -1; }
    .ledger.faced .turn.chord > .breath { grid-area: 2 / 1; }
    .ledger.faced .turn.chord > .what { grid-area: 2 / 3; }
  }
  ```

  The rules of `70-wheel.css` for `.turn.made` are not changed, so a turn
  with one face is laid out as today.
- [ ] **Step 5: Check.** `cargo test -p site`, and
  `target/bin/tokens check design/tokens.json --dark design/tokens.dark.json --pairs design/contrast.json`.
  Expected: pass; the component adds no ink on a ground.
- [ ] **Step 6: Commit.**
  `git commit -am "Set a station's faces as one unit in the ledger, equal and in casting order"`

#### Task 3.3: the unit in a plain list and in a grid

**Covers:** 3

**Files:**
- Modify: `tools/site/src/render.rs:1163-1176,1581-1627` (`map_faces`, `published`, `published_of`, `station_item`), and `domains` at its `entry_of` filter
- Modify: `design/components/72-chord.css`
- Test: `tools/site/tests/render.rs`

- [ ] **Step 1: Write the failing test,**
  `a_list_and_a_grid_set_one_unit_to_a_station`. A hub of one group of
  one set with no heading, whose first station lists Salt & Void and
  Panthera: its page holds one
  `<li class="station made chord" id="…">` with `<div class="faces">`
  and `faces_linked`'s span; the map's grid holds one
  `<figure class="map-face chord">` with both faces in
  `<div class="faces">` and the caption `faces_linked` gives.
  And `a_tags_page_lists_faces_each_under_its_station`: on `chords`,
  with `fact(root, "2-tide-basin", "tags = [\"direction:clearing\"]")`
  and the same for `2-nadir`, `tags/direction/clearing/index.html` lists
  two items in that order, each a `<li class="station made">` under the
  name Calcination, the first linking `/entries/2-tide-basin/` as
  `№ 2 Tide Basin` and the second `/entries/2-nadir/` as `№ 2 Nadir`,
  and holds no `class="faces"`. It passes once `tag_page` reads
  `p.station.name`, and holds the rule that tags match faces.
- [ ] **Step 2: Run it.** Expected: fail.
- [ ] **Step 3: Implement.** `published` and `published_of` return, for
  each station that holds a face, its entries: `Vec<Vec<&Kept>>`.
  `map_faces` and `station_item` write one unit to each, by the rule of
  Task 3.2: today's markup for one face, the `faces` row and
  `faces_linked` for more. The twins' callers flatten the lists until
  Task 3.6 gives them their lines. Add to the component:

  ```css
  .station.chord, .map-face.chord { grid-template-columns: minmax(0, 1fr); }
  ```

- [ ] **Step 4: Check.** `cargo test -p site`. Expected: pass.
- [ ] **Step 5: Commit.**
  `git commit -am "Set one unit to a station in a plain list and in the map's grid"`

#### Task 3.4: the chord on a face's page

**Covers:** 5, 6

**Files:**
- Modify: `tools/site/src/render.rs:1878-1999` (`entry_page`), `twin::entry`
- Modify: `design/components/72-chord.css`
- Test: `tools/site/tests/render.rs`

- [ ] **Step 1: Write the failing tests.**
  - `a_faces_page_shows_its_chord_after_its_face_and_before_its_tags`:
    on `chords`, `entries/2-meniscus/index.html` holds, after
    `</div>\n<div class="entry-body">\n` and before the tags and the
    first section,

    ```html
    <nav class="chord" aria-label="Chord"><h2 class="label"><a class="term" href="/glossary/#chord">Chord</a></h2>
    <ol class="chord-faces">
    <li><a class="face-link" href="/entries/2-tide-basin/" tabindex="-1" aria-hidden="true">…</a><a class="name" href="/entries/2-tide-basin/">Tide Basin</a></li>
    <li aria-current="page">…<span class="name">Meniscus</span></li>
    <li><a class="face-link" href="/entries/2-nadir/" tabindex="-1" aria-hidden="true">…</a><a class="name" href="/entries/2-nadir/">Nadir</a></li>
    </ol></nav>
    ```

    with no link to `/entries/2-meniscus/` inside the `nav`. Until Part 5
    adds the term, the label is the bare word `Chord`; write the test for
    the bare word now and Task 5.2 changes it. `entries/3-cupel/index.html`
    holds no `class="chord"`. The twin of Meniscus holds
    `- Chord: [Tide Basin](/entries/2-tide-basin/index.md), Meniscus, [Nadir](/entries/2-nadir/index.md)`
    after its Place.
  - `the_chord_is_left_out_of_an_entrys_search_text`: in
    `assets/search.json`, the record of `/entries/2-meniscus/` does not
    hold `Tide Basin`.
- [ ] **Step 2: Run them.** Expected: the first fails; the second passes
  only once the chord is there, so run it again after Step 3.
- [ ] **Step 3: Implement.**

  ```rust
  /// The chord on a face's page: its station's faces, small, in casting
  /// order, each over its name. The page's own face stands in its place,
  /// unlinked. A station's only face has none.
  fn chord_nav(entry: &Entry, of: &[&Kept], links: &Links) -> String;
  ```

  It returns the empty string where `of` holds one entry. The label is
  `links.named("chord", "Chord")`, as the page names Prayer. In
  `entry_page` it stands first in `entry-body`, before `tag_list`. In the
  component:

  ```css
  /* The chord on a face's page: every face of its station, the page's
     own among them, under one label. */
  .chord { --dial-size: 96px; --dial-ring: 5px; --well-size: calc(var(--dial-size) + 2 * var(--dial-ring)); margin: 0 0 var(--space-6); max-width: calc(var(--measure-text) * 1ch); }
  .chord .label { display: block; margin: 0 0 var(--space-3); }
  .chord-faces { list-style: none; margin: 0; padding: 0; display: flex; flex-wrap: wrap; gap: var(--space-4); }
  .chord-faces > li { flex: 0 1 var(--well-size); min-width: calc(var(--geometry-face-least) + 2 * var(--dial-ring)); display: grid; justify-items: start; gap: var(--space-2); }
  .chord-faces .face-link { width: 100%; }
  .chord-faces .well { width: 100%; padding: var(--dial-ring); }
  .chord-faces .ticks { display: none; }
  .chord-faces .name { font: var(--font-weight-medium) var(--type-note)/1.4 var(--font-data); letter-spacing: .04em; text-decoration: none; }
  ```

- [ ] **Step 4: Check.** `cargo test -p site`. Expected: pass.
- [ ] **Step 5: Commit.**
  `git commit -am "Show a face's chord on its page, after its face, its own face in its place"`

#### Task 3.5: the feed's line

**Covers:** 7

**Files:**
- Modify: `tools/site/src/render.rs` (`feed`, `feed_content`)
- Test: `tools/site/tests/render.rs`

- [ ] **Step 1: Write the failing test,**
  `a_face_published_into_a_chord_says_so_in_the_feed`. On `chords`:
  Panthera's item's content opens with
  `<p>Chord at <a href="https://escapewheel.org/wheel/hub/#banishing">Banishing</a>: <a href="https://escapewheel.org/entries/0-salt-and-void/">Salt & Void</a> · <a href="https://escapewheel.org/entries/0-panthera/">Panthera</a></p>`
  (escaped as the feed escapes its content, and with the origin the test
  site's settings give). Nadir's names Tide Basin, Meniscus, and Nadir.
  Salt & Void's holds no `Chord at`. Tide Basin's and Meniscus's hold
  none either: neither was published at a station that held a face on an
  earlier day.
- [ ] **Step 2: Run it.** Expected: fail.
- [ ] **Step 3: Implement.** In `feed`, for each entry, take its
  station's entries published on a day before its own (`day(a) < day(b)`,
  as text, which orders ISO days). Where there is one or more, prepend
  the line: the station, linked to its place, then those faces and the
  item's own, in casting order, each linked to its entry, joined by
  ` · `. A face published later is never in it.
- [ ] **Step 4: Check.** `cargo test -p site --test render feed`, with
  `a_feed_item_does_not_change_when_another_face_is_published` of Task
  2.2 among them. Expected: pass.
- [ ] **Step 5: Commit.**
  `git commit -am "Open the feed's item of a face published into a chord with its chord"`

#### Task 3.6: the Installation page and the twins

**Covers:** 8, 9

**Files:**
- Modify: `tools/site/src/render.rs:1031-1040` (`install_page`), `twin::install`, `twin::home`, `twin::part`
- Test: `tools/site/tests/render.rs`

- [ ] **Step 1: Write the failing test,**
  `a_shared_number_stands_with_its_stations_name`. On `chords`:
  `install/index.html` holds
  `<h3><a href="/entries/0-panthera/"><span class="number">№ 0</span> Banishing · Panthera</a></h3>`
  and, for a station's only face,
  `<h3><a href="/entries/3-cupel/"><span class="number">№ 3</span> Cupel</a></h3>`;
  its twin holds `### [№ 0 Banishing · Panthera](/entries/0-panthera/index.md)`.
  The hub's twin holds, for Calcination, its line and then
  ` [№ 2 Tide Basin](/entries/2-tide-basin/index.md), [Meniscus](/entries/2-meniscus/index.md), [Nadir](/entries/2-nadir/index.md)`;
  the home page's twin lists the same three under Calcination.
- [ ] **Step 2: Run it.** Expected: fail.
- [ ] **Step 3: Implement.** One helper serves the page and its twin:

  ```rust
  /// An entry's number and name, with its station's name between them
  /// where the station holds a chord: `№ 9 Vyāna · Perfusion`.
  fn numbered_at(entry: &Entry, parts: &[Part], entries: &[Kept]) -> (String, String);
  // .0 as HTML, .1 as Markdown
  ```

  The twins' lines take `entries_of` in place of the one entry. Then
  delete `entry_of`: no caller is left.
- [ ] **Step 4: Check.** `cargo test -p site`, and
  `grep -n 'entry_of' tools/site/src/render.rs` finds nothing. Expected:
  pass.
- [ ] **Step 5: Commit.**
  `git commit -am "Head a face of a chord with its station's name on the Installation page, and list a chord in the twins"`

#### Task 3.7: the specimen

**Covers:** 10

**Files:**
- Modify: `design/specimen/specimen.html`
- Test: `tools/site/tests/render.rs` (`the_preview_adds_the_specimen_and_draws_no_cards`)

- [ ] **Step 1: Add the section,** after "The dial well": a
  `<section class="spec-section">` titled "The chord" holding the markup
  `chord_nav` writes, by hand, for the specimen's two faces, Salt & Void
  and Panthera, the second marked `aria-current="page"`, with the label
  as plain text.
- [ ] **Step 2: Assert it** in the specimen's test: the page holds
  `<nav class="chord"`.
- [ ] **Step 3: Check and commit.** `cargo test -p site --test render specimen`.
  `git commit -am "Show the chord in the specimen"`

#### Task 3.8: the browser tests

**Covers:** 4, 11, and Part 2's requirement 7

**Files:**
- Modify: `tools/frames/test-site.mjs`

- [ ] **Step 1: Add one block,** after the ledger's block, which serves
  `target/check-chord` as that block serves `target/check-a`, and checks,
  each with `check(ok, "…")`:
  - at 1280 px on `/wheel/hub/`: the three wells of Calcination's
    `.faces` have one width and stand left to right in the order of
    their links; Prāṇa's well has the width of a well in a turn with one
    face; the left edges of every `.what .name` in one column are equal;
  - at 390 px on `/wheel/hub/` and on `/`: Banishing's two wells stand
    in one row, with one width no less than 74 px; Calcination's three
    wrap, the third below the first; no page scrolls sideways;
  - at 320 px: the same pages, and `/entries/2-meniscus/`, do not scroll
    sideways, and the chord's wells there are of one width;
  - on `/entries/2-meniscus/` at both widths: the `nav.chord` stands
    after the large well and before the first `.section`; its three
    small wells have one width; the second `li` has
    `aria-current="page"` and holds no link; and the page asks for
    `/faces/meniscus/watchface.xml` once, though two wells draw it;
  - on `/` at a phone's width: each `.chord-mark` lies inside the
    figure's box, clear of every label's box, of the ticks of the
    stations beside its own, and of the two hand-offs and their heads,
    and further from the figure's center than its station's tick; with
    the hand on Prāṇa, the hand's line meets no `chord-mark`. The
    fixture's chord at No 0 stands beside the seam, where the incoming
    hand-off ends, so this check is the one that holds the mark clear of
    it.
- [ ] **Step 2: Run.** `bin/check`. Expected: `bin/check: everything passes`.
  Where a check of layout fails, the fix is in `72-chord.css`, within the
  spec's rule (equal, in order, no single station moved), and never in
  the test's expectation.
- [ ] **Step 3: Commit and push.**
  `git commit -am "Prove a chord's layout in the browser, wide and at a phone's width"`

### Part 4: escapewheel.org, the Escape Wheel

The manifest held to the Wheel's order, and the two documents that say
where a later casting's line goes. The part is complete when the test
passes and both documents say so.

**Requirements**

1. `site check` refuses a manifest that lists a later casting's prayer
   anywhere but after its station's earlier faces.
2. `wheel/docs/README.md` and `docs/site.md`'s recipe say where the line
   goes, and that the later prayers' line numbers move by one.

#### Task 4.1: the manifest in the Wheel's order

**Covers:** 1, 2

**Files:**
- Test: `tools/site/tests/check.rs`
- Modify: `wheel/docs/README.md`, `docs/site.md:88-97`

- [ ] **Step 1: Write the test,**
  `a_later_castings_prayer_stands_after_its_stations_earlier_faces`. On
  `chords`, the check passes. Rewriting the manifest with `manifest` so
  that Panthera's line stands last gives one problem, which begins
  `wheel/manifest: it must list each entry's prayer in the Wheel's order, under the entry's name:`
  and names Panthera second.
- [ ] **Step 2: Run it.** `cargo test -p site --test check a_later_castings`.
  Expected: pass, by Task 2.1's sort; the test holds the rule.
- [ ] **Step 3: Write the documents.** In `wheel/docs/README.md`: the
  manifest lists the prayers in the Wheel's order, the station's number
  and then the order of casting, so a station's faces stand on adjacent
  lines; a face cast at a station that already holds one takes its line
  after that station's earlier faces, not at the end; each face keeps
  its own prayer, whole. In `docs/site.md`, the recipe's `>>` gives way
  to placing the line, with the note that Prayer Wheel's `add` appends
  and that its README gives the edit by hand as the way to order a
  manifest; and that the later prayers' numbers, their lines' positions,
  move by one.
- [ ] **Step 4: Commit and push.**
  `git commit -am "Hold the Escape Wheel's manifest to the Wheel's order, and say where a later casting's prayer goes"`

### Part 5: escapewheel.org, the words

Three terms in the glossary, the program's own two lines and one
heading, and the list of what is proposed for the operator's copy. The
part is complete when `bin/check` passes, the link helper's diff is read
and recorded, and the list is with the liaison.

**Needs:** the glossary's once-over on `main`. Rebase onto `rad/main`
first. If `git grep -c 'own = true' rad/main -- site/glossary.toml`
counts nothing, do Task 5.1 and Part 6, note on the bead that Tasks 5.2
and 5.3 wait for the once-over, and take them up when it lands.

**Requirements**

1. The dial's key reads "A station with a face" and "A station still to
   come"; the heading the program gives a list with no heading reads
   "Stations".
2. The glossary holds Chord and Station, and Working rewritten, each a
   term of the site's own by the once-over's rule, with the spec's
   drafts as their definitions.
3. Station's forms are those the glossary pass's guard allows: no form
   that any present text uses otherwise.
4. Every link the three terms make or unmake is listed.
5. No file of the operator's own copy changes; each rewording proposed
   is listed, with its file and line.

#### Task 5.1: the program's own words

**Covers:** 1

**Files:**
- Modify: `tools/site/src/render.rs:1305,1311,1778`
- Test: `tools/site/tests/render.rs`

- [ ] **Step 1: Change the three literals:** "A working whose face is
  made" to "A station with a face"; "A working still to come" to "A
  station still to come"; `>Workings</h2>` to `>Stations</h2>`.
- [ ] **Step 2: Update the tests** that assert them, and run
  `cargo test -p site`.
- [ ] **Step 3: Commit.**
  `git commit -am "Say station in the dial's key and the program's one heading"`

#### Task 5.2: the three terms

**Covers:** 2, 3, 4

**Files:**
- Modify: `site/glossary.toml`
- Read: `skills/glossary-pass/SKILL.md`, `docs/site.md` (The glossary)
- Test: `tools/site/tests/render.rs` (Task 3.4's label)

- [ ] **Step 1: Read the skill,** `skills/glossary-pass/SKILL.md`, whole.
  A change to a term runs it. These three are terms of the site's own:
  `own = true`, no lineage, no source, no seal.
- [ ] **Step 2: Write the terms,** in the glossary's alphabetical place,
  with the spec's drafts as their definitions, word for word:

  ```toml
  [[term]]
  name = "Chord"
  forms = ["chord", "chords", "Chord"]
  definition = "The faces of a station that holds more than one, taken together in the order they were cast. They are harmonics of the station's one archetype: each reinforces the others, and none competes with another or replaces it. No face of a chord is its root, and none ranks above another."
  own = true

  [[term]]
  name = "Station"
  forms = ["station", "Station"]
  definition = "One place in the Wheel's sequence. It holds one archetype, under its tradition's name, and the faces cast there."
  own = true
  ```

  and Working's definition becomes "The whole act of one face at a
  station of the Wheel: a single archetype, formulated as a verbless
  statement of intent and transmuted into the geometry of a watch dial
  by [the method](/method/)."; its `forms` and `own = true` stay.
- [ ] **Step 3: Hold the forms to the guard.**
  `grep -rn -w -i -E 'chords?|stations?' entries site/copy site/wheel site/glossary.toml`.
  Read each hit. A form stays only where every use of it is the term.
  Salt & Void's entry says "odd-hour stations", so `stations` is no form
  of Station; drop any other form a hit shows used otherwise, and say
  which in the commit's body.
- [ ] **Step 4: Read the links.** `sh tools/glossary-links.sh diff`.
  Expected: lines opening `+` for the three terms' new links, and none
  opening `-` but a first use that moved. Keep its output for Task 5.3.
- [ ] **Step 5: Change Task 3.4's test** to expect the label linked:
  `<a class="term" href="/glossary/#chord">Chord</a>`.
- [ ] **Step 6: Check and commit.** `bin/check`.
  `git commit -am "Define Chord and Station, and Working as the whole act of one face"`

#### Task 5.3: what is proposed for the operator's copy

**Covers:** 5

**Files:** none in the repository.

- [ ] **Step 1: Find each use.**
  `grep -rn -w -i -E 'workings?' site/copy site/wheel site/glossary.toml`.
- [ ] **Step 2: Sort them.** A use of the act of one face stands (the
  home copy's "a sequence of workings"). A use of a place in the Wheel
  is a rewording to propose, as the Hub's telling's "pair of workings"
  and the definitions of Apex and Anchor seed.
- [ ] **Step 3: Write the list,** each line a file, a line number, the
  sentence as it stands, and the sentence proposed. Keep it outside the
  repository, in the hand's scratch for this change, since it goes into
  the patch's description in [The deploy](#the-deploy) and to the
  liaison, and is no file of the tree.
- [ ] **Step 4: Mail it to the liaison,** with Task 5.2's list of links:
  `gc mail send liaison --notify -s "wheel-chords: rewordings proposed for the copy, none made"`.
  Confirm that `git status --short site/copy site/wheel` shows only
  `site/wheel/0-hub.toml`, and `git diff` of the glossary only the three
  terms. Push the branch.

### Part 6: escapewheel.org, the documents

The model and the routine in the repository's documents, and the later
decisions beside the rules they supersede. The part is complete when
each document says what the program now does and `bin/check` passes. Use
the documentation skill for each.

**Requirements**

1. `docs/site.md` says what a station, a face, and an entry are, gives
   the `faces` list, names the two orders, and says where a later
   casting's prayer goes.
2. `docs/new-entry.md` gives the routine for a later casting as explicit
   steps.
3. `README.md` and `docs/face-code.md` use the words.
4. The site's design of 25 November 2026 keeps each rule this change
   supersedes, with the later decision beside it.

#### Task 6.1: `docs/site.md` and `docs/new-entry.md`

**Covers:** 1, 2

**Files:**
- Modify: `docs/site.md` (An entry; The Wheel's domains)
- Modify: `docs/new-entry.md` (sections 1, 5, 7, and 9)

- [ ] **Step 1: `docs/site.md`.** "An entry": its `number` is its
  station's `seq`, and two entries of one station share it. "The Wheel's
  domains": `[[set.station]]` and `faces = [...]` in the example, first
  cast first; that a station lists a face in the change that publishes
  its entry, and `site check` refuses a listed face with no entry and an
  entry no station lists; the two orders, by the spec's names; that an
  entry "links neither its own station nor itself".
- [ ] **Step 2: `docs/new-entry.md`.** Section 1: the liaison's mail
  names the station and its number, and for a later casting says so; the
  working's folder then ends in its casting's number, as
  `<number>-<name>-2`, and the entry's directory is still
  `entries/<number>-<face>/`. Section 5 gains, in this order, as
  numbered steps: place the face's name in its station's `faces`, after
  the faces of earlier castings; place its prayer's line in
  `wheel/manifest` after the lines of the station's earlier faces, not
  at the end; run `target/bin/site check`. Under them one note: at a
  return, the line numbers of the later prayers move by one, which
  nothing reads but Prayer Wheel's own log. Section 7: read the entry's
  page for its chord, and its station's turn on the domain's page.
  Section 9: a later casting's draft that calls itself a revision,
  correction, fix, or update of an earlier face is a gap to report.
- [ ] **Step 3: Check each command and path written,** by running it or
  listing it. `bin/check`.
- [ ] **Step 4: Commit.**
  `git commit -am "Say in the site's reference and the entry routine how a station holds its faces"`

#### Task 6.2: the words elsewhere, and the later decisions

**Covers:** 3, 4

**Files:**
- Modify: `README.md` (the layout's table)
- Modify: `docs/face-code.md:80-94`
- Modify: `docs/superpowers/specs/2026-11-25-sigil-library-design.md`

- [ ] **Step 1: `README.md` and `docs/face-code.md`.** The layout's row
  for `site/wheel/` says "its passes and stations in order". The table
  of kept faces is headed by the station's number, and its sentence says
  that faces are numbered by their stations, so that two faces of one
  station bear one number.
- [ ] **Step 2: The site's design.** Beside each of these rules, and
  keeping the rule, add the later decision with its date, its reason,
  and which it supersedes, citing this change's spec:
  - Terms: "Each working holds one archetype and takes the form of a
    watch face", and "An entry is one working's page": the operator's
    decisions of 2026-12-01 on the chord and on the vocabulary.
  - "no two entries share a number", in what `site check` proves.
  - "A working names its face … whether or not the face's code is
    kept", and the test "A face named but not published": the list and
    the entries agree one to one.
  - The feed, "the newest first", and the dial's key, "the marks the
    figure holds": publication's order, the frontier, and the operator's
    decision of 2026-12-01 that the dial marks a chord.
  - The door, where link-once's change has not already recorded the
    operator's decision of 2026-12-01.
- [ ] **Step 3: Check and commit.** `bin/check`.
  `git commit -am "Record beside the site's design the decisions on chords that supersede its rules"`,
  then push the branch.

### Part 7: escapewheel.org, the look and the load

The chord seen before Perfusion exists, and the faces' load measured.
Nothing is committed but a fix the look asks for. The part is complete
when the stills are read, the measures are noted on the bead, and the
patch is open.

**Requirements**

1. The chord's stills, wide and at a phone's width, light and dark, are
   read from the made-up Wheel and from a scratch copy of the real tree
   with a second face at a station.
2. The faces' load is measured on the home page and on a chord's entry,
   on both profiles, before and after.
3. The patch is open, not merged, and names what it holds.

#### Task 7.1: the stills

**Covers:** 1

**Files:** none in the repository.

- [ ] **Step 1: Shoot the made-up Wheel.** With `target/check-chord`
  from `bin/check`:
  `node tools/frames/pack.mjs target/check-chord <a folder outside the repository>`.
- [ ] **Step 2: Make the scratch copy of the real tree,** outside the
  repository: copy the working tree there; in its `site/wheel/0-hub.toml`
  give Vyāna `faces = ["unison", "thermal"]` and Udāna none; move
  `entries/8-thermal` to `entries/9-thermal` with `number = 9` and a
  published day after Unison's; and move Thermal's line in
  `wheel/manifest` after Unison's. Then
  `(cd <copy> && <repository>/target/bin/site render --preview --out <copy>/out)`
  and shoot `<copy>/out` the same way. Nothing of the copy is committed.
- [ ] **Step 3: Read the stills,** as a reader meets them: the home
  page's dial and map, `/wheel/hub/`, each face's page of the chord, a
  tag's page that holds both, and the Installation page, at 390 px and
  1280 px, light and dark. Hold them to the spec: the faces equal, in
  order, nothing between them; no single station moved; the page's own
  face unlinked and otherwise unmarked; the dial's mark legible at a
  phone's width and clear of the hand, and No 0's mark clear of the
  hand-off's head beside it; and a chord in the map's grid of faces,
  which at a phone's width is three cells across, wrapping inside its
  cell.
- [ ] **Step 4: Fix what the look asks,** in `72-chord.css` or the
  mark's radius in `dial.rs`, each as its own commit with `bin/check`
  passing; then shoot again.

#### Task 7.2: the load

**Covers:** 2

**Files:** none in the repository.

- [ ] **Step 1: Serve each rendering** on loopback (`python3 -m http.server`
  in the rendered directory, or `site preview --port <n>` in the scratch
  copy), and measure:

  ```sh
  node tools/frames/measure-faces.mjs http://127.0.0.1:<port>/ phone
  node tools/frames/measure-faces.mjs http://127.0.0.1:<port>/ wide
  node tools/frames/measure-faces.mjs http://127.0.0.1:<port>/entries/9-unison/ phone
  node tools/frames/measure-faces.mjs http://127.0.0.1:<port>/entries/9-unison/ wide
  ```

  once for `target/check-a`, `bin/check`'s rendering of the branch,
  where No 9 holds one face, and once for the scratch copy of Task 7.1,
  where it holds two. Both are served from loopback, so the two are
  measured alike.
- [ ] **Step 2: Note the eight figures on the bead.** A chord adds
  wells, and a face's tree is fetched once however many wells draw it;
  if the home page's last face draws more than a tenth later than
  before, say so to the liaison before opening the patch.

#### Task 7.3: open the patch, and hold it

**Covers:** 3

**Files:** none.

- [ ] **Step 1: Rebase onto `rad/main` once more,** run `bin/check`, and
  push the branch with a lease.
- [ ] **Step 2: Open the patch,** by the radicle skill, from the
  branch's head onto `rad/main`'s head. Its title: "Let a station of the
  Wheel hold its faces as a chord". Its description, one paragraph to an
  option: what the change does; that it is held unmerged until
  2 December 2026 and merges once, with Perfusion's entry; the links the
  three terms make and unmake, from Task 5.2; and the list of Task 5.3.
  Set the two commits first and prove them set, since an empty source in
  a refspec deletes its target; and in zsh brace each variable:

  ```sh
  head=$(git rev-parse wheel-chords) && base=$(git rev-parse rad/main)
  test -n "${head}" && test -n "${base}"
  git push -o no-sync -o "patch.base=${base}" -o "patch.message=${title}" \
    -o "patch.message=${paragraph}" rad "${head}:refs/patches"
  ```
- [ ] **Step 3: Do not merge it.** Note the patch's id on the bead, and
  mail the liaison and the Mayor (`--notify`) that the site work is
  ready and held.

## The deploy

The deploy is the hand's, after Part 7, and it is these steps in this
order. Until step 4 nothing here touches `main`.

1. **Ready.** The patch of Task 7.3 is open on the branch's head, with
   `bin/check` passing there. The review of the patch happens now.
2. **Perfusion's entry joins the branch.** The entry routine
   (`docs/new-entry.md`) drafts Perfusion's entry on a branch made from
   `wheel-chords`: `faces/perfusion/`, `entries/9-perfusion/`, Vyāna's
   `faces = ["unison", "perfusion"]`, and its prayer's line after
   Unison's. When it is ready, with `bin/check` passing, it is merged
   onto `wheel-chords` by fast-forward, and the patch takes the new head
   as a new revision (`weforge-forge propose --id`, by the radicle
   skill). If `main` has moved, rebase the branch first.
3. **The last look.** On the branch's head, `target/bin/site check`, then
   `target/bin/site render --preview --out target/last` and read:
   `/entries/9-perfusion/` and `/entries/9-unison/` each show the chord,
   Unison first; `/wheel/hub/#vyana` shows both faces; the door's face
   is Perfusion; `feed.xml` opens with Perfusion; the dial's hand is on
   No 10 and No 9 bears the chord's mark. Then compare Unison's item in
   `target/last/feed.xml` with the live one
   (`curl -s https://escapewheel.org/feed.xml`): its `<id>`, its
   `<published>`, and its `<updated>` are the same, and its content
   differs, if at all, only by term links the glossary has since made or
   unmade. Any other difference stops the deploy: tell the liaison what
   differs and wait.
4. **`main` advances once.** On 2 December 2026, at the liaison's word
   that the day has come. First `git fetch rad`: if `rad/main` has moved
   since step 2, rebase the branch onto it, run `bin/check`, publish the
   new head to the patch, and take step 3 again. Then merge as the
   radicle skill's "Merge a patch" gives it, by fast-forwarding `main`
   to the patch's head, with the commit set and proven set first:

   ```sh
   head=$(git rev-parse wheel-chords)
   test -n "${head}" && git merge-base --is-ancestor rad/main "${head}"
   git push -o no-sync rad "${head}:refs/heads/main"
   rad sync --announce --replicas 1
   ```

   Never write that refspec with a variable that may be empty: a push of
   `:refs/heads/main` deletes `main`. Confirm with
   `rad patch show <patch> -v` that the patch is merged.
5. **One publish.** From a clean checkout of the seed's canonical
   `main`, as `docs/site.md` gives it:
   `sh tools/build-tool.sh site && target/bin/site publish`.
6. **Live.** Confirm on `https://escapewheel.org/` what step 3 read, and
   mail the liaison and the Mayor (`--notify`) what is live, with the
   merged commit.
7. **After.** The entry routine retires Perfusion's draft, by its step
   8. The rewordings of Task 5.3 wait for the operator's word and ride
   on a later patch.

If the site work is not ready on the day, none of steps 4 to 6 is taken,
and Perfusion's entry stays on the branch with it.

## Notes for the Mayor

- **Not a convoy.** Every part is built by one hand on the branch
  `wheel-chords` and merged once. If the parts' beads are derived from
  this plan, none is slung to a convoy that merges to `main`.
- **One chain.** The tasks run in the order written. Task 2.3 waits on
  the door's rule and Tasks 5.2 and 5.3 on the glossary's once-over;
  each says what the hand does while it waits.
- **Perfusion's entry** is the entry routine's, and its hand makes its
  branch from `wheel-chords`, not from `main`. That hand's charge should
  say so, and should name step 2 of the deploy.
- **The day's word.** Step 4 of the deploy is taken at the liaison's
  word and no earlier.
- **What the build needs from the Mayor:** the three prerequisites on
  `main`; and no publish of `main` by any session between step 4 and
  step 5 other than the deploy's own.
