# Home Page Cards Implementation Plan

> **For agentic workers:** Use `superpowers:executing-plans` to work through this plan in the
> assigned hand. Track each step with its checkbox.

**Goal** Give visitors enough substance on each welcome card to recognize a route into the Wheel,
whether they came for music, horology, practice, mathematics, or the Wheel's structure.

**Architecture** Parse and resolve the welcome's rows once against the checked destination
projection. Shape each selected destination into the same set of card slots for the HTML and
Markdown renderers, including the automatic earlier workings. Keep the opening on its existing
publication-order and compact-description path.

**Tech stack** Rust, the site's existing Markdown renderer, unicode-normalization, UniCase, CSS
design tokens, native audio in JavaScript, and Playwright's pinned Chromium.

---

Slug: `home-page-cards`

**Spec:** `docs/superpowers/specs/2026-12-15-home-page-cards-design.md`

## Parts, in order

### Part 1: escapewheel.org, Render and deliver the welcome cards

This part delivers the checked row syntax, shared cards and twins, players and layout, specimens,
verification, and site reference. It concludes with publication and a check of both editions at
all three site addresses. Keep `site/copy/door.md` and the destination records as they come from the
dependency. Population and the operator's next curation pass have their own work.

| File | Responsibility |
| --- | --- |
| `tools/site/src/door.rs`, `tools/site/src/lib.rs`, `tools/site/src/check.rs` | Recognize the welcome's sections, validate row placement and destination identities, and hand the checked selection to rendering. |
| `tools/site/Cargo.toml`, `Cargo.lock` | Use the existing locked UniCase version directly for Unicode case folding. |
| `tools/site/src/render.rs` | Preserve the opening. Build and render one card shape for the earlier row and curated rows. Include the audio module when the page emits a player. |
| `site/songs.js`, `design/components/60-home.css` | Pause other players, give each card a readable measure, and preserve compact working cards on phones. |
| `tools/site/tests/common/mod.rs`, `tools/site/tests/check.rs`, `tools/site/tests/render.rs`, `tools/test/chord-site.sh`, `tools/frames/test-site.mjs` | Exercise actual source checking, HTML and Markdown output, and browser behavior with today's welcome and with fixture rows. |
| `design/specimen/specimen.html`, `design/README.md`, `docs/site.md` | Show the populated cards and explain how their appearance, syntax, and sources fit the welcome. |

**Requirements**

1. Begin on the merged destination projection and preserve the opening, editorial selection,
   links, search behavior, share cards, and existing publication order.
2. Recognize, resolve, and validate all six welcome row kinds through one parser.
3. Display each destination's effective description and available evidence in both editions.
4. Keep titles, dials, and native players usable at the designated sizes in light and dark themes.
5. Document and demonstrate the cards, and record what the current and populated welcome offer.
6. Review and merge the part and verify the resulting welcome on all three site addresses.

#### Task 1.1: Establish the baseline after destination metadata merges

**Covers:** 1

- [ ] Start from canonical `main` containing the merged `destination-metadata-schema` projection
  and reapply this spec and plan commit. Read
  `docs/superpowers/specs/2026-12-15-destination-metadata-schema-design.md` and the implementation
  that landed. The plan uses the projection's contract. Match its actual types and accessors before
  coding, including the distinction between station facts and addressable station pages. The
  contract is the amended plan at `25b38f86` on `destination-metadata`. A domain exposes `aspect:
  Option<String>` from `PartFacts::aspect()`. A station exposes `strand_position:
  Option<StrandPosition>` from the order of its set in its braid. If another projected fact is
  needed, raise the request with its use and reason before extending the projection.
- [ ] In this worktree before making product changes, run `cargo test -p site` and `bin/check` from
  the physical repository root. Prepare the pinned Node, Playwright, and media tools using
  `AGENTS.md`. On Babbie, take the heavy-run lock around the outer `bin/check` only when it runs
  Nix. Keep the results and renders in the change's scratch directory. The plan relies on a passing
  baseline or a recorded pre-existing failure diagnosed before comparing results.
- [ ] Build `target/bin/site` using `sh tools/build-tool.sh site`. Render the baseline with
  `target/bin/site render --out "$baseline"`, where `$baseline` is a new directory in the change's
  scratch. Keep `index.html`, `index.md`, `sitemap.xml`, `feed.xml`, `llms.txt`,
  `.site-assets.json`, the search records, and the paths and hashes of the share images. Record the
  `.latest` subtree and the face wells and canonical destinations rendered on `/`. Use this same
  source revision for the before comparison in Task 1.5.

Verify: The baseline `cargo test -p site` and `bin/check` results and rendered files are recorded.

#### Task 1.2: Resolve a welcome row once for checking and rendering

**Covers:** 1, 2

- [ ] Extend the existing welcome check in `tools/site/tests/check.rs` with fixtures using
  `common::site`, `common::entry`, and the merged Philosophy fixture helpers. Each case should
  supply valid sources for all unrelated records. For the check independent of Philosophy, take a
  passing station-only row and then break it and the Philosophy source in the same fixture. Assert
  that both diagnostics appear. Use `check::check` and the existing `has` helper instead of calling
  a private parser from an integration test. Add a positive case whose mixed row renders in
  original order in Task 1.3.

  | Input after the second rule, unless specified | Assertion |
  | --- | --- |
  | `{{cards: mix working:0-salt-and-void philosophy:magic-as-technique/meeting-the-integers domain:hub}}` with those three fixture destinations | Resolves in that order. The slash is part of the Philosophy ID. Use the actual manuscript ID or write that same child ID in both fixture sources. |
  | `{{cards: quarter east south west north}}`, `{{cards: domain hub east}}` | Both valid. |
  | `{{cards: mix quarter:east domain:east}}` | Resolves twice to the same domain and is refused. |
  | `{{cards: station 1 01}}` with a page at 1 | Resolves twice to the same station and is refused. The same destination in two different rows is valid. |
  | `{{cards: quarter hub}}`, `{{cards: mix quarter:hub}}` | Refused by the same Quarter rule. |
  | `{{cards: station 2}}` with station facts and no page at 2 | Refused as a missing destination. |
  | Empty token list, unknown row or item kind, `mix east`, `mix domain:`, or trailing text after `}}` | Refused with the door path and source line. |
  | `{{cards: philosophy a}} {{cards: philosophy b}}` on one line, with the Philosophy source invalid | Reports the row's syntax error as well as the Philosophy error. |
  | A directive before either rule, in a prose line, adjacent to prose without a blank line on either side, or two directives on consecutive lines | Refused with the door path and source line. A complete row at document end forms its own block. |
  | A row next to a whitespace-only blank line or in an otherwise equivalent CRLF document | Same recognition as LF with empty blank lines. |

  Run `cargo test -p site --test check the_welcome`. The new assertions should expose malformed
  placement, missing row kinds, duplicates, or the skipped check with invalid Philosophy.
- [ ] Move recognition into a crate-private `door` module. Model the syntax as `RowKind` (`Station`,
  `Quarter`, `Domain`, `Working`, `Philosophy`, `Mix`), a parsed row with the row kind and its
  ordered typed IDs, and a directory sequence of prose blocks and rows. Keep `source: String` in
  the checked welcome and use `Range<usize>` for greeting, intro, directory prose blocks, and
  directive spans. `Checked` can own the welcome alongside the projection without self-borrows or
  duplicate prose. Preserve the source's ordinary blank lines and any later thematic rules.

  Adapt the following token and identity mapping to the landed `DestinationId`.

  ```text
  station token       => Station(token.parse::<u32>()?)
  quarter token       => Quarter(token), with hub refused before lookup
  domain token        => Quarter(token), including hub
  working token       => Working(token)
  philosophy token    => Philosophy(token)
  mix kind:id         => split_once(':'), then use the five single-kind rules
  ```

  Walk `copy.split_inclusive('\n')` once with adjacent-line lookahead, retaining byte offsets and
  1-based line numbers. Recognize the first two standalone `---` separators only when there is an
  actual blank line on each side. A rule on the first line stays in the opening copy. A blank line
  is a line whose trimmed text is empty. Detect the `{{cards:` marker anywhere on a line. Require
  the directory section, a standalone directive ending in `}}`, blank neighbors (a document boundary
  closes a directive block), a valid kind, and at least one valid token. After removing the outer
  delimiters, reject another `{{` or `}}` before looking up any ID. Accumulate syntax errors alongside
  the recognized rows. Keep `quarter` as a row kind for layout, while its IDs
  share domain identity. A mixed row cannot contain another `mix`.
- [ ] Check each parsed ID against the destination projection and use `BTreeSet<DestinationId>` for
  duplicates within each row. Preserve the vector's order. Validate syntax even when a destination
  source fails. Resolve station, working and domain IDs from the available records even when
  Philosophy fails to load; leave Philosophy lookup to its source diagnostic in that case. Use the
  projection's partial result if available. If the merged checker requires a valid Philosophy source
  to construct it, let its existing resolver accept a missing Philosophy input for diagnostics and
  build the other records through that same resolver. In that case, defer Philosophy gap path
  lookups in `site/concept-gaps.toml` to the Philosophy source error as well. Continue checking gap
  record shape and duplicates and resolving paths of available kinds. Cover the combined failure
  with a valid Philosophy gap, a broken Philosophy source, and an invalid station row. Assert the
  latter two errors without a false missing-gap-destination error. A checked welcome is returned
  only when source
  checking succeeds. Remove the former `door_blocks`, `door_row`, and `check_door_cards` scan paths
  and have `door` and the directory renderer consume the checked welcome and its IDs. Keep the
  existing no-copy fallback and the existing source check for a link to `/wheel/`.
- [ ] In `check::texts`, use the same syntax recognizer to exclude only recognized directive spans
  from the voice input. Preserve the original Markdown separators and report malformed directives
  through source checking. In `render.rs` retain the home share hook's heading and first-paragraph
  rules by feeding `hook` the checked welcome's original copy with the existing Philosophy fragment
  rewrite. Apply that same rewrite to each prose slice in both editions. Consume checked rows
  directly, so the rewrite cannot alter their tokens. Keep
  `the_home_card_carries_the_doors_heading_or_first_paragraph` and add a welcome fixture with an old
  `/philosophy/#meeting-the-integers` link adjacent to a row. Its HTML and Markdown targets should
  still point to the chapter's address in the respective edition.
- [ ] Run `cargo test -p site --test check the_welcome`, `cargo test -p site --test render
  the_welcome`, and `cargo test -p site`. The first includes the new grammar and identity cases. The
  latter two keep the existing welcome's content and selection working at this intermediate commit.
  Commit as “Resolve welcome card rows through one checked parser”.

Verify: Both `the_welcome` test filters and `cargo test -p site` pass.

#### Task 1.3: Render the same card slots in both editions

**Covers:** 1, 3

- [ ] Add `home_cards_render_fallbacks_and_metadata_in_both_editions` in
  `tools/site/tests/render.rs`. Build on `songful` and the projection's fixture helpers. Render an
  unchanged welcome against the real tree and a mixed welcome against test records. In the fixture
  select the song working both as latest and in a curated row, include a silent working, a braided
  station and a station outside a braid, the Hub, a Quarter, a top-level essay, and a child of an
  essay. Write `summary`, `images`, and `concepts` before the `[song]` table in the fixture's
  `entry.toml`. `common::fact` appends to the file, so use insertions ahead of `[song]` when
  starting with `songful`. Write `style` inside `[song]`. Arrange a station with more than three
  published faces, or use the existing chord fixture and assert all of a larger synthetic list in a
  focused formatter test. Run `cargo test -p site --test render home_cards` and expect the
  card-slot assertions to fail against the old rendering.

  | Read from the same fixture in HTML and rendered Markdown | Expected |
  | --- | --- |
  | Absent authored descriptions and relationships | The effective summary falls back by kind. Absent kickers, footings, player lines, and repeat-theme summaries leave no empty element, empty rule, or dangling separator. |
  | Metadata added to the same song working | Its card changes in both editions. Its `.latest` description, player invitation, date, and selection retain the compact opening. |
  | A title `Samāna` with canonical concept `SAMANA`, two images, and two other concepts | Two images in supplied order and the first other concept fill the three slots. With no images, canonical concepts fill up to three slots in order. Cover composed and decomposed marks and the case-folding pair `STRASSE` and `Straße` in the formatter test. |
  | A braided station with a long strand heading and four faces | Number and authored heading, then every face in casting order. An uncast station with a page omits the faces line. An unbraided set's heading stays out of the card. |
  | A Quarter whose effective summary is its theme, then one with a distinct summary | Each has one italic theme. Only the second has a separate summary. All seeds precede its touchstones. A seedless domain reports station and published-face counts, including a zero where applicable. |
  | Essay parent with six child pages, target second in manuscript order | `Essay · 6 pages` on the parent and `Magic as technique · 2 of 6` on the child. Also cover `Essay` alone. |
  | Stationed workings and an apart working | Braided and unbraided share `№ <seq> <Station>` with clearing or charging in words for the braided working. The apart working has no structural kicker in a single-kind row. Select the two Viriya numbers by identity. |
  | A mixed row and an ordinary row | Same anatomy in each. Add `Station` or `Working` in a mixed kicker so the numbered label is disambiguated. Use `Working` alone for an apart working in a mixed row. Domain labels and `Essay` identify their kinds already. Prefix a mixed Philosophy child's locator with `Philosophy`. Preserve authored row order. |
  | Escaping and accessibility | One keyboard and screen-reader destination link per card. The working dial reuses `small_linked`, with `tabindex="-1"` and `aria-hidden="true"`. Touchstones have no links, and Markdown punctuation and HTML characters stay literal. The song's Markdown link points to its MP3 and carries its title and style. |

- [ ] Define a local shape in `render.rs` for the text each edition shares, backed by the named
  destination and its checked facts. Build these values once per card. Keep markup generation at
  each output sink. The shared boundary can use the following Rust types.

  ```rust
  struct HomeCard<'a> {
      title: &'a str,
      path: &'a str,
      kicker: Option<String>,
      breath_class: Option<&'static str>,
      theme: Option<&'a str>,
      summary: Option<&'a str>,
      footing: Vec<String>,
      song: Option<HomeCardSong<'a>>,
  }

  struct HomeCardSong<'a> {
      title: &'a str,
      style: Option<&'a str>,
      audio_path: String,
  }
  ```

  Read titles, paths, effective summaries, labels, counts, and relationships from the projection.
  Use the existing kept-entry lookup by slug for a working's live dial, and render it through
  `small_linked` in HTML when a kept face is available. Keep the opening's existing
  `publication_order` choice, `time`, compact line, and invitation and player. From the remaining
  iterator take the next three entries with songs and send their working IDs to the same card
  function as curated cards. The curator may repeat one of these workings in another row.
- [ ] Form each card from the kind-specific facts. For a station, join `№ <seq>` with its authored
  strand heading when braided and join the published face titles with commas in projected casting
  order. For a working, use its projected station as the source of the kicker. On both a station
  card and a stationed working card, take `breath_class` from the station's `strand_position`.
  Map `StrandPosition::First` to `SIDES[0]` and `StrandPosition::Second` to `SIDES[1]`. Call `breath()`
  when the card's text carries the matching `Clearing` or `Charging` in both editions. The station's
  authored heading supplies the words, and the working's kicker adds them after `№ <seq> <Station>`.
  An absent strand position leaves the mark out and gives a stationed working its number and
  station name. For domains,
  join the projected label and `aspect.as_deref()` when present. An unpopulated or partially
  populated aspect leaves only the supplied words. Compare the effective summary with the theme and
  emit a distinct summary only. Join all seed names with middots or report the two counts with singular and plural
  determined separately. Use the projection's manuscript order and parent relationship for
  Philosophy. If the projection carries indices but no sibling count, filter its ordered Philosophy
  records by that immediate parent and derive the 1-based position in that filtered order. Apply the
  same child relation to an essay's child count.
- [ ] Assemble touchstones in authored order, after domain seeds or counts but before the station's
  face list. Use the glossary terms' canonical names and fold only for equality with the card title.
  Use `unicode-normalization` to remove diacritics and declare `unicase = "2.10.0"` in
  `tools/site/Cargo.toml` to reuse the version already locked by pulldown-cmark. Fold the displayed
  title once for comparison.

  ```rust
  use unicase::UniCase;
  use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

  fn folded_name(text: &str) -> String {
      let unmarked: String = text.nfd().filter(|&ch| !is_combining_mark(ch)).collect();
      UniCase::unicode(unmarked).to_folded_case()
  }
  ```

  Take up to three from `images.iter()` followed by the resolved concept names that differ from the
  folded title. Display the original strings, joined with ` · `. Term comparison here has no part in
  glossary matching or first-use links.
- [ ] Emit `<ul class="card-row workings">` for the automatic earlier row and
  `<ul class="card-row {kind}-cards">` for curated rows. The second class preserves the row kind
  for the browser checks and Quarter grid. Write the HTML list item with `home-card` and
  `home-card--working` for a working, optional
  `home-card-kicker`, a linked `<h3>`, an optional italic `home-card-theme`, an optional
  `home-card-summary`, and `home-card-footing` only when it holds evidence. In a working card, put
  the kicker, title, and optional summary together in `home-card-copy` beside the dial. A song's visible label
  goes directly before its native `<audio controls preload="none">`. Escape each authored field and
  URL with the existing HTML helpers. Keep title pseudoelements clear of the dial and player hit areas. For Markdown, place the kicker before the linked title, then
  the theme in `*` delimiters where present, the effective summary, the footing lines, and the
  optional song link. Use a list item with continuation lines indented two spaces and hard breaks
  only between present lines. Reuse `door_text` and `door_line` and the existing twin link
  conversion. Link the song with the current `Play` wording
  and projected title/style, pointing to the same playable MP3. Exercise a no-song card with no
  footing and a song card with no touchstones so the title or song can close the item cleanly.
- [ ] Update the shape-dependent assertions in `tools/site/tests/render.rs`, including the
  dependency's `destination_metadata_drives_descriptions_and_listings` if it still expects compact
  text for every welcome card. In `the_door_can_lead_with_a_silent_face_and_one_earlier_song`, match the new
  `card-row workings` class list and preserve the check that the latest entry is silent and the
  previous song renders. In `a_station_account_keeps_the_ledger_bookmark_and_links_its_workings`,
  check that the station card's linked heading and summary `# A window opens.` render as text in
  HTML and Markdown. Keep the station, sibling, and bookmark checks. In `the_welcome_offers_the_latest_working_then_three_earlier_songs`,
  keep the Atom order, opening date/line, song paths, live-well count, feed links and home
  share-card assertions. Check Quarter aspects as kicker text, and check the title and description
  independently in the parsed search record for `/`. The page's visible card words continue into the
  existing index through `text_of()` and ordinary markup. Keep `site/search.js`, `text_of()`,
  share-image generation, and glossary accounting untouched.
- [ ] Run `cargo test -p site --test render home_cards`, `cargo test -p site --test render
  the_door_can_lead_with_a_silent_face_and_one_earlier_song`, and `cargo test -p site`. The
  populated and empty fixtures, Markdown escaping, and current welcome should pass. Commit as
  “Render welcome cards from destination metadata in both editions”.

Verify: `home_cards`, the silent-opening regression, and `cargo test -p site` pass.

#### Task 1.4: Set the card layout and connect every player

**Covers:** 4

- [ ] Add `home_cards_load_the_player_module_for_each_possible_source` in
  `tools/site/tests/render.rs`. Exercise an opening player alone, a silent newest working with an
  earlier player, the only song appearing in the opening and again in a curated card with no
  earlier row, and a welcome with no songs. Assert exactly one module reference on each page with
  audio and zero on the last page. For the curated case, assert the curated card's own player,
  `preload="none"`, an accessible song label, and the same MP3 path in Markdown. Run `cargo test -p
  site --test render home_cards` and expect the opening-only case to expose the old script
  condition.
- [ ] Carry a boolean from the opening and the shared card renderer indicating whether either
  emitted audio. Append the module once at the end of the welcome whenever either did. Change the
  selector in `site/songs.js` so all players on the page join the existing play/pause handler:

  ```js
  const songs = document.querySelectorAll("main audio");
  ```

  Keep normal browser controls and the existing handler that pauses the other players at their
  current positions. Emit a descriptive visible song label above every card player, including the
  style only when present. Keep the opening player markup as it is.
- [ ] Update `60-home.css` around the existing `.home-rows` and `.workings` rules. Retain the
  opening's `.door`, `.door-copy`, and `.latest` rules.  Use standalone component rules for `.card-row` and its card children so the specimen takes the
  same layout. Retain the prose-list rules, including the phone grid, under `.home-rows ul:not(.card-row)`
  and `.home-rows li:not(.home-card)`, and keep the first and last paragraph styling for the Atom
  links. Remove the obsolete 900 px Quarter breakpoint. Give every
  `.card-row` a three-column grid with `minmax(0, 1fr)` above 720 px, and give rows of two cards and
  Quarter rows two columns there. Use the row's children to identify a row of two. Use a single column at 720 px and below. Set grid items to
  start so a longer card does not leave empty space in shorter ones. Use the existing raised
  surface,  readable body serif, accent link, tracked uppercase mono for the kicker, italic theme, and quiet
  mono footing. Set `.home-card .breath.a` to a transparent background so its open circle shows the
  raised surface through it. Apply the hairline border only to a present footing. Use the contrast
  pairs for ink, quiet ink and accent on raised in `design/contrast.json`. Allow long text to wrap
  and players to shrink with their column.

  ```css
  .card-row {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    align-items: start;
  }
  .card-row:has(> .home-card:nth-child(2):last-child),
  .card-row.quarter-cards {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
  @media (max-width: 720px) {
    .card-row,
    .card-row:has(> .home-card:nth-child(2):last-child),
    .card-row.quarter-cards {
      grid-template-columns: minmax(0, 1fr);
    }
  }
  ```

  Give working cards their compact two-column interior on phones. Put the dial and a
  `home-card-copy` wrapper in columns one and two of the first grid row. The wrapper keeps the
  kicker, title, and optional summary together regardless of how many lines are present. Put the
  footing and song footer across `1 / -1`. Without a dial, let the copy span both columns. Use the
  existing small well rules as the starting dimensions. Apply the working-card layout in a mixed row too. Keep each destination title
  and native Play button independently reachable, and preserve the visible focus outline. Use the
  populated browser fixture to check dial sizes and alignment at each breakpoint.
- [ ] Add fixture-only welcome rows to `tools/test/chord-site.sh`, which `bin/check` already renders
  into `target/check-chord`. Give it the two rules and a mixed row with the song working
  `0-salt-and-void`, the Hub, and  a Philosophy page. Append its heading and body after the fixture's existing opening figure in
  `site/copy/philosophy.md` and write only the corresponding table to `site/copy/philosophy.toml`.
  These two sources must have the same set of essay IDs. Add a working row with the song working and the silent
  `0-panthera` to exercise a two-card row and separate players in different rows. Give the fixture's
  single song working the latest publication date in the browser fixture, so the production renderer
  emits no earlier row. Add a long authored image to that working. Give station 3 a caption and
  account in the browser fixture, select it in a separate `station` row, and use its existing
  `Charging, by the five vāyus` heading to exercise a longer kicker. Preserve  the existing chord layout assertions. On each fixture page in Playwright, install the same
  `p.route("**/audio/*.mp3", ...)` fulfillment used on `target/check-a`, serving
  `tools/test/song/silence.mp3` as `audio/mpeg` before navigating to the welcome.
- [ ] Extend the welcome block of `tools/frames/test-site.mjs`. On `target/check-a`, keep the check
  for the latest Play control being in view and pause from the opening into the earlier row. Change
  the Quarter expectation at 1280 px from four columns to two and keep the tablet and phone checks.
  On `target/check-chord`, assert `.workings` is absent, `.latest audio`, `.mix-cards audio`, and
  the other curated player exist, and each player starts paused with controls. Use the existing
  native click pattern (`click({ position: { x: 19, y: 27 } })`, after muting) and `waitForFunction`
  to prove that moving among those players pauses the preceding one. For each light and dark scheme,
  exercise 360 px, 390 px, and portrait tablet. Check that long headings and touchstones fit and
  that card and player widths stay within the viewport. At wide width check that a two-card row has
  two columns and a three-card row has three. Include a keyboard visit to a working card's
  destination title and verify its dial does not add a tab stop.
- [ ] Run `cargo test -p site --test render home_cards` and `bin/check` (including the contrast,
  real Chromium, and deterministic render checks). Commit as “Lay out welcome cards and pause across
  their players”.

Verify: `home_cards` and `bin/check` pass, including the responsive and playback checks.

#### Task 1.5: Show and read the cards, and verify the site around them

**Covers:** 1, 5

- [ ] Add working, station, domain, and Philosophy specimens and a mixed row to
  `design/specimen/specimen.html` using the emitted card classes and real site tokens. Use
  realistic examples from the design, including a working with both touchstones and a song label, a
  station with a long strand heading and several sibling faces, a domain whose seeds are all shown,
  and a child Philosophy page with its series locator. Include a working dial using the specimen's
  existing face markup pattern. Keep text for this exercise in the specimen and in fixture data.
  Extend the `/design/` checks in `tools/frames/test-site.mjs` so each specimen kind and the mixed
  row fit both phone and wide profiles. Update `design/README.md` beside the specimen and component
  descriptions. Update `docs/site.md#the-home-page-and-its-door` to document the two editions, the
  automatic selection, the six directive kinds and their tokens, destination identity checks,
  fallbacks and card evidence, and the shared player behavior. Keep the standing dated decisions
  beside the guidance they govern. Follow ADR 0001 if the implementation encounters a new
  architectural decision.
- [ ] Run `bin/check` with the specimen and documentation present. Render to a fresh `$after`
  directory under the change's scratch using `target/bin/site render --out "$after"`. Use `cmp
  "$baseline/feed.xml" "$after/feed.xml"` and compare the sitemap and both editions' file paths.
  Compare share-image bytes and paths, `llms.txt`, and parsed search records using
  `.site-assets.json` to find the content-addressed index. Expect new card words in the home record
  and the same text and paths for other search records. Compare the opening DOM and its Markdown
  text and links, the feed links before the rows and at the foot, the rows' destination order, and
  the `Take one along` section. Compare station sibling order and entry and Philosophy routes.
  Review visible differences against the approved card design.
- [ ] Count the live wells and compare their load behavior before and after at the unchanged
  welcome. When the count or load behavior changes, serve before and after on comparable previews
  and run `node tools/frames/measure-faces.mjs "$before_url" phone` and `node
  tools/frames/measure-faces.mjs "$after_url" phone`, then both with `wide`, as [the site
  reference](../../site.md#how-soon-the-faces-draw) describes. Also exercise the populated
  mixed-row fixture with live dials. Record the count and, where run, the per-face measurements
  with the change evidence.
- [ ] Read the rendered welcome in both editions using today's selection and fallback text. Read
  the populated specimen and its mixed row in the preview. For each visitor interest, record the
  concrete invitation visible before opening a link, on each of those two surfaces. Look for song
  title or style for music, dial evidence for horology, a procedure or strand heading for practice,
  Interval's cycles or the integer essay for mathematics, and the station siblings or domain and
  seeds for structure. If that invitation depends on a later metadata or curation pass, state
  precisely what a visitor can see today and which destination or row could supply the missing
  evidence. Read the assembled cards against `craft/voice/voice.md` and
  `craft/voice/voice-passages.md`. Keep the findings in the change's account without introducing
  new public destination text. Commit as “Show and document the welcome card specimens”.

Verify: `bin/check` passes, the preserved surfaces agree with baseline, and the change account holds the editorial and performance evidence.

#### Task 1.6: Review, merge, publish and check the served welcome

**Covers:** 6

- [ ] Read the Radicle and shipping skills and open the part's patch to `main`. Review the whole
  diff read-only with a model of another family, including the plan, populated and empty fixtures,
  card identity and parity, homepage search, the editorial reading, and `bin/check` evidence.
  Confirm the model family from the actual run record. Resolve findings and verify the final
  revision. Confirm the result on canonical `main` after merging.
- [ ] From the seed's canonical `main`, follow [the publication
  procedure](../../site.md#publishing) and run `target/bin/site publish`. Check that the
  publication corresponds to the merged commit. Fetch `/` and `/index.md` on
  `https://www.escapewheel.org`, `https://escapewheel.org`, and `https://escapewheel.weforge.page`,
  following redirects. Check the effective URL and success for each fetch, the current welcome's
  curated station, Quarter, and Philosophy rows including a station's siblings and a Quarter's
  theme and seeds, and the featured working and earlier rows in both editions. On the HTML welcome
  check the player module, one working's accessible title link and live face, and the served CSS,
  audio, and share-image references. Record the publication commit, the six fetch results, and the
  editorial reading in the outcome before passing the new curation choices to the operator through
  the liaison.

Verify: The reviewed revision is on canonical `main`, and both editions serve the expected welcome at all three addresses.
