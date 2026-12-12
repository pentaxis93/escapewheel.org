# The Escape Wheel's statistics, counted by its own server: design

Slug: wheel-statistics
Home: escapewheel.org (`rad:z3qzBQqJpzAQnQ1NRfUXxUT7eXNb6`), for the
Statistics page, the foot's count, the records, and this spec. The server's
side is in weforge-infra: the pages guest, and one line of edge.

Status: written on 2026-12-12 by the hand wheel-statistics, from an envoy
brainstorm. The liaison sat in the operator's chair and answered from the
operator's decisions and standing decisions. Every answer that no decision
of the operator's covers is in
[Answered from silence](#answered-from-silence). The words the public reads
are drafts until the operator approves them
([The public words](#the-public-words)).

## Intent

escapewheel.org gains statistics of its traffic. Its own server counts the
requests it answers and keeps them in a store built for analysis over time.
The site shows the counts on a Statistics page in its main navigation, and
at each page's foot as one number that leads to that page's detail.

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
   and no third-party counter or analytics. The site never shows a consent
   or privacy banner. Reason: the site loads nothing from another host and
   sets no cookies
   ([ADR 0012](../../adr/0012-the-site-loads-nothing-from-another-host-and-sets-no-cookies.md)),
   and the server sees every request, an agent's and a crawler's included,
   which a script on a page never sees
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
   description of itself is kept and classified when it is read, not when
   it is stored, so that the kinds can grow and be redrawn over the whole
   history. Reason: the kinds of visitor are changing, and a classification
   fixed at storage loses what it did not foresee.
7. **As much is captured as a well-designed data structure allows.** A
   small relational database, such as SQLite, is welcome. Reason: the data
   is kept for analysis over time.
8. **The site's own store only.** Sending requests to PostHog was
   considered and set aside. Reason: the dashboard is on the
   site in any case, and a third party adds an integration and would need a
   privacy notice.
9. **A first-class, public statistics page in the site's main
   navigation.**
10. **At each page's foot, one number: that page's witnesses, linking to
    its detail on the Statistics page.** Reason: it is the count of the page
    being read, and not merely fetched.
11. **The data's use** is to read who the site's readers are, so that later
    changes to the site rest on it.

## What the envoy answered from the record

The liaison amended the charge on 2026-12-12 from a review of it, and
answered as envoy. These rest on the decisions above and on the
repositories as they stand.

- **Where decision 3 meets decision 6 or 7, decision 3 governs.** A
  referrer is kept without its query and fragment, since a query can carry
  an identifier. A request's description of itself stays on the server, and
  the public pages show aggregates only. Whatever is kept must leave
  decision 6's redrawing over the whole history possible.
- **A witness includes a reload,** since nothing can tell a reload apart
  without an identifier (decision 3).
- **A page's Markdown twin counts as the same page** (decision 1, and
  ADR 0009: an agent reads the twin).
- **The numbers are readable without a script** (ADR 0009).
- **The foot's number is not written at publish time.** It would be older
  than the Statistics page it links to
  ([ADR 0014](../../adr/0014-the-site-keeps-nothing-that-is-no-longer-true.md)),
  and two renders of one commit would differ.
- **Nothing seeds the store.** Neither edge nor Caddy on the pages guest
  writes an access log today, so counting begins at the deploy.
- **This spec, and not the plan, gives the contract between the two
  repositories:** the routes, the data's shape, and the caching.
- **Statistics get a record of their own,** by
  [ADR 0001](../../adr/0001-escapewheel-org-records-the-decisions-of-its-public-face-here.md);
  ADR 0012's note on statistics is brought up to date, and
  [ADR 0020](../../adr/0020-the-footer-maps-every-page-and-repeats-the-header.md)
  is amended for the header.
- **The colophon's sentence changes no later than collection goes live**
  (ADR 0014), and its words are the operator's.
- **If edge's change would hold the first deploy back, collection goes live
  first and the country follows as the change's next step.**

## What was verified

Read in the repositories on 2026-12-12.

- **edge hides the visitor's address.** edge (HAProxy) passes TCP 443
  through unopened, routed by the name in the TLS hello, and adds no PROXY
  protocol, so every tenant sees edge as its client
  (weforge-infra, `os/lib/tenants.nix`). metal-1 probes the pages guest's
  port 443 directly, past edge (`os/host/metal-1/tenants.nix`).
- **The pinned Caddy accepts the PROXY protocol without a plugin.**
  weforge-infra's nixpkgs carries Caddy 2.11.7, whose stock build holds the
  `proxy_protocol` listener wrapper. Read in its source: a source address
  on the wrapper's `allow` list may send the header and need not, and any
  other source's header is ignored by default.
- **Caddy's log writer to a socket prints to Caddy's own output when the
  socket is down** (`modules/logging/netwriter.go`, read in the same
  source), and Caddy's output goes to the guest's journal.
- **No access log exists.** The pages guest's Caddy has no `log` directive
  (`os/guest/pages/default.nix`).
- **The guest is small:** one virtual processor, 1 GiB of memory, and 8 GiB
  of `/var`, with a health condition that fails at 90 percent.
- **The backup already takes an SQLite database:** `weforge.backup.copies`
  has a copy kind for one (`os/mixin/backup.nix`).
- **A country database is packaged:** the pinned nixpkgs holds DB-IP's free
  country database of 2026-05, under CC BY 4.0, which needs no account and
  no download at run time. weforge-infra admits no unfree package for this.
- **The host caches pages:** git-pages serves HTML with
  `max-age=60, stale-while-revalidate=3600`
  ([docs/site.md](../../site.md#publishing)), so a reload within a minute
  never reaches the server.
- **The header's links are held to one row at 360 px** by
  `tools/frames/test-site.mjs`, which counts three links today.

## The design

### The whole, in one view

```text
visitor ──TLS──▶ edge ──PROXY v2──▶ Caddy (pages guest) ──▶ git-pages
                                      │  access log of the site's hosts,
                                      │  address masked, over a local socket
                                      ▼
                                   collector ──▶ the store (SQLite)
                                                    │  every five minutes
                                                    ▼
                                   counting, by the rules ──▶ the public counts
                                                                │  /counts/…
visitor ◀── Caddy serves the counts from the site's own hosts ◀─┘
```

Collection stands beside the path a page takes and never in it. The store
holds what requests said; the counts are drawn from it by rules each time
they are written, so a change of rules redraws the whole history.

### What is counted

- **A page** is an HTML document of the site, named by its address: a path
  that ends in `/`. A request for the page's `index.html` or for its
  Markdown twin, `index.md`, is a request for that page. A face's own page,
  `/faces/<face>/`, is a page of its own. The Statistics page and the
  search page are pages. A path is taken for a page's only where it is made
  of lowercase letters, digits, and hyphens between slashes, which every
  address the render writes is, so that no string a requester invents can
  stand as a page's name.
- **A rotation** is a `GET` of a page that the server answered with status
  200 or 304, on any of the site's host names, by any visitor. A 304 is a
  browser showing the page again after asking whether it changed.
- **Not rotations,** and still kept in the store: a `HEAD`; a redirect; a
  missing address; the feed, `llms.txt`, the sitemap, and `robots.txt`; a
  song's audio; an asset, a card, or a file of a face's tree; and the
  counts' own files.
- **A witness** is a rotation whose visitor's kind the rules mark as a
  reader's. The first two such kinds are `human` and `agent`.
- **The four host names** of the site count as one site, and a page's
  counts are summed over them.
- **A day** is a day of UTC.

A visitor's kind, its name, a referrer's source, and a device's class are
never stored. They are read from what is stored, by
[the rules](#the-rules), each time the counts are written.

### Collection

Caddy on the pages guest writes an access log for the requests to the
site's host names, and for no other site's: a Pages site is counted only
where the operator declares it, in Nix, as a site with audio is declared.
The log is a stream to a local socket that systemd holds for the collector.
It is written to no file.

The collector is a small Rust program beside Caddy. It reads each line,
keeps [what the store holds](#the-store), drops everything else, and writes
the store. It holds these properties, each of which
[is proven](#how-it-is-proven):

- **It is never in a page's path.** A page is answered whether the
  collector runs, has stopped, or hangs. The collector reads the socket at
  once and never makes Caddy wait on the store: when the store cannot keep
  up, it drops lines and counts the drops. A collector that stops reading is
  restarted by its unit's watchdog. The plan chooses the socket's kind,
  stream or datagram, by which holds this in the guest's test.
- **A line that is lost stays lost.** Delivery is at most once: nothing
  retries a line, and a collector that is down loses the lines of its
  absence. The counts are statistics, and a small loss leaves them good
  enough to read (library record, 5 and 6); an exact ledger would cost a
  spool of lines that hold addresses.
- **It runs with little.** It has its own account, writes only its state
  directory, and is weighted below Caddy and git-pages for the processor,
  with a ceiling on its memory, so that counting never starves serving on a
  guest of one processor.

### The address, and edge

The country is the one thing read from a visitor's address, and edge hides
that address today. Two steps bring it to the pages guest, in an order the
protocol forces:

1. **The pages guest accepts the PROXY protocol from edge's address
   alone.** Caddy's own listener wrapper is set on its port 443 with edge's
   address as its one allowed source. While edge sends no header, nothing
   changes. A connection from any other source, metal-1's probes and a
   tailnet client among them, is taken as it is today.
2. **edge sends PROXY protocol version 2 to the pages guest's TLS backend,
   and to no other tenant's.** A tenant asks for it in its grant; pages is
   the first.

Collection goes live with step 1, and until step 2 the country is empty.
The country begins when step 2 lands, as the change's next step, so edge's
change, which touches the ingress every tenant shares, does not hold the
first deploy back. Whether both ship in one deploy is the plan's to decide
from its test run.

From step 2 a visitor's address reaches the pages guest for the first
time. The change is held to this rule: **no address, whole or in part, is
written to any disk on the guest by Caddy or by the collector: not the
store, not a file, not the journal.**

- Caddy masks the address to its network prefix, `/24` for IPv4 and `/48`
  for IPv6, before a line leaves it. The collector never receives a whole
  address.
- The line exists in memory alone, between Caddy and the collector.
- The collector reads the country from the prefix, in DB-IP's country
  database from the Nix store, and drops the prefix. The store has no
  column for an address.
- Two paths would put an address in the journal, and the units close both:
  Caddy's socket writer prints lines to Caddy's own output when the socket
  is down, and Caddy logs a failed request with its client's address.

A prefix reads the same country as its address in all but rare cases,
which is why the mask costs the country nothing worth keeping
(library record, 7, on coarsening an identifier before it is handled).

### The store

One SQLite database for each declared site, in a state directory of its
own on the pages guest, written by the collector alone.

**The grain is the hour.** A row is one distinct request within one hour,
with a count: requests alike in every kept field, within the same hour,
are one row. The grain is declared first because it decides what can ever
be asked of the store (library record, 3). The hour is chosen over the
second because rows to the second, each carrying a user agent and a
country, would let a visit be put back together by its timing, which
decision 3 rules out; the hour also grows more slowly on 8 GiB. Its cost
is stated in [Limits](#limits).

**What a row holds:**

| Field | What it is |
| --- | --- |
| hour | The hour of UTC the requests arrived in. |
| host | Which of the site's host names was asked. |
| method | `GET` or `HEAD`, or another the server refused. |
| path | The path asked for, without its query string. |
| status | The status the server answered with. |
| protocol | The HTTP version. |
| country | Two letters, or empty where it is not known. |
| language | The first tag of `Accept-Language`, as sent. |
| description | What the visitor says of itself, by reference. |
| fetch | How the request was made, by reference. |
| referrer | Where it came from, by reference. |
| requests | How many requests the row stands for. |
| bytes | The sum of their answers' sizes. |

**The strings that repeat are each stored once,** in tables of their own,
and a row refers to them by number, as a fact refers to its dimensions
(library record, 3 and 4):

- `description`: `User-Agent`, the client hints a browser sends unasked
  (`Sec-CH-UA`, `Sec-CH-UA-Mobile`, `Sec-CH-UA-Platform`), and `From` and
  `Signature-Agent`, by which a crawler or an agent names itself.
- `fetch`: `Accept`, and the fetch metadata (`Sec-Fetch-Site`,
  `Sec-Fetch-Mode`, `Sec-Fetch-Dest`, `Sec-Purpose`).
- `referrer`: the `Referer` header's scheme, host, and path, without its
  query and fragment.
- `path` and `host`.

Each is kept as sent, cut at a fixed length, so that a requester cannot
grow the store with one long header. Every other header of a request is
dropped, and no cookie exists to drop.

**Nothing is classified at storage,** and the store is the one record:
every count is derived from it and can be derived again (library record,
1 and 2). A row's count rises while its hour lasts; once the hour has
passed, the row does not change.

**Nothing expires.** The rows hold no address and no identifier, and
redrawing the kinds over the whole history (decision 6) needs them. Two
things bound the store on the guest's disk: the health condition on `/var`
that the guest already has, and a ceiling on the database's size, declared
in Nix, at which the collector stops writing, drops what arrives, and
fails the guest's health, so that statistics can never fill the disk the
sites are served from.

**The backup** takes the database nightly with the guest's state, by
`weforge.backup.copies`, and a restore brings it back.

**Its schema carries a version,** and a later change of shape migrates it
in place.

### The rules

The rules are data: one file, read by the counting each time it runs.
They hold:

- **The kinds, and which of them are readers'.** The first kinds are
  `human`, `agent`, `crawler`, `preview`, `feed`, `tool`, and `unknown`,
  and `human` and `agent` are marked as readers', which makes their
  rotations witnesses. A kind is a word in the file, so a kind is added or
  redrawn there.
- **The visitors' names.** An ordered list of patterns over a
  `description`, the first that matches deciding its kind and its name. An
  agent's or a crawler's rule gives the address of its vendor's own
  documentation of that name, so that every name rests on its source.
  - `agent`: a named AI agent that fetches a page for a person in a
    conversation, as Claude-User and ChatGPT-User do.
  - `crawler`: a program gathering pages for an index, a model's training,
    or an archive, as ClaudeBot, GPTBot, and Googlebot do, and any visitor
    that calls itself a bot, a crawler, or a spider.
  - `preview`: a program fetching a page to draw a shared link's card.
  - `feed`: a feed reader.
  - `tool`: a library, a command-line client, a monitor, or a headless
    browser that says it is one.
  - `human`: a browser. Its user agent has a browser's form and names no
    program of the kinds above, and its request carries the fetch metadata
    a browser sends with a navigation (`Sec-Fetch-Mode: navigate`), and is
    no prefetch (`Sec-Purpose`).
  - `unknown`: everything else, an empty user agent included, and a
    request that bears a browser's name without a navigation's metadata.
- **The sources.** A referrer's host is read as: none given; the site
  itself; a source the rules name, with its kind (a search engine, an AI
  assistant, a named site); or, for every other host, other sites.
- **The device classes,** read from a `description`: phone, tablet,
  desktop, and other.
- **A version,** which every public file names.

A user agent is a visitor's own word and can be set to anything
(library record, 8). The rules read a declared identity. A scraper that
drives a whole browser passes for a person, and a person behind an unusual
client does not, so the witnesses are an estimate, and the Statistics page
says so.

The rules live with the program in weforge-infra, so a change of rules is
a deploy of the guest. The program has a command that lists, from the
store, the commonest descriptions and referrers that no rule names yet;
that list is how the rules grow. It prints what requesters sent and is
read on the guest, never published.

### The counting

A second mode of the same program runs every five minutes. It reads the
store and the rules, derives the counts over the whole history, and writes
[the public files](#the-contract) whole, each put in place in one step, so
that no reader meets half a file. Nothing is precomputed or kept between
runs: at this size a full derivation is cheap, and a summary kept beside
the store would be a second record to hold true (library record, 1 and
2). A
later change adds one only when a run's time asks for it.

The public files hold **counts alone, and no string taken from a request
except a page's address.** A visitor's name and a referrer's source come
from the rules; a country comes from the database; a language is shown by
its primary tag, and only where the tag has a language tag's form. A
public list of referrers is a known target of referrer spam, and would
publish whatever a request sends.

### The contract

This is the whole of what the two repositories agree on.

**The path.** Caddy serves the counts under each of the site's host names
at `/counts/`, ahead of git-pages, as it serves `/audio/`. The site's
settings name the path, `counts = "/counts"` in `site/site.toml`, and the
render writes nothing under it.

**The files.**

| Address | What it holds |
| --- | --- |
| `/counts/pages.json` | Every page's two totals. |
| `/counts/site.json` | The site's whole picture. |
| `/counts/page<address>index.json` | One page's picture, as `/counts/page/entries/9-unison/index.json`; the home page's is `/counts/page/index.json`. |
| `/counts/index.md` | The site's whole picture and every page's two totals, as Markdown. |

**Their shape.** Every JSON file opens with the same four fields:

```json
{
  "contract": 1,
  "as_of": "2026-12-12T03:05:00Z",
  "since": "2026-12-12T02:00:00Z",
  "rules": "2026-12-12.1"
}
```

`as_of` is when the counts were derived, `since` is the first hour the
store holds, and `rules` is the rules' version. `pages.json` adds:

```json
{
  "pages": {
    "/": { "rotations": 1204, "witnesses": 311 },
    "/entries/9-unison/": { "rotations": 87, "witnesses": 40 }
  }
}
```

A picture, the site's or a page's, adds these, and a page's also names its
`page`:

```json
{
  "totals": { "rotations": 1204, "witnesses": 311 },
  "days": [ { "day": "2026-12-12", "rotations": 96, "witnesses": 31 } ],
  "kinds": [ { "kind": "human", "reader": true, "rotations": 280 } ],
  "names": [ { "kind": "agent", "name": "Claude-User", "rotations": 19 } ],
  "forms": [ { "form": "page", "rotations": 1100, "witnesses": 290 },
             { "form": "twin", "rotations": 104, "witnesses": 21 } ],
  "sources": [ { "kind": "search", "name": "Google", "rotations": 40, "witnesses": 38 } ],
  "countries": { "since": "2026-12-13T09:00:00Z",
                 "list": [ { "country": "DE", "rotations": 12, "witnesses": 9 } ] },
  "languages": [ { "language": "en", "rotations": 700, "witnesses": 250 } ],
  "devices": [ { "device": "phone", "witnesses": 120 } ]
}
```

- `days` holds every day since `since`, in order.
- `kinds` holds every kind of the rules; `reader` says whether its
  rotations are witnesses. `names` holds every name the rules give.
- `sources` holds the fixed sources `none`, `site`, and `other`, and every
  source the rules name.
- `countries.since` is the first hour a country was read, or `null` before
  edge's step lands; an empty `country` is the count of requests whose
  country is not known.
- `devices` counts the witnesses of kind `human`.
- Every list is whole, and each is bounded by the rules or by a standard,
  so no list grows with what requesters send.

`index.md` gives the same numbers under headings, with every page's two
totals in one table.

**The contract's number** rises when a field changes its meaning or is
taken away. A field may be added without it, and a reader ignores a field
it does not know.

**How they are served.** `GET` and `HEAD` alone. JSON as
`application/json`, and the Markdown as `text/markdown`, both in UTF-8.
`Cache-Control: max-age=60`, so a count on a page is at most about six
minutes behind the store: five for the counting and one for the cache. A
file that does not exist is a 404 that is never cached. Before the first
counting no file exists, and the site shows no number.

### The site

**The Statistics page,** `/statistics/`, titled Statistics. It holds, in
its HTML as rendered: its copy, from `site/copy/statistics.md`, which says
what is counted; a region for the numbers; the link to `/counts/index.md`,
the same counts as text; and the country database's credit. A script of
the site's own, `site/statistics.js`, fetches `site.json` and `pages.json`
from the counts' path and draws:

- rotations and witnesses, side by side at one size, neither above the
  other (decision 5);
- both by day, as two lines of equal weight in one figure, drawn as SVG;
- every page with its two counts, each row leading to that page's detail;
- who came, by kind and by name; from where, by source; and the
  countries, the languages, and the device classes;
- the time of the data, the day counting began, and the rules' version.

A page's detail is the same view drawn from that page's file, at a
fragment of the Statistics page's address, as
`/statistics/#/entries/9-unison/`. The script names a page by its title
from the site's search index, and by its address where the index holds
none. It shows a country and a language by name, from the browser's own
tables. It loads no library from another host, and none at all unless the
plan finds one worth vendoring.

**Without a script, and for an agent.** The page's copy and its link to
`/counts/index.md` are in its HTML, so a reader without scripts reaches
every number in one step. The page has a Markdown twin: its copy, the link
to `/counts/index.md`, and the addresses of the JSON files. `llms.txt`
lists the twin and the counts' Markdown document. So every number the page
draws is served as text, and nothing built for the page comes at an
agent's cost (ADR 0009).

**The navigation.** The header gains Statistics as its third link: The
Wheel, Glossary, Statistics, Search. The footer repeats it under Explore,
where the header's links that are not the Wheel's already stand. ADR 0020
is amended for both. The four links hold one row at 360 px and at 390 px,
and the browser test that counts three counts four. Where they do not fit,
the type or the spacing gives way before the word does; if neither can,
the choice of a shorter word goes to the operator.

**The foot's number.** Every page with a foot holds, in the foot's last
line, a link to its own detail on the Statistics page, in its HTML as
rendered: the word alone, as `Witnesses`. A small script of the site's own,
`site/count.js`, fetches `pages.json` and sets the page's number of
witnesses after the word. Its request is the same file on every page and
is sent with no referrer, so it says nothing of the page it was made from;
it stores nothing on the device. Where the file is missing, the fetch
fails, or the file holds no count for the page, the word stands alone. A
face's own page has no foot and shows no number. The page for a missing
address is no page, and its foot's word stands alone.

**The page is a page of text,** listed as one: a twin, a line in
`llms.txt`, a place in the sitemap, and a record in the search index, from
its copy.

**The scripts are assets** like the site's others: named by their bytes
(ADR 0021), served from the site's own origin.

**The preview** serves a folder of sample counts at the counts' path when
it is given one, `site preview --counts <dir>`, as it serves a folder of
audio, so that the page and the foot can be reviewed with numbers before
the server has any.

### The public words

Drafts, each pending the operator's approval, which the liaison carries.
The spec is revised to their word, and nothing below goes live before it.

- **The colophon.** Its sentence "The site loads nothing from another
  host, sets no cookies, and runs no analytics." is removed whole, and
  nothing is set in its place. Its last clause stops being true when
  collection goes live; its first two are a rule for builders, which
  ADR 0012 keeps; and the Statistics page says what is counted.
- **The header's and the footer's label:** Statistics.
- **The page's title:** Statistics.
- **The foot's label:** Witnesses.
- **The page's copy:**

  > The server that answers for this site counts what it answers.
  >
  > Two quantities are kept for each page, side by side. A rotation is one
  > answer of the page to any request: a person's, an agent's, or a
  > crawler's. A witness is a rotation in which a reader met the page: a
  > person's browser, or an AI agent fetching the page in the course of a
  > conversation. A crawler gathering pages for an index makes a rotation
  > and no witness.
  >
  > A visitor is known only by what its request says of itself, and a
  > request can say anything. The witnesses are an estimate.
  >
  > The counts hold loads. They hold no visitors, visits, or returns, since
  > no request is joined to another.

- **The credit,** under the countries: "IP geolocation by DB-IP", linked
  to `https://db-ip.com`. The database's license asks for it.
- **No glossary term.** Rotation and witness are defined on the Statistics
  page, in context. The glossary links the first use of a term's form on
  every page, and both words stand in entries in their ordinary senses, so
  a form would link them wrongly. The glossary leaves "the mark" out for
  the same reason ([docs/site.md](../../site.md#the-glossary)).

## What changes, by repository

**weforge-infra**

- The pages guest: the declaration of a site for statistics; Caddy's
  access log for that site's hosts, with its mask and its socket; the
  collector, its counting mode, and its command for unnamed strings; the
  rules file; the store's directory, its ceiling, and its backup; the
  route for `/counts/`; the PROXY protocol's listener wrapper; the units
  that keep an address out of the journal; and the health conditions: the
  collector's socket is up, and `pages.json` is younger than half an hour.
- edge: a tenant's grant may ask for the PROXY protocol on its TLS
  backend, and pages asks.
- The tests in [How it is proven](#how-it-is-proven), and the repository's
  own documents, by its rules. The server's code is Rust
  ([ADR 0002](../../adr/0002-machinery-built-for-escapewheel-org-is-written-in-rust.md)).

**escapewheel.org**

- `site/copy/statistics.md`, `site/statistics.js`, `site/count.js`, and the
  setting `counts` in `site/site.toml`.
- `tools/site`: the page and its twin; the header and the footer; the
  foot's link on every page with a foot; the lines in `llms.txt`, the
  sitemap, and the search index; the check that the render writes nothing
  under the counts' path; and the preview's folder of counts.
- `site/copy/colophon.md`: the sentence, at the operator's word.
- The design system's components and specimen, for what the page and the
  foot add.
- `tools/frames`: the browser tests.
- The records and the documents, below.

## The records

- **A new record,
  `docs/adr/0026-the-site-s-statistics-are-drawn-from-its-own-server-s-requests-and-identify-no-visitor.md`:**
  the operator's decisions above with their reasons, and what follows from
  them for a later change.
- **ADR 0012** keeps its decision. Its sentences that say the statistics
  are not yet designed, and that the colophon's words are the operator's
  to revisit, gain a dated line beside them: both are settled by ADR 0026
  and this design. The earlier text stays.
- **ADR 0020** is amended, with the date and the reason: the header holds
  four links, and the footer's Explore holds Statistics.
- **The bridges design**
  ([2026-12-02-bridges-structure-design.md](2026-12-02-bridges-structure-design.md)):
  its fifth record and its non-goal on statistics gain the same dated
  line.
- **`docs/site.md`** gains the Statistics page, the foot's number, the
  counts' path, and the contract's place; its account of the colophon and
  of the navigation follows.
- **`README.md`:** the index of records, and the new setting.

## Answered from silence

Answers the liaison gave as envoy, and choices the design made, that no
decision, standing decision, or principle of the operator's covers. Each
gives what was chosen and what it rests on.

The liaison's answers:

1. **The foot's number is set by a script, and is not written into the
   HTML.** The script fetches one file, the same on every page, with no
   referrer, and stores nothing, so it is not a script that tracks
   (decision 2). The other way left, the server writing the number into
   each page as it serves it, would put the counts in the path of every
   page, and a fault in the statistics must never fail a page. Without a
   script the foot shows the link alone, and the link leads to the page
   that links every count as text.
2. **The store's grain is the hour.** Rows to the second, carrying a user
   agent and a country, would let a visit be put back together by its
   timing, and decision 3 rules out paths; where decision 3 meets
   decision 7, decision 3 governs. Given up: the time within the hour and
   the order of requests, which cannot be recovered.
3. **The language kept is the first tag of `Accept-Language`.** The whole
   ordered list is a known input to fingerprinting (decision 3 over
   decision 7), and analysis uses the first.
4. **A fixed list of a request's headers is kept,** as
   [the store](#the-store) gives it, with the path and the referrer
   without their queries. Every other header is dropped.
5. **The public files hold counts alone, and no string from a request but
   a page's address.** A public list of referrers is a target of referrer
   spam and would publish whatever a request sends. The strings stay in
   the store, with a command on the guest to list the ones no rule names.
6. **The country is read from DB-IP's free database,** with the credit
   its license asks for, in words the operator approves. It is in the
   pinned nixpkgs, is openly licensed, and needs no account and no
   download. It changes only when nixpkgs does, so it ages between
   updates; a country's ranges move slowly, and that is accepted. The
   alternative, a database built from the registries' records under CC0,
   carries no credit, needs a pinned download of its own, and is less
   accurate.
7. **Collection goes live before the country.** edge's change touches the
   ingress every tenant shares, and it does not hold the first deploy
   back. Rows before it have an empty country, and the public files say
   since when a country was read.

The design's choices:

8. **The counts are at most about six minutes old:** counting every five
   minutes, and a cache of one. Reason: the Pages poll already moves the
   site on a rhythm of five minutes, and a full derivation each time stays
   cheap at this size.
9. **A face's own page is a page of its own,** with its own counts and no
   number shown on it. It holds the face alone, and a reader who opens it
   meets the face and not the entry's text, so its loads are not the
   entry's.
10. **A 304 is a rotation, and a `HEAD` is not.** A 304 answers a browser
    that shows the page again; a `HEAD` reads no page.
11. **An unknown or empty user agent makes a rotation and no witness,**
    and so does a request that bears a browser's name without a
    navigation's fetch metadata. A reader is counted only where the
    request gives a reason to think one is there. A browser too old to
    send fetch metadata is therefore not a witness, which undercounts by a
    share that is small in 2026.
12. **The city's own requests and the operator's own visits are counted
    like any other.** Nothing can set them apart without an identifier
    (decision 3). A check that names itself in its user agent is read as a
    tool.
13. **Nothing in the store expires,** and a ceiling on its size stops
    collection before the disk fills. Decision 6 needs the whole history,
    and the rows hold nothing that asks for an end.
14. **Lost lines are accepted,** and delivery is at most once. Holding
    lines for a retry would keep lines that carry address prefixes.
15. **The rules live in weforge-infra for now,** with the program that
    reads them. Reading them from the published site would let a rule
    change ship as a publish, at the cost of a server program that takes
    its instructions from a tenant's content; that is left for later.
16. **Statistics stands third in the header, and under Explore in the
    footer.** Search stays last, as the header's tool, and the render
    already repeats the header's links under Explore.
17. **No glossary term for rotation or witness,** for the reason given
    with [the public words](#the-public-words).
18. **A page that is renamed or removed keeps its counts under the
    address it had.** No map joins an old address to a new one. A station
    added before the Wheel's last moves the addresses of later entries
    ([docs/site.md](../../site.md#what-follows-a-change-here)), and their
    counts then begin again under the new addresses. A map is a later
    change.
19. **The foot shows the count over all of the history,** and not over a
    window, since one number with no window needs no label to explain it.
20. **What the dashboard shows first** is the list under
    [The site](#the-site).
21. **The numbers are served as one Markdown document as well as JSON,**
    so that the route for a reader without scripts and for an agent is a
    plain text.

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
The library supports keeping the raw record as the one source and
deriving every view from it, a fact table with its repeating strings in
dimensions, at-most-once delivery for a measurement, and coarsening over
redaction where fields together could identify. It holds nothing on web
analytics as such: on telling a browser from a program by fetch metadata,
on referrer spam, or on bringing a visitor's address through a proxy.
Those judgments are the design's own, from the sources named in
[What was verified](#what-was-verified). The record lists four corrections
to the catalogue.

## How it is proven

**In weforge-infra,** by the guest's tests on a virtual machine, with
fixtures in place of the real site:

- A request to a declared host becomes a row; a request to another
  tenant's host does not.
- A page, its `index.html`, and its twin count as one page; a `HEAD`, a
  redirect, and a missing address make no rotation.
- Requests alike within an hour are one row with their count.
- A path's and a referrer's query strings are in no table.
- **The address.** With edge's header sent: the country is read, and a
  search of the store, of every file the collector and Caddy can write,
  and of the journal finds the visitor's address nowhere, whole or as its
  prefix. The search is made after a served page, after a failed request,
  with the collector stopped, and with the collector frozen.
- A PROXY header from edge's address is honored; one from another address
  is ignored; a connection with none, as metal-1's probe makes, is served
  as before.
- With the collector stopped, and with it frozen for longer than its
  watchdog's interval, pages are answered throughout.
- At the store's ceiling, the collector stops writing and the health
  condition fails.
- The counts' files are served at `/counts/` with their types and their
  cache lifetime, for `GET` and `HEAD` alone, and a missing file is a 404
  that is not cached.
- The backup holds the database, and a restore returns it.
- The program's own tests hold the rules: each first kind by a made-up
  request, the order of the patterns, a browser's name without a
  navigation's metadata, a prefetch, a language tag of a wrong form, a
  path of a wrong form, and a change of rules redrawing counts already
  stored. They hold the public files to the contract's shape, and hold
  that no string of a made-up request but a page's address reaches a
  public file.

**In escapewheel.org,** by `bin/check`:

- The render: the Statistics page, its twin, and its lines in `llms.txt`,
  the sitemap, and the search index; the header's four links and the
  footer's map; the foot's link on every page with a foot, and none on a
  face's own page; nothing written under the counts' path.
- The browser, against the preview with a folder of sample counts: the
  foot shows the page's number; without the file, and with the fetch
  refused, it shows the word alone and the page is whole; the foot's
  request carries no referrer and the page stores nothing; the Statistics
  page draws both totals at one size, the figure, and the tables; a page's
  detail opens from its fragment; the header holds one row at 360 px and
  at 390 px; and no request leaves the site's origin.
- `site check` reads the page's copy for the voice, as it reads every
  page's.

**On the live site,** after each deploy: a page fetched once appears in
`/counts/pages.json` within ten minutes; after edge's step, a request from
a known country reads that country; and the colophon's sentence is gone
before collection is live.

## Non-goals

- Unique visitors, visits, returns, and paths through the site
  (decision 3).
- Logging on Pages beyond what the statistics need, and statistics for
  any other Pages site.
- Counting plays of a song, fetches of the feed, or missing addresses.
  The store holds their requests, and a later change may draw them.
- A private route for analysis off the guest, and any report beyond the
  command that lists unnamed strings.
- A map from a page's old address to its new one.
- Summaries kept between countings.
- Reading the rules from the site's repository.
- An interface in any language but English.

## Limits

- **The witnesses are an estimate.** A request's description of itself is
  its own word. A scraper that drives a whole browser counts as a person,
  and nothing here can tell.
- **The server counts what reaches it.** A page shown again from a
  browser's cache within a minute, or from a cache between the visitor
  and the server, is not counted.
- **The hour is the finest time,** and the order of requests is not kept.
- **Rows of one visit are not joined, and are not past all joining.**
  Rows of the same hour that share a rare description and a country may
  be guessed to belong together. Nothing in the design computes or
  publishes that, and the store is read only on the guest.
- **The country is the address prefix's, by a database that ages.** A
  visitor behind a relay or a VPN reads as the relay's country.
- **Lines are lost while the collector is down,** and nothing recovers
  them.
- **Counting began at the deploy.** Nothing earlier exists.
- **A change of rules is a deploy of the guest,** which takes about an
  hour of tests.

## The parts a plan should have

1. **The colophon's sentence,** at the operator's word: a change of the
   site's own, published before collection is live.
2. **The server, without the country,** in weforge-infra: the collector,
   the store, the rules, the counting, the route, the backup, the health
   conditions, the PROXY protocol's acceptance, and the tests.
3. **edge's step,** in weforge-infra, after part 2: the grant, the
   header sent to pages, and the test of the country.
4. **The site,** in escapewheel.org, beside parts 2 and 3: the page, the
   navigation, the foot's number, the scripts, the preview's folder, the
   records, and the documents. It needs no part of the server to land,
   since it shows no number until the files exist.
