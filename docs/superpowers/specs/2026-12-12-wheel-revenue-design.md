# White in the Kiln and The First Turn

Design for `wheel-revenue` on escapewheel.org, December 12, 2026.

## Intent

**Listen to White in the Kiln.** [The song on Calx](https://escapewheel.org/entries/2-calx/#song)
is track 03 of the second casting. A visitor can go straight to it,
play it, and read its words for free.

**Buy The First Turn for US$0.93 once.** The buyer receives a listener's
guide in printable PDF and plain text, and a digital album of seven songs
in sequence, from Isobar through Interval. The same songs remain free
on their entries. What the purchase supplies is the assembled album
and the guide. It carries no continuing charge or promise of an effect.

The free song already works. The kit can open when all seven tracks
are published, the operator has supplied the final guide, and the
merchant can deliver the checked download. A failure at checkout
must leave the free site usable.

## Non-goals

Leave the home page and the entry players alone. This change creates
no new entry, hosted service, account system, mobile app, or course.
The repository keeps the editable guide source and its fonts. The
recordings and the finished ZIP stay outside the repository.

## Decisions of December 12, 2026

**The first offer.** At 17:35 UTC the operator chose the existing
Escape Wheel as a first service because it could do observable work
without promising an effect. It would turn the whole published
Wheel separately for each buyer, with private access to the count
and a definite end. A single prepaid year from the first save
limited billing obligations and protected the customer from paying
for a failed start. A failed start called for a full refund. The
operator set the price at US$93 and chose the complete second casting
through track 07 for a free sample because those songs form a sequence.
The original design and reasons are preserved at `a2db027a`.

**What still holds.** The operator chose a merchant of record to
handle sales tax and VAT, an unobtrusive offer on Approaches to
leave the home page to the operator, and no claim of an effect.
The existing materials and the means of running the Wheel at home
remain free. The operator opens and verifies the merchant account.
The liaison approves the design as envoy so revisable choices need
not wait for the operator. These choices date from the same exchange.

**The change of price.** At 19:30 UTC the operator replaced the fixed
price for hosting with a suggested price, allowing a buyer to pay
more, less, or nothing. The reason was to keep it accessible regardless
of means while encouraging those able to pay the suggestion or more.

**The order of offers.** At 19:42 UTC the operator replaced the free
seven-song sample and the prepaid year with a free song, a small
first purchase, and a later recurring offer. A gift gives a visitor
a way in. A first transaction at a modest price makes it easier to
take the next step. The operator fixed the kit at US$0.93, once.
The liaison retired the proposed home page player because the kit
now supplies the sequence. The operator writes the home page. A
guide written in the operator's name must be shown to them before
publication. Only that text waits on their reading.

**Where this change ends.** At 20:19 UTC the operator replaced the
proposed hosted Wheel with a separately designed guided practice.
The sequence and pace of working with the stations are what a reader
needs help putting together. That decision supersedes hosting here.
The later offer belongs to `guided-practice`. This design ends at the
kit. It requires no service, subscription integration, or deployment
in another repository. The fixed kit price is independent of every
earlier price for hosting.


**At 20:27 UTC** the operator confirmed that hosting is dropped.
Running a separate Wheel for each buyer would add complexity the
practice does not require. The Escape Wheel remains free and open
source. The course can draw on the growing site independently of
this first sale.

## Decisions of December 15, 2026

At 01:07 UTC the operator named the kit **The First Turn** because the
album begins at the Wheel's first seven stations, before the rest of
the Wheel. Use the name on Approaches, on the merchant's product and
download, and in the filename `The First Turn.zip`.

After reading the staged guide on December 14, the operator chose to
write a printable listener's guide. This supersedes the guide prepared
under the December 12 decision. Release waits for the finished guide.

At 01:27 UTC the operator chose PDF and UTF-8 text for the download.
Each can be used on its own. They chose to keep the open-licensed HTML
and its fonts in the repository so the guide can be revised and
expanded. This supersedes the December 12 rule that kept the guide
source outside public history and the intervening PDF-only release
choice. Generate both editions from the HTML and fonts at the same
committed revision so changes to the source reach both editions.

## The song and the kit

Use the existing song anchor, native player, credit, lyrics where
present, and [audio address](../../site.md#a-song). The operator can
use that same link on the home page. No player, sequence list, new
words, or sales logic go there in this change. A new entry, a mobile
app, and market research are outside it.

| Track | Station | Song | Second casting |
| --- | --- | --- | --- |
| 01 | 0 | After the Squall | [Isobar](../../../entries/0-isobar/entry.toml) |
| 02 | 1 | Sun on the Hide | [Marrow](../../../entries/1-marrow/entry.toml) |
| 03 | 2 | White in the Kiln | [Calx](../../../entries/2-calx/entry.toml) |
| 04 | 3 | First Taste of Morning | [Diastole](../../../entries/3-diastole/entry.toml) |
| 05 | 4 | Where the Current Turns | [Lamina](../../../entries/4-lamina/entry.toml) |
| 06 | 5 | The Easy Drop | [Efflux](../../../entries/5-efflux/entry.toml) |
| 07 | 6 | Clear Across the Room | [Interval](../../../entries/6-interval/entry.toml) |

On December 12 publication `f506141e` added Interval at source commit
`7a0e2e51`. All seven live pages and recordings matched that publication
on December 12. Check the selected publication again before assembly.
A correction follows the [ordinary publication routine](../../new-entry.md) separately.
Never take a recording from an unpublished working to fill a gap.

### What the buyer receives

Offer one ZIP download. A numbered MP3 for each track keeps the files
in order when sorted by name. A UTF-8 playlist with relative names
plays the extracted album in order. The printable listener's guide names the
tracks and credits, links to the entries, gives a way to begin with the
materials, and points to Approaches for turning the Wheel. It explains
what to do without attributing an effect to it or implying that buying
is necessary to practice. Tell the buyer that the same songs are free
on their entries. The purchase supplies the assembled album and guide.

Use the operator's final HTML at `guides/the-first-turn.html` as the
source for the first release. Generate a PDF with the US Letter layout,
cover, running footer, and embedded fonts, and derive the text with its
entry addresses from the same source. Keep finished editions with the
seller outside public history.
Build and review the tool with an invented guide. No draft, full
album, or merchant file belongs in this repository or the public site.

A Rust release tool reads the checked entries in a clean checkout
of the source commit named by the canonical publication. The release
operator verifies that revision against the live pages. A reviewed
list pins each entry slug, station, casting name, and song title to
the table above. The other inputs are the guide and a directory of
downloaded enclosures. The checked entries provide sizes and hashes.
An earlier or later casting at the same station cannot substitute.
Match each distinct bare MP3 to its size and SHA-256. Use the
existing audio checks and preserve every byte. Derive safe names
from the table and generate the `.m3u8` playlist with one filename
per line. Write the archive in a fixed order with fixed metadata.
Verify by extracting and comparing every member, then keep the
source revision, guide digest, and archive digest with the seller
outside the repository. A failure leaves the last good kit intact. A correction to an entry calls for another
reviewed assembly.

### Selling and delivering the kit

Use a dedicated fixed-price product, its own hosted
[checkout link](https://polar.sh/docs/features/checkout/links), and a
[File Downloads benefit](https://polar.sh/docs/features/benefits/file-downloads)
containing only the checked ZIP. The merchant handles repeat downloads
through the customer's portal. This avoids collecting an address or
operating a download server. Prove the downloaded bytes, recovery on
another device, refund behavior, and continued access for earlier
buyers before replacing a file. If delivery fails, restore access or
return the full charge through the merchant. Keep help available even
when new sales close. Give a durable help address on the merchant's
product page and in the purchase confirmation or portal. A buyer
must be able to reach it without opening the ZIP.

At release put a quiet invitation with the link to the free song and
the kit on [Approaches](../../../site/copy/approaches.md) and its
Markdown twin. State the contents and one-time price. Keep this
invitation apart from the quotation about a tradition. Preserve the
route to running the Wheel at home. Use ordinary public links without
tracking, credentials, or customer data. No visitor's browser needs to
contact the merchant until the visitor chooses the kit. The public
site submits no form, takes no payment details, and processes no return
as proof of payment.

## What must be proved with the merchant

Use Polar as [merchant of record](https://polar.sh/docs/merchant-of-record/introduction).
The liaison accepted Polar on December 12 because it handles checkout
and fulfillment. Its [acceptable use policy](https://polar.sh/legal/acceptable-use-policy)
calls for closer review of spiritual services. Describe the actual
guide and music, confirm rights to sell them, and obtain acceptance
of this product. A refusal goes to the liaison with the offer closed.
The archive and the release tool are independent of that choice.

The [product documentation](https://polar.sh/docs/concepts/products)
and [2026-10 API schema](https://polar.sh/docs/openapi/2026-10.openapi.json)
were checked on December 12. `ProductCreateOneTime` accepts
`ProductPriceFixedCreate`. Its positive USD minimum is 50 cents. Configure one
product with one fixed price of **93 cents**, one unit, no discount,
and no recurring charge. This is a sale. The schema alone cannot
establish eligibility, fees, the total with applicable tax, or
successful delivery. Verify those before opening. If fees make the
price or the refund commitment untenable, keep sales closed and take
the figures to the liaison privately. Do not change the price.

In the [sandbox](https://polar.sh/docs/integrate/sandbox), prove that
the hosted link offers just the kit, the amount and tax are clear
before commitment, and an abandoned checkout gives no access. Complete
a test sale. Recover the ZIP through the [customer portal](https://polar.sh/docs/features/customer-portal/navigate-customers)
after closing the browser. Confirm that a different customer cannot
obtain it from their own account. Check what a shared download link
allows and when it expires. Verify a [full refund](https://polar.sh/docs/features/refunds),
including tax where applicable, the resulting access, and the effect
on another buyer. A download already saved cannot be recalled.

First use an invented guide and clips. In the sandbox replace the
archive, check the earlier buyer's access, then disable new checkouts
and retest that access and any outstanding session. Repeat the download
and byte check with the finished kit in a restricted sandbox and remove
the test distribution. Keep sandbox and live products, links, and
files separate.

In live mode verify the seller's uploaded artifact against the checked
file, the product settings, the help address, and the checkout summary.
Do not place a real test order. Only the sandbox proves a purchase,
download through a buyer's account, and refund in this test. Keep
customer details, credentials, private file links,
merchant responses, and real orders out of this repository and all
public evidence. A failed check keeps checkout closed.

## Verification and release

1. **Free song.** Check the Calx anchor and playback by keyboard with
   script on and off. Compare the HTML, Markdown twin, Atom enclosure,
   and live MP3 to the entry. On December 12 these checks passed at
   publication `4ba56144`. No new page or entry is needed.
2. **Offline build.** With seven test clips and a substitute guide,
   reject missing, duplicate, swapped, or wrong castings, damaged audio,
   and incomplete output. Build twice, compare the archives, extract
   them, and check the order and every byte. Verify that neither the
   site nor its publication depends on the kit. Record the decision
   on the album and delivery boundary with its tool and index it in
   the README. Run `bin/check`.
3. **Release candidate.** Follow the ordinary entry routine for any
   outstanding song. From one canonical publication check every live
   enclosure against the selected entry. Assemble with the reviewed
   guide outside the checkout. Extract, read, and listen through the
   final track. A substitute file, an unreviewed guide, or a stale
   selection stops release. Use the reviewed binary from the build.
   There is no need to republish the site to use the tool.
4. **Opening.** Complete the merchant proofs. Enable the verified
   product and publish the Approaches change from canonical `main`
   by the [ordinary route](../../site.md#publishing). Check the public
   route and checkout summary without a real charge for a test.
   Distinguish the live route from a sandbox purchase in the record.
5. **Withdrawal.** Disable new kit checkouts first, including existing
   public links. Account for outstanding sessions, withdraw the kit
   link, and republish. Leave the free song and previous buyers'
   downloads available. Restore delivery or refund a failed order.

## Outside review

Gemini 4 Neon (High) reviewed the original design and twice reviewed
the later three-step offer on December 12. After those readings the
liaison approved the free song and starter kit as envoy. The third
step was set aside by the decision at 20:19 UTC.

The same model reviewed the two steps together. Its findings clarified
the release inputs, guide review, support route, and fee check. The
sandbox proof now includes file replacement and withdrawal, and the
live check ends before purchase.

## Library

The original design consulted the library about isolating running
state and recovering interrupted purchases. Those service decisions
no longer apply here. The album's checks follow the repository's
audio contract, and the sale depends on the linked merchant documents
and a delivery test. The original reading is recorded in
`pentaxis93-library: citations/escapewheel.org/2026-12-12-wheel-revenue-design.md`.
The record lists no corrections.
