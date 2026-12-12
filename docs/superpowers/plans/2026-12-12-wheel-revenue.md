# Escape Wheel Listening and Hosting Implementation Plan

> **For agentic workers:** Use `superpowers:executing-plans` or
> `superpowers:subagent-driven-development` within the assigned task.
> Steps use Markdown checkboxes. Read the order and the rules for
> both parts before starting. Check off work in the task record.

**Goal:** A visitor can hear all seven songs with one start, and a buyer
can keep a separate copy of the whole published Wheel turning for one year.

**Architecture:** The existing renderer can add a player from seven entry
slugs. A separate Rust service follows verified publications and runs one
Prayer Wheel process per paid order. The merchant holds the payment and
term, while the existing Pages guest keeps only replaceable running state.

**Tech Stack:** Rust 1.98.1, Cargo, the existing site renderer, native HTML
audio, a browser ES module, Node 24, Playwright, Git, Prayer Wheel 0.1.0,
Polar API 2026-10, NixOS, systemd, and Caddy. New test logic runs in Rust.
Only browser behavior is written in JavaScript. See weforge-commons
[ADR 0014](https://weforge.build/nodes/seed.weforge.build/rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY/tree/docs/adr/0014-weforge-writes-its-programs-in-rust.md)
and [ADR 0002](../../adr/0002-machinery-built-for-escapewheel-org-is-written-in-rust.md).

---

December 12, 2026. Slug: `wheel-revenue`. Home: escapewheel.org.

**Spec:** `docs/superpowers/specs/2026-12-12-wheel-revenue-design.md`

## Order and time to the first sale

Run one ordered build chain per repository. Keep the three player tasks
at the front of part 1 in commits that pass independently. Continue on
the service immediately. If both entries are ready before the whole
chain lands, take the tested commits through 1.3 as a separate patch
from the same part, then bring the remaining work up to that main.
Otherwise land the chain together with both options off. D1 never needs
an enabled service. Part 2 can prepare the guest in parallel from the
interface below. Its package must pin the reviewed, merged service
before it lands. Neither build needs an account, either
missing song, or a live endpoint.

Allow **six to nine working days** from dispatch to a build capable of
taking a sale, assuming one site and service worker, one infrastructure
worker, and prompt reviews. Budget half to one day for the player, one
and a half to two days for verified releases and supervised runners, two
to three for merchant reconciliation and private pages, and one to one
and a half for integrated tests and review. Round the total up to whole
days. Two days of guest preparation can overlap. Reserve the final half
to one day on the critical path for the service pin, package checks,
and VM run after 1.10 merges. The main uncertainty is proving what happens
between a payment, the first save, and a confirmed term or refund when
a response or the entire host disappears. Speeding up the normal purchase
alone leaves that work outstanding.

Allow a further half to one working day for the sandbox and guest trial
if all checks pass. Merchant review, any provider replacement, and the
two entry publications have no inferred completion dates. Only deployment
opens a route to a real sale. The operator's one scheduled act is to open
and verify the merchant account at deployment. An earlier application is
useful. It changes no build dependency.

| Release | Earliest start | Proof of completion |
| --- | --- | --- |
| Listening, intended first | 1.3 merged and both outstanding songs separately published | D1, including a full listen on the published site |
| Hosting | 1.4–1.10 and part 2 merged | D2–D4, including a test purchase, a private return, recovery, and a live route from Approaches |

## Rules for both parts

The [design](../specs/2026-12-12-wheel-revenue-design.md) owns the
decisions. Use root-relative paths in the named repository. Inside
`tools/hosted-wheel/` this plan abbreviates paths to `src/` and `tests/`.
Each task's prose and Verify paragraph form its independent brief. Start
each case with the smallest failing assertion, run the named test and
observe the specified failure, make it pass, and repeat for the other
cases. Run the whole named check before committing just the listed work.
Each task starts by reading this section and the relevant design sections
from the plan and spec paths in its generated requirements. When adding
a service module, expose it from `src/lib.rs` and lock new dependencies
in the workspace manifest and lockfile in the same commit.
Use the task title as the imperative commit subject. A task that changes
a second repository belongs to that repository's part.

The controller serves HTTP on a private Unix socket. Use `GET /` for the
offer, `POST /checkout` for admission, `POST /status` for a key, and a
local-only `GET /health` for readiness. All other methods and paths fail
closed. No administrative HTTP routes. One local configuration selects
environment, offer identifiers, external origin, portal and help addresses,
state and release roots, runner executable, and the fixed cap. Default
`sales = false` and `limit = 0`. Require both a positive limit and explicit
permission to open. Use a service credential file for the token. Reject
mixed environments. Closing sales leaves recovery and fulfillment running.

Never put a real order, customer, merchant response, key, credential,
private host, or store identifier in a fixture, report, or commit.
Use invented examples. Restrict public evidence to revisions, checks,
and outcomes. Keep private operating details in weforge-infra.

## Parts

### Part 1: escapewheel.org, play the songs and run each paid Wheel

Deliver the optional sequence and the independent service, their tests,
maintenance instructions, and architectural records. The player reads
only published entries. The service reads published code and merchant
records without changing either the public renderer or the self-hosted
program. Done when both components are merged, `bin/check` passes, and a
disposable installation proves the entire paid path against the stand-in.
D1 and D4 publish the two site changes independently.

**Requirements**

1. Accept an absent selection or seven unique published songs in order, and derive all addresses from the entries.
2. Keep the welcome, newest face, individual songs, twins, search, feed, and self-hosting usable and free. Supply no new home page words.
3. Play from one deliberate start, support choice, interruption, retry, and a silent end, with no tracking or off-site requests.
4. Use a pinned Prayer Wheel and only a verified whole publication. Protect the first save and report only observable progress.
5. Keep merchant operations replaceable. Reconcile one immediate prepaid purchase to one runner, beginning at its first saved circuit.
6. Rebuild terms from merchant records. Bound starts, refunds, admission, and retention even after interruption.
7. Give only the verified buyer access to the private status. Explain the price, service, limits, and remedy before checkout.
8. Prove the combined behavior offline and document release, operation, failure, and recovery.

#### Task 1.1: Validate the seven selected entries

**Covers:** 1, 2

Modify `tools/site/src/{lib,check}.rs` and `tools/site/tests/common/mod.rs`.
Create `tools/site/src/sequence.rs` and `tools/site/tests/sequence.rs`.
Remove any inherited selection in `common::site_in` and in the copy made
by `tools/test/chord-site.sh` so later publication cannot change a fixture.

Build a temporary copy from the tracked site, faces, design, wheel,
renderer, craft voice files, and entries. Use the five published slugs
and, **only in this fixture**, add synthetic songs to the copies of
`5-nadir` and `6-cupel`. Follow `common::song` for the required Sonic
Transmutation in Morphology. Give each a unique hash, title, and size.
Keep one unselected casting at the same station. Share the fixture with
the browser run through `tools/site/tests/common/sequence.rs`. It writes only to
a new directory supplied by the test. The ordinary Rust tests supply
only song metadata and need no ffmpeg. Accept optional replacement
metadata for all seven rows from the browser fixture in 1.3. The
fixture selection is

```toml
entries = ["0-isobar", "1-marrow", "2-calx", "3-diastole",
           "4-lamina", "5-nadir", "6-cupel"]
```

Deserialize `site/sequence.toml` with `deny_unknown_fields` and a single
`entries: Vec<String>`. Only a genuinely absent file disables the feature.
In `check::check` resolve against the final checked entries. Keep the
indices in `Checked` as `Option<[usize; 7]>`, preserving that vector's
order through render. Read slugs as lookup keys only. Require a welcome
for the enabled layout. Collect position, slug, and cause for each
failure including unreadable or malformed inputs where available.

```rust
// In the fixture test, root is the copied site's Path.
let selection = root.join("site/sequence.toml");
let valid = std::fs::read_to_string(&selection).unwrap();
assert!(site::check::check(root).is_ok());
std::fs::write(&selection, valid.replace("1-marrow", "0-isobar")).unwrap();
let errors = site::check::check(root).err().unwrap().join("\n");
assert!(errors.contains("02") && errors.contains("0-isobar"));
```

* [ ] See the duplicate wrongly accepted with `cargo test -p site --test sequence`.
* [ ] Check length, distinct slugs, `facts.number == position - 1`,
  `facts.song`, unique `sha256`, and a checked publication date.
* [ ] Reject six or eight entries, a missing slug, no song, a duplicate
  hash, and swapped rows. Prove a later casting leaves the choice intact.
* [ ] Run the test again and commit the source check and fixture.

Verify: `cargo test -p site --test sequence` passes all cases. With the
selection absent the current tree still passes `cargo run -p site -- check`.
No production selection, recording, face, or entry changed.

#### Task 1.2: Render the player beside the newest face and the list below the welcome

**Covers:** 1, 2, 3

Change `tools/site/src/render.rs` at `door`, home emission, `twin::home`,
and `twin::llms`, `design/components/60-home.css`, and
`tools/site/tests/{sequence,render}.rs`. Build one view of the selected
entries with `entry_path`, `song_path`, `Song.title`, optional credit,
hash, and byte length. Escape each value for its context. Use the existing
entry and feed emitters unchanged. Compare enclosure lengths and URLs to
the selection, including a correction to one hash.

Group the existing newest-face anchor and the player as siblings. Keep
the native control outside every link. A changing title, linked to the
song, names the player via `aria-labelledby`. Put the number and title in
a polite status region. Give the group its own flexible width, let audio
use that width, and stack before either column clips. Preserve the old
markup without a selection. The following structure uses the first entry
to illustrate the name. Emit its actual MP3 address on the audio element.

```html
<div role="status" id="current-song">
  <span>01</span> <a href="/entries/0-isobar/#song">After the Squall</a>
</div>
<audio controls preload="none" aria-labelledby="current-song"></audio>
```

After the welcome emit a numbered `ol`. Give each row a title link,
credit where present, and a plain MP3 link. Enhance with a separate
native button whose name comes from its number and title. Use native
controls, existing titles, numbers, file types, and credits only. Any
new visible or accessible home wording belongs to the operator and goes
through the existing door voice check. Keep `site/copy/door.md` untouched.

* [ ] Assert that the enabled rendering contains exactly one audio
  element and seven rows. See the empty result fail.
* [ ] Emit the same ordered list in `index.md` after the welcome with
  `/entries/<slug>/index.md#song` and direct MP3 links. Describe this
  addition in `llms.txt` only when enabled. Check actual entry anchors.
* [ ] Compare titles in the home search record and entry records, the
  home card, sitemap paths, and one Atom item per entry. Check the
  disabled home, twin, and discovery text against the previous render.
* [ ] Run both test binaries and commit the rendering and CSS.

Verify: `cargo test -p site --test sequence --test render` passes. The
enabled HTML and twin agree on order, links, and filenames. The disabled
fixture has no player, list, or sequence module.

#### Task 1.3: Advance a single player and leave it paused after track seven

**Covers:** 1, 2, 3, 8

Create `site/sequence.js`, `tools/sequence-proof/Cargo.toml`, and
`tools/sequence-proof/src/main.rs`. Register the `sequence-proof`
package in `Cargo.toml` and lock its Rust DevTools client in `Cargo.lock`.
Change `tools/site/src/render.rs` to copy and include the module only
on an enabled render through the existing `assets` pass. Use the
Playwright-pinned Chromium already installed for `tools/frames/`.
Keep the existing Node drivers unchanged.

The browser proof runs on the machine with the installed browser.
Cargo may build in a mirror with neither the local paths nor the
browser. In `bin/check` use `tools/build-tool.sh` to retrieve the
binary as for `site`. Accept the path of Chromium as the one argument
and exit 2 with usage when missing. From the repository root run

```sh
sh tools/build-tool.sh sequence-proof
chrome=$(cd tools/frames && node -p "require('playwright').chromium.executablePath()")
target/bin/sequence-proof "$chrome"
```

Run the last command inside the existing Nix ffmpeg fallback when
ffmpeg is absent from PATH. The Rust executable receives the working
root at runtime. Import the shared fixture module from 1.1 by path,
passing that root explicitly. Use `target/bin/site render --preview`
with the fixture as working directory and an explicit temporary
`--out` path. Serve the result on loopback with byte ranges and
capture requests. Use ffmpeg to generate seven brief clips of silence
of different lengths in temporary storage. Replace all seven fixture
hashes and sizes from their bytes before rendering. Keep these out
of the public tree and ordinary Cargo tests.

Use the list's links as the source. Keep a generation number, selected
index, and one expected absolute URL. On a choice increment the generation,
clear the old error, change the name, status, link, and `aria-current`,
and set `src` on a change of URL. Call `load()` only to retry a failed
file at the same URL. Play in the user's action or on a valid end.
Ignore stale promise results. A queued event on the same element needs a
check of the element's **current state** too. In the following handlers
`select(index, play)` performs that switch and `tracks` is the row list.

```js
audio.addEventListener("ended", () => {
  if (!audio.ended || audio.currentSrc !== expected || audio.error) return;
  const next = index + 1;
  select(next % tracks.length, next < tracks.length);
});
```

Treat rejection as ready for manual play. On a current media error stay
on that row and let its button reload the same URL. Keep native controls
and ordinary links working. Never autoplay on arrival, advance on pause,
loop, prompt for a sale, prefetch audio, or store listening data.

Before navigating, enable network events. At first idle assert the
request log has no MP3 and focus the single control. Dispatch Space
through the browser's keyboard input and wait for `paused == false`.
Use bounded waits on actual state transitions.

```rust
assert_eq!(requests.iter().filter(|url| url.ends_with(".mp3")).count(), 0);
assert_eq!(played_indices, vec![0, 1, 2, 3, 4, 5, 6]);
assert_eq!((selected_index, paused), (0, true));
```

* [ ] Observe playback stop at 01 before installing the module.
* [ ] Exercise pause, seek, track choice during an unresolved play, a
  late rejection, stale end, refused advance, failed file, and retry.
  Let actual media end seven times. Assert 01 is selected and paused,
  no MP3 request is made on reset, and a new explicit play works. Verify a hashed module path and no other origin,
  cookie, or storage change.
* [ ] At 320, 390, 720, and 1280 CSS pixels check unclipped controls,
  order, focus, and navigation, with face drawing broken and with script
  disabled. Without script, play 01 and follow all fourteen links.
* [ ] Update `docs/site.md` and amend ADR 0019 with the December 12
  decision, reason, and retained welcome. Update `README.md`'s index.
  Document selection, proof, and removal. Commit after the full check
  and keep this prefix releasable with the feature disabled.

Verify: `bin/check` ends with `bin/check: everything passes`. The tested
tree supports D1 without a merchant, service, or new home copy.

#### Task 1.4: Preserve the first completed circuit with the pinned program

**Covers:** 4, 5

Add `tools/hosted-wheel` to `Cargo.toml`, update `Cargo.lock`, and create
`tools/hosted-wheel/Cargo.toml`, `src/{lib,first}.rs`,
`src/bin/first-turn.rs`, and `tests/first.rs`. Use an unmodified source
copy at `vendor/prayer-wheel/` excluded from workspace membership. Record
its origin and exact tree in `vendor/prayer-wheel.md`. Verify the release
tag `releases/0.1.0` of `rad:z3V6mdzcLjXgLXF8PJ9e7HXZFkLJw` peels to
`af6a74f2ce5cc9801b36dfce1f27fa4a3188ac29`. Export `.gitattributes`, `Cargo.toml`,
`Cargo.lock`, `LICENSE`, `src/`, `starter/`, `contrib/`, and `tests/` from
that commit. Preserve the license and upstream test inputs. Use the same
source for the path dependency and executable.

Build the executable from its unchanged entry point as a binary of
`hosted-wheel`, with the vendored crate as its library dependency.
This keeps both in one build and lets integration tests find the real
executable on the build worker, even with no shared target directory.
Use these entries in `tools/hosted-wheel/Cargo.toml`

```toml
[dependencies]
prayer-wheel = { path = "../../vendor/prayer-wheel" }

[[bin]]
name = "prayer-wheel"
path = "../../vendor/prayer-wheel/src/main.rs"
```

Use `env!("CARGO_BIN_EXE_prayer-wheel")` in the integration tests.
Check that `--version` reports `prayer_wheel::version::OWN` before
running it. Keep the site independently buildable with `cargo build -p site`.

The upstream `tests/starter.rs` clones its crate root. Give the
vendored subdirectory its own Git history in a disposable test fixture.
In `bin/check` make `pin` a fresh absolute temporary directory outside
the checkout. Run Cargo **from the fixture root**. A remote build
mirrors the calling project, excludes nested Git metadata, and cannot
resolve another machine's absolute paths. Copy the site's toolchain
selection before invoking Cargo. Isolate Git from user settings.

```sh
git archive HEAD:vendor/prayer-wheel | tar -xf - -C "$pin"
cp rust-toolchain.toml "$pin/"
(
  cd "$pin"
  export GIT_CONFIG_GLOBAL=/dev/null
  git init -q
  git add --all
  git -c user.name=fixture -c user.email=fixture@example.invalid commit -qm "Stage the pinned release"
  cargo test --locked
)
```

Check the fixture against the pinned source before use. For an
uncommitted import export the index tree from `git write-tree` instead
of HEAD. Discard the temporary fixture on exit. In a Nix sandbox pass
the source tree directly into this same fixture setup and provide
Git as a native check input.

Hold `state::lock` over load, turn, and reread. If a valid first save
already exists, return it unchanged. Never overwrite an unexpected count
or an unreadable startup file. In `first.rs` wrap `pace::Signals` in a
`Pace` with a nonzero remaining prayer count from the verified manifest.
Delegate `stopped` and both clocks. Its rest method is

```rust
fn rest(&mut self, length: std::time::Duration) -> bool {
    self.remaining -= 1;
    self.remaining != 0 && self.signals.rest(length)
}
```

Pass a one-second beat in `turn::Settings`, no initial count, and a
private sink to `turn::turn`. A return alone proves nothing. Require a
fresh `state::load` of exactly one revolution and a valid UTC `last`
inside the start window. Retain the file unchanged until confirmation.
The executable accepts only `--wheel` and `--state` from the supervisor.

* [ ] With an injected clock and temporary wheel, first demonstrate that
  a normal continuing run can overwrite its first save.
* [ ] Verify `assert_eq!(saved.revolutions, 1)` and
  `assert_eq!(saved.last, first_timestamp)` after a second invocation.
  Test a single prayer, several prayers, an invalid file, failure to
  save, signal before the last read, and a competing lock.
* [ ] Run both pinned programs on the same state at normal speed and
  verify the second resumes the first. Commit the pin and helper.

Verify: the standalone upstream tests and
`cargo test -p hosted-wheel --test first` both pass. The Nth rest follows the Nth read and
save attempt. A failed circuit supplies no timestamp.

#### Task 1.5: Verify the served face set before promoting a release

**Covers:** 4, 8

Create `src/release.rs` and `tests/release.rs`, exported by `src/lib.rs`.
Use `tools/site/src/publish.rs` for the repository URL, exact subject,
and two-ref lookup, and `tools/site/src/render.rs` for the served
`resources.json` shape. Use a private bare repository, Git with a fixed
argument vector, no hooks, no inherited credentials or redirects, and
verified HTTPS. Bound fetch time, pack size, object reads, and disk
space. Close admission if no verified release fits. The two refs in a
test repository can be fetched together with

```sh
git fetch --atomic --no-tags origin refs/heads/main:refs/candidate/main refs/heads/pages:refs/candidate/pages
```

Reset only the disposable candidate refs between trials. Advance
`refs/verified/main` and `refs/verified/pages` together via a single
`git update-ref --stdin` transaction only after validation and the final
remote recheck. Keep the last accepted pair on a failed check. Require
fast-forward ancestry from accepted tips and parse the exact subject
`Publish main at ` followed by forty lowercase hex digits. Check that
commit against the fetched main with `git merge-base --is-ancestor`.
Read objects directly by tree ID, mode, and literal path. Never check out
or execute candidate code. Stage only a nonempty `wheel/manifest` and
its regular `wheel/<sha256>.xml` files. Ignore the existing documentation
directory and `.gitattributes`. Refuse extra prayer files, duplicates,
links, traversal, or hash mismatches. Run `prayer-wheel check --wheel`
on the staged directory.

Enumerate every immediate served face directory on the paired pages tip.
Resolve its one `resources.json` string field `xml` locally. Require a
bijection of the actual XML bytes with the staged hashes. Compare
multisets before collapsing to a set. Name the immutable directory by
SHA-256 of the entire manifest. Keep the source and pages IDs alongside
it. Use the seed's `/raw/rad:z3qzBQqJpzAQnQ1NRfUXxUT7eXNb6/<source>/wheel/manifest`
as the version link. Its bytes at source `4531e1be` matched that
commit's 17-prayer manifest on December 12. Check the actual version
again at deployment.

* [ ] Build local Git fixtures with several castings and fewer entries
  than faces. Demonstrate that counting entries gives the wrong answer.
* [ ] Reject moved refs, wrong subject, unreachable source, broken
  ancestry, empty or repeated prayers, unsafe modes and paths, missing
  or extra served faces, bad XML bytes, and oversized reads.
* [ ] Recheck both remote tips just before promotion. On a new digest
  prove one disposable circuit, then publish the directory by rename.
  Assert `assert_eq!(promotions, 1)` after two polls of the same version.
  Retain the last good release and the reason on any failure.
* [ ] Commit the verifier. Schedule it at startup and every 15 minutes
  in 1.9, separately from payment polling.

Verify: `cargo test -p hosted-wheel --test release` passes offline.
The source IDs and manifest survive a restart and an invalid update.
An unchanged digest causes no process switch.

#### Task 1.6: Model merchant outcomes and interrupted purchases

**Covers:** 5, 6, 8

Create `src/{merchant,term}.rs`, `tests/common/mod.rs`, and
`tests/merchant.rs`. Export both modules. Put the merchant's four
responsibilities behind one interface. Use separate request and reply
enums for each responsibility, with no transport types in the controller.

```rust
enum Outcome<T> { Confirmed(T), Unknown }
trait Merchant {
    fn order(&mut self, request: OrderRequest) -> Outcome<OrderReply>;
    fn key(&mut self, secret: &str) -> Outcome<Option<Grant>>;
    fn term(&mut self, request: TermRequest) -> Outcome<TermReply>;
    fn refund(&mut self, request: RefundRequest) -> Outcome<RefundReply>;
}
```

Define `OrderRequest` as open by opaque attempt or scan, `OrderReply` as
a private checkout URL with expiry or a complete snapshot of attempts,
orders, grants, reversals, disputes, and refunds. `Grant` contains the
verified customer and benefit. `TermRequest` reads, writes, or removes
one order's marker. `TermReply` carries its confirmed value or absence.
`RefundRequest` reads or requests the remaining full refund by order.
`RefundReply` distinguishes absent, pending, succeeded, failed, and
partial, with amounts. Keep identifiers typed and opaque. Treat absence
as confirmed only after a complete authoritative lookup.

Use UTC seconds and a checked calendar operation for the anniversary.
Map February 29 to February 28 in the following year. Use the half-open
interval from first save to end. Persist markers `Starting`, `Active`
with start and end, `RefundDue`, and `Closed` with outcome. A repeat of
the same transition is harmless. Reject a second start, changed dates,
or movement out of a terminal state. An independently verified reversal
can end an active term.

* [ ] In a stateful fake, keep merchant state alive when the controller
  drops. Inject failure before application, or apply and lose the reply.
  Count checkout and refund submissions separately from reads
  (library record, 1–2).
* [ ] Demonstrate the wrong March anniversary with elapsed-day arithmetic.
  Test `2028-02-29T12:34:56Z` to `2029-02-28T12:34:56Z`, a March start
  spanning February 29, and the second on either side of expiry.
* [ ] Assert identical markers after a repeated write and a fresh client.
  Verify an incomplete read yields `Outcome::Unknown`. Commit the contract.

Verify: `cargo test -p hosted-wheel --test merchant` passes with no network
or credentials. The fake can apply a write exactly once while returning
an unknown result to its caller.

#### Task 1.7: Reconcile admission, payments, terms, and refunds

**Covers:** 4, 5, 6, 7

Create `src/{admission,reconcile}.rs` and `tests/reconcile.rs`.
Use the merchant interface, a clock, and a runner interface with
`inspect`, `start_first`, `continue_turning`, and `stop_and_wait`,
keyed by order ID. Test with a fake runner before wiring 1.9. One
controller serializes admission and merchant writes. A scan runs on
boot, every minute, and before admitting a new checkout. Never hold
a process deadline behind a network request.

Issue a short-lived high-entropy form nonce with the offer. Store only
its digest and an unrelated random attempt reference in a bounded local
map, and place the reference in server-set checkout metadata. Bind
resubmission to the original browser using a private, short-lived
same-origin form secret. After local loss reserve rediscovered slots
without exposing checkout URLs. Require a fresh scan for any retry.
A lost create reply freezes new admission until the merchant resolves
the attempt. A negative page during uncertain delivery proves nothing.
Persist outstanding intent before sending. With an empty replacement
host, wait for a complete authoritative inventory before admitting.
For a known session use its actual expiry. For a lost reply look up
the attempt on each scan. At the maximum possible session expiry plus
the merchant's settlement delay, require a fresh complete session and
order scan. Release the hold if both show confirmed absence and the
merchant guarantees those bounds. If the bounds or outcome are unknown,
escalate to support at 24 hours. Document an offline
`hosted-wheel resolve-attempt` command in the service README. With
admission disabled it takes the opaque attempt reference on standard
input, obtains the controller lock, repeats both scans, and clears only
a proven unissued or expired hold after merchant confirmation. Keep
a conflicting, paid, or still uncertain result for reconciliation.
The command neither repeats a create nor overrides a payment.

Count places as the union of open or unresolved sessions, starting
orders, and unexpired terms, replacing a session by its order once.
Keep confirmed sessions until accounted for. Bound outstanding unpaid
holds and throttle attempts at the private origin. Return the original
unexpired checkout only to its initiator. Reconcile under the same lock
on concurrent clicks for the last place. Admission requires a healthy
runner host, a verified release, a complete scan, and room.

Process confirmed reversals and overdue orders before new starts. Group
by verified customer and order by merchant creation time, then ID.
Retain existing confirmed terms. For overlapping purchases keep the
earliest valid one and fully refund duplicates or out-of-admission
payments. Check history even when discovering orders late. A later
year must be purchased after expiry and starts a fresh count. Associate
every change, including an old reversal, with its exact order.

| Observation | Act once and check again |
| --- | --- |
| Paid, missing grant | Show pending when access can be verified. Keep the deadline from original order creation. |
| Eligible, grant confirmed | Persist local pending intent by atomic rename and sync before writing `Starting`. Read it back at the merchant before starting one circuit. |
| Reboot with pending intent and `Starting` | Stop any surviving writer and inspect `state::load` under lock. Confirm the original valid first save. With no save and time left, retry one circuit. Resolve unreadable state or an outstanding write before another attempt. |
| First save before deadline | Write its UTC time and anniversary together. Reread before starting the continuous process or saying it started. Preserve the same timestamp on every retry. |
| No valid save by deadline | Stop and join, reread under lock, honor a valid earlier save, otherwise persist and confirm `RefundDue`. Never start thereafter. |
| Lost host with `Starting` alone | Resolve outstanding writes. Honor any confirmed term. If the first save is lost and no term committed, refund in full. An ambiguous write stays blocked for resolution. |
| Refund due | Look for a prior refund first. Request the remaining amount once, reconcile a lost reply, and keep it pending until gross reversal is confirmed. |
| Dispute, partial reversal, conflicting dates, unknown payment | Block new admissions, isolate the affected decision, and notify support privately. Keep unrelated confirmed terms running to their original ends. |
| Confirmed full reversal or expiry | Stop that order, mark it closed, remove its local data, and never resurrect it from a delayed event. |

If the metadata store is full or rejects the marker, block startup and
admission. For an unfulfillable order use the merchant refund record
itself to establish the remedy. Check the original order and refunds
first, request the remaining full refund once, verify it, and alert
support on any uncertainty. Reconcile existing refunds before interpreting
any absent marker. Test a full metadata map with no available slot and a
lost refund reply. Neither a missing marker nor a failed write authorizes
a new term.

Use this boundary for UTC instants at the runner's second precision.
Compare the merchant's authenticated HTTP Date against the interval
from request to response, allowing two seconds for rounding and drift.
Require a synchronized guest clock and compare each elapsed wall interval
with the monotonic interval. A jump or discrepancy over two seconds,
or missing trustworthy time, blocks new starts and admissions. Recheck
ambiguous saves against merchant time before settlement. Never extend
a known cutoff. Retain the merchant's subsecond precision when comparing
the deadline to a saved second. Late discovery never moves the cutoff.

```rust
fn earned(created: i64, saved: i64) -> bool {
    saved >= created && saved < created.saturating_add(86_400)
}
assert!(earned(0, 86_399));
assert!(!earned(0, 86_400));
```

Delete the order directory, temporary files, and attempt association
at final refund or expiry, with a boot sweep before serving and a retry
on each poll until removed, within 24 hours. Reduce merchant metadata
to the opaque order reference and outcome through the documented dispute
period, then remove it. Ignore settled historical orders past their last
possible end. Escalate unresolved old charges without granting new time.

* [ ] Lose a checkout reply, repeat the submit, and restart without the
  browser. Observe the duplicate with an unconditional retry. Require
  one create, one place, and eventually one writer.
* [ ] Exercise simultaneous buyers, the last slot, expired holds, a
  duplicate purchase, changed amount, and an unrelated customer.
  Test a create that never arrived, bounded clearance and refusal during
  uncertainty, a surviving pending intent, and clock jumps in both
  directions.
* [ ] Interrupt every write on both sides of application. Test a valid
  last-second save observed late, missing grant, no save, lost term
  reply, pending refund, unknown refund, and a reversal during a later
  year. Assert the exact end and submission counts.
* [ ] Rebuild from the merchant with no local directory. Check expiry
  and deletion on either side of the cleanup bound. Commit the controller.

Verify: `cargo test -p hosted-wheel --test reconcile` proves one active
runner per eligible order, no new term on replay, and one confirmed full
refund when startup fails. Merchant uncertainty never creates a new sale.

#### Task 1.8: Check Polar against the merchant contract

**Covers:** 5, 6, 7, 8

Create `src/polar.rs`, `tests/polar.rs`, and synthetic cases under
`tests/fixtures/polar/`. Use bounded HTTPS requests with timeouts,
no automatic write retries, and no response bodies in errors. Pin
[Polar-Version](https://polar.sh/docs/api-reference/2026-10/versioning)
to `2026-10`. Record the checksum of the
[versioned OpenAPI document](https://polar.sh/docs/openapi/2026-10.openapi.json)
used to construct the examples. On December 12 its SHA-256 was
`13a92737362f7d6abe2c71a22c389b49dbbdf0530681daf431a2878119c0ebd9`.
Review any differences before regenerating cases.
Exercise the actual adapter against a
local HTTP fixture server behind a test-only transport. Check outgoing
methods, identifiers, header, body, and pagination (library record, 3).
Keep both server URLs fixed in production code and forbid redirects.

Use one fixed-price, one-time product, an immediate payment method, and
one visible license benefit. A checkout body in the fixture is

```json
{"products":["00000000-0000-4000-8000-000000000001"],"currency":"usd",
 "allow_discount_codes":false,"allow_trial":false,
 "metadata":{"wheel_attempt":"synthetic-attempt"}}
```

* [ ] Verify `POST /v1/checkouts/` and page `GET /v1/checkouts/`
  through expiry or resolution. Match metadata yourself, rereading the
  original checkout by ID. Test a match on page two and refuse unknown
  or contradictory status. Never trust a browser return.
* [ ] Read `/v1/orders/`, `/v1/benefit-grants/`, `/v1/disputes/`, and
  `/v1/refunds/` to completion. Join grants to the customer and benefit,
  verifying order association where available. Require a paid order
  in the configured environment and organization, matching session,
  product, exactly one item with the configured `product_price_id`,
  one fixed unit (the fixed-price `units` field may be null), no
  subscription, `currency == "usd"`, `subtotal_amount == 9300`, zero
  discounts, and no reversal. Reconcile gross, tax, balance, and due
  amounts. Refuse unexplained differences. Never silently drop a payment.
* [ ] Validate via `POST /v1/license-keys/validate` with expected
  organization and benefit and no usage increment. Check the returned
  customer, status, and grant. Discard personal fields and the key.
  Prove invalid, rotated, and wrong-benefit responses disclose nothing.
* [ ] Read, merge, `PATCH`, and reread `/v1/customers/{id}` metadata
  under a single writer. Reserve `ew_` plus 32 order UUID hex digits.
  Keep a compact versioned value within 500 characters. Exercise the
  50-key limit, unrelated fields, removal, and grant changes. Never
  evict another value. On insufficient space stop new admissions and
  resolve any unfulfillable payment through the merchant.
* [ ] Check existing refunds and the current order before
  `POST /v1/refunds/`. Send the original `order_id` and an accurate
  `reason` such as `duplicate` or `service_disruption`. Use the current
  `refundable_amount` as `amount` for the remaining net,
  verify returned tax and gross total, and leave `revoke_benefits`
  false where another purchase could rely on the grant. Follow the
  [refund rules](https://polar.sh/docs/features/refunds). Exercise
  rate limits, dropped pages, pending refunds, and malformed replies.
  Commit the adapter and sanitized examples.

Verify: `cargo test -p hosted-wheel --test polar` first fails on a
mismatched fixture and passes after correction. The tests cover all
four operations. They establish the client's behavior only. D2 checks
the actual merchant contract.

#### Task 1.9: Supervise one isolated writer per verified order

**Covers:** 4, 5, 6, 8

Create `src/{runner,supervisor}.rs` and `tests/runner.rs`. Derive a
filesystem component as lowercase hex SHA-256 of the environment and
verified order ID with a delimiter. Take a singleton controller lock and
maintain one supervised child per component. Use the runner's state
lock as a second check. Keep an order's control record outside the
child's writable directory. Persist the end, pending first-save intent,
release identity, and current count's origin and discontinuity flags
by atomic rename. No history of observations or backup copy.

Use a fixed command through Bubblewrap in the guest. Bind only the
runtime closure and one verified release read-only, one private state
directory writable, and private temporary space. Clear inherited
environment, descriptors, credentials, and network access. The inner
commands are

```sh
first-turn --wheel /wheel --state /state/count
prayer-wheel turn --wheel /wheel --state /state/count
```

Use absolute executable paths in production. Keep the parent responsible
for shutdown, with a separate watchdog for each deadline, a process group,
parent-death handling, and systemd control-group cleanup on service loss.
On every spawn compute remaining time from the recorded absolute cutoff.
Reject nonpositive durations. Recheck wall time on wake and on clock
changes. At cutoff stop and reap the child before examining the final
state. Test these policies without namespaces using disposable real
children in the build. Part 2 tests the real sandbox in a VM.

On boot reconcile before starting. During a merchant outage a previously
confirmed term may continue only to its known end. Poll the release
verifier independently. For a changed release stop one runner, collect
its final old save, and pass the same state to the new child. Retain the
old version attribution until a new save advances. A crash between
switch and observation must show uncertain attribution honestly.
If the new release fails, stop it and restore the old directory and
runner without changing the end. Move on to the next order only after
a successful save. Never switch an unconfirmed first save.

* [ ] Start two buyers and try a second writer on the first state file.
  Assert separate paths, failed second lock, and two advancing counts.
* [ ] Interrupt mid-circuit, change release, corrupt a test prayer,
  and restore. Check no partial increment and correct attribution.
* [ ] Compare actual saves. Set an interruption flag on process exit,
  a bad save, or no progress for `60 + 2 * prayer_count + 60` seconds
  at the one-second beat. Exercise a live child that never advances.
  Show a regressed count as read. On lost or corrupt active state stop
  the old writer first, start fresh, and mark the gap and new origin.
  Never apply this reset to a pending first turn.
* [ ] Stop during merchant delay and across expiry. Verify no remaining
  child or restart. Commit the supervisor and tests.

Verify: `cargo test -p hosted-wheel --test runner` passes with the
real executable built by Cargo. An empty host resumes a
confirmed order to its original end and reports unavailable history.

#### Task 1.10: Serve the offer and the buyer's private status

**Covers:** 2, 4, 5, 6, 7, 8

Create `src/{main,config,http}.rs`, `tests/{http,journey}.rs`,
`tools/hosted-wheel/README.md`, and a new indexed ADR under `docs/adr/`
using the next free number at merge and the slug
`hosting-runs-on-a-separate-origin`. Update `README.md`, ADR 0012's
related decisions, and `docs/site.md`. Follow the voice reference for
the offer and use the site's ordinary checks. Keep the public link out
until D4.

Provide an off-by-default `fixture` Cargo feature and a separate
`hosted-wheel-fixture` binary gated by `required-features = ["fixture"]`
in `tools/hosted-wheel/Cargo.toml`, with its entry point at
`src/bin/hosted-wheel-fixture.rs`. Only that binary may inject a test
merchant endpoint, release source, or clock into the same controller.
Use synthetic state and a private socket. Check that the ordinary
binary rejects those overrides and that the default build omits the
fixture. Run `cargo test -p hosted-wheel --features fixture` as well.

Wire `hosted-wheel serve --config` to the four routes in the common
rules. Implement and test the offline resolution command of 1.7.
Use a Unix listener, bounded HTTP parsing, a bounded request queue,
and timeouts. Separate slow merchant I/O from watchdogs and the
release poll. Return the offer with the total price rules, one prepaid
year from the first save, UTC end, no rebill, no cancellation needed,
the 24-hour full refund rule, and help and portal links. Explain
separate operation while the browser is closed, no uploads, no assurance
of effects or service level, possible count loss, data lifetime, potential
disclosure from sharing a key, occupied slots, and why to recover access
instead of buying again. Use the approved price. Require the merchant
to show applicable taxes and final total before commitment.

Return the checkout URL by redirect only to the initiator. Verify exact
Host and Origin on both forms. Accept a key only in a size-limited HTTPS
form body and never echo it. Validate it on each return and resolve the
current verified customer, benefit, product, and order. Omit identifiers,
customer fields, raw responses, and write actions. No cookies, local
accounts, user mail, third-party scripts, or analytics. Rate-limit
failures. Withhold status on an unknown or failed check and give a retry
and recovery path. Send these headers even on failures

```http
Cache-Control: no-store
Referrer-Policy: no-referrer
Content-Security-Policy: default-src 'none'; form-action 'self'; frame-ancestors 'none'
```

Test hosted checkout redirects in the browser. Scope `form-action` to
the service and the exact merchant checkout origin where required for
the redirect. Keep the key form restricted to the service.

For one verified customer show the retained active term first, then an
eligible pending start, then the latest pending refund or ended order.
Report a duplicate refund separately without obscuring a running Wheel.
Never accept an order selector. Test a current year with a pending
duplicate refund and a late reversal on an earlier year.

Show pending, running, interrupted, refund pending, and ended states.
Give the saved number and UTC last completion, version link, count
origin or unknown history, possible gaps and regressions, save cadence,
runner state, and explicit UTC end when known. Distinguish the first
immediate save, later saves normally a minute or more apart, and a last
save on orderly stop. Never estimate from elapsed time.

* [ ] Observe a failing cross-buyer disclosure test using distinct
  synthetic keys. Check wrong origin, wrong host, bad key, query
  parameters, rotation, stale order, timeout, and log redaction.
* [ ] Join a temporary server, fake merchant, real release fixture, and
  real runner. Pay with the browser and controller absent. Return from
  a fresh client, lose the host, rebuild, expire, buy again, then refund
  the old order. Verify order isolation (library record, 4).
* [ ] Document configuration, credential rotation, admission shutdown,
  private alerts, first save inspection, release rollback, cleanup,
  host fencing, rebuild, and escalation. Record the service boundary,
  December 12 choices, and technical reasons in the ADR and index.
* [ ] Run workspace checks from a fresh tracked tree. Commit and merge
  the service independently of D1. Supply part 2 with the exact source
  revision, locked inputs, and test results.

Verify: `cargo test -p hosted-wheel --test http --test journey` with the
pinned executable and `bin/check` pass. A stopped service leaves the
public render unaffected. There is still no paid link or enabled sale.

### Part 2: weforge-infra, isolate the hosted service on the Pages guest

Build a pinned service package and a disabled-by-default deployment
on the existing Pages guest. Give it a distinct HTTPS origin, bounded
resources, and private storage. Keep the public site usable through a
service failure. Done when the reviewed package and module have merged,
the VM checks demonstrate isolation and recovery, and a private runbook
supports D2 and D3. No sale depends on listening. Dispatch preparation
alongside part 1, then take the final source pin from 1.10.

**Requirements**

1. Reproduce the reviewed Rust controller and both runner commands from immutable source with the same locks and checks.
2. Keep the service, writers, and secrets separate from one another and from Pages, including private traffic, backups, logs, statistics, and dumps.
3. Admit traffic only through one exact HTTPS name. Keep the free site usable if the controller or merchant fails.
4. Prove the fixed limit, opt-in opening, host replacement, cleanup, and rollback without making a real purchase.

#### Task 2.1: Package the reviewed controller and pinned runners

**Covers:** 1, 4

Create `os/guest/pages/hosted-wheel/package.nix` and expose a
`hosted-wheel` check in `flake.nix`. Follow `os/guest/seed/tools.nix`
for the fixed-output Git fetch and `os/guest/pages/audio-place/package.nix`
for the Rust platform. Pin the exact merged commit and content hash of
`https://seed.weforge.build/z3qzBQqJpzAQnQ1NRfUXxUT7eXNb6.git`.
Prepare module and fixture work while awaiting the pin. Build two
derivations from the final source. The production package enables no
test features. A separate VM-only package uses `--features fixture` and
installs the fixture binary for 2.3. Keep it out of the guest closure
and deployment outputs. Use the source
workspace lock for all three installed binaries. The separate upstream
test fixture uses the vendored lock. Use fixed Cargo dependency hashes
for both sets. Include the MIT notice and run only offline tests
during the build.

```nix
cargoBuildFlags = [ "-p" "hosted-wheel" "--bins" ];
cargoTestFlags = [ "-p" "hosted-wheel" ];
```

* [ ] Add a check for the controller, `first-turn`, and `prayer-wheel`.
  Observe the missing package before wiring the derivations.
* [ ] Build only the needed targets. Verify the release ID and the
  service and runner versions. Keep runtime Git, trust roots, and
  Bubblewrap explicit in the service path. No access to seller data.
* [ ] Check available memory with `free -m` before heavy evaluation.
  Follow this repository's `AGENTS.md` for the memory floor and wrappers.
  Run one check at a time and commit the package and pin.

Verify: `tests/run --check hosted-wheel` builds all three binaries and
runs the offline tests. A wrong source or dependency hash fails the build.

#### Task 2.2: Separate the controller, runners, and private HTTPS route

**Covers:** 1, 2, 3, 4

Import a new `os/guest/pages/hosted-wheel/default.nix` from
`os/guest/pages/default.nix`. Add assertions to `os/checks.nix` and
fixture settings to `tests/nixos/guest-pages.nix`. Use an exact name
under the site's domain, verified to route to the guest through the
existing Pages fallback. Reserve it against static registration. Check
the current edge rules and any statistics changes before choosing it.
No wildcard, alternate name, default host, or static path may proxy the
service. Verify TLS server name and HTTP authority agree. Only the
specific virtual host proxies the three public routes to the Unix socket.
Do not forward `/health`. Disable request and error detail, body capture,
shared caches, and statistics for this host.

Use a dedicated system user, a private state root outside the publisher
and backup paths, and a socket group that grants Caddy connection only.
Use a private configuration and systemd credentials outside the store.
Keep secrets absent and sales disabled in the initial deployment.
Separate the socket directory from writable order state. Start with
these service restrictions and verify compatibility with nested namespaces

```nix
serviceConfig = {
  User = "hosted-wheel";
  StateDirectory = "hosted-wheel";
  StateDirectoryMode = "0700";
  PrivateTmp = true;
  ProtectHome = true;
  ProtectSystem = "strict";
  NoNewPrivileges = true;
  LimitCORE = 0;
  KillMode = "control-group";
  Restart = "on-failure";
};
```

Add a bounded slice with explicit memory, CPU, and process ceilings,
a disk budget with a free-space cutoff, and private transient files.
Keep the controller out of the publisher, songs, other service state,
and raw secrets. Permit the controller's required outbound reads.
Each child sees only its state and read-only runtime and release, with
no network. Exclude state from snapshots, archives, crash collection,
and swap that could retain private data. Check host-level coverage too.
Use only sanitized health signals for support. Stop or isolate an old
instance before allowing another controller to write.

* [ ] Assert disabled configuration exposes no checkout. Fail the
  policy check deliberately with an overlapping host or backup path.
  Assert that the production closure excludes the fixture derivation
  and that no test hook can be configured there.
* [ ] Install the exact route, permissions, service, and limits.
  Check the existing audio, status, and static routes still work.
* [ ] Run the policy checks and commit both module and fixture changes.

Verify: `tests/run --check guest-policy fixture-policy renderers` passes.
The baseline needs no live credential. No other tenant needs a new grant
unless routing evidence demonstrates a conflict, which must be resolved
and tested before activation.

#### Task 2.3: Exercise isolation and recovery in the Pages VM

**Covers:** 1, 2, 3, 4

Extend `tests/nixos/pages.nix` and `tests/nixos/guest-pages.nix`.
Add `tests/nixos/hosted-wheel.rs` using
the existing fixture CA, seed, DNS, and synthetic buyer records.
Test the production package's refusal of clock and endpoint overrides
before selecting the VM-only derivation from 2.1 to control time and
the fake merchant. Keep the
production binary unable to select arbitrary endpoints. Exercise real
namespace restrictions and processes. Record the procedure in
`docs/operations.md` and `docs/recovery.md`, and deployment results in
`docs/evidence/2026-12-wheel-revenue.md` in this repository.

Use the existing VM driver only to run commands. Keep new decision
logic and fixture assertions in a Rust test executable, packaged with
the test inputs. Require the first command to succeed and both access
probes to fail, then repeat against the service's actual mount namespace.

```sh
systemctl is-active hosted-wheel.service
runuser -u hosted-wheel -- test -w /var/lib/pages-audio
runuser -u hosted-wheel -- test -w /var/lib/private/git-pages
```

* [ ] Demonstrate the missing route with a fixture name. Test POST
  access on the exact name, aliases, alternate ports, wrong SNI,
  mixed Host, plaintext, and the static host. Require generic denials
  with no request contents. Confirm a unique synthetic marker is absent
  in journals, Caddy logs, public counts, cache files, and backup input.
* [ ] Prove two real child namespaces cannot read each other's files,
  see credentials, reach the network, or write a release. Attempt
  writes to publisher and song files from inside the service. Stop the
  controller and fetch public HTML, a face, and a range of audio.
* [ ] Set the fixture cap to two, reserve the final place concurrently,
  and reject the next request. Reboot with a pending order. Simulate
  loss with a fresh state volume after fencing the old service. Check
  the original dates, visible count gap, expired-state cleanup, and
  continued fulfillment when sales are closed.
* [ ] Compare the candidate guest and host closures against the deployed
  set. Document affected services, activation, shutdown, private alert
  routing, rollback, and the D2 measurement. Commit after both checks.

Verify: `tests/run --check pages` passes offline, then `tests/run --quick`
passes. Preserve the full suite for the merged deployment candidate.
A package check, policy check, or VM failure keeps admission disabled.

## Deploy tasks

Create these as separate tasks with label `deploy` in the indicated
repository. They stay outside both build chains. D1 is independent.
D2 precedes D3, then D4. Record each result by slug, including revision,
UTC, check, and observed outcome, in that repository's evidence. Keep
the public summary in `docs/evidence/2026-12-wheel-revenue.md` in
escapewheel.org. Give each activation edit its own reviewed patch.

### D1 · escapewheel.org · deploy · Publish the complete sequence

* [ ] Check that both outstanding second castings have reached the live
  site by the [entry routine](../../new-entry.md). Read their actual
  slugs and compare all seven songs with the design. Run
  `target/bin/site song --served` with each slug, checking sizes and
  hashes. A missing entry or mismatched enclosure leaves the option off.
* [ ] Add only the seven verified slugs to `site/sequence.toml`.
  Never copy the test selection. Run `bin/check`. In private scratch
  outside the checkout stage the seven served files under their actual
  `<sha256>.mp3` names and recheck sizes and hashes. Use
  `target/bin/site preview --audio "$audio_dir"` by
  [the preview procedure](../../site.md#the-preview). From a phone on
  the private network check layout, start once, listen through 07, and
  verify silent reset to 01. On a second pass check choice, pause,
  retry, and manual resumption if the browser blocks advance. Stop the
  preview and discard the temporary audio. Keep home wording intact.
  Merge the selection only after that proof.
* [ ] From the seed's canonical `main` run `target/bin/site publish` by
  [Publishing](../../site.md#publishing). Check the new pages tip, the
  served HTML and Markdown, seven links and enclosures, and a complete
  listen on the published page, including final silence and replay.
  Roll back by removing the selection in a patch and republishing.

Done when the seven live songs play once in order from one start and
each remains individually reachable. A five-song preview cannot close D1.

### D2 · weforge-infra · deploy · Prove fulfillment and measure the guest with sales closed

* [ ] From merged infrastructure run `tests/run` in full, compare
  closures again, and follow `docs/operations.md` under Deploy and roll
  back. Keep the existing deployment guard and maintenance rules. Stop
  for coordination if other changes would restart the controller guest.
  Confirm the new name, DNS, TLS, no access through aliases, the
  commit-specific manifest, and normal public responses. Keep public
  checkout closed. Use a private test route to the same deployment.
* [ ] Have the operator open and verify the account, including seller
  and support details, if not already done. Submit the real hosted
  prayer wheel for review, including the absence of uploads or promised
  effects. Record acceptance or refusal privately. Keep any necessary
  additional privileged action at deploy and report it to the liaison.
* [ ] Isolate the [Polar sandbox](https://polar.sh/docs/integrate/sandbox)
  from live credentials, state, products, and endpoints. Repeat the
  contract tests there with a synthetic purchase (library record, 5).
  Check price, taxes, supported countries and immediate methods,
  direct links, duplicate submit, abandoned and completed checkout
  reuse, order creation versus payment time, a second buyer, grant
  delivery by merchant email, verified portal recovery, key rotation,
  and the customer fields exposed by public key validation. Explain
  the observed disclosure before purchase. Confirm no shared key can
  select someone else's order.
* [ ] Close the browser before polling. Check pending, first save,
  turning, device change, failure, same-customer duplicate and refund,
  and a term read after a grant change. Stop and fence the test host,
  clear **test storage only**, rebuild from the sandbox with checkout
  closed, and verify recovered sessions, original dates, and a visible
  count gap. Use the test clock in a separate sandbox harness for
  deadline, expiry, fresh purchase, and a late prior refund. Verify
  gross refunds, no damage to a later grant, and eventual cleanup.
  A failed or untestable merchant assumption keeps sales closed.
* [ ] Measure once alongside normal public traffic. Record idle and
  trial memory peaks, CPU, space including fetch and switch, and public
  HTML and audio response times and errors. Start three disposable
  runners if the configured budget permits, observe multiple saves and
  a release switch, and choose a cap below the safe tested group size
  with room for a restart. Show the final place accepted and the next
  refused, including simultaneous requests. If no safe positive cap
  remains, keep closed and return the allocation decision to the liaison.

Done when the private record distinguishes actual sandbox observations
from simulated time, identifies the limits, and confirms no harm to
the public site. Merchant refusal goes back to the liaison. Investigate
FastSpring next, proving eligibility, checkout, key-to-order matching,
term tag readback after restart, and full returns through the same
four operations. Change only the adapter and provider-specific setup
if proved compatible. Repeat D2 before proceeding. No second adapter
is built speculatively.

### D3 · weforge-infra · deploy · Enable verified live checkout

* [ ] Require explicit merchant acceptance of this product, the D2
  results, private support and dispute-period arrangements, and verified
  live product, tax, key, time, refund, and credential settings. Clear
  sandbox routing. Confirm the live configuration rejects test inputs.
* [ ] With sales closed reconcile all outstanding sessions, orders,
  terms, and refunds. Set the measured fixed cap and enable admission.
  Verify the HTTPS offer and route to the merchant without completing
  a real charge. Account for any checkout opened in this proof until
  it expires. Verify public routes and absence of private telemetry.

Done when live checkout is reachable and the test and live observations
are recorded separately. If proof fails, close admission immediately,
account for all outstanding checkouts, and continue fulfilling or
refunding existing purchases under their original terms. A rollback
must preserve the merchant record and a single controller.

### D4 · escapewheel.org · deploy · Publish the one link on Approaches

* [ ] After D3 add one plain link to the verified offer in
  `site/copy/approaches.md` beside the installation route and before
  the paragraph introducing the quotation. Keep the quotation separate.
  No price, tracking arguments, home edit, script, or embedded checkout.
  Add an assertion in `tools/site/tests/render.rs` for one matching
  link in each of the HTML and Markdown versions and none on the home
  page. Confirm no service request on load.
* [ ] Run `bin/check`, merge, publish from canonical `main` using
  `target/bin/site publish`, and follow both served links to the live
  offer. Verify self-hosting and all free pages still work with the
  service unavailable. Record the independent release outcomes.
* [ ] On withdrawal close admission first, reconcile outstanding
  checkouts, then remove the link by patch and republish. Continue the
  existing terms or provide the approved remedy.

Done when the quiet link reaches the accepted live route, the free
site remains independent, and the evidence identifies exactly which
journey ran in test mode. A live payment is unnecessary for this check.

## Library

Which testing technique distinguishes the behavior a stand-in can
prove about interrupted purchases from the behavior we must confirm
with the real merchant before opening checkout? The
[design's reading](../specs/2026-12-12-wheel-revenue-design.md#library)
already covers state isolation and retries. The library was consulted
separately for the plan's tests. The passages and judgments are in
`pentaxis93-library: citations/escapewheel.org/2026-12-12-wheel-revenue.md`.
The record lists no corrections.
