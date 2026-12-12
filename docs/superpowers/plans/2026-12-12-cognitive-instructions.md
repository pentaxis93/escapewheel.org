# Cognitive Instructions Implementation Plan

> **For agentic workers:** Use superpowers:executing-plans for the tasks
> in order or superpowers:subagent-driven-development for independent
> readings. Steps use checkbox (`- [ ]`) syntax. Read this plan on
> escapewheel.org’s `main` with the approved design. A task brief can
> travel alone, so the paragraphs under each step carry its instructions.

**Goal:** Give each new casting its own work for attention at gathering
and give each earlier casting a separately dated addition on the site.

**Architecture:** The act makes one text after the face checks out.
The sender takes its bytes and the site takes the same file. The
site quotes it beside the art, apart from the six sections of commentary
and observation, so it can also stand beside work that has no song.

**Tech Stack:** Rust 1.98.1 in `tools/site`, the existing sender interface,
TOML, Markdown, CSS, and the existing Node 24 and Playwright driver.
Use Rust for the file checks and inventory under
[ADR 0002](../../adr/0002-machinery-built-for-escapewheel-org-is-written-in-rust.md)
and weforge-commons ADR 0014 (`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`,
`docs/adr/0014-weforge-writes-its-programs-in-rust.md`). Keep the
driver changes to assertions of the kind it runs now and shell to
joining existing commands. Run the existing craft check with Python 3.

---

Slug: `cognitive-instructions`

Home: escapewheel.org

Date: 2026-12-12

**Spec:** `docs/superpowers/specs/2026-12-12-cognitive-instructions-design.md`

## Order and time

The [design](../specs/2026-12-12-cognitive-instructions-design.md)
approved on December 12 governs all three parts. The Mayor settled
their order that day so a circle can always call the tool its craft
names. Each landing has a single chain of tasks. Two landings in
escapewheel.org let the earlier castings use the craft as merged.

| Stage | Part | Start and finish |
| --- | --- | --- |
| 1 | 1, sigil-workings | A hand works privately in a scratch clone. Merge outside circle hours, then complete D1. |
| 1 | 2, escapewheel.org | After D1, build the reader and craft together. Hold automatic merge until the independent trial passes and the circle is closed. Merge once. The next opening takes that craft. |
| 2 | 3, escapewheel.org | Start from the Part 2 merge immediately. Freeze the published inventory, read each addition independently, and land one reviewed patch. D2 publishes and checks the result. |

The Mayor confirms the actual close. Allow for a circle from about
14:00 UTC until 16:00–17:00 UTC. If a window closes, keep the current
craft in use through that circle. A refresh during a circle would
change the instructions or the available calls under a working in
progress. Keep the two deploy tasks below out of the build chains.
D1 is a prerequisite within stage one. D2 owns the site publication.
A normal entry publication between the two merges uses the new entry
routine and can make the Part 2 changes visible earlier.

Budget **about 3–5 hours of elapsed work for stage one** from assignment
with the workers available, in sequence. Allow 35–60 minutes for the
private change, its review, and D1, 70–110 for the reader, rendering,
and browser checks, 40–70 for the craft, trial, and entry routine,
and 35–60 for integration, review, fixes, checks, and merge. These
are planning estimates. A repeat trial, a queue for review, or waiting
for the next safe merge window adds time. Activation still waits for
the next opening.

**Parallel writing is feasible on Astra after Part 2.** One worker
owns the ordered inventory and the Git tree. Use a small rolling
group, initially up to three independent writers if capacity permits.
Assign one full slug per fresh context, in order, within one group
of castings at a time. Return drafts to separate scratch paths. One
reader of another model family than the writer takes each set in a
fresh context and gives a separate verdict. Keep the reading and
acceptance queue in inventory order even when drafts arrive out of
order. Finish the second castings before opening the first, and
take Unison alone last. Record a blocked source and continue past it.
This overlaps drafting while keeping comparisons, revisions, and the
final diff attributable to a casting. With one writer use the same
queue serially. Neither the craft nor an entry selects a model.

## Where the work lives

| Responsibility | Files |
| --- | --- |
| One call at close and its compatibility | The private paths and registration named in the design under “Enable the next build” |
| Input, checks, and literal output | `tools/site/src/{source,check,render}.rs`, test constructors there and in `song.rs`, `tools/site/Cargo.toml`, `Cargo.lock`, and `tools/site/tests/{check,render}.rs` |
| Presentation and trial pages | `design/components/40-entry.css`, `design/specimen/specimen.html`, `tools/test/chord-site.sh`, and `tools/frames/test-site.mjs` |
| Composition, delivery, and ownership | The new reference and the existing skills, map, and voice in Task 2.4 |
| Publication and preservation | `docs/new-entry.md`, `tools/test/test-take-entry.sh`, the records, and Method in Tasks 2.5–2.6 |
| Earlier castings | `entries/<slug>/instructions.md` and the top-level dates in `entries/<slug>/entry.toml` alone |

## Shared examples

Use a scratch Cargo package for the two short Rust examples, never
a working folder. Put this in `Cargo.toml` there. Copy the home’s
`rust-toolchain.toml` beside it and create `src/`.

```toml
[package]
name = "plan-examples"
version = "0.1.0"
edition = "2024"

[dependencies]
serde_json = "1.0.154"
toml = "1.2.1"
```

Run the following `src/main.rs` once on each side in the scratch
package with `cargo run --quiet > instructions.json`. Validate the output
as JSON before copying it. Keep identical generated test data locally
in each repository, in `tools/test/instructions.json` on the public
side. Compare the SHA-256 with a fresh run of the recipe. A test reads
a name, the bytes as an array of integers, and the expected verdict.
A broken UTF-8 sequence therefore reaches both readers intact.
A success must also preserve the words at the point of use.
Test the state changes separately (library record, 1).

```rust
fn main() {
    let lines = ["When a word returns, imagine an oar's edge.",
                 "At a turn, picture a café & its shadow.",
                 "In a pause, hold the letters &amp; in thought.",
                 "At a beginning, imagine a reed.",
                 "As a thought ends, picture one ripple."];
    let encoded = |xs: &[&str]| xs.join("\n\n") + "\n";
    let mut cases: Vec<(String, Vec<u8>, bool)> = Vec::new();
    let mut add = |name: &str, data: &[u8], ok| {
        cases.push((name.to_owned(), data.to_vec(), ok));
    };
    for n in 2..=6 {
        let v: Vec<_> = lines.iter().copied().cycle().take(n).collect();
        add(&n.to_string(), encoded(&v).as_bytes(), (3..=5).contains(&n));
    }
    let base = encoded(&lines[..3]);
    add("empty", b"", false);
    add("blank", b"\n", false);
    add("bad UTF-8", &[&b"\xff"[..], base.as_bytes()].concat(), false);
    add("BOM", format!("\u{feff}{base}").as_bytes(), false);
    add("CRLF", base.replace('\n', "\r\n").as_bytes(), false);
    add("start LF", format!("\n{base}").as_bytes(), false);
    add("missing LF", &base.as_bytes()[..base.len()-1], false);
    add("extra LF", format!("{base}\n").as_bytes(), false);
    add("wrapped", base.replace("word ", "word\n").as_bytes(), false);
    add("gap", base.replacen("\n\n", "\n\n\n", 1).as_bytes(), false);
    let bad = [" ", " Word", "Word ", "A\tB", "A\rB", "A\0B", "A\u{7f}B",
               "A\u{a0}B", "A\u{2028}B", "123", "Ⅳ", "- Word", "+ Word",
               "12. Word", "3) Word", "x://a", "WwW.test", "Use MAILTO:x"];
    let marks = "<>[]*_`\\#~".chars().map(|c| format!("A{c}B"));
    for (i, line) in bad.iter().map(|s| s.to_string()).chain(marks).enumerate() {
        let data = encoded(&[lines[0], &line, lines[2]]);
        add(&format!("line-{i}"), data.as_bytes(), false);
    }
    add("letters", encoded(&["é", "水", "A  B"]).as_bytes(), true);
    println!("{}", serde_json::to_string(&cases).unwrap());
}
```

The short boundary values test syntax only. The reader of a finished
set still judges every paragraph against the casting. Use invented
material for all stage one trials. Keep the live circle, actual phone,
and real working folders out of them.

## Parts in order

### Part 1: sigil-workings, make the delivery contract available

A hand takes this private part in a scratch clone. It provides the
draft file and the compatible send the new closing needs. Done when
the reviewed change has merged outside circle hours and D1 has
confirmed availability. The public part record carries only
`cognitive-instructions`, `member:sigil-workings`, and state. Keep
the task details, implementation, review, and evidence private.

**Requirements**

1. Admit the draft and support the exact calls and bytes of the
   design’s “One file contract” and “One send at close.”
2. Preflight the whole request and report the exact outcome of a
   partial transfer. Leave the old call usable.
3. Prove the change with substitutes and confirm the fresh interface
   outside circle hours before public activation.

#### Task 1.1: prove each request against a substitute recipient

**Covers:** 1, 2

- [ ] Establish the contract tests.

Read “Shared examples” and the design’s “One send at close.”
Use the private paths named in the design, their registration, and
their tests. Limit the charter edit to the draft and delivery
contract. Exercise the shared examples through the real request
boundary with a recording substitute. Expect a missing call first.
Then require this table, with the working’s existing folder rules.

| Call | Ordered result |
| --- | --- |
| `send_working(working, "both")` | MP3, lyrics, then `<working> - instructions.txt` |
| `send_working(working, "instructions")` | Only that text, byte for byte |
| `send_working(working, "song")` and `send_song(working)` | The same MP3 and lyrics as before, with unchanged names |
| Nothing newly ready | No call |

- [ ] Meet the contract and check failure at each boundary.

Read fixed sources for requested parts only, regular files belonging
to this casting. Require the ready face and the requested parts’
readiness, including saved status and a consistent date for the text.
An unavailable unrequested part cannot block a valid request.
Reject unknown selections, an ambiguous or escaping name, a wrong
casting, an indirect or nonregular source, absent or retired text,
a pending set, invalid bytes, and a bad last file before any transfer.
Fail the substitute before each successive file. Require the sent
prefix, unsent remainder, and reason. Exercise explicit repeat and
compatibility with the old closing. Commit the tested change privately.

Verify: Run the private repository’s checks with the substitute. Compare
names, order, bytes, refusal reasons, and call counts for every row and
failure. Confirm the original song request on a pre-activation fixture.

#### Task 1.2: review and land the compatible change

**Covers:** 2, 3

- [ ] Obtain the private review.

Have a model of another family review the tested revision. Confirm
which model ran from its run record. Resolve findings, repeat the
checks on the resulting revision, and merge outside circle hours.
Keep the previous craft usable until the next part lands. Hand the
tested revision to D1 privately.

Verify: Compare the merged revision with the tested change, repeat
the compatibility check in isolation, and leave the part awaiting D1
until the fresh host is confirmed.

### Part 2: escapewheel.org, receive the text and enable the next build

After D1, give the site a literal optional text, the act a rule for
making it, and the publication hand a way to keep a withheld source
safe. Done when the independent reading and fixture trials pass, the
whole repository passes `bin/check`, and a single reviewed patch has
merged outside circle hours with D1 still confirmed. Leave every
existing entry unchanged. The next circle opens on this merge.

**Requirements**

1. Read the file independently of a song. Check its bytes, dates, and
   the voice of its frame. Preserve the statement and all six sections.
2. Quote the work literally on page, twin, and feed. Keep search,
   glossary, dates, identity, and order consistent with the design.
3. Prove presentation at both widths and in both themes with script off.
4. Compose once, from the allowed sources at the first successful
   gathering. Check independently that each line fits its casting and
   asks only for attention and imagination.
5. Keep partial work resumable, saved work final, and each delivery
   independent. Send once for the newly ready parts after pushing.
6. Take the exact text through publication. Preserve a withheld original
   through retirement and handle later additions without changing history.
7. Bring the rules, Method, and public references into agreement and
   verify the complete change before activation.

#### Task 2.1: read the file and validate its dates

**Covers:** 1, 6

- [ ] Make the missing reader visible.

Read “Shared examples” in this plan and the design’s “One file
contract.” Put the shared examples in `tools/test/instructions.json`. In
`tools/site/tests/check.rs` use this test with the existing helpers.
Run `cargo test -p site --test check instructions`. First expect the
three-line example to fail as an unknown file. Test absence separately
on an unchanged entry and keep the rejection of a misspelled filename.

```rust
#[test]
fn instructions_follow_the_shared_examples() {
    let cases: Vec<(String, Vec<u8>, bool)> =
        serde_json::from_str(include_str!("../../test/instructions.json")).unwrap();
    let s = site();
    let root = s.path();
    entry(root, 0, "salt-and-void", "Salt & Void");
    let file = "entries/0-salt-and-void/instructions.md";
    for (name, bytes, ok) in cases {
        fs::write(root.join(file), bytes).unwrap();
        let found = problems(root);
        assert_eq!(found.is_empty(), ok, "{name}: {found:?}");
        if !ok {
            assert!(found.iter().any(|e| e.contains(file)), "{name}: {found:?}");
        }
    }
}
```

- [ ] Keep the file separate from Markdown sections.

In `tools/site/src/source.rs` add `pub const INSTRUCTIONS: &str =
"instructions.md";` beside `LYRICS`. Add `pub instructions: Option<String>`
to `Entry`. Give `Facts` two new public fields, `instructions_added` and
`instructions_written`, both `Option<toml::value::Datetime>`. Keep
`deny_unknown_fields`. In `entries` allow the new name in the listing
and pass `instructions` into the constructor. Use this read with the
existing `path`, `at`, and `problems`. Initialize `instructions: None,`
in the test literals in `source.rs`, `render.rs`, and `song.rs`.

```rust
let instructions = match fs::read_to_string(path.join(INSTRUCTIONS)) {
    Ok(text) => Some(text),
    Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
    Err(e) => {
        problems.push(format!("{at}/{INSTRUCTIONS}: {e}"));
        None
    }
};
```

- [ ] Check the original string before any trimming or splitting into lines.

Add the already locked Unicode category tables to `tools/site/Cargo.toml`
under `[dependencies]` and let Cargo update the site’s `Cargo.lock` edge.
Use the letter category because an alphabetic numeral alone cannot
supply an instruction. Match the file syntax in the design. List
prefixes use the Markdown digits 0 through 9.

```toml
unicode-properties = { version = "0.1.5", default-features = false, features = ["general-category"] }
```

In `tools/site/src/check.rs` call `check_instructions(&entry, &at,
&mut problems);` just after the check of `corrected`. Keep the date
helper’s ordering of date-only strings.

```rust
fn plain_instruction(line: &str) -> bool {
    use unicode_properties::{GeneralCategoryGroup, UnicodeGeneralCategory};
    let rest = line.trim_start_matches(|c: char| c.is_ascii_digit());
    let lower = line.to_ascii_lowercase();
    !line.starts_with(' ') && !line.ends_with(' ')
        && !line.starts_with("- ") && !line.starts_with("+ ")
        && !(rest.len() < line.len() && (rest.starts_with(". ") || rest.starts_with(") ")))
        && !["://", "www.", "mailto:"].iter().any(|x| lower.contains(x))
        && !line.chars().any(|c| c.is_control() || (c != ' ' && c.is_whitespace())
            || "<>[]*_`\\#~".contains(c))
        && line.chars().any(|c| c.general_category_group() == GeneralCategoryGroup::Letter)
}

fn check_instructions(entry: &Entry, at: &str, problems: &mut Vec<String>) {
    if let Some(text) = &entry.instructions {
        let path = format!("{at}/{}", source::INSTRUCTIONS);
        if text.starts_with('\u{feff}') || !text.ends_with('\n') {
            problems.push(format!("{path}: expected UTF-8 without BOM and one final LF"));
        } else if let Some(body) = text.strip_suffix('\n') {
            if !(3..=5).contains(&body.split("\n\n").count()) {
                problems.push(format!("{path}: expected three to five paragraphs"));
            }
            for (i, line) in body.split("\n\n").enumerate() {
                if !plain_instruction(line) {
                    problems.push(format!("{path}: paragraph {} must be one plain line", i + 1));
                }
            }
        }
    }
    let f = &entry.facts;
    let added = f.instructions_added.as_ref().and_then(date);
    let written = f.instructions_written.as_ref().and_then(date);
    if f.instructions_added.is_some()
        && (entry.instructions.is_none() || added.is_none() || added < date(&f.published))
    {
        problems.push(format!("{at}/entry.toml: instructions_added needs a set and a date on or after publication"));
    }
    if f.instructions_written.is_some()
        && (written.is_none() || written >= added)
    {
        problems.push(format!("{at}/entry.toml: instructions_written needs a date before instructions_added"));
    }
}
```

- [ ] Exercise the dates with and without a song.

Use `common::fact` before `common::song` so dates stay above the
song table. Use the entry above, published 2026-11-26. For each row start fresh,
write `"One\n\nTwo\n\nThree\n"` when present, and append just the
named facts. Use `has` with the offending key or require no problems.
Include a timestamp and a quoted date for each key, both refused.

| File | Added | Written | Expect |
| --- | --- | --- | --- |
| absent or present | absent | absent | pass |
| absent | 2026-11-27 | absent | refuse added |
| present | 2026-11-25 | absent | refuse added |
| present | 2026-11-26 | absent | pass |
| present | absent | 2026-11-25 | refuse written |
| present | 2026-11-28 | 2026-11-28 or 2026-11-29 | refuse written |
| present | 2026-11-28 | 2026-11-25 | pass, including after correction on 2026-11-27 |

Verify: `cargo test -p site --test check` passes. Check the accepted
file read from `check(root).unwrap().entries[0].0.instructions` against
the input bytes. Run `cargo fmt`, inspect the lockfile diff, and commit
the reader, examples, and tests together.

#### Task 2.2: quote the text and compute one last-change day

**Covers:** 1, 2, 6

- [ ] Start with a songless entry and a statement.

In `tools/site/tests/render.rs` use the following test. Run `cargo test
-p site --test render instructions` and expect the missing heading.
Add the same entry with `common::song` last, using `Some(LYRICS)`,
`Some("Ah\nO\n")`, and `None` for an instrumental. Repeat with no file,
with and without dates where allowed, and without an opening quote.
Also include a literal fragment such as `A turn at /assets/reeds` in
a format test. The asset pass scans emitted text for that prefix.
Check that a fragment in the work survives the final render without
becoming a dependency.

```rust
#[test]
fn instructions_stand_before_the_statement_only_on_the_page() {
    let s = site();
    let root = s.path();
    entry(root, 0, "salt-and-void", "Salt & Void");
    let dir = "entries/0-salt-and-void";
    common::write(root, &format!("{dir}/formulation.md"), "> ONE BELL\n\nIts source.\n");
    common::write(root, &format!("{dir}/instructions.md"), "A reed\n\nAn oar &amp; a sail\n\nA ripple\n");
    common::fact(root, "0-salt-and-void", "instructions_added = 2026-11-28");
    common::fact(root, "0-salt-and-void", "instructions_written = 2026-11-25");
    common::fact(root, "0-salt-and-void", "corrected = 2026-11-27");
    let out = root.join("out");
    rendered(root, &out, false);
    let read = |file: &str| fs::read_to_string(out.join(file)).unwrap();
    let page = read(&format!("{dir}/index.html"));
    assert_in_order(&page, &["id=\"cognitive-instructions\"", "Salt &amp; Void and are",
        "Written", "2026-11-25", "<blockquote class=\"instructions\">", "A reed",
        "An oar &amp;amp; a sail", "A ripple", "id=\"statement-of-intent\"", "ONE BELL", "Its source."]);
    let twin = read(&format!("{dir}/index.md"));
    assert_in_order(&twin, &["ONE BELL", "## Cognitive instructions", "Written 2026-11-25",
        "> A reed\n>\n> An oar &amp;amp; a sail\n>\n> A ripple", "Its source."]);
    let feed = read("feed.xml");
    let xml = roxmltree::Document::parse(&feed).unwrap();
    let item = xml.descendants().find(|n| n.has_tag_name("entry")).unwrap();
    let field = |key: &str| item.children().find(|n| n.has_tag_name(key)).unwrap().text().unwrap();
    assert_eq!(field("updated"), "2026-11-28T00:00:00Z");
    assert_in_order(field("content"), &["ONE BELL", "Cognitive instructions", "Written",
        "2026-11-25", "A reed", "An oar &amp;amp; a sail", "A ripple", "Its source."]);
}
```

- [ ] Give the frame one source.

In `tools/site/src/source.rs` add this method to `impl Entry`. In
`tools/site/src/check.rs`, in `texts` inside the entry loop, add the
frame through the existing closure. In `tools/site/tests/check.rs`
use the made-up refusal `zorp` in a valid instruction and then in the
face name. Assert the former passes and the latter gives a refusal
at the introduction. Keep the format checks in both cases.

```rust
pub fn instructions_intro(&self) -> String {
    format!("These words belong to {} and are for anyone who chooses to take up the working.", self.facts.name)
}
```

```rust
if entry.instructions.is_some() {
    add(format!("entries/{}: instructions introduction", entry.slug),
        &entry.instructions_intro(), false, Elsewhere);
}
```

- [ ] Render from the saved paragraphs without passing through Markdown or glossary linking.

In `tools/site/src/render.rs` add these functions beside
`lyrics_section`. Append `art.push_str(&instructions_html(entry, true));`
after `art.push_str(&lyrics);`. In `feed_content`, after the entire
song conditional and before the sections loop, append
`out.push_str(&instructions_html(entry, false));`. Keep Atom’s existing
outer HTML escape. The shared body needs no page-relative links.

```rust
fn written(entry: &Entry) -> Option<String> {
    let f = &entry.facts;
    f.instructions_written.as_ref().or(f.instructions_added.as_ref()).map(day)
}

fn instructions_html(entry: &Entry, page: bool) -> String {
    let Some(text) = &entry.instructions else { return String::new() };
    let mut out = if page {
        String::from(r##"<section class="section" aria-labelledby="cognitive-instructions"><h2 class="label" id="cognitive-instructions">Cognitive instructions <a class="anchor" href="#cognitive-instructions" aria-label="Link to Cognitive instructions">#</a></h2>"##)
    } else {
        String::from("<h2>Cognitive instructions</h2>")
    };
    let _ = writeln!(out, "\n<p class=\"instructions-intro\">{}</p>", escape(&entry.instructions_intro()));
    if let Some(d) = written(entry) {
        let _ = writeln!(out, "<p class=\"instructions-date\">Written <time datetime=\"{d}\">{d}</time></p>");
    }
    out.push_str("<blockquote class=\"instructions\">\n");
    for line in text.split("\n\n") {
        let _ = writeln!(out, "<p>{}</p>", escape(line.trim_end_matches('\n')).replace("/assets/", "&#47;assets&#47;"));
    }
    out.push_str("</blockquote>\n");
    if page { out.push_str("</section>\n"); }
    out
}
```

In `twin::entry` insert this at the same boundary as in the feed.
Use the plain face name in the introduction, escaping punctuation
with Markdown significance there. A quoted empty line divides acts.

```rust
if let Some(text) = &entry.instructions {
    let mut intro = String::new();
    for c in entry.instructions_intro().chars() {
        match c {
            '&' => intro.push_str("&amp;"),
            '\\' | '<' | '>' | '[' | ']' | '*' | '_' | '`' | '~' => {
                intro.push('\\');
                intro.push(c);
            }
            _ => intro.push(c),
        }
    }
    let _ = writeln!(out, "\n## Cognitive instructions\n\n{intro}\n");
    if let Some(d) = super::written(entry) {
        let _ = writeln!(out, "Written {d}\n");
    }
    for (i, line) in text.split("\n\n").enumerate() {
        if i > 0 { out.push_str(">\n"); }
        let _ = writeln!(out, "> {}", line.trim_end_matches('\n').replace('&', "&amp;").replace("/assets/", "&#47;assets&#47;"));
    }
}
```

- [ ] Separate the dates used for reading and for changes.

In `text_of` the existing label rule removes the heading. Add these
pairs to its removal list. In the same file replace `updated` as
below and use `url(&entry_path(entry), Some(changed_day(entry)));`
in the sitemap’s entry loop. Before the final `&amp;` decoding in
`text_of`, decode `&#47;` to `/`. In `search_index` use the following
expression in place of `json_escape(&r.text)` when emitting the text field.
This represents those slashes in JSON without changing the decoded
text or weakening any asset check.

```rust
json_escape(&r.text).replace("/assets/", r"\u002fassets\u002f")
```

Keep `instant`, the feed’s maximum updated instant, item id, stable
publication sort, and enclosure.

```rust
("<p class=\"instructions-intro\"", "</p>"),
("<p class=\"instructions-date\"", "</p>"),
```

```rust
fn changed_day(entry: &Entry) -> String {
    let f = &entry.facts;
    f.corrected.iter().chain(f.instructions_added.iter())
        .map(day).fold(day(&f.published), String::max)
}

fn updated(entry: &Entry) -> String {
    instant_of(&changed_day(entry), entry.facts.number)
}
```

- [ ] Prove what changes with a second casting in the same fixture.

Extend the correction and sibling tests in `tools/site/tests/render.rs`.
Use publication on November 26 and (addition, correction) on (26, 26),
(27, 28), (28, 27), and (28, 28) in November 2026. Expect last changes
on 26, 28, 28, and 28, and the same number of seconds after midnight.
Exercise a correction after the addition in a second render. Compare
feed ids, `published`, order, the other item, sitemap dates, and the
feed maximum. Check `Written` falls back to the addition day and is
absent with neither date. Check a restored set written before publication.

Read the entry’s search record using `common::asset(&out,
"assets/search.json")`. Assert one occurrence of the normalized
paragraphs in order, none of the heading, frame, or writing date.
Use a glossary word such as `sigil` in the work and again in the
first paragraph of commentary with that glossary term defined.
The first use in the commentary gains the term link. Compare the statement
and the rest of Formulation with and without the file. Check absence
leaves no section, label, or divider. Compare the page, parsed twin,
and decoded feed paragraphs to the entire input, including `&amp;`.

Verify: `cargo test -p site --test render` and `cargo test -p site
--test check` pass. Confirm the instructions follow any lyrics and
precede the statement only in HTML, and the twin and feed put the
statement first. Commit the frame, rendering, dates, and tests.

#### Task 2.3: distinguish the two quotations on the page

**Covers:** 2, 3

- [ ] Put the contrast on the same page in the browser fixture.

In `tools/test/chord-site.sh` before the first entry’s `[song]` write
the following, and show the corresponding rendered section from
Task 2.2 in `design/specimen/specimen.html`, with the specimen’s
face name. Insert it immediately after the lyrics section, inside
the same column, before its closing `</div>`. Keep the single
statement in the separate Entry head example. In
`tools/site/tests/render.rs` keep
`the_specimen_shows_the_named_statement_and_no_disclosure` for the
statement. In `the_specimen_shows_the_song_and_the_morphologys_lists_open`
extend `assert_in_order` with `<blockquote class="instructions">`
between the lyrics div and Chord. Check the actual reading order on
the rendered entry below.

```sh
printf 'instructions_added = 2026-11-28\n' >> "$e/entry.toml"
printf 'At a turn, imagine a reed.\n\nWhen a word returns, picture a ripple.\n\nIn a pause, hold the arc of a wave in thought.\n' > "$e/instructions.md"
```

- [ ] Catch the dial type and collapsed spaces before changing the CSS.

In `tools/frames/test-site.mjs` add the new section between lyrics
and statement in the wide and narrow order checks for the chord
fixture. Within the block serving the songful `entry`, test the
following after opening the page in each theme. Use the existing
browser instance and check its actual color scheme. Expect uppercase
or zero spacing to fail on the original CSS.

```js
for (const width of [390, 1280]) {
  for (const colorScheme of ["light", "dark"]) {
    const p = await full.newPage({
      viewport: { width, height: 900 }, colorScheme, javaScriptEnabled: false,
    });
    await p.goto(entry + "#cognitive-instructions");
    await p.evaluate(() => document.fonts.ready);
    const ok = await p.evaluate(scheme => {
      if (matchMedia("(prefers-color-scheme: dark)").matches !== (scheme === "dark")) return false;
      const h = document.querySelector("#cognitive-instructions");
      const q = document.querySelector(".entry-face blockquote.instructions");
      if (!h || !q || q.children.length !== 3) return false;
      const [a, b] = q.children;
      const style = getComputedStyle(a);
      const link = h.querySelector('a[href="#cognitive-instructions"]');
      const box = el => el.getBoundingClientRect();
      return link && box(link).width > 0 && box(h).height > 0 &&
        style.textTransform === "none" && style.fontFamily.includes("Source Serif 4") &&
        box(a).bottom < box(b).top && box(document.querySelector('[aria-labelledby="lyrics"]')).bottom < box(h).top &&
        box(q).bottom < box(document.querySelector("#statement-of-intent")).top &&
        getComputedStyle(document.querySelector(".statement")).textTransform === "uppercase";
    }, colorScheme);
    check(ok && await sideways(p), `At ${width}px in ${colorScheme} the quotations keep their type, order, and space`);
    await p.close();
  }
}
```

Run `bin/check` to build the fixture and observe the failure. Scope
all three dial selectors in `design/components/40-entry.css`, including
the phone rule and paragraph margin, to `blockquote:where(:not(.instructions))`
under `.section`. The zero specificity of `:where` lets the existing
`.section .statement` override keep its border and spacing. Use the
existing quiet date declarations for the new date. Keep the body’s
type and the `.section p` spacing.

```css
.section blockquote.instructions { margin: 0; }
.section blockquote.instructions p:last-child { margin-bottom: 0; }
.section .instructions-date {
  font: var(--type-note)/1.4 var(--font-data);
  color: var(--color-ink-quiet);
}
```

Verify: `bin/check` passes on both normal renders and both chord
renders. Inspect light and dark at both widths, verify the self-link
with script off, and compare a sibling without a set. Commit the
fixture, checks, specimen, and stylesheet.

#### Task 2.4: compose once and close with the newly ready parts

**Covers:** 4, 5, 7

- [ ] Start with two invented castings and a blind first reading.

Read `craft/AGENTS.md` and the design’s “The craft” and “Reading
the craft outside the circle.” In scratch give a writer two close
wishes, their readings, and checked returns. For example, take the
poise of a heron before a step and the balance of a heron in a turn.
Give the first a dial with two fine legs and one raised foot. Give
the second a curving neck above a banked wing and a kept song whose
phrase turns back. Use separate contexts. First walk the present
workflow and note where it supplies neither text nor delivery.
Keep these tests and counterexamples out of the skills.

- [ ] Give the writer one positive rule.

Create `craft/skills/archetypal-invocation/references/cognitive-instructions.md`.
Read the two studies at Strength as comparisons. Write the reference
in the imperative, in the positive form of December 8, along these lines.

> Take the statement exactly as locked. Read Function and role,
> Operational synthesis, and Formulation for the reach of this wish.
> Choose the relation that bears it. Check each detail of the art
> against the finished face or kept song. Let the wish stay concealed
> in that relation.
>
> Give three to five short paragraphs. Start each at a moment that
> comes of itself. End in one act of noticing, pausing, or imagining.
> Give the whole event to thought, occasion and act alike. Let the
> mind grasping the relation complete the act there. Read the set
> through in under a minute.
>
> Take each paragraph alone. Name its occasion, its one act, and
> the correspondence that carries this wish. Try the wish of a
> sibling in its place. Keep the words that distinguish this
> casting. Read again for what the recipient must supply. Leave
> the reader free, the work complete in attention and imagination,
> and the page holding only the work.

Give the file form there as positive instructions for saving
and checking a whole set against the shared contract. Make plain how
to keep the relation intelligible without a visual image. Use the
spec’s exact private inputs at gathering and its public equivalents
for an earlier casting. Keep the reader’s rationale outside the work.

- [ ] Bind the rule to the act, with a matching map in the same commit.

Edit `craft/AGENTS.md` to include composing and delivering this part
in the test for an act and to name its rule’s home. In
`craft/skills/archetypal-invocation/SKILL.md` name the reference by
its `references/` path. Update the description, “A build” steps 7
and 8, and the return. The operator still brings the bare locked
line. Gather on the first validated face whose rule agrees, including
a face returned while the song waits. The face alone decides `built`.
Keep the shared mark, both independent renderer briefs, cover, and
release package unchanged.

At gathering and on every return check `working.toml` and any
`entry/instructions.md`. On a new successful gathering put
`instructions = "pending"` above all tables. Take the locked line
from `intent.md`, then `entry/function.md`, `entry/synthesis.md`,
`entry/formulation.md`, `entry/crafting.md`, and the checked returns.
Only a kept song supplies `entry/song.md` and `entry/song-crafting.md`.
The same limits hold after an interview. Save a whole file, read
it back, and check its actual form and meaning. Then use these
top-level keys with the actual day of writing.

```toml
instructions = "saved"
instructions_written = 2026-12-12
```

Give the saved words in full in the same delivery as the face and
any song. Commit and push with the gathering. An unfinished set
leaves pending alone. Deliver the ready parts and name what waits
when saving fails. Use this return table in the act.

| What stands | Act on a return |
| --- | --- |
| Neither key on an earlier build | Keep that build’s record. Its addition follows publication. |
| Pending, no date | Finish on a request for this unpublished casting. Check a complete sealed draft and keep it. Replace only a fragment known unfinished and undelivered. |
| Saved, checked file, date | Use unchanged on a lift, a later song, or a request. Report a gap after interruption before close. Leave an uncertain resend to the operator. |
| Missing or damaged final text, or inconsistent keys and file | Recover the finished original or reconcile the conflict before writing. A delivered set is final even when state is incomplete. |

In `craft/skills/circle-opening/SKILL.md` update the trigger,
casting choice, published exceptions, sealing, and loading tables.
Distinguish a request to finish the outstanding part (the act alone)
from a send (closing step 4 alone). Resolve an ambiguous casting
first. A note, interview, song request, and send each keep their own
inputs. For a published request give the entry link with
`#cognitive-instructions` if present or say it is still due. Handle
a song request as before, including the song half of a combined
request. The send reads no composition material.

In `craft/skills/circle-closing/SKILL.md` update the description,
summary, `Waits:`, and step 4. Keep the December 11 decision and
reason for sending a song. Use Task 1.1’s table once after the push
step, from what this act brought to readiness. A kept MP3 with
lyrics becomes ready with the checked face, including when the song
was kept first. Instructions become ready for that face when saved
and checked. Name `send_song(working)` for compatible song-only
requests. Give the sent files, remainder, and reason on failure.
Keep the close standing. An explicit request can repeat a named
send, an ordinary later close sends nothing again.

Update `craft/skills/archetypal-invocation/references/site_entry_standard.md`,
`craft/README.md`, and `craft/docs/workflows.md` with the same triggers,
reads, writes, author, and stage. Point to the single rule. In
`craft/voice/voice.md` update “An entry” and “What the check holds.”
The introduction is site prose. The act’s own words are quoted
work and pass the prose check unread. Preserve the interview, Field
notes clauses, and companion. Review every changed skill and reference
line for the positive form. Stage the new reference so the tracked
tree check sees it.

- [ ] Run the independent trial before the merge.

Have a fresh reader from another model family read the invented sources
and each set without the writer’s rationale. Ask first what each
paragraph does, when, which words carry the wish, and what in the
finished forms warrants them. Ask separately what the recipient has
to supply. Swap the sets and identify the relation that fails. Check
for an assumed body, sense, device, recording, identity, outside act,
or visual faculty. Check separately for disclosed aim, pursuit, an
outcome test, promised effect, software directions, and ceremony.
Time a complete reading. A failure on any count requires a change
to the craft and a fresh trial of that case. Record the trial
revision, invented inputs, observations, and result in
`docs/evidence/2026-12-cognitive-instructions.md`.

Walk the opening, gathering, and closing with a substitute call log.
Expect `both` for a ready pair, `instructions` then `song` for a
waiting song, no call or writing on a failed face even with kept
audio, and `both` when that face succeeds. Test a failed save with
`song` followed by `instructions`, an interrupted fragment, a sealed
complete draft, and a saved set before a send. Repeat after an
interview and compare the allowed reads. A second close, note, lift,
and request to send produce zero new texts. A known transfer failure
and an uncertain send each leave a closed circle. Check a requested
repeat, ambiguity, and both outcomes of a published lookup. Record
only fixture results.

Verify: `python3 craft/bin/check` and `cargo test -p site --test check`
pass. Compare each fixture’s state, reads, full delivery, and calls
with the design. Commit the skills, map, voice, and passing evidence
together. A trial still outstanding holds the public merge.

#### Task 2.5: publish a ready set and preserve a withheld one

**Covers:** 5, 6, 7

- [ ] Prove the existing sparse boundary can carry the file.

In `tools/test/test-take-entry.sh` give `5-trial` a file before the
fixture commit. Model the old blanket retirement in the disposable
fixture first and observe that the last `cmp` below fails. Then use
the selective sequence shown. Keep the sibling and missing-private-blob
assertions. The existing `tools/take-entry.sh` already selects the
entry directory and metadata. Leave its scope unchanged.

```sh
# Before the fixture commit
w=workings/5-trial
printf 'One\n\nTwo\n\nThree\n' > "$w/entry/instructions.md"
cp "$w/entry/instructions.md" "$t/saved"
# After the first checkout and its existing assertions, in the fixture source
cmp "$t/saved" "$t/out/$w/entry/instructions.md"
git rm -q -- "$w/entry/function.md"
git -c user.name=t -c user.email=t@example.invalid commit -qm 'Retire only the published file'
sh "$here/take-entry.sh" 5-trial "$t/again" "file://$t/src"
cmp "$t/saved" "$t/again/$w/entry/instructions.md"
```

Repeat with malformed bytes and with a changed file arriving between
checkout and pull. Require an intact held copy in a fresh checkout,
a stop for a changed source, and removal only after the matching
public copy is verified. Also prove ordinary retirement of a complete
published draft and a confirmed unfinished, undelivered fragment.

- [ ] Replace the broad retirement command with an explicit selection.

Update “What holds for every entry” and steps 2, 5, 7–10 of
`docs/new-entry.md`. Keep the existing sparse and privacy limits.
Check the state table at intake. If ready, copy and `cmp` before and
after the voice and glossary passes. A set present at first publication
gets neither public date key. Confirm the full text in the live entry.
A missing or invalid set leaves the rest free to publish. Keep an
invalid file outside the public tree and report the gap.

Keep the intake commit in private scratch beside the sparse clone.
Use one scratch parent per casting, with the clone in its own
subdirectory. Preserve the file across shells and session changes.
If the file or the recorded commit is unavailable, retake the draft
and compare it with the live entry before starting retirement. In
the sparse checkout with `w` set by the routine, use this guard.
If it stops, compare the new state and bytes with what went live and repeat the decision before removing anything.

```sh
# At intake, from the root of the sparse checkout
git rev-parse --verify HEAD > ../intake.commit || exit 1
# At retirement, from the same root
taken=$(cat ../intake.commit) || exit 1
git rev-parse --verify "${taken}^{commit}" >/dev/null || exit 1
git pull --ff-only || exit 1
git diff --quiet "$taken" HEAD -- "$w/working.toml" "$w/entry" || exit 1
git diff --quiet HEAD -- "$w/working.toml" "$w/entry" || exit 1
```

Name only reviewed files to Git. For example, with just Function
and a withheld set, use `git rm -- "$w/entry/function.md"`. With
a verified public set include `"$w/entry/instructions.md"` in the
selection. Keep the existing published stage and entry address update
at the first retirement. A later retirement removes only the verified
held file. Check the staged list, commit, and push. A rejected push
requires a fresh comparison. A malformed or possibly finished source
stays available. The only fragment eligible to retire with the draft
is one confirmed unfinished and undelivered.

- [ ] Give later additions a home.

Add the continuing routine after step 10 of `docs/new-entry.md`.
The gaps mail to the liaison names the casting, gap, and recovery or
composition, without private text. The publication hand owns the
addition after publishing or records it for the next hand. Recheck
saved state for a reported gap. Recover a finished set verbatim by
the same sparse route. A private hand recovers missing or damaged
bytes from that file’s history alone. A lost source, irreconcilable
date, or contract conflict goes to the liaison and stays open. For
composition use the public procedure of Part 3 and the craft reference.
Recheck the first finished set before merging. Distinguish an addition
from correction and a voice pass. Retain the earlier decisions.

Verify: `sh tools/test/test-take-entry.sh` passes with a local fixture
remote and no broader reads. Walk the revised instructions against
the same fixture, including an unpublished pending set at publication,
a late recovery, and a subsequent fresh checkout. Commit the entry
routine and tests.

#### Task 2.6: explain the third part and verify the whole landing

**Covers:** 1, 2, 3, 4, 5, 6, 7

- [ ] Test the Method description and the listing before changing them.

In `tools/site/tests/render.rs` update the description and
`llms.txt` assertions in both `an_empty_site_renders` and
`the_method_has_two_anchored_methods_and_sourced_lineage`. The latter
still looks for “a statement of intent becomes a sigil.” Replace
that check with the new description below and require the listing
to mention the relation to the two renderings. Require the
new passage in the Method page and twin. Keep the existing checks
for both reduction methods and their anchors. Run `cargo test -p site
--test render` and confirm the mismatch, then use these strings at
the Method page’s `description` and the Method line in `tools/site/src/render.rs`.

```text
How the Wheel makes a sigil in two operations, renders it in a face and a song, and gives each working its cognitive instructions.
- [The method]({origin}/method/index.md): the rule, the two operations, Spare Direct, and the letter wheel, with cognitive instructions beside the two renderings
```

In `site/copy/method.md` after the two operations explain that an
occasion in the day gives the wish a place in thought through an act
of attention. Keep the distinction between the two renderings of the
mark and this third part drawn from the wish. Read the voice reference
and its companion together. Leave `site/copy/door.md` untouched.

- [ ] Amend the records and compare the whole patch.

Add dated December 12 amendments to
`docs/adr/0014-the-site-keeps-nothing-that-is-no-longer-true.md`
and `docs/adr/0018-an-entry-leads-with-its-art-and-its-text-opens-with-the-lyrics.md`.
Add the date to each Status line and begin its new paragraph with
`Amended 2026-12-12`. Keep prior decisions and reasons. Identify what the permission for
an addition and the placement of the work supersede. Give the reasons
from the design, distinguishing the operator’s principles from the
liaison’s choices. Update both rows in `README.md`, `docs/site.md`
(entry files, dates, rendering, search, feed, and sitemap), and
`design/README.md` (quotation types, order, and specimen). Commit
these with Method and its tests.

Verify: Run `git diff --check`, `sh tools/test/test-adr-index.sh`, and
`bin/check` from the root. Compare the patch against its current base.
Require no edits to an entry, kept face, Wheel, door, face or song
renderer, or interview.
Inspect the independent trial evidence, the reviewed patch, and D1.
Resolve findings and repeat affected trials and `bin/check` before
the one merge outside circle hours.

### Part 3: escapewheel.org, give the earlier castings their texts

Begin after the Part 2 merge. Use the merged craft and the published
inventory at the start of this pass. Give each missing casting a
separate reading and add only its finished file and date fields.
Done when the reviewed additions have merged, D2 has verified every
inventory entry live, and the evidence accounts for all earlier
bytes. A later publication owns its own gaps.

**Requirements**

1. Fix the inventory from the published tree in the design’s order.
   Skip sets already present. Keep the unstationed casting distinct.
2. Use the merged rule and each casting’s own public sources. Have
   another reader check each set, including any recovered original.
3. Preserve all prior facts, prose, forms, and records. Reconcile
   concurrent work and record the actual writing and addition days.
4. Prove coverage, unchanged earlier parts, and delivery on all surfaces.

#### Task 3.1: fix the ordered inventory from the published tree

**Covers:** 1, 3, 4

- [ ] Record the source of the inventory before assigning a single set.

From the Part 2 tree fetch the canonical `pages` ref. Read its
`Publish main at` subject to identify the public source commit.
Use that source for the inventory, even if `main` has unpublished
entries. Check the addresses against the published tree and live site.
Use a fresh scratch package as in “Shared examples.” Set `inventory`
to its absolute path. From the repository root take the following
snapshot. Verify the subject and confirm that the commit is present,
fetching canonical `main` by name if needed.

```sh
git fetch rad refs/heads/pages
pages=$(git rev-parse FETCH_HEAD)
git show -s --format=%s "$pages"
source_commit=$(git show -s --format=%s "$pages" | sed -n 's/^Publish main at //p')
git rev-parse --verify "$source_commit^{commit}"
git ls-tree --name-only "${pages}:entries" > "$inventory/live"
git ls-tree -r --name-only "$source_commit" -- entries > "$inventory/files"
git archive "$source_commit" site/wheel | tar -xf - -C "$inventory"
```

Use this `src/main.rs` and run `cargo run --quiet` in that package.
Commit the two revisions, the ordered output, and already supplied or
outstanding cases in `docs/evidence/2026-12-cognitive-instructions.md`.
Include the Part 2 craft revision separately.

```rust
use std::{collections::BTreeSet, fs};
fn strings(file: &str) -> BTreeSet<String> {
    fs::read_to_string(file).unwrap().lines().map(String::from).collect()
}
fn wheel(name: &str) -> toml::Table {
    toml::from_str(&fs::read_to_string(format!("site/wheel/{name}.toml")).unwrap()).unwrap()
}
fn rows<'a>(v: &'a toml::Table, key: &str) -> &'a [toml::Value] {
    v.get(key).map(|a| a.as_array().unwrap().as_slice()).unwrap_or_default()
}
fn main() {
    let live = strings("live");
    let files = strings("files");
    let entries: BTreeSet<_> = files.iter().filter_map(|f|
        f.strip_prefix("entries/")?.strip_suffix("/entry.toml").map(String::from)
    ).collect();
    assert_eq!(live, entries);
    let mut ordered = Vec::new();
    for domain in ["0-hub", "1-east", "2-south", "3-west", "4-north"] {
        for group in rows(&wheel(domain), "set") {
            for s in rows(group.as_table().unwrap(), "station") {
                for (i, face) in rows(s.as_table().unwrap(), "faces").iter().enumerate() {
                    let n = s["seq"].as_integer().unwrap();
                    let rank = match i { 1 => 0, 0 => 1, _ => 2 };
                    ordered.push((rank, n, i, format!("{n}-{}", face.as_str().unwrap())));
                }
            }
        }
    }
    ordered.sort();
    let mut slugs: Vec<_> = ordered.into_iter().map(|row| row.3).collect();
    let mut apart: Vec<_> = rows(&wheel("apart"), "face").iter().map(|f|
        format!("{}-{}", f["at"].as_integer().unwrap(), f["face"].as_str().unwrap())
    ).collect();
    apart.sort_by_key(|s| s == "9-unison");
    slugs.extend(apart);
    assert_eq!(slugs.len(), live.len());
    assert_eq!(slugs.iter().cloned().collect::<BTreeSet<_>>(), live);
    for slug in slugs {
        let have = files.contains(&format!("entries/{slug}/instructions.md"));
        println!("{} {slug}", if have { "have" } else { "due" });
    }
}
```

At `02f3e61e` on `pages` the comparison list has five second
castings, eleven first castings, and Unison. Recompute it. A station’s number sorts
as an integer. A face’s position in `faces` determines its casting.
A new third or later casting follows the firsts in station and
casting order before the separate list.

| Group | Full slugs in order at this reading |
| --- | --- |
| Second | `0-isobar`, `1-marrow`, `2-calx`, `3-diastole`, `4-lamina` |
| First | `0-salt-and-void`, `1-panthera`, `2-datum-zero`, `3-tide-basin`, `4-meniscus`, `5-nadir`, `6-cupel`, `7-athanor`, `8-thermal`, `9-perfusion`, `10-diaphane` |
| Apart | `9-unison` |

- [ ] Reconcile the list with the latest working base.

Recheck for sets already landed, including additions since the
snapshot. Keep the first finished set. Check the publication hand’s
reported gaps and follow Task 2.5 before assigning any to composition.
The older entries predate activation and need no private lookup.
Give priority to published second castings at No 0 through No 6,
skipping any unpublished number. Record new publications after the
snapshot separately for their own publication hands.

Verify: Compare the ordered list with the design’s “Which entries”
and the published entry directories. Account for each difference by
full slug. Require one row per published entry, no overlap between
Unison and Perfusion, and an identified owner for each gap.

#### Task 3.2: write, read, and add each missing set

**Covers:** 1, 2, 3

- [ ] Take the queue from Task 3.1, under “Order and time.”

Follow the inventory in Task 3.1 and the concurrency limits in
“Order and time.” Give each writer the merged
`craft/skills/archetypal-invocation/references/cognitive-instructions.md`,
one slug, and the following source list under `entries/<slug>/`.
Use `entry.toml` for identity and song state, the exact opening
statement of `formulation.md`, `function.md`, `synthesis.md`, and
`crafting.md`. Check each borrowed dial detail against the kept
face and each song detail against the finished song as published,
including `song.md` where it stands. Both reductions and the twelve
currently songless entries take the same rule. A station, account
of a wear, or another casting cannot supply a missing wish. Flag a
missing or ambiguous statement for identification and keep going.
Read Unison by its own statement, apart from the stations. Leave
the studies in the design as studies.

- [ ] Require one independent reading per slug.

A reader of another family gets the same public sources and the
draft alone. Use the questions and independent checks of Task 2.4.
For siblings, try the other wish and say what breaks. Record the
reader model from the run, slug, outcome, and any revision and new
reading. A newly composed draft can return to its writer. A finished
source that cannot pass goes through recovery or escalation under
Task 2.5. Keep the first finished text intact. Resolve every
outstanding row before closing this part.

- [ ] Integrate accepted sets in order.

One integrator rechecks the current entry and any gap before writing.
Withdraw a duplicate, read the winning set, and account for it in
the inventory. Copy the exact accepted bytes as `instructions.md`.
Insert the addition date above any table, after `published`, with
`instructions_written` only if earlier. For a set written December 12
and going live December 13 use the following two lines.

```toml
instructions_added = 2026-12-13
instructions_written = 2026-12-12
```

If made and added on December 13 use only the first line. Confirm
a recovered writing day against its saved record. Keep the original
formatting and all prior bytes. Do not reserialize the TOML. Agree
on the publication day with D2 and check it again before merging.
If delivery slips before merge, update the addition day, preserve
the actual writing day, and recheck. Keep commits small, in order,
with one casting’s two files together. Record verdicts separately
in the evidence. No circle, send, or change of an earlier part is
involved.

Verify: Build with `sh tools/build-tool.sh site`, then run
`target/bin/site check`. Compare every saved file to its read draft
with `cmp`. Check the per-slug verdicts and the diff in inventory
order. Commit the additions and reading record.

#### Task 3.3: prove the earlier work stands and land the additions

**Covers:** 2, 3, 4

- [ ] Compare the actual patch against its current base.

Have the independent reader repeat this check after any rebase.
Export `BASE` as the full commit on which the Part 3 patch rests and
`DUE` as the absolute path to a scratch file of the full slugs supplied by this patch,
one per line in inventory order. Account separately for a concurrent
winner verified against the inventory. Use a clean, committed tree.

Inspect the mode and complete list in `git diff --raw --no-renames
"$BASE" HEAD`. Require only the evidence file and, per supplied slug,
one new regular `instructions.md` (100644) and one modified `entry.toml`
of unchanged mode. Export `audit` as a fresh scratch directory.
Run the following with `sh`. The sorted file lists must match and
each original must compare byte for byte after stripping just the new
date lines. Check in the diff that each date is an insertion and that
the site reads it at top level.

```sh
set -eu
git diff --name-only --no-renames "$BASE" HEAD -- . \
  ':(exclude)docs/evidence/2026-12-cognitive-instructions.md' > "$audit/actual"
: > "$audit/expected"
while IFS= read -r slug; do
    p="entries/$slug"
    printf '%s\n' "$p/entry.toml" "$p/instructions.md" >> "$audit/expected"
    git show "$BASE:$p/entry.toml" > "$audit/before"
    git show "HEAD:$p/entry.toml" > "$audit/after"
    grep -Eq '^instructions_added = [0-9]{4}-[0-9]{2}-[0-9]{2}$' "$audit/after"
    sed -E '/^instructions_(added|written) = [0-9]{4}-[0-9]{2}-[0-9]{2}$/d' \
      "$audit/after" > "$audit/original"
    cmp "$audit/before" "$audit/original"
done < "$DUE"
LC_ALL=C sort "$audit/expected" > "$audit/want"
LC_ALL=C sort "$audit/actual" > "$audit/got"
diff -u "$audit/want" "$audit/got"
```

This excludes a changed observation, dial, package, lyric, audio
reference, reduction, correction, and sibling outside the batch. Also
compare the snapshot and final entries, faces, and Wheel. Identify
every independent intervening change by revision. Recheck a changed
source and its reading. Resolve discrepancies before proceeding.

- [ ] Check the publication candidate.

Run `bin/check`, inspect `target/check-a`, and compare the D2 surfaces
with the inventory. Check the intended day again and take the
reviewed patch to `main`. Record the base, per-entry comparisons,
checks, and publication handoff in the evidence. Each first-publication
set already in the inventory keeps its original lack of added dates.

Verify: The comparison exits zero, each inventory row has its own
checked text, and `bin/check` reports everything passes on the final
tree. Confirm the reviewed revision merged and give D2 the revision
and inventory. Leave live verification to D2.

## Deploy tasks

Keep both tasks labeled `deploy`, with the part and order shown.
These are separate from the task chains that produce patches.

### D1. Confirm the companion before Part 2

**Label:** `deploy`. Part 1’s private hand, after its merge and before
the Part 2 build, outside circle hours.

- [ ] Confirm availability.

Verify the update reached the checkout that supplies the tool.
Arrange a fresh host and discover both calls in a fresh process
there. Compare the loaded revision with the tested one and confirm
the substitute transfer proof on that revision. Keep the evidence
private. A push or a still-running old process cannot establish
availability. If discovery or the revision differs, retain the
previous craft and repeat the check after correcting the deployment.

Done when the new and compatible interfaces are confirmed live and the
part state records readiness. Confirm this still holds at Part 2 merge.

### D2. Publish and verify the inventory

**Label:** `deploy`. Part 3’s publication hand, immediately after its
merge, on the day used for the additions.

- [ ] Check readiness to publish.

Check the seed’s clean canonical `main` contains both public
merges. Check whether the revision is already live. Follow
[Publishing](../../site.md#publishing) where a publish is needed.

```sh
(cd tools/frames && corepack pnpm install --frozen-lockfile)
sh tools/build-tool.sh site
target/bin/site publish
```

- [ ] Read back the live site.

Verify the served revision after the Pages poll. Compare the
public bytes with the same revision’s rendering, using the search
asset address in the live `/llms.txt`. A stale cached response calls
for a recheck. Verify each `/entries/<slug>/`, its
`#cognitive-instructions` target, `index.md`, the matching `/feed.xml`
item, search record, and `/sitemap.xml` date. Read the ordered text,
introduction, dates, statement position, id, and item order against
the inventory and the before tree. Check `/method/` and its twin.
Compare a songless entry, a sibling pair, and Unison at both widths.
Check the first and last entries even when the queue has grown.

- [ ] Keep evidence of delivery.

Record the published source and `pages` commits, UTC check
time, checked addresses and results per slug, and the comparison
evidence in `docs/evidence/2026-12-cognitive-instructions.md` by a
documentation patch. If the publication day changed after merge,
reconcile the addition dates by a reviewed metadata patch, check,
publish, and verify again. Preserve the writing dates. Where an
original was withheld finish its retirement only after live equality.

Done when every frozen row passes on the live site and the evidence
is committed. A later gap belongs to its publication hand. Keep
private evidence out of the public record.

## Outside review

Gemini 4 Neon High reviewed the plan on December 12, 2026. The run
record confirms the model. The six findings led to these changes.

| Finding | Disposition |
| --- | --- |
| Removing checkbox lines lost instructions. | Keep the review, fixture order, location of the routine, and deploy steps in complete paragraphs. The deploy steps travel separately from the generated build tasks. |
| The specimen separates the statement from the art. | Keep the statement in Entry head and add the work after the lyrics in the art example. Check order on a real rendered fixture. |
| Two tests hold the Method description. | Name both tests and update both descriptions and listings. |
| The lyric label is hidden and the test did not verify theme selection. | Measure the entire section and assert the requested color scheme for each viewport. |
| A shell variable would lose the intake revision between sessions. | Keep the revision beside the sparse clone through retirement. |
| The deploy instruction used a British spelling. | Use American spelling. |

## Library

What test technique can expose disagreement about accepted files and
unchanged words across two independent readers, so the plan can choose
shared cases and separate checks for delivery? The library was consulted.
The [design’s reading](../specs/2026-12-12-cognitive-instructions-design.md#library)
already covers the independent reader’s trial. The plan’s own reading
is in `pentaxis93-library: citations/escapewheel.org/2026-12-12-cognitive-instructions.md`.
The record lists no corrections.
