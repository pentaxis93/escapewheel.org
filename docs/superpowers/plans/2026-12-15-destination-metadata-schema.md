# Destination Metadata Schema Implementation Plan

> **For agentic workers:** Use `superpowers:executing-plans` to implement this plan task by task in
  the assigned hand. Steps use checkboxes for tracking.

**Goal:** Give every destination one checked source for descriptions, glossary relationships, and
facts about its place in the Wheel or Philosophy.

**Architecture:** Read optional metadata alongside the facts that already belong to each source.
Build one typed projection as part of source checking and give the renderer that checked projection.
Keep the station ledger independent of page availability and keep concept references independent of
prose linking.

**Tech stack:** Rust, Serde, TOML, pulldown-cmark, unicode-normalization, and the repository's Rust
and Playwright fixtures.

---

[Approved design](../specs/2026-12-15-destination-metadata-schema-design.md)

The plan has one delivery part in escapewheel.org. Tasks 1–5 prepare the patch, and task 6
merges, publishes, and verifies it.

## 1. Establish the baseline after Statistics part 4

- [ ] Start the build from canonical `main` after Statistics part 4 has merged. Reapply the plan and
      spec commit to that base. Read the updated sites of the functions below, particularly
      `check::check`, the part and Philosophy render loops, and the site templates. Check the
      current ADR index. Use the first free ADR number at integration.
- [ ] Run `cargo test -p site` and `bin/check` from the physical repository root. Prepare Node 24,
      corepack, Chromium and Chromium headless shell for the pinned Playwright version, and ffmpeg
      and ffprobe according to `AGENTS.md`. Keep the baseline report and render under the change's
      scratch directory. Build the baseline executable with `sh tools/build-tool.sh site` and render
      with `target/bin/site render --out "$baseline"` from the clean baseline.
- [ ] Record the file paths of the baseline HTML and Markdown twins, the sitemap URLs, `feed.xml`,
      and the hashes of the files matching `card-*.png`. Keep the baseline welcome, entry heads,
      Philosophy redirects and bookmark script, and `llms.txt` for direct comparison. Capture the
      effective entry listing order and Atom timestamps from the same commit used for the rendered
      comparison.

## 2. Add the source fields and move Philosophy's lines

**Files** `tools/site/src/source.rs`, `tools/site/src/check.rs`, `tools/site/src/render.rs`,
`site/copy/philosophy.md`, `site/copy/philosophy.toml`, `site/wheel/0-hub.toml`,
`tools/site/tests/common/mod.rs`, `tools/site/tests/check.rs`, `tools/site/tests/render.rs`, and
`tools/test/chord-site.sh`.

- [ ] In `tools/site/tests/check.rs`, add a paired manuscript and TOML fixture with an explicit
      parent ID and child ID. Assert acceptance with both IDs, a missing-ID diagnostic when the
      child TOML table is removed, an extra-ID diagnostic for a misspelled ID, and a TOML field
      diagnostic when a child table lacks `line` or includes a `title`. In the same fixture, use a
      body quotation and reuse one of the child's fragment IDs as a level-2 heading to assert that
      the existing fragment collision is still refused. Use `common::write` with these inputs:

  ```markdown
  Opening.

  # The first argument {#first}

  > A quotation belonging to the body.

  # A further idea {#first/further}

  A paragraph.
  ```

  ```toml
  [first]
  line = "An opening argument."

  ["first/further"]
  line = "A further idea."
  ```

  Run `cargo test -p site --test check philosophy_metadata`. Expect the valid pair to fail because
  its explicit essay headings currently require a leading description blockquote.

- [ ] Extend the existing strict structs directly. Add optional `summary: Option<String>` and
      defaulted `concepts: Vec<String>` and `images: Vec<String>` to `Facts`, `Station`, and
      `PartFacts`. Add `style: Option<String>` to `Song` and `operation: Option<String>` to `Set`.
      Keep the existing fields, their requirements, and `#[serde(deny_unknown_fields)]`. The current
      `PartFacts::line` already admits the Hub. Set the Hub's `line` to its existing theme,
      “Clearing and ignition,” which is already its phrase in `llms.txt`.
- [ ] Define a strict `EssayFacts` with required `line: String` and the same three optional
  description fields. Parse `site/copy/philosophy.toml` as `BTreeMap<String, EssayFacts>` in
  `source::philosophy_facts(root)`. Make `source::philosophy(text)` return an owned `Manuscript`
  with `intro: String` and `essays: Vec<Essay>` in reading order. Make each `Essay` own its body
  and retain its ID, explicit-ID flag, title, path, and sections. Remove the parser's leading
  descriptor extraction and its following blank-line requirement. Keep implied IDs, the
  parent-before-child check, the opening figure, and globally reserved fragments. In
  `source::load_philosophy(root)`, assemble `Philosophy { manuscript, facts }`, report all missing
  and extra table IDs, and check each `line` with `check::plain`. An absent companion reads as an
  empty map, so manuscripts with any essay still require their companion tables. Add empty and
  multiline `line` cases to `philosophy_metadata`.
- [ ] Store the loaded `Philosophy` on `Checked`. Use the loaded manuscript in both the current
  door check and renderer. Until task 4, pass the matching `EssayFacts.line` into their flat
  destination lookup and the current essay rendering, retaining the current meta description.
  In the Markdown index, use the manuscript's explicit-ID flag where the old code used line
  presence to decide whether to write the explicit anchor.

- [ ] Move exactly the nine descriptor blockquotes, using the heading IDs as TOML table keys. Keep
      the two quotations in their bodies. Set `magic-as-technique` to “What becomes of magic once
      its method is understood.” Set `magic-as-technique/an-idea-met-again` to “A wish met again in
      a watch dial and a song.” Use the new compact line exactly where the old line was displayed in
      an essay and its twin. Keep the Philosophy index's introduction, routes, link order,
      fragments, redirects, and glue for moved bookmarks.
- [ ] Update `the_philosophy_index_and_its_essays_share_a_manuscript` and
  `the_philosophy_manuscript_keeps_card_ids_when_titles_change` in `tools/site/tests/check.rs`.
  Access the new manuscript fields, keep the inferred-ID and renamed-title path assertions, and
  retain the empty body, opening-figure, fragment collision, nested ID, and missing parent
  refusals. The new `philosophy_metadata` test covers the former line requirement. In the shared
  Rust `site_in` fixture and the shell chord fixture, keep the first essay's opening as an
  essay-free manuscript and empty the copied companion. Add matching companion tables to
  `tools/site/tests/render.rs` fixtures that introduce essay headings. Keep an essay-free
  welcome fixture and the live-repository test for every essay route and redirect.
- [ ] Run `cargo test -p site --test check philosophy_metadata` and
  `cargo test -p site --test render philosophy`. Expect the paired fixture, title/order, index,
  chapter, redirect, and quotation assertions to pass. Run `cargo test -p site` before committing
  as “Give Philosophy essays a companion metadata file”.

## 3. Resolve destinations and references once

**Files** `tools/site/src/destination.rs`, `tools/site/src/lib.rs`, `tools/site/src/check.rs`,
`tools/site/src/render.rs`, `tools/site/src/main.rs`, `tools/site/tests/check.rs`, and an optional
`site/concept-gaps.toml` fixture created within the test.

- [ ] Add failing check tests that exercise metadata without a welcome, using `common::site`, a
      station with a sequence number and no `text`, a Quarter, a working, and a Philosophy essay
      absent from any card directive. Run `cargo test -p site --test check destination_metadata`.
      Before the resolver, an unknown canonical name will pass in a valid source shape. Assert
      diagnostics identify both the source record and the field.

  | Input | Expected check result |
  | --- | --- |
  | `concepts = ["Bolero"]` with `Bolero` in the fixture glossary | Exact term resolves, exposing `Term::anchor()` |
  | `concepts = ["bolero"]` with lowercase admitted only as a prose form | Unknown canonical term |
  | `concepts = ["Bolero", "Bolero"]` | Duplicate term |
  | `images = ["Copper hands", "Copper hands"]` | Duplicate image |
  | An empty image, a Unicode line or paragraph separator, `"*emphasis*"`, or `"Cafe\u0301"` | Field error for empty, multiline, markup, or non-NFC text |
  | A summary of 281 instances of `é`, or a style of 49 | Character limit error |
  | Exactly 280 characters of summary, 48 of style, empty lists | Accepted |
  | A summary, image, style, or Philosophy line containing `zorps` in the made-up voice | Clause 1 refusal |
  | `operation = "Madhya"` on a braided `Clearing, by madhya` set | Resolved term and a nonfatal notice for absent lineage |
  | `operation = "Bolero"` on that same set, a glossary form as the reference, or a reference on an unbraided set | Heading, canonical-name, or braid error respectively |
  | A numbered braid with an absent reference, and an apex braid with both absent | Numbered strand reports a notice, apex emits no notice |

- [ ] Build an owned `Destinations` in `destination.rs`, using `BTreeMap<DestinationId,
      Destination>`. Keep the destinations' identities as `Working(String)`, `Station(u32)`,
      `Quarter(String)`, and `Philosophy(String)`. The `Quarter` key includes the Hub. A record
      carries title, path, compact phrase, effective summary, resolved concepts, images, and a
      `DestinationKind` with kind-specific facts. Use the following boundary:

  ```rust
  pub fn resolve(
      parts: &[Part],
      entries: &[(Entry, Option<Face>)],
      philosophy: &Philosophy,
      terms: Option<&[Term]>,
  ) -> Resolved
  ```

  `Resolved` contains `destinations: Destinations`, `problems: Vec<String>`, and
  `notices: Vec<String>`. Keep structurally addressable records available to the door and gap
  checks if a metadata field fails. Return the final projection to the renderer only when the
  overall source check passes. If the glossary fails to parse, keep its original diagnostic and
  skip canonical lookup while still validating the supplied text and running the independent
  path checks.

  Store station facts for every station in a separate collection keyed by part and station anchor,
  including when `text` is absent. The existing sequence check requires `seq`. Traverse each set
  with `Part::groups()` and `source::braids()`, retaining domain, group, strand, ledger line,
  caption, sequence, and working identities in casting order. The station record exposes
  `strand_position: Option<StrandPosition>`. `StrandPosition::First` and
  `StrandPosition::Second` follow the set’s position in the two-set group accepted by
  `source::braids()`. The first clears and the second charges, as in `render::woven()`.
  An unbraided set gives its stations no position. The page destination joins to that station
  record when it has `text` and a valid `seq`. The current station source check requires a line or
  caption alongside the page. A working record carries its original publication date and song and an
  optional station key computed by matching the entry's `facts.face` to the station's `faces`.
  Domain and strand follow through the station key. An apart entry has no key, even when its casting
  number coincides with a station's `seq`. Domain records carry label, theme, seeds,
  station count, and count of published faces from station memberships. Expose the
  domain’s `aspect: Option<String>` from `PartFacts::aspect()` so a domain can have both
  values, just its element or hour, or no aspect. Proof-only entries without kept
  faces are absent from the published-face count. Essays carry the parent from `Essay::parent()` and
  their position in manuscript order. Assert these relationships in a fixture with a chord, a
  page-less station, an apart entry cast at that station number, an uncast station, an unworked
  Quarter, and an essay with a child. Assert both strand positions across stations whose
  sequence interleaves them, including one without a page, and assert absence outside a
  braid. Assert the aspect strings `Air · Dawn`, `Air`, and `Dawn`, plus `None` for a
  domain with neither source field and `Some("Spirit")` for the Hub fixture.

- [ ] Move only the canonical path constructors for workings, domains, and stations in this
  task. Leave the existing render-only lookup and consumers in place while the check moves to
  the new projection. Keep essay paths derived by the manuscript parser.
- [ ] Factor one validator for the new descriptions, song style, operation references, migrated
  essay lines, and the Hub's migrated line. Check optional values when supplied, including on a
  station with no page. Apply `check::plain`, reject U+2028 and U+2029 explicitly, and check NFC
  with `unicode_normalization::is_nfc`. For markup, require the events from
  `pulldown_cmark::Parser::new_ext(text, Options::empty())` to be a paragraph of text only and
  its concatenated text to equal the authored string. Count limits with `chars().count()`.
  Name the actual file and field, plus the station, set, or essay where applicable. A
  destination's summary takes its authored summary or compact phrase. Take a station's
  compact phrase from its caption, then its ledger line, and a domain's from its line, then
  its theme. The ledger-line length stays as it is. Add every new authored field to
  `check::texts` as plain `Elsewhere` text. Read `source::philosophy_facts(root)` directly in
  `check::texts` so its voice check can still name local fields when IDs disagree. The
  `site check` and `site publish` entry points use the same voice inventory.

- [ ] Index the glossary's exact canonical names. Resolve to a typed term reference with its
      canonical name, `Term::anchor()`, optional lineage, and whether `Term::own == Some(true)`.
      Use anchors to detect a repeated identity and retain authored order in the projected
      concept lists. Keep the resolved references out of `markdown::Links`.
- [ ] Expose `Destination::lineages()` as a computed view of resolved concepts, returning the
  distinct lineage identifiers in `glossary::LINEAGES` order. Terms marked as the site’s own
  retain that fact on their concept reference and contribute no lineage identifier. Operation
  references and entry tags do not contribute to this result. The destination source structs
  keep rejecting authored `lineage` and `tradition` keys. Test a concept list whose terms are
  from yoga, Spare, yoga again, and the site’s own. Expect `["spare", "yoga"]` and the last
  reference’s own-term flag. Also test a single lineage and an empty result from a list of
  own terms.
- [ ] Check an operation only within a braid. After exact canonical lookup, read the operation
  phrase at the start of the set's heading using `Clearing, by ` or `Charging, by `. First
  translate whole-phrase matches for “the five vāyus” → “Vāyus,” “abandoning the nīvaraṇa” →
  “Nīvaraṇa,” and “tzimtzum and inflow” → “Tzimtzum.” Otherwise compare the whole phrase with the
  canonical name, case-insensitively and with an optional leading “the” removed from both
  sides. A heading without a `by` phrase has no operation to reference. Cover each currently
  resolvable numbered heading, the missing Stoics' calm term, and the apex in the test. The live
  source is populated in later passes.

- [ ] Collect notices distinct from validation errors. Emit one notice per missing operation in
  a numbered braid, identified by a group of the form `Pass <digits>` with optional
  ` · <name>`, and one per referenced operation term without lineage, identifying the set.
  For each working with a nonempty concept list that resolves completely, compare the
  computed lineage set with its existing `lineage:` tag values using `source::faceted`.
  On a difference, report the entry and both sets in a notice. Leave its tags as authored.
  Test that equal sets in different orders give no notice, a populated mismatch gives a
  notice and exit 0, and an entry awaiting concept population gives no mismatch notice.
  For passes that record concept gaps in the tree, accept an optional strict
  `site/concept-gaps.toml` with `[[gap]]` tables containing `path` (an exact projected canonical
  path) and `candidate` (a plain name under consideration). Use the same plain text and NFC
  checks for the candidate. A gap stays a notice until the pass resolves it, including when a
  later glossary change makes the name available. Keep gap candidates out of the projection's
  concept edges. Test that a valid gap is a notice and that a missing destination path or
  duplicate record is an error. Leave the file absent until a pass needs it. Keep the existing
  glossary pass's own report and scope.
- [ ] In `check::check`, run the resolver after parsing the Wheel and glossary. Use its
  destination index for `check_door_cards` and for recorded gap paths even when individual
  metadata fields fail. Pass notices on `Checked` and print each as `site check: notice: …`
  on stdout before the existing success line. Keep validation errors on stderr with exit 1.
  Verify both paths by invoking the CLI against a fixture. For simultaneous failures, assert
  that an invalid concept and an invalid door or gap path both appear. Validate every record
  even when the door is absent. Retain the current door grammar and use `part.center()` to
  refuse the Hub in a `quarter` row. Test `{{cards: quarter hub}}`, an unknown ID, an unpaged
  station, and malformed syntax.
- [ ] Run `cargo test -p site --test check destination_metadata` and `cargo test -p site`.
  Expect both to pass. Commit as “Resolve destination metadata during site checking”.

## 4. Render through the checked projection

**Files** `tools/site/src/render.rs` and `tools/site/tests/render.rs`.

- [ ] Add the render regression `destination_metadata_drives_descriptions_and_listings`. Write
      distinct compact phrases and summaries on an entry, two station pages (one with a caption and
      one with a ledger line alone), the Hub, a Quarter, and a Philosophy essay selected by a
      current door directive. Render and assert the name description uses the summary on the two
      stations, Hub, Quarter, and essay, and that the entry still uses the station introduction.
      Assert that the station index, neighboring-page routes, and directory omit a station without
      an account. Assert the welcome and essay body still use compact phrases in HTML and Markdown.
      Assert that `llms.txt` gives the summary for each destination and falls back when a summary is
      removed. Run `cargo test -p site --test render
      destination_metadata_drives_descriptions_and_listings`. Expect at least the summary assertions
      to fail.
- [ ] Read title, path, compact phrase, and summary from `Checked::destinations` in the
  welcome's working and directory cards, the station-page loop, domain and essay page heads,
  and `twin::llms`. Use the checked station-page subset for the station index and neighbors.
  Remove the old local destination type, IDs, and constructor once their final caller uses
  the projection. Keep existing sorting, entry display names, and list grouping. Keep the
  compact phrase for card captions and essay subtitles. Use the effective summary for the
  page description and `llms.txt` listings. The template supplies the same page description
  in `name="description"` and `og:description`. Keep the separate Philosophy index's copy and
  the entry description from `introduce()`. Keep `sign()`, `tools/frames/cards.mjs`, and CSS.
  Update `an_empty_site_renders` to expect `content="Clearing and ignition"` on the Hub.

- [ ] Add a feed and glossary regression that renders twice from the same fixture. Use a valid
  song fixture and two glossary terms. One term has a first-use link on the enriched entry
  and the other has a prose locator only on a different page. Enrich the entry with a summary,
  both terms, an image, and a song style using `entry.toml` top-level keys and the existing
  `[song]` table. Compare `feed.xml` byte for byte to check every item's identity, order, dates,
  and prose. Compare the enriched entry's main body and the glossary's HTML and Markdown
  locator sections byte for byte. Assert that the first-use link still exists and the other
  concept introduces no link. Assert the entry's `llms.txt` line changes. Run
  `cargo test -p site --test render destination_metadata`, then `cargo test -p site`. Commit
  as “Render the welcome and listings through checked destinations”.

## 5. Carry the fields through the entry routine

**Files** `docs/new-entry.md`, `docs/site.md`, `craft/skills/suno-sigils/SKILL.md`,
`craft/docs/workflows.md`, the [draft decision record](2026-12-15-destination-metadata-schema-adr-draft.md),
ADR 0019, `README.md`, and `docs/superpowers/specs/2026-12-15-destination-metadata-schema-design.md`.

- [ ] Read the source schema, the current entry routine, and the craft's instructions before
  editing. In `docs/new-entry.md` step 5, use the public draft and sealed face to write
  `line`, `summary`, and `images`. Put them after `name`, with `[song]` last. Draft the
  summary to introduce the working from its public material. Name concrete touchstones
  in the images and select candidate concepts the working develops, embodies, or depends
  on. Use the design's Unison example to distinguish a set-aside idea from the working's
  subject. Confirm the selected names in step 7 after the entry's ordinary glossary pass,
  then put the resolved canonical names into `concepts`. For an unsettled candidate, use
  the existing gap report and, when keeping it in the source tree, the optional gap table.
  A gap does not delay an entry.
- [ ] In `suno-sigils`'s “The Entry's Two Texts,” specify that the circle's *Lineage and voice*
  handoff names the heard genre or form where the audited keeper makes it clear. Keep the
  existing listener's credit. In step 5 of `docs/new-entry.md`, the entry assembler reads
  this recording-derived evidence in `entry/song-crafting.md` and the public credit carried
  by `working.toml` to condense a 2–4 word listener's genre label. It goes under `[song]`
  after `title`. When the two sources leave the genre unsettled, omit `style` and report
  the gap in step 10. Add the handoff to `craft/docs/workflows.md` beside the existing note
  about the city's assembly of the song Morphology. Keep `working.toml`'s present schema
  and keep generation prompts private.
- [ ] In `docs/site.md`, document the field owners, fallbacks, metadata bounds, operation and gap
  notices, page availability, and Philosophy's two sources. Document lineage derivation and the
  informational tag comparison alongside the concept rules. Link the entry assembly steps for
  editorial decisions. Describe the entry enrichment and correction rule beside the existing
  Atom policy.
- [ ] Move the draft decision record to `docs/adr/` with the next free number and the filename
  stem `every-destination-carries-multi-resolution-metadata-in-toml`. Put the number in its
  heading and set its Status to Accepted. Update its links for the new directory, the spec’s
  status and outputs, and this plan’s link to the record. Add its index row. Date ADR 0019’s
  amendment in its Status and in the amendment paragraph with the new ADR backlink. Update the date in ADR
  0019's README row. Confirm that the metadata ADR's technical statement about `llms.txt`
  agrees with the summary choice.
- [ ] Run `python3 craft/bin/check`, `sh tools/test/test-adr-index.sh`, and `git diff --check`.
  Read the updated procedure from draft handoff to publication. Check that the genre label
  comes from the recording-derived evidence and that glossary names are confirmed before
  the publication check. Commit as “Document how the craft supplies destination metadata”.

## 6. Verify, review, merge, and publish

- [ ] Run `bin/check` after the implementation commits. Its tracked-source check includes the
      Philosophy companion and any new checked file. Keep its result with the change's records.
- [ ] Render from the implementation tree and compare with task 1. Check HTML and twin path sets,
      sitemap URLs, Atom, card images and hashes, the welcome in both formats, station page
      navigation, and the Philosophy redirects and bookmarks. The deliberate migrations replace the
      two Philosophy lines on their existing surfaces. The Hub's description uses its existing
      compact phrase. The search asset and its references take a new hash when the rendered
      welcome and essay lines change. Compare the parsed search records and links. Review any
      other visitor-facing change against the design.
- [ ] Read the repository's Radicle and shipping procedures. Open the patch to `main` and have the
      whole diff reviewed read-only by Gemini through `agy`. Ask the reviewer to check the design
      coverage, the source/check/render dependency direction, privacy, output diffs, and evidence
      from `bin/check`. Confirm the model family from the actual run transcript. Resolve findings
      and recheck the final revision. Confirm the final ADR number against canonical main and merge
      outside the crafting circle's hours.
- [ ] From the seed's canonical main, run the publishing procedure in [the site
      reference](../../site.md#publishing). Check the publication's main commit and served state. On
      `www.escapewheel.org`, `escapewheel.org`, and `escapewheel.weforge.page`, follow redirects
      where applicable, verify the expected welcome and the two Philosophy lines, and fetch a
      station, the Hub, `llms.txt`, the feed, and a kept Philosophy redirect. Record the observed
      results and the two lines in the hand's outcome.

## Library

This hand's charge does not carry a `phase:plan` label. The plan applies
the approved design to the repository's existing typed source readers,
validation, and rendering paths.
