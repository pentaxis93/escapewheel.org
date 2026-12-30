# The free song and starter kit

Release evidence for wheel-revenue (`docs/superpowers/plans/2026-12-12-wheel-revenue.md` at commit `f012467843f1`).

## White in the Kiln

On December 12, 2026, at 20:54 UTC, the live
[song on Calx](https://escapewheel.org/entries/2-calx/#song) played
without a purchase. The publication was `f506141e`, from source
`7a0e2e51`. No new page was needed.

- The served HTML, Markdown twin, and Atom feed matched that
  publication byte for byte. The page and twin named the same
  recording as the [entry](../../entries/calx/entry.toml).
  The enclosure gave its address and length.
- `target/bin/site song --served 2-calx` confirmed the recording's
  SHA-256 and length of 3,966,720 bytes.
- In Chromium, with JavaScript enabled and again with it disabled,
  the song title named the native control. Focusing it left the
  recording unloaded. Pressing Space started playback and pressing
  it again paused it. The browser contacted only escapewheel.org.

This check covers the free song. It exercises no checkout or download
of the kit.

## The guide

On December 12, 2026, the seven track titles, credits, and entry
addresses were checked against publication `f506141e` from source
`7a0e2e51`. At 21:19 UTC the liaison confirmed that the operator
had seen the exact guide and left its wording and attribution to
the liaison, who accepted both unchanged.

At 21:23 UTC `cmp` and `sha256sum` verified the seller's private
copy of the reviewed UTF-8 file. The seller keeps it with its digest
and dated review. The credits and addresses need another check
against the publication used for assembly.

This reading covers the guide and the offer that includes it.
No upload, offer, or purchase was made in this check.

On December 15 the liaison corrected the December 12 account. The
operator read the staged guide on December 14 and chose to supply their
own printable listener's guide for The First Turn. The earlier checks
describe the staged guide.

## The sandbox sale

On December 13, 2026, the Polar sandbox delivered test ZIPs made
with the tool merged at `b759b17e`. Each held an invented guide,
a playlist, and seven silent clips. No live payment was made.

- The hosted checkout offered one kit for US$0.93 once, without
  discounts. Both the taxable and zero-tax checkouts showed the
  price, tax, total, and help address. Abandoning checkout gave
  no access.
- Two buyers each received one file matching the checked ZIP.
  After the browsers closed, fresh portal sessions issued by the
  seller showed the help address and delivered the same bytes.
  An unrelated account saw no download.
- At 17:19 UTC the operator confirmed a separate test purchase
  and portal sign-in on another device using the emailed code.
  The help page appeared. The ZIP extracted into a guide, a
  playlist, and seven numbered MP3s. Only the two earlier portal
  downloads were compared byte for byte.
- Refunding the full amount before tax with benefit revocation
  returned the price and the tax. That buyer could get no new
  download link. The other buyer retained access. A link copied
  before the refund still worked without a login. Its expiry was
  not timed. For a buyer with an active grant, a copied download
  link and its storage redirect both worked without a login and
  refused access after one hour, with the file still in place.
- Disabling and restoring the file interrupted delivery and
  restored the original bytes. Replacing it in the same benefit
  gave the earlier buyer the corrected ZIP in both an existing
  and a fresh portal session.
- The private product sold through its link. Neither the public
  catalog nor the signed-out portal offered it. Archiving removed
  a link that did not return on reactivation. A second link,
  created while the product was private, gave an error in draft
  and created no checkout. It worked again at the same address
  when the product returned to private.
- Polar refused to create a new link on a separate draft, both
  before and after a download was attached. The test ended with
  that draft archived and no checkout, link, benefit, or file.
- A checkout opened before the switch to draft took payment
  afterward. Both the earlier and the late buyer downloaded the
  corrected ZIP while the product was in draft. The portal still
  showed the help address. Archiving closed the public link and
  preserved the earlier buyer's download. The trial did not
  attempt payment on an open checkout after archiving.
- The test product stayed archived with no checkout link. Removing
  the benefit ended all active grants, including the operator's.
  The seller's test accounts showed no file in the portal. Both
  links copied just before file deletion refused access afterward.

## Seller confirmation on December 13

The seller confirmed identity verification, payout setup,
distribution rights, and support email verification. Opening
still requires checking live support, markets, seller terms and
fees, product acceptance, the live seller's file, and the checkout
route. Sales remain closed.

## Reading the published entries

On December 13, 2026, the tool at `b759b17e` refused the entries
in publication `7ed7442d`. Its reader predates the
`instructions_added` field. The same kit source built at the
publication's source revision, `8b23881d`, passed all 21 kit tests
and read all seven entries without a change to the published files.

## The finished ZIP in the sandbox

On December 13, 2026, the site tool and kit tool at `8b23881d`
read the source of publication `7ed7442d`. All 20 entries passed
the site check. The seven live pages, Markdown twins, feed, and
recordings matched that publication. The guide matched the reviewed
copy and the seven entries. Calx played on request by keyboard with
and without scripts, without preload or an off-site request.

Two builds gave identical ZIPs. An independent reader extracted
the guide, relative playlist, and seven recordings. The guide
matched the reviewed copy, the playlist matched the archive's
track order, and all seven recordings matched the entries' digests.
The tracks decoded in playlist order from After the Squall to Clear
Across the Room. The liaison waived a second listen because the
operator had heard each finished song and an independent check
matched all seven recordings.

A separate sandbox product had no listing or shared checkout link.
The seller created one checkout session tied to a single test account.
The account bought the test file and the seller archived the product.
Only that account held the grant. An unrelated account saw no
download before or after the finished kit replaced the test file.
The seller's checksum and the authorized download matched the
finished ZIP.

Removing the benefit and files ended access in fresh portal
sessions. A rate limit interrupted the final inventory check.
A repeat confirmed that the finished ZIP, the test file, the
benefit, and its active grant were gone. Only the earlier synthetic
trial checked copied links after file deletion.

## The live draft

On December 13, 2026, the seller's uploaded file had the
same length and SHA-256 as the finished ZIP. The draft had one
download benefit and one fixed price of US$0.93, plus applicable
tax. The product description named the help address. The file
had no public download URL.

With checkout payments disabled, the seller staged one link
without discounts and returned the product to draft. The link
stayed in the seller's inventory at the same unpublished address.
In a signed-out browser it redirected to Polar's home page
without opening checkout. The signed-out catalog and portal
showed no offer. There were no sessions or orders. Polar showed
no review submission at the end of the check.

## The First Turn release candidate

On December 15, 2026, the operator supplied the final HTML, PDF, and
plain-text guide. The repository keeps the editable HTML and the full
Source Serif 4 and IBM Plex Mono faces from their releases. An
independent export from the same source confirmed the five US Letter
pages, the embedded fonts, and the guide's text and live destinations.
Both supplied editions matched the source's seven Statements of
Intent, song descriptions, and ten destinations.

The seven recordings matched publication `83cb22d0` from source
`cf43777f`. Two builds of `The First Turn.zip` gave identical bytes.
Independent extraction recovered the operator's two guide files
unchanged, the relative playlist, and the seven numbered tracks.

A separate archived sandbox product gave the finished ZIP to the
single authorized test buyer. Its download matched the checked
archive byte for byte. An unrelated test account had no download.
Removing the benefit and test files ended access and both copied
download URLs refused access.

## The First Turn opens

On December 15, 2026, Polar verified the size and SHA-256 of
`The First Turn.zip` while the product was a draft. The ZIP was
its sole download. After the same product became unlisted, the
live checkout showed one kit for US$0.93, the applicable tax,
the total, and the support address. The operator reviewed the
live checkout and approved the revised description before the
site linked to it.

Publication `b2d38460`, from source `1a96456e`, put the invitation
on Approaches. The hosts `escapewheel.org`, `www.escapewheel.org`, and
`escapewheel.weforge.page` served the same HTML and Markdown. Both formats
linked to the checkout and to the free song on Calx and kept the Prayer
Wheel route.
The home page carried no kit link. Loading Approaches with or
without scripts made no request to Polar.

Following the apex invitation in a signed-out browser opened the
approved checkout, including the final description and payment
button. The live check stopped before payment. The download checks
above were in the sandbox. On all three hosts, Calx played and
paused by keyboard with and without scripts, and fetched the
recording only on request. The seven live recordings matched the
retained ZIP.
