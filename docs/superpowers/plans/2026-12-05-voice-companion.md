# The voice reference's companion: implementation plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Land `site/voice-passages.md`, the voice reference's companion of
made-up model passages, served beside the reference, held by `site check`,
and pointed to wherever a writer is pointed to the reference.

**Architecture:** The companion is a Markdown file whose passages are fenced
blocks labeled by section. `tools/site/src/voice.rs` gains a reader of those
blocks, and `check::voice` holds each passage to the four refusals it holds
everywhere. The render writes the file byte for byte at the site's root and
lists it in `llms.txt`, as it does the reference.

**Tech stack:** Rust (`tools/site`, with `pulldown-cmark` 0.13), Markdown,
and the repository's `bin/check`.

The design is
[2026-12-05-voice-companion-design.md](../specs/2026-12-05-voice-companion-design.md),
approved by the operator on 2026-12-05 (05:31Z). Every word of the
companion is in its section "The companion's text"; this plan never
restates it.

All commands run from the repository's root. A commit's subject is one
imperative sentence with no prefix, by `AGENTS.md`.

---

## The files

| File | Responsibility |
|---|---|
| `site/voice-passages.md` | new: the companion, cut from the spec |
| `tools/site/src/voice.rs` | reads the companion's blocks; names a clause's rule |
| `tools/site/src/check.rs` | `voice` reads the companion; `WRITTEN_FIRST` gains its name |
| `tools/site/src/render.rs` | writes the file at the root; lists it in `llms.txt` |
| `tools/site/tests/check.rs`, `render.rs`, `publish.rs` | their tests |
| `site/voice.md`, `docs/site.md`, `docs/new-entry.md`, `AGENTS.md`, `README.md`, `docs/adr/0015-…` | the pointers and the record |
| `docs/evidence/2026-12-voice-companion.md` | new: the change's evidence |

---

### Task 1: The companion's text

**Files:**
- Create: `site/voice-passages.md`

- [ ] **Step 1: Read dialing's facts at their source's address**

The spec cites The BSS Sundial Glossary. Each entry is read as the page's
own text, not through a summarizing tool:

```sh
for n in "" 7/ 8/ 16/ 19/; do
  curl -s "https://archive.sundialsoc.org.uk/discussions/glossary-a-z/$n" \
    | sed -e 's/<[^>]*>//g' \
    | grep -i -E 'physical structure of a sundial|generates the shadow edge|indicating the shadow position|polar-pointing style|about which the Earth rotates'
done
```

Expected: five lines among the output, one for each of the entries
gnomon ("the physical structure of a sundial which casts the shadow"),
style ("the line in space which generates the shadow edge used to indicate
the time on the dial plate"), hour line ("The line on a dial plate
indicating the shadow position at a particular time"), polos ("An old term
for a polar-pointing style"), and axis ("the line running through the true
North and South poles about which the Earth rotates").

If an entry's wording differs from these, bring the sentence of the
`synthesis` passage that rests on it to the page's wording, in the spec
and in the file, and tell the operator. If the address no longer answers,
stop and tell the operator: the citation must be one a reader can open.

- [ ] **Step 2: Cut the file from the spec**

```sh
awk '/^`````markdown$/{on=1;next} /^`````$/{on=0} on' \
  docs/superpowers/specs/2026-12-05-voice-companion-design.md \
  > site/voice-passages.md
head -3 site/voice-passages.md; tail -3 site/voice-passages.md
grep -c '^```' site/voice-passages.md
```

Expected: the file opens with `# The site's voice: model passages`, ends
with the last line under Fathom's pair, and holds 38 fence lines (19
blocks: 4 `fails`, 6 `recording`, 3 naming passages, 1 `reflections`,
and 5 `field-notes`, each opened and closed; and no other fence).

- [ ] **Step 3: Commit**

```sh
git add site/voice-passages.md
git commit -m "Add the voice reference's companion of made-up model passages"
```

---

### Task 2: The check reads the companion's passages

**Files:**
- Modify: `tools/site/src/voice.rs`
- Modify: `tools/site/src/check.rs` (`voiced`, `voice`)
- Test: `tools/site/src/voice.rs` (its `tests` module), `tools/site/tests/check.rs`

- [ ] **Step 1: Write the failing unit tests**

In `tools/site/src/voice.rs`, inside `mod tests`, after
`the_references_cases_are_judged_as_they_are_marked`:

```rust
    /// A companion with one passage for each section, each with a word.
    fn companion() -> String {
        MODELED
            .iter()
            .map(|label| format!("```{label}\nThe dial is still.\n```\n\n"))
            .collect()
    }

    #[test]
    fn the_companions_passages_are_its_blocks_labeled_with_a_section() {
        let text = format!(
            "# A companion\n\n```fails\nIt steadies you.\n```\n\n```recording\nI love it!\n```\n\n{}",
            companion()
        );
        let (found, problems) = passages(&text);
        assert_eq!(problems, Vec::<String>::new());
        let labels: Vec<_> = found.iter().map(|p| p.label).collect();
        assert_eq!(labels, MODELED);
        assert_eq!(found[0].line, 11);
        assert_eq!(found[0].text, "The dial is still.\n");
        assert_eq!(found[0].place(), Place::Elsewhere);
        assert_eq!(found[3].place(), Place::Witness);
        assert_eq!(found[4].place(), Place::Witness);
        // The failing telling and the recording are passed over, whatever
        // they hold.
        assert_eq!(unkept(&text), Vec::<String>::new());
    }

    #[test]
    fn a_passage_is_held_to_the_four_refusals_as_its_section() {
        let text = companion().replacen(
            "```synthesis\nThe dial is still.",
            "```synthesis\nI turn the dial for you.",
            1,
        );
        assert_eq!(
            unkept(&text),
            [
                "its synthesis passage at line 5: \"I\" breaks clause 3 of site/voice.md: a first person stands only in an entry's Field notes and Reflections",
                "its synthesis passage at line 5: \"you\" breaks clause 1 of site/voice.md: the text never speaks to its reader",
            ]
        );
        // A first person stands in a Field note, and a second never does.
        let text = companion().replacen(
            "```field-notes\nThe dial is still.",
            "```field-notes\nI turn the dial for you.",
            1,
        );
        assert_eq!(
            unkept(&text),
            ["its field-notes passage at line 17: \"you\" breaks clause 1 of site/voice.md: the text never speaks to its reader"]
        );
        // A block quote in a passage is passed over, as in an entry.
        let text = companion().replacen(
            "```formulation\nThe dial is still.",
            "```formulation\n> THIS MY WISH\n\nThe dial is still.",
            1,
        );
        assert_eq!(unkept(&text), Vec::<String>::new());
    }

    #[test]
    fn a_block_of_another_form_and_a_section_with_no_passage_are_refused() {
        for (block, problem) in [
            (
                "```notes\nA line.\n```\n",
                "its block at line 1 is labeled \"notes\", which is no label of the companion's",
            ),
            ("```\nA line.\n```\n", "its block at line 1 has no label"),
            (
                "    A line.\n",
                "its code block at line 1 is indented, and has no label",
            ),
        ] {
            assert_eq!(unkept(&format!("{block}\n{}", companion())), [problem]);
        }
        let text = companion().replacen(
            "```reflections\nThe dial is still.",
            "```reflections\n> A quotation alone.",
            1,
        );
        assert_eq!(unkept(&text), ["its reflections passage at line 13 holds no word"]);
        let text = companion().replacen("```reflections\n", "```fails\n", 1);
        assert_eq!(unkept(&text), ["it has no reflections passage"]);
        assert_eq!(unkept("").len(), 5);
    }

    #[test]
    fn a_block_is_known_wherever_and_however_it_is_fenced() {
        // A tilde fence, an info string with further words, and a block in
        // a list or a block quote are each a passage; a line is counted
        // through a carriage return; and a passage of punctuation alone,
        // or of a heading alone, is judged as it would be in an entry.
        let text = companion()
            .replacen("```function\nThe dial is still.\n```", "~~~function\nThe dial is yours.\n~~~", 1)
            .replacen("```synthesis\n", "```synthesis as dialing gives it\n", 1)
            .replacen(
                "```formulation\nThe dial is still.\n```",
                "- An item.\n\n  ```formulation\n  The dial is ours.\n  ```",
                1,
            )
            .replacen(
                "```reflections\nThe dial is still.\n```",
                "> ```reflections\n> # The dial is still!\n> ```",
                1,
            )
            .replace('\n', "\r\n");
        assert_eq!(
            unkept(&text),
            [
                "its function passage at line 1: \"yours\" breaks clause 1 of site/voice.md: the text never speaks to its reader",
                "its formulation passage at line 11: \"ours\" breaks clause 2 of site/voice.md: no \"we\" and no \"our\"",
                "its reflections passage at line 15: \"!\" breaks clause 12 of site/voice.md: no exclamation mark",
            ]
        );
        let text = companion().replacen(
            "```field-notes\nThe dial is still.",
            "```field-notes\n...",
            1,
        );
        assert_eq!(unkept(&text), ["its field-notes passage at line 17 holds no word"]);
    }

    #[test]
    fn the_repositorys_own_companion_is_kept() {
        let path =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../site/voice-passages.md");
        let text = std::fs::read_to_string(path).unwrap();
        assert_eq!(unkept(&text), Vec::<String>::new());
        assert_eq!(passages(&text).0.len(), 9);
    }
```

- [ ] **Step 2: Run them and see them fail**

Run: `cargo test -p site --lib voice`
Expected: the build fails: `MODELED`, `passages`, and `unkept` are not found.

- [ ] **Step 3: Write the reader**

In `tools/site/src/voice.rs`, after `misjudged` and before `prose`:

```rust
/// The sections the reference's companion models, as it labels a passage:
/// each as the section's file is named.
pub const MODELED: [&str; 5] = [
    "function",
    "synthesis",
    "formulation",
    "reflections",
    "field-notes",
];

/// A passage of the companion: the label of its block, the line of the
/// companion at which the block opens, and its Markdown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Passage {
    pub label: &'static str,
    pub line: usize,
    pub text: String,
}

impl Passage {
    /// Where the passage stands: a Reflection and a Field note where a
    /// first person may, and any other section elsewhere.
    #[must_use]
    pub fn place(&self) -> Place {
        match self.label {
            "reflections" | "field-notes" => Place::Witness,
            _ => Place::Elsewhere,
        }
    }
}

/// The companion's passages, in its order, and what is wrong with the form
/// of its blocks. A block labeled `fails` or `recording` is passed over.
/// By CommonMark a fence left open closes at the text's end, so it is not
/// refused as such; it swallows what follows, and a section left with no
/// passage is refused.
#[must_use]
pub fn passages(companion: &str) -> (Vec<Passage>, Vec<String>) {
    let mut found = Vec::new();
    let mut problems = Vec::new();
    let mut open = None::<Passage>;
    for (event, range) in Parser::new_ext(companion, Options::empty()).into_offset_iter() {
        match event {
            Event::Start(Tag::CodeBlock(kind)) => {
                let line = companion[..range.start].matches('\n').count() + 1;
                match kind {
                    CodeBlockKind::Indented => problems.push(format!(
                        "its code block at line {line} is indented, and has no label"
                    )),
                    CodeBlockKind::Fenced(info) => match info.split_whitespace().next() {
                        Some("fails" | "recording") => {}
                        Some(label) => match MODELED.iter().copied().find(|known| *known == label) {
                            Some(label) => {
                                open = Some(Passage {
                                    label,
                                    line,
                                    text: String::new(),
                                });
                            }
                            None => problems.push(format!(
                                "its block at line {line} is labeled {label:?}, which is no label of the companion's"
                            )),
                        },
                        None => problems.push(format!("its block at line {line} has no label")),
                    },
                }
            }
            Event::Text(text) => {
                if let Some(passage) = open.as_mut() {
                    passage.text.push_str(&text);
                }
            }
            Event::End(TagEnd::CodeBlock) => {
                if let Some(passage) = open.take() {
                    if !prose(&passage.text)
                        .iter()
                        .any(|block| block.chars().any(char::is_alphanumeric))
                    {
                        problems.push(format!(
                            "its {} passage at line {} holds no word",
                            passage.label, passage.line
                        ));
                    }
                    found.push(passage);
                }
            }
            _ => {}
        }
    }
    for label in MODELED {
        if !found.iter().any(|passage| passage.label == label) {
            problems.push(format!("it has no {label} passage"));
        }
    }
    (found, problems)
}

/// What the companion holds that the check refuses, one line to each: the
/// problems of its blocks' form, and each word the voice refuses in a
/// passage, read as its section's text in an entry.
#[must_use]
pub fn unkept(companion: &str) -> Vec<String> {
    let (found, mut problems) = passages(companion);
    for passage in &found {
        for block in prose(&passage.text) {
            for refusal in refusals(&block, passage.place()) {
                problems.push(format!(
                    "its {} passage at line {}: \"{}\" breaks clause {} of site/voice.md: {}",
                    passage.label,
                    passage.line,
                    refusal.word,
                    refusal.clause,
                    rule(refusal.clause)
                ));
            }
        }
    }
    problems
}

/// A clause's rule, as a problem states it.
#[must_use]
pub fn rule(clause: u8) -> &'static str {
    match clause {
        1 => "the text never speaks to its reader",
        2 => "no \"we\" and no \"our\"",
        3 => "a first person stands only in an entry's Field notes and Reflections",
        _ => "no exclamation mark",
    }
}
```

In `tools/site/src/check.rs`, `voiced` takes the rule from there. Replace:

```rust
        .map(|refusal| {
            let rule = match refusal.clause {
                1 => "the text never speaks to its reader",
                2 => "no \"we\" and no \"our\"",
                3 => "a first person stands only in an entry's Field notes and Reflections",
                _ => "no exclamation mark",
            };
            format!(
                "{}: \"{}\" breaks clause {} of site/voice.md: {rule}",
                text.at, refusal.word, refusal.clause
            )
        })
```

with:

```rust
        .map(|refusal| {
            format!(
                "{}: \"{}\" breaks clause {} of site/voice.md: {}",
                text.at,
                refusal.word,
                refusal.clause,
                voice::rule(refusal.clause)
            )
        })
```

- [ ] **Step 4: Run the unit tests and see them pass**

Run: `cargo test -p site --lib voice`
Expected: every test of `voice::tests` passes. If a line number in a test
differs from what the reader reports, count the lines of the test's text
before changing either.

- [ ] **Step 5: Write the failing test of the check**

In `tools/site/tests/check.rs`, after `the_references_cases_are_held_by_the_check`:

```rust
#[test]
fn the_companions_passages_are_held_by_the_check() {
    let s = site();
    entry(s.path(), 0, "salt-and-void", "Salt & Void");
    lacks(s.path(), &["site/voice-passages.md"]);
    let path = s.path().join("site/voice-passages.md");
    let original = fs::read_to_string(&path).unwrap();

    // A word the voice refuses in a passage is a problem that names the
    // passage and its line.
    let note = "At first sight on the wrist, Gnomon read as a fault.";
    assert!(original.contains(note));
    fs::write(
        &path,
        original.replacen(note, "At first sight on your wrist, Gnomon read as a fault.", 1),
    )
    .unwrap();
    let found = problems(s.path());
    assert!(
        found.iter().any(|p| p
            .starts_with("site/voice-passages.md: its field-notes passage at line ")
            && p.ends_with(
                ": \"your\" breaks clause 1 of site/voice.md: the text never speaks to its reader"
            )),
        "{found:#?}"
    );

    // The same word in a recording passes.
    let recording = "First look at it on the wrist,";
    assert!(original.contains(recording));
    fs::write(
        &path,
        original.replacen(recording, "First look at it on your wrist,", 1),
    )
    .unwrap();
    lacks(s.path(), &["site/voice-passages.md"]);

    // A section with no passage, and a companion that cannot be read.
    fs::write(&path, original.replacen("```reflections\n", "```fails\n", 1)).unwrap();
    has(
        s.path(),
        "site/voice-passages.md: it has no reflections passage",
    );
    fs::remove_file(&path).unwrap();
    has(s.path(), "site/voice-passages.md: cannot be read");
}
```

- [ ] **Step 6: Run it and see it fail**

Run: `cargo test -p site --test check the_companions_passages_are_held_by_the_check`
Expected: FAIL: no problem names `site/voice-passages.md`.

- [ ] **Step 7: Have the check read the companion**

In `tools/site/src/check.rs`, in `voice`, replace the doc comment's last
clause and add the companion's reading before `problems` is returned:

```rust
/// The site's voice (`site/voice.md`), where a machine can hold it: what
/// `voiced` finds in each of `texts`, each of the reference's own cases
/// that is judged otherwise than it is marked, and what the reference's
/// companion (`site/voice-passages.md`) holds that `voice::unkept` refuses.
#[must_use]
pub fn voice(root: &Path) -> Vec<String> {
    let mut problems: Vec<_> = texts(root).iter().flat_map(voiced).collect();
    match fs::read_to_string(root.join("site/voice.md")) {
        Ok(reference) => match voice::misjudged(&reference) {
            Ok(cases) => problems.extend(
                cases
                    .into_iter()
                    .map(|line| format!("site/voice.md: its case {line}")),
            ),
            Err(error) => problems.push(format!("site/voice.md: {error}")),
        },
        Err(error) => problems.push(format!("site/voice.md: cannot be read: {error}")),
    }
    match fs::read_to_string(root.join("site/voice-passages.md")) {
        Ok(companion) => problems.extend(
            voice::unkept(&companion)
                .into_iter()
                .map(|line| format!("site/voice-passages.md: {line}")),
        ),
        Err(error) => problems.push(format!("site/voice-passages.md: cannot be read: {error}")),
    }
    problems
}
```

- [ ] **Step 8: Run the site's tests**

Run: `cargo test -p site`
Expected: every test passes, `the_repositorys_own_text_keeps_the_voice`
among them, which now also holds the repository's own companion. A test
of another rule that fails because its made-up site lacks the companion
gets the companion from `site_in`, which copies `site/` whole; if one
builds its site otherwise, give it the file there.

- [ ] **Step 9: Format, lint, and commit**

```sh
cargo fmt
cargo clippy --all-targets -- -D warnings
git add tools/site/src/voice.rs tools/site/src/check.rs tools/site/tests/check.rs
git commit -m "Hold the companion's passages to the voice's four refusals"
```

---

### Task 3: The render serves and lists the companion

**Files:**
- Modify: `tools/site/src/render.rs` (the `llms.txt` lines; where `voice.md` is written)
- Modify: `tools/site/src/check.rs` (`WRITTEN_FIRST`)
- Test: `tools/site/tests/render.rs`, `tools/site/tests/publish.rs` (`NAMES`)

- [ ] **Step 1: Extend the reference's render test**

In `tools/site/tests/render.rs`, in
`the_voice_reference_is_served_as_written_and_listed_in_llms_txt`, after
the three assertions on the reference's place in `llms.txt`:

```rust
    assert_eq!(
        fs::read(out.join("voice-passages.md")).unwrap(),
        fs::read(s.path().join("site/voice-passages.md")).unwrap()
    );
    let passages = "- [Voice passages](https://escapewheel.org/voice-passages.md): the voice reference's companion: made-up model passages for an entry's sections, each beside the telling or the recording it is set against";
    let lines: Vec<_> = optional.lines().collect();
    let at = lines.iter().position(|l| *l == line).unwrap();
    assert_eq!(lines[at + 1], passages, "{llms}");
```

and at the test's end:

```rust
    assert_eq!(
        site::preview::content_type(Path::new("voice-passages.md")),
        "text/markdown; charset=utf-8"
    );
    assert!(site::check::written_at_top("voice-passages.md"));
```

The test's own assertions that the sitemap and the search index hold no
"voice" already cover the companion. Its assertions on the pages and on
the output's directories name the reference alone, so each gains the
companion beside it:

```rust
    assert!(!out.join("voice-passages").exists());
```

and, in the loop over the pages:

```rust
            let page = String::from_utf8(bytes).unwrap();
            assert!(!page.contains("voice.md"), "{path}");
            assert!(!page.contains("voice-passages.md"), "{path}");
```

In `tools/site/tests/publish.rs`, in `NAMES`, set `voice-passages.md`
before `voice.md` (the list is in the order of the names' bytes):

```rust
const NAMES: &str = "404.html\napple-touch-icon.png\napproaches\nassets\ncard-<hash>.png\ncolophon\nfavicon.ico\nfeed.xml\nglossary\nindex.html\nindex.md\ninstall\nllms.txt\nmethod\nrobots.txt\nsearch\nsitemap.xml\nvoice-passages.md\nvoice.md\nwheel";
```

`-` sorts before `.`, so `voice-passages.md` precedes `voice.md`.

- [ ] **Step 2: Run them and see them fail**

Run: `cargo test -p site --test render the_voice_reference && cargo test -p site --test publish`
Expected: FAIL: `voice-passages.md` is not in the output, and the
published tree's names differ.

- [ ] **Step 3: Serve and list the file**

In `tools/site/src/render.rs`, after the lines that write `voice.md`:

```rust
    let passages = fs::read(root.join("site/voice-passages.md"))
        .map_err(|e| one(format!("site/voice-passages.md: {e}")))?;
    write(out, "voice-passages.md", &passages).map_err(one)?;
```

and, where `llms.txt` lists the reference, after its `writeln!`:

```rust
        let _ = writeln!(
            out,
            "- [Voice passages]({origin}/voice-passages.md): the voice reference's companion: made-up model passages for an entry's sections, each beside the telling or the recording it is set against"
        );
```

In `tools/site/src/check.rs`, in `WRITTEN_FIRST`, after `"voice.md",`:

```rust
    "voice-passages.md",
```

- [ ] **Step 4: Run the site's tests**

Run: `cargo test -p site`
Expected: every test passes.

- [ ] **Step 5: Format, lint, and commit**

```sh
cargo fmt
cargo clippy --all-targets -- -D warnings
git add tools/site
git commit -m "Serve the companion beside the voice reference and list it for agents"
```

---

### Task 4: The pointers and the record

**Files:**
- Modify: `site/voice.md`, `docs/site.md`, `docs/new-entry.md`, `AGENTS.md`, `README.md`, `docs/adr/0015-the-site-speaks-as-an-observer-and-its-voice-is-held-to-one-reference.md`

- [ ] **Step 1: The reference**

In `site/voice.md`, after the paragraph that ends "Where the site has no
example, one is made up and marked as made up." and before "The reference
grows by observed failure.", add:

```markdown
An example here is a sentence long. Passages at the length of an entry's
section, each made up, stand in this reference's companion,
`site/voice-passages.md`, which the site serves at `/voice-passages.md`.
The companion sets no rule: where a passage there and a clause here
differ, the clause holds.
```

In its section "What the check holds", after the paragraph that ends "A
song's title and credit are read; its lyrics are verse, and pass unread.",
add:

```markdown
It also reads the companion's passages: each fenced block of
`site/voice-passages.md` that is labeled with a section's name, as that
section's text in an entry. A block labeled `fails` or `recording` is
passed over.
```

- [ ] **Step 2: The site's reference page**

In `docs/site.md`, at the end of the section "The voice" (after the
paragraph that begins "The render serves the reference byte for byte"),
add:

````markdown
[site/voice-passages.md](../site/voice-passages.md) is the reference's
companion: made-up model passages at the length of an entry's section,
for the five sections in which the audit of 4 December 2026 found failing
sentences. It sets no rule. Each passage is a fenced block labeled with
its section's name (`function`, `synthesis`, `formulation`, `reflections`,
or `field-notes`), and it stands beside a block labeled `fails`, a telling
that fails, or `recording`, a made-up recording.
[The design](superpowers/specs/2026-12-05-voice-companion-design.md) gives
the operator's decisions and how the companion changes: by observed
failure, with the operator's approval, and never by a passage drawn from a
real entry or a real recording.

`site check` reads the companion's code blocks. It holds each passage to
the four refusals above, as its section's text in an entry: `reflections`
and `field-notes` stand where a first person may. It passes over the
blocks labeled `fails` and `recording`. It refuses a code block that is
indented or that bears another label or none, a passage that holds no
word, and a companion in which any of the five sections has no passage. A
problem names the passage and the line at which its block opens:

```text
site/voice-passages.md: its <label> passage at line <n>: "<word>" breaks clause <c> of site/voice.md: <rule>
```

The render serves the companion byte for byte at `/voice-passages.md` and
lists it in `llms.txt` after the reference. Like the reference, it has no
HTML page, no link from a page, no place in the sitemap, and no record in
search.
````

- [ ] **Step 3: The entry routine**

In `docs/new-entry.md`:

1. In "What holds for every entry", in the item "The voice is the
   site's", after its last sentence (which ends "clause by clause."), add:
   "[Its companion](../site/voice-passages.md) shows the voice at the
   length of a section, in made-up passages, each beside the telling or
   the recording it is set against."
2. At each of the two steps that read a draft or an entry against
   `[the voice reference](../site/voice.md)` (the reading of the copied
   draft, and the reading of the entry once more), add that the
   companion's passages are read beside it.

The list of gaps stays as it is: a section fails its reading against the
reference alone, since the companion sets no rule.
Leave the item "The site's English" as it is.

- [ ] **Step 4: The agent guidance and the README**

In `AGENTS.md`, under "Writing here", replace:

```markdown
  site's prose follows
  [the voice reference](site/voice.md), and the further rules of
```

with:

```markdown
  site's prose follows
  [the voice reference](site/voice.md), which
  [its companion](site/voice-passages.md) shows at the length of a
  passage, and the further rules of
```

In `README.md`, in the row for `site/`, after "`site/voice.md` holds the
voice reference, which the site serves as written." add: " 
`site/voice-passages.md` holds its companion of made-up model passages,
served the same way."

- [ ] **Step 5: The record**

In `docs/adr/0015-…md`, change the Status line to "Accepted, amended
2026-12-04 and 2026-12-05." and, after the paragraph that begins "Amended
2026-12-04:", add:

```markdown
Amended 2026-12-05: the operator decided (03:34Z, and in the brainstorm
that followed) that the reference has a companion,
[site/voice-passages.md](../../site/voice-passages.md): made-up model
passages at the length of an entry's section, served beside the reference
at `/voice-passages.md` and listed in `llms.txt`. The reason: the
reference works as a skill for every session that writes for the site,
and examples teach a register better than clauses do. The companion sets
no rule, and names no source of the voice, since the site cites a source
where it supports a claim and names none for its own voice. A model
Reflection or Field note stands beside a made-up recording, because a
recording and a published note do different jobs and the writer's work is
the way from one to the other. `site check` holds the companion's
passages to its four refusals, and the companion grows as the reference
does, by observed failure and with the operator's approval.
[The design](../superpowers/specs/2026-12-05-voice-companion-design.md)
gives the decisions with their times and reasons.
```

- [ ] **Step 6: Check and commit**

```sh
sh tools/build-tool.sh site
target/bin/site check
sh tools/test/test-adr-index.sh
git add site/voice.md docs AGENTS.md README.md
git commit -m "Point writers to the companion and record it in ADR 0015"
```

Expected: `site check` prints no problem; the index test passes, since the
record keeps its title.

---

### Task 5: The readings, the checks, and the evidence

**Files:**
- Create: `docs/evidence/2026-12-voice-companion.md`

- [ ] **Step 1: Read each passage against the reference**

Read `site/voice-passages.md` whole beside `site/voice.md`. For each
passage, go through the general clauses and the clauses of its surface;
for each Reflection and Field note, go through its recording sentence by
sentence and confirm that the passage holds no occasion, condition,
baseline, doubt, or reading that the recording lacks; for each line under
a pair, confirm that the clause it names says what the line says. A
failure is mended in the file and in the spec's copy of the text, and the
operator is told of any change of words.

- [ ] **Step 2: Run the repository's checks**

Run: `bin/check`
Expected: `bin/check: everything passes`. The site's build runs on the
compute host's two slots, so a step that times out at five minutes is
retried, not treated as a fault.

- [ ] **Step 3: Write the evidence**

`docs/evidence/2026-12-voice-companion.md` holds: what the change does;
the commits; the result of Task 1's reading of the source, with the date;
the output of `bin/check`'s last line; the outside review of the spec and
its triage, by reference to the spec; and, added once the patch has been
reviewed, that review and what became of its findings. The merge, the
publication, and the live check come after the file is merged, so they
are recorded on the change's bead and in the hand's closing mail.

- [ ] **Step 4: Commit**

```sh
git add docs/evidence/2026-12-voice-companion.md
git commit -m "Record voice-companion's evidence"
```

- [ ] **Step 5: The patch, its review, the merge, and going live**

By the WeForge pack's skills, `weforge-method.radicle` and
`weforge-method.ship`: open the patch to `main`; have it reviewed by a
model of another family, whose brief includes reading each pair for
anything in a passage that its recording lacks; take the review's
findings; merge. Then, from a clean checkout of the seed's canonical
`main`, `target/bin/site publish`.

- [ ] **Step 6: The live check**

```sh
curl -s https://escapewheel.org/voice-passages.md | cmp - site/voice-passages.md
curl -s https://escapewheel.org/voice.md | cmp - site/voice.md
curl -s https://escapewheel.org/llms.txt | grep -n 'voice'
```

Expected: both `cmp` print nothing, and `llms.txt` shows the reference's
line followed by the companion's. WeForge Pages polls every five minutes.
The result goes on the change's bead and into the closing mail.
