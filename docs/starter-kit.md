# Release The First Turn

[White in the Kiln](https://escapewheel.org/entries/2-calx/#song)
plays for free on Calx. All seven songs remain free on their entries.
For US$0.93 once, the buyer gets a listener's guide in PDF and plain
text, and the album in order as one ZIP. A purchase is optional. Make
no claim of an effect.

The seller releases the kit separately from the site
([ADR 0026](adr/0026-the-starter-kit-is-built-outside-the-public-site.md)).
Keep sales closed until the following checks pass. Stop on any
discrepancy and keep the last good release.

## What to keep

- **Public.** In the [evidence](evidence/2026-12-wheel-revenue.md)
  record the change slug, UTC date, revisions, checks, and outcomes.
  Distinguish a sandbox purchase from a live visit ending before payment.
- **With the seller.** Keep the approved text, recordings, ZIP, tool
  revision, publication and its source revision, guide and archive
  digests, dated review, and detailed delivery checks in private storage
  outside both checkouts. Only the release team needs these files.
  Show the guide to the operator through the liaison (the agent session
  that speaks for the operator) and refer merchant issues to the liaison
  privately. Keep the text, release digests,
  merchant records (including sandbox responses), customer details,
  private URLs, and credentials out of the repository and reports.
- **For buyers.** The merchant delivers the ZIP and provides repeat
  downloads. Keep a working help address on the product before purchase
  and in the receipt or customer portal. Test it without using the ZIP.

## Check the free song and the guide

Open the Calx link above with JavaScript enabled, then disabled.
The title should name the player. Focus it by keyboard. Confirm no
recording loads before a request, Space plays and pauses it, and
the browser contacts only the site. Check the HTML, Markdown twin,
and Atom enclosure against the same publication. From the published
source checkout prepared [below](#assemble-from-one-publication),
run `target/bin/site song --served 2-calx` to check the live bytes.

Keep the operator's final editable source at `guides/the-first-turn.html`
and its fonts under `design/fonts/`. From a checkout at the merged
guide revision, set `editions` to a new directory outside the checkout
and run the export. It reads the HTML and fonts from one Git revision
and prints that revision for the release record.

```sh
(cd tools/frames && corepack pnpm install --frozen-lockfile)
node tools/frames/first-turn-guide.mjs "$editions"
```

Inspect the PDF for the cover, running footer, and page numbers. Use
`pdfinfo` to confirm US Letter pages and `pdffonts` to confirm that
the guide's fonts are embedded. Compare the PDF and text with the
committed source, including the credits and links to the live entries.
For the first release, compare the operator's supplied PDF and text
with this independent export and keep the supplied bytes for packaging.
Keep the checked editions, source revision, date, and SHA-256 digests
with the seller.

## Prove the sale with test files

The operator opens and verifies the merchant account. Confirm the
seller can distribute the work, [Polar](https://polar.sh/docs/merchant-of-record/introduction)
accepts this guide and music, and the markets, payout arrangements,
fees on a 93-cent sale and refund, tax display, and support are
suitable. Take a refusal or untenable fees to the liaison privately.
Leave the price fixed.

Use the [sandbox](https://polar.sh/docs/integrate/sandbox) with an
invented guide and silent clips. Keep its products, files, accounts,
and links separate from live ones.

1. Give the product one fixed USD price of 93 cents, quantity one,
   no discount or renewal, one [checkout link](https://polar.sh/docs/features/checkout/links),
   and one [File Downloads benefit](https://polar.sh/docs/features/benefits/file-downloads)
   containing only the ZIP. Check the product, price, currency, tax,
   total, and help address before payment.
2. Abandon a checkout and verify it gives no access. Complete purchases
   with two distinct test buyers. Close the browser. Recover through
   the customer portal on another device and compare each download's
   SHA-256. Check that an unrelated account has no access. Test what a
   copied download link allows and when it expires. A saved copy
   cannot be recalled.
3. [Refund](https://polar.sh/docs/features/refunds) one buyer in full.
   Check the reversal including tax, that buyer's access afterward,
   and the other buyer's continued access. Exercise seller recovery
   after a failed delivery. Replace the ZIP with a distinguishable
   second fixture and check the remaining buyer can recover the new one.
4. Keep a checkout session open while closing sales. Test that session,
   a new attempt, the link, and every other sales route including the
   catalog. Record how to handle outstanding sessions. Verify earlier
   purchases and help still work. Prove a stable URL can be staged
   with purchases disabled and remains valid when reopened.
   Remove the test distribution and confirm access ends.

### What the sandbox showed

The [December 13 trial](evidence/2026-12-wheel-revenue.md#the-sandbox-sale)
showed where closing a sale and ending access differ. Check the
behavior again before each release.

- **Staging a link.** Polar refused to create a link on a draft.
  A private product sold through its link. Before creating that
  link, verify the organization cannot take checkout payments and
  no review can enable them during staging. Return the product to
  draft and check for outstanding sessions. Confirm Polar can review
  the draft. If review requires opening sales, keep the draft and
  ask Polar for a private review.
- **Closing sales.** Changing the product to draft blocked new
  sessions and kept the link for reopening, though visitors saw an
  error in draft. Check the public checkout address in a signed-out
  browser. The dashboard address requires seller access.
  Archiving removed the link. Restoring the product did not bring
  that link back. Keep the benefit and files when withdrawing
  a live offer. Deleting them ended access for prior buyers in
  the sandbox.
- **Open sessions.** An open checkout still took payment after
  the switch to draft. Keep help and delivery available. After a
  switch to draft or an archive, check each outstanding session
  until it expires or payment settles. Match completed orders to
  grants. Honor each purchase or refund it in full.
  Revoking a grant stopped the portal from issuing new
  downloads. A copied link still worked without a login after
  revocation. Its expiry was not timed. A link issued under an
  active grant failed after an hour. Test expiry before release
  and treat a copied link as usable until it expires. No action
  can recall a saved file.

To restore a missing download, check the paid order, its grant, and
the file enabled in the benefit. Re-enabling the file restored the
same bytes in the trial. For a correction, enable only the checked
replacement in the same benefit. Test recovery with an earlier
sandbox purchase made by the seller. For a live correction, ask the
buyer to confirm the download. If delivery cannot be restored, refund
the full charge and revoke the benefit. In the trial, refunding the
full price before tax returned the tax too. Verify that the total
returned equals the original charge.

## Assemble from one publication

Choose a merged tool revision that understands the published entry
format. The kit uses the site's entry reader. Between a source-format
change's merge and its publication, the previous compatible kit tool
can still read the published entries. After publication, use the merged
tool with the reader checked for the new source. Keep the published
entries intact. In a clean checkout of the chosen tool revision, build
with the locked dependencies and keep the absolute executable path in
the same shell.

```sh
sh tools/build-tool.sh starter-kit
kit="$(pwd -P)/target/bin/starter-kit"
```

Read the seed's canonical `pages` head and its subject
`Publish main at <commit>`. Check that source commit is reachable from
canonical `main`. Change to a clean checkout of the **source commit**.
It may predate the kit tool. Check `git status --porcelain` is empty,
`git rev-parse HEAD` matches, and the served pages match the publication.
There is no need to publish a tool change.

```sh
sh tools/build-tool.sh site
target/bin/site check
target/bin/site song --served 2-calx
```

Run the last command for **each** slug below. Check station, name,
title, credit, address, and recording against the entry, live page,
feed, and reviewed guide. Download the exact enclosures into a new
private directory as `<sha256>.mp3` using each entry's lowercase
`song.sha256`. Compare length and digest. Never substitute another
face at the same station or a recording awaiting publication.

| Entry | Filename |
| --- | --- |
| `0-isobar` | `01 After the Squall.mp3` |
| `1-marrow` | `02 Sun on the Hide.mp3` |
| `2-calx` | `03 White in the Kiln.mp3` |
| `3-diastole` | `04 First Taste of Morning.mp3` |
| `4-lamina` | `05 Where the Current Turns.mp3` |
| `5-efflux` | `06 The Easy Drop.mp3` |
| `6-interval` | `07 Clear Across the Room.mp3` |

Set `audio` to that directory and `editions` to the directory holding
the two files exported from the committed HTML. Set `first` to a new
`The First Turn.zip` and
`second` to another unused ZIP path. Use absolute paths outside both
trees, existing private output directories, and ordinary files
without links. Check both guide digests against the review. From the
published source root run each command, stopping on failure.

```sh
sha256sum "$editions/Guide.txt" "$editions/Guide.pdf"
"$kit" --audio "$audio" --guide "$editions/Guide.txt" --guide-pdf "$editions/Guide.pdf" --out "$first"
"$kit" --audio "$audio" --guide "$editions/Guide.txt" --guide-pdf "$editions/Guide.pdf" --out "$second"
cmp "$first" "$second"
sha256sum "$first" "$second"
```

The command works offline. It checks the seven bare MP3s against
the entries and reads every ZIP member back before saving. It never
overwrites an existing release. The text guide is bounded at 64 KiB.
The PDF input is bounded at 8 MiB and needs a PDF header and end marker.
For a text-only trial, omit `--guide-pdf` and its path. Exit 2 means
incorrect usage and exit 1 a refused build. On success the command
exits 0 and prints the guide and archive digests
with lowercase SHA-256 values. Compare both runs to the independent
digests above.

```text
guide <sha256>
guide-pdf <sha256>
archive <sha256>
```

## Check the buyer's copy

Use Info-ZIP's `unzip` for an independent check. Set `unpacked` to a
new private directory name outside both trees. Check the listing
before extracting. Expect exactly `Guide.pdf`, `Guide.txt`,
`Album.m3u8`, then the seven names above in order, without directories.

```sh
export LC_ALL=C
unzip -t "$first"
unzip -Z1 "$first"
mkdir "$unpacked"
unzip -q "$first" -d "$unpacked"
cmp "$editions/Guide.pdf" "$unpacked/Guide.pdf"
cmp "$editions/Guide.txt" "$unpacked/Guide.txt"
(cd "$unpacked" && printf '%s\n' *.mp3 | cmp - Album.m3u8)
(cd "$unpacked" && sha256sum -- *.mp3)
```

Compare every digest to the corresponding entry. Read the extracted
guide and open the relative playlist in a player. Listen in order
from After the Squall through Clear Across the Room. Record the
checked revisions and digests privately.

Before uploading this kit to a dedicated sandbox product, verify
that only the seller's test accounts can receive grants or start
sessions. Check there is no listing or shared checkout link and
that an unrelated account is denied. Establish how to remove the
file and grants first. If isolation or cleanup is uncertain, keep
the file out and resolve it with the merchant. Compare the delivered
ZIP to the checked one, then remove the test benefit, grants, and
file and verify access ends.

## Open, correct, or withdraw

Stage The First Turn with sales disabled. Name the download benefit
The First Turn ZIP. Verify the seller's
uploaded bytes, price, benefit, help address, and stable public HTTPS
link. Check every route is closed.

The site's invitation is [The First Turn's page](site.md#the-first-turns-page),
`/first-turn/`, whose purchase link leads where `checkout` in its settings
says. Until that page is activated, Approaches carries the invitation and the
checkout link itself. Before enabling sales, review the page, its Markdown
twin, and the link to it in Approaches. Keep the invitation apart from the
traditional quotation. Preserve the free song link and the self-hosting route.
Use an ordinary checkout link without tracking or buyer data. Visiting the
page must make no merchant request. Run `bin/check` on the change before
opening.

When ready, enable checkout and inspect its live summary. **Stop before
payment.** Merge the reviewed invitation and [publish](site.md#publishing)
from the seed's canonical `main`. Check the live links, both twins,
the free song again, and the absence of a kit offer on the home page. Then,
in a signed-out browser, follow the page's purchase link to the checkout,
read its summary, and **stop before payment**.

- **Failed delivery.** Use the seller's recovery procedure proved in
  the sandbox. Confirm that the buyer can download the correct ZIP.
  If recovery fails, return the full charge through the merchant.
- **Correction.** [Publish](new-entry.md) an entry correction first.
  Repeat the affected reviews and all byte checks. Build to new paths.
  Prove delivery and continued access for earlier buyers before
  replacing the live file.
- **Failed opening or withdrawal.** Disable new sales first, including
  existing links and catalog routes. Account for outstanding sessions
  and honor any completed purchases. If the site has published the
  invitation, pause or withdraw [its page](site.md#the-first-turns-page) by
  reviewed patch, republish, and recheck the free song. Keep help and earlier
  purchases available.
