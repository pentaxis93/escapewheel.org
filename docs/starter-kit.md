# Release the Escape Wheel starter kit

[White in the Kiln](https://escapewheel.org/entries/2-calx/#song)
plays for free on Calx. All seven songs remain free on their entries.
For US$0.93 once, the buyer gets a short guide and the album in order
as one ZIP. A purchase is optional. Make no claim of an effect.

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
  Show the guide to the operator through the liaison and refer merchant
  issues to the liaison privately. Keep the text, release digests,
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

Write the guide privately on the operator's behalf. Follow the
[site's voice](../craft/voice/voice.md), its
[companion passages](../craft/voice/voice-passages.md), and the
[entry rules](new-entry.md#what-holds-for-every-entry).
Give a reader a way to begin, how to extract and play the album, the
seven tracks, entries, and credits, and the route to Approaches.
Say that practice requires no purchase. Promise no effect.
Have the liaison show the exact wording and
attribution to the operator before any upload or offer. Apply corrections
and show revised text again. Save the reviewed UTF-8 bytes with their
date and SHA-256. Use plain text of at most 64 KiB. Only tabs and line
breaks may be control characters.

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

## Assemble from one publication

In a clean checkout of the merged tool revision, build with the locked
dependencies. Keep the absolute executable path in the same shell.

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

Set `audio` to that directory, `guide` to the reviewed file, and
`first` and `second` to two unused ZIP paths in an existing private
directory. Use absolute paths outside both trees and ordinary files
without links. Check the guide digest against the review. From the
published source root run each command, stopping on failure.

```sh
sha256sum "$guide"
"$kit" --audio "$audio" --guide "$guide" --out "$first"
"$kit" --audio "$audio" --guide "$guide" --out "$second"
cmp "$first" "$second"
sha256sum "$first" "$second"
```

The command works offline. It checks the seven bare MP3s against
the entries and reads every ZIP member back before saving. It never
overwrites an existing release. Exit 2 means incorrect usage and
exit 1 a refused build. On success it exits 0 and prints two lines
with lowercase SHA-256 values. Compare both runs to the independent
digests above.

```text
guide <sha256>
archive <sha256>
```

## Check the buyer's copy

Use Info-ZIP's `unzip` for an independent check. Set `unpacked` to a
new private directory name outside both trees. Check the listing
before extracting. Expect exactly `Guide.txt`,
`Album.m3u8`, then the seven names above in order, without directories.

```sh
export LC_ALL=C
unzip -t "$first"
unzip -Z1 "$first"
mkdir "$unpacked"
unzip -q "$first" -d "$unpacked"
cmp "$guide" "$unpacked/Guide.txt"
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

Stage the live product with sales disabled. Verify the seller's
uploaded bytes, price, benefit, help address, and stable public HTTPS
link. Check every route is closed. Review the invitation in Approaches
and its Markdown twin before enabling sales. Keep the invitation apart
from the traditional quotation. Preserve the free song link and the
self-hosting route. Use an ordinary checkout link without tracking or
buyer data. Visiting the page must make no merchant request. Run
`bin/check` on the change before opening.

When ready, enable checkout and inspect its live summary. **Stop before
payment.** Merge the reviewed invitation and [publish](site.md#publishing)
from the seed's canonical `main`. Check the live links, both twins,
the free song again, and the absence of a kit offer on the home page.

- **Failed delivery.** Use the seller's recovery procedure proved in
  the sandbox. Confirm that the buyer can download the correct ZIP.
  If recovery fails, return the full charge through the merchant.
- **Correction.** [Publish](new-entry.md) an entry correction first.
  Repeat the affected reviews and all byte checks. Build to new paths.
  Prove delivery and continued access for earlier buyers before
  replacing the live file.
- **Failed opening or withdrawal.** Disable new sales first, including
  existing links and catalog routes. Account for outstanding sessions
  and honor any completed purchases. Withdraw the kit link by reviewed
  patch if published, republish, and recheck the free song. Keep help
  and earlier purchases available.
