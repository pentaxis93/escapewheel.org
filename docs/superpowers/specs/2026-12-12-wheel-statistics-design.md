# The Escape Wheel's statistics, counted by its own server: design

Slug: wheel-statistics
Home: escapewheel.org (`rad:z3qzBQqJpzAQnQ1NRfUXxUT7eXNb6`), for the
Statistics page, the foot's count, the records, and this spec. The server's
side is in weforge-infra: the pages guest, and edge.

Status: the foot's number, decision 10 below, was withdrawn on 2026-12-19
([ADR 0028](../../adr/0028-the-site-s-statistics-are-drawn-from-its-own-server-s-requests-and-identify-no-visitor.md#amended-2026-12-19)).
Written on 2026-12-12 by the hand wheel-statistics, from an envoy
brainstorm. The liaison sat in the operator's chair and answered from the
operator's decisions and standing decisions. Every answer that no decision
of the operator's covers is in
[Answered from silence](#answered-from-silence). Revised the same day to
two outside reviews, by Gemini 4 Neon and by GPT-6.3 Astra, which gave 42
findings between them ([The outside reviews](#the-outside-reviews)). The
revision changed the design in seven places. The liaison, as envoy,
confirmed five of them as proposed and one with a change, and carried the
seventh to the operator with a question the reviews reopened
([Open with the operator](#open-with-the-operator)). The words the public
reads are drafts until the operator approves them
([The public words](#the-public-words)). Approved on 2026-12-12 by the
liaison, as the operator's envoy, with those items open and one proof
still to come: that the PROXY header edge sends carries the rewritten
source ([The country, at edge](#the-country-at-edge)).

Amended on 2026-12-12 by the hand counts-from-zero, to the operator's
decision of 08:11Z that the public counts begin at zero once the country
is read (decision 12). The earlier text stays; each place the decision
changes carries a dated line beside it.

## Intent

escapewheel.org gains statistics of its traffic. Its own server counts the
requests that reach it and keeps them in a store built for analysis over
time. The site shows the counts on a Statistics page in its main
navigation, and at each page's foot as one number that leads to that page's
place on the Statistics page.

Nothing is counted in a browser, nothing is sent to another party, and
nothing kept identifies a visitor. The operator put the change ahead of all
the city's other work on 2026-12-12, to be designed and deployed in hours,
so the design takes the smallest shape that satisfies every decision below
and leaves the rest to later changes.

## The operator's decisions

Given on 2026-12-12, each with its reason.

1. **One set of counts per page.** The page is the site's unit.
2. **Only what passes through the site's own server is counted.** There is
   no script that tracks, no cookie, nothing stored on a visitor's device,
   and no third-party counter or analytics. The site's
   [decision on banners](../../site.md#consent-and-privacy-banners) applies.
   Counting at the server includes requests from agents and crawlers
   that a script on a page would miss
   ([ADR 0009](../../adr/0009-agents-are-first-class-visitors-and-the-site-serves-them-at-full-depth.md)).
3. **Nothing identifies a person, even for a day.** A request's address is
   read for its country and dropped at once. There is no visitor
   identifier, no fingerprint, and no daily hash, so there are no unique
   visitors, no return visits, and no paths. Reason: the statistics then
   hold no tracker of any kind, no privacy notice is needed, and it is the
   fastest to build. Accepted cost: unique and returning visitors are not
   counted, and their history cannot be recovered later.
4. **What a request gives is kept:** its page and time, its kind of visitor
   and that visitor's own name, where it came from, its country, its
   language, and its class of device.
5. **Rotations and witnesses are two quantities, counted apart, and neither
   ranks above the other.** A rotation is every load, a crawler's and a
   reload included. A witness is a load in which a reader met the page: a
   person's browser, or an AI agent fetching for a conversation, and not a
   crawler. Reason: they measure different things, the site's reach and the
   pages actually read.
6. **The kinds of visitor are not fixed in advance.** A request's
   description of itself (its user agent, its referrer) is kept whole and
   classified when it is read, not when it is stored, so that the kinds can
   grow and be redrawn over the whole history. Reason: the kinds of visitor
   are changing, and a classification fixed at storage loses what it did
   not foresee.
7. **As much is captured as a well-designed data structure allows.** A
   small relational database, such as SQLite, is welcome. Reason: the data
   is kept for analysis over time.
8. **The site's own store only.** Sending requests to PostHog was
   considered and set aside. Reason: the dashboard is on the site in any
   case, and a third party adds an integration and would need a privacy
   notice.
9. **A first-class, public statistics page in the site's main
   navigation.**
10. **At each page's foot, one number: that page's witnesses, linking to
    its detail on the Statistics page.** Reason: it is the count of the page
    being read, and not merely fetched.
11. **The data's use** is to read who the site's readers are, so that later
    changes to the site rest on it.
12. **The public counts begin at zero, at one moment, once the country is
    read** (given at 08:11Z, after the design's approval, carried by the
    liaison). Public files and pages count only requests from the
    beginning onward, after edge starts reading the country. The country
    breakdowns include requests whose country is not known. So the kept
    logs seed nothing; the Statistics page carries
    no date lines, and its copy gains one sentence saying that the
    breakdowns cover whole days through yesterday; and the page is
    published once the counts begin. Reason: every count has a country
    from its first hour, so the page explains itself without dates; the
    kept logs' six weeks would come with no country and would stand under
    the not-known country in the cumulative breakdowns for good. Accepted
    cost: those six weeks of history, and the page going public about a
    day later, after the country step. It replaces item 14 of
    [Answered from silence](#answered-from-silence) for what is public,
    and settles the seeding question that was
    [open with the operator](#open-with-the-operator). The plan sets how
    the counts begin: collection runs from its deploy, privately; the
    counting writes no public file until the beginning, a step run once
    on the first UTC day that starts after edge's step is shown working,
    which deletes every row before that day; and from then the counts are
    drawn from that day on.

## What the envoy answered from the record

The liaison amended the charge on 2026-12-12 from a review of it, and
answered as envoy. These rest on the decisions above and on the
repositories as they stand.

- **Where decision 3 meets decision 6 or 7, decision 3 governs.** A
  request's description of itself stays on the server, and the public pages
  show aggregates only. Whatever is kept must leave decision 6's redrawing
  of the kinds over the whole history possible.
- **A witness includes a reload,** since the design keeps nothing that
  could set one apart (decision 3).
- **A page's Markdown twin counts as the same page** (decision 1, and
  ADR 0009: an agent reads the twin).
- **The numbers are readable without a script** (ADR 0009).
- **The foot's number is not written at publish time.** It would be older
  than the Statistics page it links to
  ([ADR 0014](../../adr/0014-the-site-keeps-nothing-that-is-no-longer-true.md)),
  and two renders of one commit would differ.
- **This spec, and not the plan, gives the contract between the two
  repositories:** the routes, the data's shape, and the caching.
- **Statistics get a record of their own,** by
  [ADR 0001](../../adr/0001-escapewheel-org-records-the-decisions-of-its-public-face-here.md).
- **The header and footer follow the
  [navigation goal](../../adr/0027-best-practice-navigation-in-the-header-and-footer-is-the-top-priority.md).**
- **The colophon's sentence changes no later than collection goes live**
  (ADR 0014), and its words are the operator's.
- **If edge's change would hold the first deploy back, collection goes live
  first and the country follows as the change's next step.**

The envoy also answered that nothing seeds the store, on the charge's
premise that no access log exists. The premise does not hold
([What was verified](#what-was-verified)), so that answer is set aside and
the question is [open with the operator](#open-with-the-operator).

## What was verified

Read in the repositories on 2026-12-12. The live guest was not read.

- **The pages guest keeps an access log today.** NixOS's Caddy module
  gives every virtual host a file log under `/var/log/caddy` unless told
  not to (the pinned nixpkgs,
  `nixos/modules/services/web-servers/caddy/vhost-options.nix`, the default
  of `logFormat`), and the pages module does not tell it
  (weforge-infra, `os/guest/pages/default.nix`). weforge-infra's
  song-hosting design recorded the logs on the guest on 2026-12-02: rolled
  by size, outside the backup, each line a request with its time to the
  second, its path and query, and its headers. The address in them is
  edge's. A commit that removes them, `aeaaf70` ("pages: Keep no
  identifier of a visitor"), is in weforge-infra's store and is not on its
  `main`.
- **edge hides the visitor's address.** edge (HAProxy) passes TCP 443
  through unopened, routed by the name in the TLS hello, and adds no PROXY
  protocol, so every tenant sees edge as its client, and edge logs nothing
  for a connection (`os/lib/tenants.nix`). The pages guest receives every
  name outside the host's zone that no tenant declares, so every Pages
  site shares its TLS backend. metal-1 probes the pages guest's port 443
  directly, past edge (`os/host/metal-1/tenants.nix`).
- **The pinned HAProxy can rewrite a connection's source address before
  it is passed on.** HAProxy 3.3.11, read in its configuration manual:
  `set-src` is usable on a TCP request's connection, session, and content,
  and the manual names masking a source address for privacy as its use;
  the `map_ip_ip` converter reads an address's network in a table and
  returns the address the table gives; `send-proxy-v2` sends the PROXY
  protocol to one server. That the header then carries the rewritten
  address is not stated in the manual in so many words, and
  [is to be proven first](#how-it-is-proven).
- **The pinned Caddy accepts the PROXY protocol without a plugin.** Caddy
  2.11.7's stock build holds the `proxy_protocol` listener wrapper. Read
  in its source: a source address on the wrapper's `allow` list, given as
  a network prefix, may send the header and need not; any other source's
  header is not trusted.
- **Caddy's log writer to a socket** makes each write on the request's own
  path, with no deadline, and prints the line to Caddy's own output when
  the socket refuses it (`modules/logging/netwriter.go`, in the same
  source). Caddy's output goes to the guest's journal, which is kept on
  disk for 14 days (`os/mixin/base.nix`).
- **The guests are small:** the pages guest has one virtual processor,
  1 GiB of memory, and 8 GiB of `/var`, with a health condition that fails
  at 90 percent; edge has one virtual processor and 1 GiB of memory.
- **The backup takes an SQLite database by a copy:**
  `weforge.backup.copies` has a copy kind for one. It makes the copy in a
  scratch directory, sets it under `/var/lib`, and leaves it there until
  the next night, so a database costs its size twice on `/var`
  (`os/mixin/backup.nix`, `os/mixin/backup-copy.sh`).
- **A country database is packaged:** the pinned nixpkgs holds DB-IP's
  free country database of 2026-05, under CC BY 4.0, which needs no
  account and no download at run time. weforge-infra admits no unfree
  package for this.
- **The host caches pages:** git-pages serves HTML with
  `max-age=60, stale-while-revalidate=3600`
  ([docs/site.md](../../site.md#publishing)), so a page shown again from a
  browser's cache may reach the server late or not at all.
- **The render checks every link of the site's own:** a link with a
  fragment must find an element of that `id` in the page it names, and a
  link must name a file of the rendering unless it is under the audio
  path (`tools/site/src/output.rs`).
- **The header's links are held to one row at 360 px** by
  `tools/frames/test-site.mjs`, which counts three links today and
  compares their tops, and would pass a link whose own words wrap.

## The design

### The whole, in one view

```text
visitor ──TLS──▶ edge ───────────────────▶ Caddy (pages guest) ──▶ git-pages
                 reads the country,           │  lines for the site's hosts,
                 passes on a made-up          │  over a loopback datagram
                 address that spells it       ▼  socket
                                           collector ──▶ the store (SQLite)
                                                            │  every five minutes
                                                            ▼
                                           counting, by the rules ──▶ the public counts
                                                                        │  /counts/…
visitor ◀── Caddy serves the counts from the site's own hosts ◀─────────┘
```

Collection stands beside the path a page takes and never in it. The
visitor's address stops at edge. The store holds what requests said, in
the reduced form the store admits; the counts are drawn from it by rules
each time they are written, so a change of rules redraws the whole
history.

### What is counted

- **A page** is an HTML document of the site, named by its address: a path
  made only of segments of lowercase letters, digits, and hyphens, each
  followed by a slash, as `/`, `/wheel/`, and `/entries/9-unison/`. Every
  address the render writes for a page has this form. The form is
  `^/([a-z0-9-]+/)*$`, read on the path as sent, with no decoding. A
  request for the address followed by `index.html` or by `index.md`, the
  page's Markdown twin, is a request for that page. A path under the
  counts' path or the audio path is never a page's.
- **A rotation** is a `GET` of a page that reached the server and that the
  server answered with status 200 or 304, on any of the site's host names,
  by any visitor. A 304 is the server's word that a saved copy still
  holds: a browser showing the page again asks for it, and so may a
  crawler or a cache. Both are counted as requests for the page that
  reached the server, which is all a server can count.
- **Not rotations:** a `HEAD` or any other method; a redirect, as from an
  address without its last slash; a partial answer; a missing address; and
  every request for anything but a page.
- **A witness** is a rotation whose visitor's kind the rules mark as a
  reader's. The first two such kinds are `human` and `agent`. A reload is
  a rotation, and a witness where its visitor is a reader.
- **The site's four host names** count as one site, and a page's counts
  are summed over them: `escapewheel.org`, `www.escapewheel.org`,
  `escapewheel.weforge.page`, and
  `z3qzbqqjpzaqnq1nrfuxxut7exnb6.weforge.page`. The operator declares
  them, as for audio. A request's host is the one it named to Caddy, in
  lowercase, without a port or a last dot; a request whose host is none of
  the four is not the site's.
- **A day** is a day of UTC.

The server counts by address. Which addresses make up one page of the
site is the site's to know: an entry's own address, and the address of
its face alone, `/faces/<face>/`, which names the entry as its canonical
address. [The site](#the-site) adds the two.

### Collection

**The file logs stop.** No virtual host of the pages guest keeps an access
log in a file, whoever declares it, and Caddy has no directory to write
one in. This is the substance of weforge-infra's commit `aeaaf70`, which
this change takes up; its other parts, on Caddy's error log and on
git-pages' request lines, come with it. The files already kept are
removed, after [the seeding](#open-with-the-operator) if the operator
wants it. (2026-12-12, decision 12: nothing seeds the store, and the
files are removed after collection goes live.)

**The stream.** Caddy writes an access log for the requests to the site's
four host names, and for no other site's. It is a stream of lines to a
loopback UDP socket that systemd holds for the collector, and it is
written to no file. A datagram socket on loopback is named, and not left
to the plan, because of what was verified: Caddy writes each line on the
request's own path with no deadline, and a Unix socket of either kind
makes the writer wait when its reader stalls. A loopback UDP write does
not wait: when the reader's buffer is full, the kernel drops the
datagram. systemd holds the port while the collector restarts, so the
write is not refused either. Caddy leaves out of each line what the
collector does not use (the answer's headers, the TLS details, the
client's port), so that a line stays far below a datagram's size.

**The collector** is a small Rust program beside Caddy. It reads each
line, [admits](#the-store) what the store holds, drops everything else,
and writes the store. It holds these properties, each of which
[is proven](#how-it-is-proven):

- **It is never in a page's path.** A page is answered as fast as before
  whether the collector runs, has stopped, restarts in a loop, or hangs
  with its socket's buffer full.
- **Delivery is at most once.** Nothing retries a line and nothing sends
  one twice. A short absence loses nothing that the socket's buffer still
  holds when the collector returns; past the buffer, lines are dropped.
  The collector counts what it could not store. The counts are
  statistics, and a small loss leaves them good enough to read; the
  design chooses at-most-once among the delivery guarantees
  (library record, 5 and 6).
- **Nothing of a request reaches a disk except by the store.** Two paths
  would put a line in the journal: Caddy prints a line to its own output
  when the socket refuses it, as it does for a line too large for a
  datagram, and a collector could print what it failed to parse. Caddy's
  unit and its log settings close the first without silencing Caddy's own
  errors, and the collector's diagnostics are fixed words and numbers
  that hold nothing of a request. The collector's unit makes no core
  dump, and its watchdog ends it without one.
- **It runs with little.** It has its own account, writes only its state
  directory, and is weighted below Caddy and git-pages for the processor,
  with a ceiling on its memory.

Another program on the guest could send lines to the loopback port. The
guest runs only its own services, and the collector admits only lines of
the declared hosts in the form Caddy writes; that is the whole of the
guard, and it is stated under [Limits](#limits).

### The country, at edge

The country is the one thing read from a visitor's address
(decision 3), and edge hides that address today. The address stays at
edge. edge reads the country there and passes on, in the address's place,
a made-up address that spells the country.

1. **The pages guest accepts the PROXY protocol from edge's address
   alone.** Caddy's own listener wrapper is set on its port 443, before
   TLS, with edge's address as its one allowed source, given as a prefix;
   its timeout is set explicitly; the guest's protocols stay as they are.
   While edge sends no header, nothing changes. A connection from any
   other source, metal-1's probes and a tailnet client among them, is
   taken as it is today.
2. **edge sends PROXY protocol version 2 to the pages guest, for the
   site's four names alone, with the source rewritten.** A connection
   whose TLS name is one of the four goes to a backend of its own. There
   `set-src` replaces the connection's source address with the address a
   table gives for its network, and its port with zero, and the server
   line sends PROXY version 2. Every other connection, another Pages
   site's and every other tenant's, goes on as today, with no header. A
   tenant asks for this in its grant; pages is the first.

**The made-up address** is `198.18.<a>.<b>`, where `a` and `b` are the
codes of the two capital letters of the country, as `198.18.68.69` for
`DE`. The range `198.18.0.0/15` is reserved for benchmarks and is never
routed. An address the table does not hold becomes `198.18.0.0`, the
country not known. The table is built in Nix from DB-IP's country
database, each network with its made-up address, and edge holds it in
memory.

**On the pages guest** the collector reads a country only from a client
address in that range. Any other client address is a direct connection's
or edge's own from before step 2: it gives no country and is dropped with
the rest of the line. So no visitor's address reaches the pages guest, for
this site or any other, and nothing there can keep one: not Caddy's
journal, not the header Caddy adds for git-pages, not a core dump.
Decision 3's "read for its country and dropped at once" holds at edge, in
the memory of a process that logs nothing for a connection.

Collection goes live with step 1, and until step 2 the country is empty.
The country begins when step 2 lands, as the change's next step, so the
change to the ingress every tenant shares does not hold the first deploy
back. The order is the guest first and edge second, and a rollback takes
them in reverse; the state between is a supported one. (2026-12-12,
decision 12: the counts begin after edge's step, so the state between is
private. Once they have begun, edge is rolled back only after the
collector is stopped, since rows without a country would be public.)

### The store

One SQLite database for the site, in a state directory of its own on the
pages guest, written by the collector alone.

**What is kept.** A successful `GET` (status 200 or 304) of a page, of a
page's twin, or of one of four fixed files: `/feed.xml`, `/llms.txt`,
`/sitemap.xml`, and `/robots.txt`; and a successful `GET` (status 200 or
206) of a song the site holds, at the audio path, by its name of 64 hex
digits and `.mp3`. The songs are kept by the envoy's ruling, under
decision 7, so that songs heard can be counted by a later change; no
count is drawn from them in this one. Every other request to the site's
hosts is dropped at the collector and leaves nothing: an asset, a file of
a face's tree, the counts' own files, a `HEAD`, a redirect, and a missing
address, a missing song's included. A missing address's path is a string
its requester chose, and a scanner's invented paths would otherwise fill
the store.

**The grain is the hour.** A row is one distinct request within one hour
of UTC, with a count: requests that agree in every field of the row's key
are one row, and the count is the row's one measure. The grain is
declared first because it decides what can ever be asked of the store
(library record, 3). The hour is chosen over the second because rows to
the second, each carrying a user agent and a country, would let a visit
be put back together by its timing, which decision 3 rules out. The hour
is the one in which Caddy wrote the line, at the request's end. The
table keeps no order of arrival: its key is the row, with no counter
beside it.

**A row's key:**

| Field | What it is |
| --- | --- |
| hour | The hour of UTC in which the request ended. |
| host | Which of the four host names was asked. |
| path | The page's address, the fixed file, or the song, by reference. |
| form | `page`, `twin`, `file`, or `song`. |
| status | 200, 206, or 304. |
| protocol | The HTTP version. |
| country | Two letters, or empty. |
| language | A language, with its region where one was given, or empty. |
| description | What the visitor says of itself, by reference. |
| fetch | How the request was made, by reference. |
| referrer | The host it came from, by reference. |

No field of the key is ever null: a missing value is the empty string or
a fixed row of its table, so that rows alike are one row.

**The strings that repeat are each stored once,** in tables of their own,
and a row refers to them by number, as a fact refers to its dimensions
(library record, 3 and 4): `description`, `fetch`, `referrer`, and
`path`.

**What is admitted.** Each field is admitted in a stated form or stored
empty. A header given twice is read at its first value.

| Field | From | Admitted as | Otherwise |
| --- | --- | --- | --- |
| description | `User-Agent` | as sent, printable ASCII, cut at 512 bytes | other bytes are replaced by one mark |
| | `Sec-CH-UA` | as sent where it has a client hint's list form, to 256 bytes | empty |
| | `Sec-CH-UA-Mobile` | `?0` or `?1` | empty |
| | `Sec-CH-UA-Platform` | one quoted word, to 32 bytes | empty |
| | `Signature-Agent` | the host of an `https` address | empty |
| fetch | `Accept` | as sent, printable ASCII, cut at 256 bytes | empty |
| | `Sec-Fetch-Site`, `-Mode`, `-Dest` | one word of lowercase letters and hyphens, to 32 bytes | empty |
| | `Sec-Fetch-User` | `?1` | empty |
| | `Sec-Purpose` | which of `prefetch` and `prerender` it names | empty |
| referrer | `Referer` | its host name alone, in lowercase; one fixed mark where the host is one of the site's four | empty, an address in a host's place included |
| language | `Accept-Language` | the range of the highest weight, the first among equals, as its language and its region where given (`en`, `en-US`); never `*` | empty |
| country | the client address | two capital letters, from the made-up range alone | empty |

Nothing else of a request is read: no other header, no query string, and
no cookie, whether one was sent or not. `From` is not kept: it is by its
definition a person's mail address.

**What is fixed at storage, and what is not.** The reductions above are
made once and cannot be undone: the country in place of the address, one
language in place of the list, a referrer's host in place of its address,
the hour in place of the time, and the cuts. What decision 6 asks to stay
open stays open: a visitor's kind and name, a referrer's source, and a
device's class are never stored, and are read from the description, the
fetch, and the referrer each time the counts are written. The store is
the one record, and every count is derived from it and can be derived
again (library record, 1 and 2).

**Nothing expires.** The rows hold no address, and redrawing the kinds
over the whole history (decision 6) needs them. The store is bounded by a
ceiling on the database's size, declared in Nix and first set at
256 MiB, so that the database, its nightly copy, and the copy's scratch
fit within a tenth of `/var` each; the plan sets it from where the
scratch in fact lies. At four fifths of the ceiling a health condition
of its own warns. At the ceiling the collector stops writing and drops
what arrives, so that statistics can never fill the disk the sites are
served from.

**The database is read and written at once:** the collector writes in
short transactions, the counting reads in one read transaction, and the
journal mode and the waits are set so that neither stops the other.

**The backup** holds the database nightly, encrypted, off the guest, with
the guest's state: a consistent copy by `weforge.backup.copies`, with the
state directory declared so that the archive holds it. It contains what
the store admits and nothing else. A restore stops the collector, its
socket, and the counting, removes the database's side files and the
public counts, brings the database back, and starts them; the first
counting then writes the counts again. (2026-12-12, decision 12: once the
counts have begun, only a backup holding the beginning is restored; one
made before it brings back a store that has not begun, of which nothing
is public.)

**Its schema carries a version,** and a later change of shape migrates it
in place.

### The rules

The rules are data: one file, read by the counting each time it runs.
They hold:

- **The kinds, with what the rules say of each:** whether its rotations
  are witnesses, and whether it is a browser, whose device is then read.
  The first kinds are `human`, `agent`, `crawler`, `preview`, `feed`,
  `tool`, and `unknown`; `human` and `agent` are readers', and `human` is
  a browser. A kind is a word in the file, so a kind is added or redrawn
  there.
- **The visitors' names.** An ordered list of rules, the first that
  matches deciding a request's kind and its name. A rule is a condition
  over the description and the fetch together: words the user agent
  holds, as whole product words and without regard to case, and values of
  the fetch metadata. The order runs from the particular to the general: a
  named agent or crawler before a browser, since some send a browser's
  user agent with a word of their own added, and the general words
  (`bot`, `crawler`, `spider`) last among the crawlers, since a preview's
  or a feed reader's name can hold them. An agent's or a crawler's rule
  gives the address of its vendor's own documentation of that name.
  - `agent`: a named AI agent that fetches a page for a person in a
    conversation, as Claude-User and ChatGPT-User do.
  - `crawler`: a program gathering pages for an index, a model's
    training, or an archive, as ClaudeBot, GPTBot, and Googlebot do, and
    the search crawlers of the same vendors.
  - `preview`: a program fetching a page to draw a shared link's card.
  - `feed`: a feed reader.
  - `tool`: a library, a command-line client, a monitor, or a headless
    browser that says it is one.
  - `human`: a browser. Its user agent has a browser's form and names no
    program of the kinds above, and its request is a navigation to a
    document: `Sec-Fetch-Mode: navigate` and `Sec-Fetch-Dest: document`.
    A request marked by `Sec-Purpose` as a prefetch or a prerender is no
    witness: the browser made it before anyone asked for the page.
  - `unknown`: everything else, an empty user agent included, and a
    request that bears a browser's name without a navigation's metadata.
- **The sources.** A referrer is read as: none given; the site itself; a
  source the rules name by its host, with its kind (a search engine, an
  AI assistant, a named site); or, for every other host, other sites.
- **The device classes,** read from the description of a browser: phone,
  tablet, desktop, and other.
- **The languages shown:** the two-letter codes of ISO 639-1. Any other
  admitted language is counted as not known.
- **A version,** which every public file names.

A user agent is a visitor's own word and can be set to anything
(library record, 8). The rules read a declared identity, and they err
both ways: a scraper that drives a whole browser passes for a person; a
person behind a client that sends no fetch metadata does not; a prerender
that its reader then opened is not counted; and an AI agent that fetches
with a plain library's name is a tool. The witnesses are an estimate, and
the Statistics page says so. No share is claimed for any of these errors:
none has been measured.

The rules live with the program in weforge-infra, so a change of rules is
a deploy of the guest. They grow by reading the store on the guest: the
guest's documents give the query that lists the commonest descriptions
and referrers no rule names. Its output is what requesters sent, and is
read there, never published.

### The counting

A second mode of the same program runs at its start and every five
minutes. It reads the store in one read transaction and the rules,
derives the counts over the whole history, and writes
[the public files](#the-contract), each put in place in one step. An
empty store gives files of zeros. Nothing is precomputed or kept between
runs: a summary kept beside the store would have to be kept in step with
it, and at this size a full derivation costs little; the plan's test
measures that on a store at its ceiling, and a later change adds a
summary keyed by the rules' version only when a run's time asks for one.

**What is public is released more coarsely than what is counted.** A
site with few visits changes by one request at a time, and anyone who
compares two releases of a detailed table can read one request's
attributes together. So:

- **Nothing before the counts' beginning** (2026-12-12, decision 12).
  Until the store has begun, the counting writes no public file, and the
  route answers each of the three with a 404 that is not cached. From the
  beginning it draws the counts from the rows of the beginning's day on.
- **Every five minutes:** the site's two totals and its rotations by
  kind, by form, and by day; and, for every page, its two totals, its
  rotations by kind, and the part of both that came by its twin. The
  foot's number needs the page's total.
- **Once a day, for whole days of UTC only:** the site's breakdowns by
  name, by source, by country, by language, and by device, through the
  end of the day before.
- **Not in this change:** a page's breakdowns by source, country,
  language, or device, and a page's counts by day.

The public files hold **counts alone, and no string taken from a request
except a page's address.** A name and a source come from the rules, a
country from edge's table, a language from the list the rules hold. A
public list of referrers is a known target of referrer spam, and would
publish whatever a request sends.

### The contract

This is the whole of what the two repositories agree on.

**The path.** Caddy serves the counts under each of the site's four host
names at `/counts/`, ahead of git-pages, as it serves `/audio/`. The
site's settings name the path, `counts = "/counts"` in `site/site.toml`;
the render writes nothing under it, holds a link under it as the host's
to serve, and refuses a setting that collides with the audio path or
with anything the render writes.

**The files.** Exactly three:

| Address | What it holds |
| --- | --- |
| `/counts/pages.json` | Every page's counts. |
| `/counts/site.json` | The site's counts and its breakdowns. |
| `/counts/index.md` | Every number of both, as Markdown tables, with the country database's credit. |

**How they are served.** From a directory that holds those three files
and nothing else, which Caddy reads and cannot write; the counting makes
each file elsewhere and moves it in. `GET` and `HEAD` alone; another
method is a 405 that names them. JSON as
`application/json; charset=utf-8`, the Markdown as
`text/markdown; charset=utf-8`, with `X-Content-Type-Options: nosniff`
and `Cache-Control: max-age=60`. Any other address under `/counts`, the
bare path and `/counts/` included, is a 404 with
`Cache-Control: no-store`, and so is a file not yet written. No answer
sets a cookie.

**Every JSON file opens with the same four fields:**

```json
{
  "contract": 1,
  "as_of": "2026-12-14T03:05:00Z",
  "since": "2026-12-12T02:00:00Z",
  "rules": "2026-12-12.1"
}
```

`as_of` is when the store was read; `since` is the first hour the store
holds, or `null` while it holds none; `rules` is the rules' version.

**`pages.json`** adds `pages`, keyed by address:

```json
{
  "pages": {
    "/": {
      "rotations": 120, "witnesses": 41,
      "kinds": { "human": 36, "agent": 5, "crawler": 70, "unknown": 9 },
      "twin": { "rotations": 14, "witnesses": 5 }
    },
    "/entries/9-unison/": {
      "rotations": 30, "witnesses": 12,
      "kinds": { "human": 11, "agent": 1, "crawler": 18 },
      "twin": { "rotations": 3, "witnesses": 1 }
    }
  }
}
```

It holds every address that has a rotation. `kinds` gives the rotations
of each kind that has any, and they sum to `rotations`. `twin` is the
part of the two totals that came by `index.md`.

**`site.json`** adds:

```json
{
  "totals": { "rotations": 150, "witnesses": 53 },
  "kinds": [
    { "kind": "human", "reader": true, "rotations": 47 },
    { "kind": "agent", "reader": true, "rotations": 6 },
    { "kind": "crawler", "reader": false, "rotations": 88 },
    { "kind": "preview", "reader": false, "rotations": 0 },
    { "kind": "feed", "reader": false, "rotations": 0 },
    { "kind": "tool", "reader": false, "rotations": 0 },
    { "kind": "unknown", "reader": false, "rotations": 9 }
  ],
  "forms": [
    { "form": "page", "rotations": 133, "witnesses": 47 },
    { "form": "twin", "rotations": 17, "witnesses": 6 }
  ],
  "days": [
    { "day": "2026-12-12", "rotations": 60, "witnesses": 20 },
    { "day": "2026-12-13", "rotations": 80, "witnesses": 30 },
    { "day": "2026-12-14", "rotations": 10, "witnesses": 3 }
  ],
  "breakdowns": {
    "through": "2026-12-13",
    "totals": { "rotations": 140, "witnesses": 50 },
    "names": [ { "kind": "crawler", "name": "Googlebot", "rotations": 40 } ],
    "sources": [
      { "kind": "none", "name": "", "rotations": 90, "witnesses": 22 },
      { "kind": "internal", "name": "", "rotations": 30, "witnesses": 20 },
      { "kind": "search", "name": "Google", "rotations": 12, "witnesses": 8 },
      { "kind": "other", "name": "", "rotations": 8, "witnesses": 0 }
    ],
    "countries": {
      "since": "2026-12-13T09:00:00Z",
      "list": [
        { "country": "", "rotations": 95, "witnesses": 31 },
        { "country": "DE", "rotations": 45, "witnesses": 19 }
      ]
    },
    "languages": [
      { "language": "", "rotations": 88, "witnesses": 2 },
      { "language": "en", "rotations": 52, "witnesses": 48 }
    ],
    "devices": [
      { "device": "phone", "witnesses": 20 },
      { "device": "tablet", "witnesses": 0 },
      { "device": "desktop", "witnesses": 24 },
      { "device": "other", "witnesses": 0 }
    ]
  }
}
```

- `kinds` and `devices` hold every value the rules define, a zero's
  included. `names`, `sources`, `countries.list`, and `languages` hold
  the values that have a rotation.
- `days` holds each day that has a rotation, in order, the day of `as_of`
  included.
- `breakdowns.through` is the last whole day the breakdowns cover, or
  `null` before the first day has ended, when its lists are empty.
  `breakdowns.totals` are the two totals through that day, and each list
  that carries both counts sums to them. `names` shows only a part of the
  whole example above.
- The fixed sources are `none`, `internal`, and `other`, each with an
  empty name. An empty `country` or `language` is the count of those not
  known.
- `countries.since` is the first hour a country was read, or `null`
  before edge's step lands, when every count stands under the empty
  country. (2026-12-12, decision 12: no file is public before edge's
  step, so `countries.since` is null only until a request from a listed
  network has come; the field stays, and the contract's number with it.)
- `devices` counts the witnesses of the kinds the rules mark as browsers.
- The sums hold within a file: the kinds sum to the total rotations, the
  readers' kinds to the witnesses, the forms to both, and the days to
  both. The pages' totals of one run sum to the site's: the four fixed
  files and the songs are no page's, make no rotation, and are in no
  public count. The
  two JSON files may be one run apart, and each names its own `as_of`.

**`index.md`** gives every number of both files under headings, each
page a row, with the country database's credit.

**Reading it.** A reader that finds a `contract` it does not know shows
no number. It ignores a field it does not know. The number rises when a
field changes its meaning or is taken away; a field may be added without
it. A count on a page is usually within about six minutes of the store,
five for the counting and one for the cache, and nothing promises it:
each file's `as_of` says how old it is.

The same example, with its Markdown, is kept as one fixture that both
repositories' tests read.

### The site

**The Statistics page,** `/statistics/`, titled Statistics. Its HTML, as
rendered, holds:

- its copy, from `site/copy/statistics.md`, which says what is counted;
- a place for the site's two totals, side by side at one size, neither
  above the other (decision 5), for its rotations by kind and by form,
  and for both counts by day, as a table with the newest day first;
- **the list of the site's pages, written by the render:** every page
  that has a foot, in the order the sitemap gives them and then the
  rest, each a row with its title as a link to it, an `id` of its own
  made from its address, as `page-entries-9-unison` and `page-home`, and
  the addresses whose counts are its own: its address, and for an entry
  the address of its face alone;
- a place for the daily breakdowns;
- the link to `/counts/index.md`, the same counts as text;
- the country database's credit.

A script of the site's own, `site/statistics.js`, fetches the two JSON
files and sets the numbers into those places. For a page it shows the
two totals, the rotations by kind, and the parts that came by the twin
and, for an entry, by the face alone. A page the file holds no counts
for shows zeros. An address in the file that the list does not hold, as
a page since removed, is added at the list's end by its address. It
shows a country and a language by name, from the browser's own tables.
Where a file is missing, cannot be read, or bears another contract, the
places say that there are no counts yet, and the list and the link to
the text stand.

**A page's detail** is its row in that list. The foot's link lands on
it, by the row's `id`, with or without a script.

**Without a script, and for an agent.** The page's copy, its list of
pages, and its link to `/counts/index.md` are in its HTML, and that
document holds every number the script would set. The page has a
Markdown twin: its copy, the link to `/counts/index.md`, the addresses
of the two JSON files, and the credit. `llms.txt` lists the twin among
the twins and the counts' document under a line of its own, since it is
no twin. So every number the page shows is served as text, and nothing
built for the page comes at an agent's cost (ADR 0009).

**The navigation.** Statistics gains a link in the main navigation under
the [navigation goal](../../adr/0027-best-practice-navigation-in-the-header-and-footer-is-the-top-priority.md).
On the current layout, the header gains Statistics as its third link,
giving The Wheel, Glossary, Statistics, and Search, and the footer links
to it under Explore. The four links hold one row at
360 px and at 390 px, each link on one line of its own: the browser test
that counts three counts four, and also holds that no link's words wrap.
Where they do not fit, the type or the spacing gives way before the word
does; if neither can, the choice of a shorter word goes to the operator.

*Superseded on 2026-12-19:* the operator withdrew the foot's number, and no
page of the site carries it
([ADR 0028](../../adr/0028-the-site-s-statistics-are-drawn-from-its-own-server-s-requests-and-identify-no-visitor.md#amended-2026-12-19)).
The paragraph below is kept as it was decided.

**The foot's number.** Every page with a foot, but the page for a missing
address, holds in the foot's last line a link to its own row on the
Statistics page, in its HTML as rendered: the word alone, as `Witnesses`.
The link carries the counts' path and the page's addresses. A small
script of the site's own, `site/count.js`, fetches `pages.json` and sets
after the word the sum of the witnesses of those addresses, or zero where
the file holds none of them. Where the file is missing, the fetch fails,
or the contract is unknown, the word stands alone. The request is the
same file on every page. It is made with no referrer and no credentials,
to the same origin alone, and follows no redirect, so it says nothing of
the page it was made from and sends no cookie a browser may hold for a
parent domain; the script stores nothing on the device. A face's own
page has no foot and is unchanged: its loads show in its entry's number.

On 2026-12-15, integration with the
[Philosophy bookmarks](2026-12-14-philosophy-bookmarks-design.md)
extended the list and footer exceptions above to redirect pages. The
destination essay gets the named row and its footer link. Any counts
served for a redirected address still appear in a row named by that
address.

**The page is a page of text,** listed as one: a twin, a line in
`llms.txt`, a place in the sitemap, and a record in the search index,
from its copy.

**The scripts are assets** like the site's others: named by their bytes
(ADR 0021), served from the site's own origin, and they load nothing
from another host.

**Sample counts for review and for the tests.** The preview, or the
tests' own server, serves the fixture's three files at the counts' path,
so that the page and the foot are seen with numbers before the server
has any. The browser tests extend `tools/frames/test-site.mjs` with
assertions of the kind it already holds; where a test would need logic
of its own, the plan raises the language first, as
[ADR 0002](../../adr/0002-machinery-built-for-escapewheel-org-is-written-in-rust.md)
asks.

### The public words

Drafts, each pending the operator's approval, which the liaison carries.
The spec is revised to their word, and nothing below goes live before it.

- **The colophon.** Its sentence "The site loads nothing from another
  host, sets no cookies, and runs no analytics." is removed whole, and
  nothing is set in its place. The server begins counting requests when
  collection goes live, and the Statistics page says what is counted.
- **The header's and the footer's label:** Statistics.
- **The page's title:** Statistics.
- **The foot's label:** Witnesses.
- **The page's copy:**

  > The server counts the requests that reach it for each page, and for
  > the page's Markdown text with it.
  >
  > Two counts are kept for each page, side by side. A rotation is a
  > request that the server answered with the page, or with word that a
  > saved copy of it still holds. Anyone's request counts: a person's, an
  > agent's, a crawler's, and a reload's.
  >
  > A witness is a rotation that appears to come from a reader: a
  > person's browser, or an AI agent fetching the page in the course of a
  > conversation. The request's own account of itself is all there is to
  > go by, so the witnesses are an estimate.
  >
  > A page shown from a saved copy without asking the server leaves no
  > count. The counts are of requests: they do not say how many people
  > came, or how often anyone returned.

  Added 2026-12-12, by decision 12, as a fifth paragraph: one sentence
  saying that the breakdowns cover whole days through yesterday. Its
  draft, in the plan's parameter `W10`:

  > The counts of visitors, sources, countries, languages, and devices
  > cover whole days of Coordinated Universal Time, through yesterday.

  The page shows no date line (decision 12).

- **The page's labels:** Rotations, Witnesses, By day, Pages, Visitors,
  Sources, Countries, Languages, Devices; the kinds' names as the rules
  give them; "No counts yet." where the files are not there; and "The
  counts as text" for the link to the Markdown document.
- **The credit,** under the countries on the page, in its twin, and in
  the counts' Markdown document: "IP geolocation by DB-IP", linked to
  `https://db-ip.com`, in the form the database's terms ask for.
- **No glossary term.** Rotation and witness are defined on the
  Statistics page, in context. The glossary links the first use of a
  term's form on every page, and both words stand in entries in their
  ordinary senses, so a form would link them wrongly. The glossary leaves
  "the mark" out for the same reason
  ([docs/site.md](../../site.md#the-glossary)).

## Open with the operator

**Whether the kept logs seed the store.** The charge left it open, the
envoy closed it on a premise that does not hold, and the pages guest
does keep access logs
([What was verified](#what-was-verified)). They can seed the store: the
collector reads Caddy's lines in any case, so a second mode reads the
kept files once, takes the lines of the site's four hosts through the
same admission, at the hour each line gives, and adds them for the hours
before collection began. The counts would then run from the first
request the logs still hold, with no country. The alternative is to
begin at the deploy. The design recommends seeding, as the server
part's last step; either way the kept files are then removed, since each
line is a request to the second with its user agent, which the store's
own grain rules out. Nothing removes them before the operator has
answered: the liaison has asked the Mayor to keep the files, and to
keep `aeaaf70` off `main`, until then. This is the operator's, through
the liaison, whose pick to them is to seed.

*Answered 2026-12-12 at 08:11Z by the operator: no.* The counts begin at
zero once the country is read, and the kept files are removed without
seeding (decision 12, with its reason).

**How coarsely the breakdowns are released.** The design releases the
breakdowns by source, country, language, device, and name once a day,
for the site as a whole
([The counting](#the-counting), and item 10 of
[Answered from silence](#answered-from-silence)). It is a trade of detail
and freshness for privacy, and the operator's. The liaison's pick to them
is to take it. If they choose otherwise, the contract's `breakdowns`
change their rhythm or their reach, and nothing else of the design
moves.

## What changes, by repository

**weforge-infra**

- The pages guest: no file log for any virtual host, with the rest of
  commit `aeaaf70`; the declaration of the site for statistics; Caddy's
  access stream for its hosts; the loopback socket; the collector, with
  its counting mode and, if the operator wants it, its seeding mode
  (2026-12-12, decision 12: a beginning mode in its place); the
  rules file; the store's directory, its ceiling, and its backup and
  restore; the public directory and the route for `/counts/`; the PROXY
  protocol's listener wrapper; and the health conditions, each a fixed
  word with no request's data: the collector runs, `pages.json` is
  younger than half an hour, and the store is under four fifths of its
  ceiling. (2026-12-12, decision 12: the second reads a stamp the
  counting writes after each good run, since no `pages.json` exists
  before the beginning.) They join the guest's one health signal, so a
  fault in the statistics shows there and is mended or the declaration
  taken out.
- edge: the table of networks, built from the country database; a
  tenant's grant may name the TLS names whose connections carry a country
  in the PROXY protocol, with its validation and its place in the grants'
  policy hash; and pages names the site's four.
- The tests in [How it is proven](#how-it-is-proven), and the
  repository's own documents and records, by its rules, citing this spec
  for the contract. The server's code is Rust (ADR 0002).

**escapewheel.org**

- `site/copy/statistics.md`, `site/statistics.js`, `site/count.js`, and
  the setting `counts` in `site/site.toml`.
- `tools/site`: the page, its list of pages, and its twin; the header
  and the footer; the foot's link on every page with a foot; the lines in
  `llms.txt`, the sitemap, and the search index; and the output check,
  which takes a link under the counts' path as the host's and knows
  `statistics` among the names the render writes.
- `site/copy/colophon.md`: the sentence, at the operator's word.
- The design system's components and specimen, for what the page and the
  foot add.
- `tools/frames`: the browser tests, and the fixture.
- The records and the documents, below.

## The records

- **A new record,
  `docs/adr/0028-the-site-s-statistics-are-drawn-from-its-own-server-s-requests-and-identify-no-visitor.md`:**
  the operator's decisions above with their reasons, and what follows
  from them for a later change. This includes decision 9, which gives
  Statistics a first-class public page in the main navigation. Its
  placement follows the navigation goal.
- **The bridges design**
  ([2026-12-02-bridges-structure-design.md](2026-12-02-bridges-structure-design.md)):
  its account of what is not settled and its non-goal on statistics each
  gain a dated line that points to ADR 0028.
- **`docs/site.md`** gains the Statistics page, the foot's number, the
  counts' path, and the contract's place; its account of the colophon
  and of the navigation follows.
- **`README.md`:** the index of records, and the new setting.

## Answered from silence

Answers the liaison gave as envoy, and choices the design made, that no
decision, standing decision, or principle of the operator's covers. Each
gives what was chosen and what it rests on. Items 7 to 13 came of the
revision to the outside reviews: the liaison confirmed each as envoy,
item 9 with a change, and carried item 10 to the operator.

The liaison's answers:

1. **The foot's number is set by a script, and is not written into the
   HTML.** The script fetches one file, the same on every page, with no
   referrer, and stores nothing, so it is not a script that tracks
   (decision 2). The other way left, the server writing the number into
   each page as it serves it, would put the counts in the path of every
   page, and a fault in the statistics must never fail a page. Without a
   script the foot shows the link alone, and the link leads to the
   page's row and, one step on, to every count as text.
2. **The store's grain is the hour.** Rows to the second, carrying a user
   agent and a country, would let a visit be put back together by its
   timing, and decision 3 rules out paths; where decision 3 meets
   decision 7, decision 3 governs. Given up: the time within the hour
   and the order of requests, which cannot be recovered.
3. **The language kept is one range of `Accept-Language`.** The whole
   ordered list is a known input to fingerprinting (decision 3 over
   decision 7). The one kept is the range of the highest weight, which
   in a browser's header is the first.
4. **A fixed list of a request's headers is kept,** as
   [the store](#the-store) gives it, each admitted in a stated form.
   Every other header is dropped.
5. **The public files hold counts alone, and no string from a request
   but a page's address.** A public list of referrers is a target of
   referrer spam and would publish whatever a request sends.
6. **The country is read from DB-IP's free database,** with the credit
   its terms ask for, in words the operator approves. It is in the pinned
   nixpkgs, is openly licensed, and needs no account and no download. It
   changes only when nixpkgs does, so it ages between updates, and that
   is accepted. The alternative, a database built from the registries'
   records under CC0, carries no credit, needs a pinned download of its
   own, and is less accurate.

The design's choices, changed by the reviews and confirmed by the
liaison:

7. **The country is read at edge, and no visitor's address reaches the
   pages guest.** The first design brought the address to the pages
   guest, masked. Both reviews found more places there that could keep it
   than the design closed, and that it would arrive for every Pages
   site. Reading it where it already is closes them all at once. Cost:
   edge holds the table, and its memory for it is measured before it
   ships.
8. **A referrer is kept as its host alone,** and one from the site's own
   hosts as one fixed mark. A path within the site gives the page a
   visitor came from, and rows that share a rare user agent would chain
   into a route (decision 3); a path on another site can name a person
   or a private document; and the rules read the host only. This is
   narrower than the envoy's first answer, which kept the path.
9. **Only successful requests for pages, twins, four fixed files, and
   the site's songs are kept,** and no byte totals. A scanner's invented
   paths would otherwise fill the store; the backup doubles the database
   on the same disk; and requests for assets beside a page's are further
   evidence of which page was open. The songs are the liaison's change
   to the design's proposal, by decision 7: a missing path is still
   dropped, so the scanner's case does not reach them, and at the hour's
   grain a song's request says no more than its page's. Given up:
   figures for bandwidth and for missing addresses. This narrows
   decision 7 to what decision 3 and the guest's size allow.
10. **The breakdowns are released once a day, for the site as a whole and
    for whole days,** while the totals and the kinds are released every
    five minutes. Two releases of a detailed table, compared, give one
    request's attributes together on a site with few visits. What
    remains: a day with one visit shows that visit's attributes, and a
    page's totals move one request at a time. It trades detail and
    freshness for privacy, so the liaison carried it to the operator
    ([Open with the operator](#open-with-the-operator)); the store keeps
    the full grain either way, and a finer view can come later without
    loss.
11. **A face's own page counts toward its entry,** as a third form beside
    the page and the twin. It names its entry as its canonical address
    and has no foot, so every page that is counted shows its number
    (decision 10). The server counts by address, and the site adds the
    two.
12. **The user agent is kept whole, cut at 512 bytes,** as decision 6
    names it, by the liaison's ruling. What that leaves is stated in
    [Limits](#limits): a rare user agent is itself a mark that recurs,
    so a rare client is visible in the store as returning. The
    alternative, a reduced description, would give up part of
    decision 6's redrawing.
13. **Left out of the first release:** a figure of the counts by day (a
    table stands in), a command that lists unnamed strings (a documented
    query stands in), and a file for each page (the pages' counts are one
    file).

The design's other choices:

14. **Collection goes live before the country.** The change to the
    ingress every tenant shares does not hold the first deploy back.
    Rows before it have an empty country, and the public files say since
    when a country was read. (2026-12-12: replaced for what is public by
    decision 12. Collection still goes live first; its rows before the
    beginning are deleted and never published.)
15. **The counts are released every five minutes, with a cache of one.**
    The Pages poll already moves the site on a rhythm of five minutes.
16. **A 304 is a rotation, and a `HEAD` is not.** A 304 answers a request
    for a page whose saved copy holds; a `HEAD` asks for no page.
17. **An unknown or empty user agent makes a rotation and no witness,**
    and so does a request that bears a browser's name without a
    navigation's fetch metadata, and a prefetch or a prerender. A reader
    is counted only where the request gives a reason to think one is
    there, and the limits this sets are stated.
18. **The city's own requests and the operator's own visits are counted
    like any other.** Nothing kept can set them apart (decision 3). A
    check that names itself in its user agent is read as a tool.
19. **Nothing in the store expires,** and a ceiling on its size stops
    collection before the disk fills.
20. **Lost lines are accepted,** and delivery is at most once.
21. **The rules live in weforge-infra for now,** with the program that
    reads them. Reading them from the published site would let a rule
    change ship as a publish, at the cost of a server program that takes
    its instructions from a tenant's content; that is left for later.
22. **On the current layout, Statistics stands third in the header and
    under Explore in the footer.** This placement keeps Search last as the
    header's tool and uses the existing footer group. The navigation goal
    governs the choice of placement as the layout evolves.
23. **No glossary term for rotation or witness,** for the reason given
    with [the public words](#the-public-words).
24. **A page that is renamed or removed keeps its counts under the
    address it had,** and an address used again continues the counts it
    has. No map joins an old address to a new one. A station added
    before the Wheel's last moves the addresses of later entries
    ([docs/site.md](../../site.md#what-follows-a-change-here)), and their
    counts then begin again under the new addresses. A map is a later
    change.
25. **The foot shows the count over all of the history,** and not over a
    window.
26. **The numbers are served as one Markdown document as well as JSON,**
    so that the route for a reader without scripts and for an agent is a
    plain text.
27. **The Statistics page is published only once collection is live,**
    since its copy says in the present tense that the server counts.
    (2026-12-12, decision 12: only once the counts have begun.)

## Library

The need: how a small site's own traffic statistics should be kept and
derived (raw requests classified at read time against aggregates computed
at ingest, the shape of an analytic store in a small relational database,
a collector decoupled from serving and what loss it may take, and what
privacy by design asks of a measurement), as a decision between designs,
to settle the store, the pipeline, and what is published.

**Citations.** A delegated reader read passages of several books at the
depth of a decision. The record holds them:
`pentaxis93-library: citations/escapewheel.org/2026-12-12-wheel-statistics-design.md`.
The library supports four principles the design rests on: keeping one
record and deriving every view from it; a fact table with its repeating
strings in dimensions, its grain declared first; choosing a delivery
guarantee and tolerating loss in a measurement; and coarsening, since
fields together can identify where none does alone (library record, 7,
which bears on the reduced fields and on the daily release). It
establishes none of the design's local judgments: that the hour is the
right grain, that this collector delivers at most once, that a full
derivation every five minutes is cheap, or how far rows can still be
joined. Those are the design's own, and the proofs and the limits carry
them. The library holds nothing on web analytics as such: on telling a
browser from a program, on referrer spam, or on passing a country
through a proxy. The record lists four corrections to the catalog.

## How it is proven

**In weforge-infra,** by tests on virtual machines, with fixtures in
place of the real site. Each test that searches for a string sends it as
a marker made for the test, and searches while the failure lasts as well
as after it.

*The generated configuration.* The Caddy configuration the guest in fact
runs has no file log for any virtual host, has the access stream for the
declared hosts alone, and keeps the guest's protocols.

*Collection.*

- A request for a page of a declared host becomes a row; a request to
  another tenant's host, and one whose host differs from a declared one
  only in case, in a port, or in a last dot, are handled as the
  definitions say; a request to an undeclared host leaves nothing in the
  store or the journal.
- A page, its `index.html`, and its twin count as one page; `/counts/`'s
  own Markdown is no page; a `HEAD`, a redirect, a partial answer of a
  page, a missing address, an asset, and a counts file leave no row. A
  song the site holds, asked for whole or in part, becomes a row of the
  form `song` and no rotation; a missing song leaves none.
- Requests alike within an hour are one row with their count; a request
  that ends after the hour turns is in the later hour; a missing header
  and an empty one make the same row.
- Each admitted field, given a marker outside its admitted form (a mail
  address, an address in a host's place, a query, a long string, a
  private-use language tag, a header sent twice), stores what the
  admission table says and no more; `From` and a cookie are in no table.
- **Nothing of a request in the journal.** With markers in every header
  and in the query: after a served page; after a failed request that the
  server answers with a 5xx, on a declared host and on another tenant's;
  with a header too large for a datagram; with the collector stopped,
  with its socket stopped, and with the collector in a restart loop. The
  whole journal is searched, every unit's, git-pages' included.
- **Never in a page's path.** With the collector frozen, enough requests
  are sent to overfill the socket's buffer several times, and each page
  is answered within the time it takes with the collector running. The
  same holds with the collector stopped and in a restart loop, and Caddy
  starts with the collector absent.
- No line is stored twice across a collector's restart, and the
  collector's count of what it dropped rises when lines are lost.
- No core dump is written for the collector when its watchdog ends it.

*The country,* with an edge node running the generated HAProxy
configuration in front of the pages guest:

- **First:** the PROXY header that reaches the pages guest carries the
  made-up address and port zero, for an IPv4 client and for an IPv6 one,
  and the client's own address is nowhere on the pages guest: not in
  what Caddy sees, the store, any file, or the journal.
- A known network reads its country; an unlisted one reads as not known.
- A connection for another Pages site's name, and for another tenant's,
  carries no PROXY header, and those tenants answer as before.
- A PROXY header from an address that is not edge's is not trusted; a
  connection with none, as metal-1's probe makes, is served as before;
  the redirect on port 80 and the issue of a certificate on demand still
  work; a made-up address sent by a client directly gives no country.
- The guest-first order and the reverse rollback each leave every site
  served.
- edge's memory with the table loaded stays within a bound the plan sets
  from its 1 GiB.

*The store and the counting.*

- At the ceiling the collector stops writing and its health condition
  fails; at four fifths the warning's does; neither prints a request's
  data.
- On a store filled to its ceiling with made-up rows, a counting run
  finishes within a minute and within the memory its unit allows, while
  pages are served at their usual speed and the collector keeps writing.
- The public files match the fixture's shape and its sums; an empty
  store gives files of zeros with `since` null; the breakdowns cover
  whole days only and do not move within a day; no string of a made-up
  request but a page's address is in any public file, a language of a
  valid form that is in no list included.
- (2026-12-12, decision 12.) Before the beginning, a counting run writes
  no public file and the three are a 404 that is not cached, while the
  health conditions hold. The beginning deletes every row before its day
  and every string only those rows held, leaving none of their bytes in
  the store's files, keeps the rows of its day, and refuses another day,
  a day not yet begun, and a store in which no country was read before
  the day.
- The program's own tests hold the rules: each first kind by a request
  taken from its vendor's documentation; the order of the rules, with a
  browser's user agent that carries an agent's word, and a preview's
  name that holds "bot"; a navigation to a frame; a prefetch and a
  prerender; a browser's name with no fetch metadata; and a change of
  rules redrawing counts already stored.
- The three files are served at `/counts/` with their types, `nosniff`,
  and their cache lifetime; the bare path, `/counts/`, an unknown name,
  an encoded separator, and a temporary file's name are a 404 that is
  not cached; another method is a 405; no answer sets a cookie.
- A backup made while requests arrive, restored onto a guest with
  different counts, brings back the backed-up totals after the first
  counting, with no side file or public count left over, and collection
  then goes on.

**In escapewheel.org,** by `bin/check`:

*Superseded on 2026-12-19:* with the foot's number withdrawn
([ADR 0028](../../adr/0028-the-site-s-statistics-are-drawn-from-its-own-server-s-requests-and-identify-no-visitor.md#amended-2026-12-19)),
the checks below of the foot's link, its number, and its script no longer
hold; `bin/check` proves instead that no page's foot carries a count, and
proves the privacy of the counts' requests on the Statistics page. The list
is kept as it was decided.

- The render: the Statistics page with its list of pages, each row's
  `id`, and its addresses, a face's among an entry's; its twin, and its
  lines in `llms.txt`, the sitemap, and the search index; the header's
  four links and the footer's map; the foot's link on every page with a
  foot, landing on a row that exists, and none on the page for a missing
  address or on a face's own page; a link under the counts' path taken
  as the host's; a counts setting that collides refused.
- The browser, against the fixture: the foot shows the page's number,
  with its face's added for an entry, and zero for a page the file lacks;
  without the file, with the fetch refused, and with another contract's
  number, it shows the word alone and the page is whole; the foot's
  request carries no referrer and no cookie, with a cookie set for the
  test and a search query in the address, and the count script stores
  nothing;
  the Statistics page sets both totals at one size, the tables, and each
  page's row, and lists an address the render does not know; with
  scripts off, the foot's link lands on the page's row and the link to
  the text is there; the header's four links hold one row at 360 px and
  at 390 px with no link's words wrapped; and the two statistics scripts
  request only the counts files on the site's origin.
- `site check` reads the page's copy for the voice, as it reads every
  page's.

**On the live site,** after each deploy: before collection, the
colophon's page, its twin, and the search index on each of the four
hosts no longer hold the sentence, and 61 minutes have passed since; a
page fetched with a marker in its user agent raises that page's count in
`/counts/pages.json` above the count read just before, within ten
minutes; and after edge's step, a request from a known country raises
that country's count at the next daily release. (2026-12-12, decision
12: before the beginning, the files are a 404 and collection is read in
the store on the guest; the public counts are read after it.)

## The outside reviews

Two reviews of the spec at commit `1f1495ac`, each run read-only from the
checkout on one brief, each by a model of another family than the
spec's authors. The run's own record names the model: the Codex run's
header reads `gpt-6.3-astra`, reasoning effort high, sandbox read-only
(Codex 0.177.1); the Antigravity run's transcript names
`gemini-4-neon-high` for every step (agy 1.5.20). Each finding that cites
a file was checked against that file before it was taken.

**GPT-6.3 Astra, 31 findings.**

| | Finding | Taken? |
| --- | --- | --- |
| 1 | Caddy already writes access logs. | Taken; verified in the pinned module and in weforge-infra's own design. The file logs stop, and the seeding question reopens. |
| 2 | The store keeps personal identifiers. | Taken: `From` dropped, and every field admitted by a stated form. The user agent stays whole, cut at a fixed length, by decision 6 and the envoy's ruling; its residual is stated. |
| 3 | The hour does not prevent putting visits back together. | Taken in part: the referrer's path, the asset requests, and the order of arrival are gone. That a rare user agent recurs cannot be removed while decision 6 stands, and is stated. |
| 4 | Public aggregates can disclose one request. | Taken: the breakdowns are daily and for the site alone, and the residual is stated; the trade is with the operator. |
| 5 | The mask covers a fraction of Caddy's disclosures. | Met another way: no address reaches the pages guest. The journal is still proven empty of a request's data. |
| 6 | PROXY changes the client address for all of Pages and passes it on. | Met another way: edge sends it for the site's names alone, and what it sends is no visitor's address. |
| 7 | The socket writer does not give the promised isolation. | Taken: a loopback datagram socket is named, with its failure cases and their proofs. |
| 8 | The watchdog and the socket make retention paths. | Taken: no core dump, and the socket's holding of lines across a restart is stated as it is. |
| 9 | Backups and health reports carry data off the guest. | Taken: the backup's content is stated, and health words are fixed. |
| 10 | The PROXY rollout lacks requirements. | Taken: the prefix form, the wrapper's place before TLS, the kept protocols, the explicit timeout, the grant's validation and hash, the order and the rollback, both address families. |
| 11 | The page rule admits the counts' own files and cannot prove a page. | Taken in part: the counts' and audio paths are excluded first, and the grammar is given exactly. An inventory published by the render is declined for now: a static host answers 200 only for a file it holds, the Statistics page's list is the render's own inventory on the site's side, and a second contract is more than the first release needs. |
| 12 | The four hosts: ownership and normalization. | Taken: the hosts are named and normalized. A label that moves to another repository is the operator's declaration to change, as for audio, and is stated as a limit. |
| 13 | A rotation mistakes answers for displayed pages. | Taken: the definition and the public words say a request that reached the server, and the claim about reloads is corrected. |
| 14 | The witness rules conflate navigation, browser, and readership. | Taken: rules over the description and the fetch together, their order, the document destination, prerender, and fixtures from vendors' documents; the unmeasured share is no longer claimed. |
| 15 | "Nothing is classified at storage" is untrue. | Taken: what is fixed at storage is listed apart from what is redrawn; the language's choice and its public list are defined; the device follows a rule's mark. |
| 16 | The country lookup and its contract overpromise. | Taken: the accuracy claim is gone with the mask, the states of an address are defined, the example is corrected, and the credit is in the Markdown too. |
| 17 | The SQLite grain leaves decisions open. | Taken: the hour of the request's end, a key with no nulls, one measure, concurrent reading and writing. |
| 18 | No capacity budget. | Taken: less is stored, the ceiling has a first number and a reason, and a test measures a counting run at the ceiling. |
| 19 | The backup declaration is incomplete. | Taken. |
| 20 | The `/counts/` route cannot follow the audio precedent. | Taken: three fixed files, a directory of their own, and every other answer defined. |
| 21 | The footer links fail the render's check. | Taken; verified in `output.rs`. Rows with real `id`s, and the check learns the counts' path. |
| 22 | The Markdown fallback lacks numbers and links. | Taken: it holds every published number, and the per-page breakdowns it lacked are no longer published. A twin gains no foot link, since no twin carries the foot. |
| 23 | Decision 10 has acquired exceptions. | Taken: a face's page counts toward its entry; zero is told from no counts; the page for a missing address has no link. The foot without a script was the envoy's answer and stands. |
| 24 | A referrer-free fetch does not establish no tracking. | Taken: no credentials, same origin, no redirect; counts requests are not stored; the claim that no cookie exists is corrected. |
| 25 | The repositories cannot build one consistent snapshot. | Taken in part: one read transaction, corrected examples with stated sums, missing values defined, a reader's conduct on an unknown contract, one shared fixture. A manifest of generations is declined: two files that each name their time are simpler, and a page that shows two times a run apart is true. |
| 26 | The proofs would pass broken implementations. | Taken: the proofs are rewritten. |
| 27 | The health conditions do not show collection works. | Taken in part: a running collector, a fresh count, and the ceiling's warning. A condition that requests are arriving is declined: a quiet hour on a small site is not a fault. |
| 28 | The colophon transition and the words overclaim. | Taken: the copy is redrafted, the order is colophon, server, site, and the cache's time is waited out. |
| 29 | Records and the tests' language. | Taken in part: Status notes, the index, the third place in the bridges design, and ADR 0002 named for the browser tests. A shared record in another repository is left to weforge-infra's own rules, which the plan reads. |
| 30 | Conclusions exceed the library's support. | Taken: the Library section separates the principles from the design's own judgments. |
| 31 | The first release is larger than the decisions need. | Taken in most: assets, missing paths, bytes, the command, the figure, and the per-page files are out. The songs' requests stay, by the envoy's ruling under decision 7. The declaration by site stays, since it is the form the guest's audio already has. |

**Gemini 4 Neon, 11 findings.**

| | Finding | Taken? |
| --- | --- | --- |
| 1 | PROXY exposes unmasked addresses by four paths. | Met another way, as Astra's 5 and 6. |
| 2 | The socket blocks page serving. | Taken, with the loopback UDP socket it proposes. |
| 3 | The referrer's path rebuilds routes and holds identifiers. | Taken: the host alone. |
| 4 | Disk, memory, and backup on a small guest. | Taken: less stored, the ceiling sized for the backup's copies, the public directory outside the archive, the restore defined. Skipping a counting run when nothing changed is declined: the health condition reads the file's age, and the store is now small. |
| 5 | Untrue statements in the copy's draft. | Taken: redrafted, and the credit is in the Markdown. The license's name is not added to the page: the credit follows the form the database's own terms give. |
| 6 | Omissions that break the build or the deploy. | Taken: the output check, the page for a missing address, the route's shape, the prefix form and the wrapper's place, Caddy's read-only view of `/var/lib`, and the grants' hash are each named for the plan. |
| 7 | Holes in the contract. | Taken: the empty store, the fixed sources, empty values, zero entries, and how the scripts learn the path. Titles come from the render's own list. |
| 8 | Definition faults. | Taken: the counts' path excluded, the host normalized, the grammar and the forms given. The language is chosen by weight. |
| 9 | Classification faults. | Taken: `Sec-Fetch-Dest`, `Sec-Fetch-User` stored, the prerender trade stated, unnamed agents and a tablet's desktop user agent under Limits. |
| 10 | Proof gaps. | Taken. |
| 11 | Scope. | Taken, as Astra's 31. The sample counts for review stay, by the preview or the tests' server as the plan chooses. |

## Non-goals

- Unique visitors, visits, returns, and paths through the site
  (decision 3).
- Statistics for any other Pages site, and logging on Pages beyond
  taking up `aeaaf70`.
- Counts of assets, bandwidth, or missing addresses, and any count of
  songs heard: the songs' requests are kept, and a later change draws
  them.
- A page's breakdowns by source, country, language, or device, and a
  page's counts by day.
- A figure of the counts over time.
- A private route for analysis off the guest, and any command beyond a
  documented query.
- A map from a page's old address to its new one, and an inventory of
  pages given to the server.
- Summaries kept between countings.
- Reading the rules from the site's repository.
- An interface in any language but English.

## Limits

- **The witnesses are an estimate, in both directions.** A request's
  description of itself is its own word. A scraper that drives a whole
  browser counts as a person. A person whose client sends no fetch
  metadata, a prerender that was then opened, and an AI agent that
  fetches under a plain library's name are not witnesses. No share of
  any of these is known.
- **The server counts what reaches it.** A page shown from a browser's
  cache, or from a cache between the visitor and the server, without a
  request, is not counted; a background check of a saved copy is.
- **A device's class is read from a user agent,** and a tablet that
  sends a desktop's reads as a desktop.
- **The hour is the finest time,** and the order of requests is not
  kept.
- **Rows are not joined, and are not past all joining.** A user agent
  kept whole can be rare enough to be a mark of its own: the store can
  then show that the same unusual client asked for these pages in these
  hours, across the whole history. Decision 6 keeps the user agent
  whole, and nothing that keeps its redrawing removes this. Nothing in
  the design computes or publishes it; the store is read on the guest
  and held, encrypted, in the guest's backup.
- **A user agent can hold a name or an address its sender put there,** as
  a crawler's contact does. It is kept as sent.
- **What is public can show one visit on a quiet day:** a day's
  breakdowns with one visit in them are that visit's, and a page's
  totals move one request at a time.
- **The country is the address's, by a database that ages.** A visitor
  behind a relay or a VPN reads as the relay's country.
- **Lines are lost while the collector is down past its socket's
  buffer,** and nothing recovers them.
- **The loopback port takes a line from any program on the guest.** The
  guest runs only its own services.
- **The declared host names are the operator's to keep true.** A name
  that passes to another site must leave the declaration, or its
  requests are counted here.
- **A change of rules is a deploy of the guest,** which takes about an
  hour of tests.
- **The design draws no legal conclusion.** That no privacy notice is
  needed is the operator's decision, taken as given.

## The parts a plan should have

1. **The colophon's sentence,** at the operator's word: a change of the
   site's own, published and seen on each host before collection begins.
2. **The server, without the country,** in weforge-infra: the file logs
   off, with `aeaaf70`, but the kept files left in place; the collector,
   the store, the rules, the counting, the route, the backup, the health
   conditions, the PROXY protocol's acceptance, and the tests. Then, by
   the operator's answer, the seeding, and the kept files' removal.
   (2026-12-12, decision 12: no seeding; a beginning mode, run after
   edge's step.)
3. **edge's step,** in weforge-infra, after part 2: the table, the
   grant, the rewritten source sent for the site's names, and its tests,
   the header's content first.
4. **The site,** in escapewheel.org, built beside parts 2 and 3 against
   the fixture and merged once collection is live (2026-12-12, decision
   12: once the counts have begun): the page, the navigation, the foot's
   number, the scripts, the records, and the documents.
