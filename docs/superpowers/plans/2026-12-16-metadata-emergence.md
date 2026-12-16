# Emergent Destination Metadata Implementation Plan

> Use superpowers:executing-plans for the tasks in order. The checkboxes
> track work in the part's stacked branch, which lands as one patch.

**Goal:** Give working, station, domain, and essay cards attributed
claims whose shared lenses make connections visible without authored
links between destinations.

**Architecture:** Load lenses and term claims with the glossary, then
resolve each destination's claims in the existing checked projection.
Compose the public surfaces from that projection. The reader, placement
writer, and any tracked data using the former contract change together.

**Tech Stack:** Rust, Serde TOML, SHA-256, Markdown, HTML, and the site's
Chromium rendering and shell checks.

Slug: `metadata-emergence`

Home: escapewheel.org

Date: 2026-12-16

**Spec:** `docs/superpowers/specs/2026-12-16-metadata-emergence-design.md`

The [approved design](../specs/2026-12-16-metadata-emergence-design.md)
gives the claim contract and [ADR 0033](../../adr/0033-a-destination-s-metadata-is-claims-indexed-by-the-wheel-s-own-lenses.md)
records the decision. The plan lands with them. Implementation, the
writer cutover, and any resulting publication follow that merge.

## Library

What repeatable verification can show that the new reader preserves the
old reader's output for a whole collection, while focused tests pin the
new behavior?

The library was consulted. The [design's Library section](../specs/2026-12-16-metadata-emergence-design.md#library)
already covers validation at the file boundary, the one-step writer
cutover, the seal extension, and rebuilding the projection. For release
verification, render the same collection with the reader from each
revision and compare their outputs on the landing base (library record,
1). That catches omissions in the fixtures and differences that a
check of the TOML alone cannot see. Task 1.5 uses two local renderings
as the site already does for repeatability. Tasks 1.1–1.3 keep narrow
tests for claim resolution, compatibility, and the effects of adding a
claim. The additional reading is in
`pentaxis93-library: citations/escapewheel.org/2026-12-16-metadata-emergence.md`.
The record lists no corrections.

## Parts in order

### Part 1: escapewheel.org, resolve claims and land their placement contract

This is the rig part. Run the tasks in order on one stacked branch.
The first commit extends the glossary and supports the lens vocabulary,
the second switches the site reader and composition, the third exposes
the join and notices, and the fourth switches the writers. The final
task verifies and delivers the whole. Internal stages keep the site
check passing. The site and craft cutover happen in the same merge
outside the circle's hours. The part is done when canonical main
contains the reviewed cutover and the verification and population
handoff in Task 1.5 are recorded.

**Order with other changes**

1. **working-placement Part 2** lands first. Its design and plan are on
   main at `989ab75d`. Its in-flight craft change at `ae0002d4` adds
   `references/placement.md`, writes the three-field placement file, and
   times the work around the former instructions. Its subsequent intake
   task carries those fields and the old gap shape into the site.
   Observe a gathering and any qualifying publication in that interval
   under working-placement's D1 and D2. Preserve their evidence if the
   cutover later strips the fields from that publication.
2. **instructions-retired** follows working-placement. The public reader
   removal is already on main at `d4899dce`. The retirement plan at
   `99b628ba` next removes the remaining source fields and the craft's
   state, lookup, delivery, and gathering dependencies. Let its public
   craft and private cutover land in their planned order. Build this
   part on main after the public retirement work, and land it after both
   retirement merges. That gives the placement and intake work a single
   base with a functioning placement writer and the independent face
   gathering trigger. The retirement's next-circle observation can
   proceed on that baseline while this part builds.
3. **metadata-emergence** switches the site and circle to claims in one
   patch. The Mayor confirms the circle has closed, and coordinates any
   entry intake already running on the earlier contract. Finish that
   intake before the final base and inventory are taken, or re-take it
   from the new main after landing. A draft placement file of the former
   shape goes through the new routine's fallback. The build handoff
   names any working-placement deploy check still open. The Mayor can
   verify an earlier qualifying working from its saved evidence, or
   use the amended D1 and D2 in the new contract (Task 1.4).
4. **metadata-population** starts after the build lands. It grounds the
   first lenses in sealed terms, makes the required glossary splits, and
   redrafts Batch 1. Its first batch includes every working identified
   by the landing inventory in addition to the original batch.

If the instructions-retired plan follows this planning patch, its scan
should find the approved metadata design's exclusions and this order.
The historical mention of `instructions.md` is a provenance fence.
Every live timing, link, fixture, and intake instruction in Task 1.4
uses the post-retirement paths. If an overlapping patch moves main
during the build, replay the stacked changes on the new base and
repeat the inventory and the comparison before landing.

**Requirements**

1. Read a strict lens catalogue and glossary claims. Ground every lens
   in a sealed term claim, validate the new text for shape and voice,
   preserve existing seals, and make changes to claim text or a lens's
   line require a fresh reading.
2. Read and resolve the four destination claim shapes and the typed
   gap queue. Check pageless stations as well as destinations. Compute
   concepts, lineages, and positive lenses in the projection. Retire
   the three old keys and migrate landing data mechanically.
3. Compose the home card and its Markdown twin, page descriptions and
   `llms.txt` as specified. Keep `introduce()` and the latest entry's
   opening. Claims create no automatic prose links.
4. Expose `site lenses [<id>]` and the family of non-failing notices.
   Keep the negative stance visible in the report and exclude it from
   positive lenses and lineages.
5. Carry the contract through the site reference, placement reference
   and circle, entry routine, and glossary pass, including the second
   reading, candidate attachment, fallback, and fresh readings after
   eligible changes. Keep dated amendments beside the earlier decisions.
6. Verify preserved rendered surfaces and all existing checks. Deliver
   one reviewed patch, a landing inventory for the first population
   batch, and evidence and publication instructions appropriate to
   the count observed at landing.

#### Task 1.1: Add checked lenses and extend the glossary seal

**Covers:** 1

Files: `tools/site/src/{source,glossary,check,main}.rs`,
`tools/site/tests/check.rs`, and `site/lenses.toml`.

- [ ] **Pin the seal vectors**

  Extend the existing glossary unit tests from `tonos_seals_as_its_vector`.
  Derive the new expected value independently of Rust. For a Tonos
  fixture whose claims and lenses have the fields below, use the
  existing Tonos name, definition, lineage, and source fields, then the
  listed suffix. Each value ends in U+001F and the input is UTF-8.

  ```text
  Claim text.
  2
  cord
  A cord.
  tension
  The pull on a cord.
  ```

  Declare its lenses as `["tension", "cord"]`. Pin the 12-hex prefix
  computed with `hashlib.sha256` (`14c7fd22cc18`), in the test and in Task 1.4's
  glossary pass. Assert that reversing the lens references retains it,
  adding or editing a claim changes it, editing `cord`'s line changes
  it, and an unknown lens makes sealing fail. Keep the existing Tonos
  prefix `92e4626f94fa` and check every live sourced term against its
  stored seal. Exercise the real check with an edited line and with a
  lens referenced only by an own term.
- [ ] **Add the TOML types and loader**

  Add `LensKind`, `Lens`, `LensFile`, and `TermClaim` to
  `source.rs`. Use a kebab-case Serde enum for the three kinds, strict
  table deserialization, a required Boolean `own` on a lens, and
  default-empty vectors for `Term.claim` and `TermClaim.lenses`.
  Add `source::lenses(root) -> Result<Vec<Lens>, String>`, matching
  the loader's syntax-error convention. Treat an absent file as an
  empty vocabulary for fixture trees. Commit a commented, empty
  `site/lenses.toml` as the discoverable home for future additions.
- [ ] **Check the vocabulary and term claims**

  In `check.rs`, reuse the tag value shape and its 40-character
  limit. Share the checked lookup between `site check` and `site seal`.
  Reject duplicate IDs before building the map. Carry an unavailable
  lookup separately from an empty vocabulary, so shape diagnostics still
  run after a parse error and seal comparisons wait for valid inputs.
  Reuse the destination single-line
  NFC/plain Markdown validation for lens lines and term claim text.
  It must reject empty text, markup, controls, and multiple lines.
  Term claims use the 280-character limit. Require `own = true` on
  lenses, unique and known lens references, and a carrier on a sourced
  term whose seal and reading validate. Refuse any lens on an own term's
  claim. Add these texts to `check::texts()` as `Place::Elsewhere`
  with file/field context.
- [ ] **Extend the seal and seal command**

  Pass the checked lookup to `glossary::rules()` and to
  `glossary::seal(term, lenses) -> Result<Option<String>, String>`.
  Keep the existing field writer and append inside the claims loop:
  write text, the count as a decimal string, then sorted ID and line
  for each lens. Resolve a missing ID to an error naming it. A term with
  zero claims contributes zero new bytes. The `site seal` command
  reads the same lens definitions and can calculate a proposed seal
  before its seal and reading exist. Keep `site sources` behavior.
  Report a missing lens as such without a second diagnostic claiming a
  changed seal for a hash that could not be calculated.
- [ ] **Run the checks and commit**

  Run `cargo test -p site --lib glossary`, `cargo test -p site
  --test check`, `sh tools/build-tool.sh site`, and `target/bin/site
  check`. Commit with subject **Extend glossary seals to cover claims
  and their lenses**.

Verify: The old vectors and the live glossary pass without any edit to
`site/glossary.toml` or `site/glossary-readings.md`. The new vector,
line mutation, unknown-ID, own-term, and rule cases pass.

#### Task 1.2: Switch destination sources and compose their surfaces

**Covers:** 2, 3

Files: `tools/site/src/{source,destination,check,render}.rs`,
`tools/site/tests/{check,render}.rs`, `tools/test/chord-site.sh`, and
any tracked entry files and `site/concept-gaps.toml` found by the
inventory below.

- [ ] **Cover each destination in fixtures**

  Begin with the existing `destination_metadata_*` and
  `home_cards_render_fallbacks_and_metadata_in_both_editions` fixtures.
  Replace metadata input with claims for a working, Hub, another domain,
  a station, a station without an account, and a quoted nested essay
  ID. Keep the old fields only as deliberate unknown-key cases.
  Test neither/one/both of `form` and `own`, sources with and without
  `url`, non-HTTPS URL, malformed or overlong text, aliases and case
  variants in place of canonical term names, duplicate references and
  duplicate stance/text pairs, own terms on `takes`, and a `takes`
  lens missing from its named sealed carriers. Check locally valid
  claim shapes on a pageless station with a malformed glossary or lens
  file. Keep a test of a source-only `takes` with a lens in that state.
  Assert `at = "2. Chapter Two"` is accepted on a valid print-only
  claim source. Include unknown keys on each new table and unknown or
  missing gap kinds. Update the kindless gap in
  `the_welcome_requires_resolvable_card_rows_after_its_two_rules`,
  the direct `destination::resolve()` fixture calls, and
  `the_welcome_offers_the_latest_working_then_three_earlier_songs`'s
  direct access to `entry.facts.summary`. Pin compact-only output for
  that fixture's unpopulated workings. Preserve the tests for song style,
  numbered braids, operation/heading agreement, and series and Wheel
  relationships.
- [ ] **Replace the source fields and type the gaps**

  In `source.rs`, add strict `Claim` and `ClaimSource` tables
  and `Stance` (`takes`, `extends`, `sets-aside`, `figures`).
  Use `text: String`, default-empty `terms` and `lenses`, optional
  `source`, `own: Option<bool>`, and `form: Option<bool>`.
  `ClaimSource` has `cite`, `at` and optional `url`. Replace
  the three fields with default-empty singular `claim: Vec<Claim>`
  on `Facts`, `PartFacts`, `Station`, and the essay companion's facts.
  Add required `GapKind` (`concept`, `lens`, `split`) to the
  existing `Gap`. Deduplicate gaps by `(kind, path, candidate)` and
  print the actual kind in the existing gap notice.
- [ ] **Validate and resolve the claims**

  In `destination.rs`, replace `Authored` and `descriptions()`
  with a claims resolver. For each claim validate shape and flags,
  even without a loaded glossary. Resolve terms by exact canonical name
  and compare identities by glossary anchor. Use the same lens lookup
  as the term check. Give the check the authored location and claim
  number in its errors. Apply this matrix to type-correct input.

  | Stance | Ground | Allowed flags and terms |
  | --- | --- | --- |
  | `takes` | At least one sourced term or a source | No flags. Lenses must appear on sealed claims of its named terms |
  | `extends` | `own = true` | Optional terms and source |
  | `sets-aside` | A term, source, or `own = true` | Any combination of those three |
  | `figures` | Exactly one of source, `own = true`, or `form = true` | Empty terms. `form` available only for workings |

  Reject explicit `false` on either flag. Use the existing destination
  prose validator for `text`. For `source.cite` and `source.at` use
  `check::plain`, refuse U+2028 and U+2029, and require NFC. These
  fields are literal citation coordinates, so a coordinate such as
  `2. Chapter Two` keeps its punctuation without Markdown parsing.
  Reuse the HTTPS validator for `url`. Check the subset for `takes`
  using only its named sealed terms, including when a source is also
  present. Refuse a lens on a source-only `takes` even when the
  glossary failed to load. General lens membership still applies to
  every stance.
- [ ] **Compute the projection**

  Retain each resolved claim in authored order on `Destination`,
  including its authored text, stance, resolved canonical terms, explicit
  lens IDs and source. Resolve unshown station claims before constructing
  addressable pages. Keep the page identity if a claim fails, so a
  gap can still resolve its path. Make `concepts()` deduplicate the terms of
  `takes` and `extends` by anchor in first-use order within the
  claims. Keep `lineages()` in `LINEAGES` order over those terms.
  Have `lenses()` return distinct IDs of `takes`, `extends` and
  `figures`, grouped by kind. Trigger `lineage_notice()` only
  when there is at least one concept and every authored term resolves,
  including terms outside the positive stances. Add all claim texts,
  including unshown station claims, to `check::texts()` as
  `Elsewhere`. Citation coordinates stay on the shape check.
- [ ] **Compose the public surfaces**

  Put lead selection and description composition in the projection.
  Select the first claim whose stance is anything other than `figures`.
  Accept a lead override at the composition boundary for a future
  caller. All current callers choose the ordinary lead. This is the
  punctuation rule, with an empty compact used when a domain card
  already shows the same theme.

  ```rust
  fn compose(compact: &str, lead: Option<&str>) -> String {
      match lead {
          None => compact.to_owned(),
          Some(lead) if compact.is_empty() => lead.to_owned(),
          Some(lead) if compact.ends_with(['.', '?', '"', '”', '\'', '’']) => {
              format!("{compact} {lead}")
          }
          Some(lead) => format!("{compact}. {lead}"),
      }
  }
  ```

  In `render.rs`, use one composed body paragraph for both card
  editions, and leave the italic theme in place. Keep the existing
  `home-card-summary` styling hook to preserve the HTML and stylesheet
  when the inputs have no claims. `home_touchstones()` takes figures
  in authored order, then concepts excluding the folded card title,
  with the existing cap and plain middots. Use the composed description
  in the non-working destination head and for every destination listing
  in `llms.txt`. Retain the entry head's `introduce()` and the
  latest-entry opening's own line. Keep all claim prose on the
  plain-text paths so that a glossary spelling generates no link.
- [ ] **Cover the rendered output**

  Add a figure before two substantive claims in the card fixture.
  Assert that the first substantive claim leads even when the second
  has a different stance, the figure heads the footing, title-matching
  concepts are skipped, and HTML and Markdown show the same text.
  Add a domain with the theme as compact and a domain with a separate
  line without a stop. Assert the theme appears once in its card and
  the lead is punctuated in its page description and `llms.txt`.
  Keep no-claim cases for all four kinds, and pin the entry's meta and
  opening. Extend the existing feed and glossary-link regression to
  compare full Atom items in order and the full link/locator list with
  and without those fixture claims.

  In `tools/test/chord-site.sh` remove the first entry's `images`
  line and append the following after its `[song]` table, after the
  entry's top-level keys have been emitted. The existing assertion in
  `tools/frames/test-site.mjs` still checks the long footing on the
  mixed-row working card.

  ```toml
  [[claim]]
  stance = "figures"
  form = true
  text = "Minute graduations around the outer rim and a narrow aperture beside the hour hand"
  ```

  Keep the live glossary and its lens file in that scratch fixture.
  Remove any copied live `site/concept-gaps.toml` beside the existing
  replacement of live tags and Wheel data. Its paths belong to the live
  tree, and the synthetic Wheel supplies its own destinations. The
  typed-gap fixture tests cover that queue.
- [ ] **Inventory and migrate the tracked data**

  Inventory **the current canonical main**, again at landing. Use
  parsed TOML to read exact top-level keys, with `git grep` as an edit
  cross-check. The command below uses read-only Python 3.11+ and takes
  the fetched base as an argument. Keep the inventory with the check
  evidence until the build sends it. Count the affected workings even
  where only one of the fields is present.

  ```sh
  python3 - "$(git rev-parse rad/main)" <<'PY'
  import json, subprocess, sys, tomllib

  base = sys.argv[1]
  paths = subprocess.check_output([
      "git", "ls-tree", "-r", "--name-only", "-z", base, "--", "entries/",
      "site/wheel/", "site/copy/philosophy.toml", "site/concept-gaps.toml",
  ]).decode().split("\0")
  keys = ("summary", "concepts", "images")

  def read(path):
      raw = subprocess.check_output(["git", "show", f"{base}:{path}"])
      return tomllib.loads(raw.decode())

  def old_fields(table):
      return {key: table[key] for key in keys if key in table}

  count = 0
  unexpected = []
  for path in sorted(paths):
      folder, _, name = path.rpartition("/")
      if folder.startswith("entries/") and folder.count("/") == 1 and name == "entry.toml":
          if removed := old_fields(read(path)):
              print(path, json.dumps(removed, ensure_ascii=False))
              count += 1
      elif path == "site/concept-gaps.toml":
          for n, gap in enumerate(read(path).get("gap", []), 1):
              if "kind" not in gap:
                  print(f"{path} gap {n}: {gap['path']} -> concept")
      elif folder == "site/wheel" and name.endswith(".toml") and name[:1].isdigit():
          domain = read(path)
          if old_fields(domain):
              unexpected.append(path)
          for n, wheel_set in enumerate(domain.get("set", []), 1):
              for m, station in enumerate(wheel_set.get("station", []), 1):
                  if old_fields(station):
                      unexpected.append(f"{path} set {n} station {m}")
      elif path == "site/copy/philosophy.toml":
          unexpected.extend(f"{path} {essay}" for essay, facts in read(path).items()
                            if old_fields(facts))
  print(f"{count} affected working(s)")
  if unexpected:
      sys.exit("Retired fields outside workings: " + ", ".join(unexpected))
  PY
  ```

  Delete the keys and their full values in place, keeping the rest of each
  file byte-for-byte. Add `kind = "concept"` to every kindless
  `[[gap]]` already on the base, preserving its `path` and
  `candidate`. Check the parsed before/after differences are exactly
  those edits. An old destination key on a station, domain, or essay is
  unexpected since population is held. Inspect the base and coordinate
  with its writer before proceeding if any appear. The patch authors
  zero claims, lenses, or glossary splits and sets no correction date.
- [ ] **Run the checks and commit**

  Run `cargo test -p site --test check`, `cargo test -p site
  --test render`, `sh tools/build-tool.sh site`, and
  `target/bin/site check`. Commit with subject **Resolve destination
  claims and compose what their cards say**.

Verify: Both suites pass, including the strict old-key rejection,
pageless station validation, before/after feed and link fixtures,
edition parity, description tests and typed gap cases. The running site
check accepts the staged data.

#### Task 1.3: Report lenses and their usage

**Covers:** 4

Files: `tools/site/src/{destination,check,main}.rs`,
`tools/site/tests/check.rs`, and `README.md`.

- [ ] **Exercise the specimen through the CLI**

  Turn the design's specimen into a temporary fixture with sealed
  terms, typed lenses, and four destinations. Compute and write the
  fixture seals and matching reading headings using the Task 1.1
  algorithm. Run the CLI from the fixture root using
  `env!("CARGO_BIN_EXE_site")`. Assert the `parting` report lists
  Separation, Tincture and Interval with their own stances and text, and
  omits Tryst. Assert that Interval's concepts omit Cupel, and Unison's
  lineages omit yoga. Add a `sets-aside` claim with a lens to prove
  it can appear in the report without incrementing its use count.
- [ ] **Print the join**

  Expose the checked lens vocabulary and term records to the report
  through `Checked` and reuse its destination projection. List lenses
  in byte ID order, terms in canonical name order, destinations in
  path order and each owner's matching claims in authored order. Use
  one heading with ID, kind, and line, then lines with term and text or
  destination path/title, stance and text. Refuse an absent ID with
  exit 1 and a diagnostic naming it. An empty vocabulary succeeds with
  no rows for an unfiltered report. Keep this CLI command read-only and
  add it to help and the README.
- [ ] **Calculate usage notices**

  Count distinct addressable destinations with each positive lens
  after resolution. Report counts below two. For high use, let
  `total` count the addressable destinations with any claim and
  `used` count those with that positive lens. Use
  `total >= 20 && used * 4 > total` and print the share
  (`used/total` and a percentage). Count source recurrence by
  `(cite, url)` across distinct destination paths, ignoring `at`.
  Add notices beside the existing operation, lineage, and typed-gap
  notices. Include zero, one, and two holders, 19 and 20 destinations,
  exactly 25% and above, repeated source in one versus two destinations,
  and a pageless station that changes none of those counts.
- [ ] **Run the checks and commit**

  Run `cargo test -p site --test check`, `sh tools/build-tool.sh
  site`, `target/bin/site check`, and `target/bin/site lenses`.
  Commit with subject **Show how checked claims meet on each lens**.

Verify: The specimen, unknown ID, filtering, and threshold boundary
tests pass. The live empty vocabulary has no lens rows and adds no
route. Valid notices leave `site check` at exit zero.

#### Task 1.4: Carry the claim contract through the circle and entry intake

**Covers:** 5

Files: `docs/{site,new-entry}.md`, `design/specimen/specimen.html`,
`craft/voice/voice.md`, `craft/glossary/glossary-pass/SKILL.md`,
`craft/docs/workflows.md`, the placement reference and its callers
listed below, and the four dated plan/spec amendments below.

- [ ] **Update the site reference and specimen**

  Document the four TOML paths, shared stance/ground and candidate
  rules, derived concepts and lineages, description, touchstone order,
  seal extension and CLI in `docs/site.md`. Update the home description,
  glossary and enrichment sections as well as Destination metadata.
  Change the specimen's illustrative card body and footing to exemplify
  the composition using fixture copy and the existing CSS hook. Keep
  claim text independent of preceding sentences and free of private
  source phrasing. The reference explains the one-off source's
  already-cited rule, first home on the sealed term, and the requirement
  to name a shared method term only when the destination develops it
  in particular. In `craft/voice/voice.md`, update the account of the
  check to include lens lines, claim texts, and gap candidates. Keep the
  voice clauses.
- [ ] **Update the placement reference**

  In `craft/skills/archetypal-invocation/references/placement.md`,
  update the opening, Read the graph, What earns a concept its place,
  Find the ground, Complete it, The file, and Bring it true later.
  Give the claim stances and typed candidates the place of the old
  concept list and its drafting cap. Read destination claim tables from
  each destination's file. At the lock and gathering replace the
  glossary name/lineage grep with the full term records, including
  `[[term.claim]]` tables and multiline lens lists. From the circle
  root use:

  ```sh
  (cd .agents/escapewheel.org && tail -v -n +1 -- site/glossary.toml site/lenses.toml)
  ```

  Keep terms with their reasons, candidates,
  negative boundaries, and the relevant lenses of each kept term at
  the lock. At the first gathering where the validated face and its
  rule check out, write the required `line` and optional
  `[[claim]]` and `[[candidate]]` records in `entry/placement.toml`.
  A candidate has `kind` and `name`. Put the intended lead first,
  draft substantive sentences with plain words before terms, and give
  figures as short noun phrases (aim for two to eight words). Draft
  only the claims the work supports (typically one to six) and up to
  three touchstones. Use the finished code, recording and shown prose,
  sealed terms, and the explicit mark of the Wheel's own assertion as
  the spec prescribes. The provenance fence covers Morphology, legacy
  cognitive instructions, and Field notes. Use canonical terms and
  existing lenses, with unresolved requests going to candidates.
  A later gathering, late song, or return to place that encounters the
  old file writes the complete claim shape from the grounding and
  finished forms, through the same review and save steps.
- [ ] **Revise the circle's callers**

  Update callers in `craft/skills/archetypal-{correspondences,invocation}/SKILL.md`,
  `craft/skills/{circle-opening,circle-closing}/SKILL.md`, and
  `craft/skills/archetypal-invocation/references/site_entry_standard.md`
  where the merged placement steps use the old shape. Keep the return
  and seal routes from the retired-instructions base and the existing
  path to placement. Update `craft/docs/workflows.md` in the same
  commit. Search the tracked craft for the old field trio and references
  to the former gathering trigger.
- [ ] **Carry claims through entry intake**

  In `docs/new-entry.md` step 2, point the file inspection to the
  claim shape. In steps 5–7, carry the line and claim records and use
  the fallback if placement is absent or invalid. Step 6 checks each
  `form = true` figure against the face or recording. The fallback
  follows the placement reference using the shown entry and its kept
  forms. Use the glossary pass before admitting a `takes` claim to the
  sealed entry. Carry an unread one as a quick revision. For resolved
  candidates, require exactly one eligible target for attachment.

  | Candidate | Eligible claim |
  | --- | --- |
  | `concept` | `takes`, `extends`, or `sets-aside` with empty terms that can legally take the term. An own term is eligible only on `extends` or `sets-aside`. |
  | `lens` | A `takes` claim whose named sealed term now carries it. |
  | `split` | A claim naming the family term, when replacing it with the member preserves claim validity. |

  Revalidate the resulting claim, including the lens subset when a
  split changes a `takes` claim's term. A changed `takes` text or
  terms needs a second reading, also in Correcting a published entry.
  Defer attachments with no unique eligible target to population's
  Attach step. Queue an unresolved candidate with kind and public
  destination path. Update the step 5 intake table, step 9
  verification and retirement, and step 10 report. Preserve the existing
  compare-before-retire handoff and show fallbacks, deferrals, and gaps.
- [ ] **Extend the glossary pass**

  In `craft/glossary/glossary-pass/SKILL.md`, extend the file
  shapes, seal instructions (with both fixed vectors), second-reader
  brief, reading record and report. Name every newly grounded lens with
  its report block. The term's reading heading remains
  `## Name (seal)`; record verdicts for each claim and its lenses
  under it. A claim addition or lens-line change calls for fresh
  verdicts on those claims and lenses, carrying definition verdicts
  only while the definition and sources are identical. In the pass's
  report, give a separate verdict for each `takes` sentence against
  the definitions, sealed claims, and any cited source. This covers
  workings at sealing and other destination kinds before their patch.
  Keep destination verdicts with the pass report. The readings file
  holds the sealed glossary terms. A changed published `takes` text
  or terms repeats that reading. Report contested lenses for the
  glossary's escalation path.

  For a family split move the member's forms to its own term and keep
  the family's name and anchor. A term added to ground a lens also goes
  through the ordinary source, reading, and seal checks. Both kinds
  of patch name affected pages from `sh tools/glossary-links.sh diff`
  against the prior rendering.
- [ ] **Record the dated amendments**

  Append dated amendments linked to ADR 0033 and the approved
  spec in
  `docs/superpowers/specs/2026-12-15-destination-metadata-schema-design.md`,
  `docs/superpowers/specs/2026-12-15-home-page-cards-design.md`,
  `docs/superpowers/specs/2026-12-16-working-placement-design.md`,
  and `docs/superpowers/plans/2026-12-16-working-placement.md`.
  Give the replacement contract and why the old fields leave.
  For working-placement's D1 and D2, keep the same observed gathering
  and end-to-end publication tests. If the check is still outstanding
  at this cutover and has no saved evidence from a qualifying working
  under the former contract, inspect the first qualifying working under
  the claim contract. Check its placement shape at gathering and compare
  the carried line and read/attached claims to the saved intake copy and
  the routine's report at publication. The routine's fallback does
  not prove uptake from the circle. Preserve the original decisions
  and any retirement amendments. Check
  that ADR 0029's Status still carries both working-placement and ADR
  0033 after rebasing.
- [ ] **Walk the craft and commit**

  Walk the merged placement fixtures with synthetic record values:
  initial face gathering, song later, return, valid placement uptake,
  invalid old-shape fallback, unique and ambiguous candidates and a
  missing term, and an unread `takes` held for revision. Include
  an own concept with a termless `takes`, a termless `extends`
  and a `figures` claim. Only the extension can take it. Include a
  formerly valid `takes` lens lost in a proposed split, which defers
  the invalid automatic attachment. Verify the
  checked TOML, stage, seals and findings. Keep private fixture material
  outside the patch. Run `python3 craft/bin/check`,
  `sh tools/test/test-adr-index.sh` and `target/bin/site check`.
  Commit with subject **Carry checked claims from the circle to the site**.

Verify: The walkthrough can place a working at face gathering with the
same handoff and a valid new file. The report demonstrates typed gaps,
the takes reading and the fallback. The three checks pass.

#### Task 1.5: Compare publication and land the cutover

**Covers:** 6

Files: the part's staged commits and its build evidence under
`docs/evidence/2026-12-16-metadata-emergence.md`.

- [ ] **Refresh the inventory**

  Fetch canonical main immediately before final verification and run
  Task 1.2's inventory on it. If main advanced, restack and carry every
  newly found entry and old gap into Task 1.2's mechanical edit commit
  so the first strict reader on the stack still passes. Keep the
  inventory's count and exact removed values for the Radicle patch
  description and build closing mail, and name the affected entries for
  metadata-population. Refresh the description if the landing count
  changes. Paste the UTF-8 inventory into the Radicle description with
  `rad patch edit` after the final revision is proposed. Read it back
  to verify that the values survived the transport. Verify that only
  intended field removals and gap kinds changed
  in the tracked destination data. Compare unchanged sources and
  fixtures for song styles, operations, seeds, tags, kept face bytes,
  `site/copy/door.md`, the page texts, and the Philosophy key/essay match.
- [ ] **Compare the two public renderings**

  Make two public renderings in scratch, using two clean source
  trees from the exact landing base and candidate. Use detached Git
  worktrees at the two recorded commits. Build each tree's own reader
  with `sh tools/build-tool.sh site`. Use the same pinned browser and
  assets for both. In each tree, from its root:

  ```sh
  (cd tools/frames && corepack pnpm install --frozen-lockfile)
  sh tools/build-tool.sh site
  flock /var/mnt/scratch/heavy-run.lock target/bin/site render --out "$render_out"
  target/bin/site links "$render_out" > "$links_out"
  ```

  Set distinct absolute output and link paths in the scratch directory.
  The old binary is needed because the new reader refuses an old key
  the base may still contain. Use publish-mode render to cover the
  generated share cards. Compare the output path sets and bytes with
  `diff -qr`, then compare changed text surfaces with `diff -u`.
  Compare link lists directly and the glossary locators, full Atom
  feeds, sitemap, share cards, redirects, and fragment data
  byte-for-byte. At zero affected entries every byte should agree.
  For each affected entry, its home HTML and Markdown card body and
  footing and its own line of `llms.txt` can change to compact-only.
  Account for the exact hunks by the inventory. The entry's page and
  twin are equal, since its head uses `introduce()`.

  If a changed card occurs on the home page, the search record at
  `/` includes that visible text. Look up both renditions of
  `assets/search.json` in their `.site-assets.json` manifests.
  Compare record order, paths, and every record except `/` byte for
  byte. In the home record allow only the text difference from the
  affected cards. Verify that only the corresponding search data and
  script asset addresses changed in the manifest. Compare the search
  script after substituting its resolved index address and confirm the
  same dependency change in `search/index.html` and the Search index
  link in `llms.txt`. Account for these content-addressed asset
  changes in the path-set comparison. With no changed home cards the
  search records and assets agree byte for byte.
- [ ] **Run the checks and commit the evidence**

  Run `flock /var/mnt/scratch/heavy-run.lock bin/check` and
  `python3 craft/bin/check`. Record the compared revisions, diff
  result, excluded-by-inventory card/listing hunks, fixture outcomes
  and check results in the evidence. Commit with subject **Record the
  metadata cutover verification**. Confirm the final head adds only
  that evidence to the tested tree, and recheck canonical main and
  the circle window before the fast-forward.
- [ ] **Deliver the reviewed patch**

  Take the final Radicle patch through the build's review and publish
  steps. Land once main still matches the compared base and the Mayor
  confirms the circle is closed.
  Read back the merge. Include the landing count and values in the
  build's closing mail. If the count is positive, ask the Mayor to
  arrange the next canonical-seed publication and confirm the affected
  cards and `llms.txt` lines there. At zero, close the build on the
  verified merge. Release metadata-population with the affected paths.

Verify: One patch on canonical main contains the tested reader,
writer, and mechanical cutover. The reviewed comparison accounts for
every published difference and both checks pass. The landing inventory
is in the patch description and build closing mail, and any required
publication is identified from the observed count.

## Outside review

Gemini 4 Neon (High) reviewed the plan on 2026-12-16. Both review
transcripts identify that model. The first review checked the design,
repository, and release order and returned five blocking findings.
The second reviewed the revised plan and passed it.

| Finding | Disposition |
| --- | --- |
| The browser fixture still wrote `images`. | Task 1.2 writes a fixture figure and retains the browser's footing assertion. The synthetic Wheel drops copied live gaps whose paths belong to the live collection. |
| A home card change also changes indexed home text and its content-addressed assets. | Task 1.5 accounts for those derived differences while pinning every destination's own search record. |
| The placement's glossary listing dropped term claims, and two passages still described the old contract. | Task 1.4 reads the glossary and lenses whole and revises the reference's opening and former concept rule. |
| Markdown validation would refuse numbered citation coordinates. | Task 1.2 gives coordinates a literal plain-line check and pins a numbered coordinate in the fixture. |
| Choosing a claim with empty terms could count a figure or attach an own term to `takes`. | Task 1.4 tests eligibility before counting targets and rechecks lens membership after a split. |

The plan also takes the review's recommendations on typed-gap fixtures
and notices, explicit resolver callers, a wider landing audit, restacking
the removals with the strict reader, source and link review in the
glossary pass, duplicate lens detection, diagnostics with malformed
inputs, and closing quotation marks. The second review confirmed that
derive retains the task instructions and that the deployment amendment
keeps the original circle and publication checks applicable.
