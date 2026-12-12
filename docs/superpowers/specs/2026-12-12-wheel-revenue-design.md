# Listening to the songs in order and keeping an Escape Wheel turning

Design for `wheel-revenue`, December 12, 2026. Its home is
escapewheel.org. The service also needs a deployment in weforge-infra.
Approved by the liaison as the operator's envoy on December 12, 2026,
after outside review, subject to the hosting changes incorporated here.

## Intent

A visitor starts the songs once and hears them in order. The sequence
ends in silence. Every song remains available by itself, and every face,
entry, and program that a visitor can use today stays available for free.

Someone who wants the Escape Wheel turning while their own devices are off
can pay US$93 for a year of hosting. Each purchase runs a separate
Wheel. Its owner can leave, come back on another device, and see the
number and time of the last complete circuit the program can show.
The count can be lost. Losing it leaves the paid end date unchanged.
A reader willing to run the same program at home can still do so.

The two orders matter. Seven songs form a fixed listening sequence
even as the Wheel grows. The running Wheel reads the code of **every**
published face, including earlier faces at the same station. It plays
no audio. A listen neither starts a paid Wheel nor counts as a revolution.

## Non-goals

The change supplies neither new entries nor new words for the home page.
It leaves the public archive and self-hosting free. It adds no uploads,
subscription, local accounts, mail sender, or guarantee of a count,
availability, or effect. A mobile app and market research are separate
work. [What can wait](#what-can-wait) sets out the limits of recovery.

## The operator's decisions

On December 12, 2026, the operator chose the Escape Wheel for the first
hosted offering. The existing program can do the work, and the practice
requires no promise that a particular result will follow. The offer
must plainly give no assurance of an effect or a service level. A failed
circuit still matters. The service must distinguish a turn it can show
from a turn it cannot, and account for a payment even when nothing turns.

The operator confirmed the following choices at 17:35 UTC that day
through the liaison, with the reasons that accompanied the options.

1. **Run the whole published Wheel separately for each customer.** It
   follows verified releases. The operator chose verified email access
   to the saved count, last completed circuit, and status. The merchant
   handles that verification on return, as settled below. This makes the
   work observable without a selection editor, custody of uploads, or
   a claim about its effect.
2. **Sell one prepaid term with no automatic rebill.** That is the
   shortest route to a paid service without a recurring commitment.
3. **Charge in US dollars for one year beginning at the first saved
   turn.** A fixed year gives one period to price and deliver, with no
   paid time lost waiting for startup. On December 12, 2026, the operator
   superseded the liaison's earlier price. The price is US$93 per year.
4. **Use a merchant of record.** The merchant handles sales tax and
   VAT. Opening the account belongs to the operator. Deployment needs
   it. Development proceeds without live access.
5. **Show an explicit end date, with nothing to renew automatically
   or cancel.** Return the whole payment if startup fails. Keep only
   what the service needs and delete personal and Wheel data after
   expiry. Offer the service where the merchant supports it. These
   limits give the customer a definite purchase and a remedy without
   guaranteeing availability or an outcome.
6. **Offer hosting quietly.** Put one link beside self-hosting on
   Approaches. Keep selling off the home page.
7. **Give the complete second-casting sequence through track 07 as the
   free sample.** That is the end of the sequence selected for listening.
   The operator supplies every new home page word. This change writes
   none. A mobile app, market research, and the making or publication
   of new entries are separate work.

The operator's decision at 17:35 UTC supersedes the earlier direction
that the operator approve this spec personally after review. The liaison
now resolves the remaining questions and approves after review so that
revisable choices can be made without delaying the work.

## Answered from silence

The liaison gave these answers as envoy on December 12, 2026. The
operator subsequently confirmed some of them in the decisions above.

1. **One design, two independent releases.** Listening needs the songs.
   Hosting needs a working service. Separate release conditions let each
   reach its audience as soon as it is ready, with the songs intended first.
2. **Give the service its own origin.** A public page must keep working
   without a session or any call to a payment or identity provider. The
   purchase and private pages need a different boundary. Retain the
   free, self-hostable Wheel so hosting is the only thing sold.
3. **Use Approaches.** It already tells readers how to turn the Wheel
   themselves, so the alternative can stand quietly beside that route.
   Confirmed in decision 6.
4. **Show a payment waiting for its first turn.** The customer needs to
   distinguish money received from work begun, especially after closing
   the checkout window.
5. **Show an explicit end date.** A customer should be able to tell how
   much of the purchased service remains. Confirmed in decision 5.
6. **Keep the minimum after expiry.** The end of service removes the
   reason to hold the running state. Confirmed in decision 5.
7. **Take no uploads.** The published Wheel already supplies the files
   to turn. Receiving personal material would create an additional duty
   to protect, recover, and delete it. Confirmed in decision 1.
8. **Claim no effect.** What the service can demonstrate is the reading
   of the files. The liaison applied the operator's limit on promises to
   every description of that work. Confirmed in decision 1.
9. **Put the control with the newest face, the list below the welcome.**
    One start is prominent, and seven rows need never displace the
    welcome on a phone. Leave every new word there to the operator.
10. **Allow a new purchase after expiry, with a new count.** Each period
    has a clear boundary and can be reconciled independently. The cost
    is a gap and a fresh start for a repeat customer.
11. **Use the UTC anniversary, February 28 for a February 29 start.**
    This gives a definite end across leap years and local clock changes.
12. **Give a start 24 hours.** End attempts and refund in full at that
    limit so a paid wait cannot continue indefinitely.
13. **Delete within 24 hours of expiry.** Keep at most opaque
    reconciliation references for the merchant's dispute period. This
    bounds the data left behind. The later decision to keep no backups
    removes the earlier need to expire copies on the same schedule.
14. **Prefer an existing guest.** Reuse the current hosting arrangement
    to avoid new privileged setup. Any unavoidable additional operator
    action belongs to deployment, never to the build.

At approval on December 12 the liaison applied two further constraints
together. The first sale should be possible quickly. A count can fail,
and the offer already disclaims any guarantee of continuous operation.
The following answers supersede the more elaborate hosting arrangements
in the reviewed draft.

15. **Rebuild the paid term from the merchant.** The customer must
    keep the full term or receive the remedy even if the host is lost.
    Preserve the payment, first turn, and end there. Show lost or
    regressed counts honestly. A second store for restoring counts
    would delay launch and add copies of personal data.
16. **Use the merchant's key for status.** Replace the proposed local
    email sign-in with the merchant's delivery and recovery. This saves
    building a second identity system and operating a mail sender.
17. **Fix a small limit at deployment.** One measurement on the existing
    guest suffices to set a conservative limit. Close checkout at that
    limit. Finding the largest possible load can wait.
18. **Leave exact count recovery out of the first release.** Protect
    money and the end date. A truthful report of missing evidence meets
    the need for a count without delaying the first sale for recovery
    work. The omissions are listed [below](#what-can-wait).
19. **Keep the merchant replaceable.** The liaison accepted Polar on
    December 12. Its review may rule out this product. Isolate the
    four merchant responsibilities so a refusal changes only that
    integration. An early application may run alongside the work to
    settle eligibility sooner.

## Hearing the sequence

The sequence is tracks 01 through 07 of the second casting, ending at
Separation. Track numbers begin at one. Stations begin at zero.

| Track | Station | Song | Entry on December 12 at design start |
| --- | --- | --- | --- |
| 01 | 0 | After the Squall | [Isobar](../../../entries/0-isobar/entry.toml) |
| 02 | 1 | Sun on the Hide | [Marrow](../../../entries/1-marrow/entry.toml) |
| 03 | 2 | White in the Kiln | [Calx](../../../entries/2-calx/entry.toml) |
| 04 | 3 | First Taste of Morning | [Diastole](../../../entries/3-diastole/entry.toml) |
| 05 | 4 | Where the Current Turns | [Lamina](../../../entries/4-lamina/entry.toml) |
| 06 | 5 | Second casting | Awaiting publication |
| 07 | 6 | Second casting | Awaiting publication |

At `d5d23bc9`, five entries have a song. On December 12 the five live
enclosures matched those entries in address, byte count, and SHA-256.
The first castings at stations 5 and 6 have no song.
Both outstanding entries must go through [the entry routine](../../new-entry.md).
Neither an unpublished recording nor a five-track substitute belongs in
this release.

### The source and its release

The site renderer takes a single ordered list of entry slugs from
`site/sequence.toml`. Each slug names the entry directory, for example
`0-isobar`. Select the last two slugs from the published entries when they exist.
A station number alone would be ambiguous, and publication order would change
the selection as later entries arrive.

The file is optional so that ordinary entry publication can continue.
Without it, the existing home page and twin stay unchanged. With it,
`site check` requires exactly seven distinct published slugs in station
order 0 through 6, each with a song and a distinct audio hash. Review the
selected castings against the published entries before enabling them.
Refuse a broken selection with its position and offending slug. A later
casting never joins by accident. The entry supplies the title, link,
credit if present, hash, and byte count. The renderer derives the audio
address exactly as [an entry does](../../site.md#a-song). No second master,
new download, or concatenated album needs keeping.

Enable the selection when all seven songs are served. Use native
controls, titles, and track numbers so work need not wait for new
prose. Where the operator provides words, apply the existing door
voice check to them. Check the audio again through the normal
publication proof. A failed selection or failed audio
proof leaves the last good publication in place. A later correction to
a selected entry follows the normal change of audio hash.

### One start

Place a single native audio control with the newest face, separate from
the link around the face. Keep the welcome and that link intact. On a
phone the control comes with the face, ahead of the long text. It
remains reachable if drawing the face fails. The face is still the newest
entry and need not be the one being heard. The current song has its own
title and link. The operator supplies any new visible or accessible words
for the home page. Existing song titles and credits come from entries.

Give the control its own room. The dial's narrow column in
`design/components/60-home.css` cannot set its maximum width. Let the
group stack before it would clip either the player or the welcome.
Put the ordered list after the welcome. The compact player and title
stay near the top even on a phone. Keep the complete list visible.

In HTML link each song to `/entries/<slug>/#song` and to its MP3.
The home Markdown twin retains the welcome as its own part and adds
the same list with `/entries/<slug>/index.md#song` and MP3 links.
Update the description of the home twin in `llms.txt` when enabled.
Let the existing search index include the titles on the home page as
well as on the entries. Keep the home card, sitemap addresses, and
one feed item per entry. Without script, the native player still
plays 01 and the links give access to each file.

Load no song on arrival. Use one audio element with controls and
`preload="none"`. A deliberate play starts 01. A small same-origin
browser module changes that element's source after a normal end, updates
the title, current position, and accessible status, and requests play.
Leave native pause, seek, volume, and keyboard control available. An
explicit track choice starts there and continues in order. Ignore stale
events and late play results after a new choice. An error stops on the
affected song and leaves a manual retry and the links. A browser that
declines the next play leaves that track ready for the listener. Nothing
advances on pause. At 07 stop, without a loop, redirect, or sales prompt.
After that final end, put 01 and its title back into the paused player
without issuing play. The next explicit play starts the sequence again.

This uses [the media element's end event](https://developer.mozilla.org/en-US/docs/Web/API/HTMLMediaElement/ended_event)
and handles [a refused play request](https://developer.mozilla.org/en-US/docs/Web/API/HTMLMediaElement/play).
[WebKit describes why the element is reused](https://webkit.org/blog/7734/auto-play-policy-changes-for-macos/).
No claim of gapless playback or playback under every phone lock policy
follows. Test the full sequence on a phone before release. Seven
independent controls would require the listener to return six times.
A single long audio file would add another release artifact and make a
correction to one song a replacement of the whole.

The script enters the site's versioned assets. Use neither browser
storage nor listening telemetry. The public site sets no cookie, embeds
no checkout, and contacts no service origin when a page loads.
[ADR 0009](../../adr/0009-agents-are-first-class-visitors-and-the-site-serves-them-at-full-depth.md),
[ADR 0011](../../adr/0011-a-song-s-audio-is-kept-outside-the-repository-and-named-by-its-bytes.md),
[ADR 0012](../../adr/0012-the-site-loads-nothing-from-another-host-and-sets-no-cookies.md),
and [ADR 0021](../../adr/0021-a-page-names-its-assets-by-their-bytes-and-publishing-keeps-earlier-sets.md)
continue to hold.

## What the customer buys

Each paid order runs one separate instance of the public
[Escape Wheel](../../../wheel/docs/README.md). It turns
while the browser is closed. Each customer has a private count from
their own start and can see the last saved turn in UTC, the Wheel
version, the service state, and the end of the paid period. The page
links to the public manifest for that version. Explain the interval
between saves, possible loss or regression, and when a displayed count
began. A process start alone cannot justify displaying a successful turn.

A single shared counter with individual starting offsets would be
inexpensive. It would measure how long someone had followed a common
Wheel. A personal selection of faces would make the customer responsible
for maintaining a different manifest as the Wheel changes. Uploads
would go further still, making the service a custodian of private files.
The separate process can do a measurable piece of work for one customer
with the existing program and the public manifest alone.

The entrance is one ordinary link from the prayer-wheel section
of [Approaches](../../../site/copy/approaches.md) and its twin, with the
existing self-hosting route still present. Keep the link separate from
the traditional quotation. No price, customer identifier, or tracking
argument travels in the link. The service itself explains what runs,
what a count means, the limitations, the total charge, the period, and
how to get help before asking for payment. Neither the site nor the
service associates a purchase with a benefit attributed to a tradition.

## From payment to the first saved turn

A purchase is one year for US$93. Show the price and the merchant's
applicable tax treatment before the buyer commits. The year begins at
the first saved turn. A subscription would keep running without a
second visit but add renewal failures, cancellation timing, and continuing
billing obligations. Manual fulfillment would make every start depend
on someone seeing a payment.

### Merchant of record

Use **Polar** as the integration target. It offers [merchant of record
service](https://polar.sh/docs/merchant-of-record/introduction), including
sales tax and VAT, hosted checkout, a key the buyer can retrieve, and
an API for writing the term beside the customer's purchase history.
[Polar's policy](https://polar.sh/legal/acceptable-use-policy) calls for
closer review of spiritual services and excludes some categories outright.
Submit the actual hosted prayer wheel, what it reads, the status view,
the absence of uploads or promised effects, and the term and refund rules.
Acceptance of this product remains unverified. A refusal keeps sales
closed. Bring the reason back to the liaison. Do not relabel the product.

The earlier choice, [Lemon Squeezy](https://www.lemonsqueezy.com/blog/saying-goodbye-to-lemon-squeezy),
closed new store registration on November 16, 2026. Paddle's
[policy](https://www.paddle.com/help/start/intro-to-paddle/what-am-i-not-allowed-to-sell-on-paddle)
also poses a classification question, and its normal
[payment link](https://developer.paddle.com/build/transactions/default-payment-link/)
needs an approved page with its script. Polar supplies both the hosted
page and the buyer's credential.

Use a single prepaid product, one price, and one visible license benefit
dedicated to this offer. Pin the [API version](https://polar.sh/docs/api-reference/2026-10/versioning)
to `2026-10`. Keep seller and support details, customer agreements, and
credentials outside this public repository.

### What the service needs from a merchant

Keep four operations behind one Rust interface. Only the Polar adapter
knows its field names, credentials, and network formats.

| Responsibility | What crosses the interface |
| --- | --- |
| Order | Open or find one checkout attempt. Read outstanding attempts and paid, disputed, or reversed purchases with stable identifiers, amounts, and times. |
| Key | Check the buyer's credential and identify the customer and offer it covers. |
| Term | Read and record the start attempt, first save, end, or closed outcome for one purchase. Repeating the same write leaves the same dates. |
| Refund | Request a full refund for one order and look up its outcome. |

Every operation distinguishes a confirmed result from an unknown one.
Prove the contract with a local substitute, then with the chosen
merchant. The controller and status page use only these results.

If Polar refuses the product, the next application would be to
**FastSpring**. It documents [checkout sessions](https://developer.fastspring.com/reference/createordersession),
[keys delivered on the receipt or in the portal](https://developer.fastspring.com/docs/license-key-fulfillments),
[order retrieval](https://developer.fastspring.com/reference/retrieve-an-order),
[writable order tags](https://developer.fastspring.com/reference/update-order-tags-and-attributes),
and [full returns](https://developer.fastspring.com/reference/create-a-return).
Test matching a key to its order, reading back term tags after a restart,
and all four operations before switching. Neither eligibility nor that
integration is proved. Build only one adapter for launch.

### Returning to a Wheel

The buyer obtains a [license key](https://polar.sh/docs/features/benefits/license-keys)
through Polar's [customer portal](https://polar.sh/docs/features/customer-portal/navigate-customers).
Link to that portal from the service. Polar sends its own mail and
verifies the buyer's email when they return. A buyer who closes the
checkout can retrieve or rotate the key there. A purchase starts without
waiting for a visit to the status page.

On the service origin accept the key only in the body of an HTTPS
form submission. [Validate it on the server](https://polar.sh/docs/api-reference/2026-10/license_keys/validate-license-key)
for the expected organization and benefit. Resolve the current purchase
from that customer, product, and verified order. Return only that
Wheel's status. No order selector, write access, or customer details.
Use the same check on another device. No service account, session
cookie, or outgoing mail is required (library record, 3).

Treat the key as private. Rate-limit failures, reject cross-origin
submissions, and use `Cache-Control: no-store` and
`Referrer-Policy: no-referrer`. Exclude keys and merchant responses
from URLs, storage, logs, statistics, and public pages. The merchant's
[public validation schema](https://polar.sh/docs/api-reference/2026-10/customer_portal/validate-license-key)
includes customer fields. Check what it discloses in the sandbox and
explain the risk of sharing a key before purchase. A failed merchant
check reveals no private data on the service and offers a retry and
the merchant's recovery route.

### One order, one payment, one Wheel

One Rust service reconciles a small set of purchases. Polar holds
the authoritative orders, refunds, and term dates. Local records are
replaceable. The service never charges a card, retries a charge, or uses
a browser return as proof. A buyer can see payment awaiting a first
turn, a running or interrupted Wheel, a pending refund, or an ended
period. Polar's order history remains available after local deletion.

1. **Admit one attempt.** Serialize admission. Count active and starting
   orders and outstanding checkout sessions against the fixed limit.
   Recheck Polar before opening sales after a restart. Use a short-lived
   browser nonce to recognize a repeated submit and return the same
   unexpired [checkout session](https://polar.sh/docs/features/checkout/session)
   only to its initiator. Put a random attempt reference in server-set
   session metadata. Verify it against the original session at Polar.
   One product, one unit, USD, immediate payment, no discounts, no
   reusable payment link. Use the merchant's expiration, normally 24 hours.
   Bound and rate-limit unpaid holds. An uncertain create blocks a
   retry until [session lookup](https://polar.sh/docs/api-reference/2026-10/checkouts/list-checkout-sessions)
   resolves it. Count confirmed sessions until the corresponding order
   is accounted for. Explain that an abandoned checkout can hold a slot.

2. **Read purchases at their source.** On startup and every minute,
   page through [orders](https://polar.sh/docs/api-reference/2026-10/orders/list-orders)
   for this product and check associated sessions and refunds. At the
   initial scale polling also handles a closed browser or a process
   interruption without a webhook receiver. Serialize by customer.
   Check the environment, organization, checkout, product and price
   identifiers, one item, paid status, USD subtotal of 9,300 cents
   before tax, zero discount, and no reversal. Reconcile one checkout
   to one paid order. Use its merchant order ID as the unique identity
   of the Wheel. Rereading it adds neither a runner nor paid time
   (library record, 4–7).

3. **Check access.** Require the [license grant](https://polar.sh/docs/api-reference/2026-10/benefit-grants/list-benefit-grants)
   for the correct customer and benefit. Polar issues a key per
   customer and benefit. Use the order to distinguish years. Keep at
   most one pending or active purchase for that customer. A later year
   needs a fresh order after expiry and starts a fresh count. A stale
   refund belongs to its original order. Warn against buying again
   to recover access. A duplicate paid checkout, a purchase outside
   admission, or a payment that cannot be honored requires a full
   refund. Never use a second payment to extend a term. Verify that
   the merchant prevents resubmission of a completed checkout. Two
   independent checkouts can still pay before the customer is known.
   Keep the earliest valid purchase and refund the duplicate in full.

4. **Record the start on Polar.** Use a reserved entry in the merchant's
   [customer metadata](https://polar.sh/docs/api-reference/2026-10/customers/update-customer)
   keyed by order ID. Preserve unrelated fields. One service writes it.
   Record only fulfillment state and dates, never a count or key.
   Before starting, write and read back a starting marker. After the
   first saved circuit, replace it with its UTC timestamp and the UTC
   anniversary in a single update. Read back before reporting success
   or continuing. The order and this record together authorize the
   term. Never derive it from a key's expiry, a later count, or the
   time the service comes back. Keep the key free of automatic expiry
   and device activation. The key permits a status check only.

5. **Resolve uncertainty before acting again.** After a timeout, reread
   the order and marker. Retry an unconfirmed term write with the
   same first save. If the host disappears during startup, honor any
   confirmed merchant term. If a starting marker survives but its
   save is lost, resolve outstanding writes before issuing a full
   refund for an unconfirmed term. Never start a second year
   to settle a doubt. Stop admission while merchant state is uncertain.

6. **Deliver or refund.** For an immediately paid checkout, use the
   merchant's original order creation time as a conservative start of
   the 24-hour limit. Verify this time against the successful payment
   at deployment. A delayed discovery never restarts the clock. At
   the deadline stop attempts, wait for the startup process to exit,
   and check for a valid save made before the deadline. Honor it if
   present. Otherwise mark refund due on the merchant record and
   refuse every subsequent start. Apply the same deadline to a missing
   grant. After an outage settle overdue orders first.

For a [full refund](https://polar.sh/docs/features/refunds) check existing
refunds and submit the order's remaining refundable net amount. Polar
returns the matching tax. Check the gross result. Revoke a benefit
only if doing so cannot affect a different paid year. On a timeout,
check the refund and order again before retrying. Keep the remedy
visible as pending until confirmed. Alert support on a blocked refund,
an ambiguous payment, a partial reversal, or a dispute. A confirmed
full reversal stops that order even if an earlier success arrives later.

### The end of a purchase

A restart reads the recorded end before admitting any work. A confirmed
term can continue to its known end during a merchant outage. At expiry
stop that Wheel and refuse further starts. Show the period as ended
while the record is available. Delete local Wheel state and personal
data within 24 hours of expiry or final refund. Keep no local copy of customer
details, keys, or billing records. Exclude runtime data, including
temporary files, from backups, snapshots, request logs, and crash
dumps. Recheck deletion at boot before serving anything.

The merchant keeps its own transaction history. After the term or
refund, reduce any extra fulfillment metadata to the opaque order
reference and closed outcome for the merchant's dispute period, then
remove it. Document the period at deployment. Ignore a historical
order beyond its last possible end when rebuilding. A late discovery
of an unresolved old charge goes to support. It never grants new time.

## What turns and what survives a failure

The service lives with the Wheel in `tools/hosted-wheel/`. The server
programs are Rust, following
[ADR 0002](../../adr/0002-machinery-built-for-escapewheel-org-is-written-in-rust.md).
Use the unmodified
[Prayer Wheel](https://weforge.build/nodes/seed.weforge.build/rad:z3V6mdzcLjXgLXF8PJ9e7HXZFkLJw)
turning library and executable from the same verified release. Version
0.1.0 at `af6a74f` supplies the interfaces below. Build from pinned
source with its license and checks. The public renderer and service
can be built independently. Rendering and publishing never query the
hosting service.

### The version of the Wheel

The authority is the site's canonical publication. Poll the seed's
public repository over verified HTTPS every fifteen minutes. Take
the two canonical refs together. Accept only a `pages` tip with the
publisher's exact subject `Publish main at <40 lowercase hex digits>`
and that source commit reachable from canonical `main`. Refuse an
unexpected ancestry change. A repeated publication is harmless.

The publisher already checks the source. The service validates just
the contract it consumes, without executing candidate code or parsing
unrelated entry or voice fields.

1. From the named source tree stage a nonempty `wheel/manifest` and
   the regular `wheel/<sha256>.xml` blobs it names. Use bounded reads
   and safe literal names. Refuse links, duplicates, unknown prayer
   files, a mismatched hash, or a failing `prayer-wheel check`.
   Keep the manifest order, names, and bytes.
2. In the corresponding `pages` tree read each served
   `faces/<face>/resources.json` and its local XML file. Reject an
   escaping path, missing file, or ambiguous face. Require exactly one
   served XML for each prayer hash and vice versa, comparing the
   actual bytes. Never count entry directories to infer the face set.
   At the December 12 check, publication `4531e1be` had 17 matching
   prayers. The status link to the manifest names the source commit,
   so the public site's polling delay cannot change its meaning.
3. Identify the immutable directory by the complete manifest digest.
   Recheck the publication before promoting it. If the digest has
   not changed, leave every runner alone. Otherwise prove a circuit
   with disposable state, then move runners in bounded groups.

Stop each runner before switching its directory. Keep the state and
end date. Show the version that last produced a save. If the new
release fails, switch back to the last verified one and report the
failure. A bad publication leaves that version usable. Without any
good release, close admission.

### One writer per purchase

Use one controller on the guest. It reconciles the merchant orders
against supervised processes on startup and each poll. Name each
process and private state directory from its verified order. Ensure
one writer per order through the supervisor and the program's state
lock. Give each runner read access to the fixed program and release
and write access only to its own state (library record, 1–3). Give it
no network or billing credentials. The web handler never accepts a
customer path or process name or runs arbitrary service commands.

**Starting the year.** The ordinary state file holds only the latest
save. Run a single circuit first so a delayed observation cannot change
the start date. With the pinned library, take `state::lock`, check
`state::load` for an existing first save, and otherwise call
`turn::turn` at the ordinary beat. A `Pace` implementation returns
false on the last rest of the circuit. With N prayers the Nth rest
follows the last read and save attempt. Test this against the pinned
program. Verify the resulting single saved turn and its timestamp
before writing the term to the merchant. A partial circuit, a missing
save, or a process exit alone cannot establish a start.

Keep the first save until the merchant confirms the dates. Retry
failed circuits only inside the startup window. Compute the end at
the same UTC date and time a year later, mapping February 29 to
February 28. After confirmation run `prayer-wheel turn` against that
state at the normal one-second beat. Limit the process lifetime to
the remaining term on every start or release change. On recovery
reconcile before starting. Never add time for a restart.

**What a count means.** The program verifies each file as it reads
it in order. A bad or missing file prevents a completed circuit.
The first completed circuit after a start is saved immediately.
Later saves are normally at least a minute apart. A graceful stop
saves outstanding work. A crash can lose turns. Show the actual saved
value, timestamp, and version, and whether the runner is up. A live
process can fail every circuit. Flag a stop, a bad save, or failure
to advance over a save interval plus two circuits and a poll.
Never extrapolate from elapsed time.

A count may go backward or disappear. If it drops between observations,
identify the regression and display the value actually available. If
unreadable or lost, stop the old writer and resume the purchase from a
fresh file. Keep a visible discontinuity and the date of the new
count. If history is unavailable, say so. A zero for the new run
says nothing about earlier turns. The paid end stays fixed.

### Capacity and host loss

Use the existing Pages guest under a distinct HTTPS name and exact
virtual host. Give the service a bounded resource allocation and its
own identity and storage, outside the publisher. Keep private traffic
out of static logs and statistics. Test that other hosts and aliases
cannot enter the service and that the service cannot write to the
public site, songs, or publisher. A service failure must leave the
free site usable. The guest was serving the site on December 12.
Its idle resources alone give no defensible admission limit.

At deployment measure the service with a small trial group of runners
alongside normal public traffic. Record the observed memory, CPU, and
disk use and public response, and choose a fixed small limit below
that measured capacity with headroom. Check the last place and the
next refusal. Close checkout if full, unhealthy, or unable to verify
payment. Keep checking earlier purchases. If even the small group
cannot run safely, keep sales closed and return the allocation decision
to the liaison. Extra privileged setup belongs to deployment.

After a host loss, stop or isolate the former host first. Start the
same service with empty storage and sales closed. Enumerate merchant
orders, open sessions, term records, and refunds. Honor original ends,
settle missed starts, and resume each active order once with a visible
loss of count. Do not copy a customer database or restore a runner file
from backup. Reopen only when the outstanding places are accounted for.

### What can wait

Leave out count backups, a restore tool, deletion journals, a second
copy of each observation, permanent high-water marks, and reconciliation
of lost circuits. No count history or exact total is promised. Keep
the single first save because it sets the paid year. Omit local
accounts, email delivery, a webhook receiver, and a load-test program.
Revisit polling and capacity if the small deployment outgrows them.
No second merchant integration is needed while the first works.

## How the releases can be verified

**Listening.** Develop against a seven-entry fixture without changing
the live catalog. Check the absent list, a missing entry, a face at the
right station without a song, duplicates, transposition, and a later
casting. Compare the HTML, Markdown, ordinary song pages, and Atom
enclosures. Exercise a first load without audio requests, keyboard
play, pause, seek, track change during a pending play, refused play,
a failed file and retry, and the final stop. Check navigation and
the position of the control at narrow and wide sizes, with script off
and with the face unavailable. Run `bin/check`. After both remaining
entries are live, publish from canonical `main` by
[the normal route](../../site.md#publishing). Verify the seven served
files, their order, and a complete listen on the published page. A
rollback removes the selection and republishes without taking down
any entry.

**Hosting.** Use simulated time, a local merchant substitute, and
the real runner in a disposable directory. Check an invalid, rotated,
or unrelated key, two buyers, a repeated checkout, a lost response,
a changed amount, and an order paid with the browser and controller
both gone. Verify the deadline, an interrupted first save, a lost
term write response, a leap-day start, a failed refund response,
and a reversal after a new purchase. Prove one payment, one runner,
and one unchanged term. Stop saves, remove the state, regress the
count, and replace the host with empty storage. Require an honest
display, continued service to the original end, and no restart after
a refund or expiry. Check local deletion and exclusion from backups.
Break a test prayer and try a release change during a circuit.

**Deployment.** Use the [versioned API schema](https://polar.sh/docs/openapi/2026-10.openapi.json)
for local fixtures. Planning and building require no merchant account.
The operator's single scheduled setup is opening and verifying the
account, with seller and support details. An early application can
settle eligibility sooner. Keep the [Polar sandbox](https://polar.sh/docs/integrate/sandbox)
and live credentials, products, and endpoints separate. Check the
price, tax display, markets, and payment methods. Test direct and
reused checkout links, the last place, and the next refusal. Verify
merchant email delivery, portal recovery and rotation, repeat purchase
by the same customer, and the effect of refunding an earlier order.
Prove the term can be read back after a fresh start and a grant update.
A failed contract check keeps admission closed.

**Opening the route.** Run the infrastructure checks and repeat the
purchase, return from another device, turn, failure, expiry, and refund
in the sandbox. Require merchant acceptance, the guest measurement,
and separation from the public site. Confirm the live configuration
and operating arrangements privately. Only then enable new orders and
publish the approved link. Check the live route without making a real
charge for a test. Keep evidence of the live route distinct from a
test sale. To withdraw, close admission first, reconcile outstanding
checkouts, and withdraw the link. Fulfill existing purchases or apply
the approved remedy.

**Delivery order.** Build the site's player and service in
escapewheel.org. The free selection can be enabled in its own
publication when the two remaining entries arrive. In parallel,
weforge-infra can prepare isolation, storage, and the HTTPS route
with sales closed. Its deployment pins the reviewed service build.
Give the public link its own publication once checkout is live.

The plan gives the expected build time for the first slice capable of
taking a real sale, distinguishing work from merchant review time.
If more than a few days, identify what dominates for the liaison.

Neither release depends on the other. The site change records the
home page's new relationship to the sequence alongside ADR 0019,
the service boundary alongside ADR 0012, and the new architecture
in the decision index. Its documentation covers maintaining the
selection, service operation, and recovery. Public evidence gives
versions, checks, and outcomes only.

## Outside review

On December 12, 2026, Gemini 4 Neon (High) reviewed the first draft.
The run's own transcript identified the reviewer. The revision
incorporates all eight groups of findings.

| Finding | Disposition |
| --- | --- |
| Unpublished material | Give the last two tracks by station and casting until the entries are published. |
| A later schema or a lagging site could break version selection | Check only the published XML and the manifest at the exact source revision. |
| A restore could reset a purchase or recover deleted data | Rebuild from merchant records. Exclude local customer data and counts from backups. |
| A delayed observation could change the term | Preserve the first save in a single-circuit run. The continuous run ends at the recorded anniversary. |
| Unpaid checkouts could consume capacity and changing parameters could duplicate orders | Count pending sessions, check the exact product and amount, and reconcile before reuse. |
| A reversal could stop the wrong year's Wheel | Each new order owns its own identifier and count. |
| A different browser or email spelling could lose a purchase | Use the merchant's verified portal and validate the recovered key on the server. |
| A narrow column, native replay, and incomplete twins could break listening | Give the control room, list the songs below the welcome, reset to 01 paused, and check links, search, voice, and agent discovery. Keep the exact length because the operator selected it. |

The initial draft explored direct processing. The operator chose a
merchant of record. After review the liaison simplified fulfillment
and access. The Polar contract and the first-turn protocol are the
author's technical choices. Their tests belong to the build.

## Library

The design needed a comparison of what customers can safely share
and how an interrupted purchase can be fulfilled without charging
again or starting another Wheel. The reading supports isolating mutable
state, recording a purchase once, and retrying incomplete work. The
browser and merchant rules come from the linked documentation, and
the first-turn boundary comes from Prayer Wheel's code. The library
was consulted. The passages and the distinction between their advice
and this design's judgment are in
`pentaxis93-library: citations/escapewheel.org/2026-12-12-wheel-revenue-design.md`.
The record lists no corrections.
