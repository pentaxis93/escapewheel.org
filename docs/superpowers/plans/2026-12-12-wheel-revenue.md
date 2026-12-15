# Implementation plan for White in the Kiln and The First Turn

> **For agentic workers:** Use `superpowers:executing-plans` or
> `superpowers:subagent-driven-development` within the assigned task.
> Read the order and build rules first. Track the checkboxes in the
> task record.

**Goal:** A visitor can hear White in the Kiln for free and buy a guide
and a seven-song album for US$0.93 once.

**Architecture:** Keep the existing Calx player. A Rust release tool
assembles a checked ZIP outside the website. One link on Approaches
opens the merchant's checkout. The merchant delivers the file and
handles purchase recovery.

**Tech Stack:** Rust 1.98.1, Cargo, the existing `site` library,
`zip` with stored files, Git, the repository's Chromium tests, and
Polar hosted checkout with File Downloads. See weforge-commons
[ADR 0014](https://weforge.build/nodes/seed.weforge.build/rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY/tree/docs/adr/0014-weforge-writes-its-programs-in-rust.md)
and [ADR 0002](../../adr/0002-machinery-built-for-escapewheel-org-is-written-in-rust.md).

---

December 12, 2026. Slug: `wheel-revenue`. Home: escapewheel.org.

**Spec:** `docs/superpowers/specs/2026-12-12-wheel-revenue-design.md`

## Order and time to the first sale

The [design](../specs/2026-12-12-wheel-revenue-design.md) records why
the operator narrowed this change on December 12. The free song is
already live. Prove the existing route in D1. Build the offline kit
tool in one ordered chain. The site needs no new player. There is no
second repository to prepare. The later guided practice has its own
design.

Allow **one to two working days** for one developer and prompt review
of the three build tasks. Budget half a day for selection and the
fixture, half to one day for the archive and real command, and up to
half a day for release instructions and the final checks. The main
uncertainty is verifying that the downloaded archive still delivers
exactly the reviewed guide and recordings, including after a file
correction.

Allow a further half to one working day for assembly, listening, the
merchant proof, and opening if the inputs are ready and the checks
pass. Guide preparation and the sandbox exercise with invented files
can proceed in parallel with the build. There is no estimate for
the operator's reading of the guide, account verification, or merchant
review. A sale requires all three. No build task needs them. Publication
`f506141e` supplies the last entry for D4. Verify the served files again
at release.

The operator named the kit **The First Turn** on December 15 and will
supply its listener's guide as HTML. Generate PDF and text from the same
committed HTML and fonts. Both replace the text guide in the staged
ZIP. Assemble and verify `The First Turn.zip` with the
finished pair, then replace the download while the Polar product is
still a draft. Use the name on the product, its download benefit, and
the Approaches link. See the [design decision](../specs/2026-12-12-wheel-revenue-design.md#decisions-of-december-15-2026).

| Work | Earliest start | Result |
| --- | --- | --- |
| D1 | Existing Calx publication | Evidence of a free listen |
| 1.1–1.3 | Approved plan | Checked, documented tool on main, no sales link |
| D2 | Approved design | Guide shown, corrections incorporated, release text held privately |
| D3 | Account available | Sandbox proof with invented files, terms and eligibility checked |
| D4 | 1.3, D2, D3, and all seven entries live | Verified final archive and merchant delivery, public route still closed |
| D5 | D1 and D4 | Live offer and checked public route |

## Build rules

Use the repository root unless a path says otherwise. Read the spec's
song and kit table, merchant checks, and release conditions for every
task. Write a failing case first, observe the stated failure, then
implement just enough to pass. Repeat for each refusal. Use the actual
library and command in temporary directories. Test offline. Run the
task's Verify checks and review each commit independently. Use the
task title as the imperative subject.

Keep the guide, production audio, release archive, seller details,
customer records, receipts, merchant bodies, credentials, private
hosts, and work-store identifiers out of the repository, fixtures,
and public evidence. Use the committed silence fixture and invented
guide text. Do not copy private working materials. No build task
changes an entry, home page, public invitation, or live product.

## Parts

### Part 1: escapewheel.org, assemble and verify the starter kit

Deliver a standalone Rust tool, tests, and a release procedure in
escapewheel.org. The tool takes the seven chosen second castings in
station order, checks the audio against their entries, adds the guide
and playlist, and verifies a repeatable ZIP before handing it to the
seller. Done when the three commits are merged on main, `bin/check`
passes, and the offline command proves the complete kit with invented
inputs. Public activation and all merchant actions belong to deploy.

**Requirements**

1. Keep the song on Calx, the other entry songs, their links and enclosures, the home page, and self-hosting free and unchanged.
2. Select exactly the seven second castings and songs in the design. Fail closed on missing, reordered, wrong, or duplicate material.
3. Preserve the checked bare MP3 bytes. Package the reviewed guide and a relative playlist with the seven numbered tracks.
4. Verify the archive before release. Make two identical inputs produce identical bytes and keep the last good output safe on failure.
5. Keep private inputs and distribution outside the public tree. Document guide review, the fixed-price sale, and the merchant, recovery, withdrawal, and verification procedures.

#### Task 1.1: Check the seven second castings and their recordings

**Covers:** 1, 2, 3, 5

Add `tools/starter-kit/Cargo.toml`, `src/lib.rs`, `src/album.rs`,
`tests/common/mod.rs`, and `tests/album.rs` under that package. Add
the member in the root `Cargo.toml` and update `Cargo.lock`. Depend
on `site` by path and use the workspace `tempfile` for tests.
Keep the dependency one way. The site and its publication do not
depend on the kit.

- [ ] Make a temporary `entries/` with minimal `entry.toml` files
  matching the design table and an unrelated casting at one station.
  The first 182 bytes of `tools/test/song/silence.mp3` form an
  `Info` frame. Assert the remaining frames pass `site::song::examine`
  and repeat just those frames one through seven times. Check each
  finished clip too.
  Derive the hash and size for each. Put only `<sha256>.mp3` in the
  temporary audio directory. The fixture supplies Interval locally.
- [ ] Expose `album::load(root, audio)` returning seven checked tracks
  or an error. Start with a loader that uses only station number.
  Leave an unrelated recording at station 2 and remove Calx.
  Run `cargo test -p starter-kit --test album` and observe that the
  wrong recording can slip in.

```rust
let f = fixture();
let tracks = album::load(&f.root, &f.audio).unwrap();
std::fs::remove_dir_all(f.root.join("entries/2-calx")).unwrap();
assert!(album::load(&f.root, &f.audio).is_err());
assert_eq!(tracks[2].title, "White in the Kiln");
assert_eq!(tracks[6].title, "Clear Across the Room");
```

- [ ] Resolve slugs against `site::source::entries` in the supplied
  root. Reject entry errors. Use a constant seven-row table with the
  exact slugs `0-isobar`, `1-marrow`, `2-calx`, `3-diastole`,
  `4-lamina`, `5-efflux`, and `6-interval`. Check the station,
  casting name, and song title against the design in that order.
  Never infer a casting from a date or position. D4 checks these
  slugs against the actual publication and station assignments with
  the whole site's checks.
- [ ] Require distinct hashes and canonical lowercase SHA-256 text
  before constructing paths. Reject directories, symlinks, missing
  or oversized files, and reads past `site::song::CEILING`. Compare length and
  `site::source::sha256`, then call `site::song::examine`. Return
  the checked bytes so a later swap cannot alter the archive.
- [ ] Cover a missing entry, a later casting left out, swapped
  stations, malformed metadata, wrong name or title, a missing song,
  duplicate hashes, an invalid hash path, and truncation. Recompute
  the entry hash for a deliberately damaged clip to exercise the
  frame check. Identify a bad track by position and public slug
  without echoing private paths or file contents. Test the seven
  rows against the actual checked entries without downloading audio.

Verify: `cargo test -p starter-kit --test album` and
`cargo clippy -p starter-kit --all-targets -- -D warnings` pass.
Run `cargo test -p site --test song_command`. The real site still
checks without kit inputs.

#### Task 1.2: Assemble and verify a reproducible starter kit archive

**Covers:** 2, 3, 4, 5

In `tools/starter-kit/` add `src/archive.rs`, `src/main.rs`,
`tests/archive.rs`, and `tests/command.rs`. Extend `src/lib.rs`,
`tests/common/mod.rs`, the package manifest, and root lockfile.
Use `zip` 9.9.0 with default features disabled and `tempfile` as a
normal dependency. Add the tool to the usage comment in
`tools/build-tool.sh`. Keep its existing build and fetch behavior.

- [ ] Write the extraction test first. Supply a short invented guide
  and the seven clips from 1.1. A writer that adds only tracks
  must fail the member count. Extend the test to compare every
  filename, byte, order, and playlist line on extraction.

```rust
let mut kit = zip::ZipArchive::new(std::io::Cursor::new(&bytes)).unwrap();
assert_eq!(kit.len(), 9);
assert_eq!(kit.by_index(0).unwrap().name(), "Guide.txt");
assert_eq!(kit.by_index(1).unwrap().name(), "Album.m3u8");
assert_eq!(kit.by_index(4).unwrap().name(), "03 White in the Kiln.mp3");
assert_eq!(kit.by_index(8).unwrap().name(), "07 Clear Across the Room.mp3");
```

- [ ] Require a nonempty regular UTF-8 guide with no NUL or control
  characters other than line breaks and tabs. Preserve its bytes.
  Bound the short guide at 64 KiB, including when reading. Refuse
  oversize or linked inputs.
  The release checks authorship, accuracy, credits, and review.
- [ ] Write the guide and playlist first, then tracks 01 through
  07. Use names from the table only. The UTF-8 playlist contains
  each exact relative MP3 name on one line ending in LF. Use
  `zip::ZipWriter` with these options and no comments or extra
  paths. Finish and flush before checking the result.

```rust
let options = zip::write::SimpleFileOptions::default()
    .compression_method(zip::CompressionMethod::Stored)
    .last_modified_time(zip::DateTime::DEFAULT)
    .unix_permissions(0o644);
```

- [ ] Reopen the result with `zip::ZipArchive`, read all members to
  completion within their expected sizes, and compare them to the
  checked inputs and playlist. Reject any extra, duplicate, reordered,
  truncated, or changed member. Give the verifier each kind of
  damaged archive directly in a test. Compare two builds from different
  directories byte for byte. Test a changed guide and one changed
  entry with its corrected recording.
- [ ] Drive the real executable with `env!("CARGO_BIN_EXE_starter-kit")`.
  From the source root accept exactly the following invocation.
  Test missing arguments, unknown or extra flags, a missing recording,
  an unreadable guide, and each of the audio, guide, and output paths
  inside the checkout. Refuse an existing destination before assembly.

```sh
target/bin/starter-kit --audio "$audio" \
  --guide "$guide" --out "$archive"
```

- [ ] Keep all inputs other than entry metadata and all output
  outside the checkout. Check resolved paths including the output
  parent. Write to a private temporary file in that parent and
  use `persist_noclobber` only after successful verification.
  Test a competing file appearing after the initial check. Preserve
  that file and the previous release on failure. A replacement always
  uses a fresh path. Return 2 for usage, 1 for refusal, and 0 for
  success. Only success writes stdout, two LF-terminated lines
  `guide <sha256>` and `archive <sha256>` in order, with lowercase
  hexadecimal digests. Never print private paths, guide text, or
  audio. Do not open the network.

Verify: `cargo test -p starter-kit`, `cargo fmt --check`,
`cargo clippy -p starter-kit --all-targets -- -D warnings`, and
`sh tools/build-tool.sh starter-kit` pass. Inspect the extracted
fixture using an independent ZIP reader. The real CLI works from a
temporary source root, refuses a missing seventh entry, and leaves
no partial release.

#### Task 1.3: Document and prove the release of the song and starter kit

**Covers:** 1, 2, 3, 4, 5

Add `docs/starter-kit.md` and an architecture decision in
`docs/adr/0026-the-starter-kit-is-built-outside-the-public-site.md`
using the next free number at merge. Update the tool list and ADR
index in `README.md`. Extend `tools/starter-kit/tests/command.rs`.
Keep the existing site renderer, `site/copy/`, and publication
unchanged.

- [ ] Start with a test that builds a complete kit twice from the
  same fixture after changing creation order, source mtimes, and
  adding an unrelated file. Read every member in the CLI output.
  Check that an unrelated file and absolute paths never enter the
  ZIP. Compare the output digests with independently computed values.
  Exercise a refusal after changing one entry without its MP3.
  Keep a passing behavior as a characterization test. Write a
  failing case for any uncovered defect before fixing it.
- [ ] Write the ADR with the date, reason, earlier decision replaced,
  and consequences under [ADR 0001](../../adr/0001-escapewheel-org-records-the-decisions-of-its-public-face-here.md).
  Run `sh tools/test/test-adr-index.sh` before adding the README
  row, observe the missing row, add the row, and rerun it. The
  earlier choices belonged to a design. Do not mark an unrelated
  architecture record superseded.
- [ ] Document a clean, published checkout, the tool's locked build,
  exact invocation and output, checks of the public song, guide
  handling, an independent extraction, comparison of the playlist
  and original hashes, and the final listen. Make the sequence,
  remedy, help, correction, and withdrawal procedures below usable
  by the seller. Name who can see each proof. Keep live settings
  and private paths outside the instructions.
- [ ] Follow the documented procedure offline with the fixture,
  including a failed replacement. Check `target/bin/site check`
  and the ordinary song and browser tests through `bin/check`.
  Verify the generated Calx page, twin, and Atom enclosure remain
  usable. Check the build diff contains no live activation.

Verify: `cargo test -p starter-kit --test command`, the ADR index
check, and `bin/check` pass. The independent ZIP reader extracts
nine matching files, and running the build without any kit inputs
still renders the ordinary public site. Merge the reviewed build
without opening checkout or publishing the kit link.

## Deploy tasks

Keep these tasks separate from the build in escapewheel.org. Label
each `deploy`. Use the dependencies in the opening table. Keep public
proofs in `docs/evidence/2026-12-wheel-revenue.md`, recording the slug,
UTC date, revision, checks, and outcomes only. Review each public
change in its own patch. Keep the release inputs, digests, and detailed
merchant checks with the seller. Even a sandbox response stays private.

### D1 · escapewheel.org · deploy · Verify the free song on Calx

- [ ] Check the live link `/entries/2-calx/#song`. Confirm that
  the song title names the native control, that playback starts
  only on request, and that keyboard play and pause work with
  script enabled and disabled.
- [ ] Match the HTML, Markdown twin, and Atom enclosure to the same
  source publication. Run `target/bin/site song --served 2-calx`.
  Record the publication and result. The design has the first
  observation. Recheck if the source has changed.

Done when the free route works without checkout. Leave the home page
and all individual songs in place.

### D2 · escapewheel.org · deploy · Prepare the short guide and show it to the operator

- [ ] Draft a short plain-text guide in the operator's name outside
  public history, using the voice reference and the rules linked by
  the design. Give a reader a way to begin with the materials, how
  to extract and play the album, the track list, entry addresses
  and credits, and the route to Approaches. Explain that every song
  remains free on its entry, that the kit supplies the assembled
  album and guide, and that practice requires no purchase. Make no
  claim of effect.
- [ ] Check the words and attribution, then have the liaison show
  the exact text to the operator before any upload or offer. Apply
  corrections and show revised authored text again. Keep the
  reviewed UTF-8 bytes privately with a digest and date. No text
  from the guide belongs in the evidence.

Done when the operator has seen the version to be used. Recheck
credits and addresses against the final publication in D4. This
reading holds only the guide and the offer that includes it.

On December 15 the operator took up the guide. The steps above
describe the staged text. For release, receive and commit their
completed HTML. Inspect the cover, US Letter pages, running footer,
page numbers, and fonts in the generated PDF. Compare headings,
text, and links in both editions with the committed source. Save
the checked pair and their digests with the seller.

### D3 · escapewheel.org · deploy · Prove the one-time offer with the merchant

- [ ] The operator opens and verifies the merchant account. Present
  the guide and album accurately for acceptance. Confirm distribution
  rights, supported markets, fees at 93 cents and on refunds, tax
  display, and accessible support. The seller maintains a help
  address even after withdrawal. Test it before opening and confirm
  it appears before purchase and in the receipt or portal. Return
  a refusal or untenable fees privately to the liaison. Keep the
  offer closed until any issue is resolved. Leave the price intact.
- [ ] In the [Polar sandbox](https://polar.sh/docs/integrate/sandbox)
  use one fixed USD price of 93 cents, quantity one, no discount or
  renewal, a hosted checkout link, and one File Downloads benefit.
  Use an invented guide and clips. Check the price, currency, tax,
  total, help address, and product before committing. Show an
  abandoned checkout confers no download.
- [ ] Complete two test purchases by distinct buyers. Close the
  browser. Recover through the portal on another device. Compare
  bytes and observe link expiry and the limits of sharing. Check a
  third account lacking the purchase. Refund one test order in full
  and check gross reversal, access, and the other buyer's download.
- [ ] Replace the file with a second checked fixture. Check previous
  buyers' access. Disable the link and attempt a fresh checkout and
  an outstanding session. Record how to handle each, and confirm the
  prior purchase remains recoverable. Test restoring failed delivery
  from the seller side. If that fails, refund the full charge. Check
  for other routes to purchase, including a public catalog, before
  opening and after withdrawal. Prove a stable public checkout URL
  can be staged while purchases remain closed. Keep support reachable
  without the ZIP.

Done when the merchant has accepted the product and the sandbox
proves sale, fulfillment, correction, refund, and withdrawal. No
merchant credentials, HTTP client, callbacks, or checkout forms go
into the site. Its only handoff is an ordinary link.

### D4 · escapewheel.org · deploy · Assemble the reviewed album and verify delivery

- [ ] Export the PDF and text from one committed guide source and its
  local fonts. With an invented guide, verify the exported headings,
  link targets, print layout, and font embedding. Check that edits
  in the working tree leave that revision's export untouched.
- [ ] Add PDF input beside text in the packer. Write a CLI test for
  both files first. Verify both byte for byte, PDF then text, followed
  by the playlist and the seven tracks. Reject a mislabeled, incomplete,
  or oversized PDF. Keep the old text-only invocation and its 64 KiB
  limit. Bound a PDF read at 8 MiB and check its header and end marker.
- [ ] Build `starter-kit` at the merged tool revision with
  `sh tools/build-tool.sh starter-kit`. Keep the absolute binary path.
  Separately use a clean checkout of the source named by canonical
  `pages`, reachable from canonical `main`. The latter need only
  include the seven entries. No publication is needed for tooling.
  Verify the live pages have caught up. Check station, casting,
  title, credit, link, and song against the spec and guide.
- [ ] In that published source checkout build the corresponding
  site tool with `sh tools/build-tool.sh site`. Run
  `target/bin/site check`. For each of the seven entry slugs run
  `target/bin/site song --served <slug>`. Download the exact
  enclosures into a fresh private directory as `<sha256>.mp3`.
  Use the reviewed guide. Compare its digest to D2. Run the command
  from 1.2 twice from the published source root, using the absolute
  binary path and fresh destinations. Compare the results. Keep
  inputs and output outside both trees.
- [ ] Extract the ZIP independently. Compare all ten names and files,
  including hashes of all recordings. Open the guide and the relative
  playlist in the extracted directory. Listen in order from After the
  Squall through Clear Across the Room. Record the source, publication,
  guide digest, and archive digest privately. Stop on any discrepancy.
- [ ] Use a dedicated test product with no public listing or shared
  checkout link. Restrict its test sessions and grants to the seller's
  test accounts and verify denial from an unrelated account before
  uploading the kit. Check the final download against the digest.
  Remove the sandbox benefit, grants, and uploaded test file and
  verify access ends. If isolation or cleanup cannot be established,
  keep the file out of that environment and resolve with the merchant.
- [ ] Compare the live seller-side file to the reviewed artifact.
  Check the fixed price, benefit, help address, and stable public
  link. Confirm no channel offers the product yet. If this cannot
  be verified, resolve with the merchant before D5.

Done when the two guide editions and published recordings survive delivery
unchanged. A correction starts from the new publication, repeats the
affected reviews and comparisons, and preserves earlier buyers' access.

### D5 · escapewheel.org · deploy · Publish the starter kit invitation on Approaches

- [ ] Add a rendering test in `tools/site/tests/render.rs` for the
  free song anchor and one public kit link in each of the HTML and
  Markdown versions of Approaches. Check the home page has no kit
  link and the self-hosting route remains. Observe the missing
  invitation before editing `site/copy/approaches.md`.
- [ ] Use the site's voice. Describe the guide and album, the free
  song and continuing availability of the entry songs, and the
  US$0.93 one-time price. Keep the invitation apart from the
  traditional quotation. Use only a stable, public HTTPS checkout
  link without identifiers for a buyer, tracking, or private access.
  No scripts, embeds, automatic loads, form submission, or home edit.
- [ ] Run `cargo test -p site --test render` and `bin/check`. Review
  the rendered copy, both links, and the absence of a merchant request
  on page load. Check live product settings and help, enable the
  verified checkout, and inspect its prepayment summary. Merge the
  reviewed patch and publish by `target/bin/site publish` from the
  seed's canonical main by the [ordinary procedure](../../site.md#publishing).
  Verify both live routes and twins. Repeat D1 on the new publication.
- [ ] Distinguish the sandbox purchase from the live route check.
  Do not place a real test order. If opening fails, disable new sales,
  account for outstanding sessions, withdraw the kit link by patch
  if published, and republish. Keep free playback, help, and prior
  purchases available. Apply D3's remedy to delivery failures.

Done when a visitor can follow the live invitation to the correct
one-time offer and play the free song independently.

## Outside review

Gemini 4 Neon (High) reviewed this plan on December 12. Its findings
separated the tool revision from the published entry revision and
tightened the tests for archive damage, guide handling, file promotion,
seller support, and control of the checkout link.

## Library

The earlier plan consulted the library about testing interrupted
purchases. The distinction between an offline test and a provider
test still matters. Extraction proves which bytes the tool prepared.
Only the merchant trial tests delivery, recovery, and a refund.
The original reading is recorded in
`pentaxis93-library: citations/escapewheel.org/2026-12-12-wheel-revenue.md`.
The record lists no corrections.
