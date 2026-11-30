# glossary-pass: implementation plan

Slug: `glossary-pass`.
Home: escapewheel.org (`rad:z3qzBQqJpzAQnQ1NRfUXxUT7eXNb6`), a Radicle
repository and a rig of the city, default branch `main`. Every part lands
there.

**Spec:** `docs/superpowers/specs/2026-11-30-glossary-pass-design.md`, cited
as "the spec".

> **For agentic workers:** REQUIRED SUB-SKILL: Use
> superpowers:subagent-driven-development (recommended) or
> superpowers:executing-plans to implement this plan task-by-task. Steps use
> checkbox (`- [ ]`) syntax for tracking.
>
> The parts are built in order, and Part 2 starts from the `main` that
> Part 1 merged into. Each part's tasks form one chain, each blocked by the
> one before it alone. escapewheel.org is a rig, so each part's beads are
> made in the rig's scope, labelled `glossary-pass` and
> `member:escapewheel.org`. A task's brief is its section here, with this
> plan's Global Constraints and Decisions.
>
> The code is the authority on what is built. Each task names its intent,
> its files, the code that fixes its interfaces, and its checks; the files
> themselves hold the rest.
>
> Tasks marked **[operator's word]** wait for the operator's ruling,
> brought by the liaison, never asked of the operator directly.

**Goal:** every published entry of escapewheel.org, and every entry to come,
has the terms of art it uses defined in the site's glossary, each definition
saying what a source in the term's own lineage says, read against that
source by a second reader and sealed, so that the render links each term
across every page and back to where it comes from.

**Architecture:** the work lands as two parts in this repository, one patch
each, as the spec's two patches.

1. **The tool and the skill.** `tools/site` reads the glossary's new
   fields as optional and proves them where a term carries any: the closed
   list of lineages, a source's fields, Unicode's NFC, the same sources on
   the page and in the file, and the seal tied to a reading in
   `site/glossary-readings.md`. It gains `site seal`, `site sources`,
   `site render --preview` (no cards) and `site links`, on which
   `tools/glossary-links.sh` lists and compares the rendered site's term
   links. `skills/glossary-pass/` holds the procedure, and `docs/site.md`
   becomes the glossary's reference. Nothing a reader sees changes.
2. **The once-over.** The skill's first use, over every published entry and
   the pages that frame them: every present term in its shape, sourced,
   read and sealed or marked the site's own; every form audited; the
   families' members given their lines; the rule that every term has a
   shape switched on; the routine's step in `docs/new-entry.md` and the
   glossary file's new header; an outside review; one publication.

**Tech Stack:**

- **Rust:** edition 2024, the toolchain `rust-toolchain.toml` pins, in the
  repository's workspace, as ADR 0014 asks.
- **Crates:** the workspace's `serde`, `sha2`, `toml` and `tempfile`, and
  `pulldown-cmark` 0.13.0 as `tools/site` already pins it; new,
  `unicode-normalization` 0.1.24, for the NFC rule.
- **POSIX sh** for `tools/glossary-links.sh` and its test, as the
  repository's other scripts (`tools/take-entry.sh`, `tools/sitting.sh`).
- **Git** for the comparison's other side: `git archive` of a commit, and
  `git fetch rad pages` for the published site.

## Global Constraints

- **Every commit passes `bin/check`.** On Babbie `cargo` builds on the
  compute host; build the tool with `sh tools/build-tool.sh site` and run
  it from `target/bin/site`, as `README.md` says.
- **Part 1 changes nothing a reader sees.** `target/bin/site render --out`
  of `main` before Part 1 and of Part 1's head are the same, byte for byte,
  cards included (Task 1.7 proves it).
- **No entry's prose changes,** in either part (the spec's Non-goals). The
  pass adds terms and forms, and changes no word of an entry.
- **The render's rules of linking do not change,** nor the look of the
  glossary's page. `tools/site/src/markdown.rs`'s matching is left as it
  is.
- **The repository's history is public.** Nothing private goes into a
  commit: no field note beyond the entries, nothing of the operator's own
  record, no key. Research notes that name a private source stay out.
- **The site's English** is American, erudite, in the scholarly
  transliteration with its marks, written precomposed (the operator,
  2026-11-27).
- **A rule's error never prints the seal that would pass** (the spec's "The
  seal's limit").
- **Public text names the change by its slug,** never by a store ID.

## Decisions this plan makes

1. **Two parts, one patch each.** The spec's one part landing as two
   patches is written here as two parts in escapewheel.org, because each
   patch is built by a different path (Decision 2) and each must be judged
   done on its own. CONTRIBUTING lets a change land in a repository by
   more than one patch; the Mayor makes a part's beads by its number.
2. **Part 1 is built by the dispatched path; Part 2 by a hand.**
   - Part 1 is code and its documentation: every requirement is proven by
     a test or by `bin/check`, it needs no ruling from anyone, and it can
     be reviewed as code. That is the dispatched path's work, run
     autonomously from the derived build inputs.
   - Part 2 is research and judgment across many sessions: one researcher
     per lineage, a fresh second reader for every definition, a short list
     that waits on the operator's ruling through the liaison, an outside
     review whose route the Mayor confirms, and a publication at the merge.
     A dispatched worker cannot wait on a ruling or publish; a hand can,
     and it keeps its notes on the part's beads across the sessions the
     research takes.
3. **No city change.** The spec decides that the skill is not imported as
   a pack of the city's (its "Answered from silence", last item): a pinned
   copy could lag the checkout's own, and the skill must change in one
   patch with the check it relies on. A session reaches the skill by
   `docs/new-entry.md`, which names it at its step, and by `site check`,
   whose refusal of a changed definition names it. So no part changes
   `city.toml`.
4. **The spec's two sections are named as derive reads them.** `gc
   weforge-method derive` reads a spec's `## Intent` and `## Non-goals`.
   The spec's "What this is" and "Out of scope" are renamed so, in the
   commit that adds this plan, and no word of them changes.
5. **The glossary's rules live in a module of their own,**
   `tools/site/src/glossary.rs`: the lineages, the seal, a term's rules,
   and the sources' listing. `tools/site/src/check.rs` calls it, and holds
   the one condition that Part 2 removes: until the once-over, a term that
   carries no shape is not held to the shape's rules. So the switch is a
   change to `check.rs` and its test, both on `main` today.
6. **`own` is `true` or absent.** `own = false` says nothing a missing
   field does not, and is refused, so that a term reads one way.
7. **`rung` is read as an integer,** so that a `rung = 3` reaches the rule
   that names it rather than a parse error.
8. **The readings' file.** `site/glossary-readings.md` opens with one
   level-1 heading and holds one level-2 heading per sealed term, written
   `## <name> (<seal>)`, as `## Tonos (92e4626f94fa)`. The check refuses a
   sealed term with no such heading, and a level-2 heading that names no
   sealed term at its present seal, so that the file holds exactly the
   readings under which the present seals were written. The body under a
   heading is the skill's form (Task 1.6) and the check reads none of it.
   A missing file is read as empty.
9. **The rendered site's term links are read by the tool,** as `site links
   <rendering> [<page>]`, in Rust, and the helper is a script that makes
   the renderings and compares the lists. Reading HTML in sh would be
   fragile; the tool reads only the rendered files, as the helper's
   contract asks, and nothing of the render's inside.
10. **The renderings without cards** come from `site render --preview --out
    <dir>`, which renders as the preview does: the specimen included, no
    cards drawn. `NoCards` moves from `preview.rs` to `render.rs`, public,
    so that both use it.
11. **A commit is rendered by the working tree's tool.** The helper
    extracts the commit with `git archive` into `target/glossary-links/`
    and renders it with `target/bin/site`. A commit whose sources the
    present check refuses (after Part 2's switch, any commit from before
    it) cannot be rendered so; the helper exits 2 and says to compare with
    `--published` or a `--rendering` instead. It never compares with
    something other than what was asked.
12. **The fonts' letters are not checked.** The spec asks for it where it
    is cheap. It is not: the fonts are WOFF2 subsets, which the tool would
    have to decompress to read their tables, and the stylesheet's
    `unicode-range` routes letters and does not say which a font sets. A
    mark the fonts cannot set stays one of the report's gaps, found by the
    one look at the result (Task 2.8).
13. **The once-over's working records** go in
    `docs/superpowers/builds/glossary-pass/`: `candidates.md`, the one
    table of every page's candidates and what became of each, and
    `report.md`, the list the operator receives. They are the build's
    evidence, which the epic's close reads.
14. **The outside review's route,** settled with the Mayor on 2026-11-30:
    `codex exec` from Part 2's hand, once Codex is free (after
    Thursday 2026-12-03 00:00Z's reset), given the list as a file in the
    worktree and run with its standard input from `/dev/null`, since
    `codex exec` in a background shell otherwise hangs reading it; Gemini
    through the operator only where Codex cannot be had then. The city
    reaches the first itself, which the spec prefers. The Mayor confirms
    the route when the list is ready, since by then Gemini may be the
    city's own route.

## File structure

```text
tools/site/Cargo.toml                 + unicode-normalization (Part 1)
Cargo.lock                            + unicode-normalization and its
                                      dependency, pinned (Part 1)
tools/site/src/lib.rs                 + pub mod glossary; pub mod links;
tools/site/src/source.rs              Term's new fields, Source, readings()
tools/site/src/glossary.rs            new: LINEAGES, shaped, seal, rules,
                                      sources listing
tools/site/src/check.rs               glossary() calls glossary::rules;
                                      the condition Part 2 removes
tools/site/src/markdown.rs            + destinations(): a text's links
tools/site/src/links.rs               new: a rendering's term links
tools/site/src/render.rs              + pub NoCards (moved from preview.rs)
tools/site/src/preview.rs             uses render::NoCards
tools/site/src/main.rs                + seal, sources, render --preview,
                                      links
tools/site/tests/check.rs             the glossary's rules, each broken
tools/site/tests/common/mod.rs        + TONOS, the seal's vector term
tools/site/tests/links.rs             new: site links on made-up pages
tools/glossary-links.sh               new: list and diff
tools/test/test-glossary-links.sh     new: the helper's modes and exits
bin/check                             + the helper's test
skills/glossary-pass/SKILL.md         new: the procedure
skills/glossary-pass/references/sources.md
                                      new: what is no rung, and the leads
docs/site.md                          + "The glossary" section
docs/superpowers/specs/2026-11-25-sigil-library-design.md
                                      one line at its glossary passage
README.md                             the layout's `skills/` row, the
                                      commands
site/glossary.toml                    Part 2: every term in its shape,
                                      the header
site/glossary-readings.md             Part 2: new, every sealed term's
                                      reading
docs/new-entry.md                     Part 2: the routine's step
docs/superpowers/builds/glossary-pass/candidates.md, report.md
                                      Part 2: the once-over's records
```

## Parts, in order

### Part 1: escapewheel.org, the tool and the skill

The first patch of glossary-pass. `tools/site` reads the glossary's new
fields (`own`, `lineage`, `sealed` and `[[term.source]]`) as optional and
holds a term that carries any of them to every rule of the spec's "What
`site check` proves"; a term that carries none passes as it does today. It
gains the seal and its fixed vector, the tie from a seal to a reading in
`site/glossary-readings.md`, `site seal`, `site sources`, a render with no
cards, and `site links`. `tools/glossary-links.sh` lists the rendered
site's term links and those a change makes or unmakes. The skill
`skills/glossary-pass/` holds the procedure, with
`references/sources.md` seeded from the outside review's leads.
`docs/site.md` gains the glossary's section, and the 2026-11-25 design one
line. It publishes nothing a reader sees. The part is complete when its
patch is merged into `main` with `bin/check` passing, and a render of
`main` before and after it is the same, byte for byte. It is built by the
dispatched path: it is code and its documentation, every requirement is
proven by a test or by `bin/check`, and it waits on no one's ruling.

**Requirements**

1. A term may carry `own`, `lineage`, `sealed` and any number of
   `[[term.source]]` tables, each source with `cite`, `url`, `at` and
   `rung`; a term that carries none of them passes `site check` as it does
   today, and one that carries any is held to every rule below.
2. `lineage` is one of the spec's closed list of eighteen: `alchemy`,
   `buddhism`, `chaos-magic`, `daoism`, `hermeticism`, `kabbalah`,
   `kashmir-shaivism`, `spare`, `stoicism`, `sufism`, `tantra`, `yoga`,
   `computing`, `grammar`, `horology`, `philosophy`, `physics`,
   `physiology`.
3. A term has `own = true`, or a `lineage` and at least one source, and
   never both; `own` is `true` or absent.
4. A source is whole: a plain `cite`, an `https` `url`, a plain `at`, and a
   `rung` of 1 or 2.
5. Every term's name, forms and definition are in Unicode's NFC.
6. The https links of a definition, read by the site's own Markdown
   parser, are the sources' addresses, each compared with its scheme and
   host in lowercase; a root-relative link is free, and any other link is
   refused.
7. The seal is computed as the spec's "The seal" sets out, and the term
   Tonos seals as `92e4626f94fa`.
8. A sourced term's `sealed` is its seal, and `site/glossary-readings.md`
   holds a reading under `## <name> (<seal>)`; a changed term is refused
   with its name, the words "changed after its reading" and the skill's
   path, and never the seal that would pass; a reading that answers no
   sealed term at its present seal is refused.
9. `site seal <name>` prints the named term's seal, and fails for a name
   the glossary lacks, a term of the site's own, and a term with no
   lineage.
10. `site sources [<lineage>]` lists every source by lineage, with its rung
    and the terms that rest on it.
11. `site render --preview --out <dir>` renders as the preview does, with
    no cards.
12. `site links <rendering> [<page>]` and `tools/glossary-links.sh` keep
    the spec's helper contract in both modes and at each exit, tested on
    small renderings, the test run by `bin/check`.
13. `skills/glossary-pass/SKILL.md` holds the spec's procedure, and
    `references/sources.md` holds what is no rung and the outside review's
    leads, by lineage, as leads.
14. `docs/site.md` has a section on the glossary that governs it, the
    2026-11-25 design one line pointing there, and `README.md` names the
    skill's folder and the new commands.
15. Each new rule has a made-up glossary that breaks it; `bin/check`
    passes; a render of `main` before and after the part is the same.

#### Task 1.1: the glossary's new fields, the lineages, and the shape

**Covers:** 1, 2, 3, 4, 5, 6, 15

**Files:**
- Modify: `tools/site/Cargo.toml`, `Cargo.lock`
- Modify: `tools/site/src/lib.rs`
- Modify: `tools/site/src/source.rs:803-829` (`GlossaryFile`, `Term`)
- Create: `tools/site/src/glossary.rs`
- Modify: `tools/site/src/check.rs:200-216` (`https`, made `pub(crate)`)
- Modify: `tools/site/src/check.rs:700-736` (`glossary`)
- Test: `tools/site/tests/check.rs`, `tools/site/tests/common/mod.rs`

- [ ] **Step 1: Add the crate.**
  Run `cargo add -p site unicode-normalization@0.1.24`,
  so that `Cargo.lock` pins it. On Babbie `cargo` is the compute host's
  client, which works in a mirror of the tree: confirm with `git diff
  Cargo.lock` that the local lock gained `unicode-normalization` and its
  dependency `tinyvec`; where it did not, bring the mirror's lock back as
  `tools/build-tool.sh` brings back a binary (`"$(readlink -f "$(command
  -v cargo)")" fetch Cargo.lock Cargo.lock`), and if the client cannot,
  stop and note it on the task's bead. The proof is that `sh
  tools/build-tool.sh site`, which builds `--locked`, passes from a clean
  checkout of the commit.

- [ ] **Step 2: Write the failing tests.**
  Write them in `tools/site/tests/check.rs`,
  one test per rule, each writing a made-up glossary with
  `common::glossary` and asserting the problem with `has`, as
  `the_glossarys_terms_are_unique_and_text` does. Add to
  `tools/site/tests/common/mod.rs` the spec's example term, which later
  tasks reuse:

  ```rust
  /// The spec's example term, the seal's fixed vector: it seals as
  /// `92e4626f94fa`.
  pub const TONOS: &str = "[[term]]\nname = \"Tonos\"\nforms = [\"tonos\"]\ndefinition = \"Greek, 'tension': in Stoic physics, the tensile movement of *pneuma* ([Internet Encyclopedia of Philosophy, \\\"Stoic Philosophy of Mind\\\"](https://iep.utm.edu/stoicmind/)).\"\nlineage = \"stoicism\"\nsealed = \"92e4626f94fa\"\n\n[[term.source]]\ncite = \"Internet Encyclopedia of Philosophy, \\\"Stoic Philosophy of Mind\\\"\"\nurl = \"https://iep.utm.edu/stoicmind/\"\nat = \"2. The Stoic Theory of the Soul\"\nrung = 2\n";

  /// A term of the site's own.
  pub const CARRIER_SEAL: &str = "[[term]]\nname = \"Carrier seal\"\nforms = [\"carrier seal\", \"Carrier Seal\"]\ndefinition = \"The seal at the center of a dial that carries the working's compressed statement.\"\nown = true\n";
  ```

  The tests, by name and what each asserts (every message begins
  `site/glossary.toml: `):

  - `a_term_with_no_shape_passes_until_the_once_over`: `TWO_TERMS` alone
    passes; with `CARRIER_SEAL` added it still passes.
  - `a_term_is_its_own_or_of_a_lineage_and_never_both`: `own = true` with a
    `lineage` gives `Carrier seal is the site's own and also carries a
    lineage, a source or a seal`; `own = false` gives `Carrier seal: own
    is true or absent`; a term with `sealed` alone gives `X has no
    lineage` and `X has no source`.
  - `a_lineage_is_one_of_the_list`: `lineage = "stoic"` gives `Tonos's
    lineage stoic is not among the lineages`.
  - `a_source_is_whole`: an empty `cite`, a `url` of `http://…`, an empty
    `at`, and `rung = 3` give, in turn, `Tonos's source 1 has no cite`,
    `Tonos's source 1's url is not https`, `Tonos's source 1 has no
    place`, `Tonos's source 1's rung is 3, not 1 or 2`; a source with an
    unknown field is refused by the parser.
  - `names_forms_and_definitions_are_in_nfc`: a form written `"va\u{304}yu"`
    (a decomposed macron) gives `X's form "va\u{304}yu" is not in Unicode's
    NFC`, the form printed with `{:?}` as the check's other messages print
    it; likewise a name and a definition. This rule holds for every term,
    shaped or not.
  - `the_page_and_the_file_show_the_same_sources`: Tonos with its link
    removed from the definition gives `Tonos's source
    https://iep.utm.edu/stoicmind/ is not linked in its definition`; with
    a second https link added to the definition, `Tonos's definition links
    https://example.org/, which no source records`; a link written
    `https://IEP.utm.edu/stoicmind/` in the definition matches the source;
    `/method/` in a definition is free; a `mailto:` link gives `Tonos's
    definition links mailto:…, which is not https or within the site`;
    `CARRIER_SEAL` with an https link gives the "no source records"
    problem.

- [ ] **Step 3: Run them and watch them fail.**
  Run `cargo test -p site --test check glossary` (and the names above). They
  fail: the fields are unknown to the parser.

- [ ] **Step 4: Read the fields.**
  In `tools/site/src/source.rs`:

  ```rust
  /// One term of the technical glossary.
  #[derive(Debug, Clone, Deserialize)]
  #[serde(deny_unknown_fields)]
  pub struct Term {
      pub name: String,
      /// The exact forms of the term that link to it.
      pub forms: Vec<String>,
      /// Its definition, in Markdown.
      pub definition: String,
      /// `true` for a term of the site's own; absent otherwise.
      #[serde(default)]
      pub own: Option<bool>,
      /// The tradition or discipline, one of `glossary::LINEAGES`.
      #[serde(default)]
      pub lineage: Option<String>,
      /// The seal under which its reading was written.
      #[serde(default)]
      pub sealed: Option<String>,
      /// The sources its definition rests on, in the file's order.
      #[serde(default, rename = "source")]
      pub sources: Vec<Source>,
  }

  /// A source a definition rests on.
  #[derive(Debug, Clone, Deserialize)]
  #[serde(deny_unknown_fields)]
  pub struct Source {
      /// What is cited, as a reader would cite it.
      pub cite: String,
      /// Where it can be opened at the passage.
      pub url: String,
      /// The place in it that the definition rests on.
      pub at: String,
      /// Its rung on the ladder: 1 or 2. An integer, so that a wrong rung
      /// reaches the rule that names it.
      pub rung: i64,
  }
  ```

- [ ] **Step 5: Write `tools/site/src/glossary.rs`.**
  Write it with the list and the
  rules, and declare `pub mod glossary;` in `lib.rs`:

  ```rust
  //! The glossary's rules beyond its names and forms: a term's shape, its
  //! sources, its seal and its reading, and the listing of its sources.

  /// The lineages a term may name: the traditions, as the entries' tags
  /// name them at the tradition's level, then the disciplines. A patch
  /// whose term needs another adds it here.
  pub const LINEAGES: &[&str] = &[
      "alchemy", "buddhism", "chaos-magic", "daoism", "hermeticism",
      "kabbalah", "kashmir-shaivism", "spare", "stoicism", "sufism",
      "tantra", "yoga",
      "computing", "grammar", "horology", "philosophy", "physics",
      "physiology",
  ];

  /// Whether a term carries any of the shape's fields.
  #[must_use]
  pub fn shaped(term: &Term) -> bool {
      term.own.is_some() || term.lineage.is_some() || term.sealed.is_some()
          || !term.sources.is_empty()
  }

  /// The problems with a term's shape, its sources and its links.
  /// `readings` is the level-2 headings of the readings' file.
  #[must_use]
  pub fn rules(term: &Term, readings: &[String]) -> Vec<String> { … }

  /// The problems with a term's NFC; held for every term.
  #[must_use]
  pub fn normal(term: &Term) -> Vec<String> { … }
  ```

  `rules` returns, without the file's prefix, each problem the tests name.
  A term with neither `own = true` nor a lineage gives `X has neither own
  = true nor a lineage` (unreached until Part 2's switch, and tested
  there). The url rule uses `check::https`, made `pub(crate)`. The links
  rule reads the definition with `markdown::destinations` (Step 6) and
  compares sets of addresses normalised by `lower_host`: the scheme and
  the host in lowercase, the rest as written.

- [ ] **Step 6: Read a definition's links as the render does.**
  In
  `tools/site/src/markdown.rs`:

  ```rust
  /// The destinations of `text`'s links, in order, read by the parser and
  /// options that render it.
  #[must_use]
  pub fn destinations(text: &str) -> Vec<String> {
      Parser::new_ext(text, Options::empty())
          .filter_map(|event| match event {
              Event::Start(Tag::Link { dest_url, .. }) => Some(dest_url.into_string()),
              _ => None,
          })
          .collect()
  }
  ```

  A root-relative link is one that starts with `/` and not `//`.

- [ ] **Step 7: Call the rules from the check.**
  In
  `tools/site/src/check.rs`'s `glossary`, after the present rules, for
  each term:

  ```rust
  problems.extend(glossary::normal(term).into_iter().map(|p| format!("{at}: {p}")));
  // Until the once-over, a term that carries no shape passes as it did.
  if glossary::shaped(term) {
      problems.extend(glossary::rules(term, readings).into_iter().map(|p| format!("{at}: {p}")));
  }
  ```

  `readings` is `&[]` in this task, and `rules` checks no seal yet: Task
  1.2 reads the file and adds the seal's rules, and moves this task's
  tests with it (Task 1.2, Step 1).

- [ ] **Step 8: Run the tests and watch them pass.**
  Then
  `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check`.

- [ ] **Step 9: Commit.**
  "Read the glossary's lineage, sources and own
  mark, and hold a term that carries them to their rules".

Verify: `cargo test -p site --test check` passes, each new test failing
before Step 4 and passing after; `sh tools/build-tool.sh site &&
target/bin/site check` passes on the repository's own glossary, unchanged.

#### Task 1.2: the seal, the readings, and `site seal`

**Covers:** 7, 8, 9, 15

**Files:**
- Modify: `tools/site/src/glossary.rs`
- Modify: `tools/site/src/source.rs` (add `readings`)
- Modify: `tools/site/src/check.rs:157-166` (read the readings' file)
- Modify: `tools/site/src/main.rs`
- Test: `tools/site/tests/check.rs`, and a unit test in `glossary.rs`

- [ ] **Step 1: Write the failing tests.**
  First, keep the made-up sites apart from the repository's readings:
  `tests/common/mod.rs`'s `site_in` copies the whole of `site/`, so
  `common::glossary` now also removes `site/glossary-readings.md`, and a
  test that wants a readings' file writes one after it. Then move Task
  1.1's tests onto the seal: each test there that asserts a term with a
  lineage passes, or that a changed `TONOS` gives only the problem it
  names (the host in capitals, `/method/` free), either writes a
  readings' file holding `## Tonos (92e4626f94fa)` and keeps `TONOS`'s
  text whole, or asserts with `has` the one problem it is about and that
  no other problem names that rule.
  - In `glossary.rs`, `#[cfg(test)] mod tests`: `tonos_seals_as_its_vector`
    parses `TONOS`'s text (copied into the test) and asserts
    `seal(&term) == Some("92e4626f94fa".to_owned())`; a copy whose
    definition has `\r\n` in place of `\n` seals the same as one with
    `\n`; a term with no lineage seals as `None`.
  - In `tests/check.rs`:
    - `a_sealed_term_has_its_reading`: `TONOS` with no readings' file
      gives `site/glossary.toml: Tonos has no reading under its seal in
      site/glossary-readings.md`; with `site/glossary-readings.md` holding
      `# Readings\n\n## Tonos (92e4626f94fa)\n\nRead.\n` it passes.
    - `a_term_changed_after_its_reading_is_refused`: `TONOS` with one word
      of its definition changed, and the reading above, gives `Tonos was
      changed after its reading: read it again, as
      skills/glossary-pass/SKILL.md says`, exactly, and the problems
      name no seal: the term's new seal appears in none of them.
    - `a_reading_answers_a_sealed_term_as_it_stands`: a reading headed
      `## Tonos (000000000000)` beside the right one gives
      `site/glossary-readings.md: the reading Tonos (000000000000) answers
      no sealed term as it stands`; so does `## Hub (92e4626f94fa)`.
    - `a_lineage_term_is_sealed`: `TONOS` without its `sealed` line gives
      `Tonos is not sealed`.
    - `a_term_of_the_sites_own_takes_no_seal`: `CARRIER_SEAL` with a
      `sealed` gives the "also carries" problem of Task 1.1.

- [ ] **Step 2: Run them and watch them fail.**

- [ ] **Step 3: The seal.**
  Write it in `glossary.rs`, as the spec's four steps:

  ```rust
  /// The seal of a term's text: its name, definition and lineage, then
  /// each source's cite, url, place and rung, each with its line endings
  /// made line feeds and ended by U+001F; the first twelve hex digits of
  /// the SHA-256 of that text. `None` for a term with no lineage.
  #[must_use]
  pub fn seal(term: &Term) -> Option<String> {
      let lineage = term.lineage.as_deref()?;
      let mut text = String::new();
      let mut field = |value: &str| {
          text.push_str(&value.replace("\r\n", "\n"));
          text.push('\u{1f}');
      };
      field(&term.name);
      field(&term.definition);
      field(lineage);
      for source in &term.sources {
          field(&source.cite);
          field(&source.url);
          field(&source.at);
          field(&source.rung.to_string());
      }
      Some(source::sha256(text.as_bytes())[..12].to_owned())
  }
  ```

- [ ] **Step 4: The readings.**
  Write `source::readings(root) -> Result<Vec<String>,
  String>` returns the text of each level-2 heading of
  `site/glossary-readings.md`, by `markdown::headings`, or an empty list
  when the file is absent. `check::check` reads it beside the glossary
  and passes it to `glossary::rules`, which checks `sealed` against
  `seal` and looks for `format!("{} ({})", term.name, sealed)` among the
  headings, `sealed` being the field as written. A new
  `glossary::readings_answered(terms, readings)` returns the problem for
  each heading that is not some sealed term's name and its `sealed` field
  as written, prefixed `site/glossary-readings.md: `; it compares with the
  field and never with the computed seal, so that a changed term gives
  the one problem "changed after its reading" and not a second.

- [ ] **Step 5: `site seal <name>`.**
  In `main.rs`, the arm `["seal", name]`
  reads `source::glossary(root)` alone (not the whole check, which
  refuses the term until its seal is written) and prints the seal. It
  exits 1 with `site seal: no term is named <name>`, `site seal: <name> is
  the site's own and takes no seal`, or `site seal: <name> has no
  lineage`. Add the line to the module's usage comment and `USAGE`.

- [ ] **Step 6: Run the tests and watch them pass.**
  Then clippy and fmt.

- [ ] **Step 7: Commit.**
  "Seal a sourced term's definition and tie the
  seal to its reading".

Verify: `cargo test -p site` passes; with the repository's glossary
copied to a scratch directory and `TONOS` appended, `target/bin/site seal
Tonos` prints `92e4626f94fa`, `target/bin/site seal Bala` exits 1 with
`has no lineage`, and `target/bin/site seal Nothing` exits 1 with `no
term is named Nothing`.

#### Task 1.3: `site sources`

**Covers:** 10, 15

**Files:**
- Modify: `tools/site/src/glossary.rs`
- Modify: `tools/site/src/main.rs`
- Test: `tools/site/tests/check.rs` (or a unit test in `glossary.rs`)

- [ ] **Step 1: Write the failing test.**
  Write `sources_are_listed_by_lineage`: a
  glossary of `TONOS`, a second stoicism term resting on the same source
  at another place, and a buddhism term, gives:

  ```text
  buddhism
    rung 2  Nyanatiloka, Buddhist Dictionary, s.v. bala  https://www.palikanon.com/english/wtb/b_f/bala.htm
      Bala (s.v. bala)
  stoicism
    rung 2  Internet Encyclopedia of Philosophy, "Stoic Philosophy of Mind"  https://iep.utm.edu/stoicmind/
      Pneuma (1. Pneuma)
      Tonos (2. The Stoic Theory of the Soul)
  ```

  Lineages in the list's order, those with no source left out; within a
  lineage, sources by `cite` then `url`; terms by name, each with its
  place. With `stoicism` named, only its block; with `stoic` named, exit 1
  and `site sources: stoic is not a lineage; the lineages are …`, listing
  `LINEAGES`; with a lineage that has no source, the one line `no term of
  <lineage> rests on a source`, and exit 0.

- [ ] **Step 2: Run it and watch it fail.**

- [ ] **Step 3: Implement.**
  Write `pub fn sources(terms: &[Term], lineage:
  Option<&str>) -> Result<Vec<String>, String>`, and the arms `["sources"]`
  and `["sources", lineage]` in `main.rs`, which read the glossary alone.
  Two sources are one when their `cite`, `url` and `rung` agree.

- [ ] **Step 4: Run it and watch it pass.**
  Then clippy and fmt.

- [ ] **Step 5: Commit.**
  "List the glossary's sources by lineage".

Verify: `cargo test -p site` passes; `target/bin/site sources` on the
repository's glossary prints nothing and exits 0, since no term there
carries a source yet.

#### Task 1.4: the renderings without cards, and `site links`

**Covers:** 11, 12, 15

**Files:**
- Modify: `tools/site/src/render.rs` (add `pub struct NoCards`)
- Modify: `tools/site/src/preview.rs:127-133` (use `render::NoCards`)
- Create: `tools/site/src/links.rs`
- Modify: `tools/site/src/lib.rs`, `tools/site/src/main.rs`
- Test: `tools/site/tests/links.rs`

- [ ] **Step 1: Write the failing tests.**
  Write them in `tools/site/tests/links.rs`, on
  made-up renderings written into a temporary directory:
  - `a_term_link_is_listed_with_its_page_and_section`:
    `entries/9-unison/index.html` holding
    `<h2 class="label" id="formulation">Formulation</h2><p>Unison is <a class="term" href="/glossary/#vayus">Vyāna Vāyu</a> &amp; more.</p>`
    gives the one line
    `/entries/9-unison/\tformulation\tVyāna Vāyu\t/glossary/#vayus`.
  - `only_links_of_class_term_are_listed`: `<a href="/x/">x</a>` and
    `<a class="anchor" href="#y">#</a>` give nothing; `<a class="term
    entry" href="/x/">x</a>` is listed.
  - `the_section_is_the_last_id_before_the_link`: two sections, a link in
    each, each under its own id; a link before any id has an empty
    section.
  - `the_words_lose_their_markup_and_entities`: `<a class="term"
    href="/g/#a"><em>a</em> &amp; b</a>` gives the words `a & b`.
  - `pages_are_their_addresses_in_order`: `index.html` is `/`,
    `glossary/index.html` is `/glossary/`, `404.html` is `/404.html`; the
    lines come by page, then in the page's order.
  - `one_page_may_be_asked`: with `/glossary/` named, only its lines; a
    page not in the rendering gives an error naming it.

- [ ] **Step 2: Run them and watch them fail.**

- [ ] **Step 3: Implement.**
  Write `links::list(rendering: &Path, page:
  Option<&str>) -> Result<Vec<String>, String>`: walk the rendering for
  `.html` files in path order; for each, scan its text in order, keeping
  the last `id` attribute seen on any element (an attribute named
  exactly `id`, preceded by white space within a tag, so that
  `data-id` or `valid` are not read as one); for each `<a` start
  tag whose `class` attribute's words include `term`, read its `href`
  and its content up to `</a>`, drop any tags inside, decode `&amp;`,
  `&lt;`, `&gt;`, `&quot;` and `&#39;`, and print the four fields
  joined by tabs. Move `NoCards` to `render.rs` as `pub struct NoCards;`
  with its `impl Cards`, and use it from `preview.rs`.

- [ ] **Step 4: The commands.**
  In `main.rs`, `["render", "--preview",
  "--out", out]` renders with `Mode { preview: true, cards: &NoCards }`;
  `["links", rendering]` and `["links", rendering, page]` print
  `links::list`'s lines, exit 1 with its error. Add both to the usage
  comment and `USAGE`.

- [ ] **Step 5: Run the tests and watch them pass.**
  Then clippy and fmt.

- [ ] **Step 6: Commit.**
  "Render without cards on demand, and list a
  rendering's term links".

Verify: `cargo test -p site` passes; `target/bin/site render --preview
--out target/x && target/bin/site links target/x /entries/9-unison/`
prints Unison's term links, each with four tab-separated fields.

#### Task 1.5: the link helper and its test

**Covers:** 12, 15

**Files:**
- Create: `tools/glossary-links.sh`
- Create: `tools/test/test-glossary-links.sh`
- Modify: `bin/check` (run the test after `sh tools/build-tool.sh site`,
  which it needs)

- [ ] **Step 1: Write the failing test.**
  Write `tools/test/test-glossary-links.sh`,
  in the manner of `test-take-entry.sh`: it makes a temporary git
  repository with `tools/glossary-links.sh` copied in and a committed
  `page.html`, and a stand-in tool named by `GLOSSARY_LINKS_SITE`:

  ```sh
  #!/bin/sh
  # A stand-in for target/bin/site: its render copies the tree's page.html
  # to <out>/x/index.html, refusing where the tree holds a file named
  # refuse; its links are the real tool's.
  case "$1" in
  render) [ ! -e refuse ] || exit 1; mkdir -p "$4/x"; cp page.html "$4/x/index.html" ;;
  links) shift; exec "$REAL_SITE" links "$@" ;;
  *) exit 2 ;;
  esac
  ```

  with `REAL_SITE` the repository's `target/bin/site`. It asserts:
  - `list` prints the page's one term link and exits 0; `list /x/` the
    same; `list /nowhere/` exits 2.
  - `diff` with the working tree as committed prints nothing and exits 0.
  - With `page.html` changed in the working tree to link other words,
    `diff` prints one line opening `+` and one opening `-`, and exits 1.
  - `diff --against HEAD~0` agrees with `diff`; `diff --against nosuch`
    exits 2.
  - `diff --rendering <dir>` with a made rendering compares with it.
  - With a file `refuse` in the working tree, `list` and `diff` exit 2.
  - `diff --published` in a repository with no `rad` remote exits 2.
  - With `GLOSSARY_LINKS_SITE` naming no file, it exits 2.

- [ ] **Step 2: Run it and watch it fail.**
  The script does not exist yet.

- [ ] **Step 3: Write `tools/glossary-links.sh`.**

  ```sh
  #!/bin/sh
  # Lists the term links on the rendered site (every <a> of class term:
  # a glossary term's, a working's and an entry's), and those a change
  # makes or unmakes. A line is the page, the section (the last id before
  # the link), the words linked and the address, separated by tabs; in a
  # diff it opens with + for a link made and - for one unmade.
  #
  # Usage, from anywhere in the repository:
  #   sh tools/glossary-links.sh list [<page>]
  #   sh tools/glossary-links.sh diff [--against <commit> | --published | --rendering <dir>]
  #
  # diff compares the working tree with HEAD unless told otherwise; a
  # commit is rendered by the working tree's tool, from git archive.
  # Exit 0 when listed, or compared and no link changed; 1 when links
  # differ; 2 when it cannot run.
  set -eu
  start=$(pwd)
  cd "$(dirname "$0")/.."
  root=$(pwd)
  site=${GLOSSARY_LINKS_SITE:-$root/target/bin/site}
  work=$root/target/glossary-links
  usage="usage: sh tools/glossary-links.sh list [<page>] | diff [--against <commit> | --published | --rendering <dir>]"
  fail() { echo "glossary-links: $*" >&2; exit 2; }
  [ -x "$site" ] || fail "no tool at $site; build it with sh tools/build-tool.sh site"
  mkdir -p "$work"
  # render <tree> <out>: the tree as the preview renders it, with no cards.
  render() {
  	rm -rf "$2"
  	(cd "$1" && "$site" render --preview --out "$2") > /dev/null 2> "$work/render.err" || {
  		cat "$work/render.err" >&2
  		fail "the render of $1 was refused; a commit the present check refuses can be compared by --published or --rendering instead"
  	}
  }
  # links <rendering> [<page>]: its term links, sorted.
  links() {
  	"$site" links "$@" > "$work/links.out" 2> "$work/links.err" ||
  		{ cat "$work/links.err" >&2; fail "the links of $1 cannot be read"; }
  	LC_ALL=C sort "$work/links.out"
  }
  [ $# -ge 1 ] || fail "$usage"
  mode=$1; shift
  case $mode in
  list)
  	[ $# -le 1 ] || fail "$usage"
  	render "$root" "$work/now"
  	"$site" links "$work/now" "$@" || exit 2
  	;;
  diff)
  	[ $# -ge 1 ] || set -- --against HEAD
  	case $1 in
  	--against)
  		[ $# -eq 2 ] || fail "$usage"
  		git rev-parse --verify --quiet "$2^{commit}" > /dev/null || fail "no commit $2"
  		rm -rf "$work/tree"; mkdir -p "$work/tree"
  		git archive "$2" | tar -x -C "$work/tree"
  		render "$work/tree" "$work/base"
  		base=$work/base ;;
  	--published)
  		[ $# -eq 1 ] || fail "$usage"
  		git fetch --quiet rad pages 2> /dev/null || fail "the pages branch cannot be had from the seed"
  		rm -rf "$work/base"; mkdir -p "$work/base"
  		git archive FETCH_HEAD | tar -x -C "$work/base"
  		base=$work/base ;;
  	--rendering)
  		[ $# -eq 2 ] || fail "$usage"
  		case $2 in /*) base=$2 ;; *) base=$start/$2 ;; esac
  		[ -d "$base" ] || fail "no rendering at $2" ;;
  	*) fail "$usage" ;;
  	esac
  	render "$root" "$work/now"
  	links "$base" > "$work/base.txt"
  	links "$work/now" > "$work/now.txt"
  	LC_ALL=C comm -13 "$work/base.txt" "$work/now.txt" | sed 's/^/+/' > "$work/diff.txt"
  	LC_ALL=C comm -23 "$work/base.txt" "$work/now.txt" | sed 's/^/-/' >> "$work/diff.txt"
  	LC_ALL=C sort -s -k1.2 "$work/diff.txt"
  	[ ! -s "$work/diff.txt" ] || exit 1
  	;;
  *) fail "$usage" ;;
  esac
  ```

  A relative `--rendering` is read from where the script was run; every
  other path is the repository's.

- [ ] **Step 4: Run the test and watch it pass.**
  Then add `sh tools/test/test-glossary-links.sh` to `bin/check` on the
  line after `sh tools/build-tool.sh site > /dev/null`, since the test
  runs the built `target/bin/site links`, and run `bin/check`.

- [ ] **Step 5: Commit.**
  "List the rendered site's term links, and those a
  change makes or unmakes".

Verify: `sh tools/test/test-glossary-links.sh` passes; on the repository,
`sh tools/glossary-links.sh diff` prints nothing and exits 0, and `sh
tools/glossary-links.sh diff --published` exits 0 or 1 and prints only
lines that open with `+` or `-`.

#### Task 1.6: the skill

**Covers:** 13

**Files:**
- Create: `skills/glossary-pass/SKILL.md`
- Create: `skills/glossary-pass/references/sources.md`

- [ ] **Step 1: Write `SKILL.md`.**
  Front matter:

  ```yaml
  ---
  name: glossary-pass
  description: Use when an entry of escapewheel.org has been written and its facts of form checked, when the once-over runs over what is published, or when site check refuses a glossary term changed after its reading, to find the entry's terms of art, source each in its own lineage, have it read, seal it, and confirm what now links.
  ---
  ```

  The body carries the spec's procedure as instructions, in the site's
  register, each section from the spec's section of that name and
  nothing the spec does not say:
  - **What a candidate is,** the four kinds and what is not a candidate
    (the spec's "The skill's steps", step 1).
  - **The two shapes of a term,** with the Carrier seal and Tonos
    examples, the fields, and the lineages (the spec's "A term in the
    glossary's file", with `site sources` and `docs/site.md` named as
    where the lineages stand).
  - **The steps,** one to nine, as the spec's "The skill's steps", each
    naming its command: `sh tools/glossary-links.sh list <page>` at
    Gather, a search of `entries/`, `site/copy/` and `site/wheel/` for
    the bare word at Choose the forms, `target/bin/site sources
    <lineage>` and `references/sources.md` at Find the source,
    `target/bin/site seal <name>` at Have it read, `sh
    tools/glossary-links.sh diff` at Read the links.
  - **A family and its members.**
  - **The ladder of sources,** what is no rung, and a source the reader
    can open.
  - **No change to a sealed definition is exempt,** a typo included: steps
    4 to 9 for that term.
  - **The second reader,** with its brief to be given as written:

    ```text
    You are the second reader of a glossary definition for escapewheel.org.
    You did not write it. For the term below you have its name, its
    definition, and its sources as the glossary records them: what each
    cites, its address, the place in it, and its rung.

    Open each source at its address and find the place given. Then, for
    each sentence of the definition, return one verdict:
    - SUPPORTED: the source says this. Quote a short run of the source's
      own words, exactly, from the passage you read.
    - OWN: this is the site's own statement, and the prose marks it so
      ("Here the term names…").
    - UNSUPPORTED: the source does not say this. Say what it says instead,
      if anything.

    Then answer, for each source: did the address open at the passage?
    Does the passage name the term? Is the source of the term's own
    tradition (not another tradition's account of it)? Does it stand on
    the rung claimed (1: the primary account; 2: a recognized scholarly
    reference)? A wiki anyone may edit, an anonymous encyclopedia, a
    commercial page, a blog with no standing, or anything machine-written
    stands on no rung.

    Pass the definition only if every sentence is SUPPORTED or OWN and
    every source opened at its passage, names the term, is of its
    tradition, and stands on its rung.
    ```

  - **The reading's form,** which `site/glossary-readings.md` holds under
    each heading:

    ```markdown
    ## <name> (<seal>)

    Read on <date> by <a fresh session or subagent, and its model>.

    - <source 1's cite>, at <place>: opened at the passage; names the
      term; of its tradition; rung <n>.

    1. "<the definition's first sentence>": supported. "<the source's
       words>"
    2. "<the second sentence>": the site's own, marked so.
    ```

  - **The report and its gaps,** and a word used against its source,
    which is left bare by withholding its form.
  - **Where the step runs:** in `docs/new-entry.md`'s routine, after the
    facts of form, and in the once-over; the gathering may begin while
    the routine waits for the sealing, and a term still unread follows as
    a quick revision.

- [ ] **Step 2: Write `references/sources.md`.**
  It opens by saying what it
  is: what is no rung, and the standing of sources judged and not cited;
  it lists no cited source, since `site/glossary.toml` is the one record
  of those, which `site sources` prints; each lead is to be verified, and
  a source stands on a rung only when a session has opened it at the
  passage and found the term. Then "What is no rung", from the spec. Then
  the outside review's leads, by lineage, as given on 2026-11-30, each
  under "Leads to prefer" and "Refused", written as this plan's
  [seed](#the-seed-for-referencessourcesmd) gives them. Then an empty
  section "Judged since", where a session records a source it refused,
  with the reason, or found good and has not yet cited.

- [ ] **Step 3: Commit.**
  "Write the glossary pass as a skill, with its
  notes on sources".

Verify: every section of the spec's "The skill's steps", "A family and its
members", "The second reader", "The report and its gaps" and "The ladder
of sources" has its counterpart in `SKILL.md`, and every command the skill
names runs as written on the repository (`target/bin/site seal Bala`
exits 1 with the message of a term with no lineage).

#### Task 1.7: the glossary's reference in `docs/site.md`, and the proof that nothing a reader sees changed

**Covers:** 14, 15

**Files:**
- Modify: `docs/site.md` (a new section after "## The Wheel's domains",
  before "## Drafting an entry")
- Modify: `docs/superpowers/specs/2026-11-25-sigil-library-design.md:236`
  (one line at its passage on the glossary)
- Modify: `README.md:18-20` (the layout's rows), `README.md:26-34` (the
  commands)

- [ ] **Step 1: Write `docs/site.md`'s section "## The glossary".**
  It is
  the glossary's reference from now on: what the glossary is for (the
  exact term, glossed and linked, two steps from its source); the two
  shapes of a term and their fields; the lineages, as
  `tools/site/src/glossary.rs` holds them, and how one is added; what
  `site check` proves of the glossary, including that, until the
  once-over, a term with no shape passes; the seal, how it is computed,
  what it covers and what it leaves out, and its limit; the readings'
  file and its headings; `site seal`, `site sources`, `site links` and
  `tools/glossary-links.sh`, with their usage and exits; and the skill,
  `skills/glossary-pass/SKILL.md`, which a change to a term runs.

- [ ] **Step 2: The design's line.**
  At the end of the bullet "**The
  glossary** holds `[[term]]` tables…", add: "Since glossary-pass,
  [docs/site.md](../../site.md#the-glossary) governs the glossary." The
  design is otherwise left as written.

- [ ] **Step 3: The README.**
  A row `| skills/ | The glossary pass, the
  skill that defines, sources and links each entry's terms of art. |`
  after `tools/`'s; the commands block gains `target/bin/site seal
  <name>`, `target/bin/site sources [<lineage>]`, and `sh
  tools/glossary-links.sh list | diff`.

- [ ] **Step 4: Prove that nothing a reader sees changed.**
  Render `main`
  as Part 1 started from with its own tool, and this branch's head with
  the new one, cards included. The base is built in a sibling worktree,
  beside this one and never inside its `target/`:

  ```sh
  base=$(git merge-base HEAD rad/main)
  here=$(pwd)
  git worktree add --detach "$here/../glossary-pass-before" "$base"
  (cd "$here/../glossary-pass-before" && sh tools/build-tool.sh site &&
    target/bin/site render --out "$here/target/before")
  git worktree remove --force "$here/../glossary-pass-before"
  sh tools/build-tool.sh site && target/bin/site render --out target/after
  diff -r target/before target/after
  ```

  `diff` prints nothing. Record the two commits and the empty diff in the
  patch's description.

- [ ] **Step 5: Run `bin/check`, then commit.**
  "Make docs/site.md the
  glossary's reference".

Verify: `bin/check` passes; `diff -r` of the two renders is empty; the
links `docs/site.md#the-glossary` and `../../site.md#the-glossary` resolve
to the new section.

### Part 2: escapewheel.org, the once-over

The second patch of glossary-pass, and the skill's first use. Every
published entry, and the home page, the method page and the Wheel's
domains with their tellings, lines and seeds, is gathered into one table
of candidates. Every present term of `site/glossary.toml` takes its shape:
the site's own coinages `own = true`; every term of a lineage or a
discipline sourced on a source that opens at the passage, in its own
tradition, read by a fresh second reader and sealed, its reading in
`site/glossary-readings.md`. Every present form is audited under the
operator's guard; the vāyus and the solve's operations give each member a
line, and the five sheaths become a family. The rule that every term has
a shape is switched on in the commit at which the file satisfies it. The
present terms with no rung found go to the operator, through the liaison,
for a ruling on each. An outside reviewer of another maker reads the
whole list. `docs/new-entry.md` gains the routine's step, and the
glossary file its new header. It goes up as one publication. The part is
complete when the spec's "How it is proven" holds for the once-over: `site
check` and `bin/check` pass with every term in its shape; "Unison is Vyāna
Vāyu" links whole to the vāyus' term, whose definition gives Vyāna its own
line and its source; for each entry and framing page every candidate
links or its reason is recorded; every line of the link helper's list has
been read and no word links where it is not the term; every sourced term
is sealed after a fresh reading on a source opened at the passage; the
operator has ruled on each present term with no rung found; each finding
of the outside review is mended or answered; the once-over is published;
and the liaison has the list for the operator. It is built by a hand, not
the dispatched path: it is research over many sessions, it waits on the
operator's ruling on the terms with no source found and on an outside
review, and it ends in a publication, none of which a dispatched worker
can wait for or do.

**Requirements**

1. One table, `docs/superpowers/builds/glossary-pass/candidates.md`, holds
   the candidates of every published entry and of the home page, the
   method page and the Wheel's domains, each with its lineage, its forms
   as written, its pages and sections, and what became of it.
2. Every present term carries its shape: `own = true`, or a lineage, its
   sources and a seal; the 23 definitions that link a source today are
   brought to a source that opens at the passage in their own tradition,
   read and sealed or mended; the others of a lineage are sourced.
3. Every present form is audited under the guard, and narrowed to its
   technical phrase where any use on the site is not the term.
4. The vāyus' and the solve's definitions give each member a line, the
   five sheaths are a family, and each member's full lineage name is a
   form of its family's term.
5. Every sourced term is sealed after a fresh reading, quoted, on a source
   opened at the passage, and its reading is in
   `site/glossary-readings.md`.
6. The rule that every term has a shape is switched on in the commit at
   which the file satisfies it, and every commit passes `bin/check`.
7. Every line of `sh tools/glossary-links.sh diff --published` has been
   read, no word links where it is not the term, and the review pack's
   stills of the entry with the most new links have been looked at.
8. The operator, through the liaison, has ruled on each present term with
   no rung found, and the ruling is carried out.
9. An outside reviewer of another maker has read the whole list, and
   each finding is mended, with the term read and sealed again, or
   answered with its reason.
10. `docs/new-entry.md` runs the skill at its own step, after the facts of
    form and before the checks, carries the pass's report in its closing
    mail and a line under what holds for every entry; the glossary file's
    header says that a definition rests on its source; `docs/site.md` no
    longer says a term may carry no shape.
11. The patch is merged and published once, and the liaison has the list
    for the operator.

#### Task 2.1: gather the candidates

**Covers:** 1

**Files:**
- Create: `docs/superpowers/builds/glossary-pass/candidates.md`

- [ ] **Step 1.**
  Build the tool, and list what links now: `sh
  tools/glossary-links.sh list > target/glossary-links/before.txt`.
- [ ] **Step 2.**
  Read every section of every entry under `entries/`, the
  home copy and the method page under `site/copy/`, and each domain's
  telling, lines and seeds under `site/wheel/`, by the skill's step 1.
  Each candidate is a row: the term, its kind (a tradition's word, the
  site's own, horology, science, physiology or grammar), its lineage, the
  forms exactly as written, and each page and section that uses it. The
  hand's brainstorm found these to start from: Vāyu (Athanor, Thermal,
  Unison), jaṭharāgni (Athanor), pañca-kośa and the five sheaths' names
  (Unison), mēniskos (Meniscus), Separatio, cupellation, synchronicity,
  belief economy, shared spine, consonant matrix, sigil node, tourbillon,
  dauphine, chapter ring, cloisonné, parasympathetic, laminar,
  equipotential, postpositive, copula.
- [ ] **Step 3.**
  Commit the table. "Gather the once-over's candidates".

Verify: the table has a row for every term of art on every page named,
and each row names its pages and sections; a second session's reading of
two entries chosen at random finds no candidate missing.

#### Task 2.2: the site's own terms

**Covers:** 2, 6

**Files:**
- Modify: `site/glossary.toml`

- [ ] **Step 1.**
  Mark each of the site's own coinages and tools `own =
  true` (about 38 today: the Wheel's parts and figures, the method's
  words, wff_web, the Escape Wheel), each checked against the method
  page, the Wheel's files and the entries' use. A definition that links
  an outside page loses the link or the term is not the site's own.
- [ ] **Step 2.**
  `target/bin/site check`, `bin/check`; commit. "Mark the
  glossary's own terms as the site's".

Verify: `site check` passes; every term marked `own = true` is a coinage
or a tool of the site's, by the method page or the Wheel's files.

#### Task 2.3: audit every present form under the guard

**Covers:** 3

**Files:**
- Modify: `site/glossary.toml`
- Modify: `docs/superpowers/builds/glossary-pass/candidates.md`

- [ ] **Step 1.**
  For each form of every present term, search `entries/`,
  `site/copy/`, `site/wheel/` and `site/glossary.toml` for the bare word,
  read each use, and keep the form only where every use is the term;
  else narrow it to its technical phrase. Begin with `solve`,
  `transmutation`, `Transmute`, `cleared`, `charged`, `braids`, `domain`,
  `apex`, `working`, `prayer` and `Launch`. No form is a working's bare
  name.
- [ ] **Step 2.**
  `sh tools/glossary-links.sh diff`, and read every line:
  each `-` is a link the narrowing took away, and each must be a use that
  is not the term. Record each narrowed form in the table.
- [ ] **Step 3.**
  `bin/check`; commit. "Narrow the glossary's common
  words to their technical phrases".

Verify: every narrowed form is in the table with the uses that narrowed
it; the helper's diff shows no `-` line on a use that is the term.

#### Task 2.4: research, read and seal, by lineage

**Covers:** 2, 4, 5

**Files:**
- Modify: `site/glossary.toml`
- Create: `site/glossary-readings.md`
- Modify: `skills/glossary-pass/references/sources.md` ("Judged since")
- Modify: `docs/superpowers/builds/glossary-pass/candidates.md`

- [ ] **Step 1.**
  For each lineage and discipline in turn, one researcher
  (a subagent with the skill and the lineage's leads) takes every term of
  that lineage, present and new: the present 23 with a link, brought to a
  source that opens at the passage and in its own tradition (the vāyus'
  off the download page, Spanda's off a hub, the Brahmavihāras' off an
  index, Spare's off a borrowed item; the three veils off the Jewish
  Kabbalah; Chora's likeness to Kia marked the site's own or cut); the
  present ones of a lineage with no source (Banishing, Solve, Paramparā,
  Silsila, Widdershins among them); the families' members, the vāyus
  (Vyāna Vāyu, Samāna Vāyu, Udāna Vāyu, Prāṇa Vāyu, Apāna Vāyu, with
  "Vāyu"), the solve's operations, and the five sheaths; and the new
  terms of the table. It writes each definition by the skill's step 5.
- [ ] **Step 2.**
  For each definition, a fresh subagent that wrote none of
  them reads it by the skill's brief. A refused sentence is cut, marked
  the site's own, or sourced again, and read again. A passed reading
  goes into `site/glossary-readings.md` under `## <name> (<seal>)`, with
  the seal from `target/bin/site seal <name>`, and the seal into the
  term.
- [ ] **Step 3.**
  A term with no rung found, or whose only source cannot
  be opened, is not written (a new term) or is left as it stands (a
  present term) and goes on the short list of Task 2.5. A word used
  against its source has its form withheld and is recorded.
- [ ] **Step 4.**
  `sh tools/glossary-links.sh diff`, read every line, then
  `bin/check`; commit each lineage on its own. "Source, read and seal the
  glossary's <lineage> terms".

Verify: after each lineage's commit, `site check` passes, `site sources
<lineage>` lists only sources that open at the passage, and every sealed
term of that lineage has its reading; `sh tools/glossary-links.sh list
/entries/9-unison/` shows "Vyāna Vāyu" linking to `/glossary/#vayus`.

#### Task 2.5: the present terms with no rung found [operator's word]

**Covers:** 8

**Files:**
- Modify: `site/glossary.toml`
- Modify: `docs/superpowers/builds/glossary-pass/candidates.md`

- [ ] **Step 1.**
  Mail the liaison the short list: each present term with
  no rung found, what was searched, and the three rulings open to the
  operator (a source, `own = true`, or removal). No present term is
  removed by default. Note the mail on the part's bead.
- [ ] **Step 2.**
  When the liaison brings the operator's ruling, carry it
  out for each term: a source given is researched and read as in Task
  2.4; `own = true` is marked; a removal removes the term and its forms,
  and `sh tools/glossary-links.sh diff` shows the links that go.
- [ ] **Step 3.**
  `bin/check`; commit. "Carry out the operator's rulings
  on the glossary's unsourced terms".

Verify: every term of the short list has the operator's ruling, recorded
with its date in the table, and the file carries it out.

#### Task 2.6: switch on the rule, and the routine's step and header

**Covers:** 6, 10

**Files:**
- Modify: `tools/site/src/check.rs` (the condition of Task 1.1 Step 7)
- Modify: `tools/site/tests/check.rs`
  (`a_term_with_no_shape_passes_until_the_once_over`,
  `the_glossarys_terms_are_unique_and_text`)
- Modify: `tools/site/tests/common/mod.rs` (`TWO_TERMS`)
- Modify: `tools/site/tests/render.rs` (every made-up `[[term]]`)
- Modify: `site/glossary.toml:1-9` (the header)
- Modify: `docs/new-entry.md`
- Modify: `docs/site.md` (the glossary's section, and the anchor
  `#7-check-look-and-patch` at its section "What a face is served as")

- [ ] **Step 1.**
  Every made-up glossary in the tests becomes shaped, since the switch
  holds them too: `common::TWO_TERMS`'s two terms and each `[[term]]`
  written in `tools/site/tests/render.rs` (the Morphology term among
  them; `grep -n '\[\[term\]\]' tools/site/tests/*.rs
  tools/site/tests/common/mod.rs` finds each) gain `own = true`. A new
  `common::SHAPELESS`, the old `TWO_TERMS` text, serves the one test of
  the rule. Rewrite the test as
  `every_term_has_a_shape`: `SHAPELESS` gives `site/glossary.toml: Hub has
  neither own = true nor a lineage`, and `TWO_TERMS` passes. Run it and watch it fail.
- [ ] **Step 2.**
  Remove the condition in `check.rs`, so that
  `glossary::rules` holds every term. Run the tests; `site check` on the
  repository's glossary passes, since every term now has its shape.
- [ ] **Step 3.**
  The glossary's header: it no longer says that every
  definition is the operator's to change. It says that a definition rests
  on its source in its lineage and says only what that source says; it
  gives the fields (`own`, `lineage`, `sealed`, `[[term.source]]`); it
  says that any change to a sealed definition is read again; and it names
  `skills/glossary-pass/SKILL.md` and `docs/site.md#the-glossary`.
- [ ] **Step 4.**
  `docs/new-entry.md`: a new step "## 7. The glossary
  pass", after "6. Check every fact of form against the code" and before
  the checks, which says to run the skill on this entry, that the
  gathering and the research may begin as soon as the draft is taken,
  that the entry goes up at the sealing with every term read by then,
  and that a term still unread follows as a quick revision, named in the
  closing mail. The later sections become 8, 9 and 10, and each
  reference to them is corrected: "report it under section 9" and
  "reported under section 9" in step 5 and "(step 9)" in step 6 become
  section and step 10; `docs/site.md`'s link to
  `new-entry.md#7-check-look-and-patch` becomes
  `#8-check-look-and-patch`; "section 6" and "step 3" stay. Check with
  `grep -n "section [0-9]\|step [0-9]\|#[0-9]-" docs/new-entry.md
  docs/site.md` that every number left points where it meant. The closing mail in "Merge and
  publish" carries the pass's report. Under "What holds for every entry",
  a line: every term of art the entry uses is defined in the glossary,
  sourced in its lineage and read, or reported.
- [ ] **Step 5.**
  `docs/site.md`'s glossary section: the sentence that a
  term may carry no shape becomes the rule that every term has one.
- [ ] **Step 6.**
  `bin/check`; commit. "Hold every glossary term to its
  shape, and run the glossary pass in the entry routine".

Verify: `bin/check` passes at this commit, and failed at no earlier one
(`git rebase --exec bin/check` over the part's commits, or each commit's
check recorded as it was made); `grep -n "operator's to change"
site/glossary.toml` finds nothing; every `#N-` anchor into
`docs/new-entry.md` from `docs/` resolves.

#### Task 2.7: read the whole list against the published site, and look

**Covers:** 7, 1

**Files:**
- Modify: `docs/superpowers/builds/glossary-pass/candidates.md`

- [ ] **Step 1.**
  `sh tools/glossary-links.sh diff --published >
  target/glossary-links/whole.txt` and read every line. A link made where
  the word is not the term narrows its form (by Task 2.3's method) and is
  read again. Each candidate of the table now links, or its row says why
  not: a heading or a block quote, the entry's own working, a term to
  come, or a form withheld.
- [ ] **Step 2.**
  Shoot the review pack (`docs/site.md`, "The preview") and
  look at the stills of the entry with the most new links, wide and
  narrow. If a passage no longer reads as text, write it for the
  liaison's mail in Task 2.9; it changes nothing by itself.
- [ ] **Step 3.**
  Commit the table. "Read every term link the once-over
  makes or unmakes".

Verify: every line of `whole.txt` is accounted for in the table or is a
link of a candidate it lists; every row of the table links or says why
not.

#### Task 2.8: the outside review

**Covers:** 9

**Files:**
- Create: `docs/superpowers/builds/glossary-pass/review.md`
- Modify: `site/glossary.toml`, `site/glossary-readings.md`

- [ ] **Step 1.**
  Write the list: every term with its forms, definition,
  sources, places and rungs, and its reading. Ask the Mayor to confirm
  the route (Decision 14), then send it to the reviewer with the spec's
  four questions for each term: whether the definition is accurate to the
  tradition it names; whether each source stands on the rung claimed and
  in that tradition; whether any form collides with a common word or
  another term; and which sources it could open and which it could not.
- [ ] **Step 2.**
  Record each finding in `review.md` with what was done:
  mended, with the term read and sealed again by a fresh reader, or
  answered with its reason. Mend in the files.
- [ ] **Step 3.**
  Run `sh tools/glossary-links.sh diff --published` again and read each
  line not read in Task 2.7, then `bin/check`; commit. "Answer the
  outside review of the
  glossary".

Verify: every finding in `review.md` is marked mended or answered; every
mended term has a new reading under its new seal.

#### Task 2.9: open the patch, merge, publish once, and report

**Covers:** 11

**Files:**
- Create: `docs/superpowers/builds/glossary-pass/report.md`

- [ ] **Step 1.**
  Write `report.md`, the list for the operator: each term
  added, with its lineage, source and rung and the pages it now links on;
  each form added, narrowed or withheld; each present definition changed,
  and how; the outside review's findings and what was done with each; and
  the gaps. Commit it.
- [ ] **Step 2.**
  Open the patch (the radicle skill), with the report as
  its description; carry it through the ship skill; merge into `main`.
- [ ] **Step 3.**
  Publish from a clean checkout of the seed's canonical
  `main` (`docs/site.md`, "Publishing"). Confirm that
  `https://escapewheel.org/entries/9-unison/` links "Vyāna Vāyu" to the
  glossary's vāyus.
- [ ] **Step 4.**
  Mail the liaison the report, with the merge's commit and
  the address of the glossary. Note it on the part's bead.

Verify: `main` holds the merge; the published `/glossary/` shows every
sealed term with its source linked; the liaison's mail is sent; `sh
tools/glossary-links.sh diff --published` from `main` prints nothing.

## The seed for references/sources.md

The outside review's leads (2026-11-30), as the liaison sent them. Each
line is a lead to verify, never an authority by itself. Task 1.6 writes
them into `skills/glossary-pass/references/sources.md` under each
lineage, the preferred as "Leads to prefer" and the refused as
"Refused", in these words.

**Yoga and Kashmir Śaivism.** Prefer: scholarly translations of primary
texts: Mallinson and Singleton, *Roots of Yoga*; Olivelle, *The Early
Upaniṣads*; Edwin Bryant or Chip Hartranft, *Yogasūtra*; James Mallinson,
*Haṭha Yoga Pradīpikā* and *Śiva Saṃhitā*. Kashmir Śaivism: Jaideva Singh
(*Spandakārikā*, *Vijñānabhairava*), Mark Dyczkowski, Alexis Sanderson, the
Lakshmanjoo Academy. Reference: Brill's Encyclopedia of Hinduism, the
Stanford Encyclopedia, Monier-Williams (etymology only). Note: Swami
Sivananda and the Divine Life Society are twentieth-century living-lineage
Vedānta, not classical Sāṃkhya-Yoga. Refuse: Yoga Journal, Gaia,
Healthline, commercial studio blogs, New Age chakra and kundalini
aggregators.

**Buddhism.** Prefer: Theravāda and early Buddhism: SuttaCentral (Bhikkhu
Sujato, Bhikkhu Bodhi), dhammatalks.org (Ṭhānissaro Bhikkhu), Access to
Insight and the BPS Wheel series (Nyanaponika, Bhikkhu Bodhi, Henepola
Gunaratana), Nyanatiloka's *Buddhist Dictionary*, the PTS Pali-English
Dictionary. Mahāyāna and Vajrayāna: 84000, Lotsawa House, the Lama Yeshe
Wisdom Archive, Plum Village, Buswell and Lopez's *Princeton Dictionary of
Buddhism*. Refuse: secular mindfulness apps and blogs, LearnReligions,
ThoughtCo, lifestyle opinion pieces, and Theravāda and Vajrayāna sources
cross-cited for each other's terms.

**Alchemy.** Prefer: primary historical texts in scholarly editions or
through Adam McLean's Alchemy Website (Ruland's *Lexicon Alchemiae*,
Ripley, Paracelsus, the *Tabula Smaragdina*); historians of science as
co-equal authority: Lawrence Principe (*The Secrets of Alchemy*), William
R. Newman, Lyndy Abraham (*A Dictionary of Alchemical Imagery*), Stanton
Linden, Wouter Hanegraaff (*Dictionary of Gnosis and Western
Esotericism*). Refuse: self-styled living-alchemy coaches (Dennis William
Hauck's pop-alchemy pages, for one), seven-stages spiritual-alchemy
self-help blogs, unattributed occult wikis, and Jungian psychologizing
presented as historical alchemy.

**Hermeticism, Kabbalah and Hermetic Qabalah, kept strictly apart.**
Classical Hermetica: Brian Copenhaver (*Hermetica*), Wouter Hanegraaff,
the *Dictionary of Gnosis and Western Esotericism*. Jewish Kabbalah:
Sefaria's primary texts (Zohar, Etz Chaim), Gershom Scholem, Moshe Idel,
Daniel Matt, the *Encyclopaedia Judaica* (the Jewish Virtual Library only
as a thin fallback). Hermetic Qabalah, Golden Dawn and Thelema: their
primary texts directly (Mathers, Regardie, Dion Fortune, Crowley), tagged
hermetic-qabalah or thelema, never kabbalah. Refuse: tarot and astrology
content mills (Biddy Tarot, Labyrinthos), anonymous occult wikis
(Thelemapedia, Occult World), and Jewish Kabbalah sources cited for
Golden Dawn inventions or the reverse.

**Daoism.** Prefer: scholarly translations of the *Daodejing* and
*Zhuangzi* (D. C. Lau, Brook Ziporyn, Burton Watson, Roger Ames and David
Hall); the Chinese Text Project for originals; the Stanford Encyclopedia
(Laozi, Daoism, Religious Daoism); Fabrizio Pregadio (*The Encyclopedia
of Taoism*, Golden Elixir Press) for neidan. Refuse: Stephen Mitchell,
Wayne Dyer, Brian Browne Walker, Tao-of-X pop books, wellness-Daoism
blogs.

**Chaos magic.** Prefer: the primary authors directly: Austin Osman Spare
(*The Book of Pleasure*, *The Focus of Life*), Peter J. Carroll (*Liber
Null and Psychonaut*), Phil Hine (*Condensed Chaos*), Gordon White
(*Pieces of Eight*, and his Rune Soup essays as his own primary writing),
Ramsey Dukes; scholars Dave Evans, Henrik Bogdan, Egil Asprem. Refuse:
Reddit, Tumblr, social-video occult content, and anonymous 1990s Usenet
posts hosted on Chaos Matrix (judge by author, not domain).

**Horology.** Prefer: Berner's *Illustrated Professional Dictionary of
Horology* (FHS), the Fondation de la Haute Horlogerie, George Daniels
(*Watchmaking*), Donald de Carle (*Watch and Clock Encyclopedia*), the
BHI, the AWCI, ISO horological standards (ISO 3159, ISO 6425). Refuse:
retailer SEO glossaries (Chrono24, Bob's Watches, Jomashop), brand
marketing copy (except for a brand's own trademarked term), lifestyle
watch blogs.

**Science, physiology and grammar.** Prefer: NCBI Bookshelf and
StatPearls, Gray's Anatomy, Guyton and Hall, IUPAC and NIST, the Oxford
English Dictionary, Merriam-Webster, the Cambridge Grammar of the English
Language. Refuse: Healthline, WebMD, Verywell Mind, consumer patient
pamphlets, the Grammarly blog.

The Hermetic Qabalah and Thelema of these leads are not among the spec's
lineages, which keep `hermeticism` and `kabbalah`. A term of Hermetic
Qabalah, Golden Dawn or Thelema that the once-over meets adds its lineage
to `LINEAGES` in the same patch, as the spec's "The lineages" allows, and
is never filed under `kabbalah`.

## Notes for the Mayor

- **Making the beads.** Part 1 is derived and slung on the dispatched path
  (`gc weforge-method derive <this plan> --part 1`); Part 2's beads are
  derived the same way, and its convoy is not slung: a hand is charged
  with the part once Part 1 has merged. Each part's tasks are one chain.
- **The spec's commit.** The branch was rebased onto `main` at `ff90d80`
  before this plan was written, so the approved spec, the same file,
  stands at a new commit; and this plan's commit renames its two headings
  for derive (Decision 4). No word of its substance changed.
- **Time.** Part 2 runs over days: research by lineage, the operator's
  ruling on the short list, and the outside review, which waits on Codex
  after Thursday 2026-12-03 00:00Z.
- **An entry between the parts** is carried by the routine as it stands
  today, and the once-over gathers it.
