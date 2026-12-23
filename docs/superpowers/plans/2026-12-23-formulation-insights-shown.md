# What a formulation finds out reaches the reader: implementation plan

Date: 2026-12-23

Slug: `formulation-insights-shown`

**Spec:** [`docs/superpowers/specs/2026-12-23-formulation-insights-shown-design.md`](../specs/2026-12-23-formulation-insights-shown-design.md),
approved on 2026-12-23. "Section" below means a section of it.

> **For agentic workers:** work task by task with
> superpowers:subagent-driven-development or superpowers:executing-plans.
> Steps use checkbox (`- [ ]`) syntax. This plan and the spec are enough to
> build from. You need no private file until part 5.

**Goal:** a reader on the page of a station, or at a pass, meets what
formulating the workings there has shown, sees what each insight rests on, and
can tell an untested one from one a later casting has borne out.

**Architecture:** one TOML file under `site/insights/` for each insight. The
site tool reads it, works out its home and its standing, holds it to its
rules in `site check`, and tells it once on the page of its home, in HTML and
in the Markdown twin. Two functions read the Map's layout and nothing else
does, so the change holds on today's map and on wheel-architecture's. A
routine, `docs/insights.md`, carries insights from the private captures to
the records.

**Tools:** Rust, Serde TOML, and pulldown-cmark in `tools/site`; component CSS;
a POSIX shell script over Python 3's standard library. No new dependency.

## Order and proof

25 tasks. The full check, `bin/check`, runs once for each merge, on the head
that is merged. Every other proof is the small one named here. A document's
small check holds its form; that it says what it should is read, as its task
says.

| Task | Waits for | The smallest check that proves it |
| --- | --- | --- |
| **Patch A: the record, the page, and the routine** | | `bin/check` at the merge |
| 1.1 Share two helpers | nothing | `cargo test -p site --lib` |
| 1.2 Read a record, work out its standing | 1.1 | `cargo test -p site --lib insight` |
| 1.3 Work out its home | 1.2 | `cargo test -p site --test insights` |
| 1.4 Hold a record to its form | 1.3 | `cargo test -p site --lib --test insights` |
| 1.5 Hold it to its castings and its bound | 1.4 | `cargo test -p site --test insights` |
| 1.6 The voice and the library's citations read it | 1.5 | `cargo test -p site --test insights` |
| 2.1 Tell it on its page | 1.6 | `cargo test -p site --test insights --test render` |
| 2.2 Its design | 2.1 | a look at the specimen page |
| 3.1 The overlap script | nothing | `sh tools/test/test-check-insight-crossing.sh` |
| 3.2 The records of architecture | nothing | `sh tools/test/test-adr-index.sh` |
| 3.3 The routine and the reference | nothing to write it; its last step waits for 2.1 and 3.2, and it lands with patch A | `python3 craft/bin/check`, and a reading against `insight.rs` |
| **Patch B: the capture's form** | | `bin/check` at the merge |
| 4.1 The closing skill's four lines | nothing | `python3 craft/bin/check` |
| **One line, carried by the next patch of part 5** | | that patch's `bin/check` |
| 3.4 The claims' rules point to the comparison | patch A, and **metadata-emergence's merge** | a reading of the line in its place |
| **The carry-over: one patch and one publish each** | | `bin/check` at each merge |
| 5.1 Prāṇa, from the approved wording | patch A published | `target/bin/site check` |
| 5.2 to 5.11 The other ten stations | 5.1 live | `target/bin/site check` |
| **With wheel-architecture** | | that change's own checks |
| 6.1 Carry the reading of the Map to its new layout | whichever of the two changes lands second | `cargo test -p site --test insights` |

**What can start the hour this plan is approved:** 1.1, 3.1, 3.2, 3.3, and
4.1. The rest of patch A follows 1.1 in one session with no wait on anything
outside it. Tasks 3.1 to 3.3 touch no file that 1.1 to 2.2 touch, so a second
session can write them beside the first, on a branch of its own that is
joined to patch A's.

**Merging.** Patches A and B each change a file under `craft/`, so each merges
outside the circle's hours, which the Mayor keeps. Either may merge alone, and
then each has its own full check. When both are ready together, stack B on A
as one head, run the full check once on that head, and merge that head.

### Beside metadata-emergence

Only task 3.4 uses that change's records, and only it waits. The second
reader's eleventh question (task 3.3) compares a record with the claims beside
it and holds where there are none.

If it lands before patch A, two of patch A's blocks meet it at an import.
`git apply --3way` leaves a conflict in each; keep that change's line and add
this one's below it:

- task 1.3, `tools/site/src/check.rs`:

  ```rust
  use crate::glossary::{self, Lenses};
  use crate::insight::{self, Insights};
  ```

- task 1.6, `tools/site/src/destination.rs`:

  ```rust
  use crate::glossary::{LINEAGES, Lenses};
  use crate::insight::Insights;
  ```

### Beside wheel-architecture

That change moves the entries' folders and the Map's layout. These tasks touch
what it moves:

| Task | What it reads of the old layout |
| --- | --- |
| 1.3 | A station's key and its pass, in `stands` and `domain_anchors` of `insight.rs`, and the test's made-up Map |
| 2.1 | The places in `render.rs` where a page takes its section |
| 3.3 | `docs/site.md` and the README, whose text that change also edits |
| 6.1 | All of it, once |

Every other task reads nothing it moves. A record names faces by directory
and stations by key, and holds no path and no number, so **the move changes no
word, face, or station of a record of part 5**, in whichever order the two
land. A record's `scope` or its home can need settling, which task 6.1 does.

The rule that keeps either change from doing the other's work twice: neither
waits, and **whichever lands second does task 6.1**, which holds the finished
code. Patch A is the smaller, so it goes first where both are ready. Nobody
writes for the new layout before then. No pass of part 5 merges or publishes
while that change's cutover holds the site's writers.

## How to apply a block

Each change stands below as a diff, tests apart from code, in a block with a
name. Read it, then apply it from the repository's root:

```sh
plan=docs/superpowers/plans/2026-12-23-formulation-insights-shown.md
block() { awk -v n="$1" '$0 == "<!-- block " n " -->" { on = 1; next } on && /^````diff$/ { p = 1; next } p && /^````$/ { exit } p' "$plan"; }
block 1.1a | git apply --3way
```

`git apply --3way` also stages the change. Blocks are applied in the order of
their tasks. Where `main` has moved and a hunk conflicts, the text round it
says what the hunk is for; settle it and keep the tests as they are.

`cargo` is the toolchain `rust-toolchain.toml` pins, or whatever stands in for
it on the host. A commit's subject is one sentence with no prefix, and
neither a commit nor a patch carries an attribution line or an identifier of
a work store.

**How these blocks were tested.** On 2026-12-23 each task's commit was built
from `main` at `b8a32f1e` and passed the format check, clippy, and the check
named above, and each task's tests were seen to fail without its code. The
whole `site` suite passed with all of patch A on today's map, and again with
task 6.1 on wheel-architecture's. It passed too with patches A and B on
metadata-emergence's branch at `b72abe5f`. A render of the site with no record is byte for byte the same
with the new tool as with the old.
The approved specimen's records pass `site check`, and the pages drawn from
them hold its words. The full `bin/check` was not run; patch A's merge runs
it.

## Planning decisions of 2026-12-23

What the spec leaves to the plan (its sections 13 and 15), and what building
it settled. Those marked ★ read the spec one way where another was possible.

- **The ADR's number.** The last record on `main` is 0046, so this one is
  written as 0047. Before the merge, take the next number free on `main`
  and on every open patch. If it is not 0047, change it in the file's name and
  its heading, in the README's row, in ADR 0013's paragraph, and in
  `docs/site.md` and `docs/insights.md`.
- **One seam, and it lands before the new map.** `stands` turns the Map into
  a list of stations, each with its key, pass, and page. `domain_anchors`
  lists what a domain's page already anchors. The home, the checks, and the
  tests read those and never the layout (library record, 1 and 2). Nothing
  else is made abstract: the hooks in `render.rs` call the pages as they
  stand.
- **The Wheel's page has a place** (the claim section 13 left unverified). The
  section stands last on `/wheel/`, after the map, the links to the indexes,
  and the faces apart, in the page and in its twin.
- **On a domain's page** the section follows the telling, the seeds, and the
  layers, and stands directly before the passes and their index. In a pass it
  follows the pass's stations.
- **The fixed strings live in the tool,** as `LEAD` and `BEYOND` in
  `insight.rs`, beside the labels and standing lines, since they are the same
  on every page and no copy file is a page's own. The voice's check reads
  them.
- ★ **The fixed line shows only over an insight that stands or a pointer to
  one.** A home that holds only lines that did not hold goes from its heading
  to them, since the line says that each statement gives its test.
- ★ **The order within a home** is the day the insight was raised on the site,
  and then its id. Section 3.5 asks for the order they entered the site, and
  two records of one day have none. An `on` is a true day and is not chosen
  to sort.
- ★ **A sentence is read for, not counted.** Section 3.2 asks for one sentence
  in a `statement` and a `test`, and a `set-aside`'s text is one too. The
  check holds the lengths and the one paragraph, and the second reader holds
  the sentence. Wording the operator has approved stands as approved, however
  many sentences a test of it has.
- **`scope`.** One equal to the derived home is allowed. A narrower one is
  refused, and so is `pass` where the stations stand in no pass.
- **A pointer** is shown for an insight that stands. One that did not hold is
  told at its home alone, since no page asserts it.
- **After several rewordings** the standing line names the last casting only.
- **Which casting may bear an insight out.** Only one formulated after the
  present words (section 3.2). The file's order is the history's, so a casting
  that any earlier event names is refused, and so is one cast before such a
  casting at the same station. That holds the spec's three refusals and one
  it implies: a casting that bore the old words out cannot bear the new ones.
  That it is not in `rests` is held for the events after the last rewording,
  since `rests` belongs to the present words. What the Map cannot show, the
  order of two castings at different stations, is the second reader's.
- **A `set-aside` in a wear** links the Field notes after its sentence: "Gone
  against in the wear of Lantern." Section 3.6 lets a wear that bears on an
  insight be told only by such a link.
- **Numbers refused in a text:** `№`, `#` before a digit, and "pass" before a
  numeral. "No. 34" in a citation stands. Links to `/wheel/` or `/entries/`
  and bare fragments are refused too, since the tool makes those from the
  names, and a typed one breaks when the Map moves. So is a relative link.
- **An id holds no digit,** which is the surest way to hold no number of a
  station, and does not begin with `foot-`, which the footer's anchors do.
- **A text an insight cites.** The library's report of who cites a
  text lists an insight as it lists an essay.
- **What the craft reads.** A domain's twin gains one section in its passes and
  loses nothing the craft reads to orient a formulation, so no craft reader
  changes.
- **How a pass is opened.** The live notice names it as due. The liaison
  hands it to the Mayor, who opens it as any piece of work, with a charge
  that names `docs/insights.md` and the casting. No sweep starts one.
- **The ledger** is as section 3.7 gives it, with a note after `#`. For a
  `shown` line the note is the event the insight gave the record and its day,
  so that the next pass can tell work that landed from work that did not,
  even where the record was there before. Ledgers are pushed at one moment,
  just before the merge, and passes land one at a time. A record may take in
  a raw insight from another station's capture; the rest of that capture
  waits for its own station's pass.
- **An unapproved wording is rendered to the scratch directory** and never by
  `site preview`, which serves the tailnet.

## The files

| File | What it is responsible for |
| --- | --- |
| `tools/site/src/insight.rs` (new) | The record, its standing, its home, and every refusal |
| `tools/site/src/insight_page.rs` (new) | The section, one writer for the page and the twin |
| `tools/site/src/{check,render,destination,library,markdown,lib}.rs` | The calls that put both to work |
| `tools/site/tests/insights.rs` (new) | The rules and the pages, over a made-up Wheel |
| `design/components/71-insights.css` (new), `design/specimen/specimen.html`, `design/README.md` | The section's setting |
| `tools/check-insight-crossing.sh`, `tools/test/test-check-insight-crossing.sh` (new), `bin/check` | The overlap script and its test |
| `docs/insights.md` (new), `docs/new-entry.md`, `docs/site.md`, `README.md`, `craft/glossary/glossary-pass/SKILL.md` | The routine, its triggers, and the reference |
| `docs/adr/0047-…md` (new), `docs/adr/0013-…md` | The decision and the exception it makes |
| `craft/skills/circle-closing/SKILL.md`, `craft/docs/workflows.md` | The capture's form |

## Where the spec's rules are built

| Section | Rule | Task |
| --- | --- | --- |
| 3.2 | The file, its keys, its lengths, the four events, their shape and order | 1.2, 1.4 |
| 3.3 | A key resolves across every domain; one that two stations answer to is refused | 1.3 |
| 3.4 | The home, `scope`, a home with no page refused | 1.3 |
| 3.4 | Told once, pointed to elsewhere; a station with no page shows nothing | 2.1 |
| 3.4 | When the Map moves | 3.3, 6.1 |
| 3.5 | The section, its order, the standing and its lines, lines not held | 1.2, 2.1 |
| 3.6 | Faces published; who may bear out; a wear needs Field notes | 1.5 |
| 3.6 | No number; lengths; what a `set-aside` leaves | 1.4 |
| 3.6 | The id collides with no anchor of its page | 1.3 |
| 3.6 | The voice, the citations | 1.6 |
| 3.6 | Glossary state, anchors in both forms, search, and what does not move | 2.1 |
| 3.6 | The glossary pass's searches; what is held by reading | 3.3 |
| 3.7 | The routine, its triggers, the ledger, who records an event | 3.3 |
| 3.7 | The overlap script | 3.1 |
| 3.8 | The bounds | 1.5; how a full home is settled, 3.3 |
| 3.9 | An insight beside a claim | 3.3, 3.4 |
| 3.10 | The carry-over | 5.1 to 5.11 |
| 4 | The tests | with each task; the `[[pass]]` fixture, 6.1 |
| 5 | The records and the documents | 3.2, 3.3 |
| 6, part 4 | The capture's form | 4.1 |
| 7 | Completion | "When the change is complete", at the end |

## Library

The need was how to build a change on a model that is itself about to be
replaced by a change in flight, at the least rework for either. The library
was read, and the record holds the two passages the seam rests on (library
record, 1 and 2):
`pentaxis93-library: citations/escapewheel.org/2026-12-23-formulation-insights-shown.md`.
The spec's own reading, in its section 11, answers the rest. The record lists
no corrections.

## Patch A

### Part 1: the record and its checks

#### Task 1.1: Share two helpers

**Files:** modify `tools/site/src/render.rs`, `tools/site/src/markdown.rs`; test
in `markdown.rs`.

**Gives later tasks:** `render::heading_ids(text: &str) -> Vec<String>`, the ids
a page gives a text's headings; `markdown::escaped(line: &str) -> String`, a
plain line as Markdown that shows the same characters;
`markdown::shown_words(text: &str) -> String`, the words a Markdown text
shows, its blocks apart; `markdown::one_paragraph(text: &str) -> bool`, false
where the text also defines a link.

`heading_ids` is cut out of `headings_anchored`, and `escaped` out of
`station_md`. Neither page changes.

- [ ] **Step 1: Write the test.**

<!-- block 1.1a -->
````diff
diff --git a/tools/site/src/markdown.rs b/tools/site/src/markdown.rs
index 2744912470b69a0ed2a962b854531b6fd97cb775..d7effa49a43dff1b8e3e19136734da46eeab7c17 100644
--- a/tools/site/src/markdown.rs
+++ b/tools/site/src/markdown.rs
@@ -664,6 +664,28 @@ mod tests {
         }
     }

+    #[test]
+    fn a_texts_words_are_read_without_its_markup() {
+        assert_eq!(escaped("#1 A *made* [name]"), "#1 A \\*made\\* \\[name\\]");
+        assert_eq!(shown_words("One\n\n```\ntwo\n```").trim(), "One two");
+        assert_eq!(
+            shown_words("It *is* [so](https://example.org/),\nin `two`.\n\n- And three.\n")
+                .split_whitespace()
+                .collect::<Vec<_>>(),
+            ["It", "is", "so,", "in", "two.", "And", "three."]
+        );
+        for (text, one) in [
+            ("One line\nand its *turn*.", true),
+            ("One.\n\nTwo.", false),
+            ("- One.", false),
+            ("# One", false),
+            ("It is [so][a].\n\n[a]: https://example.org/", false),
+            ("", false),
+        ] {
+            assert_eq!(one_paragraph(text), one, "{text}");
+        }
+    }
+
     #[test]
     fn text_renders() {
         assert_eq!(
````

- [ ] **Step 2: See it fail.** `cargo test -p site --lib` does not compile:
  the helpers named in the test do not exist.
- [ ] **Step 3: Write the helpers.**

<!-- block 1.1b -->
````diff
diff --git a/tools/site/src/markdown.rs b/tools/site/src/markdown.rs
index d7effa49a43dff1b8e3e19136734da46eeab7c17..7a1d304da3d4e66cb212ce9ab2409079988df445 100644
--- a/tools/site/src/markdown.rs
+++ b/tools/site/src/markdown.rs
@@ -481,6 +481,56 @@ pub fn destinations(text: &str) -> Vec<String> {
         .collect()
 }

+/// Plain words as Markdown that shows them as they are.
+#[must_use]
+pub fn escaped(words: &str) -> String {
+    let mut out = String::with_capacity(words.len());
+    for c in words.chars() {
+        if matches!(
+            c,
+            '\\' | '[' | ']' | '*' | '_' | '`' | '<' | '>' | '&' | '~'
+        ) {
+            out.push('\\');
+        }
+        out.push(c);
+    }
+    out
+}
+
+/// The words `text` shows a reader, its markup and its links' targets left
+/// out, with a space between its blocks and its lines.
+#[must_use]
+pub fn shown_words(text: &str) -> String {
+    let mut out = String::new();
+    for event in Parser::new_ext(text, Options::empty()) {
+        match event {
+            Event::Text(t) | Event::Code(t) => out.push_str(&t),
+            Event::Start(Tag::Emphasis | Tag::Strong | Tag::Link { .. }) => {}
+            Event::SoftBreak | Event::HardBreak | Event::Start(_) => out.push(' '),
+            _ => {}
+        }
+    }
+    out
+}
+
+/// Whether `text` is one paragraph and nothing else, no link's definition
+/// among it, so that it can stand on one line.
+#[must_use]
+pub fn one_paragraph(text: &str) -> bool {
+    let parser = Parser::new_ext(text, Options::empty());
+    if parser.reference_definitions().iter().next().is_some() {
+        return false;
+    }
+    let events: Vec<_> = parser.collect();
+    let ends = events
+        .iter()
+        .filter(|e| matches!(e, Event::End(TagEnd::Paragraph)))
+        .count();
+    ends == 1
+        && matches!(events.first(), Some(Event::Start(Tag::Paragraph)))
+        && matches!(events.last(), Some(Event::End(TagEnd::Paragraph)))
+}
+
 /// The options a library's reading text is parsed under: the one place a
 /// heading carries its address, as `## IV {#iv}`. Every other text is parsed
 /// with none.
diff --git a/tools/site/src/render.rs b/tools/site/src/render.rs
index fe2eec376f4dcbfd8ed671e4cd25852710fc52e3..d68a8995b60ecc52994096b55b2a822602b5a361 100644
--- a/tools/site/src/render.rs
+++ b/tools/site/src/render.rs
@@ -2121,17 +2121,11 @@ fn philosophy_page(copy: &str, links: &Links, mark: &str) -> Result<String, Stri
     ))
 }

-/// `html`, rendered from the Markdown `text`, with each `<h2>` and `<h3>`
-/// given an id made from its words, so that a link can land on a section of
-/// the Method or Philosophy page. Lowercase the words and turn each run of
-/// characters other than letters and digits into one hyphen. The welcome's
-/// "practical magic" thus links to `Magic as technique` at
-/// `#magic-as-technique`. An id that the page's `main` or an earlier heading
-/// has taken takes a number after it, so that each heading's id is its own,
-/// and a heading with no letter or digit is a `section`.
-fn headings_anchored(html: &str, text: &str) -> String {
+/// The ids of `text`'s level-2 and level-3 headings, in order, as a page
+/// that anchors them gives them: no two alike, and none the page's own.
+pub(crate) fn heading_ids(text: &str) -> Vec<String> {
     let mut taken: BTreeSet<String> = BTreeSet::from(["main".to_owned()]);
-    let mut ids = markdown::headings(text)
+    markdown::headings(text)
         .into_iter()
         .filter(|(level, _)| matches!(level, 2 | 3))
         .map(|(_, words)| {
@@ -2154,8 +2148,19 @@ fn headings_anchored(html: &str, text: &str) -> String {
             taken.insert(id.clone());
             id
         })
-        .collect::<Vec<_>>()
-        .into_iter();
+        .collect()
+}
+
+/// `html`, rendered from the Markdown `text`, with each `<h2>` and `<h3>`
+/// given an id made from its words, so that a link can land on a section of
+/// the Method or Philosophy page. Lowercase the words and turn each run of
+/// characters other than letters and digits into one hyphen. The welcome's
+/// "practical magic" thus links to `Magic as technique` at
+/// `#magic-as-technique`. An id that the page's `main` or an earlier heading
+/// has taken takes a number after it, so that each heading's id is its own,
+/// and a heading with no letter or digit is a `section`.
+fn headings_anchored(html: &str, text: &str) -> String {
+    let mut ids = heading_ids(text).into_iter();
     let mut out = String::with_capacity(html.len());
     let mut rest = html;
     while let Some(at) = ["<h2>", "<h3>"].iter().filter_map(|o| rest.find(o)).min() {
@@ -3330,18 +3335,7 @@ fn station_index(stations: &StationPages<'_>) -> (String, String) {
 }

 fn station_md(label: &str, path: &str) -> String {
-    let mut out = String::from("[");
-    for c in label.chars() {
-        if matches!(
-            c,
-            '\\' | '[' | ']' | '*' | '_' | '`' | '<' | '>' | '&' | '~'
-        ) {
-            out.push('\\');
-        }
-        out.push(c);
-    }
-    let _ = write!(out, "]({path})");
-    out
+    format!("[{}]({path})", markdown::escaped(label))
 }

 fn station_page(
````

- [ ] **Step 4: See it pass.** `cargo test -p site --lib`: every test passes.
- [ ] **Step 5: Commit.** `git commit -m "Share a heading's ids and a plain line's escapes in the site tool"`

#### Task 1.2: Read a record and work out its standing

**Files:** create `tools/site/src/insight.rs`; modify `tools/site/src/lib.rs`.

**Gives later tasks:** `Record` with `standing()`, `borne()`, `raised()`,
`reworded()`, `set_aside()`, `rests()`, and `texts()`;
`Standing::{Untested, Held, NotHeld}`; `load(root) -> (Vec<(String, Record)>, Vec<String>)`, the records by
id and what could not be read.

The standing is worked out from the events in the file's order. No key of the
file states it, and an unknown key is refused.

- [ ] **Step 1: Write the test.**

<!-- block 1.2a -->
````diff
diff --git a/tools/site/src/insight.rs b/tools/site/src/insight.rs
new file mode 100644
index 0000000000000000000000000000000000000000..172b6b1433dfb8118462dce59c1a6669966406c3
--- /dev/null
+++ b/tools/site/src/insight.rs
@@ -0,0 +1,46 @@
+#[cfg(test)]
+mod tests {
+    #![allow(clippy::unwrap_used)]
+
+    use super::{Record, Standing};
+
+    /// The standing after these events, each `kind face`, all on one day.
+    fn standing(events: &[&str]) -> Standing {
+        let mut toml = "about = [\"alder\"]\n".to_owned();
+        for event in events {
+            let (kind, face) = event.split_once(' ').unwrap();
+            let keys = match kind {
+                "raised" => format!("at = \"{face}\""),
+                "bore-out" => format!("by = \"{face}\"\nhow = \"making\""),
+                "reworded" => format!("after = \"{face}\""),
+                _ if face == "-" => "text = \"It was proposed.\"".to_owned(),
+                _ => format!("by = \"{face}\"\nhow = \"making\"\ntext = \"It was proposed.\""),
+            };
+            toml += &format!("[[event]]\nkind = \"{kind}\"\n{keys}\non = 2027-01-10\n");
+        }
+        toml::from_str::<Record>(&toml).unwrap().standing()
+    }
+
+    #[test]
+    fn a_standing_follows_the_files_order_of_events() {
+        for (events, is) in [
+            (&["raised ember"][..], Standing::Untested),
+            (&["raised ember", "bore-out brine"], Standing::Held),
+            (
+                &["raised ember", "bore-out brine", "reworded brine"],
+                Standing::Untested,
+            ),
+            (
+                &["raised ember", "reworded brine", "bore-out copper"],
+                Standing::Held,
+            ),
+            (&["raised ember", "set-aside -"], Standing::NotHeld),
+            (
+                &["raised ember", "bore-out brine", "set-aside copper"],
+                Standing::NotHeld,
+            ),
+        ] {
+            assert_eq!(standing(events), is, "{events:?}");
+        }
+    }
+}
diff --git a/tools/site/src/lib.rs b/tools/site/src/lib.rs
index d7b301df19df502a695c23fba393c18ca7481b45..bd962b84b68d2b73f53b33b9380d463f228c6a21 100644
--- a/tools/site/src/lib.rs
+++ b/tools/site/src/lib.rs
@@ -9,6 +9,7 @@ mod door;
 pub mod git;
 pub mod glossary;
 pub mod html;
+pub mod insight;
 pub mod library;
 pub mod links;
 pub mod markdown;
````

- [ ] **Step 2: See it fail.** `cargo test -p site --lib insight` does not
  compile: there is no `Record` and no `Standing`.
- [ ] **Step 3: Write the reader.**

<!-- block 1.2b -->
````diff
diff --git a/tools/site/src/insight.rs b/tools/site/src/insight.rs
index 172b6b1433dfb8118462dce59c1a6669966406c3..61d3f9b6f9a544d74b22ce7dfd7788c4bfa93c16 100644
--- a/tools/site/src/insight.rs
+++ b/tools/site/src/insight.rs
@@ -1,3 +1,193 @@
+//! The insights of the Wheel's workings: what formulating them has shown of
+//! the Wheel's structure, one file each in `site/insights/`. A record names
+//! the stations it is about and the castings it rests on. Its home on the
+//! site and its standing are worked out here and typed nowhere.
+
+use std::fs;
+use std::path::Path;
+
+use serde::Deserialize;
+
+use crate::source;
+
+/// Where the records are kept.
+pub const DIR: &str = "site/insights";
+
+/// One insight, as its file gives it.
+#[derive(Debug, Clone, Deserialize)]
+#[serde(deny_unknown_fields)]
+pub struct Record {
+    /// The stations it is about, each by its key.
+    pub about: Vec<String>,
+    /// A home wider than `about` gives.
+    pub scope: Option<Scope>,
+    /// The conclusion, as one plain sentence.
+    pub statement: Option<String>,
+    /// The evidence, in Markdown.
+    pub text: Option<String>,
+    /// The castings the present wording rests on, each by its face.
+    pub rests: Option<Vec<String>>,
+    /// What a later casting would have to show to go against it.
+    pub test: Option<String>,
+    /// Its history, in the file's order.
+    #[serde(default, rename = "event")]
+    pub events: Vec<Event>,
+}
+
+#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
+#[serde(rename_all = "kebab-case")]
+pub enum Scope {
+    Pass,
+    Domain,
+    Wheel,
+}
+
+#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
+#[serde(rename_all = "kebab-case")]
+pub enum Kind {
+    Raised,
+    BoreOut,
+    Reworded,
+    SetAside,
+}
+
+#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
+#[serde(rename_all = "kebab-case")]
+pub enum How {
+    Making,
+    Wear,
+}
+
+/// One event of an insight's history. Which keys it holds follows its kind.
+#[derive(Debug, Clone, Deserialize)]
+#[serde(deny_unknown_fields)]
+pub struct Event {
+    pub kind: Kind,
+    /// The day it entered the site. It orders no event of its record.
+    pub on: toml::value::Datetime,
+    pub at: Option<String>,
+    pub by: Option<String>,
+    pub how: Option<How>,
+    pub after: Option<String>,
+    pub text: Option<String>,
+}
+
+/// How an insight stands, worked out from its events.
+#[derive(Debug, Clone, Copy, PartialEq, Eq)]
+pub enum Standing {
+    Untested,
+    Held,
+    NotHeld,
+}
+
+impl Record {
+    /// A `set-aside` ends it. Otherwise a casting that bore out the present
+    /// wording makes it held, and with none it is untested.
+    #[must_use]
+    pub fn standing(&self) -> Standing {
+        if self.set_aside().is_some() {
+            Standing::NotHeld
+        } else if self.borne().next().is_some() {
+            Standing::Held
+        } else {
+            Standing::Untested
+        }
+    }
+
+    #[must_use]
+    pub fn rests(&self) -> &[String] {
+        self.rests.as_deref().unwrap_or_default()
+    }
+
+    /// The events since the present wording was written.
+    fn since(&self) -> &[Event] {
+        let from = self
+            .events
+            .iter()
+            .rposition(|e| matches!(e.kind, Kind::Raised | Kind::Reworded))
+            .map_or(0, |i| i + 1);
+        &self.events[from..]
+    }
+
+    /// The castings that bore out the present wording, in the file's order.
+    pub fn borne(&self) -> impl Iterator<Item = &Event> {
+        self.since().iter().filter(|e| e.kind == Kind::BoreOut)
+    }
+
+    #[must_use]
+    pub fn raised(&self) -> Option<&str> {
+        self.events
+            .iter()
+            .find(|e| e.kind == Kind::Raised)
+            .and_then(|e| e.at.as_deref())
+    }
+
+    /// The casting its words were last changed after.
+    #[must_use]
+    pub fn reworded(&self) -> Option<&str> {
+        self.events
+            .iter()
+            .rfind(|e| e.kind == Kind::Reworded)
+            .and_then(|e| e.after.as_deref())
+    }
+
+    #[must_use]
+    pub fn set_aside(&self) -> Option<&Event> {
+        self.events.iter().find(|e| e.kind == Kind::SetAside)
+    }
+
+    /// Its four texts, each with its name, its words, and whether they are
+    /// Markdown.
+    pub fn texts(&self) -> impl Iterator<Item = (&'static str, &str, bool)> {
+        [
+            ("statement", self.statement.as_deref(), false),
+            ("text", self.text.as_deref(), true),
+            ("test", self.test.as_deref(), true),
+            (
+                "set-aside",
+                self.set_aside().and_then(|e| e.text.as_deref()),
+                true,
+            ),
+        ]
+        .into_iter()
+        .filter_map(|(field, words, markdown)| Some((field, words?, markdown)))
+    }
+}
+
+/// Reads every record in `site/insights/`, each with its id, and the
+/// problems of the files that cannot be read. A tree with none has none.
+#[must_use]
+pub fn load(root: &Path) -> (Vec<(String, Record)>, Vec<String>) {
+    let mut records = Vec::new();
+    let mut problems = Vec::new();
+    let files = match source::listing(&root.join(DIR)) {
+        Ok(files) => files,
+        Err(e) => return (records, vec![e]),
+    };
+    for (name, path) in files {
+        let at = format!("{DIR}/{name}");
+        let Some(id) = name.strip_suffix(".toml").filter(|id| id_plain(id)) else {
+            problems.push(format!(
+                "{at}: an insight is one file, <id>.toml, its id lower-case words joined by hyphens, with no digit"
+            ));
+            continue;
+        };
+        match fs::read_to_string(&path)
+            .map_err(|e| e.to_string())
+            .and_then(|t| toml::from_str(&t).map_err(|e| source::one_line(&e.to_string())))
+        {
+            Ok(record) => records.push((id.to_owned(), record)),
+            Err(e) => problems.push(format!("{at}: {e}")),
+        }
+    }
+    (records, problems)
+}
+
+fn id_plain(id: &str) -> bool {
+    id.split('-')
+        .all(|word| !word.is_empty() && word.bytes().all(|b| b.is_ascii_lowercase()))
+}
+
 #[cfg(test)]
 mod tests {
     #![allow(clippy::unwrap_used)]
````

- [ ] **Step 4: See it pass.** `cargo test -p site --lib insight`: one test
  passes.
- [ ] **Step 5: Commit.** `git commit -m "Read an insight's record and work out its standing"`

#### Task 1.3: Work out an insight's home

**Files:** modify `tools/site/src/insight.rs`, `tools/site/src/check.rs`; create
`tools/site/tests/insights.rs`.

**Gives later tasks:** `Home::{Station(key), Pass { domain, pass },
Domain(slug), Wheel}`; `Insights` with `iter()`; `check::Checked.insights`;
`insight::check(...) -> (Insights, Vec<String>)`, whose arguments grow in tasks
1.4 and 1.5.

**This task reads the Map's layout.** `stands` and `domain_anchors` are the
only functions that may. The test's made-up Wheel has a Hub with an apex and
one pass, a second domain whose stations stand in no pass, and one station
with no account. The tests write each address by station key and face, and
`today` in the test file turns it into today's numbered address, so that task
6.1 only deletes that function.

- [ ] **Step 1: Write the tests.**

<!-- block 1.3a -->
````diff
diff --git a/tools/site/tests/insights.rs b/tools/site/tests/insights.rs
new file mode 100644
index 0000000000000000000000000000000000000000..f740684d4cd9b5e1dfc18679d438309b81a51bab
--- /dev/null
+++ b/tools/site/tests/insights.rs
@@ -0,0 +1,301 @@
+//! The insights of the Wheel's workings, from their records to the pages
+//! that show them. Every station, face and insight here is made up.
+#![allow(clippy::unwrap_used)]
+
+mod common;
+
+use std::fs;
+use std::path::Path;
+
+use common::{change, site, unkept_entry, write};
+use site::check::check;
+use site::insight::Home;
+
+/// The hub: an apex, Alder and Birch; a pass, Cedar and Dogwood, of which
+/// Dogwood has no account and so no page.
+const HUB: &str = r#"label = "The Hub"
+name = "The trees"
+theme = "Made up"
+
+[[set]]
+group = "The apex"
+
+[[set.station]]
+name = "Alder"
+seq = 0
+line = "A made-up line."
+text = """
+Alder stands in water.
+
+## Its roots
+
+They hold the bank.
+"""
+
+[[set.station]]
+name = "Birch"
+seq = 1
+line = "A made-up line."
+text = "Birch comes first after a fire."
+
+[[set]]
+group = "The grove"
+
+[[set.station]]
+name = "Cedar"
+seq = 2
+line = "A made-up line."
+text = "Cedar keeps its scent."
+
+[[set.station]]
+name = "Dogwood"
+seq = 3
+"#;
+
+/// The far domain: Willow and Yew, in no pass.
+const FAR: &str = r#"label = "Quarter I"
+name = "The far bank"
+theme = "Made up"
+
+[[set]]
+
+[[set.station]]
+name = "Willow"
+seq = 4
+line = "A made-up line."
+text = "Willow bends."
+
+[[set.station]]
+name = "Yew"
+seq = 5
+line = "A made-up line."
+text = "Yew outlasts the wall."
+"#;
+
+/// The addresses in `text` as today's map gives them. The tests write each by
+/// the station's key and the face's name.
+fn today(text: &str) -> String {
+    let stations = ["alder", "birch", "cedar", "dogwood", "willow", "yew"];
+    let faces = [
+        ("ember", 0),
+        ("brine", 0),
+        ("lantern", 0),
+        ("copper", 1),
+        ("dune", 2),
+        ("finch", 4),
+    ];
+    let text = (0..)
+        .zip(stations)
+        .fold(text.to_owned(), |text, (seq, key)| {
+            text.replace(
+                &format!("wheel/stations/{key}/"),
+                &format!("wheel/stations/{seq}/"),
+            )
+        });
+    faces.iter().fold(text, |text, (face, seq)| {
+        text.replace(
+            &format!("entries/{face}/"),
+            &format!("entries/{seq}-{face}/"),
+        )
+    })
+}
+
+/// The made-up Wheel, with its faces: Ember, Brine and Lantern at Alder, in
+/// that order, Copper at Birch, Dune at Cedar, and Finch at Willow. Lantern's
+/// entry has Field notes.
+fn wheel() -> tempfile::TempDir {
+    let s = site();
+    let root = s.path();
+    common::parts(root, &[("0-hub", HUB, ""), ("1-far", FAR, "")]);
+    for (n, face, name) in [
+        (0, "ember", "Ember"),
+        (0, "brine", "Brine"),
+        (0, "lantern", "Lantern"),
+        (1, "copper", "Copper"),
+        (2, "dune", "Dune"),
+        (4, "finch", "Finch"),
+    ] {
+        unkept_entry(root, n, face, name);
+    }
+    write(
+        root,
+        &today("entries/lantern/field-notes.md"),
+        "At first sight, it read as a lamp.\n",
+    );
+    s
+}
+
+/// A record about `about`, raised at `at` and resting on it.
+fn record(about: &[&str], at: &str, more: &str) -> String {
+    format!(
+        "about = {about:?}\nstatement = \"A made-up statement of {at}.\"\ntext = \"Its evidence.\"\nrests = [\"{at}\"]\ntest = \"A face that differs would go against it.\"\n{more}\n[[event]]\nkind = \"raised\"\nat = \"{at}\"\non = 2027-01-10\n"
+    )
+}
+
+fn put(root: &Path, id: &str, toml: &str) {
+    write(root, &format!("site/insights/{id}.toml"), toml);
+}
+
+/// What the check finds against the insights.
+fn problems(root: &Path) -> Vec<String> {
+    check(root).err().unwrap_or_default()
+}
+
+/// Holds that the check refuses `toml` with one problem, which holds `says`.
+fn refused(root: &Path, toml: &str, says: &str) {
+    put(root, "shared-line", toml);
+    let found = problems(root);
+    assert!(
+        found.len() == 1 && found[0].starts_with("site/insights") && found[0].contains(says),
+        "expected one problem that holds {says:?}, and found {found:#?}, for:\n{toml}"
+    );
+}
+
+/// The home of a record about `about`, with `more` keys.
+fn home(root: &Path, about: &[&str], more: &str) -> Home {
+    put(root, "shared-line", &record(about, "ember", more));
+    let checked = check(root).map_err(|e| e.join("\n")).unwrap();
+    let insight = checked.insights.iter().next().unwrap();
+    insight.home.clone()
+}
+
+fn pass(name: &str) -> Home {
+    Home::Pass {
+        domain: "hub".to_owned(),
+        pass: name.to_owned(),
+    }
+}
+
+#[test]
+fn an_insights_home_is_the_smallest_unit_that_holds_its_stations() {
+    let s = wheel();
+    assert_eq!(
+        home(s.path(), &["alder"], ""),
+        Home::Station("alder".to_owned())
+    );
+    assert_eq!(home(s.path(), &["alder", "birch"], ""), pass("the-apex"));
+    assert_eq!(home(s.path(), &["cedar", "dogwood"], ""), pass("the-grove"));
+    assert_eq!(
+        home(s.path(), &["alder", "cedar"], ""),
+        Home::Domain("hub".to_owned())
+    );
+    assert_eq!(home(s.path(), &["alder", "willow"], ""), Home::Wheel);
+}
+
+#[test]
+fn stations_in_no_pass_share_their_domain() {
+    let s = wheel();
+    assert_eq!(
+        home(s.path(), &["willow", "yew"], ""),
+        Home::Domain("far".to_owned())
+    );
+}
+
+#[test]
+fn a_scope_widens_a_home_and_never_narrows_it() {
+    let s = wheel();
+    assert_eq!(
+        home(s.path(), &["alder"], "scope = \"pass\""),
+        pass("the-apex")
+    );
+    assert_eq!(
+        home(s.path(), &["alder"], "scope = \"domain\""),
+        Home::Domain("hub".to_owned())
+    );
+    assert_eq!(
+        home(s.path(), &["alder", "birch"], "scope = \"wheel\""),
+        Home::Wheel
+    );
+    assert_eq!(
+        home(s.path(), &["dogwood"], "scope = \"pass\""),
+        pass("the-grove")
+    );
+    refused(
+        s.path(),
+        &record(&["alder", "cedar"], "ember", "scope = \"pass\""),
+        "narrower than the stations",
+    );
+    refused(
+        s.path(),
+        &record(&["willow"], "ember", "scope = \"pass\""),
+        "its station stands in none",
+    );
+}
+
+#[test]
+fn a_record_names_stations_that_the_map_holds_once() {
+    let s = wheel();
+    refused(
+        s.path(),
+        &record(&[], "ember", ""),
+        "about names no station",
+    );
+    refused(
+        s.path(),
+        &record(&["oak"], "ember", ""),
+        "no station answers to oak",
+    );
+    refused(
+        s.path(),
+        &record(&["alder", "alder"], "ember", ""),
+        "names a station twice",
+    );
+    refused(
+        s.path(),
+        &record(&["dogwood"], "ember", ""),
+        "dogwood, which has no page",
+    );
+    change(
+        s.path(),
+        "site/wheel/1-far.toml",
+        "name = \"Yew\"",
+        "name = \"Alder\"",
+    );
+    put(s.path(), "shared-line", &record(&["alder"], "ember", ""));
+    let found = problems(s.path());
+    assert!(
+        found
+            .iter()
+            .any(|p| p.contains("two stations answer to alder")),
+        "{found:#?}"
+    );
+}
+
+#[test]
+fn an_id_is_plain_words_and_its_own_on_its_page() {
+    let s = wheel();
+    for name in [
+        "Shared-line.toml",
+        "pass-2.toml",
+        "shared--line.toml",
+        "notes.md",
+    ] {
+        put(s.path(), "x", "");
+        fs::rename(
+            s.path().join("site/insights/x.toml"),
+            s.path().join("site/insights").join(name),
+        )
+        .unwrap();
+        let found = problems(s.path());
+        assert!(
+            found[0].contains("an insight is one file, <id>.toml"),
+            "{found:#?}"
+        );
+        fs::remove_file(s.path().join("site/insights").join(name)).unwrap();
+    }
+    for (id, about) in [
+        ("main", &["alder"][..]),
+        ("its-roots", &["alder"]),
+        ("the-grove", &["alder", "cedar"]),
+        ("cedar", &["alder", "birch"]),
+        ("foot-map", &["alder"]),
+    ] {
+        put(s.path(), id, &record(about, "ember", ""));
+        let found = problems(s.path());
+        assert!(
+            found.len() == 1 && found[0].contains("its id is another's anchor"),
+            "{id}: {found:#?}"
+        );
+        fs::remove_file(s.path().join(format!("site/insights/{id}.toml"))).unwrap();
+    }
+}
````

- [ ] **Step 2: See them fail.** `cargo test -p site --test insights` does not
  compile: `site::insight::Home` does not exist.
- [ ] **Step 3: Write the home rule and call it from `check`.**

<!-- block 1.3b -->
````diff
diff --git a/tools/site/src/check.rs b/tools/site/src/check.rs
index 99145b3eb5982652df10d77d1786f737b7577db9..4be46f9b9b536953aafc58210140c77728f55bfa 100644
--- a/tools/site/src/check.rs
+++ b/tools/site/src/check.rs
@@ -9,6 +9,7 @@ use pulldown_cmark::{Event, Parser, Tag, TagEnd};
 use crate::destination::{self, Authored, Destinations};
 use crate::door::Welcome;
 use crate::glossary;
+use crate::insight::{self, Insights};
 use crate::library::{self, Library};
 use crate::markdown;
 use crate::render;
@@ -407,6 +408,8 @@ pub struct Checked {
     /// The Wheel's faces that have no station, as written.
     pub apart: Option<Apart>,
     pub philosophy: source::Philosophy,
+    /// What formulating the workings has shown of the Wheel's structure.
+    pub insights: Insights,
     pub destinations: Destinations,
     /// The source texts and their shelves.
     pub library: Library,
@@ -738,6 +741,8 @@ pub fn check(root: &Path) -> Result<Checked, Vec<String>> {
     };
     let (mut library, mut found) = library::load(root, &parts);
     problems.append(&mut found);
+    let (insights, mut found) = insight::check(insight::load(root), &parts, apart.as_ref());
+    problems.append(&mut found);
     let citations = destination::citations(&destination::Shown {
         parts: &parts,
         layers: layers.as_ref(),
@@ -776,6 +781,7 @@ pub fn check(root: &Path) -> Result<Checked, Vec<String>> {
             words,
             apart,
             philosophy,
+            insights,
             destinations: resolved.destinations,
             library,
             welcome,
diff --git a/tools/site/src/insight.rs b/tools/site/src/insight.rs
index 61d3f9b6f9a544d74b22ce7dfd7788c4bfa93c16..4c70f7a7e0e3f1495df87f46d0cbb86a0907133d 100644
--- a/tools/site/src/insight.rs
+++ b/tools/site/src/insight.rs
@@ -3,12 +3,16 @@
 //! the stations it is about and the castings it rests on. Its home on the
 //! site and its standing are worked out here and typed nowhere.

+use std::collections::BTreeSet;
 use std::fs;
 use std::path::Path;

 use serde::Deserialize;

-use crate::source;
+use crate::check::date;
+use crate::destination::{part_path, station_path};
+use crate::render::heading_ids;
+use crate::source::{self, Apart, Part};

 /// Where the records are kept.
 pub const DIR: &str = "site/insights";
@@ -154,6 +158,102 @@ impl Record {
     }
 }

+/// The one place an insight is told in full: the smallest unit of the Map
+/// that holds every station it is about.
+#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
+pub enum Home {
+    /// A station's page, by the station's key.
+    Station(String),
+    /// A pass's section on its domain's page, by both their names in paths.
+    Pass { domain: String, pass: String },
+    /// A domain's page.
+    Domain(String),
+    /// The Wheel's page.
+    Wheel,
+}
+
+impl std::fmt::Display for Home {
+    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
+        match self {
+            Self::Station(key) => write!(f, "the page of {key}"),
+            Self::Pass { domain, pass } => write!(f, "{pass} on the page of {domain}"),
+            Self::Domain(domain) => write!(f, "the page of {domain}"),
+            Self::Wheel => f.write_str("the Wheel's page"),
+        }
+    }
+}
+
+/// One insight, checked, with its home.
+#[derive(Debug, Clone)]
+pub struct Insight {
+    /// Its file's stem, and its anchor on its home's page.
+    pub id: String,
+    pub record: Record,
+    pub home: Home,
+    /// The address of its home's page.
+    pub page: String,
+}
+
+/// Every insight, in the order the site shows them: by the day each was
+/// raised here, and those of one day by their ids.
+#[derive(Debug, Default)]
+pub struct Insights(Vec<Insight>);
+
+impl Insights {
+    pub fn iter(&self) -> impl Iterator<Item = &Insight> {
+        self.0.iter()
+    }
+}
+
+/// One station, as an insight reads the Map.
+struct Stand<'a> {
+    /// The name a record gives it.
+    key: String,
+    part: &'a Part,
+    /// Its pass's anchor on its domain's page, where it stands in a pass.
+    pass: Option<String>,
+    /// Its own page's address, where it has one.
+    page: Option<String>,
+    /// Its account, whose headings are anchors on its page.
+    account: &'a str,
+}
+
+/// Every station of the Map. This and [`domain_anchors`] are all of an
+/// insight that knows how the Wheel's files are laid out.
+fn stands(parts: &[Part]) -> Vec<Stand<'_>> {
+    let mut out = Vec::new();
+    for part in parts {
+        for (group, sets) in part.groups() {
+            for station in sets.into_iter().flat_map(|set| &set.stations) {
+                out.push(Stand {
+                    key: station.anchor(),
+                    part,
+                    pass: group.map(source::anchor),
+                    page: station_path(station),
+                    account: station.text.as_deref().unwrap_or_default(),
+                });
+            }
+        }
+    }
+    out
+}
+
+/// The anchors a domain's page already has.
+fn domain_anchors(part: &Part) -> BTreeSet<String> {
+    let groups = part.groups().into_iter().filter_map(|(group, _)| group);
+    let stations = part.facts.sets.iter().flat_map(|set| &set.stations);
+    groups
+        .map(source::anchor)
+        .chain(stations.map(source::Station::anchor))
+        .chain(
+            part.facts
+                .seeds
+                .iter()
+                .map(|seed| source::anchor(&seed.name)),
+        )
+        .collect()
+}
+
 /// Reads every record in `site/insights/`, each with its id, and the
 /// problems of the files that cannot be read. A tree with none has none.
 #[must_use]
@@ -188,6 +288,128 @@ fn id_plain(id: &str) -> bool {
         .all(|word| !word.is_empty() && word.bytes().all(|b| b.is_ascii_lowercase()))
 }

+/// Holds every record to its rules and gives each its home. An insight is
+/// kept only where it has one, so a problem never hides behind another.
+#[must_use]
+pub fn check(
+    (records, mut problems): (Vec<(String, Record)>, Vec<String>),
+    parts: &[Part],
+    apart: Option<&Apart>,
+) -> (Insights, Vec<String>) {
+    let wheel = Wheel {
+        parts,
+        apart,
+        stands: stands(parts),
+    };
+    let mut kept = Vec::new();
+    for (id, record) in records {
+        let at = format!("{DIR}/{id}.toml");
+        let mut found = Vec::new();
+        match wheel.home(&record) {
+            Ok((home, page)) => {
+                if wheel.anchors(&home).contains(&id) || id.starts_with("foot-") {
+                    found.push(format!("its id is another's anchor on {home}"));
+                }
+                kept.push(Insight {
+                    id,
+                    record,
+                    home,
+                    page,
+                });
+            }
+            Err(e) => found.push(e),
+        }
+        problems.extend(found.into_iter().map(|problem| format!("{at}: {problem}")));
+    }
+    kept.sort_by_cached_key(|i| {
+        let on = i.record.events.first().and_then(|e| date(&e.on));
+        (on, i.id.clone())
+    });
+    (Insights(kept), problems)
+}
+
+/// What a record is checked against.
+struct Wheel<'a> {
+    parts: &'a [Part],
+    apart: Option<&'a Apart>,
+    stands: Vec<Stand<'a>>,
+}
+
+impl Wheel<'_> {
+    /// Its home and the address of its page.
+    fn home(&self, record: &Record) -> Result<(Home, String), String> {
+        let mut of = Vec::new();
+        for key in &record.about {
+            let mut answers = self.stands.iter().filter(|s| s.key == *key);
+            match (answers.next(), answers.next()) {
+                (Some(stand), None) => of.push(stand),
+                (None, _) => return Err(format!("about: no station answers to {key}")),
+                (Some(_), Some(_)) => return Err(format!("about: two stations answer to {key}")),
+            }
+        }
+        let Some(first) = of.first() else {
+            return Err("about names no station".to_owned());
+        };
+        if record.about.iter().collect::<BTreeSet<_>>().len() != of.len() {
+            return Err("about names a station twice".to_owned());
+        }
+        let one_domain = of.iter().all(|s| s.part.slug == first.part.slug);
+        let one_pass = one_domain && of.iter().all(|s| s.pass == first.pass);
+        let least = match (&first.pass, one_domain, one_pass, of.len()) {
+            (_, _, _, 1) => None,
+            (Some(_), _, true, _) => Some(Scope::Pass),
+            (_, true, _, _) => Some(Scope::Domain),
+            _ => Some(Scope::Wheel),
+        };
+        if record.scope == Some(Scope::Pass) && first.pass.is_none() {
+            return Err("scope is pass, and its station stands in none".to_owned());
+        }
+        if record.scope.is_some() && record.scope < least {
+            return Err("scope is narrower than the stations it is about".to_owned());
+        }
+        let domain = first.part.slug.clone();
+        let page = part_path(first.part);
+        Ok(match (record.scope.max(least), &first.pass) {
+            (None, _) => match &first.page {
+                Some(page) => (Home::Station(first.key.clone()), page.clone()),
+                None => return Err(format!("its home is {}, which has no page", first.key)),
+            },
+            (Some(Scope::Pass), Some(pass)) => {
+                let pass = pass.clone();
+                (Home::Pass { domain, pass }, page)
+            }
+            (Some(Scope::Pass | Scope::Domain), _) => (Home::Domain(domain), page),
+            (Some(Scope::Wheel), _) => (Home::Wheel, "/wheel/".to_owned()),
+        })
+    }
+
+    /// The anchors already on the page of `home`.
+    fn anchors(&self, home: &Home) -> BTreeSet<String> {
+        let mut anchors = match home {
+            Home::Station(key) => self
+                .stands
+                .iter()
+                .filter(|s| s.key == *key)
+                .flat_map(|s| heading_ids(s.account))
+                .collect(),
+            Home::Pass { domain, .. } | Home::Domain(domain) => self
+                .parts
+                .iter()
+                .filter(|p| p.slug == *domain)
+                .flat_map(domain_anchors)
+                .collect(),
+            Home::Wheel => self
+                .apart
+                .and_then(|a| a.heading.as_deref())
+                .map(source::anchor)
+                .into_iter()
+                .collect::<BTreeSet<_>>(),
+        };
+        anchors.insert("main".to_owned());
+        anchors
+    }
+}
+
 #[cfg(test)]
 mod tests {
     #![allow(clippy::unwrap_used)]
````

- [ ] **Step 4: See them pass.** `cargo test -p site --test insights`.
- [ ] **Step 5: Commit.** `git commit -m "Give each insight the home its stations have"`

#### Task 1.4: Hold a record to its form

**Files:** modify `tools/site/src/insight.rs`, `tools/site/src/check.rs`,
`tools/site/tests/insights.rs`.

**Refuses:** events out of shape or order; a standing record that lacks its
`statement`, `text`, `rests`, or `test`, and one set aside that keeps any; a
text over its length; a heading in a `text`; more than one paragraph in a
`test` or a `set-aside`; a number the Map can move; a typed link to the
Wheel's pages or an entry, or a relative one.

- [ ] **Step 1: Write the tests.**

<!-- block 1.4a -->
````diff
diff --git a/tools/site/src/insight.rs b/tools/site/src/insight.rs
index 4c70f7a7e0e3f1495df87f46d0cbb86a0907133d..587fbfcde7129cade739e6491a19f9107295a2a3 100644
--- a/tools/site/src/insight.rs
+++ b/tools/site/src/insight.rs
@@ -414,7 +414,7 @@ impl Wheel<'_> {
 mod tests {
     #![allow(clippy::unwrap_used)]

-    use super::{Record, Standing};
+    use super::{Record, Standing, numbered};

     /// The standing after these events, each `kind face`, all on one day.
     fn standing(events: &[&str]) -> Standing {
@@ -455,4 +455,27 @@ mod tests {
             assert_eq!(standing(events), is, "{events:?}");
         }
     }
+
+    #[test]
+    fn a_number_of_the_map_is_told_from_other_words() {
+        for text in [
+            "№ 3",
+            "Working #12",
+            "pass 3",
+            "Pass I",
+            "pass ii,",
+            "(pass 3)",
+        ] {
+            assert!(numbered(text), "{text}");
+        }
+        for text in [
+            "No. 34",
+            "I pass by",
+            "they pass I think",
+            "# sharp",
+            "pass on",
+        ] {
+            assert!(!numbered(text), "{text}");
+        }
+    }
 }
diff --git a/tools/site/tests/insights.rs b/tools/site/tests/insights.rs
index f740684d4cd9b5e1dfc18679d438309b81a51bab..a8c46826cdf874ce78125c274eb18d6b6e7f3fdf 100644
--- a/tools/site/tests/insights.rs
+++ b/tools/site/tests/insights.rs
@@ -4,6 +4,7 @@

 mod common;

+use std::fmt::Write as _;
 use std::fs;
 use std::path::Path;

@@ -132,6 +133,17 @@ fn record(about: &[&str], at: &str, more: &str) -> String {
     )
 }

+fn event(kind: &str, keys: &str) -> String {
+    format!("\n[[event]]\nkind = \"{kind}\"\n{keys}\non = 2027-01-10\n")
+}
+
+/// Everything that has come of an insight that did not hold.
+fn not_held(about: &str, at: &str, words: &str) -> String {
+    format!("about = [\"{about}\"]\n")
+        + &event("raised", &format!("at = \"{at}\""))
+        + &event("set-aside", &format!("text = \"{words}\""))
+}
+
 fn put(root: &Path, id: &str, toml: &str) {
     write(root, &format!("site/insights/{id}.toml"), toml);
 }
@@ -261,6 +273,181 @@ fn a_record_names_stations_that_the_map_holds_once() {
     );
 }

+#[test]
+fn a_records_events_have_one_shape_and_order() {
+    let s = wheel();
+    let good = record(&["alder"], "ember", "");
+    let bore = event("bore-out", "by = \"brine\"\nhow = \"making\"");
+    let raised = event("raised", "at = \"ember\"");
+    let aside = event("set-aside", "text = \"It was proposed.\"");
+    let headless = good.split("\n[[event]]").next().unwrap().to_owned() + "\n";
+    for (toml, says) in [
+        (headless.clone(), "its first event, and no other, is raised"),
+        (format!("{headless}{bore}{raised}"), "its first event"),
+        (format!("{good}{raised}"), "its first event"),
+        (
+            not_held("alder", "ember", "It was proposed.") + &bore,
+            "a set-aside is its last event",
+        ),
+        (
+            not_held("alder", "ember", "It was proposed.") + &aside,
+            "a set-aside is its last event",
+        ),
+        (
+            good.clone() + &event("bore-out", "by = \"brine\""),
+            "event 2: beside kind",
+        ),
+        (
+            good.clone() + &event("reworded", "by = \"brine\""),
+            "event 2: beside kind",
+        ),
+        (
+            good.replace("at = \"ember\"", "at = \"ember\"\nhow = \"making\""),
+            "event 1: beside kind",
+        ),
+        (
+            not_held("alder", "ember", "It was proposed.")
+                .replace("text = ", "by = \"brine\"\ntext = "),
+            "by and how together or neither",
+        ),
+        (
+            good.replace("on = 2027-01-10", "on = 2027-01-10T10:00:00Z"),
+            "on must be a date alone",
+        ),
+        (
+            good.replace("kind = \"raised\"", "kind = \"proven\""),
+            "unknown variant",
+        ),
+        (
+            good.replace("about = ", "number = 3\nabout = "),
+            "unknown field",
+        ),
+    ] {
+        refused(s.path(), &toml, says);
+    }
+}
+
+#[test]
+fn a_record_holds_its_words_while_it_stands_and_none_after() {
+    let s = wheel();
+    let good = record(&["alder"], "ember", "");
+    for field in ["statement", "text", "rests", "test"] {
+        let without: String = good
+            .lines()
+            .filter(|line| !line.starts_with(&format!("{field} = ")))
+            .fold(String::new(), |mut all, line| {
+                let _ = writeln!(all, "{line}");
+                all
+            });
+        refused(
+            s.path(),
+            &without,
+            &format!("it stands, and has no {field}"),
+        );
+        let line = good
+            .lines()
+            .find(|line| line.starts_with(&format!("{field} = ")))
+            .unwrap();
+        refused(
+            s.path(),
+            &format!("{line}\n{}", not_held("alder", "ember", "It was proposed.")),
+            &format!("it is set aside, and still has its {field}"),
+        );
+    }
+    refused(
+        s.path(),
+        &("rests = []\n".to_owned() + &not_held("alder", "ember", "It was proposed.")),
+        "it is set aside, and still has its rests",
+    );
+    refused(
+        s.path(),
+        &good.replace("rests = [\"ember\"]", "rests = []"),
+        "it stands, and has no rests",
+    );
+}
+
+#[test]
+fn a_records_words_are_short_plain_and_free_of_numbers() {
+    let s = wheel();
+    let good = record(&["alder"], "ember", "");
+    let with = |field: &str, words: &str| {
+        let from = good
+            .lines()
+            .find(|line| line.starts_with(&format!("{field} = ")))
+            .unwrap();
+        good.replace(from, &format!("{field} = '''{words}'''"))
+    };
+    let words = |n: usize| vec!["word"; n].join(" ");
+    for (toml, says) in [
+        (with("statement", &"a".repeat(161)), "statement"),
+        (with("statement", "It is *so*."), "statement"),
+        (with("text", &words(121)), "text: it has 121 words"),
+        (with("test", &words(41)), "test: it has 41 words"),
+        (
+            with("text", "# It is so\n\nWords."),
+            "text: it holds a heading",
+        ),
+        (with("test", "One.\n\nTwo."), "test: it is one paragraph"),
+        (with("test", "- One."), "test: it is one paragraph"),
+        (
+            with("text", "Station № 3 holds it."),
+            "number, which can move",
+        ),
+        (
+            with("text", "Working #12 holds it."),
+            "number, which can move",
+        ),
+        (
+            with("text", "It holds in Pass II."),
+            "number, which can move",
+        ),
+        (
+            with("test", "It fails in pass 3."),
+            "number, which can move",
+        ),
+        (
+            with("text", &(words(120) + "\n\n~~~\nmore\n~~~")),
+            "text: it has 121 words",
+        ),
+        (
+            with("text", "See [the next station](../birch/)."),
+            "../birch/, which is no whole address",
+        ),
+        (
+            with("test", "See [it][a].\n\n[a]: https://example.org/"),
+            "test: it is one paragraph",
+        ),
+        (
+            with("text", "See [Ember](/entries/ember/)."),
+            "it links to /entries/ember/",
+        ),
+        (
+            with("text", "See [it](https://escapewheel.org/wheel/hub/)."),
+            "it links to https://escapewheel.org/wheel/hub/",
+        ),
+        (with("text", "See [it](#here)."), "it links to #here"),
+        (
+            not_held("alder", "ember", &words(61)),
+            "set-aside: it has 61 words",
+        ),
+        (
+            not_held("alder", "ember", "It held in pass 3."),
+            "number, which can move",
+        ),
+    ] {
+        refused(s.path(), &toml, says);
+    }
+    put(
+        s.path(),
+        "shared-line",
+        &with(
+            "text",
+            "In [a source, No. 34](https://example.org/34), I pass by the mill.",
+        ),
+    );
+    assert_eq!(problems(s.path()), Vec::<String>::new());
+}
+
 #[test]
 fn an_id_is_plain_words_and_its_own_on_its_page() {
     let s = wheel();
````

- [ ] **Step 2: See them fail.** `cargo test -p site --lib --test insights`
  does not compile: the unit test names `numbered`, which does not exist.
- [ ] **Step 3: Write the rules of form.**

<!-- block 1.4b -->
````diff
diff --git a/tools/site/src/check.rs b/tools/site/src/check.rs
index 4be46f9b9b536953aafc58210140c77728f55bfa..42233e602ffba87a1e0d0a30493ace254f57bd7c 100644
--- a/tools/site/src/check.rs
+++ b/tools/site/src/check.rs
@@ -741,7 +741,8 @@ pub fn check(root: &Path) -> Result<Checked, Vec<String>> {
     };
     let (mut library, mut found) = library::load(root, &parts);
     problems.append(&mut found);
-    let (insights, mut found) = insight::check(insight::load(root), &parts, apart.as_ref());
+    let (insights, mut found) =
+        insight::check(insight::load(root), &parts, apart.as_ref(), &origin);
     problems.append(&mut found);
     let citations = destination::citations(&destination::Shown {
         parts: &parts,
diff --git a/tools/site/src/insight.rs b/tools/site/src/insight.rs
index 587fbfcde7129cade739e6491a19f9107295a2a3..60e167b681b188568756cdd6e92ab12b7854d9be 100644
--- a/tools/site/src/insight.rs
+++ b/tools/site/src/insight.rs
@@ -10,13 +10,21 @@ use std::path::Path;
 use serde::Deserialize;

 use crate::check::date;
-use crate::destination::{part_path, station_path};
+use crate::destination::{part_path, station_path, validate};
+use crate::markdown;
 use crate::render::heading_ids;
 use crate::source::{self, Apart, Part};

 /// Where the records are kept.
 pub const DIR: &str = "site/insights";

+/// The most characters a statement holds.
+const STATEMENT: usize = 160;
+/// The most words an insight's text, its test, and a line not held hold.
+const TEXT: usize = 120;
+const TEST: usize = 40;
+const SET_ASIDE: usize = 60;
+
 /// One insight, as its file gives it.
 #[derive(Debug, Clone, Deserialize)]
 #[serde(deny_unknown_fields)]
@@ -295,16 +303,19 @@ pub fn check(
     (records, mut problems): (Vec<(String, Record)>, Vec<String>),
     parts: &[Part],
     apart: Option<&Apart>,
+    origin: &str,
 ) -> (Insights, Vec<String>) {
     let wheel = Wheel {
         parts,
         apart,
         stands: stands(parts),
+        origin,
     };
     let mut kept = Vec::new();
     for (id, record) in records {
         let at = format!("{DIR}/{id}.toml");
-        let mut found = Vec::new();
+        let mut found = history(&record);
+        found.extend(wheel.words(&record));
         match wheel.home(&record) {
             Ok((home, page)) => {
                 if wheel.anchors(&home).contains(&id) || id.starts_with("foot-") {
@@ -328,14 +339,132 @@ pub fn check(
     (Insights(kept), problems)
 }

+/// The shape and order of the events, and which texts the standing asks for.
+fn history(record: &Record) -> Vec<String> {
+    let mut problems = Vec::new();
+    let raised = |e: &Event| e.kind == Kind::Raised;
+    if !record.events.first().is_some_and(raised)
+        || record.events.iter().filter(|e| raised(e)).count() != 1
+    {
+        problems.push("its first event, and no other, is raised".to_owned());
+    }
+    if let Some(i) = record.events.iter().position(|e| e.kind == Kind::SetAside)
+        && i + 1 != record.events.len()
+    {
+        problems.push("a set-aside is its last event".to_owned());
+    }
+    for (n, event) in (1..).zip(&record.events) {
+        let held = (
+            event.at.is_some(),
+            event.by.is_some(),
+            event.how.is_some(),
+            event.after.is_some(),
+            event.text.is_some(),
+        );
+        let (fits, keys) = match event.kind {
+            Kind::Raised => (held == (true, false, false, false, false), "at"),
+            Kind::BoreOut => (held == (false, true, true, false, false), "by and how"),
+            Kind::Reworded => (held == (false, false, false, true, false), "after"),
+            Kind::SetAside => (
+                matches!(held, (false, by, how, false, true) if by == how),
+                "text, and by and how together or neither",
+            ),
+        };
+        if !fits {
+            problems.push(format!("event {n}: beside kind and on it holds {keys}"));
+        }
+        if date(&event.on).is_none() {
+            problems.push(format!("event {n}: on must be a date alone"));
+        }
+    }
+    let stands = record.set_aside().is_none();
+    for (field, present) in [
+        ("statement", record.statement.is_some()),
+        ("text", record.text.is_some()),
+        (
+            "rests",
+            record
+                .rests
+                .as_ref()
+                .is_some_and(|r| !stands || !r.is_empty()),
+        ),
+        ("test", record.test.is_some()),
+    ] {
+        if present != stands {
+            problems.push(if stands {
+                format!("it stands, and has no {field}")
+            } else {
+                format!("it is set aside, and still has its {field}")
+            });
+        }
+    }
+    problems
+}
+
 /// What a record is checked against.
 struct Wheel<'a> {
     parts: &'a [Part],
     apart: Option<&'a Apart>,
     stands: Vec<Stand<'a>>,
+    origin: &'a str,
 }

 impl Wheel<'_> {
+    /// The four texts: their form, their length, and nothing in them that a
+    /// move of the Map would make untrue.
+    fn words(&self, record: &Record) -> Vec<String> {
+        let mut problems = Vec::new();
+        for (field, text, is_markdown) in record.texts() {
+            if !is_markdown {
+                validate(field, text, Some(STATEMENT), &mut problems);
+            } else if let Err(e) = markdown::render(text) {
+                problems.push(format!("{field}: {e}"));
+                continue;
+            }
+            let shown = markdown::shown_words(text);
+            let words = shown.split_whitespace().filter(|w| worded(w)).count();
+            let most = match field {
+                "text" => TEXT,
+                "test" => TEST,
+                "set-aside" => SET_ASIDE,
+                _ => usize::MAX,
+            };
+            if words == 0 || words > most {
+                problems.push(format!("{field}: it has {words} words, of 1 to {most}"));
+            }
+            if !markdown::headings(text).is_empty() {
+                problems.push(format!("{field}: it holds a heading"));
+            }
+            if matches!(field, "test" | "set-aside") && !markdown::one_paragraph(text) {
+                problems.push(format!("{field}: it is one paragraph"));
+            }
+            if numbered(&shown) {
+                problems.push(format!(
+                    "{field}: it holds a station's, a pass's, or a working's number, which can move"
+                ));
+            }
+            for to in markdown::destinations(text) {
+                let path = to.strip_prefix(self.origin).unwrap_or(&to);
+                if ["/wheel", "/entries", "#"]
+                    .iter()
+                    .any(|p| path.starts_with(p))
+                {
+                    problems.push(format!(
+                        "{field}: it links to {to}; the site makes its links to the Wheel from the record's names"
+                    ));
+                } else if !["/", "https://", "http://"]
+                    .iter()
+                    .any(|whole| path.starts_with(whole))
+                {
+                    problems.push(format!(
+                        "{field}: it links to {to}, which is no whole address"
+                    ));
+                }
+            }
+        }
+        problems
+    }
+
     /// Its home and the address of its page.
     fn home(&self, record: &Record) -> Result<(Home, String), String> {
         let mut of = Vec::new();
@@ -410,6 +539,31 @@ impl Wheel<'_> {
     }
 }

+fn worded(word: &str) -> bool {
+    word.chars().any(char::is_alphanumeric)
+}
+
+/// Whether `text` holds `№`, a working's `#` number, or a pass's numeral.
+fn numbered(text: &str) -> bool {
+    // "They pass I think" holds no number, and "Pass I" does.
+    let numeral = |word: &str, name: bool| {
+        let word = word.trim_matches(|c: char| !c.is_alphanumeric());
+        !word.is_empty()
+            && (word.chars().all(|c| c.is_ascii_digit())
+                || ((name || word.len() > 1) && word.chars().all(|c| "IVXivx".contains(c))))
+    };
+    let words: Vec<&str> = text.split_whitespace().collect();
+    text.contains('№')
+        || text
+            .split('#')
+            .skip(1)
+            .any(|rest| rest.starts_with(|c: char| c.is_ascii_digit()))
+        || words.windows(2).any(|pair| {
+            let pass = pair[0].trim_matches(|c: char| !c.is_alphanumeric());
+            pass.eq_ignore_ascii_case("pass") && numeral(pair[1], pass.starts_with('P'))
+        })
+}
+
 #[cfg(test)]
 mod tests {
     #![allow(clippy::unwrap_used)]
````

- [ ] **Step 4: See them pass.** `cargo test -p site --lib --test insights`.
- [ ] **Step 5: Commit.** `git commit -m "Hold an insight's record to its form"`

#### Task 1.5: Hold it to its castings, and a home to its bound

**Files:** modify `tools/site/src/insight.rs`, `tools/site/src/check.rs`,
`tools/site/tests/insights.rs`.

**Gives later tasks:** `Insights::at(&Home)`, the insights that stand at a
home, and `Insights::not_held(&Home)`; `Home::bound()`.

**Refuses:** a face that no station's `faces` and no `apart.toml` lists; a
`bore-out` by a face in `rests`, by one that an earlier event names, or by one
cast before such a face at the same station; a `wear` of a face whose entry
has no Field notes; a home over six insights (a station) or four (any other),
or over three that did not hold.

- [ ] **Step 1: Write the tests.**

<!-- block 1.5a -->
````diff
diff --git a/tools/site/tests/insights.rs b/tools/site/tests/insights.rs
index a8c46826cdf874ce78125c274eb18d6b6e7f3fdf..3b47d06af9ff8868618267b06a0e44935362809e 100644
--- a/tools/site/tests/insights.rs
+++ b/tools/site/tests/insights.rs
@@ -366,6 +366,115 @@ fn a_record_holds_its_words_while_it_stands_and_none_after() {
     );
 }

+#[test]
+fn only_a_later_published_casting_bears_an_insight_out() {
+    let s = wheel();
+    let raised_at_brine = record(&["alder"], "brine", "");
+    let bore = |by: &str, how: &str| event("bore-out", &format!("by = \"{by}\"\nhow = \"{how}\""));
+    refused(
+        s.path(),
+        &record(&["alder"], "unmade", ""),
+        "unmade is no published face",
+    );
+    refused(
+        s.path(),
+        &(raised_at_brine.clone() + &bore("unmade", "making")),
+        "unmade is no published face",
+    );
+    refused(
+        s.path(),
+        &(raised_at_brine.clone() + &event("reworded", "after = \"unmade\"")),
+        "unmade is no published face",
+    );
+    refused(
+        s.path(),
+        &raised_at_brine.replace("rests = [\"brine\"]", "rests = [\"unmade\"]"),
+        "unmade is no published face",
+    );
+    let against = |by: &str, how: &str| {
+        let keys = format!("by = \"{by}\"\nhow = \"{how}\"\ntext = \"It was proposed.\"");
+        "about = [\"alder\"]\n".to_owned()
+            + &event("raised", "at = \"ember\"")
+            + &event("set-aside", &keys)
+    };
+    refused(
+        s.path(),
+        &against("unmade", "making"),
+        "unmade is no published face",
+    );
+    refused(
+        s.path(),
+        &against("copper", "wear"),
+        "copper's entry has no Field notes",
+    );
+    refused(
+        s.path(),
+        &raised_at_brine.replace("rests = [\"brine\"]", "rests = [\"brine\", \"brine\"]"),
+        "rests names a face twice",
+    );
+    refused(
+        s.path(),
+        &(raised_at_brine.clone() + &bore("ember", "making")),
+        "ember was cast before brine",
+    );
+    refused(
+        s.path(),
+        &(raised_at_brine.replace("rests = [\"brine\"]", "rests = [\"ember\"]")
+            + &bore("brine", "making")),
+        "an earlier event names brine",
+    );
+    refused(
+        s.path(),
+        &(raised_at_brine.replace("rests = [\"brine\"]", "rests = [\"copper\"]")
+            + &bore("copper", "making")),
+        "it rests on copper",
+    );
+    refused(
+        s.path(),
+        &(raised_at_brine.clone() + &bore("lantern", "making") + &bore("lantern", "wear")),
+        "an earlier event names lantern",
+    );
+    // A later wording needs a casting formulated after it: not one that bore
+    // the first words out, nor the one it was reworded after, nor one cast
+    // before that.
+    for (after, by, says) in [
+        ("copper", "lantern", "an earlier event names lantern"),
+        ("dune", "dune", "an earlier event names dune"),
+    ] {
+        refused(
+            s.path(),
+            &(raised_at_brine.clone()
+                + &bore("lantern", "making")
+                + &event("reworded", &format!("after = \"{after}\""))
+                + &bore(by, "making")),
+            says,
+        );
+    }
+    refused(
+        s.path(),
+        &(record(&["alder"], "ember", "")
+            + &event("reworded", "after = \"lantern\"")
+            + &bore("brine", "making")),
+        "brine was cast before lantern",
+    );
+    refused(
+        s.path(),
+        &(raised_at_brine.clone() + &bore("copper", "wear")),
+        "copper's entry has no Field notes",
+    );
+    // A later wording is borne out anew, and may come to rest on a casting
+    // that bore the first one out.
+    put(
+        s.path(),
+        "shared-line",
+        &(raised_at_brine.replace("rests = [\"brine\"]", "rests = [\"brine\", \"copper\"]")
+            + &bore("copper", "making")
+            + &event("reworded", "after = \"copper\"")
+            + &bore("lantern", "wear")),
+    );
+    assert_eq!(problems(s.path()), Vec::<String>::new());
+}
+
 #[test]
 fn a_records_words_are_short_plain_and_free_of_numbers() {
     let s = wheel();
@@ -486,3 +595,43 @@ fn an_id_is_plain_words_and_its_own_on_its_page() {
         fs::remove_file(s.path().join(format!("site/insights/{id}.toml"))).unwrap();
     }
 }
+
+#[test]
+fn each_home_has_a_bound() {
+    let letters = ["a", "b", "c", "d", "e", "f", "g"];
+    for (about, bound) in [
+        (&["alder"][..], 6),
+        (&["alder", "birch"], 4),
+        (&["alder", "cedar"], 4),
+        (&["alder", "willow"], 4),
+    ] {
+        let s = wheel();
+        for id in &letters[..bound] {
+            put(s.path(), id, &record(about, "ember", ""));
+        }
+        assert_eq!(problems(s.path()), Vec::<String>::new(), "{about:?}");
+        put(s.path(), "over", &record(about, "ember", ""));
+        let found = problems(s.path());
+        assert!(
+            found.len() == 1
+                && found[0].contains(&format!(
+                    "has {} insights that stand, and its bound is {bound}",
+                    bound + 1
+                )),
+            "{found:#?}"
+        );
+    }
+    let s = wheel();
+    for id in &letters[..4] {
+        put(
+            s.path(),
+            id,
+            &not_held("alder", "ember", "It was proposed."),
+        );
+    }
+    let found = problems(s.path());
+    assert!(
+        found.len() == 1 && found[0].contains("has 4 lines not held, and its bound is 3"),
+        "{found:#?}"
+    );
+}
````

- [ ] **Step 2: See them fail.** `cargo test -p site --test insights`:
  `only_a_later_published_casting_bears_an_insight_out` and
  `each_home_has_a_bound` fail, since nothing refuses those records yet.
- [ ] **Step 3: Write the rules.**

<!-- block 1.5b -->
````diff
diff --git a/tools/site/src/check.rs b/tools/site/src/check.rs
index 42233e602ffba87a1e0d0a30493ace254f57bd7c..89139b61535701f9ba025ef02048c33ad26c1b01 100644
--- a/tools/site/src/check.rs
+++ b/tools/site/src/check.rs
@@ -742,7 +742,7 @@ pub fn check(root: &Path) -> Result<Checked, Vec<String>> {
     let (mut library, mut found) = library::load(root, &parts);
     problems.append(&mut found);
     let (insights, mut found) =
-        insight::check(insight::load(root), &parts, apart.as_ref(), &origin);
+        insight::check(insight::load(root), &parts, apart.as_ref(), &ready, &origin);
     problems.append(&mut found);
     let citations = destination::citations(&destination::Shown {
         parts: &parts,
diff --git a/tools/site/src/insight.rs b/tools/site/src/insight.rs
index 60e167b681b188568756cdd6e92ab12b7854d9be..9db30de78144f157b0a7b91125eb22f98e10a0eb 100644
--- a/tools/site/src/insight.rs
+++ b/tools/site/src/insight.rs
@@ -13,7 +13,7 @@ use crate::check::date;
 use crate::destination::{part_path, station_path, validate};
 use crate::markdown;
 use crate::render::heading_ids;
-use crate::source::{self, Apart, Part};
+use crate::source::{self, Apart, Entry, Face, Part};

 /// Where the records are kept.
 pub const DIR: &str = "site/insights";
@@ -24,6 +24,8 @@ const STATEMENT: usize = 160;
 const TEXT: usize = 120;
 const TEST: usize = 40;
 const SET_ASIDE: usize = 60;
+/// The most lines not held that a home shows.
+const NOT_HELD: usize = 3;

 /// One insight, as its file gives it.
 #[derive(Debug, Clone, Deserialize)]
@@ -180,6 +182,16 @@ pub enum Home {
     Wheel,
 }

+impl Home {
+    /// The most insights that stand here at once.
+    fn bound(&self) -> usize {
+        match self {
+            Self::Station(_) => 6,
+            Self::Pass { .. } | Self::Domain(_) | Self::Wheel => 4,
+        }
+    }
+}
+
 impl std::fmt::Display for Home {
     fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
         match self {
@@ -211,6 +223,18 @@ impl Insights {
     pub fn iter(&self) -> impl Iterator<Item = &Insight> {
         self.0.iter()
     }
+
+    /// The insights that stand at `home`.
+    pub fn at<'a>(&'a self, home: &'a Home) -> impl Iterator<Item = &'a Insight> {
+        self.iter()
+            .filter(move |i| i.home == *home && i.record.standing() != Standing::NotHeld)
+    }
+
+    /// The insights raised at `home` that did not hold.
+    pub fn not_held<'a>(&'a self, home: &'a Home) -> impl Iterator<Item = &'a Insight> {
+        self.iter()
+            .filter(move |i| i.home == *home && i.record.standing() == Standing::NotHeld)
+    }
 }

 /// One station, as an insight reads the Map.
@@ -224,6 +248,8 @@ struct Stand<'a> {
     page: Option<String>,
     /// Its account, whose headings are anchors on its page.
     account: &'a str,
+    /// The faces cast there, first cast first.
+    faces: &'a [String],
 }

 /// Every station of the Map. This and [`domain_anchors`] are all of an
@@ -239,6 +265,7 @@ fn stands(parts: &[Part]) -> Vec<Stand<'_>> {
                     pass: group.map(source::anchor),
                     page: station_path(station),
                     account: station.text.as_deref().unwrap_or_default(),
+                    faces: &station.faces,
                 });
             }
         }
@@ -303,11 +330,13 @@ pub fn check(
     (records, mut problems): (Vec<(String, Record)>, Vec<String>),
     parts: &[Part],
     apart: Option<&Apart>,
+    entries: &[(Entry, Option<Face>)],
     origin: &str,
 ) -> (Insights, Vec<String>) {
     let wheel = Wheel {
         parts,
         apart,
+        entries,
         stands: stands(parts),
         origin,
     };
@@ -315,6 +344,7 @@ pub fn check(
     for (id, record) in records {
         let at = format!("{DIR}/{id}.toml");
         let mut found = history(&record);
+        found.extend(wheel.castings(&record));
         found.extend(wheel.words(&record));
         match wheel.home(&record) {
             Ok((home, page)) => {
@@ -336,7 +366,32 @@ pub fn check(
         let on = i.record.events.first().and_then(|e| date(&e.on));
         (on, i.id.clone())
     });
-    (Insights(kept), problems)
+    let insights = Insights(kept);
+    problems.extend(bounds(&insights));
+    (insights, problems)
+}
+
+/// Each home over its bound.
+fn bounds(insights: &Insights) -> Vec<String> {
+    let homes: BTreeSet<&Home> = insights.iter().map(|i| &i.home).collect();
+    let mut problems = Vec::new();
+    for home in homes {
+        for (count, bound, what) in [
+            (
+                insights.at(home).count(),
+                home.bound(),
+                "insights that stand",
+            ),
+            (insights.not_held(home).count(), NOT_HELD, "lines not held"),
+        ] {
+            if count > bound {
+                problems.push(format!(
+                    "{DIR}: {home} has {count} {what}, and its bound is {bound} (docs/insights.md)"
+                ));
+            }
+        }
+    }
+    problems
 }

 /// The shape and order of the events, and which texts the standing asks for.
@@ -405,11 +460,85 @@ fn history(record: &Record) -> Vec<String> {
 struct Wheel<'a> {
     parts: &'a [Part],
     apart: Option<&'a Apart>,
+    entries: &'a [(Entry, Option<Face>)],
     stands: Vec<Stand<'a>>,
     origin: &'a str,
 }

 impl Wheel<'_> {
+    /// Whether the site names `face`: a station lists it, or `apart.toml`.
+    fn published(&self, face: &str) -> bool {
+        self.stands
+            .iter()
+            .flat_map(|s| s.faces)
+            .chain(self.apart.iter().flat_map(|a| &a.faces).map(|f| &f.face))
+            .any(|f| f == face)
+    }
+
+    /// Whether `face` was cast before `first` at one station.
+    fn before(&self, face: &str, first: &str) -> bool {
+        self.stands.iter().any(|s| {
+            let place = |name: &str| s.faces.iter().position(|f| f == name);
+            matches!((place(face), place(first)), (Some(a), Some(b)) if a < b)
+        })
+    }
+
+    /// The faces a record names, and what may bear it out.
+    fn castings(&self, record: &Record) -> Vec<String> {
+        let mut problems = Vec::new();
+        let named = record.events.iter().flat_map(|e| [&e.at, &e.by, &e.after]);
+        let faces: BTreeSet<&String> = record.rests().iter().chain(named.flatten()).collect();
+        for face in &faces {
+            if !self.published(face) {
+                problems.push(format!("{face} is no published face of the Wheel"));
+            }
+        }
+        if record.rests().iter().collect::<BTreeSet<_>>().len() != record.rests().len() {
+            problems.push("rests names a face twice".to_owned());
+        }
+        // The file's order is the history's: a casting that an earlier event
+        // names was formulated before the words that a later event tests.
+        let mut earlier: Vec<&str> = Vec::new();
+        for event in &record.events {
+            let known = earlier.clone();
+            earlier.extend(
+                [&event.at, &event.by, &event.after]
+                    .into_iter()
+                    .filter_map(|face| face.as_deref()),
+            );
+            let Some(by) = event.by.as_deref() else {
+                continue;
+            };
+            let notes = || {
+                self.entries.iter().any(|(entry, _)| {
+                    entry.facts.face == by
+                        && entry.shown().any(|(label, _)| *label == "Field notes")
+                })
+            };
+            if event.how == Some(How::Wear) && !notes() {
+                problems.push(format!("{by}'s entry has no Field notes to show a wear"));
+            }
+            if event.kind != Kind::BoreOut {
+                continue;
+            }
+            if known.contains(&by) {
+                problems.push(format!(
+                    "an earlier event names {by}, which cannot bear out later words"
+                ));
+            } else if let Some(first) = known.iter().find(|first| self.before(by, first)) {
+                problems.push(format!(
+                    "{by} was cast before {first}, and cannot bear it out"
+                ));
+            }
+        }
+        for by in record.borne().filter_map(|e| e.by.as_ref()) {
+            if record.rests().contains(by) {
+                problems.push(format!("it rests on {by}, which cannot bear it out"));
+            }
+        }
+        problems
+    }
+
     /// The four texts: their form, their length, and nothing in them that a
     /// move of the Map would make untrue.
     fn words(&self, record: &Record) -> Vec<String> {
````

- [ ] **Step 4: See them pass.** `cargo test -p site --test insights`.
- [ ] **Step 5: Commit.** `git commit -m "Hold an insight to the castings that can bear it out, and a home to its bound"`

#### Task 1.6: Let the voice and the library read it

**Files:** modify `tools/site/src/check.rs`, `tools/site/src/destination.rs`,
`tools/site/src/library.rs`, `tools/site/src/insight.rs`,
`tools/site/tests/insights.rs`.

The four texts, and the tool's two fixed lines, join `check::texts()`, which
both `site check` and `site publish` read. A library text that an insight
cites lists the insight among those that cite it.

- [ ] **Step 1: Write the tests.**

<!-- block 1.6a -->
````diff
diff --git a/tools/site/tests/insights.rs b/tools/site/tests/insights.rs
index 3b47d06af9ff8868618267b06a0e44935362809e..e8971758878d35d08fa06c98d0d6eb76372f4032 100644
--- a/tools/site/tests/insights.rs
+++ b/tools/site/tests/insights.rs
@@ -635,3 +635,54 @@ fn each_home_has_a_bound() {
         "{found:#?}"
     );
 }
+
+#[test]
+fn the_voice_reads_a_records_words() {
+    let s = wheel();
+    let good = record(&["alder"], "ember", "");
+    put(s.path(), "a", &good.replace("made-up statement", "zorp"));
+    put(s.path(), "b", &good.replace("Its evidence", "Its *zorp*"));
+    put(s.path(), "c", &good.replace("face that differs", "zorp"));
+    put(s.path(), "d", &not_held("alder", "ember", "It was a zorp."));
+    let found = site::check::voice(s.path());
+    for at in [
+        "a.toml: statement",
+        "b.toml: text",
+        "c.toml: test",
+        "d.toml: set-aside",
+    ] {
+        assert!(
+            found
+                .iter()
+                .any(|p| p.starts_with(&format!("site/insights/{at}"))),
+            "{at}: {found:#?}"
+        );
+    }
+    assert_eq!(found.len(), 4, "{found:#?}");
+    let read = site::check::texts(s.path());
+    for line in [site::insight::LEAD, site::insight::BEYOND] {
+        assert!(read.iter().any(|text| text.words == line), "{line}");
+    }
+}
+
+#[test]
+fn a_text_an_insight_cites_lists_it() {
+    let s = wheel();
+    let root = s.path();
+    common::library(root);
+    change(
+        root,
+        "library/shelves.toml",
+        "Pass 1 · The body",
+        "The grove",
+    );
+    let toml = record(&["alder"], "ember", "")
+        .replace("Its evidence", "[A book](/library/made-book/) has it");
+    put(root, "one-line", &toml);
+    let checked = check(root).map_err(|e| e.join("\n")).unwrap();
+    let rests: Vec<&str> = checked.library.rests["made-book"]
+        .iter()
+        .map(|rest| rest.path.as_str())
+        .collect();
+    assert_eq!(rests, [today("/wheel/stations/alder/#one-line")]);
+}
````

- [ ] **Step 2: See them fail.** `cargo test -p site --test insights` does not
  compile: the tests name `LEAD` and `BEYOND`, which do not exist.
- [ ] **Step 3: Wire both.**

<!-- block 1.6b -->
````diff
diff --git a/tools/site/src/check.rs b/tools/site/src/check.rs
index 89139b61535701f9ba025ef02048c33ad26c1b01..25a0ef3d9f0c8573207605391ddfd18b90883acb 100644
--- a/tools/site/src/check.rs
+++ b/tools/site/src/check.rs
@@ -238,6 +238,26 @@ pub fn texts(root: &Path) -> Vec<Text> {
             Elsewhere,
         );
     }
+    // The insights: the lines the tool sets round every one, then each
+    // record's own words.
+    for (name, line) in [("LEAD", insight::LEAD), ("BEYOND", insight::BEYOND)] {
+        add(
+            format!("tools/site/src/insight.rs: {name}"),
+            line,
+            false,
+            Elsewhere,
+        );
+    }
+    for (id, record) in insight::load(root).0 {
+        for (field, words, markdown) in record.texts() {
+            add(
+                format!("{}/{id}.toml: {field}", insight::DIR),
+                words,
+                markdown,
+                Elsewhere,
+            );
+        }
+    }
     // The library's own lines: what a shelf or a passage says in the site's
     // words. A source's words and a record's facts are not read.
     let (library, _) = library::load(root, &source::parts(root).0);
@@ -751,6 +771,7 @@ pub fn check(root: &Path) -> Result<Checked, Vec<String>> {
         terms: terms.as_deref().unwrap_or_default(),
         entries: &ready,
         philosophy: &philosophy,
+        insights: &insights,
         copy: general_copy(root, door.as_deref(), practice.is_some()),
     });
     problems.extend(library.cite(&citations, &origin));
diff --git a/tools/site/src/destination.rs b/tools/site/src/destination.rs
index bba22d3e18212afcdc469f25f32444972338ad28..7930c3497ba4104795698c5362825aa364fdc28e 100644
--- a/tools/site/src/destination.rs
+++ b/tools/site/src/destination.rs
@@ -9,6 +9,7 @@ use serde::Deserialize;

 use crate::check;
 use crate::glossary::LINEAGES;
+use crate::insight::Insights;
 use crate::library::{Citation, Citer, Rest};
 use crate::markdown;
 use crate::source::{
@@ -184,6 +185,7 @@ pub(crate) struct Shown<'a> {
     pub terms: &'a [Term],
     pub entries: &'a [(Entry, Option<Face>)],
     pub philosophy: &'a Philosophy,
+    pub insights: &'a Insights,
     /// Each general page's copy.
     pub copy: Vec<PageCopy>,
 }
@@ -355,6 +357,19 @@ pub(crate) fn citations(sources: &Shown<'_>) -> Vec<Citation> {
             &essay.body,
         );
     }
+    for insight in sources.insights.iter() {
+        let statement = insight.record.statement.as_deref().unwrap_or(&insight.id);
+        for (field, words, markdown) in insight.record.texts() {
+            if markdown {
+                prose(
+                    &mut out,
+                    format!("{}/{}.toml: {field}", crate::insight::DIR, insight.id),
+                    shown_as(Citer::Insight, statement, insight.href()),
+                    words,
+                );
+            }
+        }
+    }
     for PageCopy { file, page, words } in &sources.copy {
         prose(
             &mut out,
diff --git a/tools/site/src/insight.rs b/tools/site/src/insight.rs
index 9db30de78144f157b0a7b91125eb22f98e10a0eb..1350e49bddd02bd26c30f25b2327300621ac9ca7 100644
--- a/tools/site/src/insight.rs
+++ b/tools/site/src/insight.rs
@@ -18,6 +18,12 @@ use crate::source::{self, Apart, Entry, Face, Part};
 /// Where the records are kept.
 pub const DIR: &str = "site/insights";

+/// The line that opens the section on every page that shows an insight.
+pub const LEAD: &str = "The statements below are the Wheel's own, drawn at the making of the workings named. Each gives what it rests on and what would test it.";
+
+/// The line over a station's insights that are told in full elsewhere.
+pub const BEYOND: &str = "Insights that reach beyond this station, each told where it stands:";
+
 /// The most characters a statement holds.
 const STATEMENT: usize = 160;
 /// The most words an insight's text, its test, and a line not held hold.
@@ -214,6 +220,13 @@ pub struct Insight {
     pub page: String,
 }

+impl Insight {
+    #[must_use]
+    pub fn href(&self) -> String {
+        format!("{}#{}", self.page, self.id)
+    }
+}
+
 /// Every insight, in the order the site shows them: by the day each was
 /// raised here, and those of one day by their ids.
 #[derive(Debug, Default)]
diff --git a/tools/site/src/library.rs b/tools/site/src/library.rs
index 82e65697921d6c634c84ab11ea50d2722d000137..3996bb95d2a432b00e7f73fb47ca1011ad00f950 100644
--- a/tools/site/src/library.rs
+++ b/tools/site/src/library.rs
@@ -52,6 +52,7 @@ pub enum Citer {
     Term,
     Entry,
     Essay,
+    Insight,
     /// Another page of the site's copy.
     Page,
 }
````

- [ ] **Step 4: See them pass.** `cargo test -p site --test insights`.
- [ ] **Step 5: Commit.** `git commit -m "Read an insight's words by the voice, and list the texts it cites"`

### Part 2: the page

#### Task 2.1: Tell each insight on the page of its home

**Files:** create `tools/site/src/insight_page.rs`; modify
`tools/site/src/render.rs`, `tools/site/src/insight.rs`,
`tools/site/src/lib.rs`, `tools/site/tests/insights.rs`.

**Gives:** `Shelf::new(&Insights, entries)`, with
`page(&Home, &Links) -> Result<String, String>` and
`twin(&Home) -> Result<String, String>`. Each returns nothing for a home with
nothing to show, which is what keeps every page as it was.

**This task touches what wheel-architecture moves:** `part_page`,
`station_page`, `twin::part`, and the call sites in `render`. Task 6.1 holds
the same hooks for the new map.

The headings are `h2` and `h3`, and `h3` and `h4` inside a pass. The texts go
through the page's own `Links`, so a glossary term's first use and its
backlink count as an entry's do.

- [ ] **Step 1: Write the tests.** They cover the four kinds of page in both
  forms, the pointers, the standing lines at each stage, the terms and
  citations, a page with no record, and the lists that must not change: the
  sitemap, Statistics, the navigation, and the feed.

<!-- block 2.1a -->
````diff
diff --git a/tools/site/tests/insights.rs b/tools/site/tests/insights.rs
index e8971758878d35d08fa06c98d0d6eb76372f4032..18147bc68867c7f25a9c8937a163ed884e9da3a7 100644
--- a/tools/site/tests/insights.rs
+++ b/tools/site/tests/insights.rs
@@ -4,13 +4,15 @@

 mod common;

+use std::collections::BTreeMap;
 use std::fmt::Write as _;
 use std::fs;
 use std::path::Path;

-use common::{change, site, unkept_entry, write};
+use common::{FakeCards, change, site, unkept_entry, write};
 use site::check::check;
 use site::insight::Home;
+use site::render::{Mode, render};

 /// The hub: an apex, Alder and Birch; a pass, Cedar and Dogwood, of which
 /// Dogwood has no account and so no page.
@@ -178,6 +180,20 @@ fn pass(name: &str) -> Home {
     }
 }

+fn rendered(root: &Path) -> std::path::PathBuf {
+    let out = root.join("out");
+    let mode = Mode {
+        preview: true,
+        cards: &FakeCards,
+    };
+    render(root, &out, &mode).unwrap();
+    out
+}
+
+fn read(out: &Path, rel: &str) -> String {
+    fs::read_to_string(out.join(today(rel))).unwrap()
+}
+
 #[test]
 fn an_insights_home_is_the_smallest_unit_that_holds_its_stations() {
     let s = wheel();
@@ -665,6 +681,276 @@ fn the_voice_reads_a_records_words() {
     }
 }

+/// A Wheel with an insight at each kind of home, one of them held, one
+/// reworded, and one that did not hold.
+fn told() -> tempfile::TempDir {
+    let s = wheel();
+    let root = s.path();
+    put(
+        root,
+        "one-line",
+        &(record(&["alder"], "brine", "")
+            + &event("bore-out", "by = \"copper\"\nhow = \"making\"")
+            + &event("bore-out", "by = \"lantern\"\nhow = \"wear\"")),
+    );
+    put(
+        root,
+        "one-pair",
+        &(record(&["alder", "birch"], "copper", "") + &event("reworded", "after = \"lantern\"")),
+    );
+    put(root, "one-hub", &record(&["alder", "cedar"], "dune", ""));
+    put(
+        root,
+        "one-wheel",
+        &record(&["alder", "willow"], "finch", ""),
+    );
+    put(
+        root,
+        "one-lost",
+        &not_held("alder", "ember", "It was proposed."),
+    );
+    s
+}
+
+/// The part of `text` from `from` to the next `to` after it.
+fn between<'a>(text: &'a str, from: &str, to: &str) -> &'a str {
+    let at = text
+        .find(from)
+        .unwrap_or_else(|| panic!("no {from:?} in:\n{text}"));
+    let rest = &text[at..];
+    &rest[..rest[from.len()..]
+        .find(to)
+        .map_or(rest.len(), |e| e + from.len())]
+}
+
+/// Holds that `page` has each of `marks`, in this order.
+fn in_order(page: &str, marks: &[&str]) {
+    let mut from = 0;
+    for mark in marks {
+        let mark = today(mark);
+        from += page[from..]
+            .find(&mark)
+            .unwrap_or_else(|| panic!("no {mark:?} in its place in:\n{page}"));
+    }
+}
+
+#[test]
+fn a_stations_page_tells_its_insights_and_points_to_the_wider_ones() {
+    let s = told();
+    let out = rendered(s.path());
+    let page = read(&out, "wheel/stations/alder/index.html");
+    assert_eq!(
+        between(&page, "<section class=\"insights\">", "</section>"),
+        today("<section class=\"insights\">
+<h2>Insights</h2>
+<p>The statements below are the Wheel&#39;s own, drawn at the making of the workings named. Each gives what it rests on and what would test it.</p>
+<h3 id=\"one-line\">A made-up statement of brine.</h3>
+<p>Its evidence.</p>
+<p>Rests on: <a href=\"/entries/brine/\">Brine</a>.</p>
+<p><strong>Held.</strong> Raised at the making of Brine. Borne out by <a href=\"/entries/copper/\">Copper</a> and in the wear of <a href=\"/entries/lantern/#field-notes\">Lantern</a>.</p>
+<p>What would test it: A face that differs would go against it.</p>
+<p>Insights that reach beyond this station, each told where it stands:</p>
+<ul>
+<li><a href=\"/wheel/hub/#one-hub\">A made-up statement of dune.</a> Untested.</li>
+<li><a href=\"/wheel/hub/#one-pair\">A made-up statement of copper.</a> Untested.</li>
+<li><a href=\"/wheel/#one-wheel\">A made-up statement of finch.</a> Untested.</li>
+</ul>
+<h3>Raised and not held</h3>
+<ul>
+<li id=\"one-lost\"><p>It was proposed.</p>
+<p>Raised at the making of Ember.</p>
+</li>
+</ul>
+")
+    );
+    let twin = read(&out, "wheel/stations/alder/index.md");
+    in_order(
+        &page,
+        &[
+            "<h2>Workings</h2>",
+            "class=\"insights\"",
+            "class=\"path-nav\"",
+        ],
+    );
+    in_order(
+        &twin,
+        &["## Workings", "## Insights", "](/wheel/stations/index.md)"],
+    );
+    assert!(
+        twin.contains(&today("
+## Insights
+
+The statements below are the Wheel's own, drawn at the making of the workings named. Each gives what it rests on and what would test it.
+
+<a id=\"one-line\"></a>
+
+### A made-up statement of brine.
+
+Its evidence.
+
+Rests on: [Brine](/entries/brine/index.md).
+
+**Held.** Raised at the making of Brine. Borne out by [Copper](/entries/copper/index.md) and in the wear of [Lantern](/entries/lantern/index.md#field-notes).
+
+What would test it: A face that differs would go against it.
+
+Insights that reach beyond this station, each told where it stands:
+
+- [A made-up statement of dune.](/wheel/hub/index.md#one-hub) Untested.
+- [A made-up statement of copper.](/wheel/hub/index.md#one-pair) Untested.
+- [A made-up statement of finch.](/wheel/index.md#one-wheel) Untested.
+
+### Raised and not held
+
+- <a id=\"one-lost\"></a>It was proposed. Raised at the making of Ember.
+")),
+        "{twin}"
+    );
+}
+
+#[test]
+fn an_insight_stands_after_its_pass_on_its_domain_and_after_the_map() {
+    let s = told();
+    let out = rendered(s.path());
+    let hub = read(&out, "wheel/hub/index.html");
+    in_order(
+        &hub,
+        &[
+            "<h2>Insights</h2>",
+            "<h3 id=\"one-hub\">",
+            "<nav class=\"passes\"",
+            "<section class=\"pass\" id=\"the-apex\">",
+            "/wheel/stations/birch/",
+            "<h3>Insights</h3>",
+            "<h4 id=\"one-pair\">",
+            "<strong>Untested.</strong> Raised at the making of Copper and reworded after <a href=\"/entries/lantern/\">Lantern</a>. No later casting is recorded as testing it.",
+            "<section class=\"pass\" id=\"the-grove\">",
+        ],
+    );
+    in_order(
+        &read(&out, "wheel/hub/index.md"),
+        &[
+            "\n## Insights\n",
+            "<a id=\"one-hub\"></a>",
+            "\n## The apex\n",
+            "/wheel/stations/birch/",
+            "\n### Insights\n",
+            "<a id=\"one-pair\"></a>",
+            "\n#### ",
+            "\n## The grove\n",
+        ],
+    );
+    in_order(
+        &read(&out, "wheel/index.html"),
+        &[
+            "class=\"zones\"",
+            "<h2>Insights</h2>",
+            "<h3 id=\"one-wheel\">",
+            "</main>",
+        ],
+    );
+    in_order(
+        &read(&out, "wheel/index.md"),
+        &[
+            "(/wheel/far/index.md)",
+            "\n## Insights\n",
+            "<a id=\"one-wheel\"></a>",
+        ],
+    );
+    for (page, homes) in [
+        ("wheel/hub", 2),
+        ("wheel", 1),
+        ("wheel/far", 0),
+        ("wheel/stations/cedar", 1),
+    ] {
+        let html = read(&out, &format!("{page}/index.html"));
+        assert_eq!(html.matches("class=\"insights\"").count(), homes, "{page}");
+    }
+}
+
+#[test]
+fn a_page_with_only_what_did_not_hold_makes_no_claim_for_it() {
+    let s = wheel();
+    put(
+        s.path(),
+        "one-lost",
+        &not_held("alder", "ember", "It was proposed."),
+    );
+    let page = read(&rendered(s.path()), "wheel/stations/alder/index.html");
+    let section = between(&page, "<section class=\"insights\">", "</section>");
+    assert!(
+        section.contains("<h3>Raised and not held</h3>"),
+        "{section}"
+    );
+    assert!(!section.contains("The statements below"), "{section}");
+}
+
+#[test]
+fn a_wear_that_went_against_an_insight_is_linked_to_its_field_notes() {
+    let s = wheel();
+    let lost = not_held("alder", "ember", "It was proposed.")
+        .replace("text = ", "by = \"lantern\"\nhow = \"wear\"\ntext = ");
+    put(s.path(), "one-lost", &lost);
+    let out = rendered(s.path());
+    let page = read(&out, "wheel/stations/alder/index.html");
+    let link = "Raised at the making of Ember. Gone against in the wear of <a href=\"/entries/lantern/#field-notes\">Lantern</a>.";
+    in_order(&page, &["<li id=\"one-lost\">", link]);
+    let twin = read(&out, "wheel/stations/alder/index.md");
+    in_order(
+        &twin,
+        &["Gone against in the wear of [Lantern](/entries/lantern/index.md#field-notes)."],
+    );
+    // The heading is the anchor in the twin, as for every entry's sections.
+    let notes = read(&out, "entries/lantern/index.md");
+    assert!(notes.contains("\n## Field notes\n"), "{notes}");
+}
+
+#[test]
+fn a_station_with_no_page_shows_nothing_and_search_reads_the_rest() {
+    let s = wheel();
+    let toml = record(&["cedar", "dogwood"], "dune", "")
+        .replace("of dune.", "of dune #")
+        .replace("Its evidence", "A lone zither");
+    put(s.path(), "one-grove", &toml);
+    let out = rendered(s.path());
+    let pointer = "href=\"/wheel/hub/#one-grove\"";
+    assert!(read(&out, "wheel/stations/cedar/index.html").contains(pointer));
+    assert!(!out.join(today("wheel/stations/dogwood/")).exists());
+    // A `#` at a statement's end is its own, and does not close the heading.
+    in_order(
+        &read(&out, "wheel/hub/index.md"),
+        &["### A made-up statement of dune \\#\n"],
+    );
+    let mut all = BTreeMap::new();
+    files(&out, &out, &mut all);
+    let index = all
+        .iter()
+        .find(|(rel, _)| rel.starts_with("assets/search") && rel.ends_with(".json"))
+        .unwrap();
+    assert!(String::from_utf8_lossy(index.1).contains("lone zither"));
+}
+
+#[test]
+fn a_term_an_insight_uses_is_linked_and_counted() {
+    let s = wheel();
+    let root = s.path();
+    common::glossary(root, common::CARRIER_SEAL);
+    let toml = record(&["alder"], "ember", "").replace("Its evidence", "It keeps a carrier seal");
+    put(root, "one-line", &toml);
+    let out = rendered(root);
+    let page = read(&out, "wheel/stations/alder/index.html");
+    let section = between(&page, "<section class=\"insights\">", "</section>");
+    assert!(
+        section.contains("href=\"/glossary/#carrier-seal\""),
+        "{section}"
+    );
+    let glossary = read(&out, "glossary/index.html");
+    assert!(
+        glossary.contains(&today("href=\"/wheel/stations/alder/\"")),
+        "{glossary}"
+    );
+}
+
 #[test]
 fn a_text_an_insight_cites_lists_it() {
     let s = wheel();
@@ -686,3 +972,97 @@ fn a_text_an_insight_cites_lists_it() {
         .collect();
     assert_eq!(rests, [today("/wheel/stations/alder/#one-line")]);
 }
+
+/// Every file under `dir`, by its path from `base`.
+fn files(dir: &Path, base: &Path, found: &mut BTreeMap<String, Vec<u8>>) {
+    for item in fs::read_dir(dir).unwrap() {
+        let at = item.unwrap().path();
+        if at.is_dir() {
+            files(&at, base, found);
+        } else {
+            let rel = at.strip_prefix(base).unwrap().display().to_string();
+            found.insert(rel, fs::read(&at).unwrap());
+        }
+    }
+}
+
+/// The pages, feeds and lists of the site at `root`, by their paths: every
+/// rendered file but the assets. An asset's address changes with its bytes,
+/// so each is given here by the name it was written under.
+fn published(root: &Path) -> BTreeMap<String, String> {
+    let out = root.join("out");
+    let mode = Mode {
+        preview: false,
+        cards: &FakeCards,
+    };
+    render(root, &out, &mode).unwrap();
+    let addresses: site::assets::Addresses =
+        serde_json::from_slice(&fs::read(out.join(site::assets::MANIFEST)).unwrap()).unwrap();
+    let mut found = BTreeMap::new();
+    files(&out, &out, &mut found);
+    found
+        .into_iter()
+        .filter(|(rel, _)| !rel.starts_with("assets/") && !rel.starts_with('.'))
+        .map(|(rel, bytes)| {
+            let text = String::from_utf8_lossy(&bytes).into_owned();
+            let named = addresses
+                .iter()
+                .fold(text, |text, (name, address)| text.replace(address, name));
+            (rel, named)
+        })
+        .collect()
+}
+
+#[test]
+fn an_insight_changes_the_pages_that_show_it_and_no_list_of_pages() {
+    // The made-up Wheel with chords has kept faces, so it renders as the
+    // site does.
+    let plain = || {
+        let s = site();
+        common::chords(s.path());
+        s
+    };
+    let (before, after) = (plain(), plain());
+    let root = after.path();
+    put(
+        root,
+        "one-pair",
+        &record(&["banishing", "strength"], "panthera", ""),
+    );
+    put(
+        root,
+        "one-hub",
+        &record(&["banishing", "dissolution"], "cupel", ""),
+    );
+    put(
+        root,
+        "one-wheel",
+        &record(&["banishing"], "athanor", "scope = \"wheel\""),
+    );
+    let (before, after) = (published(before.path()), published(root));
+    assert_eq!(
+        before.keys().collect::<Vec<_>>(),
+        after.keys().collect::<Vec<_>>()
+    );
+    let changed: Vec<&String> = before
+        .keys()
+        .filter(|rel| before[*rel] != after[*rel])
+        .collect();
+    assert_eq!(
+        changed,
+        [
+            "wheel/hub/index.html",
+            "wheel/hub/index.md",
+            "wheel/index.html",
+            "wheel/index.md",
+        ]
+    );
+    for list in [
+        "sitemap.xml",
+        "feed.xml",
+        "llms.txt",
+        "statistics/index.html",
+    ] {
+        assert!(before.contains_key(list), "{list}");
+    }
+}
````

- [ ] **Step 2: See them fail.** `cargo test -p site --test insights`: the
  tests of the page fail, since no page holds the section.
- [ ] **Step 3: Write the section and its hooks.**

<!-- block 2.1b -->
````diff
diff --git a/tools/site/src/insight.rs b/tools/site/src/insight.rs
index 1350e49bddd02bd26c30f25b2327300621ac9ca7..a3df829bcffe924d588d9404f228e36ce7df23c8 100644
--- a/tools/site/src/insight.rs
+++ b/tools/site/src/insight.rs
@@ -248,6 +248,15 @@ impl Insights {
         self.iter()
             .filter(move |i| i.home == *home && i.record.standing() == Standing::NotHeld)
     }
+
+    /// The insights that stand elsewhere and are about the station `key`.
+    pub fn beyond<'a>(&'a self, key: &'a str) -> impl Iterator<Item = &'a Insight> {
+        self.iter().filter(move |i| {
+            !matches!(i.home, Home::Station(_))
+                && i.record.standing() != Standing::NotHeld
+                && i.record.about.iter().any(|about| about == key)
+        })
+    }
 }

 /// One station, as an insight reads the Map.
diff --git a/tools/site/src/insight_page.rs b/tools/site/src/insight_page.rs
new file mode 100644
index 0000000000000000000000000000000000000000..d67414d42d3546be35790db9377813d6f012174f
--- /dev/null
+++ b/tools/site/src/insight_page.rs
@@ -0,0 +1,291 @@
+//! The Insights section of a page. One writer sets it for the page and for
+//! the page's Markdown twin, so that the two cannot come to say different
+//! things.
+
+use std::collections::BTreeMap;
+use std::fmt::Write as _;
+
+use crate::destination::entry_path;
+use crate::html::escape;
+use crate::insight::{BEYOND, Home, How, Insight, Insights, LEAD, Record, Standing};
+use crate::markdown::{self, Links};
+use crate::source::{Entry, Face};
+
+/// The insights of the site, with the entries their castings are told in.
+pub(crate) struct Shelf<'a> {
+    insights: &'a Insights,
+    entries: BTreeMap<&'a str, &'a Entry>,
+}
+
+/// What a section is written as.
+#[derive(Clone, Copy)]
+enum Form<'a> {
+    Page(&'a Links),
+    Twin,
+}
+
+impl Form<'_> {
+    /// Plain words, as this form writes them.
+    fn plain(self, words: &str) -> String {
+        match self {
+            Self::Page(_) => escape(words),
+            Self::Twin => markdown::escaped(words),
+        }
+    }
+
+    fn link(self, words: &str, href: &str) -> String {
+        let words = self.plain(words);
+        match self {
+            Self::Page(_) => format!("<a href=\"{href}\">{words}</a>"),
+            Self::Twin => format!("[{words}]({href})"),
+        }
+    }
+
+    fn strong(self, words: &str) -> String {
+        match self {
+            Self::Page(_) => format!("<strong>{words}</strong>"),
+            Self::Twin => format!("**{words}**"),
+        }
+    }
+
+    fn heading(self, level: usize, words: &str, id: Option<&str>) -> String {
+        let words = match self {
+            Self::Page(_) => self.plain(words),
+            // A `#` that ends a heading in Markdown closes it.
+            Self::Twin => self.plain(words).replace('#', "\\#"),
+        };
+        match (self, id) {
+            (Self::Page(_), Some(id)) => format!("<h{level} id=\"{id}\">{words}</h{level}>\n"),
+            (Self::Page(_), None) => format!("<h{level}>{words}</h{level}>\n"),
+            (Self::Twin, Some(id)) => {
+                format!("\n<a id=\"{id}\"></a>\n\n{} {words}\n", "#".repeat(level))
+            }
+            (Self::Twin, None) => format!("\n{} {words}\n", "#".repeat(level)),
+        }
+    }
+
+    /// One paragraph, already in this form.
+    fn line(self, line: &str) -> String {
+        match self {
+            Self::Page(_) => format!("<p>{line}</p>\n"),
+            Self::Twin => format!("\n{line}\n"),
+        }
+    }
+
+    /// Markdown from a record, its terms linked on the page.
+    fn prose(self, text: &str) -> Result<String, String> {
+        match self {
+            Self::Page(links) => markdown::render_linked(text, links),
+            Self::Twin => Ok(format!("\n{}\n", text.trim())),
+        }
+    }
+
+    /// A list, each item with its id where it has one.
+    fn list(self, items: &[(Option<&str>, String)]) -> String {
+        let mut out = String::from(match self {
+            Self::Page(_) => "<ul>\n",
+            Self::Twin => "\n",
+        });
+        for (id, item) in items {
+            let _ = match (self, id) {
+                (Self::Page(_), Some(id)) => writeln!(out, "<li id=\"{id}\">{item}</li>"),
+                (Self::Page(_), None) => writeln!(out, "<li>{item}</li>"),
+                (Self::Twin, Some(id)) => writeln!(out, "- <a id=\"{id}\"></a>{item}"),
+                (Self::Twin, None) => writeln!(out, "- {item}"),
+            };
+        }
+        if matches!(self, Self::Page(_)) {
+            out.push_str("</ul>\n");
+        }
+        out
+    }
+}
+
+impl<'a> Shelf<'a> {
+    pub fn new(insights: &'a Insights, entries: &'a [(Entry, Option<Face>)]) -> Self {
+        Self {
+            insights,
+            entries: entries
+                .iter()
+                .map(|(entry, _)| (entry.facts.face.as_str(), entry))
+                .collect(),
+        }
+    }
+
+    /// The section on the page of `home`, or nothing where no insight is
+    /// shown there.
+    ///
+    /// # Errors
+    ///
+    /// A text that is not the Markdown the site renders.
+    pub fn page(&self, home: &Home, links: &Links) -> Result<String, String> {
+        let section = self.section(home, Form::Page(links))?;
+        Ok(if section.is_empty() {
+            section
+        } else {
+            format!("<section class=\"insights\">\n{section}</section>\n")
+        })
+    }
+
+    /// The same section in the page's twin.
+    ///
+    /// # Errors
+    ///
+    /// As [`Shelf::page`].
+    pub fn twin(&self, home: &Home) -> Result<String, String> {
+        self.section(home, Form::Twin)
+    }
+
+    fn section(&self, home: &Home, form: Form<'_>) -> Result<String, String> {
+        let stands: Vec<&Insight> = self.insights.at(home).collect();
+        let not_held: Vec<&Insight> = self.insights.not_held(home).collect();
+        let beyond: Vec<&Insight> = match home {
+            Home::Station(key) => self.insights.beyond(key).collect(),
+            _ => Vec::new(),
+        };
+        if stands.is_empty() && not_held.is_empty() && beyond.is_empty() {
+            return Ok(String::new());
+        }
+        // A pass has its own heading on its domain's page, and its insights
+        // stand under it.
+        let level = match home {
+            Home::Pass { .. } => 3,
+            _ => 2,
+        };
+        let mut out = form.heading(level, "Insights", None);
+        if !stands.is_empty() || !beyond.is_empty() {
+            out.push_str(&form.line(&form.plain(LEAD)));
+        }
+        for insight in stands {
+            out.push_str(&self.told(insight, level + 1, form)?);
+        }
+        if !beyond.is_empty() {
+            out.push_str(&form.line(&form.plain(BEYOND)));
+            let items: Vec<_> = beyond
+                .iter()
+                .map(|i| {
+                    let statement = i.record.statement.as_deref().unwrap_or_default();
+                    let to = form.link(statement, &i.href());
+                    (None, format!("{to} {}.", word(i.record.standing())))
+                })
+                .collect();
+            out.push_str(&form.list(&items));
+        }
+        if !not_held.is_empty() {
+            out.push_str(&form.heading(level + 1, "Raised and not held", None));
+            let mut items = Vec::new();
+            for insight in &not_held {
+                items.push((
+                    Some(insight.id.as_str()),
+                    self.line_not_held(insight, form)?,
+                ));
+            }
+            out.push_str(&form.list(&items));
+        }
+        Ok(out)
+    }
+
+    /// One insight that stands, in full.
+    fn told(&self, insight: &Insight, level: usize, form: Form<'_>) -> Result<String, String> {
+        let r = &insight.record;
+        let statement = r.statement.as_deref().unwrap_or_default();
+        let mut out = form.heading(level, statement, Some(&insight.id));
+        out.push_str(&form.prose(r.text.as_deref().unwrap_or_default())?);
+        let rests: Vec<String> = r
+            .rests()
+            .iter()
+            .map(|f| self.casting(f, "", form))
+            .collect();
+        out.push_str(&form.line(&format!("Rests on: {}.", rests.join(", "))));
+        out.push_str(&form.line(&self.standing(r, form)));
+        let test = r.test.as_deref().unwrap_or_default().trim();
+        out.push_str(&form.prose(&format!("What would test it: {test}"))?);
+        Ok(out)
+    }
+
+    /// The standing of an insight that stands, as one line.
+    fn standing(&self, record: &Record, form: Form<'_>) -> String {
+        let mut line = format!(
+            "{} Raised at the making of {}",
+            form.strong(&format!("{}.", word(record.standing()))),
+            form.plain(self.name(record.raised().unwrap_or_default())),
+        );
+        if let Some(after) = record.reworded() {
+            let _ = write!(
+                line,
+                " and reworded after {}",
+                self.casting(after, "", form)
+            );
+        }
+        let borne: Vec<String> = record
+            .borne()
+            .filter_map(|e| {
+                let by = e.by.as_deref()?;
+                Some(match e.how {
+                    Some(How::Wear) => {
+                        format!("in the wear of {}", self.casting(by, "#field-notes", form))
+                    }
+                    _ => format!("by {}", self.casting(by, "", form)),
+                })
+            })
+            .collect();
+        line.push_str(&match borne.as_slice() {
+            [] => ". No later casting is recorded as testing it.".to_owned(),
+            [one] => format!(". Borne out {one}."),
+            [one, two] => format!(". Borne out {one} and {two}."),
+            [rest @ .., last] => format!(". Borne out {}, and {last}.", rest.join(", ")),
+        });
+        line
+    }
+
+    fn line_not_held(&self, insight: &Insight, form: Form<'_>) -> Result<String, String> {
+        let r = &insight.record;
+        let words = r.set_aside().and_then(|e| e.text.as_deref());
+        let words = words.unwrap_or_default();
+        let mut raised = format!(
+            "Raised at the making of {}.",
+            form.plain(self.name(r.raised().unwrap_or_default()))
+        );
+        let worn = r.set_aside().filter(|e| e.how == Some(How::Wear));
+        if let Some(by) = worn.and_then(|e| e.by.as_deref()) {
+            let _ = write!(
+                raised,
+                " Gone against in the wear of {}.",
+                self.casting(by, "#field-notes", form)
+            );
+        }
+        Ok(match form {
+            Form::Page(_) => format!("{}{}", form.prose(words)?, form.line(&raised)),
+            // A list's item is one line in a twin.
+            Form::Twin => {
+                let words: Vec<&str> = words.split_whitespace().collect();
+                format!("{} {raised}", words.join(" "))
+            }
+        })
+    }
+
+    /// A casting by its working's name.
+    fn name<'b>(&'b self, face: &'b str) -> &'b str {
+        self.entries.get(face).map_or(face, |e| &e.facts.name)
+    }
+
+    /// A casting by its working's name, linked to its entry.
+    fn casting(&self, face: &str, fragment: &str, form: Form<'_>) -> String {
+        match self.entries.get(face) {
+            Some(entry) => form.link(
+                &entry.facts.name,
+                &format!("{}{fragment}", entry_path(entry)),
+            ),
+            None => form.plain(face),
+        }
+    }
+}
+
+/// How an insight stands, in the word the page gives it.
+fn word(standing: Standing) -> &'static str {
+    match standing {
+        Standing::Untested => "Untested",
+        Standing::Held => "Held",
+        Standing::NotHeld => "Did not hold",
+    }
+}
diff --git a/tools/site/src/lib.rs b/tools/site/src/lib.rs
index bd962b84b68d2b73f53b33b9380d463f228c6a21..d2bacf375bc4da440163ce19b13bbc989f85e9ba 100644
--- a/tools/site/src/lib.rs
+++ b/tools/site/src/lib.rs
@@ -10,6 +10,7 @@ pub mod git;
 pub mod glossary;
 pub mod html;
 pub mod insight;
+mod insight_page;
 pub mod library;
 pub mod links;
 pub mod markdown;
diff --git a/tools/site/src/render.rs b/tools/site/src/render.rs
index d68a8995b60ecc52994096b55b2a822602b5a361..ef9b1d13d5c58b752c19455c77018edf8d045502 100644
--- a/tools/site/src/render.rs
+++ b/tools/site/src/render.rs
@@ -19,6 +19,8 @@ use crate::destination::{
 use crate::dial;
 use crate::door::{Block, RowKind, Welcome};
 use crate::html::{escape, fill};
+use crate::insight::Home;
+use crate::insight_page::Shelf;
 use crate::markdown::{self, Links};
 use crate::output;
 use crate::package;
@@ -3203,7 +3205,7 @@ fn part_page(
     entries: &[(Entry, Option<Face>)],
     (before, after): (Option<&Part>, Option<&Part>),
     layers: Option<&Layers>,
-    links: &Links,
+    (shelf, links): (&Shelf<'_>, &Links),
 ) -> Result<String, String> {
     let f = &part.facts;
     // The marker stands on this page where its station does, found from the
@@ -3227,6 +3229,7 @@ fn part_page(
     if let Some(layers) = layers.filter(|_| !part.center()) {
         out.push_str(&layers_of(part, layers, links)?);
     }
+    out.push_str(&shelf.page(&Home::Domain(part.slug.clone()), links)?);
     let groups = part.groups();
     // A part in several groups, as the Hub in its passes, opens with their
     // index.
@@ -3296,6 +3299,9 @@ fn part_page(
         if braid {
             out.push_str(&ledger(&sets, entries, soon, links));
         }
+        if let Some(home) = pass_home(part, group) {
+            out.push_str(&shelf.page(&home, links)?);
+        }
         out.push_str("</section>\n");
     }
     // A part's neighbours are the parts beside it, and its place is the
@@ -3309,6 +3315,14 @@ fn part_page(
     Ok(out)
 }

+/// The home of a pass's insights, for a group that has a name.
+fn pass_home(part: &Part, group: Option<&str>) -> Option<Home> {
+    Some(Home::Pass {
+        domain: part.slug.clone(),
+        pass: source::anchor(group?),
+    })
+}
+
 fn station_index(stations: &StationPages<'_>) -> (String, String) {
     let (wheel, parent) = WHEEL;
     let title = STATIONS.1;
@@ -3343,7 +3357,7 @@ fn station_page(
     (seq, destination): (u32, &Destination),
     text: &str,
     entries: &[Kept],
-    links: &Links,
+    (shelf, links): (&Shelf<'_>, &Links),
     stations: &StationPages<'_>,
 ) -> Result<(String, String), String> {
     let up = place.href();
@@ -3372,6 +3386,9 @@ fn station_page(
         }
         html.push_str("</ul></section>\n");
     }
+    let home = Home::Station(place.station.anchor());
+    html.push_str(&shelf.page(&home, links)?);
+    md.push_str(&shelf.twin(&home)?);
     let before = stations.range(..seq).next_back();
     let after = stations.range(seq..).nth(1);
     let step = |(&seq, &page): (&u32, &&Destination)| Step {
@@ -3767,11 +3784,11 @@ mod twin {

     use super::{
         APPROACHES, Apart, DestinationId, Destinations, Entry, EntryPath, Face, Facet, Faceted,
-        INSTALL, INSTALLED, Kept, Layers, METHOD, Part, STATIONS, STATISTICS, STATISTICS_WORDS,
-        Settings, Station, TAGS, Tagged, Term, Use, Words, apart_step, as_typed, code, common,
-        count_word, day, describe, domains_heading, entries_of, entry_path, face_path,
-        faces_named_md, facet_path, format_words, named, number, part_path, place, song_path,
-        stands, station_md, station_path, station_title, tag_path, titled, woven,
+        Home, INSTALL, INSTALLED, Kept, Layers, METHOD, Part, STATIONS, STATISTICS,
+        STATISTICS_WORDS, Settings, Shelf, Station, TAGS, Tagged, Term, Use, Words, apart_step,
+        as_typed, code, common, count_word, day, describe, domains_heading, entries_of, entry_path,
+        face_path, faces_named_md, facet_path, format_words, named, number, part_path, pass_home,
+        place, song_path, stands, station_md, station_path, station_title, tag_path, titled, woven,
     };
     use crate::package;
     use crate::source::braids;
@@ -3910,7 +3927,8 @@ mod twin {
         entries: &[(Entry, Option<Face>)],
         (before, after): (Option<&Part>, Option<&Part>),
         layers: Option<&Layers>,
-    ) -> String {
+        shelf: &Shelf<'_>,
+    ) -> Result<String, String> {
         let f = &part.facts;
         let mut out = format!("# {} · {}\n\n{}\n", f.label, f.name, aspected(part));
         if !part.telling.trim().is_empty() {
@@ -3944,6 +3962,7 @@ mod twin {
                 let _ = writeln!(out, "{n}. **{}**: {}", layer.name, layer.line);
             }
         }
+        out.push_str(&shelf.twin(&Home::Domain(part.slug.clone()))?);
         // A station's line: its number in the Wheel's sequence, its name,
         // its strand in a braid, then, where it holds a face, its faces by
         // name alone, each a link to its entry, and its line after them. The
@@ -4017,13 +4036,16 @@ mod twin {
                     );
                 }
             }
+            if let Some(home) = pass_home(part, group) {
+                out.push_str(&shelf.twin(&home)?);
+            }
         }
         let on = after.map_or_else(
             || format!("[{}]({}index.md)", METHOD.1, METHOD.0),
             part_link,
         );
         out.push_str(&path_line(before.map(part_link), Some(wheel()), Some(on)));
-        out
+        Ok(out)
     }

     pub fn entry(
@@ -5205,6 +5227,7 @@ pub fn render(root: &Path, out: &Path, mode: &Mode) -> Result<(), Vec<String>> {
         Some(&home_md),
     )?;

+    let shelf = Shelf::new(&checked.insights, entries);
     let (station_index_path, station_index_label) = STATIONS;
     let station_link = if stations.is_empty() {
         String::new()
@@ -5214,12 +5237,13 @@ pub fn render(root: &Path, out: &Path, mode: &Mode) -> Result<(), Vec<String>> {
         )
     };
     let wheel = format!(
-        "<header class=\"part-head wheel-head\"><div class=\"part-label\">{}</div><h1>{}</h1></header>\n{}{}{station_link}{}",
+        "<header class=\"part-head wheel-head\"><div class=\"part-label\">{}</div><h1>{}</h1></header>\n{}{}{station_link}{}{}",
         escape(&domains_heading(parts)),
         WHEEL.1,
         figure(parts, entries),
         zones(parts, entries),
         apart_section(checked.apart.as_ref(), parts, entries, &links).map_err(one)?,
+        shelf.page(&Home::Wheel, &links).map_err(one)?,
     );
     let wheel_description = format!(
         "A map of the Wheel's {} domains, the Hub at the center and the Quarters round it, each leading to its page, which holds its stations and faces.",
@@ -5235,11 +5259,10 @@ pub fn render(root: &Path, out: &Path, mode: &Mode) -> Result<(), Vec<String>> {
             ..Page::default()
         },
         &wheel,
-        Some(&twin::wheel_page(
-            parts,
-            entries,
-            checked.apart.as_ref(),
-            !stations.is_empty(),
+        Some(&format!(
+            "{}{}",
+            twin::wheel_page(parts, entries, checked.apart.as_ref(), !stations.is_empty(),),
+            shelf.twin(&Home::Wheel).map_err(one)?,
         )),
     )?;
     uses.push(Use {
@@ -5272,7 +5295,7 @@ pub fn render(root: &Path, out: &Path, mode: &Mode) -> Result<(), Vec<String>> {
             entries,
             (before, after),
             checked.layers.as_ref(),
-            &links,
+            (&shelf, &links),
         )
         .map_err(one)?;
         let page = &destinations.pages[&DestinationId::Quarter(part.slug.clone())];
@@ -5289,12 +5312,16 @@ pub fn render(root: &Path, out: &Path, mode: &Mode) -> Result<(), Vec<String>> {
                 ..Page::default()
             },
             &content,
-            Some(&twin::part(
-                part,
-                entries,
-                (before, after),
-                checked.layers.as_ref(),
-            )),
+            Some(
+                &twin::part(
+                    part,
+                    entries,
+                    (before, after),
+                    checked.layers.as_ref(),
+                    &shelf,
+                )
+                .map_err(one)?,
+            ),
         )?;
         uses.push(Use {
             path: path.clone(),
@@ -5309,9 +5336,15 @@ pub fn render(root: &Path, out: &Path, mode: &Mode) -> Result<(), Vec<String>> {
             let destination = stations
                 .get(&seq)
                 .ok_or_else(|| one(format!("{} needs a station page's data", station.name)))?;
-            let (html, md) =
-                station_page(&place, (seq, destination), text, entries, &links, &stations)
-                    .map_err(one)?;
+            let (html, md) = station_page(
+                &place,
+                (seq, destination),
+                text,
+                entries,
+                (&shelf, &links),
+                &stations,
+            )
+            .map_err(one)?;
             emit(
                 &Page {
                     path: &destination.path,
````

- [ ] **Step 4: See them pass, with the pages' own tests.** Run the two at
  once where the host allows it: `cargo test -p site --test insights` and
  `cargo test -p site --test render`. The second takes several minutes.
- [ ] **Step 5: Commit.** `git commit -m "Tell each insight on the page of its home"`

#### Task 2.2: Set the section in the design

**Files:** create `design/components/71-insights.css`; modify
`design/specimen/specimen.html`, `design/README.md`.

- [ ] **Step 1: Write the component and its specimen.**

<!-- block 2.2b -->
````diff
diff --git a/design/README.md b/design/README.md
index f66a62b32a721a24b0485bd9394f349728874282..2a2ee78d10f7163a77d528cafddb22b6ab22cb37 100644
--- a/design/README.md
+++ b/design/README.md
@@ -14,7 +14,7 @@ gives the reasons behind each value.
 | `tokens.dark.json` | The colors that change when the viewer prefers dark; it overrides only tokens of `tokens.json` |
 | `contrast.json` | The ink-on-ground pairs the components use, each with its WCAG 2.x minimum, and, where it holds in one theme alone, that theme's name |
 | `fonts/` | The self-hosted fonts, with their licenses and hashes ([fonts/README.md](fonts/README.md)) |
-| `components/` | The components' CSS, built on the tokens' custom properties alone. `89-alone.css` is the face alone: a page of one dial on true black, with one quiet line under it (the face's name, the forms' control, a Full screen key) that full-screen hides. The specimen shows it. `73-apart.css` is the faces with no station: a section under the directory of the zones, with its heading, and for each face its sentence and its small face over its name. The specimen shows it. `70-wheel.css` holds the Wheel's pages: the directory of the five zones on `/wheel/`, the Hub's row over the four Quarters, and the one cell of a station on a domain's page, whether it holds no face, one, or a chord, each face named under its dial, in one column below 721 px, with Coming soon on a station not yet made. The specimen shows the directory and the cell |
+| `components/` | The components' CSS, built on the tokens' custom properties alone. `89-alone.css` is the face alone: a page of one dial on true black, with one quiet line under it (the face's name, the forms' control, a Full screen key) that full-screen hides. The specimen shows it. `73-apart.css` is the faces with no station: a section under the directory of the zones, with its heading, and for each face its sentence and its small face over its name. The specimen shows it. `71-insights.css` is a page's insights: at the text's measure, each statement as a heading with its evidence, its standing and its test under it, then the statements told elsewhere and those that did not hold. The specimen shows it. `70-wheel.css` holds the Wheel's pages: the directory of the five zones on `/wheel/`, the Hub's row over the four Quarters, and the one cell of a station on a domain's page, whether it holds no face, one, or a chord, each face named under its dial, in one column below 721 px, with Coming soon on a station not yet made. The specimen shows the directory and the cell |
 | `mark.svg` | The mark, a fifteen-tooth escape wheel drawn in `currentColor` |
 | `mark-small.svg` | The mark's small drawing, a solid wheel for 32px and under: the page's head and the browser's tab. It carries the ink of both themes itself, since a tab's icon reads no stylesheet: `color.ink` from `tokens.json` and `tokens.dark.json`, copied as hex, so a change to either token is made here too |
 | `favicon.ico`, `apple-touch-icon.png` | The small drawing as images, 32px and 180px, in the light theme's ink on its ground: the tab's icon for a browser that reads no SVG, and a home screen's. `node tools/frames/icons.mjs` draws them from `mark-small.svg` and `color.ink` and `color.ground` of `tokens.json`, in the pinned Chromium; they are committed, and drawn again when the small drawing or either color changes |
diff --git a/design/components/71-insights.css b/design/components/71-insights.css
new file mode 100644
index 0000000000000000000000000000000000000000..2f94bd3f0c2559a82cf50259a8e35bf075f119ef
--- /dev/null
+++ b/design/components/71-insights.css
@@ -0,0 +1,17 @@
+/* The insights of a page: what formulating the workings has shown of the
+   Wheel's structure. The section stands at the text's measure, after a
+   station's workings, after a pass's stations, before a domain's passes, or
+   under the map. Its headings step down with the place it stands in, and a
+   statement arrived at by its link shows which it is. */
+.insights { max-width: calc(var(--measure-text) * 1ch); margin-top: var(--space-12); }
+.pass > .insights { margin-top: var(--space-8); }
+.insights p { margin: 0 0 var(--space-4); text-wrap: pretty; }
+.insights :is(h2, h3, h4) { margin: 0 0 var(--space-3); scroll-margin-top: var(--space-6); text-wrap: balance; }
+.insights h2 { font: var(--font-weight-bold) var(--type-part)/1.2 var(--font-text); }
+.insights h3 { font: var(--font-weight-bold) var(--type-lead)/1.3 var(--font-text); }
+.insights h4 { font: var(--font-weight-bold) var(--type-body)/1.4 var(--font-text); }
+.insights > :is(h3, h4):not(:first-child) { margin-top: var(--space-8); }
+.insights ul { margin: 0; padding-left: var(--space-6); }
+.insights li { margin-bottom: var(--space-3); scroll-margin-top: var(--space-6); }
+.insights li p { margin-bottom: var(--space-1); }
+.insights :is(h3, h4, li):target { color: var(--color-accent); }
diff --git a/design/specimen/specimen.html b/design/specimen/specimen.html
index 9fde7dedfe9d339c9c5f75dd7936c980c77646bf..edc7b8eb148a638214f0a9459778fdb30a86fcea 100644
--- a/design/specimen/specimen.html
+++ b/design/specimen/specimen.html
@@ -167,6 +167,25 @@
 <li class="turn a"><span class="breath a" aria-hidden="true"></span><div class="what"><div class="station-head"><span class="name">Dissolution</span><span class="soon">Coming soon</span><span class="strand-of">Clearing</span></div></div></li>
 </ol>
 </div></div></section>
+<section class="spec-section"><h2 class="label">The insights · what formulating the workings has shown of the Wheel's structure, on a station's page: a statement that is held, one that is told elsewhere, and one that did not hold</h2>
+<section class="insights" style="margin-top:0">
+<h2>Insights</h2>
+<p>The fixed line sets here.</p>
+<h3>The statement of an insight sets here, as one sentence</h3>
+<p>Its evidence sets here, casting by casting, at the measure of the text.</p>
+<p>Rests on: <a href="/design/">Salt &amp; Void</a>, <a href="/design/">Panthera</a>.</p>
+<p><strong>Held.</strong> Raised at the making of Panthera. Borne out by <a href="/design/">Calx</a>.</p>
+<p>What would test it: a sentence sets here.</p>
+<p>Insights that reach beyond this station, each told where it stands:</p>
+<ul>
+<li><a href="/design/">The statement of a wider insight</a> Untested.</li>
+</ul>
+<h3>Raised and not held</h3>
+<ul>
+<li><p>What was proposed, and what went against it, set here.</p>
+<p>Raised at the making of Panthera.</p></li>
+</ul>
+</section></section>
 <section class="spec-section"><h2 class="label">The face alone · a page of one dial on true black, with one quiet line under it that full-screen hides</h2>
 <div class="theme-dark alone"><div class="well" style="--dial-size: 18rem"><div class="dial"><canvas data-face="/faces/salt-and-void/" data-width="426" data-height="426" data-sample="{}"></canvas></div>
 <div class="alone-line"><span class="alone-name"><a href="/design/">№ 0 Salt &amp; Void</a></span><div class="forms" role="group" aria-label="Form" hidden><button type="button" data-form="active" aria-pressed="true">Active</button><button type="button" data-form="ambient" aria-pressed="false">Ambient</button></div><button type="button" class="full">Full screen</button></div>
````

- [ ] **Step 2: Look at it** as the site serves it:

  ```sh
  (cd tools/frames && corepack pnpm install --frozen-lockfile)
  sh tools/build-tool.sh site
  target/bin/site preview
  ```

  Open `/design/` on the address it prints, wide and at 390 pixels, light and
  dark. The section reads as the page's own text, a statement heads its
  insight, and nothing scrolls sideways. The specimen's words are made up.
- [ ] **Step 3: Commit.** `git commit -m "Set a page's insights in the design, and show them in the specimen"`

### Part 3: the routine and the records

#### Task 3.1: List the words an insight shares with a private file

**Files:** create `tools/check-insight-crossing.sh`,
`tools/test/test-check-insight-crossing.sh`; modify `bin/check`.

It advises a reader and decides nothing: it exits 0 whether or not it lists a
run, and 2 when it cannot read. Its output holds a private file's words, so
its test uses made-up files only. It needs Python 3.11 or later, for
`tomllib`. What an entry holds is read from the sections the site shows, so
its Morphology, which no page shows, does not hide a run.

- [ ] **Step 1: Write the test.**

<!-- block 3.1a -->
````diff
diff --git a/tools/test/test-check-insight-crossing.sh b/tools/test/test-check-insight-crossing.sh
new file mode 100644
index 0000000000000000000000000000000000000000..7722583a3b693bff2e1689f8688257a797ff4184
--- /dev/null
+++ b/tools/test/test-check-insight-crossing.sh
@@ -0,0 +1,65 @@
+#!/bin/sh
+# Tests tools/check-insight-crossing.sh on a made-up repository.
+set -eu
+here=$(cd "$(dirname "$0")/.." && pwd)
+t=$(mktemp -d)
+trap 'rm -rf "$t"' EXIT
+mkdir -p "$t/src/tools" "$t/src/site/insights" "$t/src/entries/0-ember"
+cp "$here/check-insight-crossing.sh" "$t/src/tools/"
+script=$t/src/tools/check-insight-crossing.sh
+tab=$(printf '\t')
+
+# Of the made-up private file, one record's text holds nine words, in another
+# case and with markup, and its statement seven; the other's set-aside holds
+# eight, the fewest that are listed.
+cat > "$t/private.md" << 'EOT'
+Someone said: the lamp on the sill keeps one steady line. After that
+we spoke of rain falling over the far bank until noon came round.
+Nobody counted the seven grey stones beside the old mill.
+EOT
+cat > "$t/src/site/insights/shared-line.toml" << 'EOT'
+statement = "They spoke of rain falling over the far."
+text = """
+Ember shows it: *The lamp* on [the sill][a] [keeps](https://example.org/)
+one steady, line.
+
+[a]: https://example.org/a"""
+EOT
+cat > "$t/src/site/insights/lost-line.toml" << 'EOT'
+[[event]]
+kind = "set-aside"
+text = "It has the seven grey stones beside the old mill."
+EOT
+echo "Made up for the tests." > "$t/src/entries/0-ember/crafting.md"
+
+failed=0
+# expect <what> <code> <output> [<arg>...]: the script, run with the
+# arguments, exits with code and prints output.
+expect() {
+	what=$1 want=$2 say=$3
+	shift 3
+	set +e
+	out=$(sh "$script" "$@" 2> "$t/err")
+	code=$?
+	set -e
+	if [ "$code" != "$want" ] || [ "$out" != "$say" ]; then
+		echo "FAIL: $what: exit $code (wanted $want), printed: $out" >&2
+		sed 's/^/  stderr: /' "$t/err" >&2
+		failed=1
+	fi
+}
+lamp="shared-line${tab}text${tab}$t/private.md${tab}9${tab}the lamp on the sill keeps one steady line"
+stones="lost-line${tab}set-aside${tab}$t/private.md${tab}8${tab}the seven grey stones beside the old mill"
+
+expect "each run of eight words or more is listed, and seven are not" 0 "$stones
+$lamp" "$t/private.md"
+expect "one record alone" 0 "$lamp" --insight shared-line "$t/private.md"
+echo "As it says, the lamp on the sill keeps one steady line, always." > "$t/src/entries/0-ember/crafting.md"
+expect "a run that only an entry's Morphology holds is listed" 0 "$lamp" --insight shared-line "$t/private.md"
+mv "$t/src/entries/0-ember/crafting.md" "$t/src/entries/0-ember/synthesis.md"
+expect "a run a published entry holds is not listed" 0 "$stones" "$t/private.md"
+expect "a private file that is not there" 2 "" "$t/none.md"
+expect "a record that is not there" 2 "" --insight none "$t/private.md"
+expect "no private file" 2 ""
+[ "$failed" = 0 ] || exit 1
+echo "check-insight-crossing: ok"
````

- [ ] **Step 2: See it fail.** `sh tools/test/test-check-insight-crossing.sh`:
  there is no script to run.
- [ ] **Step 3: Write the script, and add its test to the full check.**

<!-- block 3.1b -->
````diff
diff --git a/bin/check b/bin/check
index 23d8579f5b1b058b4827672632da08c1c472d345..c129768dc22c56467d2fb0dd87d2cb50525e024d 100755
--- a/bin/check
+++ b/bin/check
@@ -2,9 +2,9 @@
 # Checks the repository, from its root: formatting, lints and tests; the
 # sitting script's tests; take-entry's and take-release's tests; the tokens'
 # contrast; the site's sources; that those sources check from the
-# tracked files alone; the link helper's tests; the guide export from its
-# committed HTML; the icons kept, which are
-# what the small mark draws; two renders alike, byte for byte, cards included; two renders alike of a
+# tracked files alone; the link helper's tests and the overlap script's; the
+# guide export from its committed HTML; the icons kept, which are what the
+# small mark draws; two renders alike, byte for byte, cards included; two renders alike of a
 # made-up Wheel with chords, which the browser tests also read; the decision
 # records against the README's index; the craft's own check and its quota
 # meter's tests; the song's
@@ -43,6 +43,7 @@ else
     exit 1
 fi
 sh tools/test/test-glossary-links.sh
+sh tools/test/test-check-insight-crossing.sh
 sh tools/test/test-adr-index.sh
 python3 craft/bin/check
 python3 craft/tools/test_circle_meter.py
diff --git a/tools/check-insight-crossing.sh b/tools/check-insight-crossing.sh
new file mode 100644
index 0000000000000000000000000000000000000000..9d7baf5fb92a9744e5d6b04f65db443e53827262
--- /dev/null
+++ b/tools/check-insight-crossing.sh
@@ -0,0 +1,113 @@
+#!/bin/sh
+# Lists each run of eight or more words that an insight's record shares with
+# a private file and that no published entry holds, so that a second reader
+# of the records knows where to look first. It decides nothing: a close
+# rewording shares no such run, and only reading finds it.
+#
+# Usage, from anywhere in the repository:
+#   sh tools/check-insight-crossing.sh [--insight <id>]... <private file>...
+#
+# With no --insight it reads every record in site/insights/. Case, markup and
+# punctuation are left out of the comparison. An entry holds a run where one
+# of the sections the site shows does; its Morphology is shown nowhere.
+# It needs Python 3.11 or later. A line is the record, its text,
+# the private file, the count of words and the words, separated by tabs. The
+# lines hold a private file's words: they stay on this host, and go into no
+# commit, patch, bead or mail.
+# Exit 0 when it has read everything, whether or not it lists a run; 2 when
+# it cannot.
+set -eu
+root=$(cd "$(dirname "$0")/.." && pwd) || exit 2
+python3 -c 'import tomllib' 2> /dev/null || { echo "check-insight-crossing: it needs Python 3.11 or later" >&2; exit 2; }
+exec python3 -I - "$root" "$@" << 'PY'
+import re
+import sys
+import tomllib
+import unicodedata
+from pathlib import Path
+
+LEAST = 8
+
+
+def fail(why):
+    print(f"check-insight-crossing: {why}", file=sys.stderr)
+    sys.exit(2)
+
+
+def words(text):
+    """The words of `text`, with no case, markup or punctuation."""
+    text = unicodedata.normalize("NFC", text).lower().replace("\u2019", "'")
+    text = re.sub(r"(?m)^ {0,3}\[[^\]]+\]:.*$", " ", text)
+    text = re.sub(r"\](?:\([^)]*\)|\[[^\]]*\])", " ", text)
+    text = re.sub(r"<[^>]*>", " ", text).replace("_", " ")
+    return re.findall(r"\w+(?:'\w+)*", text)
+
+
+def read(path):
+    try:
+        return path.read_text(encoding="utf-8")
+    except (OSError, UnicodeDecodeError) as error:
+        fail(f"{path} cannot be read: {error}")
+
+
+def runs(ours, theirs):
+    """Each longest run of LEAST words or more that both hold, once."""
+    starts = {}
+    for j in range(len(theirs) - LEAST + 1):
+        starts.setdefault(tuple(theirs[j : j + LEAST]), []).append(j)
+    end = 0
+    for i in range(len(ours) - LEAST + 1):
+        longest = 0
+        for j in starts.get(tuple(ours[i : i + LEAST]), []):
+            n = LEAST
+            while i + n < len(ours) and j + n < len(theirs) and ours[i + n] == theirs[j + n]:
+                n += 1
+            longest = max(longest, n)
+        if longest and i + longest > end:
+            end = i + longest
+            yield ours[i:end]
+
+
+root = Path(sys.argv[1])
+ids, private, args = [], [], sys.argv[2:]
+while args:
+    arg = args.pop(0)
+    if arg == "--insight":
+        if not args:
+            fail("--insight takes an id")
+        ids.append(args.pop(0))
+    elif arg.startswith("-"):
+        fail(f"no option {arg}")
+    else:
+        private.append(Path(arg))
+if not private:
+    fail("usage: sh tools/check-insight-crossing.sh [--insight <id>]... <private file>...")
+
+kept = root / "site/insights"
+records = [kept / f"{i}.toml" for i in ids] or sorted(kept.glob("*.toml"))
+if not records:
+    fail(f"no record in {kept}")
+theirs = [(path, words(read(path))) for path in private]
+published = [
+    " " + " ".join(words(read(path))) + " "
+    for path in sorted((root / "entries").glob("*/*.md"))
+    if path.name != "crafting.md"
+]
+for path in records:
+    try:
+        record = tomllib.loads(read(path))
+    except tomllib.TOMLDecodeError as error:
+        fail(f"{path} is not TOML: {error}")
+    texts = [(name, record[name]) for name in ("statement", "text", "test") if name in record]
+    texts += [("set-aside", e["text"]) for e in record.get("event", []) if "text" in e]
+    for name, text in texts:
+        for file, held in theirs:
+            for run in runs(words(text), held):
+                shared = " ".join(run)
+                if not any(f" {shared} " in entry for entry in published):
+                    print(path.stem, name, file, len(run), shared, sep="\t")
+print(
+    f"check-insight-crossing: records read {len(records)}, private files read {len(private)}",
+    file=sys.stderr,
+)
+PY
````

- [ ] **Step 4: See it pass.** `sh tools/test/test-check-insight-crossing.sh`
  ends with its `ok` line.
- [ ] **Step 5: Commit.** `git commit -m "List the words an insight shares with a private file"`

#### Task 3.2: Record the decision

**Files:** create the ADR; modify ADR 0013 and the README's index. Take the
number as the planning decisions say.

- [ ] **Step 1: Write the record, ADR 0013's exception, and the index.**

<!-- block 3.2b -->
````diff
diff --git a/README.md b/README.md
index 184237d32ffb50593fe3447e52631eeff1ecaed7..ebf97572a79865762a5bf370e50cb8e82878d361 100644
--- a/README.md
+++ b/README.md
@@ -475,6 +475,7 @@ numbers.

 | ADR | Title | Date | Status |
 | --- | --- | --- | --- |
+| [0047](docs/adr/0047-an-insight-of-the-wheel-s-workings-is-a-record-of-its-own-shown-where-its-stations-stand.md) | An insight of the Wheel's workings is a record of its own, shown where its stations stand | 2026-12-23 | Accepted |
 | [0046](docs/adr/0046-a-face-evokes-and-never-asks-the-wearer-to-act.md) | A face evokes and never asks the wearer to act | 2026-12-20 | Accepted |
 | [0045](docs/adr/0045-a-correspondence-table-enters-by-admission-after-its-back-test.md) | A correspondence table enters by admission after its back test | 2026-12-19 and 2026-12-22 | Accepted |
 | [0044](docs/adr/0044-the-wheel-keeps-a-library-of-its-source-texts.md) | The Wheel keeps a library of its source texts | 2026-12-19, 2026-12-20, and 2026-12-22 | Accepted |
@@ -507,7 +508,7 @@ numbers.
 | [0017](docs/adr/0017-whether-a-working-clears-or-charges-is-said-once-by-the-strand-it-stands-in.md) | Whether a working clears or charges is said once, by the strand it stands in | 2026-12-05 | Superseded in part |
 | [0016](docs/adr/0016-an-entry-proceeds-from-what-can-be-checked-to-what-was-observed-and-nothing-on-the-site-is-folded.md) | An entry proceeds from what can be checked to what was observed, and nothing on the site is folded | 2026-12-03 | Superseded in part |
 | [0014](docs/adr/0014-the-site-keeps-nothing-that-is-no-longer-true.md) | The site keeps nothing that is no longer true | 2026-12-02; amended 2026-12-05, 2026-12-09, 2026-12-12, and 2026-12-16 | Accepted, amended |
-| [0013](docs/adr/0013-a-face-of-the-wheel-is-a-sibling-at-its-station-or-has-no-station-yet.md) | A face of the Wheel is a sibling at its station, or has no station yet | 2026-12-02; amended 2026-12-16 | Accepted, amended |
+| [0013](docs/adr/0013-a-face-of-the-wheel-is-a-sibling-at-its-station-or-has-no-station-yet.md) | A face of the Wheel is a sibling at its station, or has no station yet | 2026-12-02; amended 2026-12-16 and 2026-12-23 | Accepted, amended |
 | [0011](docs/adr/0011-a-song-s-audio-is-kept-outside-the-repository-and-named-by-its-bytes.md) | A song's audio is kept outside the repository and named by its bytes | 2026-12-02; amended 2026-12-16 | Accepted, amended |
 | [0010](docs/adr/0010-an-entry-leads-with-the-experience-and-folds-its-provenance.md) | An entry leads with the experience, and its provenance is folded | 2026-12-02 | Superseded in part |
 | [0009](docs/adr/0009-agents-are-first-class-visitors-and-the-site-serves-them-at-full-depth.md) | Agents are first-class visitors, and the site serves them at full depth | 2026-12-02 | Accepted |
diff --git a/docs/adr/0013-a-face-of-the-wheel-is-a-sibling-at-its-station-or-has-no-station-yet.md b/docs/adr/0013-a-face-of-the-wheel-is-a-sibling-at-its-station-or-has-no-station-yet.md
index 0981ae1a4380cf927331df66288ab73b95ce4022..15a8517def4abc5a1fc581eb0a7ff478410560eb 100644
--- a/docs/adr/0013-a-face-of-the-wheel-is-a-sibling-at-its-station-or-has-no-station-yet.md
+++ b/docs/adr/0013-a-face-of-the-wheel-is-a-sibling-at-its-station-or-has-no-station-yet.md
@@ -4,7 +4,7 @@ Date: 2026-12-02

 ## Status

-Accepted, amended 2026-12-05, 2026-12-06, and 2026-12-16.
+Accepted, amended 2026-12-05, 2026-12-06, 2026-12-16, and 2026-12-23.

 Amended 2026-12-16 by [ADR 0034](0034-the-map-and-the-thread-are-separate.md). A face apart keeps its Thread identity and records its casting station by slug.

@@ -28,6 +28,18 @@ whose reasons were that siblings share an archetype and little else on
 their pages, and that one page for a station would tend to make the
 first casting the root. Chosen over one page of analysis for a station.

+Amended 2026-12-23: the operator decided (15:18Z) that a reader meets an
+insight of the Wheel's workings on the page of the station or pass it
+belongs to, over a page for each insight and over no showing at all, taking
+longer pages as the cost
+([ADR 0047](0047-an-insight-of-the-wheel-s-workings-is-a-record-of-its-own-shown-where-its-stations-stand.md)).
+This is one exception to the amendment of 2026-12-05, whose words are kept
+above: an insight of a station's workings stands on the station's page. The
+rest of that amendment holds as written. Each face keeps its own entry, the
+Field notes stand in the entry of the face worn, and nothing is put back into
+an earlier entry. The reason given then stays as a rule of the insights: none
+ranks one face of a station above another, or makes one the root of the rest.
+
 Amended 2026-12-06: the operator decided (17:14Z) that the Wheel's map has
 a page of its own, at `/wheel/`. Reason: it deserves its own page, and the
 home page's welcome then has a clean place to point to. The section of the
diff --git a/docs/adr/0047-an-insight-of-the-wheel-s-workings-is-a-record-of-its-own-shown-where-its-stations-stand.md b/docs/adr/0047-an-insight-of-the-wheel-s-workings-is-a-record-of-its-own-shown-where-its-stations-stand.md
new file mode 100644
index 0000000000000000000000000000000000000000..df315bbf647ea2c6b3b5b39afef70dba79135bd2
--- /dev/null
+++ b/docs/adr/0047-an-insight-of-the-wheel-s-workings-is-a-record-of-its-own-shown-where-its-stations-stand.md
@@ -0,0 +1,49 @@
+# 47. An insight of the Wheel's workings is a record of its own, shown where its stations stand
+
+Date: 2026-12-23
+
+## Status
+
+Accepted
+
+Amends [ADR 0013](0013-a-face-of-the-wheel-is-a-sibling-at-its-station-or-has-no-station-yet.md):
+an insight of a station's workings stands on the station's page.
+
+## Context
+
+Formulating a working shows things that no one working holds: how its face
+stands to the station's other faces, to the other stations of its pass, and
+to the Wheel. They are kept raw and private at a circle's closing. The
+[design](../superpowers/specs/2026-12-23-formulation-insights-shown-design.md)
+gives how they reach a reader.
+
+## Decision
+
+### Where a reader meets one, decided by the operator
+
+On 2026-12-23 (15:18Z) the operator decided that a reader meets an insight on
+the page of the station or pass it belongs to. Chosen over a page for each
+insight and over no showing at all, taking longer pages as the cost.
+
+### Its record, home, and standing
+
+An insight is a file under `site/insights/`, apart from a claim and a lens. It
+names the stations it is about and the published castings it rests on. Its
+home is derived from them: the smallest unit of the Map that holds every
+station it is about. Its standing is derived from its events: untested, held,
+or did not hold. One that did not hold is no longer asserted, and stays as a
+sentence that reports the result. Each home has a bound.
+
+The reader's text is written after publication. What it says of a casting can
+be checked in that casting's entry, and what it concludes is the Wheel's own,
+marked by its standing and its test. A second reader reads it beside the
+private sources before it is published.
+
+## Consequences
+
+- A station's page now carries statements about the station as a whole.
+- A record survives a change of the Map, since it holds no number and no
+  path. Its home moves with its stations, and an outside link to its old
+  place lands on that page without its fragment.
+- The site gains a routine, [docs/insights.md](../insights.md), that follows
+  each published entry and each correction of one.
````

- [ ] **Step 2: Check.** `sh tools/test/test-adr-index.sh` ends `all ok`. Read
  the two records against section 5: the exception is as narrow as it says,
  and ADR 0013's amendment of 2026-12-05 is kept whole.
- [ ] **Step 3: Commit.** `git commit -m "Record that an insight is shown where its stations stand"`

#### Task 3.3: Write the routine and the reference

**Files:** create `docs/insights.md`; modify `docs/new-entry.md`,
`docs/site.md`, `README.md`, `craft/glossary/glossary-pass/SKILL.md`.

`docs/site.md` states what the tool of parts 1 and 2 does, so this task may be
written at any time and lands with them.

- [ ] **Step 1: Write them.**

<!-- block 3.3b -->
````diff
diff --git a/README.md b/README.md
index ebf97572a79865762a5bf370e50cb8e82878d361..9e9b4a2368d93c2a3c1f6e28f020a33beced5fae 100644
--- a/README.md
+++ b/README.md
@@ -335,8 +335,8 @@ this form serves: “Tincture” by pentaxis93, from
 | `wheel/` | The Escape Wheel's 25 prayers and their manifest, in [Prayer Wheel](https://weforge.build/nodes/seed.weforge.build/rad:z3V6mdzcLjXgLXF8PJ9e7HXZFkLJw)'s format ([wheel/docs/README.md](wheel/docs/README.md)). |
 | `design/` | The design system's tokens, components, fonts, mark, icons, and specimen ([design/README.md](design/README.md)). |
 | `guides/` | The editable HTML source of [The First Turn's listener's guide](guides/the-first-turn.html). |
-| `site/` | The site's settings, page template, copy, glossary, and scripts for the faces, search, sharing, and statistics. `site.toml` names the paths at which the host serves audio and [counts](docs/site.md#statistics). `site/wheel/` gives the Hub and the four Quarters, their anchor seeds, passes, and stations in order. `site/tags.toml` gives the display forms of tags whose wording differs from their names in the source. |
-| `tools/` | The Rust programs `tokens`, `site`, `song-release`, and `starter-kit`, the scripts `take-entry.sh` and `take-release.sh`, the browser driver that draws frames, and the tools that unpack, check, and measure faces. |
+| `site/` | The site's settings, page template, copy, glossary, and scripts for the faces, search, sharing, and statistics. `site.toml` names the paths at which the host serves audio and [counts](docs/site.md#statistics). `site/wheel/` gives the Hub and the four Quarters, their anchor seeds, passes, and stations in order. `site/tags.toml` gives the display forms of tags whose wording differs from their names in the source. `site/insights/` holds what formulating the workings has shown of the Wheel's structure, one file each ([docs/site.md](docs/site.md#the-insights)). |
+| `tools/` | The Rust programs `tokens`, `site`, `song-release`, and `starter-kit`, the scripts `take-entry.sh`, `take-release.sh`, and `check-insight-crossing.sh`, the browser driver that draws frames, and the tools that unpack, check, and measure faces. |
 | `tools/course/` | The Guided Practice service, the tool for preparing a private edition, the database migrations, and the test fixture. [docs/course.md](docs/course.md) gives the release procedure. |
 | `craft/` | The [style atlas](craft/skills/pujie-sigils/references/style_atlas.md), the [sound atlas](craft/skills/suno-sigils/references/sound_atlas.md), the circle's skills, the voice reference, the skills for editing prose and checking the glossary, and the craft's own rules and check ([craft/README.md](craft/README.md), [ADR 0025](docs/adr/0025-the-craft-is-kept-in-this-repository-and-a-commit-is-checked-by-the-rules-it-holds.md)). |
 | `proof/`, `vendor/wff_web/` | The browser page that draws a kept face without a build, and the [pinned renderer](vendor/wff_web/README.md). |
@@ -445,6 +445,9 @@ target/bin/site publish                # canonical main's rendering, to pages

 [docs/new-entry.md](docs/new-entry.md) gives the maintainer's route
 from the notice of a finished working to its entry on the site.
+[docs/insights.md](docs/insights.md) gives the routine that follows it, which
+carries what a formulation showed of the Wheel's structure to the pages of
+the stations it is about.
 `tools/take-entry.sh` and `tools/take-release.sh` need access to a
 private repository. Copying a new face from a watch takes `adb`, the
 Android Debug Bridge, and a watch paired for wireless debugging.
diff --git a/craft/glossary/glossary-pass/SKILL.md b/craft/glossary/glossary-pass/SKILL.md
index c4b5bc24449db340141e43c0d3736e691ec594ae..16540c79565465e19592425e2b2def938643c71f 100644
--- a/craft/glossary/glossary-pass/SKILL.md
+++ b/craft/glossary/glossary-pass/SKILL.md
@@ -221,8 +221,8 @@ session has opened it and found the term.
    hyphen and all, with the plain form where an entry may write it so. The
    operator's guard applies: a word that is also common English takes only its
    technical phrase. The test is made on the site and not in the head. Search
-   `entries/`, `site/copy/` and `site/wheel/` for the bare word, read each
-   place it stands, and keep the bare form only where every use is the term.
+   `entries/`, `site/copy/`, `site/insights/` and `site/wheel/` for the bare
+   word, read each place it stands, and keep the bare form only where every use is the term.
    No form is a working's bare name, since the term would then take that
    name's links from the Wheel.

diff --git a/docs/insights.md b/docs/insights.md
new file mode 100644
index 0000000000000000000000000000000000000000..823f1314a8669d2f7344820d891d4fcc2b214a59
--- /dev/null
+++ b/docs/insights.md
@@ -0,0 +1,343 @@
+# The insights pass
+
+Formulating a working shows things about the Wheel's structure that no one
+working holds. A circle keeps them raw and private when it closes. This
+page is the routine that carries what is a reader's from there to the page
+of the station or pass it belongs to. [site.md](site.md#the-insights) says
+what a record holds, where the site shows it, and what `site check` holds it
+to. [ADR 0047](adr/0047-an-insight-of-the-wheel-s-workings-is-a-record-of-its-own-shown-where-its-stations-stand.md)
+records the decision.
+
+A hand runs the pass for one casting, under a charge of its own. It is not
+the hand that carries the entry: that one reads only a working's `entry/`
+([new-entry.md](new-entry.md#2-read-the-workings-folder)), and this one
+reads the raw insights. It keeps no store beyond files in the two
+repositories.
+
+## When a pass is due
+
+- **An entry goes live.** The live notice of
+  [new-entry.md](new-entry.md#9-merge-and-publish) names the pass as due for
+  the casting. The liaison hands it to the Mayor, who opens it as any other
+  piece of work, with a charge that names this page, the casting, and its
+  working's folder.
+- **A published entry is corrected, or passed again against the voice.** The
+  hand that changes the entry does the re-reading in that change
+  ([After a change to an entry](#after-a-change-to-an-entry)).
+- **The Map moves.** A home is worked out from the Map, so a move can take an
+  insight to another page, put a home over its bound, or leave a `scope`
+  narrower than its stations. The change that moves the Map runs
+  `site check` and settles what it finds
+  ([When the Map moves](#when-the-map-moves)).
+
+## What stays private
+
+- Nothing of a raw insight enters a commit, a patch, a bead, or a mail other
+  than to the liaison and the Mayor, and a mail names a raw insight by its
+  file, capture, and ordinal alone. The captures stay on this host. No other
+  machine and no service receives one. The second reader runs here too, and
+  what its model is given is the one exception.
+- The names of a casting's file and folder are private too until its entry
+  is published.
+- The output of the overlap script holds a private file's words, and stays
+  in the pass's scratch directory.
+- A record's wording is private until the second reader has passed it. Until
+  then it is rendered into the scratch directory, and never by
+  `site preview`, which serves other devices.
+
+## 1. Take the captures
+
+Work from the root of a checkout of this repository, on a branch from `main`.
+Make a private scratch directory outside every repository, and take the
+captures and their ledgers alone:
+
+```sh
+umask 077
+scratch=$(mktemp -d)
+private=$scratch/private
+git -c credential.helper= -c 'credential.helper=!gh auth git-credential' \
+    clone --quiet --filter=blob:none --no-checkout \
+    https://github.com/pentaxis93/sigil-workings.git "$private"
+git -C "$private" config credential.helper '!gh auth git-credential'
+git -C "$private" sparse-checkout init --no-cone
+git -C "$private" sparse-checkout set '/workings/*/formulation-insights.*' '/research/'
+git -C "$private" checkout --quiet
+git -C "$private" ls-tree --name-only HEAD workings/
+```
+
+The last command lists the workings' folders by name. A folder's name holds
+its station's, so the station's folders are those that hold the station's
+key, its unpublished castings among them. Where a name leaves it unclear, ask
+the Mayor.
+
+The pass reads, and reads nothing else of a working's folder:
+
+- the captures in every folder of the casting's station;
+- in `research/`, each raw insight that no ledger line names, whether or not
+  its file has a ledger;
+- each capture, wherever it stands, whose ledger has a line that `waits`;
+- every record in `site/insights/` that stands, since a new casting may test
+  an insight told anywhere;
+- the published entries, on the site.
+
+A casting that has no station has no station's captures. Its pass reads the
+capture in its own folder, and the rest of the list.
+
+A capture may be older than the form the closing skill now gives it. Where it
+leaves something out, such as what an insight rests on, take that as not
+recorded, and find it in the entries or let the insight wait.
+
+**Reconcile first.** For each ledger line that names a record, find the event
+its note gives in that record on `main`:
+
+- it is there: the line is true;
+- it is in an open patch: leave it to that pass;
+- the record left the site after the line was written
+  (`git log --diff-filter=D -- site/insights/<id>.toml` shows it): the line
+  says `retired` now;
+- otherwise the work did not land. Do it again, or put the line back to what
+  it was.
+
+## 2. List every raw insight
+
+A file can hold several captures. List every raw insight of the station's
+captures and of `research/` that no ledger line names, each by its file, its
+capture, and its ordinal in the capture. A capture is named by its date. A
+second one of the same date in one file takes `b` after it, the next `c`; the
+first keeps the bare date, so no line already written changes. Add each one
+that waits elsewhere. Each gets a line in the ledger. What a capture holds
+outside its insights, such as a list of open questions, supports them and
+gets none.
+
+Where a record takes in an insight from another station's capture, give that
+insight its line now. The rest of that capture is for its own station's pass:
+a capture is done when each of its insights has a line.
+
+## 3. Sort each one
+
+| Sort | What it is | Its ledger word |
+| --- | --- | --- |
+| A reader's | It says something of how faces, stations, or passes stand to each other, and each casting it rests on is published | `shown` |
+| One that waits | A casting it rests on is not published, or its home is full | `waits` |
+| The craft's | It is about how to formulate or how to run a circle. Its place is a note to the liaison | `craft` |
+| The entry's | It is about one working alone, whose entry holds it, or it reads a tradition's text, which is the account's and the entries' | `entry` |
+| Private | It stands only on private practice, or on what was said in confidence | `private` |
+
+For each record that stands, ask whether the new casting bears it out, calls
+for its words to change, or goes against it.
+
+**An event of a making** needs three things: the casting was formulated after
+the record's present words, which the private record shows; the casting's
+published entry shows what the record's `test` asks about; and the second
+reader finds both. Where the entry shows what the test says would go against
+the statement, the insight did not hold. Where it could have gone against the
+statement and did not, the casting bears it out. Where it does not touch the
+question, there is no event.
+
+**An event of a wear** is recorded only at the operator's word, given in a
+later casting's insights or to the liaison. Whether a wear bore something out
+is a judgment about what was observed, and what was observed is the
+operator's ([ADR 0036](adr/0036-published-entries-are-revised-under-change-warrant.md)).
+
+**A `set-aside`** needs the evidence that an event of its kind would need, or
+the finding of a correction's re-reading.
+
+## 4. Write each record whole
+
+Write each reader's insight as a file, `site/insights/<id>.toml`, by
+[site.md](site.md#the-insights). Write it from the published entries: the
+raw insight says where to look, and none of its sentences is carried or
+closely reworded.
+
+- **The evidence** is what a reader can find in the entry of the casting
+  named, in the entry's terms and no further.
+- **The conclusion** is the Wheel's own and may go beyond any one entry. Its
+  standing and its test stand beside it, and they carry the caution, so the
+  text adds no general sentence of doubt. What says something particular
+  about the evidence stays.
+- **The test** names what a later casting would have to show to go against
+  the statement.
+- **A new event** is added after the last. A rewording changes the words and
+  adds `reworded` in one change, and the old words leave. A `set-aside`
+  removes the statement, the text, `rests`, and the test, and its own text
+  reports in a sentence what was proposed and what went against it.
+- **`scope`** is written only where the home should be wider than the
+  stations give.
+- **`on`** is the day the change goes live, in UTC. Set it again just before
+  the merge. Where the publish then passes midnight, the date stands.
+
+**The bound.** A station's page holds six insights that stand, and a pass's
+section, a domain's page, and the Wheel's page hold four each. Each holds
+three lines that did not hold. Where a new insight would pass the bound, join
+two that say one thing into one record, with a `reworded` event, or let the
+new one wait and tell the liaison that the home is full. Nothing leaves
+because it is old, and an untested insight is never dropped for one that
+held. A `set-aside` is never refused: where it makes a fourth line, the line
+that has stood longest leaves in the same change, by the day of its
+`set-aside` event and then by its id. Git keeps it. Moving a bound is the
+liaison's decision, made with the full page in view.
+
+## 5. Check
+
+Build the tool from this checkout and check the records. Then render them
+where no other device is served:
+
+```sh
+sh tools/build-tool.sh site
+target/bin/site check
+target/bin/site render --preview --out "$scratch/render"
+```
+
+Run the glossary pass on the records
+([its skill](../craft/glossary/glossary-pass/SKILL.md)): every term of art in
+one is in the glossary. Read each record in the render, on its home's page and
+in the twin. Where the glossary marks a common word as a term the record does
+not mean, the word changes.
+
+Then run the overlap script on the records this pass wrote or changed and the
+private files it read, each named. With `ids` and `files` holding them, one
+to a line:
+
+```sh
+set --
+while read -r id; do set -- "$@" --insight "$id"; done < "$scratch/ids"
+while read -r file; do set -- "$@" "$file"; done < "$scratch/files"
+sh tools/check-insight-crossing.sh "$@" > "$scratch/crossing.txt"
+```
+
+It lists each run of eight or more words that a record shares with a private
+file and no published entry holds. It shows the second reader where to look
+and decides nothing: it cannot see a close rewording. A pass that wrote or
+changed no record has nothing to compare, and goes to
+[the ledger](#7-write-the-ledger).
+
+## 6. The second reader
+
+A model of another family than the hand's reads the records beside the
+private files, the entries, the overlap script's list, and the voice
+reference (`craft/voice/voice.md`) with its companion. It runs on this host,
+and its run changes no file. It answers for each record, with the place of
+each fault:
+
+1. Can each thing the record says of a casting be found in that casting's
+   published entry, and does the text say it in the entry's terms and no
+   further?
+2. Does the statement read as a conclusion of the Wheel's own, and does the
+   test name something that would go against it?
+3. Is the statement one sentence, the test one, and a `set-aside`'s text one?
+   The tool counts words and not sentences.
+4. Is any sentence a quotation or a close rewording of a sentence in a
+   private file? Is any voice of a formulation named?
+5. Does it speak of the Wheel's structure alone, with no cause, no effect on
+   a wearer, and no benefit?
+6. Does it restate what a wear showed? A wear is a link to the entry's Field
+   notes, which the site makes from a `wear` event.
+7. Does it hold anything of an entry's Morphology or Cognitive instructions
+   ([ADR 0031](adr/0031-an-entry-s-morphology-stays-in-its-source-and-no-surface-shows-it.md))?
+8. Is a tradition's claim attributed, with its place in the source, and a
+   crossing of traditions declared as one?
+9. Does any line rank one face of a station above another, or root one in
+   another ([ADR 0013](adr/0013-a-face-of-the-wheel-is-a-sibling-at-its-station-or-has-no-station-yet.md))?
+10. For each new `bore-out`, and each new `set-aside` that names a casting:
+    was the casting formulated after the record's words, does its entry show
+    what the test asks about, and does it fall on the side the event says? For
+    an event of a wear, is it at the operator's word? For a `set-aside` that
+    names none, does the corrected entry no longer show what the record
+    rested on?
+11. Where a claim is attached to the page the record is told on, to a station
+    it is about, or to an entry it rests on, do the two say one sentence
+    twice?
+12. Does each sentence hold to the voice reference?
+
+Mend what it finds, and have the mended records read again.
+
+## 7. Write the ledger
+
+Beside each capture read, write or amend its ledger: the capture's file with
+`.carried` in place of `.md`, as `formulation-insights.carried`. It has one
+line for each raw insight, by capture and ordinal:
+
+```text
+2027-01-10 1 shown shared-line # raised 2027-01-20
+2027-01-10 2 waits # for a third face at its station
+2027-01-10 3 craft
+2027-01-10b 1 shown shared-line other-line # bore-out 2027-02-02
+2027-01-10b 2 retired lost-line # 2027-03-01
+```
+
+The words are those of step 3, and `shown` is followed by each record's id. A
+note follows a `#`: for `shown`, the event the insight gave the record and its
+day, which the next pass looks for, and for `waits`, what it waits for. When
+two records are joined, the lines of both name the one that remains. When a
+record leaves the site, its lines say `retired` with its id. The ledgers are
+the pass's one write in that repository.
+
+The ledgers are pushed at one moment: after the patch is approved and has
+passed its checks, and just before it merges (step 8).
+
+## 8. Approve, patch, and publish
+
+The liaison approves the records' text, with the second reader's findings
+beside it. The operator sees the result live, and corrects it.
+
+One pass is one patch and one publish, and passes land one at a time:
+
+1. Open the patch by the radicle skill. Rebase it on `main`, take the private
+   clone to its branch's head, and read both again: the records and the
+   ledger lines another pass has landed since. Where that changes a record,
+   go back to step 5 with it. Run `target/bin/site check`, set each `on`, and
+   run `bin/check`.
+2. Commit the ledgers in the scratch clone, with a message that names no
+   insight, and push them, outside the circle's hours, since a circle pushes
+   to the same branch as it works. Where the push is refused, fetch, rebase,
+   read the lines that moved, and push again.
+3. Merge the patch at once, and publish from canonical `main`
+   ([site.md](site.md#publishing)). Where the merge is refused because `main`
+   moved, rebase and merge again. Where the patch is given up, revert the
+   ledgers' commit the same day.
+
+A pass that changes no record makes no patch, and pushes the ledger lines
+that are due.
+
+## 9. Report
+
+Mail the liaison what was shown, with each page's address; what changed
+standing; what waits, and for what; and what went to the craft. Name a raw
+insight by its file, capture, and ordinal alone. The first pass that follows
+a newly published entry, and not the carrying over of what was kept before,
+says so: it is the routine's first run in the ordinary course. Then remove
+the scratch directory.
+
+## After a change to an entry
+
+A correction of a published entry, and a pass of one against the voice, can
+take away what a record rests on. In the same change, and under its warrant,
+find each record that names the face in any of its keys:
+
+```sh
+grep -lE "[\"']<face>[\"']" site/insights/*.toml
+```
+
+Read each against the entry as it now stands. Reword the record, or set it
+aside, where the entry no longer shows what the record says. Where what an
+event rested on is gone, such as the Field notes of a `wear`, the event leaves
+with it: a record keeps nothing that is no longer true
+([ADR 0014](adr/0014-the-site-keeps-nothing-that-is-no-longer-true.md)), and
+Git keeps what it was. A second reader answers the questions of
+[step 6](#6-the-second-reader) that need no private file.
+
+This change writes no ledger. Where it takes a record off the site, the next
+pass's reconciling finds that and marks the lines.
+
+## When the Map moves
+
+The change that moves the Map runs `target/bin/site check` with the records
+then on `main`, and settles each thing it finds:
+
+- **A home over its bound** is settled by [the bound](#4-write-each-record-whole).
+- **A `scope` now narrower than its stations** is taken out, or widened. The
+  home the stations give is then wide enough, and no word changes.
+- **An id that another anchor of its new page has** changes, and the ledger
+  lines that name it are listed for the next pass.
+
+A second reader reads each record whose home moved or whose words changed.
diff --git a/docs/new-entry.md b/docs/new-entry.md
index 7f3c47a1fee1ae476477a6c3134392fc4d56a60f..c66ec1bd002ecc8d03dead092986708ca77018f1 100644
--- a/docs/new-entry.md
+++ b/docs/new-entry.md
@@ -806,7 +806,8 @@ has a song, place it between the two
 live site does not serve. The entry is live when
 `https://escapewheel.org/entries/<n>-<face>/` serves it; mail the
 liaison with notification that it is live, giving its address and the glossary pass's report,
-naming any term still unread (step 7). A fix found afterward is a new
+naming any term still unread (step 7). The notice names
+[the insights pass](insights.md) as due for the casting. A fix found afterward is a new
 patch, merged and published the same way. Once the live notice is sent,
 remove the exact inward archive taken for the entry and its scratch copy.

@@ -895,8 +896,9 @@ limit.
   after. It rewords or removes a claim about the Wheel's structure, and
   never what was seen, felt, or done in a wear.
 - **The entry alone is edited.** The change edits `entries/<n>-<face>/`,
-  and the Wheel's sources where the correction is of a station's faces,
-  and nothing in `sigil-workings`: a working's drafts are not the
+  the Wheel's sources where the correction is of a station's faces, the
+  records of `site/insights/` that rest on what it changes, and nothing in
+  `sigil-workings`: a working's drafts are not the
   published text, and are not brought level with it.
 - **`corrected` is set** in the entry's `entry.toml` to the day the
   correction goes live, which moves its feed item's `<updated>`
@@ -911,6 +913,10 @@ limit.
 - **A face that leaves a station takes others with it.** Where a face
   leaves a station, each entry whose feed item named it in its chord's line
   takes `corrected` too, since its item changes with it.
+- **The insights that rest on it are read again.** Each record that names the
+  face is read against the corrected entry, and reworded or set aside where
+  the entry no longer shows what it says, in the same change
+  ([insights.md](insights.md#after-a-change-to-an-entry)).

 Then check, patch, merge, and publish as steps 8 and 9 give them.

@@ -941,6 +947,7 @@ re-pass of voice, the operator's decision of 5 December 2026, recorded in
   read again.
 - **`corrected` is set,** the links are listed, and nothing in
   `sigil-workings` is edited, as for a correction.
+- **The insights that rest on it are read again,** as for a correction.
 - **A second reader reads it before it lands:** a reader other than the
   session that passed it, the published text beside the new, for
   anything added and for any observation changed.
diff --git a/docs/site.md b/docs/site.md
index bb237fcfef37e5acd313f0fe8aff917f840575c7..4320030d7499f16c9b06b56947ebdfce93f9605f 100644
--- a/docs/site.md
+++ b/docs/site.md
@@ -1040,7 +1040,9 @@ a return goes after the faces of the station's earlier castings. The list
 is the one record of casting order here, settled at the operator's word as
 `seq` is: the site reads no order from a face's published day or from its
 working's folder, and a face's published day need not follow its casting.
-No source says how one face of a station stands to another.
+No source ranks one face of a station above another, or roots one in
+another. An [insight](#the-insights) may say what each face holds beside its
+siblings.

 A face belongs at a station when to wear it is to wear the station: it
 holds the station's one archetype. All the faces of a station pass that
@@ -1086,6 +1088,107 @@ is [Chords on the Wheel](superpowers/specs/2026-12-01-wheel-chords-design.md),
 and [ADR 0008](adr/0008-a-station-of-the-wheel-holds-its-faces-as-a-chord.md)
 records the decision.

+### The insights
+
+An insight is something that formulating the Wheel's workings has shown of its
+structure, and that no one working holds. It is one file,
+`site/insights/<id>.toml`, and [insights.md](insights.md) is the routine that
+writes it. It is no claim about a destination and no lens. The operator
+decided on 23 December 2026 that a reader meets one on the page of the
+station or pass it belongs to
+([ADR 0047](adr/0047-an-insight-of-the-wheel-s-workings-is-a-record-of-its-own-shown-where-its-stations-stand.md)).
+A made-up one:
+
+```toml
+about = ["alder", "birch"]
+statement = "The faces of Alder and Birch keep one horizon line between them."
+text = """
+Ember sets its horizon a third of the way up the dial, and Brine sets it at
+the same height. Neither working's account names the other.
+"""
+rests = ["ember", "brine"]
+test = "A third face at either station that sets its horizon elsewhere would go against it."
+
+[[event]]
+kind = "raised"
+at = "brine"
+on = 2027-01-10
+
+[[event]]
+kind = "bore-out"
+by = "lantern"
+how = "making"
+on = 2027-02-02
+```
+
+The id is lower-case words joined by hyphens, with no digit. It is the
+insight's anchor on its page and in the page's twin.
+
+| Key | What it holds |
+| --- | --- |
+| `about` | The stations it is about, each by its key: its `anchor`, or its name as an anchor. Not the library's form, which puts the domain before it |
+| `scope` | Optional: `pass`, `domain`, or `wheel`, a home wider than `about` gives. One equal to that home changes nothing, and a narrower one is refused |
+| `statement` | The conclusion, as one plain sentence of at most 160 characters |
+| `text` | The evidence, casting by casting, in Markdown with no heading, at most 120 words |
+| `rests` | The castings the present words rest on, each by its directory under `faces/` |
+| `test` | What a later casting would have to show to go against it: one sentence, in one paragraph of at most 40 words |
+| `[[event]]` | Its history, in order. Each has a `kind` and `on`, the day it entered the site |
+
+| `kind` | Its keys | What it says |
+| --- | --- | --- |
+| `raised` | `at` | The casting it was raised at. Exactly one, and first |
+| `bore-out` | `by`, `how` | A later casting bore the present words out, in its `making` or its `wear` |
+| `reworded` | `after` | The words were changed after that casting. The new words stand in the record, and the old ones leave |
+| `set-aside` | `text`; and `by` with `how`, or neither | It did not hold. The text reports what was proposed and what went against it, in one paragraph of at most 60 words. Last, and final: `statement`, `text`, `rests`, and `test` leave with it |
+
+**Its standing** is worked out and typed nowhere. A `set-aside` makes it one
+that did not hold. Otherwise a `bore-out` after the last `raised` or
+`reworded` makes it held, and with none it is untested.
+
+**Its home** is worked out too: the smallest unit of the Map that holds every
+station it is about. Each insight is told in full there and nowhere else.
+
+| It is about | Its home | Where it stands there | How many |
+| --- | --- | --- | --- |
+| One station | The station's page | After the workings | 6 |
+| Stations of one pass | The pass, on its domain's page | After the pass's stations | 4 |
+| Stations of one domain, in no one pass | The domain's page | Before the passes | 4 |
+| Stations of several domains | The Wheel's page | Last, under the map | 4 |
+
+Each home also shows at most three that did not hold. A home needs a page, so
+an insight about one station is refused where that station has no page, which
+takes both an account and a `seq`. Where an insight that stands has a home
+that is not a station's page, each station it is about that has a page shows
+one line: the statement, as a link to it, and its standing. One that did not
+hold is told at its home alone.
+
+A home shows its insights by the day each was raised on the site, and those
+of one day by their ids. That order ranks nothing.
+
+`site check` refuses a record that breaks its form, and one that
+
+- names a face the site does not publish: a station's `faces` or `apart.toml`
+  lists each one named;
+- is borne out by a casting it rests on, by one that an earlier event names,
+  or by one cast before such a casting at the same station, since none of
+  these was formulated after the words it would bear out;
+- names a wear of a face whose entry has no Field notes;
+- holds `№`, a pass's number, or a working's `#` number, which can move, or
+  links to a page of the Wheel or an entry, which the site links from the
+  names instead, or by an address that is not whole;
+- takes for its id another anchor of its page, or one that begins with
+  `foot-`, as the footer's do;
+- puts its home over its bound.
+
+The tool counts characters, words, and paragraphs. That a statement, a test,
+or the text of a `set-aside` is one sentence is left to
+[the second reader](insights.md#6-the-second-reader), as is all that a record
+says.
+
+The voice, the glossary, the library's citations, and the search read an
+insight as they read the rest of its page. No feed, card, description, or row
+of Statistics names one.
+
 ### A face with no station

 A face of the Wheel is at a station, or it is of the Wheel with no station
````

- [ ] **Step 2: Check.** `python3 craft/bin/check` passes. Once 2.1 and 3.2 are
  in the branch, read `docs/site.md`'s new section against `insight.rs`: every
  limit and refusal it states is the tool's, and each link lands.
- [ ] **Step 3: Commit.** `git commit -m "Give the insights pass its routine and the record its reference"`

### Merging and publishing patch A

- [ ] Rebase on canonical `main`. Take the ADR's number again.
- [ ] Render the branch's tree with the tool as `main` has it and with the
  branch's, and compare. The tree holds no record yet, so nothing differs.
  This proves section 4's "byte for byte" of the tool. Beside `main`'s own
  render, each page also names the stylesheet by its new bytes, and
  `docs/`'s text is on no page.

  ```sh
  out=$(mktemp -d); here=$PWD
  sh tools/build-tool.sh site
  git worktree add --detach "$out/main" rad/main
  (cd "$out/main" && sh tools/build-tool.sh site)
  "$out/main/target/bin/site" render --preview --out "$out/before"
  "$here/target/bin/site" render --preview --out "$out/after"
  diff -r "$out/before" "$out/after" && echo same
  ```

  It prints `same`. Both renders read the branch's tree, so the new stylesheet
  is in both. Then `git worktree remove --force "$out/main"`.
- [ ] Run `bin/check` whole, once, on the head to be merged.
- [ ] Open the patch, have it reviewed, and merge it outside the circle's
  hours. Publish from canonical `main` by
  [docs/site.md](../../site.md#publishing). No page's words change.

#### Task 3.4: Point the claims' rules to the comparison

**Waits for:** metadata-emergence's merge, which brings the list of rules this
line joins, and patch A, which brings the page it links to.

**Files:** modify `docs/site.md`, the list under **Claims**. Each routine that
writes or checks a claim sends its reader to that list, so one line there
reaches them all.

- [ ] **Step 1: Add the line** after the rule that begins "A claim names no
  other destination.":

  ```markdown
  - **A claim and an insight do not say one sentence twice.** Where an
    [insight](#the-insights) is about the claim's destination, the comparison
    is [the insights pass's](insights.md#6-the-second-reader), at the next
    pass there.
  ```

- [ ] **Step 2: Read it in place.** Both links land, by `grep -n '^### The
  insights' docs/site.md` and `grep -n '^## 6. The second reader'
  docs/insights.md`.
- [ ] **Step 3: Commit.** `git commit -m "Say where a claim is compared with an insight"`

Whichever hand runs task 5.1 carries it as a commit of that patch, so that it
needs no full check of its own. Where metadata-emergence merges after 5.1, the
next task of part 5 to merge carries it; after the last, it is a patch of its
own.

## Patch B

### Part 4: the capture's form

#### Task 4.1: Have a circle's closing give what a pass needs

**Files:** modify `craft/skills/circle-closing/SKILL.md`, and
`craft/docs/workflows.md`, which says what the skill writes.

The next circle's capture is better for it, so it need not wait for patch A.
A formulation that closed with no lock writes its capture by the same section
("Write the capture as above"), so the four lines reach it too.

- [ ] **Step 1: Write the four lines.**

<!-- block 4.1b -->
````diff
diff --git a/craft/docs/workflows.md b/craft/docs/workflows.md
index a7fe02aec5b3c334360c8d87eedcd505303fe087..7d575a286c0d0aae38b70809a31872539ec3be47 100644
--- a/craft/docs/workflows.md
+++ b/craft/docs/workflows.md
@@ -48,7 +48,7 @@ the placement and saves
 only in the conversation. It keeps the insights from a Gemini app thread
 returned at the lock in `formulation-insights.md` by its
 [formulation insights rule](../skills/circle-closing/SKILL.md#formulation-insights),
-and those of a formulation that closed with no lock in a file of their
+each closed with the four lines the city's insights pass reads, and those of a formulation that closed with no lock in a file of their
 own in `research/`.
 It brings the stage true, records
 a wear the operator says closed where no interview recorded it, and logs
diff --git a/craft/skills/circle-closing/SKILL.md b/craft/skills/circle-closing/SKILL.md
index 43aee86fdbdbf6f469a6a9460b29bc5d58141cad..636885675e3096290c1c2cf2dfd67a6c69ba1afe 100644
--- a/craft/skills/circle-closing/SKILL.md
+++ b/craft/skills/circle-closing/SKILL.md
@@ -37,7 +37,19 @@ write the raw insights from the thread taken at the lock by
 the current casting's `intent.md`. Date the capture in UTC and name the
 person and each model that took part under **Voices**. Give each insight
 its own heading and keep the thread's words for the insight and the
-reasoning that brought it out. Add this capture after any earlier ones
+reasoning that brought it out. Close each insight with four lines, which
+the city reads when it carries a reader's insights to the site:
+
+- **About:** the station or stations it speaks of, or the pass, by name.
+- **Rests on:** each casting it draws on, by its face.
+- **Would test it:** what a later casting would have to show to go against
+  it.
+- **Already shown:** where this formulation bore out, sharpened, or went
+  against an insight the site shows, which of the three it did, and that
+  insight's id, which is its anchor on its page.
+
+Take each from the thread, and write `not said` where the thread leaves
+one open. Add this capture after any earlier ones
 in the private file. If the thread is unavailable, say so when you say
 what the circle left in the folder.

````

- [ ] **Step 2: Check.** `python3 craft/bin/check` passes. Read the section
  through as a circle closing would: each line can be answered from the
  thread, or `not said`.
- [ ] **Step 3: Commit.** `git commit -m "Have a circle's closing say what each insight rests on and what would test it"`
- [ ] **Step 4: Merge outside the circle's hours,** after `bin/check`.

## Part 5: the carry-over

Each task is one run of [`docs/insights.md`](../../insights.md), which task 3.3
writes. It is the whole procedure; the steps here say only what is particular
to the carry-over. Each is a hand's own charge, and works on the host that
holds the private repository. Every rule of the routine's "What stays
private" binds it: the public patch, its commits, and the work store name no
raw insight and quote none.

#### Task 5.1: Prāṇa, from the approved wording

**Waits for:** patch A merged and published. The wording is approved, so
nothing else gates it.

**Its charge names** the place on this host of the approved specimen. This
plan does not, since the specimen is private.

- [ ] **Step 1: Take the captures** by the routine's step 1, and reconcile.
- [ ] **Step 2: Write the specimen's records.** One file for each insight it
  sets out in full, those of the station and those of its pass, under the ids
  its ledger gives. The statement, the text, `rests`, and the test are the
  specimen's words with nothing changed, but for links to the site's own
  glossary, which take the page's address and not the twin's (`/glossary/#…`
  and not `/glossary/index.md#…`), and the capital that opens a test. The
  events are those its standing lines tell. `on` is the day the change goes
  live.
- [ ] **Step 3: Check the evidence again.** Read each sentence about a casting
  against that casting's entry as it is published today. The entries may have
  been revised since the approval. A sentence an entry no longer bears out
  goes to the liaison before it changes.
- [ ] **Step 4: Compare the page.** Run `target/bin/site check` and render to
  the scratch directory, by the routine's step 5. Compare the station's
  section, and the pass's on the Hub's page, with the specimen. These
  differences are the tool's and expected: an anchor over each insight,
  headings one level lower in a pass, and the order of two insights raised on
  one day, which is by id. Look at each word the glossary marks. Where it
  marks a common word as a term the text does not mean, ask
  the liaison, since the wording is approved.
- [ ] **Step 5: The overlap script and the second reader,** by the routine's
  steps 5 and 6. The specimen was read by a second reader once; the records
  are read again.
- [ ] **Step 6: The ledgers,** from the specimen's accounting, in the routine's
  form, for each capture it covers. A raw insight that it leaves to another
  station's pass gets no line.
- [ ] **Step 7: Approve, push the ledgers, merge, and publish** in the order of
  the routine's step 8, and read the live pages: the station's, the pass's,
  each other station that shows a pointer, and all their twins.
- [ ] **Step 8: Report** by the routine's step 9. Say where the routine was
  wrong or unclear, and mend `docs/insights.md` in the same patch or the next
  one. This run is the routine's trial.

#### Tasks 5.2 to 5.11: the other stations with a published casting

**Wait for:** task 5.1 live, with what it mended in the routine.

| Task | Station | Its published faces | Its pass on today's map |
| --- | --- | --- | --- |
| 5.2 | Banishing | `salt-and-void`, `isobar`, `azimuth` | The apex |
| 5.3 | Strength | `panthera`, `marrow`, `quick` | The apex |
| 5.4 | Apāna | `nadir`, `efflux`, `cradle` | Pass 1 |
| 5.5 | Samāna | `athanor`, `tincture`, `tryst` | Pass 1 |
| 5.6 | Udāna | `thermal`, `camber` | Pass 1 |
| 5.7 | Vyāna | `perfusion`, `sinew` | Pass 1 |
| 5.8 | Calcination | `datum-zero`, `calx` | Pass 1 |
| 5.9 | Dissolution | `meniscus`, `lamina` | Pass 1 |
| 5.10 | Separation | `cupel`, `interval` | Pass 1 |
| 5.11 | Suññatā | `diaphane` | Pass 2 |

Read the faces again from `site/wheel/0-hub.toml` when a task starts: a casting
published since is part of its station's pass. The table was read on
2026-12-23. When the last of these tasks closes, read every `faces` list and
`site/wheel/apart.toml` again: a station first published meanwhile has its
pass by the live notice, and one that has had none is a task more. The one
face with no station has no station's captures to carry; a capture of its own,
if it has one, is sorted by the first of these tasks to run.

For each:

- [ ] **Step 1:** Run the routine for the station, its steps 1 to 6, and draft
  the ledger lines. A capture that an earlier pass took a raw insight from is
  sorted whole here. The first of these tasks to run also sorts `research/`.
- [ ] **Step 2:** Have the liaison approve the records.
- [ ] **Step 3:** Land it by the routine's step 8, in its order: rebase, read
  again what landed meanwhile, check, push the ledgers, merge, publish. A
  record that the rebase makes the hand change goes back to the second reader
  first.
- [ ] **Step 4:** Read the live pages, and report.

A station may have no capture, since captures begin on 17 December 2026, or
none with a reader's insight in it. Its pass still reads the lines that wait
and the records that stand. Where nothing follows from them it makes no public
patch, pushes whatever ledger lines are due, and reports that.

**Side by side.** These tasks may be drafted side by side, and they merge one
at a time. The stations of Pass 1 share one home and its bound of four on
today's map, so the later of two sees the earlier's records before it writes
one for the pass. wheel-architecture parts that pass in two, which frees room
and moves no record.

## Part 6: the new map

#### Task 6.1: Read the Map in its new layout

**Done by** whichever of this change and wheel-architecture lands second, in
its own patch, as it rebases on the first. The blocks were built and tested
against that change's branch at `1e3bbc77`, which already holds
metadata-emergence's commits; its names are the ones they use
(`part.facts.passes`, `Station::slug()`, `Pass::anchor()`,
`Redirects::bookmarks()`).

- **Where wheel-architecture is second,** merging `main` brings this change's
  new files whole and conflicts in `render.rs`, `check.rs`, `destination.rs`,
  `docs/new-entry.md`, and `docs/site.md`. Take wheel-architecture's side of
  the first two, and apply the blocks below. Settle the other three as the
  next point says.
- **Where this change is second,** apply patch A's blocks in order without
  their hunks for those two files, and then the blocks below, which hold all
  of patch A's part in them. Block 1.6b meets that map's `destination.rs` at
  the import that "Beside metadata-emergence" shows, and is settled the same
  way. The tests run once, after step 4:

  ```sh
  block 1.1b | git apply --3way --exclude=tools/site/src/render.rs --exclude=tools/site/src/check.rs
  ```

  Of the documents' blocks, 3.3b alone conflicts there, in two places. Keep
  that change's text in both and add this one's to it. In
  `docs/new-entry.md`, the rule **The entry alone is edited** also allows "the
  records of `site/insights/` that rest on what it changes". In
  `docs/site.md`, "No source says how one face of a station stands to
  another" becomes the last two sentences of this change's paragraph.

- [ ] **Step 1: Turn the made-up Wheel into the new form.** The fixture becomes
  `[[pass]]` tables, `today` goes, and with it the test of stations in no
  pass, which the new map does not have.

<!-- block 6.1a -->
````diff
diff --git a/tools/site/tests/insights.rs b/tools/site/tests/insights.rs
index 18147bc68867c7f25a9c8937a163ed884e9da3a7..45b67e3a3bdd694de3bf765d770b1040ac7a3af7 100644
--- a/tools/site/tests/insights.rs
+++ b/tools/site/tests/insights.rs
@@ -20,12 +20,13 @@ const HUB: &str = r#"label = "The Hub"
 name = "The trees"
 theme = "Made up"

-[[set]]
-group = "The apex"
+[[pass]]
+name = "The apex"
+apex = true

-[[set.station]]
+[[pass.station]]
 name = "Alder"
-seq = 0
+track = "clearing"
 line = "A made-up line."
 text = """
 Alder stands in water.
@@ -35,74 +36,47 @@ Alder stands in water.
 They hold the bank.
 """

-[[set.station]]
+[[pass.station]]
 name = "Birch"
-seq = 1
+track = "charging"
 line = "A made-up line."
 text = "Birch comes first after a fire."

-[[set]]
-group = "The grove"
+[[pass]]
+name = "The grove"

-[[set.station]]
+[[pass.station]]
 name = "Cedar"
-seq = 2
+track = "clearing"
 line = "A made-up line."
 text = "Cedar keeps its scent."

-[[set.station]]
+[[pass.station]]
 name = "Dogwood"
-seq = 3
+track = "charging"
 "#;

-/// The far domain: Willow and Yew, in no pass.
+/// The far domain: a pass, Willow and Yew.
 const FAR: &str = r#"label = "Quarter I"
 name = "The far bank"
 theme = "Made up"

-[[set]]
+[[pass]]
+name = "The reeds"

-[[set.station]]
+[[pass.station]]
 name = "Willow"
-seq = 4
+track = "clearing"
 line = "A made-up line."
 text = "Willow bends."

-[[set.station]]
+[[pass.station]]
 name = "Yew"
-seq = 5
+track = "charging"
 line = "A made-up line."
 text = "Yew outlasts the wall."
 "#;

-/// The addresses in `text` as today's map gives them. The tests write each by
-/// the station's key and the face's name.
-fn today(text: &str) -> String {
-    let stations = ["alder", "birch", "cedar", "dogwood", "willow", "yew"];
-    let faces = [
-        ("ember", 0),
-        ("brine", 0),
-        ("lantern", 0),
-        ("copper", 1),
-        ("dune", 2),
-        ("finch", 4),
-    ];
-    let text = (0..)
-        .zip(stations)
-        .fold(text.to_owned(), |text, (seq, key)| {
-            text.replace(
-                &format!("wheel/stations/{key}/"),
-                &format!("wheel/stations/{seq}/"),
-            )
-        });
-    faces.iter().fold(text, |text, (face, seq)| {
-        text.replace(
-            &format!("entries/{face}/"),
-            &format!("entries/{seq}-{face}/"),
-        )
-    })
-}
-
 /// The made-up Wheel, with its faces: Ember, Brine and Lantern at Alder, in
 /// that order, Copper at Birch, Dune at Cedar, and Finch at Willow. Lantern's
 /// entry has Field notes.
@@ -122,7 +96,7 @@ fn wheel() -> tempfile::TempDir {
     }
     write(
         root,
-        &today("entries/lantern/field-notes.md"),
+        "entries/lantern/field-notes.md",
         "At first sight, it read as a lamp.\n",
     );
     s
@@ -191,7 +165,7 @@ fn rendered(root: &Path) -> std::path::PathBuf {
 }

 fn read(out: &Path, rel: &str) -> String {
-    fs::read_to_string(out.join(today(rel))).unwrap()
+    fs::read_to_string(out.join(rel)).unwrap()
 }

 #[test]
@@ -210,15 +184,6 @@ fn an_insights_home_is_the_smallest_unit_that_holds_its_stations() {
     assert_eq!(home(s.path(), &["alder", "willow"], ""), Home::Wheel);
 }

-#[test]
-fn stations_in_no_pass_share_their_domain() {
-    let s = wheel();
-    assert_eq!(
-        home(s.path(), &["willow", "yew"], ""),
-        Home::Domain("far".to_owned())
-    );
-}
-
 #[test]
 fn a_scope_widens_a_home_and_never_narrows_it() {
     let s = wheel();
@@ -243,11 +208,6 @@ fn a_scope_widens_a_home_and_never_narrows_it() {
         &record(&["alder", "cedar"], "ember", "scope = \"pass\""),
         "narrower than the stations",
     );
-    refused(
-        s.path(),
-        &record(&["willow"], "ember", "scope = \"pass\""),
-        "its station stands in none",
-    );
 }

 #[test]
@@ -727,9 +687,8 @@ fn between<'a>(text: &'a str, from: &str, to: &str) -> &'a str {
 fn in_order(page: &str, marks: &[&str]) {
     let mut from = 0;
     for mark in marks {
-        let mark = today(mark);
         from += page[from..]
-            .find(&mark)
+            .find(mark)
             .unwrap_or_else(|| panic!("no {mark:?} in its place in:\n{page}"));
     }
 }
@@ -741,7 +700,7 @@ fn a_stations_page_tells_its_insights_and_points_to_the_wider_ones() {
     let page = read(&out, "wheel/stations/alder/index.html");
     assert_eq!(
         between(&page, "<section class=\"insights\">", "</section>"),
-        today("<section class=\"insights\">
+        "<section class=\"insights\">
 <h2>Insights</h2>
 <p>The statements below are the Wheel&#39;s own, drawn at the making of the workings named. Each gives what it rests on and what would test it.</p>
 <h3 id=\"one-line\">A made-up statement of brine.</h3>
@@ -761,7 +720,7 @@ fn a_stations_page_tells_its_insights_and_points_to_the_wider_ones() {
 <p>Raised at the making of Ember.</p>
 </li>
 </ul>
-")
+"
     );
     let twin = read(&out, "wheel/stations/alder/index.md");
     in_order(
@@ -777,7 +736,7 @@ fn a_stations_page_tells_its_insights_and_points_to_the_wider_ones() {
         &["## Workings", "## Insights", "](/wheel/stations/index.md)"],
     );
     assert!(
-        twin.contains(&today("
+        twin.contains("
 ## Insights

 The statements below are the Wheel's own, drawn at the making of the workings named. Each gives what it rests on and what would test it.
@@ -803,7 +762,7 @@ Insights that reach beyond this station, each told where it stands:
 ### Raised and not held

 - <a id=\"one-lost\"></a>It was proposed. Raised at the making of Ember.
-")),
+"),
         "{twin}"
     );
 }
@@ -915,7 +874,7 @@ fn a_station_with_no_page_shows_nothing_and_search_reads_the_rest() {
     let out = rendered(s.path());
     let pointer = "href=\"/wheel/hub/#one-grove\"";
     assert!(read(&out, "wheel/stations/cedar/index.html").contains(pointer));
-    assert!(!out.join(today("wheel/stations/dogwood/")).exists());
+    assert!(!out.join("wheel/stations/dogwood/").exists());
     // A `#` at a statement's end is its own, and does not close the heading.
     in_order(
         &read(&out, "wheel/hub/index.md"),
@@ -946,7 +905,7 @@ fn a_term_an_insight_uses_is_linked_and_counted() {
     );
     let glossary = read(&out, "glossary/index.html");
     assert!(
-        glossary.contains(&today("href=\"/wheel/stations/alder/\"")),
+        glossary.contains("href=\"/wheel/stations/alder/\""),
         "{glossary}"
     );
 }
@@ -959,7 +918,7 @@ fn a_text_an_insight_cites_lists_it() {
     change(
         root,
         "library/shelves.toml",
-        "Pass 1 · The body",
+        "Pass 1 · The vāyus",
         "The grove",
     );
     let toml = record(&["alder"], "ember", "")
@@ -970,7 +929,7 @@ fn a_text_an_insight_cites_lists_it() {
         .iter()
         .map(|rest| rest.path.as_str())
         .collect();
-    assert_eq!(rests, [today("/wheel/stations/alder/#one-line")]);
+    assert_eq!(rests, ["/wheel/stations/alder/#one-line"]);
 }

 /// Every file under `dir`, by its path from `base`.
````

- [ ] **Step 2: See it fail,** where wheel-architecture is second: `cargo test
  -p site --test insights` does not compile, since the tool still reads the
  old layout. Where this change is second there is no hook in place yet to
  run, so skip this step.
- [ ] **Step 3: Carry over the seam.**

<!-- block 6.1b -->
````diff
diff --git a/tools/site/src/insight.rs b/tools/site/src/insight.rs
index a3df829bcffe924d588d9404f228e36ce7df23c8..ad645c4b1db040759160fbe78f26739c3660276c 100644
--- a/tools/site/src/insight.rs
+++ b/tools/site/src/insight.rs
@@ -12,8 +12,9 @@ use serde::Deserialize;
 use crate::check::date;
 use crate::destination::{part_path, station_path, validate};
 use crate::markdown;
+use crate::redirects::Redirects;
 use crate::render::heading_ids;
-use crate::source::{self, Apart, Entry, Face, Part};
+use crate::source::{self, Apart, Entry, Face, Part, Pass};

 /// Where the records are kept.
 pub const DIR: &str = "site/insights";
@@ -279,12 +280,12 @@ struct Stand<'a> {
 fn stands(parts: &[Part]) -> Vec<Stand<'_>> {
     let mut out = Vec::new();
     for part in parts {
-        for (group, sets) in part.groups() {
-            for station in sets.into_iter().flat_map(|set| &set.stations) {
+        for pass in &part.facts.passes {
+            for station in &pass.stations {
                 out.push(Stand {
-                    key: station.anchor(),
+                    key: station.slug(),
                     part,
-                    pass: group.map(source::anchor),
+                    pass: Some(pass.anchor()),
                     page: station_path(station),
                     account: station.text.as_deref().unwrap_or_default(),
                     faces: &station.faces,
@@ -296,12 +297,16 @@ fn stands(parts: &[Part]) -> Vec<Stand<'_>> {
 }

 /// The anchors a domain's page already has.
-fn domain_anchors(part: &Part) -> BTreeSet<String> {
-    let groups = part.groups().into_iter().filter_map(|(group, _)| group);
-    let stations = part.facts.sets.iter().flat_map(|set| &set.stations);
-    groups
-        .map(source::anchor)
-        .chain(stations.map(source::Station::anchor))
+fn domain_anchors(part: &Part, redirects: &Redirects) -> BTreeSet<String> {
+    let passes: Vec<String> = part.facts.passes.iter().map(Pass::anchor).collect();
+    // A bookmark of an earlier map stands in the pass that took its place.
+    let former = passes
+        .iter()
+        .flat_map(|pass| redirects.bookmarks(&part.slug, pass))
+        .map(str::to_owned);
+    former
+        .chain(passes.iter().cloned())
+        .chain(part.stations().map(source::Station::slug))
         .chain(
             part.facts
                 .seeds
@@ -350,13 +355,14 @@ fn id_plain(id: &str) -> bool {
 #[must_use]
 pub fn check(
     (records, mut problems): (Vec<(String, Record)>, Vec<String>),
-    parts: &[Part],
+    (parts, redirects): (&[Part], &Redirects),
     apart: Option<&Apart>,
     entries: &[(Entry, Option<Face>)],
     origin: &str,
 ) -> (Insights, Vec<String>) {
     let wheel = Wheel {
         parts,
+        redirects,
         apart,
         entries,
         stands: stands(parts),
@@ -481,6 +487,7 @@ fn history(record: &Record) -> Vec<String> {
 /// What a record is checked against.
 struct Wheel<'a> {
     parts: &'a [Part],
+    redirects: &'a Redirects,
     apart: Option<&'a Apart>,
     entries: &'a [(Entry, Option<Face>)],
     stands: Vec<Stand<'a>>,
@@ -676,7 +683,7 @@ impl Wheel<'_> {
                 .parts
                 .iter()
                 .filter(|p| p.slug == *domain)
-                .flat_map(domain_anchors)
+                .flat_map(|part| domain_anchors(part, self.redirects))
                 .collect(),
             Home::Wheel => self
                 .apart
````

- [ ] **Step 4: Carry over the hooks,** as a diff against wheel-architecture's
  own `render.rs` and `check.rs`.

<!-- block 6.1c -->
````diff
diff --git a/tools/site/src/check.rs b/tools/site/src/check.rs
index 9fcb2c22d6f1c173fdd6af5d39a69a7a478627d9..d149c3367e0aa3a1904b8d87de34f21c30b9107f 100644
--- a/tools/site/src/check.rs
+++ b/tools/site/src/check.rs
@@ -9,6 +9,7 @@ use pulldown_cmark::{Event, Parser, Tag, TagEnd};
 use crate::destination::{self, Destinations};
 use crate::door::Welcome;
 use crate::glossary::{self, Lenses};
+use crate::insight::{self, Insights};
 use crate::library::{self, Library};
 use crate::markdown;
 use crate::redirects::{self, Live, Redirects};
@@ -200,6 +201,26 @@ pub fn texts(root: &Path) -> Vec<Text> {
             Elsewhere,
         );
     }
+    // The insights: the lines the tool sets round every one, then each
+    // record's own words.
+    for (name, line) in [("LEAD", insight::LEAD), ("BEYOND", insight::BEYOND)] {
+        add(
+            format!("tools/site/src/insight.rs: {name}"),
+            line,
+            false,
+            Elsewhere,
+        );
+    }
+    for (id, record) in insight::load(root).0 {
+        for (field, words, markdown) in record.texts() {
+            add(
+                format!("{}/{id}.toml: {field}", insight::DIR),
+                words,
+                markdown,
+                Elsewhere,
+            );
+        }
+    }
     // The library's own lines: what a shelf or a passage says in the site's
     // words. A source's words and a record's facts are not read.
     let (library, _) = library::load(root, &source::parts(root).0);
@@ -390,6 +411,8 @@ pub struct Checked {
     /// The Wheel's faces that have no station, as written.
     pub apart: Option<Apart>,
     pub philosophy: source::Philosophy,
+    /// What formulating the workings has shown of the Wheel's structure.
+    pub insights: Insights,
     pub destinations: Destinations,
     /// The addresses the site served before, each with where it leads.
     pub redirects: Redirects,
@@ -736,6 +759,14 @@ pub fn check(root: &Path) -> Result<Checked, Vec<String>> {
     }
     let (mut library, mut found) = library::load(root, &parts);
     problems.append(&mut found);
+    let (insights, mut found) = insight::check(
+        insight::load(root),
+        (&parts, &redirects),
+        apart.as_ref(),
+        &ready,
+        &origin,
+    );
+    problems.append(&mut found);
     let citations = destination::citations(&destination::Shown {
         parts: &parts,
         layers: layers.as_ref(),
@@ -743,6 +774,7 @@ pub fn check(root: &Path) -> Result<Checked, Vec<String>> {
         terms: terms.as_deref().unwrap_or_default(),
         entries: &ready,
         philosophy: &philosophy,
+        insights: &insights,
         copy: general_copy(root, door.as_deref(), practice.is_some()),
     });
     problems.extend(library.cite(&citations, &origin));
@@ -787,6 +819,7 @@ pub fn check(root: &Path) -> Result<Checked, Vec<String>> {
             words,
             apart,
             philosophy,
+            insights,
             destinations: resolved.destinations,
             redirects,
             library,
diff --git a/tools/site/src/render.rs b/tools/site/src/render.rs
index f7daf20ede90747d396e4c2ce83346c28d2a4491..9a7471833a58eb8a0405a80cffe0530687cbde9d 100644
--- a/tools/site/src/render.rs
+++ b/tools/site/src/render.rs
@@ -19,6 +19,8 @@ use crate::destination::{
 use crate::dial;
 use crate::door::{Block, RowKind, Welcome};
 use crate::html::{escape, fill};
+use crate::insight::Home;
+use crate::insight_page::Shelf;
 use crate::markdown::{self, Links};
 use crate::output;
 use crate::package;
@@ -2110,17 +2112,11 @@ fn philosophy_page(copy: &str, links: &Links, mark: &str) -> Result<String, Stri
     ))
 }

-/// `html`, rendered from the Markdown `text`, with each `<h2>` and `<h3>`
-/// given an id made from its words, so that a link can land on a section of
-/// the Method or Philosophy page. Lowercase the words and turn each run of
-/// characters other than letters and digits into one hyphen. The welcome's
-/// "practical magic" thus links to `Magic as technique` at
-/// `#magic-as-technique`. An id that the page's `main` or an earlier heading
-/// has taken takes a number after it, so that each heading's id is its own,
-/// and a heading with no letter or digit is a `section`.
-fn headings_anchored(html: &str, text: &str) -> String {
+/// The ids of `text`'s level-2 and level-3 headings, in order, as a page
+/// that anchors them gives them: no two alike, and none the page's own.
+pub(crate) fn heading_ids(text: &str) -> Vec<String> {
     let mut taken: BTreeSet<String> = BTreeSet::from(["main".to_owned()]);
-    let mut ids = markdown::headings(text)
+    markdown::headings(text)
         .into_iter()
         .filter(|(level, _)| matches!(level, 2 | 3))
         .map(|(_, words)| {
@@ -2143,8 +2139,19 @@ fn headings_anchored(html: &str, text: &str) -> String {
             taken.insert(id.clone());
             id
         })
-        .collect::<Vec<_>>()
-        .into_iter();
+        .collect()
+}
+
+/// `html`, rendered from the Markdown `text`, with each `<h2>` and `<h3>`
+/// given an id made from its words, so that a link can land on a section of
+/// the Method or Philosophy page. Lowercase the words and turn each run of
+/// characters other than letters and digits into one hyphen. The welcome's
+/// "practical magic" thus links to `Magic as technique` at
+/// `#magic-as-technique`. An id that the page's `main` or an earlier heading
+/// has taken takes a number after it, so that each heading's id is its own,
+/// and a heading with no letter or digit is a `section`.
+fn headings_anchored(html: &str, text: &str) -> String {
+    let mut ids = heading_ids(text).into_iter();
     let mut out = String::with_capacity(html.len());
     let mut rest = html;
     while let Some(at) = ["<h2>", "<h3>"].iter().filter_map(|o| rest.find(o)).min() {
@@ -3128,7 +3135,7 @@ fn part_page(
     redirects: &Redirects,
     (before, after): (Option<&Part>, Option<&Part>),
     layers: Option<&Layers>,
-    links: &Links,
+    (shelf, links): (&Shelf<'_>, &Links),
 ) -> Result<String, String> {
     let f = &part.facts;
     let aspect = f
@@ -3149,6 +3156,7 @@ fn part_page(
     if let Some(layers) = layers.filter(|_| !part.center()) {
         out.push_str(&layers_of(part, layers, links)?);
     }
+    out.push_str(&shelf.page(&Home::Domain(part.slug.clone()), links)?);
     // A part of several passes, as the Hub is, opens with their index.
     if f.passes.len() > 1 {
         out.push_str("<nav class=\"passes\" aria-label=\"On this page\"><ol>");
@@ -3196,6 +3204,7 @@ fn part_page(
             .copied()
             .collect();
         out.push_str(&ledger(&stations, pass, entries, links));
+        out.push_str(&shelf.page(&pass_home(part, pass), links)?);
         out.push_str("</section>\n");
     }
     // A part's neighbours are the parts beside it, and its place is the
@@ -3209,6 +3218,14 @@ fn part_page(
     Ok(out)
 }

+/// The home of a pass's insights.
+fn pass_home(part: &Part, pass: &Pass) -> Home {
+    Home::Pass {
+        domain: part.slug.clone(),
+        pass: pass.anchor(),
+    }
+}
+
 fn station_index(stations: &StationPages<'_>) -> (String, String) {
     let (wheel, parent) = WHEEL;
     let title = STATIONS.1;
@@ -3278,18 +3295,7 @@ fn thread_page(parts: &[Part], entries: &[Kept], apart: Option<&Apart>) -> (Stri
 }

 fn station_md(label: &str, path: &str) -> String {
-    let mut out = String::from("[");
-    for c in label.chars() {
-        if matches!(
-            c,
-            '\\' | '[' | ']' | '*' | '_' | '`' | '<' | '>' | '&' | '~'
-        ) {
-            out.push('\\');
-        }
-        out.push(c);
-    }
-    let _ = write!(out, "]({path})");
-    out
+    format!("[{}]({path})", markdown::escaped(label))
 }

 fn station_page(
@@ -3297,7 +3303,7 @@ fn station_page(
     destination: &Destination,
     text: &str,
     entries: &[Kept],
-    links: &Links,
+    (shelf, links): (&Shelf<'_>, &Links),
     stations: &StationPages<'_>,
 ) -> Result<(String, String), String> {
     let seq = place.seq;
@@ -3325,6 +3331,9 @@ fn station_page(
         }
         html.push_str("</ul></section>\n");
     }
+    let home = Home::Station(place.station.slug());
+    html.push_str(&shelf.page(&home, links)?);
+    md.push_str(&shelf.twin(&home)?);
     let before = stations.range(..seq).next_back();
     let after = stations.range(seq..).nth(1);
     let step = |(&seq, &page): (&u32, &&Destination)| Step {
@@ -3717,6 +3726,7 @@ mod twin {
         entry_linked_md, entry_path, face_path, facet_path, format_words, latest, named, part_path,
         place, song_path, station_md, station_path, station_title, tag_path,
     };
+    use super::{Home, Shelf, pass_home};
     use crate::package;

     fn ensure_newline(text: &str) -> String {
@@ -3858,7 +3868,8 @@ mod twin {
         redirects: &Redirects,
         (before, after): (Option<&Part>, Option<&Part>),
         layers: Option<&Layers>,
-    ) -> String {
+        shelf: &Shelf<'_>,
+    ) -> Result<String, String> {
         let f = &part.facts;
         let mut out = format!("# {} · {}\n\n{}\n", f.label, f.name, aspected(part));
         if !part.telling.trim().is_empty() {
@@ -3892,6 +3903,7 @@ mod twin {
                 let _ = writeln!(out, "{n}. **{}**: {}", layer.name, layer.line);
             }
         }
+        out.push_str(&shelf.twin(&Home::Domain(part.slug.clone()))?);
         // A station's line, under the bookmark its page's cell has: its number,
         // its name and its track, where it has one, then, where
         // it holds a face, its faces, each a link to its entry, and its line
@@ -3938,13 +3950,14 @@ mod twin {
             for place in held.iter().filter(|place| std::ptr::eq(place.pass, pass)) {
                 let _ = writeln!(out, "- {}", station_line(place));
             }
+            out.push_str(&shelf.twin(&pass_home(part, pass))?);
         }
         let on = after.map_or_else(
             || format!("[{}]({}index.md)", METHOD.1, METHOD.0),
             part_link,
         );
         out.push_str(&path_line(before.map(part_link), Some(wheel()), Some(on)));
-        out
+        Ok(out)
     }

     pub fn entry(
@@ -5170,13 +5183,15 @@ pub fn render(root: &Path, out: &Path, mode: &Mode) -> Result<(), Vec<String>> {
     } else {
         format!("<nav class=\"stations-link\" aria-label=\"Indexes\">\n{indexes}</nav>\n")
     };
+    let shelf = Shelf::new(&checked.insights, entries);
     let wheel = format!(
-        "<header class=\"part-head wheel-head\"><div class=\"part-label\">{}</div><h1>{}</h1></header>\n{}{}{index_links}{}",
+        "<header class=\"part-head wheel-head\"><div class=\"part-label\">{}</div><h1>{}</h1></header>\n{}{}{index_links}{}{}",
         escape(&domains_heading(parts)),
         WHEEL.1,
         figure(parts, entries),
         zones(parts, entries),
         apart_section(checked.apart.as_ref(), parts, entries, &links).map_err(one)?,
+        shelf.page(&Home::Wheel, &links).map_err(one)?,
     );
     let wheel_description = format!(
         "A map of the Wheel's {} domains, the Hub at the center and the Quarters round it, each leading to its page, which holds its stations and faces.",
@@ -5192,11 +5207,10 @@ pub fn render(root: &Path, out: &Path, mode: &Mode) -> Result<(), Vec<String>> {
             ..Page::default()
         },
         &wheel,
-        Some(&twin::wheel_page(
-            parts,
-            entries,
-            checked.apart.as_ref(),
-            !stations.is_empty(),
+        Some(&format!(
+            "{}{}",
+            twin::wheel_page(parts, entries, checked.apart.as_ref(), !stations.is_empty(),),
+            shelf.twin(&Home::Wheel).map_err(one)?,
         )),
     )?;
     uses.push(Use {
@@ -5296,7 +5310,7 @@ pub fn render(root: &Path, out: &Path, mode: &Mode) -> Result<(), Vec<String>> {
             redirects,
             (before, after),
             checked.layers.as_ref(),
-            &links,
+            (&shelf, &links),
         )
         .map_err(one)?;
         let page = &destinations.pages[&DestinationId::Quarter(part.slug.clone())];
@@ -5313,14 +5327,18 @@ pub fn render(root: &Path, out: &Path, mode: &Mode) -> Result<(), Vec<String>> {
                 ..Page::default()
             },
             &content,
-            Some(&twin::part(
-                part,
-                &held,
-                entries,
-                redirects,
-                (before, after),
-                checked.layers.as_ref(),
-            )),
+            Some(
+                &twin::part(
+                    part,
+                    &held,
+                    entries,
+                    redirects,
+                    (before, after),
+                    checked.layers.as_ref(),
+                    &shelf,
+                )
+                .map_err(one)?,
+            ),
         )?;
         uses.push(Use {
             path: path.clone(),
@@ -5335,8 +5353,15 @@ pub fn render(root: &Path, out: &Path, mode: &Mode) -> Result<(), Vec<String>> {
             let destination = destinations
                 .get(&DestinationId::Station(slug.clone()))
                 .ok_or_else(|| one(format!("{slug} needs a station page's data")))?;
-            let (html, md) =
-                station_page(place, destination, text, entries, &links, &stations).map_err(one)?;
+            let (html, md) = station_page(
+                place,
+                destination,
+                text,
+                entries,
+                (&shelf, &links),
+                &stations,
+            )
+            .map_err(one)?;
             let former = redirects.station(&slug).map(MovedStation::path);
             emit(
                 &Page {
````

- [ ] **Step 5: See it pass.** `cargo test -p site --lib --test insights`: the
  18 insight tests left pass.
- [ ] **Step 6: Mend the documents.** In `docs/site.md`, under **The insights**,
  the row for `about` reads:

  ```markdown
  | `about` | The stations it is about, each by its `slug` |
  ```

  In the same section, a station has a page where it has an account; take out
  "which takes both an account and a `seq`". In the table of homes, "in no one
  pass" stands. In `docs/insights.md`, step 1 finds a station's folders by
  their names. Read it against the names that wheel-architecture's part 2
  gives the private folders, and say there how a folder now gives its station.
- [ ] **Step 7: Settle the homes,** by the routine's
  [When the Map moves](../../insights.md#when-the-map-moves). Compare the page
  and anchor each record has in a render before the move with those after it.
  A record about two stations that shared a pass, with `scope = "pass"`, is
  refused once the pass is parted: take the `scope` out. A record at a station
  stays at its station.

Its commit is that change's own: `Read an insight's home from the Map's passes`.

## When the change is complete

- A reader on the live page of Prāṇa meets its insights (task 5.1).
- Every station with a published casting has had its pass, by the list read
  again at the end, and every raw insight kept so far has a ledger line. A
  station that needed no patch has its report.
- `site check` holds the rules of section 3.6 (tasks 1.3 to 1.6), and
  `docs/insights.md` is the routine that the live notice and the two routines
  of correction name (task 3.3).
- The first pass after a newly published casting reports to the liaison as
  the routine's first run in the ordinary course. It confirms the change and
  does not hold it open, since it waits on a sealing.

## The outside review

One round, on 2026-12-23, by gpt-6.2-sol at high effort, as the run's record
shows, through the city's review route, read-only. It read the plan's first
committed form against the spec. Its verdict: neither question passes, that a
session could build from it without asking and that no task could pass with a
rule missing. Each finding was checked against the files before it was
decided, and the blocks were tested again after the mends.

**Taken, in the code and its tests:** a casting that bore old words out could
bear the new ones; `rests = []` could outlive a `set-aside`; a relative link
and a lower-case numeral slipped through; words on either side of a block of
code counted as one; a closing `#` was lost in a twin's heading; a link's
definition broke a line in a twin; a wear that went against an insight was not
linked; the overlap script read sections no page shows, and its test did not
hold the eighth word; and seven rules that no test held now have one.

**Taken, in the routine and the reference:** the shell's working directory and
arguments; how a folder gives its station; the captures of a face with no
station; new captures in a file that has a ledger; reconciling by event; when
the ledgers are pushed and what a refused push or a lost patch asks; what a
correction does with an event whose ground is gone; private wording kept out
of the preview; a claim at a domain or an entry; the voice, and the event
questions by kind; the day of `on`; which line leaves a full home; and a wrong
link.

**Taken, in the plan:** a `scope` left too narrow by the cutover; the entry
routine and the folder names on the new map; which checks prove form and which
are read; the specimen page's own address; what "byte for byte" covers; the
workflows document in task 4.1; and the claims line's way to `main`.

**Refused:** that an explicit glossary link in a record should count as a
term's first use. It counts in an insight exactly as it does in an entry,
which is what section 3.6 asks.

**Left to the approver:** the three planning decisions marked ★, which the
review called fair in their reasons and the approver's to allow.
