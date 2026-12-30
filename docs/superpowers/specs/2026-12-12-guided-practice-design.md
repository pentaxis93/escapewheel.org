# One station a day on the Escape Wheel

Slug: guided-practice

Home: escapewheel.org

Date: 2026-12-12

The operator deferred the course on December 16, 2026. [ADR 0030](../../adr/0030-guided-practice-has-a-separate-member-service-and-one-public-practice.md)
records the December 24 decision to archive this implementation and gives the tag.

## Intent

Anyone can follow the Wheel at [escapewheel.org](https://escapewheel.org/).
The sequence, faces, songs, and words remain there in full. A listener
who comes for [White in the Kiln](https://escapewheel.org/entries/2-calx/#song)
can go straight to Calx or follow the Wheel from the beginning.

The course gives a member a way to take up that practice one station
at a time. Every member starts with lesson 1, even years after the
first member joins. The lesson opens onto Isobar's face and its song,
*After the Squall*, on the free site. The member
tries an activity, has a question to write about in a private journal,
and can see the first day's work demonstrated. Marking the lesson
complete takes no written answer. Marrow comes next, at the earliest
on the following day. Someone who comes back a month later still
finds Marrow next.

The operator writes the lessons ahead of the members. The course
continues in one growing sequence. Checkout, registration, and sign-in
give access to the lessons, their guidance and videos, a personal
record of progress, and the journal. All prices buy the same service.
No claim is made for what the practice will bring about.

The public site introduces the course. Polar handles the sale and
renewal, subject to the checkout tests below. One shared service
checks membership and serves the guided lessons. It holds each
member's place and writing separately. Only page requests contribute
to the project's statistics.

## Non-goals

Leave the practice open, including the songs and the Wheel's sequence.
The kit has its own sale. This change adds no hosted Wheel per customer,
course platform, teacher access to writing, daily mail, or score.
It leaves the design of modules, reviews, and integration days for
later.

## The operator's decisions on December 12, 2026

At 17:35 UTC the operator chose a merchant of record to handle sales
tax and VAT and a quiet offer on Approaches, leaving the welcome to
its author. The operator chose a prepaid year of hosting because a
turn of the Wheel could be supplied without promising an effect.
The wheel-revenue design
(`docs/superpowers/specs/2026-12-12-wheel-revenue-design.md` at commit
`a2db027a`) records that offer. The requirement to make no claim of
an effect stands.

At 19:30 the operator opened the price to people of different means,
including those who pay nothing. At 19:42 the operator superseded the
free album sample and the prepaid term. One song gives a visitor a way
in. The US$0.93 kit makes a first purchase small. The subscription
follows, renewing monthly or annually at the subscriber's chosen amount.
The annual suggestion is US$93. Text in the operator's name must be
shown to them before publication. The song and kit belong to
`wheel-revenue`, whose narrowed design governs them.

At 20:19 the operator chose one station a day in the Wheel's sequence,
with its face, song, and a third public source then required for each
casting. The order and pace are difficult for a reader to assemble.
At 20:27 the operator settled
the form of the subscription. Generating an online course from the
growing site gives a short route to a first subscriber. It replaces
the proposed hosted Wheel per customer and its unnecessary complexity.
Expand the site section by section into lessons with videos. Keep the
Escape Wheel free and open source and the site free to grow. The
liaison answers and approves as envoy because the principles are settled.

At 20:47 the operator included the course in
wheel-statistics (`docs/superpowers/specs/2026-12-12-wheel-statistics-design.md` at commit `f012467843f1`). The project
measures the reach of its work across the channels it uses. Count
real page requests. The draft's single page with anchors could not
distinguish them.

At 20:53 approval waited for discussion. The **21:12 correction**
supersedes the public reader, local bookmark as the record of progress,
and repeating week of the first design. Zero is a purchase. Every subscriber
registers and signs in. One completed lesson at a time and at most
one new lesson a day are the rule of the practice. Tracking progress
lets each member keep their own pace. The operator keeps writing ahead
so the course can be open-ended. Journaling and other ways of taking
part give the course its value beyond the source pages.

At 21:19 the operator clarified the boundary. The open site is the
practice itself. Membership applies to the service that guides someone
through it. No part of the existing practice moves behind checkout.

At 21:34 the operator ruled out renting a course platform because
of recurring fees and lock-in. Compare self-hosted open-source
platforms before choosing what to build. An existing editor and
learning tools could improve the experience and save time while
keeping the course under the project's control. This supersedes
consideration of a hosted course platform at 20:27. The merchant
of record still handles sales.

At 21:50 the operator asked that later lessons be able to bring
earlier work together. A module could group several lessons. A review
or a day spent going through a whole pass could give a member time
to integrate that work while the author prepares the next casting.
This qualifies the 20:19 choice of one station a day. It sets the
order of the station lessons. The daily opening rule and the member's
record apply to lessons, including any later day with no casting
of its own. The first seven and the next station stay as chosen.

## What a lesson adds

On December 16 the operator made the face and song the public sources
for each lesson, as recorded in
[ADR 0032](../../adr/0032-cognitive-instructions-are-removed-from-published-pages.md).

The first seven lessons follow the second castings on the starter
album. The lesson number is a permanent position in the course.
A station number belongs to the Wheel.

| Lesson | Station | Casting | Song |
| --- | --- | --- | --- |
| 1 | 0 · Banishing | [Isobar](../../../entries/isobar/entry.toml) | After the Squall |
| 2 | 1 · Strength | [Marrow](../../../entries/marrow/entry.toml) | Sun on the Hide |
| 3 | 2 · Calcination | [Calx](../../../entries/calx/entry.toml) | White in the Kiln |
| 4 | 3 · Prāṇa | [Diastole](../../../entries/diastole/entry.toml) | First Taste of Morning |
| 5 | 4 · Dissolution | [Lamina](../../../entries/lamina/entry.toml) | Where the Current Turns |
| 6 | 5 · Apāna | [Efflux](../../../entries/efflux/entry.toml) | The Easy Drop |
| 7 | 6 · Separation | [Interval](../../../entries/interval/entry.toml) | Clear Across the Room |

Lead each station lesson with its number, station, casting, and two
ordinary links. For lesson 1 these open
[Isobar's live face](https://escapewheel.org/faces/isobar/) and
[After the Squall](https://escapewheel.org/entries/0-isobar/#song)
at the entry's song and words. Give the song its title. The entry
carries the recording, words, and credit. Label links that open a
new tab and use `noopener` and `noreferrer`. The face can remain in
view on another screen while the song plays. Closing either tab
leaves the lesson and any unsaved writing in place.

Each lesson adds a specific way to participate, a distinct journal
prompt, and an explanation grounded in the linked pages. For example,
the first activity can follow one glance at the time. Find the hour
below Isobar's line, the minute blade above it, and watch a crossing
of the bar. Listen to the opening of *After the Squall* with the dial
in view, then look again and notice which detail you find first. The
prompt can ask what you noticed on the second glance.
Another lesson can invite comparing a recurring figure in the words
and the dial. Supply a way to take part through text alone. No watch,
particular sense, playback, score, testimony, or submission is required.
These examples describe the design. The operator supplies the actual
lesson and prompt for each casting. Keep both links, teaching,
progress controls, and journal usable as ordinary HTML and forms
with script disabled.

### Teaching from the site

Give the day's work first. Deeper teaching is optional within the
lessons already open. Start with one worked introduction to Isobar
and a short demonstration. Expand the course in this order.

| Source | Example of what the teaching can add |
| --- | --- |
| [The door](../../../site/copy/door.md) | Work through a glance at the time, both links, a return to the lesson, and finding the next day. |
| [The method](../../../site/copy/method.md) | Trace a count across Isobar's dial and song and compare it with a position in Calx's letter wheel. |
| [Philosophy](../../../site/copy/philosophy.md) | Distinguish an observable recurrence from the maker's account of its significance. |
| [The Wheel](../../../site/wheel/0-hub.md) | Follow the clearing and charging strands and reconstruct their interleaving by station number. |

The first release needs the first row and all seven daily lessons.
Give each worked demonstration equivalent text, including what moves
and which controls are used. A failed video must leave the entire
lesson usable (library record, 2). Record a clean example session
with fictitious data, a live dial, and legible captions. Use the
existing browser and pinned video tools. Verify a silent H.264 MP4
with even dimensions, Main profile at level 4.0, `yuv420p`, and
`+faststart`. Check the stream, dimensions, and duration with
`ffprobe` and play the served video on a phone. Keep the song's own
release and the face renderer unchanged.

Check the demonstration against the [dial's account](../../../entries/isobar/crafting.md)
and the working itself. Keep commentary separate from the published
work. No added exercise speaks in a casting's name. Apply the
[voice reference](../../../craft/voice/voice.md) and
[companion](../../../craft/voice/voice-passages.md) to site copy,
explanation, and captions. Use the expository third person and plain
control labels. No imitation of the operator, private account, or
claim about an effect. For attributed wording on any surface, including
the listing, checkout, help, lessons, and captions, the liaison shows
the operator the exact wording and attribution privately before any
commit, upload, or publication, and again after a change. The home
page remains the operator's. No change under `craft/`.

## Keeping a member's place

The member chooses a named time zone before beginning. Show the
current date and the next midnight in that zone. Fix the zone at the
first opening. The service uses its own clock and the zone's calendar
rules, including daylight saving time. Traveling, changing a device
clock, and signing in on another device cannot change the date used
for the rule.

Keep the highest lesson opened, its opening date, and whether it is
complete. Earlier lessons are all complete by construction. The
member's home shows the current lesson, completion, the earliest day
for an available successor, and links to earlier lessons. Show a count of
completed lessons without a percentage or an end date. A new member
has no opening date and zero completed lessons.

| Choice | What the service does |
| --- | --- |
| **Begin** | With current access, open lesson 1 once and record today's date. |
| **Mark complete** | With current access, complete only the named, currently open lesson. Leave its opening date alone. Never open another lesson in this action. |
| **Open next** | Require current access, the named immediate successor in the released sequence, a completed current lesson, and a date strictly later than its opening date. Set that successor as current, incomplete, opened today. |
| **Read again** | Serve any opened lesson while access lasts. Leave progress alone. |
| Return after a break or renewal | Resume the same retained record. A gap earns no extra openings. |

For example, opening Isobar on Monday and completing it on Friday
allows Marrow on Friday. Even if Marrow is completed immediately,
Calx must wait until Saturday. A midnight between two openings
suffices. The interval is a calendar boundary, even on a short day.
On the autumn clock change, 24 hours can pass while the opening
date is still current. A timer of 24 hours fails in both directions.

Make opening and completion explicit submissions. Reading a URL,
signing in, paying, writing, watching a video, prefetching, and the
arrival of midnight never advance a member. Refresh the display
on return, focus, and date change by reading an uncounted progress
endpoint and updating the controls alone. Without script, refresh
at the next request. Check the rule again at the server on every
action. Use one transaction for the access check, expected
lesson and progress revision, calendar test, and write against that
member. Serialize access changes against the same record. A stale
form or competing device gets the resulting place, never an action
retargeted at a later lesson (library record, 4). After a lost
response the member can repeat the action safely. A backward clock
or absent publication cannot advance or reset the record. Alert the
operator on a publication fault and keep the last valid work usable.

## A journal only its owner uses

Offer the prompt in the lesson and a link to a separate writing
page for it, with a text field, **Save**, and a return to the lesson.
Keep the completion control on the lesson. Require current membership
and an opened lesson to write, including by direct request. One entry per
member and lesson can be revised or removed. Keep the date, lesson
number, and writing together. Read the journal in lesson order.
Only the owner can read, edit, export, or erase it. No teacher view,
staff impersonation, sharing, search by administrators, analysis,
training, personalization, or statistics. Progress contains no
indication of whether the owner wrote. No project participant reads
or uses another person's words.

Check ownership from the signed-in session at every operation,
including a direct request for one entry, the entire export, and
deletion. Enforce it in storage as well as in the service. In a shared
database use owner-scoped rows with a deny-by-default policy and an
application role that cannot bypass it (library record, 3). The
merchant, mail sender, and statistics process have no journal access.
Treat all writing as plain text. Escape it on display. Keep it out of
URLs, diagnostics, caches, request logs, and support tools.

Use encrypted transport, encrypted storage and backups, and separately
protected keys. Explain before sale and before writing that the
service can decrypt the words to show them to their owner. Access
controls and the project's rule protect them. The journal has no
separate writing key and offers no end-to-end encryption against
a compromised service or someone using the owner's unlocked session.
An exported copy is in its owner's care. Follow the
[storage](https://cheatsheetseries.owasp.org/cheatsheets/Cryptographic_Storage_Cheat_Sheet.html)
and [authorization](https://cheatsheetseries.owasp.org/cheatsheets/Authorization_Cheat_Sheet.html)
guidance when testing the service boundary.

Confirm a save only after durable storage. Check entry revision and
journal generation. On conflict preserve the submitted text for the
authenticated owner to reconcile with the newer revision. Handle a
failed write or size limit explicitly. No draft goes into browser
storage. Explain that only saved words survive leaving the page.
With script, warn before leaving unsaved text and before idle expiry,
save in place, and clear private text on session loss or sign-out.
Without script, give the expiry time and save warning with the form.
An expired submission fails visibly, without redisplaying private
words. A closed tab or expired session may lose unsaved work. Neither
writing nor saving can complete a lesson.

Offer a complete UTF-8 text export with lesson numbers, dates, and
the owner's words, independent of continued access to the lessons.
Require a fresh sign-in for export and erasure. Explain the effect
before confirming **Erase journal**. Remove every entry and invalidate
prior edit versions in one operation. Keep progress. A stale tab
cannot recreate an erased entry. Deleting a single entry has the same
protection. A later deliberate save can begin again.

When access ends, stop lesson and video access and new writing.
Allow the owner to sign in, read, export, and erase the journal or
request earlier erasure of the whole course record. Retain progress
and writing for one calendar year after the lapse. Show the exact
expiry in the account. The retention job sends one transactional
notice 30 days before expiry. Recheck the lapse before sending, retry
transient failures without duplicate notices, and record a bounce
without copying any writing or changing the deadline. A return within
that year resumes the record. Expiry or whole-account erasure clears
sessions, identity links, progress, and writing. A later purchase
then starts at lesson 1.

Explain the difference between ending renewal, erasing writing,
and closing the account. Require fresh authentication and explicit
confirmation that closure ends access immediately. Erase the local
record immediately and revoke the subscription, including renewal.
If the merchant is unavailable, retain only the reference necessary
to block reactivation and retry revocation to confirmation. Escalate
failure and remedy any further charge. An old grant cannot register
the member again. Explain separately what the merchant keeps for
billing. Never require renewal to recover or erase writing.

Expire backup copies within 30 days. Keep a separate, minimal record
of erasures and expired accounts until affected backups age out.
Before any restore serves traffic, replay deletions, enforce retention,
invalidate old sessions, and reconcile grants. Rehearse a restore
that spans erasure and a subsequent new entry. Only the new writing
can return. State both retention limits to the member.

## Generating lessons without publishing them

Use the site's Rust tools to resolve a private list of authored lessons
against the checked [domain files](../../site.md#the-wheels-domains)
and entries at one published revision. The public repository holds
the generator, service, public invitation, and invented fixtures.
Keep actual lesson text, prompts, demonstration files, and release
bundles in protected storage outside this repository, including its
history, build outputs for the public site, and public test artifacts.
The public build needs no private input, network, or merchant access.

1. For each new lesson the operator supplies its permanent number,
   activity, prompt, teaching, and sources. For a station lesson
   also require the station, full entry slug, and expected casting
   position. Resolve the names and links from the site. Select one
   casting per station in order by `seq`. File order
   groups the strands and puts Dissolution before Prāṇa. The feed
   and previous and next links also give the wrong course order.
   Exclude seeds and [unplaced faces](../../../site/wheel/apart.toml).
2. Every station lesson requires the exact kept face and a song with
   lyrics for its casting. Check the clean source checkout against the
   live Pages revision. Verify the served face page, the entry and its
   song anchor, and the audio enclosure's byte count and SHA-256.
   A sibling or an unpublished recording cannot fill a gap.
3. Produce a versioned private bundle of the guidance, verified links,
   and any teaching media. Keep its source revision, reviewed contents,
   and file digests in a private release inventory. Check the bundle
   as a member in staging. Activate all parts together. The public site
   remains the source of the face and song.
4. Preserve each released lesson number and any casting assigned to
   it. Append consecutive lessons only. Track the next station from
   the last station lesson, independently of lesson numbers and any
   later grouping. In the present sequence lesson 8 is station 7,
   Samāna. The numbered stations now run from 0 through 57. Follow
   any further numbered stations in order. A new pass starts at 0
   only by an explicit editorial decision at the end of the sequence
   with a newly authored lesson and a new lesson number. Never infer
   a return from the last available file or from arithmetic on a date.

An edition identifies a release of the materials. A correction or
new video changes that edition while the lesson's identity, progress,
and journal association stay fixed. Publishing a new site entry
alone creates no lesson. Compare the selected sources on each site
release and flag changes for review. Regenerate affected material
together, following the [site's correction rule](../../adr/0014-the-site-keeps-nothing-that-is-no-longer-true.md).
Keep a verified fallback. Once a member has opened an appended
lesson, a rollback must preserve its identity and any work already
done. Restore compatible materials or repair forward. Never shrink
the sequence beneath an opened lesson.

## What stays on the public site

On [Approaches](../../../site/copy/approaches.md) place a quiet link
to `/practice/` beside the kit, outside the guarded quotation about
prayer wheels. Give the same route through their Markdown twins.
The public page explains the open practice, the service, terms,
checkout, sign-in, and help. Accept a direct visit. Keep the free
song, the kit's one-time terms, and the route to running the Wheel at
home. Neither purchase requires the other or starts marketing or
daily lesson mail. Explain the sign-in and account notices separately
from the merchant's transactional mail.
Coordinate the paragraph with `wheel-revenue`. If the kit is still
closed, put the course beside the song and add the kit link later.

Reserve `practice` in the renderer's top-level names (`WRITTEN_FIRST`).
Use ordinary site copy, links, search, footer, colophon listing,
sitemap, `llms.txt`, and a [complete twin](../../adr/0009-agents-are-first-class-visitors-and-the-site-serves-them-at-full-depth.md)
for this page. With the offer absent, omit it from all those places.
When sales pause, keep a route for existing members and omit checkout.
Leave Atom, the welcome, and the prayer wheel manifest alone.

Use ordinary links with no referrer and no tracking parameters.
A separate course origin serves all authenticated pages and their
resources, including video. Keep guidance, prompts, and private
media off the public site, twins, search, discovery files, and
merchant downloads. The public offer, a receipt, and a shared
lesson address confer no access.

## Counting pages without counting members

Follow the statistics design and plan at commit `4d49f69f`, at
`docs/superpowers/specs/2026-12-12-wheel-statistics-design.md` and
`docs/superpowers/plans/2026-12-12-wheel-statistics.md`.
The public offer and its twin count together as `/practice/`. The
face still counts with its entry. Following a song link counts
only the entry request that actually arrives. A fragment
or a play does not make a new page.

The approved collector design recognizes four site hosts and sums by
path. Declare one course origin in `site/site.toml` and the matching
infrastructure configuration. Add its host to the internal referrer
rule. Reserve `/course/` and its descendants against public site
output. On the course host admit only `/course/` for the reading
index and `/course/lessons/<number>/` for canonical positive decimal
lesson numbers without leading zeros. Keep the introduction within
lesson 1. Serve 200 only for an authorized reading of a released
page. No wildcard success page. Reject other hosts and spellings.

Use the existing Pages proxy as the course host's front end. Route
requests over an authenticated private connection to the separately
isolated service. Keep the counts route and the filtered, nonblocking
loopback stream to the collector local to that proxy. Do not forward
the course cookie to counts or the site. Give the service no writer
on the counts store. Rate-limit sign-in by challenge, destination,
and overall sender budget, and private actions by member. Never use
the country value as a visitor address.

The public site's checked settings include the highest lesson number
with a Statistics row. Prepare rows as a batch before activating the
corresponding lessons. Generate stable anchors and neutral labels
such as **Lesson 1** in the HTML and twin. An unused row means zero
readings and promises no release. Link rows to absolute course URLs.
The service checks access on arrival and returns a missing page
with a route back for an unused number. Preserve path keys
and zero twin counts for the course. Use that origin in any HTML,
script, or counts Markdown links for those keys. Keep historical rows.
Increasing the range uses ordinary site publication, never a new
collector deployment. Check the live anchor before activation.
Do not advertise protected pages in the sitemap or search.

Count only a successful reading GET (200 or 304) at the serving
proxy, once. A denied request to the same URL returns a redirect or
an error, never a 200 sign-in form. Exclude all other paths and
methods before collection. In particular exclude sign-in, receipts,
account and progress endpoints, actions, journal pages and exports,
help, webhooks, media, and errors. A completion POST is never counted.
A subsequent reading GET counts in the ordinary way. Never create
a page or redirect just to measure a click.

Use the same country handling at the edge, address disposal, hourly
aggregation, classification, rotation and witness rules, publication
thresholds, and common files. Filter the course stream at its source.
Pass only the permitted request fields, using the canonical path and
referrer host alone. No raw access log, query, cookie, authorization
field, body, session, purchase, member key, time zone, place, or
writing reaches the collector. No joins with course or merchant
records. Never derive completions, unique members, paths, or return
visits. Counts can reveal a visit to a little-used lesson. Explain
that limit on the public offer and in the member's reading index.
Have the operator approve any change to the Statistics copy.

Superseded in part on 2026-12-19: the course's pages no longer show the
Witnesses link or fetch `/counts/pages.json`, following the site's
footer. The reading index still explains the small-count limit and links
to Statistics. [ADR 0028](../../adr/0028-the-site-s-statistics-are-drawn-from-its-own-server-s-requests-and-identify-no-visitor.md)
gives the reason. The text below is kept as it was.

Use the same two totals per page and the same **Witnesses** footer
link, for example to `/statistics/#page-course-lessons-1` on the
public site. Provide the common `/counts/pages.json` on the course
origin too. Fetch it without credentials, redirects, or referrer,
with no device state. Keep the text link usable without counts or
scripts. Count neither the fetch nor a private record. Preserve the
common start from zero, no backfill, and service during collector
failure. Coordinate the route, country support, shared fixture,
and rows with `wheel-statistics` before enabling course counting.

## Selling and delivering the membership

### Choosing what to host

Choose **one small shared service**. The first member needs one
reading sequence, a journal, and a way back. The operator needs to
add a lesson about every day. Compare the work from a drafted lesson
to a member actually opening it, including upkeep. Prefer a supported
setting or plugin over carrying a fork. The comparison on December 12
checked documentation and source. It makes no claim to a timed
installation or a live integration.

**Moodle** has the strongest case for reuse. It offers accounts, a
[visual editor](https://docs.moodle.org/503/en/TinyMCE_editor),
manual completion, and [restrictions on the previous activity](https://docs.moodle.org/503/en/Restrict_access_settings).
An author could duplicate a page, edit the day's text and media, and
set the restrictions in the course. Its [date condition](https://github.com/moodle/moodle/blob/31c2114d7d7317918e647206b9df2bc6979cf120/public/availability/condition/date/classes/condition.php#L103)
tests a configured time. The [relative date plugin](https://marketplace.moodle.com/plugins/availability_relativedate)
can delay from enrollment or activity completion. Neither is the
date the member chose to **open** the last lesson. A delay from
Friday's completion of Monday's lesson would hold Marrow back on
Friday. A delay from enrollment lets a backlog accumulate.

Moodle has supported [enrollment](https://moodledev.io/docs/5.2/apis/plugintypes/enrol)
and [availability](https://moodledev.io/docs/5.3/apis/plugintypes/availability)
extensions. To use it, connect Polar grants and revocations, record
explicit openings atomically, and enforce them for pages and files.
The [Diary plugin](https://marketplace.moodle.com/plugins/mod_diary)
supports teachers reading and grading entries. An owner-only journal
with independent access after lapse needs different controls.
Disable or isolate [individual activity logs](https://docs.moodle.org/503/en/Logs)
and still provide the common counts. Maintain the [PHP and database
deployment](https://moodledev.io/general/releases/5.3), scheduled
jobs, and plugin compatibility through security updates.

**Frappe Learning** offers a [block editor and student preview](https://docs.frappe.io/learning/course-creation/adding-a-lesson/adding-simple-content).
Its [sequential access setting](https://docs.frappe.io/learning/create-a-course)
is close. The [lesson rule](https://github.com/frappe/lms/blob/87bf090fb8a196be77e4be80cc85e3ea43d67d8c/lms/lms/utils.py#L2133)
uses order and completions. [Progress](https://docs.frappe.io/learning/others/course-progress-calculation)
can follow time on a page or completion of media and exercises.
The course needs an explicit acknowledgment and a separate daily
opening. Its [note permissions](https://github.com/frappe/lms/blob/87bf090fb8a196be77e4be80cc85e3ea43d67d8c/lms/lms/permissions.py#L423)
retain moderator and administrator access. Use of [framework hooks](https://docs.frappe.io/framework/user/en/python-api/hooks)
would require proving those changes across the reader, files, and
API, plus Polar enrollment, export, erasure, and the statistics
boundary. Its [installation](https://docs.frappe.io/framework/user/en/installation)
adds the framework, Python and Node tooling, database, Redis, and
workers to maintain together.

**A shared service** gives up both visual editors and takes on
sign-in, access control, and journal safety. It can reuse the site's
checked entries and Rust tooling and fit the existing service and
reverse proxy deployment. Budget for a private database, mail, media,
security updates, monitoring, and tested restores. The deciding
work in both platforms remains the course's own opening rule,
private writing, Polar integration, source verification, and
aggregate counting. Building just those pages and controls avoids
maintaining a second publishing system and auditing its other routes
on each upgrade. This is the shortest route identified that preserves
the terms. No upstream fork is part of it.

Give the author a private Markdown template for a station lesson
with the next number, station, and valid casting choices.
The operator supplies the selection and writing once. Generate the
face and song links, preview the actual member page privately, show a diff,
and release after review. Keep versions with the private materials.
This public repository keeps only the template and generator.
Prove the routine by having the author prepare a subsequent lesson
without editing HTML, changing settings, or deploying new code.
Previews, accessible media, and optional questions fit this practice.
A quiz can serve as a private question to consider. Scores, stored
answers for a teacher, and passing requirements have no role.

### Choosing the merchant

Use [Polar as merchant of record](https://polar.sh/docs/merchant-of-record/introduction)
for checkout, taxes, renewal, and the course grant. The seller already
needs Polar for the kit. Test the uncertain part first, a recurring
purchase at a price chosen by the buyer, including zero, before
committing to deployment.

The earlier comparison considered a hosted school and a second merchant.

- [Teachable](https://support.teachable.com/en/articles/11682451-create-and-set-up-your-course)
  supplies enrollment, progress, and lesson compliance. Its
  [pricing plans](https://support.teachable.com/en/articles/11682476-price-your-products)
  describe school-set subscriptions and free enrollment. Its
  [release schedule](https://support.teachable.com/en/articles/11682465-drip-content)
  runs from enrollment or a fixed date. Even with prerequisites, after
  a month away several dates have passed. Completing lessons in order
  could open several on one day. A hosted school is also excluded
  by the 21:34 decision.
- [Gumroad](https://gumroad.com/pricing) is a merchant of record with
  [memberships](https://gumroad.com/help/article/82-membership-products)
  and [chosen prices](https://gumroad.com/help/article/133-pay-what-you-want-pricing)
  on a zero-price tier. Its guide gives a US$0.99 positive minimum.
  It still needs the same course service, another seller setup, and
  proof of both renewals, identity, grants, cancellation, and recovery.
  If Polar declines or fails proof, evaluate Gumroad first, including
  its [product rules](https://gumroad.com/prohibited). Bring the
  findings to the liaison before changing merchant.

### What the buyer sees

Only the public offer and its twin give the two checkout links, beside
the terms. Explain the two public links in a station lesson, the guided
activity, journal, teaching and video, registration by purchase email,
daily limit, and continuing sequence from lesson 1. State what is
available on joining, how to return, and how the journal is protected,
exported, and erased. Give sign-in, cancellation, and a durable help
address. Make no prediction about how far a member will get.

Use two [recurring products](https://polar.sh/docs/features/subscriptions/introduction),
each with one [custom price](https://polar.sh/docs/concepts/products)
and one hosted [checkout link](https://polar.sh/docs/features/checkout/links).
Attach a dedicated [custom benefit](https://polar.sh/docs/features/benefits/custom)
to both with the sign-in link and help. The kit grants neither product
nor the benefit.

| Interval | Suggested USD | Editable preset in cents | Minimum in cents |
| --- | ---: | ---: | ---: |
| Year | $93.00 | 9300 | 0 |
| Month | $11.00 | 1100 | 0 |

The [2026-10 schema](https://polar.sh/docs/openapi/2026-10.openapi.json)
checked December 12 admits `ProductPriceCustomCreate` on
`ProductCreateRecurring`. It describes a zero minimum as accepting
zero and gives a normal positive USD floor of 50 cents. Confirm the
actual boundaries and whether zero requires payment details. Disclose
them with the suggestions. This is a sale. No donation, trial, coupon,
or manual grant takes the place of checkout.

Display the chosen amount, currency, taxes, total, interval, and
renewal terms before commitment. The term starts at subscription,
even if the member starts later. Renew at the chosen price, including
zero, until canceled. State the actual retry and grace rules and
access after cancellation. To change price or interval, end renewal
and subscribe again after the term. This can mean waiting a year
even at zero. Offer assistance to end a zero term immediately on
request, confirm revocation first, then allow a new purchase on the
same account. Verify what the portal permits and the scope of any
setting before changing it. Preserve the kit's controls.
[Custom prices are excluded from plan changes](https://polar.sh/docs/features/subscriptions/manage).

Keep the [one active subscription limit](https://polar.sh/docs/features/subscriptions/introduction)
and verify its scope. Warn before checkout and in the benefit that
a second purchase can bill separately, especially under another
address. Provide a route back for existing members. Do not promise
that two links prevent every duplicate.

### From checkout to sign-in

1. After checkout, confirmation and the benefit point to the course.
   Anyone with a lost receipt can use the same sign-in link from the
   offer. Polar's [portal code](https://polar.sh/docs/features/customer-portal/navigate-customers)
   signs a buyer into Polar. Its preauthenticated portal link starts
   from a member already signed in to our application. Neither route
   documents proof of identity supplied back to the course. Keep
   that portal for billing and cancellation.
2. Send a short-lived, single-use code only to an established account
   or the purchase mailbox of an eligible customer. Populate pending
   registrations from verified events and current course grants.
   Expire unused invitations and allow a rate-limited lookup of an
   exact customer when a notification is late or missing. Trim input,
   follow the merchant's verified address comparison rules, and send
   only to the address on record. Never guess at aliases. Limit
   requests before lookup and delivery, even for an unknown address.
   Use a transactional sender with tested delivery, expiry,
   retry limits, and bounce handling. Keep responses uniform. Bind
   the code to its sign-in attempt, store only a protected verifier,
   invalidate earlier codes on resend, and consume it atomically.
   No code, session, or journal data in links or logs. Test delayed
   mail, an unavailable sender, and recovery on another device.
3. For registration require control of that mailbox and verify the
   resulting purchase at the merchant. Match the seller, individual
   customer, course product, order including zero, active subscription,
   and dedicated course grant. Recheck the match when consuming the
   code. Require no historical checkout link or session ID. A return
   URL, receipt, or unverified address alone proves nothing. Bind the
   merchant's stable customer ID once to one internal member. Use
   unique constraints so simultaneous registrations converge.
4. Sign in a returning owner against the established local account.
   Keep the login address independent of subsequent billing changes. A
   payment notification or altered billing email can never transfer
   a journal. Hold conflicting links for private resolution. Require
   verification of both old and new login addresses for a change,
   invalidate sessions, and retain the same customer ID. Never join accounts by
   similar addresses or release writing on a support request. Explain
   that continued control of the mailbox matters. Sign-in, reading or
   exporting the journal, erasure, and account closure work independently
   of merchant availability for active and lapsed owners alike.

Use [server-side sessions](https://cheatsheetseries.owasp.org/cheatsheets/Session_Management_Cheat_Sheet.html)
with a rotated opaque identifier in a secure, HTTP-only, host-only
SameSite cookie confined to the course. Set idle and absolute expiry,
invalidate on logout, and protect writes against cross-site requests.
Keep the service on its own origin, with no third-party content.
Use private, no-store responses and no referrer. Check identity,
current access, and the opened lesson on every reading and media
request, including ranges and direct links. Only the opened prefix
is available. A private file store has no public asset route. Explain
that bytes already viewed or saved cannot be recalled.

### Keeping access current

Use verified [customer state events](https://polar.sh/docs/api-reference/webhooks/customer.state_changed)
to trigger a fresh [customer state](https://polar.sh/docs/api-reference/customers/state)
read. Verify signature and timestamp against the original request,
separate sandbox from production, and durably queue only a deduplicated
refresh for the relevant customer. Discard the payload. Resolve from
the merchant's current state, serializing refreshes per customer.
Reconcile periodically in the background to cover missed notices.
Budget the interval against the seller's measured quota and the
accepted delay in learning of revocation. Test both before sale.
Reserve calls for registration, explicit rechecks, and term boundaries.
Retry transient failures with bounded backoff.
Never let an old event restore a revoked grant.

Keep the minimum necessary purchase references and a bounded local
access decision. Invalidate it on a verified change notice or a
reconciliation showing loss of access. A transient lookup failure
alone leaves a verified grant usable through its established term
or grace boundary. Never extend that boundary without fresh proof.
If access is uncertain, pause lesson delivery and new writing,
explain the retry, and preserve the record. Check again on recovery.
Retention runs from confirmed loss of access, never from a network fault.

Follow [subscription and benefit state](https://polar.sh/docs/concepts/orders-and-subscriptions).
Cancellation at term end preserves the paid or zero term. Allow
failed-payment grace only while the seller's verified settings and
grant permit it. Restore on recovery. Revoke on immediate cancellation,
final failure, or expiry. A surviving valid subscription still gives
access when a duplicate ends. A new qualifying term on the same
account restores the existing place within retention. No payment
event advances progress.

If a confirmed sale fails to deliver, restore the service or end
renewal and return the full affected charge through the merchant.
A [refund](https://polar.sh/docs/features/refunds) alone can leave a
subscription running. Check previous refunds, remaining amount,
taxes, final settlement, and revocation separately. For a failed zero
order end the subscription without a payment. Apply the same remedy
to a duplicate while preserving the intended order. Leave kit orders
and other customers alone.

## Release and verification

The home is `escapewheel.org`. It supplies the public pages, Rust
generator and shared service, tests, and release procedure. Record
the public and private boundary, course generation, and counting
in an [architecture decision](../../adr/0001-escapewheel-org-records-the-decisions-of-its-public-face-here.md)
and README index with the site change. Update the site reference,
specimen, and publishing instructions. The `weforge-infra` part
provides the course origin, isolated runtime, storage, backups, mail
and merchant configuration, and the counting extension. Record the
cross-repository agreement in the statistics contract and the
corresponding decision records. Keep host details and secrets private.
The operator supplies the lessons and verifies the merchant account.
No hosted Wheel process, license key, learning platform, or daily
mail schedule is needed.

### First prove the sale

The seller completes verification and payout setup, confirms rights,
and obtains acceptance for this course under Polar's
[acceptable use policy](https://polar.sh/legal/acceptable-use-policy).
Spiritual services receive closer review. Describe what stays free,
the actual membership, and the chosen-price sale. Kit acceptance is
insufficient. Check [fees](https://polar.sh/resources/pricing) at
small amounts and on refunds. Return any unsustainable term or
restriction to the liaison.

Use a separate [sandbox](https://polar.sh/docs/integrate/sandbox)
and invented lessons first. Prove the path through to a usable first
lesson, including interrupted enrollment (library record, 1).

1. On **each** cadence complete checkout at zero, at the smallest
   accepted positive payment, below the suggestion, at it, and
   above it. Try a value between zero and the floor. Verify amount,
   currency, tax, interval, order, subscription, and grant. Record
   the card requirement at zero. Abandonment, failed payment, a kit
   order, and an unrelated benefit give no lesson.
2. Observe an actual renewal on each cadence at zero and a non-preset
   positive price. In sandbox first verify that the seller can
   [move the period end](https://polar.sh/docs/features/subscriptions/manage)
   of a disposable custom subscription near enough to observe its
   cycle. If unavailable, seek merchant-assisted acceleration of
   the real sandbox cycle. Without that proof keep sales closed and
   bring the limitation to the liaison. Verify the next date,
   unchanged price, charge or absence of charge, grant, and continued
   access. Neither simulated events nor creating a free subscription
   through the API prove this.
3. Exercise simultaneous purchases within and across cadences,
   a kit buyer, different addresses, and a switch after cancellation.
   Check the limit and any effect on the kit. Demonstrate duplicate
   resolution, failed delivery, and the refund remedy. Observe
   cancellation, actual retry and grace settings, recovery, final
   failure, and immediate revocation. Test both a late and a lost
   event, reconciliation, and recovery after merchant downtime.
   Verify that resubscribing after lapse preserves the customer ID
   and place. If it changes, stop for a verified rebinding design.
   Test immediate termination at zero, portal controls, altered
   billing and sign-in addresses, and closure during a live term
   with a delayed revocation.

A failed proof keeps **both** sales closed. Give the liaison the
evidence. Preserve the price choice including zero. No live test
purchase, substitute price, or manual enrollment.

### Prove the service and publication

- **Generation.** Test the seven selections and an appended eighth.
  Reject gaps, reordered or replaced lessons, wrong siblings, seeds,
  unplaced faces, altered audio, broken links, missing faces or songs,
  absent activities or prompts, and an incomplete bundle. Compare
  generated links with the canonical site. Verify stable identities
  through a correction, new lesson, failed release, and rollback.
  Build with invented material and inspect the whole public output
  for leakage. Run `bin/check` and the infrastructure checks.
- **Access.** Try a lost receipt, another device, two members at
  different places, a former member, a shared address to a lesson
  or video, sign-out, expired sessions, mail loss, and duplicate
  or replayed actions. Check protected responses, caches, history,
  range requests, and failure paths. A member can reach only their
  own records and the lessons they have opened.
- **A day.** Test the named transitions against a controlled clock.
  Include two devices submitting together, midnight, daylight saving
  changes, a backward clock, time away, early completion, late
  completion, and reopening an older lesson. Test lesson 7 to 8
  without a reset. A later joiner always starts at 1. No opening
  happens from a GET. Use keyboard, a narrow phone, and desktop,
  with and without script and with media unavailable. Ask an
  unfamiliar reader to join, find the face and song, take part,
  complete without writing, and resume after a gap.
- **Writing.** Save and revise on two devices. Test stale drafts,
  session expiry, and failure before and after commit. Compare the
  full export with the saved text. Test individual and whole erasure,
  a stale save after erasure, lapse, renewal, expiry notices and
  their retries, account expiry, and restoration from a backup.
  Verify owner isolation at both service and storage, absence from
  logs and support tools, and key recovery. Test sign-in and export
  during merchant downtime. Check the no-script save and expiry paths.
- **Statistics.** In both repositories test the same requests and
  expected counts. Include two members reading one lesson, a reload,
  an offer twin, a face, an unauthorized request, a progress action,
  an export, and a video. Check the source stream, store, public
  files, page rows, and footer against the privacy boundary using
  distinctive fictitious data. Check absent counts, collector
  failure, and no counting before the common start. Check absolute
  course links, zero twin counts, internal referrers, an unreleased
  number, a new range of rows, and two users from the same country
  requesting codes. Returning to a tab creates no extra reading GET.
- **Capacity.** Measure a burst of zero and positive checkouts,
  returning readers, code resends, grant changes, simultaneous video
  and journal traffic, and a failing dependency. Check actual
  merchant, mail, storage, database, and bandwidth limits. Bound
  work per request, member, and queue. Reserve capacity for existing
  members, cancellation, recovery, the public site, and the kit.
  Rate-limit abuse equally across prices. At the tested safety limit
  pause both new sales at the merchant and on the offer. Account for
  in-flight orders. Neither a purchase nor a retained account reserves
  a dedicated worker or server.

### Open, update, and withdraw

At `7a0e2e51` on December 12 the seven live songs matched their
entries. A second check at 21:35 UTC against the same source
confirmed the face links and audio bytes. Verify all seven faces and
songs again against one live source revision before activation. The kit's
sale can proceed independently. Have the operator's seven lessons and
first demonstration ready.

The supply of new public work sets the pace of publication. At
that revision stations 7 through 10 had only their first castings
and no songs. Stations 11 through 57 had no castings. Lesson 8
therefore needs a complete published casting at station 7, including
its own face and song. Writing a lesson alone cannot supply it.
Before opening, verify with the operator a feasible schedule for
the next public castings and lessons, including every dependency
for lesson 8. Track readiness privately against the earliest possible
opening dates from launch, independently of member records. Escalate
a threatened gap while there is still time to publish. Never skip
a station, substitute an incomplete casting, or repeat a week.

If publication fails, preserve completion, earlier lessons, and
journal access. Withhold an unavailable next control, show a service
notice and help when the next lesson is due, and promise no date.
Treat an eligible opening that cannot be honored as failed delivery.
Pause new sales and restore or apply the remedy above. This is
incident handling. Keep it out of the invitation.

Stage the protected service and bundle with sales closed. Test final
delivery with restricted accounts and the real release materials.
Check the deployed origin, mail route, private storage, counting,
and help. Compare the live seller settings, URLs, and final checkout
summaries for both cadences up to commitment. Publish the verified
invitation from canonical `main` by the [normal route](../../site.md#publishing).
Recheck the live journey from Approaches, its twin, and a direct
visit. Verify the free song, kit, and public practice independently.

For each update stage and verify first, activate one complete edition,
and check existing and new members. On failure retain the last
accurate service and restore or repair the promised materials.
To withdraw, disable both checkout links and products, resolve
outstanding sessions, and remove sale links everywhere. Test old
links. Archiving products can leave renewals running. Continue
fulfillment or end renewals explicitly, honor outstanding terms,
and remedy undelivered service. Keep help, owner export, and erasure
available through retention.

Delivery is complete when a member can buy on either cadence, sign
in, take up and resume the guided lessons, keep and recover private
writing, and end renewal. Keep separate evidence of sandbox purchases
and live routes checked up to commitment. Record the tested revisions,
release checks, and limits. Keep raw merchant responses, customer
data, private links, lesson materials, and operational details out
of public evidence.

## Answered from silence

These are the liaison's choices as envoy on December 12, 2026.
The middle column accounts for each earlier answer about the public course
after the operator's 21:12 correction and 21:19 clarification.

| Earlier answer and its reason | Disposition | What holds and why |
| --- | --- | --- |
| On December 12, 2026, at 19:45 UTC, the liaison suggested US$9.30 a month, one tenth of the annual suggestion. | The operator superseded the monthly suggestion on December 13, 2026, at 03:33 UTC. | Suggest US$11 a month and US$93 a year. The earlier monthly amount read as gimmicky. US$11 and US$93 are both odd, slightly unusual whole numbers. |
| Begin with the album's seven second castings, wait for their public parts, repeat, and describe the limit. The album gave a whole circuit. | Keep the seven and readiness check. Drop repetition and its sales language. | They lead naturally from the album. Each now has its own authored lesson in an open-ended course. |
| Add consecutive stations at a circuit boundary without a promised timetable so the reader can finish a circuit. | Keep the order and absence of promised dates. Drop the boundary. | Append new lessons to the same sequence for everyone. The operator writes ahead. |
| Begin personally, preserve earlier days, and impose no report, penalty, or catch-up after a gap. | Keep with explicit completion. | Continuity matters. A simple acknowledgment preserves it without testing an experience. |
| Practice first, with optional teaching through the door, Method, Philosophy, and the Wheel, starting with one demonstration and complete text. | Keep | A worked example can open quickly and the sources give the teaching its order. |
| Demonstrate without imitating the operator. | Keep | The live materials can show the work. |
| Direct route beside the kit on Approaches and in its twin, with independent enrollment and the welcome left alone. | Keep | The kit gives a natural route and the operator owns the welcome. |
| Polar with a shareable static reader and portal files for quick fulfillment by one seller. | Keep the conditional seller, sign-in link, and help. Drop the public reader and portal lessons, downloads, and updates. | A purchase at zero still requires membership. The service enforces access and pace. |
| One bookmark with a manually adjustable browser place to minimize stored data. | Keep one way back. Drop manual position, local storage, and arbitrary browsing. | The same account must enforce progress on every device. |
| Prove the whole sale and renewal including zero, disclose the positive floor, close both links on failure, and consider Gumroad first on refusal. | Keep | All prices give the same practice and a second merchant offers another route. |

The liaison supplied the following answers for the revised design.

| Choice | Reason |
| --- | --- |
| Give every lesson a journal prompt. Allow completion without writing. | Participation is invited and never becomes a test. |
| Only the owner sees, exports, or erases the journal, including erasure of the whole. | It is private writing tied to a named member. |
| Count reading pages across members under wheel-statistics. Exclude progress, journal, account, and sign-in activity. | Statistics measure reach without identifying anyone. Individual records identify their owner. |
| Link the public face and song. The operator adds guidance, an activity, and a prompt at every station. Start with the seven, then station 7. A new pass requires new lessons. | The practice remains open and the authored path gives membership its value. |
| Open by choice after completion and a later date than the previous opening, in a fixed member zone. No credits. | One opening a day holds across travel, devices, and gaps. |
| Encrypt at rest and enforce privacy in the service. No separate writing secret. Explain the limits. | A second secret burdens members, risks permanent loss, and rules out potentially faster platforms. |
| Disclose one year of retention after lapse, earlier erasure, export, and expiring backups. | A member can return or retrieve writing without indefinite storage. |
| Use Polar subject to proof and Gumroad with the same service as first fallback. | No platform examined combines the required price and pace. The kit already needs this seller. |
| Use one service on its own origin and a short-lived sign-in code to the purchase address. The liaison asked for the simpler of course and merchant sign-in. | Polar's code authenticates the portal alone. An independent sign-in also protects access to writing during merchant outages. |
| Keep the public offer at `/practice/`, protect the lesson sources, and extend counting to nonpersonal reading paths. Keep the home here with a part in weforge-infra. Prove the price before deployment. | Protect the open site and private records and test the main uncertainty first. |

## Outside review

Gemini 4 Neon High reviewed the initial design for a public reader.
The revision for page counting addressed seven findings. The revised design keeps the duplicate remedy,
stable lesson identity through updates, editorial boundaries, tests
of retries and capacity, attribution and privacy safeguards, phone
and tab checks, and integration beside the kit. The earlier tests of
public lesson files and a local place give way to tests of access,
private releases, and durable progress. The earlier review preceded
the statistics amendment and the membership correction.

Gemini 4 Neon High reviewed the membership design in one round. The run record confirms the model. The reviewer asked for
revision before planning and verified the ten earlier dispositions
and the private references. The 21:34 request to compare self-hosted
platforms arrived after dispatch. That comparison was added in
triage and retains the shared service. The eight findings were
handled as follows.

| Finding | Disposition |
| --- | --- |
| Transport, counting links, daily updates, and limits were underspecified. | Keep the proxy and collector together, reserve the paths, prepare public anchors in batches, and rate-limit independently of country. |
| The public sources for lesson 8 and beyond are incomplete. | Verify each lesson's face and song and the supply schedule before launch and handle a missing due lesson as an incident. |
| A five-minute grant timeout would suspend service during merchant downtime. | Keep verified terms bounded by revocation and expiry. Reconcile in the background. Keep owner recovery independent. |
| Unsaved text could be lost on completion or refresh. | Give writing its own page, refresh controls alone, and state what a form can preserve without script. |
| Code issuance, a lost checkout, and changes of address could compromise enrollment. | Limit delivery to known or verified eligible addresses. Verify purchase records, bind a stable customer, separate billing from login, and test a return. |
| Shortening the sandbox cycle, changing terms, and closing an account needed explicit outcomes. | Require real renewal evidence, test portal scope, allow ending a zero term early, and block reactivation on closure. |
| Retention notices had no delivery rule. | Give the retention job one advance notice with a retry rule. Keep marketing and daily mail out. |
| Merchant sign-in remained ambiguous and the private reading summary was stale. | Choose course sign-in and correct the private summary to account for all four readings. |

The [implementation plan](../plans/2026-12-12-guided-practice.md#outside-review)
records the subsequent review of the 21:50 clarification, including
the distinction between a station and a lesson.

## Library

How should enrollment, isolation in a shared service, and competing
updates work so members keep their own place and writing across
failures and devices? The library was consulted. The four passages
and the limits of their application are recorded in
`pentaxis93-library: citations/escapewheel.org/2026-12-12-guided-practice-design.md`.
The record lists no corrections.
