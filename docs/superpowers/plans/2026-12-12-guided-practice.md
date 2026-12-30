# Guided Practice Implementation Plan

The operator deferred the course on December 16, 2026. [ADR 0030](../../adr/0030-guided-practice-has-a-separate-member-service-and-one-public-practice.md)
records the December 24 decision to archive this implementation and gives the tag.

> **For agentic workers:** Use superpowers:executing-plans or
> superpowers:subagent-driven-development within the assigned task.
> Read the order, shared rules, and the linked design before starting.
> Steps use checkbox (`- [ ]`) syntax. Keep progress in the task record.

**Goal:** A member can join at a chosen price, including zero, start
with Isobar, and return on any device to the next day's work and
their own private journal.

**Architecture:** The free site supplies every station's public
materials. A Rust tool makes a private edition of the guidance. One
service behind the Pages proxy serves it and keeps accounts, progress,
and writing in PostgreSQL. Only successful reading requests enter
the existing statistics stream.

**Tech Stack:** Rust 1.98.1 in the home, 1.98.0 in infrastructure, Cargo, `site`, Axum, Tokio, SQLx with
PostgreSQL, Chrono and chrono-tz, server-rendered HTML, browser
JavaScript, the existing Playwright driver, FFmpeg, NixOS, Caddy,
and the conditional Polar integration. Follow
[ADR 0002](../../adr/0002-machinery-built-for-escapewheel-org-is-written-in-rust.md)
and weforge-commons
[ADR 0014](https://weforge.build/nodes/seed.weforge.build/rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY/tree/docs/adr/0014-weforge-writes-its-programs-in-rust.md).
Keep decisions and new test programs in Rust. Shell joins commands.

---

December 12, 2026. Slug: `guided-practice`. Home: escapewheel.org.

**Spec:** `docs/superpowers/specs/2026-12-12-guided-practice-design.md`

## Order and time to the first member

Start the [sale proof](../specs/2026-12-12-guided-practice-design.md#first-prove-the-sale)
and the supply check immediately. A sandbox renewal at the buyer's
own price is the earliest useful test of the merchant. Start the
clock on both intervals together. In parallel, get an invented
lesson from a private file to a signed-in reader, prove a return
on another device, then cover the writing, sale, and recovery paths
that can be needed on the first day.

Budget **24–36 working days to open** for one implementer with prompt
review and the external inputs available. Allow 4–6 for generation
and the day's rule, 6–9 for grants, registration, and the reader,
4–6 for the journal, closure, and the public site, 6–9 for the
isolated service, backups, and counting, and 4–6 for integration,
rehearsing the sale, and opening. These are engineering estimates,
including fixes and both rigs' checks. The largest uncertainty in
that work is proving identity, revocation, and private recovery
across failures. Authoring, seller clearance, and the observed
renewal cycles run alongside it. Hosting capacity, a transactional
sender, short-lived backup storage, and independent recovery storage
still need selection and proof in D2. **There is no calendar upper bound
while those are outstanding.** In particular, an annual renewal
without an accelerated cycle could take a year. Return that obstacle
to the liaison immediately. A working sandbox adapter cannot open sales.

| Order | Work | Condition to proceed |
| --- | --- | --- |
| Start together | D1 merchant, D2 lessons and capacity, 1.1–1.8 on fixtures | No production change. Run the first enrollment trial as soon as 1.6 works. |
| Finish the home | 1.9–1.11 | Integrate the statistics and checked site readers. Merge with the offer absent. |
| Deployable service | 2.1–2.6 | Pin Part 1 and build on the merged statistics proxy, collector, and country support. D3 proves the whole sandbox journey before a live deployment. |
| Open | D4, D5, D6, D7 | Provision, prepare public rows, activate one verified private edition, then open both links together. |
| Keep the promise | D8–D11 | Start the next lesson before opening. Rehearse recovery before any restore. Deliver timed retention work ahead of the first possible notice. |

Each rig has one build chain and one part. The Mayor can make both
parts' tasks now. Dispatch Part 1 first. Part 2 takes its source
and fixture from Part 1's merge. The numbered D tasks below belong
to those same parts, separately labeled `deploy`, outside the two
build chains. Track them from the start, including their deadlines.
The first member can join at D7. Keep later work open to its own
proof. A merge alone never turns on a sale.

### Dependencies on other changes

- wheel-statistics (`docs/superpowers/plans/2026-12-12-wheel-statistics.md` at commit `f012467843f1`) owns the
  counts contract, stream, country handling, and common start. On
  December 12 its infrastructure Part 2 was still building with
  seven tasks remaining at handoff. Its Parts 3 and 4 supply edge
  and site support. Use the existing fixture while waiting. Hold
  integration with the corresponding files until merged, and public
  activation until the common start and Statistics publication.
  Neither reinstate a historical count nor create a second collector.
- wheel-revenue (`docs/superpowers/plans/2026-12-12-wheel-revenue.md` at commit `f012467843f1`) shares the seller
  and the paragraph on Approaches. The sandbox token is still with
  the operator. Check the additional permissions for subscriptions,
  customer state, events, orders, and remedies privately before D1.
  The kit proof cannot establish the recurring sale. The kit can
  open independently, and neither sale requires the other.
- The checked site reader supplies the kept faces and songs. Confirm
  the seven selected castings against one live revision in D2 and D6.
  In the approved sequence lesson 8 needs a complete public casting
  at station 7, Samāna, with its own face and song. Require a feasible
  continuing publication schedule at D6, including that casting.

## Shared rules and interfaces

Read the [design](../specs/2026-12-12-guided-practice-design.md)
beside each task. A worker in weforge-infra uses the home paths in
its requirements. Each task gives its files, first failure, change,
and passing check. Run the named check before and after the change,
inspect the diff, and commit each passing increment. Use the task
title as the subject in the home. Apply the infrastructure repository's
area prefix there. Serialize heavy checks with
`flock /var/mnt/scratch/heavy-run.lock`. Run one Nix command at a time.
Check that `free -m` shows at least 1 GiB available before using Nix.
Stage new flake sources before evaluation.

Use invented inputs, clocks, senders, and merchant replies in builds.
No real lesson, private link, operational address, purchase reference,
credential, or member data in Git, diagnostics, test reports, or
public evidence. No private file under the site tree, build tree,
or Nix store. Keep private operational configuration in the
infrastructure repository through its declared secret procedure.
Keep attributed words private until the liaison has shown the
operator the exact text and attribution, again after every change,
before any commit, upload, or publication. Obtain operator approval
of Statistics copy. Follow the design's voice and demonstration
rules. Preserve the welcome, guarded quotation, feed, prayer wheel,
watch bytes, song release, vendor tree, and craft.

| Boundary | Producer and consumer | Agreement |
| --- | --- | --- |
| Edition | `course-author` → `course` | Version 1 inventory, immutable numbered lessons, source revision, reviewed digests, and relative file names. Private staged directory. |
| Member | `course` and its worker → PostgreSQL | Migrations shipped with the binary. Separate migration, runtime, and job privileges. No public database port. |
| Reading | Pages → `course` | One configured HTTPS origin. Authenticate the upstream connection both ways. Keep counts local to Pages. |
| Counting | Pages → statistics → both readers | Contract 1, same keys and thresholds. Share `tools/frames/fixtures/course-counts/` at the pinned home revision. |
| Activation | Home → infrastructure | Pin the reviewed Rust source and lockfile. Only approved materials go through the private edition channel. |

## Parts

### Part 1: escapewheel.org, generate the lessons and serve each member's course

This rig owns the public invitation, source checks, private authoring
tool, shared Rust service and migrations, browser behavior, and counts
contract. Work on `main` through a patch, Tasks 1.1–1.11 in order.
Done when the patch is merged, `bin/check` passes on invented inputs,
the real database suite passes in isolation, and Part 2 can package
the service and fixture. D1–D3, D5–D8, and D10 carry the home's operational
work. Read the shared rules above for every task.

**Requirements**

1. Resolve and verify the chosen public sources. Produce, preview, append, and correct complete private editions without changing lesson identity or exposing guidance.
2. Enforce explicit completion and at most one new opening on a later local date, independent of station metadata and device.
3. Register through a verified sale on either cadence, sign in safely, and keep access current across duplicate, late, lost, or failed requests.
4. Isolate each owner's writing in storage and the service. Support durable edits, recovery, export, erasure, closure, and the retention boundaries.
5. Serve accessible lessons, optional video with equivalent text, and ordinary forms. A failure of media or script leaves the practice usable.
6. Keep the site open. Provide the invitation, twins, safe discovery, and the shared counts and anchors without exposing private paths or records.
7. Document and prove the release, rollback, incident, and withdrawal routines with the offer absent by default.

#### Task 1.1: Separate lesson identity from the Wheel's sequence

**Covers:** 1, 2

Add `tools/course` to `Cargo.toml` and `Cargo.lock`. Create
`tools/course/Cargo.toml`, `src/lib.rs`, `src/edition.rs`, and
`tests/edition.rs` there. Use `course` as the package. Put the site
dependency behind an `author` feature for the authoring binary.
Keep it out of the server binary. Use this model in `edition.rs`.

```rust
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct LessonNo(pub std::num::NonZeroU32);

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Casting {
    pub seq: u32,
    pub slug: String,
    pub position: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Source {
    Station(Casting),
}

pub fn successor(open: Option<LessonNo>, released: &[LessonNo]) -> Option<LessonNo> {
    let n = match open {
        None => 1,
        Some(LessonNo(n)) => n.get().checked_add(1)?,
    };
    released.get((n - 1) as usize).copied().filter(|id| id.0.get() == n)
}
```

- [ ] Start with this test in `tests/edition.rs`.

```rust
use course::edition::{LessonNo, successor};

#[test]
fn an_append_keeps_the_same_predecessor() {
    let ids: Vec<_> = (1_u32..=8).map(|n| LessonNo(n.try_into().unwrap())).collect();
    assert_eq!(successor(None, &ids), Some(ids[0]));
    assert_eq!(successor(Some(ids[6]), &ids[..7]), None);
    assert_eq!(successor(Some(ids[6]), &ids), Some(ids[7]));
    assert_eq!(successor(Some(ids[6]), &[ids[7]]), None);
}
```

- [ ] Validate the entire ordered prefix before exposing its IDs.

Persist the lesson number as the permanent key. Compare each released
number and source to the previous inventory. Reject gaps, substitutions,
duplicates, shortening, unknown variants, and overflow. Confine station
readiness and sequence checks to the `Station` branch. Advance the
station cursor only there. Allow a new pass only by an explicit
editorial instruction after the last numbered station. The approved
first seven use the second casting, then station 7. A correction can
replace content or video under a new edition. Give the progress and
journal tests consecutive IDs with no station data at all. A later
module can reference a set of IDs, and a later source variant can
have its own readiness rules. Build neither now.

Verify: `cargo test -p course --test edition` starts red on the missing
module and passes for 1–8, a correction, and all invalid prefixes.
Confirm that progress takes only the list of IDs.

#### Task 1.2: Generate and verify one private edition

**Covers:** 1, 5, 7

Under `tools/course/` add `src/bin/course-author.rs`, `src/author.rs`,
`src/inventory.rs`, `templates/station.md`, `tests/author.rs`, and
`tests/fixtures/author/`. Register the binary with
`required-features = ["author"]`. Reuse `site::check::check`,
`source::wheel_order`, `source::settings`, and `song::served`.
Read the [lesson table](../specs/2026-12-12-guided-practice-design.md#what-a-lesson-adds)
and the [author's routine](../../course.md#prepare-a-lesson-privately).
Start with a synthetic checked site in the form of
`tools/site/tests/common/mod.rs`.

- [ ] Expect a wrong sibling and an altered recording to fail even
  when their station and byte count look right.

Read a private Markdown file with TOML between two `+++` lines,
then exactly one nonempty Activity, Journal, and Teaching section.
An invented header for the fixture is

```toml
number = 1
kind = "station"
seq = 0
slug = "0-example"
position = 2
sources = ["/method/"]
```

Resolve the slug in `Checked.entries`, require the kept face, verify
`facts.number`, and compare `facts.face` against `wheel_order` of
`Checked.parts` with `None` for unplaced faces. Convert one-based
position to the checked zero-based index once. Sort stations by
`seq`, skipping seeds. Require the kept face, song metadata, and
nonempty lyrics from the checked source. Refuse missing links,
unsafe markup, raw HTML, and off-site assets. Resolve titles, the
two absolute practice links, and approved teaching sources from this
revision.

- [ ] Exercise the actual commands against temporary private directories.

Add `tools/build-course.sh` now. Follow `tools/build-tool.sh` for
local copy or compute-client fetch after building the requested
binary with `--locked --release -p course`. Select the `author`
feature for `course-author`. Build from the source revision named by
live Pages. Require every course binary to exit 2
with usage and no side effects when called without arguments. Run the fetched tool locally. Set
`PRIVATE` to a protected directory outside the repository and
`SITE` to the clean checkout of the published revision.

```sh
sh tools/build-course.sh course-author
target/bin/course-author new --root "$PRIVATE" --site "$SITE"
target/bin/course-author preview --root "$PRIVATE" --site "$SITE"
target/bin/course-author verify --root "$PRIVATE" --site "$SITE"
target/bin/course-author pack --root "$PRIVATE" --site "$SITE"
```

`new` suggests the next number, station, and valid choices without
overwriting a file. `preview` renders with the member template and
shows the edition diff locally. `verify` requires a clean source
checkout matching the served Pages revision. It checks each face
page, entry, and teaching source against that publication, confirms
the title at the song anchor and the audio source, and verifies audio
length and SHA-256 with a full fetch. Inject the transport and publication proof for
tests. `pack` repeats verification, records source and reviewed file
hashes, and atomically renames a complete temporary sibling into a
new immutable directory. Reject symlinks, traversal, extra files,
output under the checkout, and incomplete media. Bind review to the
digest of the previewed contents. A changed input requires review
again. No unsanitized path, text, or response in errors.

Verify: `cargo test -p course --features author --test author` fails
first on the missing command, then proves all seven selections, an
invented eighth, the swapped strand order, both practice links, and
the Activity, Journal, and Teaching sections. Cover the wrong sibling,
missing face or song, missing live song anchor, and mismatched audio
digest, along with stable correction and untouched previous output
after interrupted packing.

#### Task 1.3: Make an opening and a completion atomic

**Covers:** 1, 2, 4

Create `tools/course/src/{place,store,clock}.rs`,
`tools/course/migrations/0001_members.sql`,
`tools/course/tests/place.rs`, `tools/course/src/bin/course-db-test.rs`,
and `tools/test/course-db.sh`. Add a `db-test` feature for that
test binary only. Extend `tools/build-course.sh` for `course-db-test`
with `db-test`, and for the production `course` with neither feature.
Test with invented data on the local host after fetching.

- [ ] Express the [transition table](../specs/2026-12-12-guided-practice-design.md#keeping-a-members-place)
  with an injected UTC clock before writing persistence.

```rust
use chrono::NaiveDate;

pub fn may_open(opened: NaiveDate, complete: bool, today: NaiveDate) -> bool {
    complete && today > opened
}

#[test]
fn friday_completion_does_not_cost_an_extra_day() {
    let mon = NaiveDate::from_ymd_opt(2026, 12, 14).unwrap();
    let fri = NaiveDate::from_ymd_opt(2026, 12, 18).unwrap();
    assert!(!may_open(mon, false, fri));
    assert!(may_open(mon, true, fri));
    assert!(!may_open(fri, true, fri));
    assert!(!may_open(fri, true, mon));
}
```

`members` has a random UUID, a unique seller/customer binding, a
separate unique login, a verified access boundary, and a nullable
confirmed lapse. `places` has one row per member, a revision, a
nullable IANA zone, current number and date, and a completion bit.
Require the three nullable fields together and completion false
when absent. Store numbers as positive bounded `bigint`. In a
transaction lock the member first, then its place. Lock the active
edition for shared reading through commit. Sample the service clock
after locking. Check the current grant and session, submitted
revision, requested verb and number, release, and local date.
Use `successor` for Begin and Open next. Begin fixes the validated
zone. Complete changes the named incomplete lesson's bit alone.
Bump the revision on change. On replay or a stale form return the
current state without retargeting. Unknown releases leave the last
edition usable and raise an alert. Never write on GET.

- [ ] Make two real connections contend at barriers on the same row.

`tools/test/course-db.sh` uses `initdb` and `pg_ctl` on a new private
temporary cluster with a local Unix socket only. Pass its path, never
a caller's database URL, to the test binary. Stop and clean it on exit.
Require the PostgreSQL tools locally or through `nix shell` using
the revision in `tools/song-release/ffmpeg-pin` with `#postgresql`.
Mirror `bin/check`'s 1024 MiB available-memory guard before that fallback.
The binary migrates as owner, tests as the constrained roles, and
fails if it cannot connect. Keep this explicit integration check
beside `bin/check`. No silent skip or production connection.

Verify: `cargo test -p course --test place` and
`sh tools/test/course-db.sh` fail first on missing state and then
show one winner for competing opens, loss of a reply, revocation
during an action, and a missing edition. Check a late completion,
travel, a backward clock, both daylight changes, a skipped local
midnight, a month away, 7 to 8, and a late joiner at 1.

#### Task 1.4: Bind a verified purchase and reconcile the grant

**Covers:** 3, 4

Add `tools/course/src/{merchant,polar,jobs}.rs`,
`migrations/0002_grants.sql`, `tests/grants.rs`, and
`tests/fixtures/polar/` under the package. Extend the database test
binary. Use the design's [merchant rules](../specs/2026-12-12-guided-practice-design.md#choosing-the-merchant)
and [grant lifecycle](../specs/2026-12-12-guided-practice-design.md#keeping-access-current).
Pin the API schema used in D1. Validate its fields with invented
responses before using the live adapter.

- [ ] Reject a kit order with a real-looking customer and no course grant.

Require a matching environment, seller, individual customer, product,
order, subscription, and dedicated benefit. Match their identifiers
across records. Accept zero. Never use a receipt or a browser return
as proof. Maintain one row per subscription and count any surviving
valid grant. On term cancellation retain access to the boundary.
Admit grace only with current proof. Stop immediately on verified
revocation, expiry, or final failure. Set the lapse once, from
confirmed loss of the last grant. Never extend a term on timeout.
Uncertain access stops new writing and lesson reads, preserves the
account, and offers a retry. Recovery clears the lapse.

- [ ] Force a crash before and after queue commit, and during a refresh.

Follow [Polar delivery verification](https://polar.sh/docs/integrate/webhooks/delivery)
on bounded original bytes with the matching secret, signature, and
timestamp. Deduplicate by environment and delivery ID with a bounded
replay window. Commit only a refresh key and version before returning
HTTP 202. Discard the body. Invalidate the affected cached decision on
verified change. Serialize lookups per customer with a lease and
version check. A new event during a lookup leaves the key due for a fresh read.
Discard a stale result. Apply a current result under the same member
lock as opening and closing. Use this due queue pattern for the
worker, with leased rows reclaimable after a crash.

```sql
CREATE TABLE refresh (
    customer_key text PRIMARY KEY,
    revision bigint NOT NULL,
    due_at timestamptz NOT NULL,
    leased_until timestamptz,
    lease_generation bigint NOT NULL DEFAULT 0
);
CREATE INDEX refresh_due ON refresh (due_at);
```

Partition sandbox and production by deployment. Claim in bounded
batches with `FOR UPDATE SKIP LOCKED`, increment a lease generation
on claim, and require that generation and revision on acknowledgment.
Reconcile missed changes independently of events with jittered,
bounded backoff. Set the cadence from D3's measured call budget,
reserving calls for enrollment, explicit checks, and term ends.
A routine failed poll alone preserves previously verified access
through its existing bound. Refreshes can coalesce. Each revocation
must survive separately (library record, 2).

Verify: `cargo test -p course --test grants` and
`sh tools/test/course-db.sh` first reproduce a stale grant overwriting
a revocation, then pass duplicates, missing and out-of-order notices,
reclaimed leases, delayed responses, outage at expiry, grace, recovery,
wrong seller, invalid signature, and a second valid term.

#### Task 1.5: Authenticate the purchase mailbox and returning owner

**Covers:** 3, 4

Create `tools/course/src/{auth,mail,session}.rs`,
`migrations/0003_login.sql`, `tests/login.rs`, and extend
`src/bin/course-db-test.rs`. Read [From checkout to sign-in](../specs/2026-12-12-guided-practice-design.md#from-checkout-to-sign-in).
Use a test sender recording synthetic deliveries in memory.

- [ ] Fail the first test on a consumed code accepted twice.

Use a uniform response to a code request. Trim as the verified
seller comparison permits. Apply challenge, destination, and sender
limits before any exact lookup, including misses. Prefer the
established login. Send only to the recorded mailbox of that owner
or a verified eligible purchase. Expire pending invitations.
Generate single-use random codes with a cryptographic RNG. Store
only a keyed verifier tied to a random attempt, purpose, expiry,
and attempt limit. Resend invalidates the previous code. Bind the
attempt to the requesting browser. Bound mail retries and report
bounces privately without codes or addresses in logs.

On first consumption recheck current eligibility and mailbox with
the merchant, then consume once and bind atomically. Use unique
constraints and check both keys after a conflict. An ambiguous
match goes to private resolution without granting access. A billing
change never changes login. Require confirmation at both the old
and new login mailboxes and invalidate every session on change.
Authenticate a returning owner locally, even during merchant failure.

- [ ] Exercise the session on another device and after logout.

Use [server sessions](https://cheatsheetseries.owasp.org/cheatsheets/Session_Management_Cheat_Sheet.html)
with a rotated opaque random handle and a protected digest in
storage. Set `__Host-course` with `Path=/`, Secure, HttpOnly,
SameSite=Lax, and no Domain. Check the exact Origin where supplied
and a session-bound form token for all browser writes including
login and logout. Allow same-origin forms without script. Start
tests at 10-minute code validity, five tries, 30-minute idle and
12-hour absolute sessions. Require new, purpose-bound proof for
export, deletion, and closure. Polling does not renew idle time.
No sign-in or billing action writes progress.

Verify: `cargo test -p course --test login` and
`sh tools/test/course-db.sh` pass races, resend, expiry, late and
lost mail, aliases, a conflicting address, duplicate registration,
lapse, a lost receipt, merchant downtime, and identical public
responses for known and unknown addresses.

#### Task 1.6: Serve the first lesson and a return on another device

**Covers:** 1, 2, 3, 5

Add `tools/course/src/{main,http,reader,media}.rs`,
`templates/{index,lesson,sign-in}.html`, `assets/{course.css,place.js}`,
and `tests/reader.rs`. Reuse the lesson renderer for the author
preview. Build `course serve`, `course migrate`, `course worker`,
and `course activate`. Read private configuration from protected
files. Refuse missing keys, mixed environments, or a startup with
unapplied migrations. Keep the migration role out of the web unit.

- [ ] Request lesson 2 and its video before Begin and expect denial.

`GET /course/` shows progress, the count completed, fixed zone,
local date, next midnight, due date, and earlier links. Calculate
the next actual date boundary in that zone. A new member chooses
a named zone before Begin. Serve `/course/lessons/N/` only for
canonical decimal N in the released and opened prefix. Require
authenticated current access for both pages and all lesson resources.
Redirect to sign-in or return 403 for denied reads and 404 with a
return route for an unused number. Use private, no-store responses,
no referrer, same-origin assets, and no third-party content. Apply
authorization to HEAD, partial content, errors, and every range.
Resolve media by inventory key with no general file route.

`POST /progress/begin`, `/progress/complete`, and `/progress/next`
take the expected lesson and revision. Redirect after the transaction.
`GET /progress/` only refreshes controls on focus, return, and
date change. A GET never opens a lesson. Use normal forms without
script. Supply labeled new-tab links with `noopener noreferrer`,
text-only participation, prompt, teaching, equivalent video text,
and a separate journal route from Task 1.7. Leave the text intact
on video failure. On a missing due successor, retain earlier access,
show the design's incident notice and help, and alert the operator.

- [ ] Interrupt activation at each stage and submit an opening concurrently.

Verify the full inventory and review digest before activation.
Stage read-only content outside the web root and switch a single
database pointer under the edition lock. Record the greatest opened
number durably with openings. A fallback must preserve every
released ID and its source. Repair forward with compatible materials
if necessary. Never let a rollback strand a journal or reset a place.

Verify: `cargo test -p course --test reader` and
`sh tools/test/course-db.sh` show a denied deep link first, then
a valid Begin, completion without writing, no second opening today,
and a second device at the same place. Assert no access on shared
media links, prefetch side effects, range bypass, or stale edition.
Run the invented enrollment portion of D3 as soon as D1 permits.

#### Task 1.7: Protect writing through conflicts, erasure, and lapse

**Covers:** 4, 5

Create `tools/course/src/{journal,export}.rs`,
`migrations/0004_journal.sql`, `templates/journal.html`,
`assets/journal.js`, `tests/journal.rs`, and extend the database
test binary. Follow [the journal contract](../specs/2026-12-12-guided-practice-design.md#a-journal-only-its-owner-uses).
Keep this route out of the reading index's namespace.

- [ ] Try reading or replacing a second owner's row as the runtime role.

Use `journal_entries(member_id, lesson, saved_at, revision, body)`
with a composite primary key and a separate per-owner journal
generation. Encrypt the storage and its backups in Part 2.
Use a non-owner, non-superuser runtime role without `BYPASSRLS`
or membership in the owner role. Apply
[PostgreSQL row security](https://www.postgresql.org/docs/current/ddl-rowsecurity.html)
to entries and journal state. In each transaction set the owner from
the validated session with transaction-local `set_config`. Bind it
as a parameter. Check ownership in the service too.

```sql
ALTER TABLE journal_entries ENABLE ROW LEVEL SECURITY;
ALTER TABLE journal_entries FORCE ROW LEVEL SECURITY;
CREATE POLICY own_entry ON journal_entries TO course_web
  USING (member_id = nullif(current_setting('course.member', true), '')::uuid)
  WITH CHECK (member_id = nullif(current_setting('course.member', true), '')::uuid);
```

Prove missing context, a reused connection, and another member's
key return no other writing. Grant no read privilege to support,
statistics, mail, or merchant workers. Give expiry only a narrowly
scoped removal operation. Keep writing out of progress and logs.

- [ ] Save competing edits at the same revision, then erase and retry.

Serve a separate plain-text form and return link at `/journal/N/`.
Store one dated entry for each opened lesson. Lock the owner,
generation, and entry in that order. Require access and an opened
lesson on save. Compare both expected generation and entry revision,
including absence for creation. Acknowledge only after durable commit.
Escape output. On a conflict show the authenticated owner both
versions for reconciliation. Report size and storage failures
explicitly. Never redisplay private text on session loss.

List in lesson order. Provide a complete UTF-8 download in that
order including lesson numbers and dates. Permit owner reading,
export, and deletion after lapse. Require fresh authentication and
confirmation for erasure, fresh authentication for export. Delete
one entry or all and advance the generation in the same commit
with the removal marker in Task 1.8. An old tab cannot recreate an
erased entry. A fresh form can. No change to progress.

Warn about idle expiry and leaving unsaved text, save in place,
and clear private DOM on logout, session loss, and history return
until verified. Store no drafts in browser storage. Give the
no-script form its expiry and a plain warning that only saved words
survive. Explain the service's ability to decrypt, its limits, and
the owner's care of exported copies here and before checkout.

Verify: `cargo test -p course --test journal` and
`sh tools/test/course-db.sh` show the unprotected read fails the
test first, then pass owner isolation, conflicting saves, a lost
commit reply, rollback, exact multiline Unicode export, stale tabs
after either erasure, a deliberate new entry, and expiry during save.

#### Task 1.8: End access without losing an owner's recovery rights

**Covers:** 3, 4, 7

Add `tools/course/src/{account,removal}.rs`,
`migrations/0005_removal.sql`, `templates/account.html`, and
`tests/removal.rs`. Extend `jobs.rs`, `journal.rs`, `merchant.rs`,
and the database tests. Read the design's closure and restore
paragraphs before changing the first deletion path.

- [ ] Lapse an account, return within the year, and close during a
  merchant outage. Fail if an old grant can re-register it.

Record the confirmed loss instant and compute one calendar year in
UTC, clamping February 29 to the last day of February. Display the
exact instant and the member's local equivalent. A verified return
before that deadline resumes the same record. Check expiry before
any access or reuse, independent of the later scheduled job. A
confirmed new term after expiry begins at 1. Never start the clock
on a lookup failure. Separate ending renewal, erasing writing,
and closing the account in copy and actions.

Require fresh proof and explicit confirmation of immediate loss
for closure. In one transaction invalidate sessions and challenges,
delete identity bindings, progress, and writing, and persist the
minimal outstanding revocations keyed separately by subscription.
Block old grants while unresolved. Retry, checking current state
before acting and verifying termination afterward. On confirmation
discard the reference. Require fresh qualifying purchase evidence
for subsequent registration. Escalate a further charge for a full
remedy. Preserve other products. Use this transaction pattern for
the jobs (library record, 1 and 2).

```sql
CREATE TABLE pending_revoke (
    subscription_ref text PRIMARY KEY,
    due_at timestamptz NOT NULL,
    attempts integer NOT NULL DEFAULT 0,
    leased_until timestamptz
);
CREATE INDEX revoke_due ON pending_revoke (due_at);
```

- [ ] Test an interrupted deletion and a later deliberate save.

Write a monotonic removal record in the deletion transaction for
single, journal, and account erasures including expiry. Use an
opaque record incarnation, scope, optional lesson, and generation
cutoff. Stamp each save with its generation. Retain the marker
outside the rollback set until every affected backup ages out.
Replay only against that incarnation and generations at or below
the cutoff. Include pending revocations in protected recovery.
Task 2.3 supplies the independent durability boundary. A gap in
that record forbids a restore to service. D9 owns the full rehearsal.

Verify: `cargo test -p course --test removal` and
`sh tools/test/course-db.sh` first show the stale reactivation, then
pass leap-year boundaries, lapse during write, closure racing a grant,
repeated closure, delayed termination, and deletion replay twice,
preserving only a later generation. No notices or timed sweeps yet.

#### Task 1.9: Give reading pages a common counting contract

**Covers:** 5, 6

Extend `site/site.toml`, `tools/site/src/{source,check,output,render,song}.rs`,
`tools/site/tests/{check,render,counts_fixture}.rs`, `site/statistics.js`,
`site/count.js`, and `tools/course/src/reader.rs`. Create
`tools/frames/fixtures/course-counts/{requests.json,pages.json,index.md}`,
`tools/course/tests/counts.rs`, and `docs/course-counts.md`. Start
from wheel-statistics Part 4. Keep its three-file contract and
the existing fixture intact. Use a separate input set for the
extension. An example setting for tests is

```toml
[course]
origin = "https://course.example.org"
rows = 16
```

- [ ] Render without a setting and with two colliding settings.

Make the table optional. Update the inline `Settings` constructors
in both `render.rs` and `song.rs` here and for the sale settings in 1.10. When present require an HTTPS origin
distinct from the site and its aliases, with no user info, path
beyond `/`, query, or fragment. Require a positive row ceiling.
Reserve `course` and `practice` in `WRITTEN_FIRST`, path checks,
and output validation, including audio and counts collisions.
Only the deliberate offer may write `practice`. Prepare neutral
rows for `/course/` and `/course/lessons/1/` through the ceiling
in HTML and the twin. Use absolute course links in both and in
dynamic rows. Preserve historic anchors, including
`page-course-lessons-1`. No protected URL in discovery or search.
Show zero for unused rows with valid counts. A missing file leaves
ordinary links. Require live anchors before private activation.

- [ ] Drive both consumers with the same requests and expected counts.

Use human-classified requests after the common start. Each tuple
below gives rotations and witnesses, then the twin contribution.
For an entry, retain the separate face key and combine at display.

| Fixture requests | Key | Expected totals | Twin |
| --- | --- | --- | --- |
| Two owners read lesson 1, one reloads | `/course/lessons/1/` | 3, 3 | 0, 0 |
| One authorized index GET | `/course/` | 1, 1 | 0, 0 |
| Offer and its Markdown twin | `/practice/` | 2, 2 | 1, 1 |
| Face and one actual song anchor navigation to the entry | `/faces/isobar/` and `/entries/0-isobar/` | 1, 1 each | 0, 0 |
| Denial, unused lesson, action, progress poll, receipt, code, writing, export, webhook, video range, or counts | none | 0, 0 | 0, 0 |

Superseded in part on 2026-12-19: the course's pages no longer show the
Witnesses link or fetch `/counts/pages.json`, following the site's
footer. The reading index still explains the small-count limit and links
to Statistics. [ADR 0028](../../adr/0028-the-site-s-statistics-are-drawn-from-its-own-server-s-requests-and-identify-no-visitor.md)
gives the reason. The text below is kept as it was.

Reuse the public footer convention on the two reading routes.
Fetch `/counts/pages.json` on the course origin with
`credentials: "omit"`, `redirect: "error"`, and
`referrerPolicy: "no-referrer"`. Link Witnesses back to the public
Statistics row. Explain the small-count limit in the reading index.
Test the wrong host, noncanonical numbers, another row batch,
internal referrers, no script, and no counts. No counter in the
service, extra reading GET on focus, or synthetic navigation.

Verify: `cargo test -p site --test counts_fixture`,
`cargo test -p site --test render`, and `cargo test -p course --test counts`
first show a relative course link, then agree on absolute destinations,
stable anchors, empty twin totals, and untouched public page sums.

#### Task 1.10: Render a quiet invitation with a safe pause

**Covers:** 5, 6, 7

Extend `tools/site/src/{source,check,render,output,song}.rs` and
`tools/site/tests/{check,render,links}.rs`. Use an invented offer
in `tools/site/tests/common/mod.rs`. Extend
`design/specimen/specimen.html` and the matching component CSS.
D7 adds live `site/copy/practice.md` and the paragraph in
`site/copy/approaches.md`. Follow [What stays on the public site](../specs/2026-12-12-guided-practice-design.md#what-stays-on-the-public-site)
and [What the buyer sees](../specs/2026-12-12-guided-practice-design.md#what-the-buyer-sees).

- [ ] Render absent, paused, and open offers and compare every discovery file.

Absence of offer copy and sale settings is the default. Emit no
page, twin, or mention. With copy and a course origin, render
`/practice/` and its complete twin. Require a sign-in route and help.
Withhold both checkout links unless the checked settings supply
both public HTTPS checkout destinations and the reviewed terms.
Reject a partial pair, trackers, embedded credentials, links in
other pages, or a stale Approaches link. Use ordinary outbound
links with no referrer and no embedded remote resources. Keep the
site independent of login and merchant availability.

Give the offer its footer, Statistics row and twin key, search entry,
colophon listing, sitemap and `llms.txt` entry. Link from Approaches
outside its quotation beside the kit or, while that sale is closed,
beside the free song. Preserve self-hosting and kit independence.
Never put links to purchase in a lesson, search snippet, or footer.

Verify: `cargo test -p site --test check --test render --test links`
first catches a partial sale and then passes all three states.
Compare Atom, welcome, and prayer wheel bytes for unchanged inputs.
Search the complete public tree for fictitious private markers.

#### Task 1.11: Exercise the journey and write the release procedure

**Covers:** 1, 2, 3, 4, 5, 6, 7

Extend `tools/frames/test-site.mjs` with the driver's existing
browser assertions. Add `tools/course/tests/journey.rs` and a Rust
fixture server in `tools/course/src/bin/course-fixture.rs` behind
a `fixtures` feature. Wire the fixture binary into `tools/build-course.sh`
and `bin/check`. Update `README.md`, `AGENTS.md` for the separate
database check, `docs/site.md`, `docs/course.md`, and
`docs/evidence/2026-12-guided-practice.md`.

- [ ] Start with two browser contexts and distinctive fictitious
  text, a code, and a purchase marker.

Exercise the real handlers, rendered pages, and forms with fake
dependencies on loopback. Keep the fixture clock and fake mail
controls out of the production binary. Check keyboard, narrow phone,
desktop, script disabled, a failed movie, new tabs, returning focus,
history after logout, session loss on a writing page, and the
no-script save. Search rendered output, logs, traces, and test
artifacts for the markers. Test a failed bundle and a stale writer
alongside a second reader. Add `cargo test -p course --all-features` and
`cargo clippy -p course --all-targets --all-features -- -D warnings`
to `bin/check` for feature-only code. Leave public builds independent of any
private service, database, or network.

- [ ] Record the boundaries and the daily author's actual commands.

Add the next free numbered decision for the course under `docs/adr/`
and index it. Coordinate with wheel-statistics on numbering. Relate
ADR 0014 and the statistics record to the separate origin, private
generator, invitation, and counting agreement. Apply the
[navigation goal](../../adr/0027-best-practice-navigation-in-the-header-and-footer-is-the-top-priority.md)
to any changes to the public site's header and footer. Document selection of the live Pages source revision, face and song
verification, preview, approval digest, activation, the pre-publication source diff, D1–D11, and
withdrawal. Explain what is free and where a stopped sale leaves existing
members.
Keep real evidence private. Record only safe revisions, test
conditions, and results.

Verify: `sh tools/test/course-db.sh` and `bin/check` pass separately,
including both browser suites, deterministic public renders, no
private markers, and the ADR index. Build `course` without features
and prove it exposes neither fixture control nor private file routes.

### Part 2: weforge-infra, operate the isolated course and count only readings

This rig packages the merged home service, runs it in isolation
behind Pages, protects writing through failures, and extends the
wheel-statistics path to the course origin. Start on `main` after
Part 1 and the statistics server and country changes have merged.
Use the home's `docs/course-counts.md` and fixture at that pin.
Done when Tasks 2.1–2.6 merge with the operational configuration
inactive, `tests/run --quick` and the named VM checks pass, and
D4 can activate the tested configuration after the full suite.
D2–D4, D6, D7, D9, and D11 require infrastructure participation.
Keep operational details in this repository. Read its `AGENTS.md`
and the home's shared rules first.

**Requirements**

1. Package the pinned release reproducibly and run the service and worker in an isolated, resource-bounded guest with authenticated private transport.
2. Keep the database, mail, secrets, and media private and separate the application, migration, and recovery roles.
3. Encrypt storage and backups, enforce the 30-day limit on all copies, preserve erasures independently, and block unsafe restores.
4. Extend the existing country handling, proxy, collector, and public files for permitted readings alone. Never forward a member cookie to counts or the public site.
5. Prove privacy, capacity, recovery, release ordering, and rollback in isolation and document the live checks.

#### Task 2.1: Package the reviewed service and bound its resources

**Covers:** 1, 5

Create `os/guest/course/{package,source,default}.nix` and
`tests/nixos/{course,guest-course}.nix`. Extend `flake.nix`,
`tests/{fixture-host.nix,nixos/tenants.nix}`, `os/checks.nix`,
and `os/lib/tenants-test.nix`. Put the candidate production grant
and guest declaration in `os/guest/course/declaration.nix`.
D4 imports it in `os/host/metal-1/{tenants,default}.nix` only with
the prepared identity. Test the declaration through the fixture host
first. Include a fixture identity and
`backupFacts.tenants.course.storagebox_user` with an invented value.
Declare `weforge.backup.paths = [ "/var/lib/course-bootstrap" ];`
for the durable fixture and real guest. Keep only the public package
revision and schema version in that directory. Require the existing
backup job, health result, and `custodian-lists-durable-tenants` check. Keep production evaluable without unpublished credentials.

- [ ] Make a missing pin, insufficient memory, or public database
  listener fail policy checks.

Use a content-hashed public source archive at the Part 1 commit
from the repository's seed, with a verified root and `Cargo.lock`.
If a seed archive is unavailable, export the tracked files of that
commit with `git archive` and supply the verified fixed source to
the build store by the repository's documented path. No network
inside a derivation. Follow `os/guest/pages/audio-place/package.nix`
using the infrastructure pin `rust-bin.stable."1.98.0".minimal`
and the package selection below. Build and test the identical source
and lockfile here and on the home's 1.98.1. Reject a mismatch before
deployment. Keep the shared overlay fixed.

```nix
{
  cargoBuildFlags = [ "-p" "course" "--bin" "course" "--no-default-features" ];
  cargoTestFlags = [ "-p" "course" "--lib" ];
  meta.mainProgram = "course";
}
```

Verify the installed closure contains only the production program
and its public runtime files. Build a separate test derivation for
the database harness. Register `course-package` and `course-vm` checks.
Use a durable guest with no public service route, one private
ingress from Pages, declared administrative access, and only the
necessary outbound traffic. Measure the fit including the database,
TLS, backup, journal, and video streaming. Recompute the grant
sum against `os/host/metal-1/memory.nix`. The available grant on December 12
is smaller than the proposed trial. Start the isolated trial at
2047 MiB. The renderer rejects exactly 2048 MiB. Use a balanced
fixture budget. Recheck the actual grants in D2. Reducing a grant
or using another host needs a separate capacity decision. Leave
the reserve intact. If capacity remains unavailable, continue fixture
checks and return the measured shortfall before activation.

Verify: `tests/run --check course-package renderers fixture-policy course-vm`
first rejects the broken fixture, then proves a reproducible build,
a bootable guest under the proposed limits, and unchanged unrelated
routes. Check that the actual source hash matches the home pin.

#### Task 2.2: Separate service credentials and private storage

**Covers:** 1, 2, 5

Add `os/guest/course/{service,storage}.nix`. Extend
`os/guest/course/default.nix`, `tests/nixos/course.nix`,
`tests/nixos/guest-course.nix`, and `os/checks.nix`.
Use `os/mixin/{guest,sops,health-ping}.nix`. Add
`os/guest/course/places.nix` and tests in `ops/src/cmd/vm_create.rs`
alongside its `source` and `needed_source` changes.

- [ ] Boot the fixture with a wrong key, a pending migration, and
  an unavailable mail sender, one case at a time.

Declare one `volume` place for private state. In
`os/hypervisor/guests.nix` the provided filesystem is plain ext4.
Keep only a preallocated LUKS2 container there. Open it with
`cryptsetup` in the guest, using a protected key file and the loop
and device-mapper drivers. Mount its inner filesystem before starting
PostgreSQL, the web service, or the worker. Put the database, WAL,
media, staged and active editions there. Put temporary private files
in private memory. Disable swap. Permit initialization only by an
explicit provisioning step on an empty volume. Reboot with a missing
key or damaged header must leave the container untouched and units
stopped. Keep keys
outside those volumes and backups with a separately recoverable
copy. Follow [key separation guidance](https://cheatsheetseries.owasp.org/cheatsheets/Cryptographic_Storage_Cheat_Sheet.html).
Mount before service start. Restrict PostgreSQL to local Unix
sockets. Run migrations once under a separate owner before the web
and worker units. Make startup fail closed on missing keys or schema.
Execute the home database suite against the deployed roles.

Extend the explicit `source(machine, secret)` match. Map each
new default-file key on `course` to its own `Source::Env` from
the controller's secret manager, including the volume unlock key,
upstream certificate, trust chain and key, application and worker
secrets, verifier, sender, merchant, webhook, backup, and replication
credentials. Map the upstream client key, certificate, and trust
chain on `pages` separately. Use the existing secret loader and
sops encryption. Test missing inputs, wrong machines, unknown names,
refresh, byte-stable reconciliation, and no secret in child process
arguments, environment, or output. Keep the role-to-key mapping
and rotation procedure in `docs/operations.md`. Do not rotate a
volume key through ordinary configuration refresh.

Use separate protected credentials for upstream TLS, application,
worker, sign-in verifier, transactional sender, merchant API, and
webhook verification. Limit access by unit, sandbox, and environment.
No secret in process arguments, unit text, environment values,
or store. Give the web service read-only edition access. Place new
editions through a restricted private release command. Disable core
dumps and request or SQL parameter logging. Expose aggregate health
for time sync, queue delay, disk, delivery, and failed grants only.
Separate sign-in capacity from bulk retries and reserve returning
owner access when new sales pause.

Verify: `tests/run --check ops rust-format course-vm fixture-policy` fails on a
readable secret, then proves isolation, migration order, key
recovery, worker restart, protected ranges, and working owner reads
through a merchant outage. Inspect unit results for fixture markers.

#### Task 2.3: Make backup expiry and removal replay enforceable

**Covers:** 2, 3, 5

Create `os/guest/course/backup.nix` and
`tests/nixos/course-backup.nix`. Extend `flake.nix`,
`os/guest/course/default.nix`, `os/checks.nix`, and
`docs/recovery.md`. Review `os/mixin/backup.nix`,
`os/guest/custodian/{default.nix,housekeeping.sh}` and
`ops/src/{coverage.rs,cmd/backup_mirror.rs}`. Use the existing
guest backup only for nonmember bootstrap state. Exclude every
course volume and private working copy from ordinary long-lived
archives, snapshots, mirrors, crash dumps, and the generic restore.
Keep those other tenants' retention and coverage tests unchanged.
Assert that the bootstrap allowlist from 2.1 is exact, with no
overlap or symlink into any private path. Verify that the dedicated
place dataset has `com.sun:auto-snapshot=false` as
`os/hypervisor/guests.nix` sets at creation. Extend that module
to reassert and check it on an existing course place before mount. Leave the parent guest dataset free of
private files. Test the inherited snapshot policy there, including
a rename or manual recursive snapshot. Prohibit those operations on
private places unless covered by the same expiry and restore rules.

- [ ] Restore a made-up old copy without its removal history.
  Fail the test if any request reaches it.

Use a dedicated encrypted backup destination with a hard expiry
for **every** copy including replicas, snapshots, WAL, failed
uploads, and staging. Produce consistent database backups with
their recovery logs and edition inventory. Enforce an age limit
below 30 days with margin for cleanup and monitor the oldest
recoverable copy. Prove expiry with a clock-controlled fixture and
confirm the destination policy privately. If the destination cannot
meet the limit, no activation. Keep independent media masters out
of member backups.

Preserve a separately protected removal ledger and pending
revocation state outside the restore target. Use a PostgreSQL synchronous
standby in an independent failure domain, mutual TLS, a dedicated
replication role, and encrypted storage. Require durable remote
flush on commit. Monitor the durable WAL position against the
required recovery point. If it cannot be proved, withhold success,
fence further writes, and reconcile the outcome on recovery.
Never silently switch to asynchronous acknowledgment. Materialize
the minimal markers from the replicated log without retaining
writing in the ledger. Alert on lag. Refuse to
release a restored instance without proof of a complete prefix
through the last acknowledged change. Remove markers only once
no affected copy remains. Restore with traffic and jobs disabled,
replay through the latest durable commit, enforce markers and
deadlines, invalidate sessions and challenges, reconcile grants
and outstanding revocations, then verify the active edition.
Do not start a restored worker against a stale queue.

Verify: `tests/run --check course-backup course-vm fixture-policy`
fails on an unguarded restore, then proves backup integrity, denied
traffic, recovery from missing keys, short expiry across all copies,
and refusal of missing or discontinuous history. D9 repeats the
full erasure and rewrite sequence on the operating setup.

#### Task 2.4: Route the course through Pages without exposing private requests

**Covers:** 1, 2, 4

Add `os/guest/pages/course.nix`. Extend
`os/guest/pages/{default,statistics}.nix`,
`os/guest/course/service.nix`, `os/lib/tenants-test.nix`,
`tests/pages-caddy.nix`, `tests/nixos/{pages,tenants}.nix`,
and `os/checks.nix`. Configure the tested course origin once in
the private declaration. At activation add its name to Pages'
`countryNames` in `os/host/metal-1/tenants.nix`. Keep the original
four public hosts separate from the course host. Add an optional
`courseHost` to `weforge.pages.statistics.sites.escapewheel`.
Pass the normalized hostname to the collector and counting rules.
Keep the existing single site and its `hosts`. Change
`pages-country-names` to compare the grant with the sorted union
of `hosts` and the optional distinct course name. Check the same
union for `tests/nixos/{tenants,guest-pages}.nix`. Reject collisions
and a disagreement with the home's origin before switching on.

- [ ] Expect a denied lesson GET, journal POST, or signed webhook
  to leave zero datagrams even when they carry a query and cookies.

Use a dedicated Caddy HTTPS virtual host with automatic certificate
issuance independent of the git-pages on-demand approval endpoint.
Use `tls internal` in the VM. Set `logFormat = lib.mkForce null`
and `log_skip` for every course request. Exclude the name from
the generic access logger and handle proxy errors without request
details. Verify `pages-caddy`, `pages-keeps-no-visitor`, and
`pages-caddy-adapt` including the error paths. Keep
`/counts/pages.json` on the local counts route with the common
headers and methods. Reject unexpected counts paths. Never forward
a course cookie elsewhere. For other course routes
use a small Rust reverse proxy on Pages. Add
`os/guest/pages/course-proxy/{Cargo.toml,Cargo.lock,package.nix,src/main.rs,tests/wire.rs}`
and a `course-proxy` check in `flake.nix`. Caddy passes these requests
through a permission-restricted Unix socket, overwriting any supplied
country and original-target headers with trusted values from the
edge connection and original URI. Never pass the actual client
address. The proxy uses Hyper and rustls to stream to the private
course origin with a pinned trust root, expected server name,
and the Pages client certificate. Remove the country and
original-target headers before forwarding to the application. Strip
untrusted forwarding and address headers. Preserve request method, original webhook bytes, response status, no-store, and
media ranges. Reject mismatched host and TLS name. No file logs
or error output containing private request values.

A request-phase log filter cannot know the response status.
At the Rust proxy, after receiving the upstream response, forward
status and headers unchanged. Only on a successful downstream
handoff of a canonical reading GET with status 200 or 304 send
one reduced datagram to the existing nonblocking loopback socket.
Caddy must neither retry nor rewrite that response. Construct a new
record field by field from the request and outcome. No request
serialization or access-log relay. Parse the referrer as a URL and
take only its host, omitting invalid values. Suppress every other route,
method, denial, and proxy failure at the source. Match the original
path before normalization. Exclude encoded aliases, leading zero,
and a missing terminal slash. Emit a field allowlist, including the
canonical path without query, referrer host alone, and only the
classification inputs permitted by wheel-statistics. Use the
existing address disposal and country encoding. Inspect the wire
in the VM before the collector sees it. Fail the check on extra
fields, a private marker, or any fallback log. Keep rate limits
independent of the country surrogate.

Verify: `tests/run --check course-proxy pages-caddy-adapt pages renderers fixture-policy`
starts red on a forbidden datagram. Then prove wrong-client denial,
the same country for two independent sign-ins, no country leakage
upstream, a successful permitted reading, and continued reading with
the socket or collector down.

#### Task 2.5: Count canonical readings with the ordinary page totals

**Covers:** 4, 5

Under `os/guest/pages/statistics/` extend
`src/{line,admit,rules,count,public}.rs`, `rules.toml`, and
`tests/course.rs`. Read the Part 1 fixture at the exact source pin
into `tests/fixture/course-counts/` and check its digest against
that pin. Extend `tests/nixos/pages.nix`.

- [ ] Fail first on a course URL counted as a public path or linked
  back to a public page.

Use separate host policies with disjoint keys. An admission table
for the new host is

```text
GET   /course/                 200,304   page
GET   /course/lessons/[1-9][0-9]*/   200,304   page
other method, status, host combination, or path   discard
```

Anchor the expressions at both ends and apply the existing path
bounds. Reject the entire course namespace on public hosts.
Keep `/practice/index.md` under `/practice/` as twin. Treat the
course referrer as internal. Keep course twin fields zero. Keep
the plain path cells in `/counts/index.md` under wheel-statistics
Decision 11 and the identical keys in JSON. Use absolute course
URLs wherever a link is rendered, including the HTML and twin
of Statistics and its script. Preserve the existing hourly totals, country treatment, classifications,
thresholds, and common beginning. Do not query member state or
maintain a second release list. A newly authorized number needs
only a new public row and private edition.

Verify: `tests/run --check pages-statistics rust-format pages`
matches the same request table and expected sums as 1.9. Compare
the loopback stream, stored fields, all three files, and the links.
Prove no counting before the common start, no backfill, and no
change to another tenant or an existing public page.

#### Task 2.6: Prove the release and the safe operating limit

**Covers:** 1, 2, 3, 4, 5

Extend `tests/nixos/{course,pages,course-backup}.nix`,
`tests/fixture-host.nix`, `os/checks.nix`, `docs/operations.md`,
`docs/recovery.md`, `AGENTS.md`, and
`docs/evidence/2026-12-guided-practice.md`. Record the private
operational decision and link the public counts contract and
home ADR from the operating procedure.

- [ ] Saturate sign-in while an existing member exports and another
  completes a lesson with video playing.

Exercise checkout notifications, resends, grant refreshes,
simultaneous journal saves and ranges, and a slow or unavailable
dependency. Bound connections, request sizes, sender budget, queue
depth, job retries, database pool, disk, and bandwidth. Measure
health and tail latency alongside backup work. Prove that the
earliest exhausted budget closes both new offers with room for
outstanding sessions, existing lessons, recovery, and cancellation.
Give zero and positive orders identical limits. Protect Pages and
the kit. Repeat with fixture credentials rotated, an old edition,
and a failed activation. Record the measured limits, alarms,
rollback order, safe key recovery, and update route privately.

Verify: `tests/run --quick` and
`tests/run --check course-vm course-backup pages` pass in turn.
Inspect the host and guest closure differences against the current
target. The build leaves production unchanged. D4 requires the
complete suite again on the actual merge.

## Deploy tasks

Give each D task the `deploy` label under the named part. Where
another part contributes, the owner coordinates that check with it.
For each patch follow its repository's checks, review by another
model family, merge, and publication or activation rules. Keep
the patch identity and the safe result in the evidence file of
that repository. No production purchase, private material in public
evidence, or change to a live seller as part of a build.

### D1 · escapewheel.org · deploy · Prove chosen recurring prices first

- [ ] Start on assignment. Have the seller confirm course eligibility,
  rights, verification, payouts, fees, and refund economics separately
  from the kit. Wait for secure sandbox access before any seller call.
  Keep both production offers off.
- [ ] Use invented items, two separate recurring products with one
  editable custom price and one checkout link each, and a common
  dedicated benefit. Match [the exact price table](../specs/2026-12-12-guided-practice-design.md#what-the-buyer-sees).
  On each cadence prove zero, the smallest accepted positive amount,
  a lower-than-suggested choice, the suggestion, and a higher choice.
  Try the gap between zero and the floor. Verify card requirements,
  taxes, currency, interval, order, subscription, and grant.
- [ ] Test shortening the sandbox period on disposable custom terms.
  If unavailable, request merchant-assisted acceleration. Observe a
  real renewal on each cadence at zero and at a non-preset positive
  amount. Compare the next date, price, grant, and charge or its absence.
  Simulated events and API-created free subscriptions cannot qualify.
  Record interruption, failure, and abandonment separately.

Done when both price matrices and all four actual renewals pass
and the seller has cleared this course. Start D3 with the first
usable sandbox purchase while the longer observations run. A failed
or unavailable proof keeps both sales closed. Give the liaison
the limitation and evidence. Evaluate Gumroad first on refusal,
repeating all conditions before proposing any switch. No manual
grant, alternative price, or automatic fallback.

### D2 · escapewheel.org · deploy · Prepare the opening week and check capacity

- [ ] Start immediately alongside D1. With infrastructure, check
  available guest memory, disk, private backup expiry and independent
  recovery storage, mail delivery, and the course name and certificate
  route. Verify the origin can be served independently of the public
  domain's site registration. Infrastructure computes the exact
  remaining grant privately from `ramMiB - hostShareMiB - sum(grants)`.
  Current headroom falls short of the trial in 2.1. Measure the
  minimum safe grant and take a quantified reallocation or alternate
  hosting proposal to the Mayor before changing capacity. A controller
  resize needs an externally scheduled deployment.
- [ ] Select the sender, the short-retention backup target, and
  an independent synchronous standby. None is assumed available.
  Prove sender deduplication and delivery lookup for D10, the maximum
  lifetime of every stored copy, and replication failure and latency
  under load. Record cost, custody, and capacity choices privately.
  Route new commitments or changes to existing allocations through
  the Mayor and liaison for the operator's decision before incurring
  them. Continue fixture work while these inputs are outstanding.
- [ ] Have the operator prepare seven distinct activities, prompts,
  explanations, and teaching sources privately. Resolve the exact
  seven second castings in station order. Verify their faces, song
  links, and audio digests against one live source revision. Verify
  the schedule through station 7 and beyond.
- [ ] Record the worked introduction from the door with an invented
  member and the live Isobar dial. Check the glance and controls
  against the dial's account and working. Provide readable captions
  and equivalent text. Use the existing browser and pinned FFmpeg.
  For an even-sized 1280 by 720 source capture use

```sh
ffmpeg -i "$CAPTURE" -an -vf 'fps=30,format=yuv420p' -c:v libx264 \
  -profile:v main -level:v 4.0 -movflags +faststart "$MOVIE"
ffprobe -v error -show_streams -show_format -of json "$MOVIE"
```

Check one silent video stream, dimensions, profile, level, format,
duration, and the movie header preceding the media. Check the
captions on the served copy on a phone in D6. Keep all files in
protected storage. Use the design's attribution check on every
surface before releasing a version.

Done when capacity has a viable tested proposal, the seven selections
and teaching are ready, and the private inventory records reviews
and every dependency for the next lesson. Do not block the rest of
the build on missing live copy.

### D3 · escapewheel.org · deploy · Follow a sandbox member through enrollment and return

- [ ] After 1.6 use the sandbox with a restricted test instance
  and invented materials. Finish against the merged Part 1 and
  Part 2 configuration in isolation. Repeat D1's returning-buyer
  cases through real renewal with access checks on both sides.
  Confirm the course benefit and confirmation lead to sign-in
  and help. Lose the receipt, delay mail, change device, and
  complete registration by exact lookup after a missed event.
- [ ] Check the one-active limit within and across cadences, different
  addresses, and a kit buyer. Exercise cancellation at term, early
  termination including zero, recovery, actual grace, final failure,
  delayed revocation after closure, and a switch after cancellation.
  Verify portal settings and their scope. Compare customer identity
  on a return. Stop for a verified rebinding design if it changes.
  Change billing and login independently. Reconcile a lost event
  after downtime and test a stale event against a terminated grant.
- [ ] Resolve a duplicate and a failed delivery. Restore service or
  explicitly stop renewal and return the full affected charge.
  Check previous refunds, remaining balance, taxes, final settlement,
  and revocation separately. End zero orders without issuing money.
  Preserve the intended subscription, other customers, and kit.
- [ ] Have an unfamiliar reader join, find the face and song, take
  part without video, complete without writing, and resume after
  a gap. Test conflicts, export, erasure, closure, and the return
  paths in the [verification matrix](../specs/2026-12-12-guided-practice-design.md#prove-the-service-and-publication).
  Measure sustainable merchant and sender rates and revocation
  delay. Verify the pause procedure covers in-flight checkout.

Done when D1 has passed, every trial is accounted for, and private
evidence distinguishes observed renewals and delivery from fixture
and clock tests. Any missing proof holds D4 and both sales.

### D4 · weforge-infra · deploy · Bring up the isolated service with sales closed

- [ ] After both merges, D1–D3, and the statistics common start,
  prepare the guest declaration on an activation branch per
  `docs/operations.md`. Commit the grant and module selection.
  For a *new* course guest with no existing backup history, run
  `bin/ops vm create course --init-repository` on that declaration
  with the operator's one-run prerequisite. First check the source
  mapping from 2.2, provision the chosen external services, and verify
  the controller can supply all required secret references. For existing state,
  preserve identity and archives and use the documented recovery
  path. Reconcile the additional private proxy credentials with
  `bin/ops secrets reconcile pages`. Verify all required secrets,
  TLS names, sender, live merchant scopes, help, and webhooks
  privately. Never place production credentials in a test.
- [ ] Review and merge the prepared configuration before activation.
  On the actual merged commit run `tests/run` in full, inspect
  restart differences, then use `bin/deploy --skip-checks .#metal-1`
  from the authorized controller by the deploy and rollback guide.
  A restart of the controller goes to the Mayor for scheduling from
  outside it. Respect the shared lock. Keep the public sale shut.
  For first boot, use a provisioning configuration with traffic
  disabled and the application's health check replaced by a check
  for the empty volume and its key. Initialize once under 2.2's
  guard. Then merge, check, and deploy the serving configuration
  by the same procedure with the application health check required.
  An upgrade skips provisioning entirely.
- [ ] Verify health, time, DNS, edge country support, strict origin,
  private upstream, service roles, mail delivery and bounce, active
  backup policy, and `bin/ops backup prove course` for bootstrap
  state. Separately prove the private backup and recovery log with
  synthetic state. Exercise the capacity stop using restricted
  traffic. Check unchanged public hosting, existing counts, and kit.

Done when independent recovery is current, the service can verify
a staged edition privately, and no new sale is possible. On failure
keep traffic restricted, roll back the route before the service,
preserve durable state, and recheck other guests.

### D5 · escapewheel.org · deploy · Publish the course rows before activation

- [ ] After D4 and the Statistics page's own publication, add the
  checked real origin and a batch of at least eight neutral lesson
  rows in `site/site.toml`. Keep the offer absent. Rehearse a
  missing and a later batch. Apply the Statistics wording rule.
- [ ] Run `bin/check`, merge, then run `target/bin/site publish`
  on the seed's canonical `main` by the [publishing procedure](../../site.md#publishing).
  Verify the live HTML and twin anchors, absolute destinations,
  unused number response, footer, and common files. On failure
  fix the public rows before activating lessons.

Done when all opening rows and the next one resolve, only a valid
reading can count, and the new range needs no collector redeploy.

### D6 · escapewheel.org · deploy · Activate the opening edition privately

- [ ] After D2–D5 identify the source revision named by live Pages
  and build the author from its clean checkout with
  `sh tools/build-course.sh course-author`. Use the four commands
  in 1.2 with the private root and that checkout. Compare each
  face and song with the edition inventory again, including the
  full audio hash. Review the
  member preview, diff, and release digests. Stage and activate
  the complete edition under the restricted service account with
  `course activate`. Keep the verified fallback.
- [ ] Exercise the final edition with restricted accounts, keeping
  test grants and controls out of production. Check protected
  video on a phone, equivalent text, the no-script day, two
  devices, a second owner, and private writing. Verify the
  operating limits with infrastructure and repeat the common
  fixture comparisons in isolation. Never seed public counts.
- [ ] Give the author the next private template. Have them prepare,
  preview, and compare the next lesson without code or settings
  changes. Use an invented complete station for the rehearsal
  where the real one is pending. Reconfirm a feasible schedule
  for the real one, including its face, song, links,
  review, and activation. Start D8's private deadline tracking.

Done when the seven real lessons, introduction, and demonstration
are verified behind access controls and D8 has an owner and schedule.
A missing first-week source or infeasible supply holds the opening.

### D7 · escapewheel.org · deploy · Open both offers and verify a return

- [ ] After D6 verify the live seller products, dedicated benefit,
  help, checkout and cancellation routes up to commitment. Check
  the exact observed price boundaries and zero-card behavior,
  chosen renewals, term beginning at purchase, retry, grace,
  and consequences of changing amount or interval. Explain the
  possible wait through the term, assistance ending a zero term,
  and duplicate risk even under another address. Distinguish
  merchant notices and billing records from course mail and data.
- [ ] In `site/copy/practice.md` give the open practice first,
  what joining supplies today, return and daily rules, the
  participation and text alternatives, account controls, journal
  limits, both retention periods, and the small-count disclosure.
  Make no effect, timetable, or completion promise. Use the checked
  sale settings, both links, and the Approaches change of 1.10.
  Coordinate against the current kit paragraph. Review all final
  copy, including attributed help, listing, and checkout text.
- [ ] Run `bin/check`, verify the rendered offer and twin, enable
  the two tested products together, confirm the live summaries,
  merge the release patch and publish from canonical `main`.
  Verify from Approaches, its twin, and a direct visit to
  `/practice/`. Check sign-in, free playback, the kit in its
  current state, and self-hosting independently. Stop before a
  live purchase. Record the opening instant and the first possible
  dates for D8–D11.

Done when a first member can join at either cadence, return, write,
recover, and end renewal. Keep live precommitment checks separate
from sandbox transaction evidence. If either route fails, pause
both at once and follow the withdrawal procedure below.

### D8 · escapewheel.org · deploy · Stay ahead of the earliest opening

- [ ] Start at D6. Compute the earliest possible opening of each
  numbered lesson from launch across supported named zones.
  For each zone start on the local launch date and find each
  following distinct local date boundary in UTC. Take the earliest
  result across zones. The first midnight can arrive moments
  after launch. Do not budget seven full days for lesson 8.
  Track supply privately without querying member progress.
- [ ] Schedule review and release before that instant. Escalate as
  soon as any prerequisite threatens it. For station 7 and each
  later station check its exact kept face and song, including the live
  song anchor and audio digest. Follow the
  author's `new`, `preview`, `verify`, and `pack` routine and D6.
  Publish another batch of rows by D5 before the ceiling runs out.
  Expand optional teaching through Method, Philosophy, and the Wheel
  in that order. A future review
  day may bring work together. Never substitute one for a required
  station, including station 7 at lesson 8. Never skip a station,
  invent a release date, or start a pass automatically.
- [ ] On every site publication compare selected sources with the
  last private inventory. Recheck changes against the correction
  rule. Activate a complete compatible edition and compare old
  and new members. A failed activation leaves the verified edition
  and writing usable. If an eligible next opening cannot be served,
  show help and an incident notice, pause new sales, and restore
  or apply the failed-delivery remedy. Keep incident copy off the offer.

Done for this change when the continuing schedule and alert have
been exercised and the first append is proved, including the 7 to 8
transition on complete material. The daily routine then belongs to
publication. A blocked append remains visible to the Mayor.

### D9 · weforge-infra · deploy · Rehearse a restore across erasure

- [ ] Book at D4. Run immediately after opening, within the first
  week and **before any restore can serve traffic**, whichever comes
  first. If recovery is needed earlier, hold traffic and complete
  this rehearsal first. Use an isolated copy with invented members,
  the real backup policy, and no outbound jobs.
- [ ] Back up an entry, edit it, erase it, then deliberately save new
  writing. Include whole-journal deletion, closure, a pending
  revocation, expired access, and an unaffected owner. Restore the
  earlier backup and roll the recovery log forward. Replay markers
  twice. Require new writing alone, correct dates and progress,
  expired sessions, reconciled grants, and no resurrected notice,
  account, or grant. Withhold a key, truncate the recovery record,
  and interrupt replay separately. Each must block service.
- [ ] Prove that the oldest eligible recovery set and all its copies
  age out within 30 days. Check the first real expiry against the
  private monitor. Track any failure to resolution before releasing
  a restored instance.

Done when the recorded rehearsal passes on the running versions,
the restoration interlock enforces it, and storage expiry is checked.
Repeat after changing the restore procedure or data format.

### D10 · escapewheel.org · deploy · Deliver the notice and scheduled expiry before either is due

- [ ] Record the earliest deadline at D7 assuming immediate lapse.
  For each confirmed lapse compute `expiry = lapse + one calendar year`
  as in 1.8 and `notice = expiry − 30 days`. Schedule this patch in
  the first month after opening and verify it live by day 60.
  Recalculate from retained records on migration. Alert on any
  threatened deadline. Keep the obligation through withdrawal.
- [ ] Write the first failing clock and crash tests in
  `tools/course/tests/retention.rs` and the database harness. Add
  `tools/course/migrations/0006_retention.sql` and
  `tools/course/src/retention.rs`. Wire into `worker` and `jobs.rs`.
  Use a unique job per member incarnation and lapse, a due index,
  and a lease. Recheck lapse and ownership immediately before
  dispatch. Cancel stale work on return, erasure, or lapse change.
  Send one transactional notice with the exact expiry and recovery
  route. No writing in mail or diagnostics. Keep a bounce result
  without changing the deadline.
- [ ] Retry transient failures within the sender's verified
  deduplication window with the same stable request key. Resolve
  a lost acknowledgment by checking delivery state before another
  send. Hold ambiguity for private resolution. Local uniqueness
  alone cannot prove one external effect (library record, 1).
  At expiry lock and recheck the lapse, then apply 1.8's account
  deletion, session invalidation, and marker in one transaction.
  A concurrent verified return before expiry wins over stale work.
- [ ] Run `cargo test -p course --test retention`,
  `sh tools/test/course-db.sh`, and `bin/check`. Prove a leap day,
  retry, bounce, delayed acknowledgment, two workers, renewal before
  dispatch, return before expiry, and a new enrollment afterward.
  Merge and give infrastructure the tested source pin for D11.

Done when the home patch has merged with its migration and timed
tests and D11 has the tested pin and deadline.

### D11 · weforge-infra · deploy · Activate the timed worker and verify its deadlines

- [ ] Immediately after D10, repin `os/guest/course/source.nix`
  and update `tests/nixos/course.nix`. Check the migration against
  the existing release, repeat 2.6, merge, and run `tests/run` in
  full. Activate by D4's upgrade procedure without creating a guest
  or reinitializing any storage. Repeat D9's rehearsal.
- [ ] By day 60 exercise the worker with synthetic records and
  a restricted sender. Verify the queue against the first due
  instant without putting a real address in evidence.

Done when the running worker handles both deadlines, a stalled
worker alerts before a missed notice, and monitoring shows the
first eligible lapse is covered. No waiting a year to test it.

## Pause, rollback, and withdrawal

Disable new purchases at both products and checkout links first.
Account for pending sessions and cached copies. Publish the paused
offer by removing both sale settings and keep help and sign-in.
Test old URLs, Approaches and both twins, and an existing owner.
Preserve the kit and open practice. For permanent withdrawal remove
sale links everywhere, confirm termination of renewals explicitly,
honor outstanding terms or restore and remedy failed fulfillment,
and retain access to journal recovery and erasure through retention.
Never roll back data to withdraw copy. An application rollback
requires a compatible schema, edition, and removal history. Otherwise
repair forward with traffic restricted. Reopen only after both routes
pass the affected proof again.

## Outside review

Gemini 4 Neon High reviewed the plan and the 21:50 design clarification
on December 12. It confirmed the scope of the opening lessons and
the two private reading records. Its first review requested changes.
The following dispositions cover all fifteen findings.

| Finding | Disposition |
| --- | --- |
| 1. Secret sources | Map new keys in the provisioning tool and test both creation and reconciliation in 2.2. |
| 2. Encryption and snapshots | Use guest-managed encryption in the dedicated place. Verify that place's existing snapshot exclusion and keep private files off its parent. |
| 3. Certificate issuance and source filtering | Give the course an explicit virtual host. Suppress its access logs and admit a reduced record at the response-aware proxy in 2.4. |
| 4–5. Capacity and external services | Require D2's capacity decision and verified sender, backup target, and standby. Include their availability in the estimate. |
| 6–7. Country policy and page keys | Add the optional course host to the country check. Preserve plain keys in counts Markdown and use absolute destinations for actual links. |
| 8. Toolchain | Build the same source with each repository's pin and compare behavior. |
| 9. Later rollout | Separate the home patch in D10 from the infrastructure activation in D11. |
| 10. Bootstrap state | Declare the fixture backup facts and test the narrow bootstrap allowlist. |
| 11–14. Checks and wording | Lint every feature, check binary usage, update both settings constructors, distinguish future reviews from skipped stations, and guard the Nix fallback. |
| 15. Review record | Link this disposition from the design. |

## Library

Which transaction boundaries and failure tests keep revocations and
notices recoverable when an external service accepts a request and
the course loses the reply? The [design's reading](../specs/2026-12-12-guided-practice-design.md#library)
covers enrollment, isolation, and competing updates. The library was
consulted separately for the two passages on committing and retrying
external work in
`pentaxis93-library: citations/escapewheel.org/2026-12-12-guided-practice.md`.
The record lists no corrections.
