# The Escape Wheel's statistics: implementation plan

Date: 2026-12-12. Status: planned by the hand wheel-statistics on
2026-12-12, from the spec the liaison approved as the operator's envoy that
day, and revised the same day to an outside review by Gemini 4 Neon (The
review's round). Revised again the same day by the hand counts-from-zero to
the operator's decision of 08:11Z that the public counts begin at zero once
the country is read ([The counts' beginning](#the-counts-beginning)), and
to a second outside review (The review's round). Slug: `wheel-statistics`. Home:
escapewheel.org (`rad:z3qzBQqJpzAQnQ1NRfUXxUT7eXNb6`), which holds this plan,
the spec, and the shared fixture. Parts 2 and 3 are built in weforge-infra,
the city's rig of that name.

> **For agentic workers:** each part is a rig part built by the dispatched
> path, one convoy over its tasks in order, slung by the Mayor. A task's
> bead carries that task's section and nothing else of this plan, so every
> task begins by reading this plan's Parameters, Global Constraints, What
> the plan's reading settled, and Decisions, and the spec's sections its
> brief names. The plan and the spec are files of escapewheel.org's `main`;
> a worker in weforge-infra reads them at the absolute paths its
> `requirements.md` gives. Steps use checkbox (`- [ ]`) syntax.

**Goal:** escapewheel.org's own server counts the requests for its pages
into a store of its own, and the site shows the counts on a Statistics
page and as one number at each page's foot, with nothing counted in a
browser, nothing sent to another party, and nothing kept that identifies a
visitor.

**Architecture:** on the pages guest, Caddy writes one access line for each
request to the site's four host names to a loopback UDP socket; a small
Rust program admits what the store holds into SQLite, and its counting
mode derives the public counts from the whole store by a rules file every
five minutes; Caddy serves three files of counts at `/counts/` ahead of
git-pages. edge reads a connection's country and passes on a made-up
address that spells it, in the PROXY protocol, for the site's names alone.
The counting writes no public file until a beginning mode has emptied the
store of every row before the first UTC day that began with the country
read.
The site renders the Statistics page with its list of pages and a link in
every foot, and two scripts of its own set the numbers from the counts'
files.

**Tech stack:** Rust 1.98 (a package of its own in weforge-infra, with
`rusqlite` and its bundled SQLite, `serde`, `serde_json`, and `toml`);
NixOS modules and NixOS VM tests; Caddy 2.11.7 and HAProxy 3.3.11 as
pinned; DB-IP's country database from the pinned nixpkgs; escapewheel.org's
`tools/site` (Rust) and `tools/frames` (Node 24 with Playwright).

**Spec:** `docs/superpowers/specs/2026-12-12-wheel-statistics-design.md`
(escapewheel.org).

## The order

Four parts, in the spec's order, and five deploy steps that the deploy
phase runs. Each part is one chain: a task is blocked by the one before it
alone.

1. **Part 1, escapewheel.org: the colophon's sentence.** Alone and first.
   It depends on nothing else here and is slung the moment the operator
   approves `COLOPHON`.
2. **Part 2, weforge-infra: the server, without the country.** Slung at
   once, beside part 1. (Revised 2026-12-12: its first convoy, still on
   Task 2.1, is stopped, and the part is slung again from this revision,
   whose Tasks 2.3, 2.4, 2.5, 2.6, 2.8, and 2.9 differ.)
3. **Part 3, weforge-infra: edge's country step.** Slung when part 2 is
   merged, since its VM test stands edge in front of part 2's guest.
4. **Part 4, escapewheel.org: the site.** Slung at once, beside part 2,
   and built against the shared fixture. Its patch is merged only at gate
   G2, and so always after part 1's; it is rebased on `main` then, where
   the two parts' edits to `docs/site.md` lie in different sections.
   (Revised 2026-12-12: part 4 waits until this revision is merged, since
   its copy and its records change.)

Two gates hold the order the spec sets, and the Mayor keeps them:

- **G1.** Collection begins (deploy step D2) no sooner than 61 minutes
  after the colophon without its sentence is read on each of the site's
  four hosts (deploy step D1). The host serves a page with
  `max-age=60, stale-while-revalidate=3600`, so a copy that still says
  "runs no analytics" can be shown for 61 minutes.
- **G2.** Part 4's patch is merged only once collection is live (D2 done),
  which is also later than G1. Anyone's `site publish` from `main` would
  otherwise publish a page that says, in the present tense, that the
  server counts. The build's publish step merges as soon as it runs and
  has no hold of its own, so part 4 is slung with publishing off and is
  published apart once G2 is open.

  *Revised 2026-12-12, by the operator's decision of 08:11Z:* G2 opens
  only once the counts have begun, which is D4's last act, and no longer
  at D2. The page is published once the counts begin. Before then the
  host serves no file of counts, and a page published earlier would show
  "No counts yet." under copy that says the server counts. G1 holds as
  written: collection begins at D2, privately, and that is what makes the
  colophon's last clause untrue.

## The counts' beginning

The operator's decision, 2026-12-12 08:11Z, carried by the liaison and
recorded on the change's epic: **the public counts begin at zero, at one
moment, once the country is read.** No public count includes a request
from before the country was read, and no public file or page carries a
count without a country. So `SEED` is `no`: the kept logs seed nothing
and are removed, the spec's "no" branch of D3. The Statistics page
carries no date lines, and its copy gains one fixed sentence saying that
the breakdowns cover whole days through yesterday (`W10`). The page is
published once the counts begin. The operator's reason, as the option was
put and chosen: every count has a country from its first hour, so the
page explains itself without dates; seeding's six weeks would come with
no country and would stand under the not-known country in the cumulative
breakdowns for good. Accepted cost: those six weeks of history, and the
page going public about a day later, after the country step. This
replaces, for what is public, the spec's order of collection before the
country (its item 14 of "Answered from silence") and settles its open
question of seeding.

How the plan meets it (Decisions 2 and 20):

- **Collection runs from D2, as before, and is private until the
  beginning.** The counting reads the store every five minutes but
  writes no public file while the store has not begun, so the route
  answers each of the three files with a 404 that is not cached.
- **The beginning is one act on the guest, after D4.** A mode of the
  program, `begin --day <YYYY-MM-DD>`, deletes every row of an hour
  before that UTC day and every string no row then references, and
  records the day. It refuses another day once the counts have begun, a
  day after today, and a store in which no row before that day has a
  country. The deploy step
  runs it on the first UTC day whose start came after edge was shown
  sending, so every count is of a day that began with the country read.
- **From the beginning, the counting counts only rows from that day,**
  writes the three files, and the host serves them. The counts start
  from zero, at a midnight, and every day they cover is whole, which is
  what the copy's new sentence says of the breakdowns.

## Parameters

What the operator still holds. Each is a value in one named place, so an
answer changes that value and no task's shape. Until an answer comes, the
value marked "draft" or "pending" stands, and nothing marked draft is
published.

| Name | Value now | Where it lives | What an answer changes |
| --- | --- | --- | --- |
| `COLOPHON` | Draft: the sentence "The site loads nothing from another host, sets no cookies, and runs no analytics." is removed whole, with nothing in its place. | `site/copy/colophon.md` | Part 1 is slung only once this is approved; other words change Task 1.1's one edit. |
| `SEED` | `no`, by the operator's decision of 2026-12-12 08:11Z ([The counts' beginning](#the-counts-beginning)). It was pending, with the design recommending `yes`. | Deploy step D3 | Answered: D3 removes the kept logs without seeding, and no seeding mode is built. |
| `BREAKDOWNS` | Draft: `daily`. | The Nix option `weforge.pages.statistics.breakdowns`, an enumeration of `daily` and `each-run` | `each-run` releases the breakdowns at every counting, through the day of `as_of`, and would make `W10`'s "through yesterday" untrue, so `W10` changes with it. A wider reach (a page's breakdowns) is a later change. |
| `W1` | Draft: `Statistics`, the header's and the footer's label. | `STATISTICS_WORDS.label` in `tools/site/src/render.rs`, which `NAV` reads | One string. |
| `W2` | Draft: `Statistics`, the page's title. | `STATISTICS_WORDS.title`; `title` under `[words]` in the rules file; the first line of the fixture's `index.md` | Two strings, and the fixture's `index.md` with its digest in both repositories. |
| `W3` | Draft: `Witnesses`, the foot's label. | `STATISTICS_WORDS.foot`, which `page()` writes | One string. |
| `W4` | Draft: the page's copy, as the spec's "The public words" gives it. | `site/copy/statistics.md` | One file. |
| `W5` | Draft: the page's labels `Rotations`, `Witnesses`, `By day`, `Pages`, `Visitors`, `Sources`, `Countries`, `Languages`, `Devices`, `No counts yet.`, and `The counts as text`. | `STATISTICS_WORDS` | Strings in one constant. |
| `W6` | Draft: the credit `IP geolocation by DB-IP`, linked to `https://db-ip.com`. | `STATISTICS_WORDS`; `credit` under `[words]` in the rules file; the last line of the fixture's `index.md` | Two strings, and the fixture's `index.md` with its digest in both repositories. |
| `W7` | Draft, added by this plan: `Not known`, the page's label for an empty country or language; and `face`, the page's label for the part of an entry's counts that came by its face alone. | `STATISTICS_WORDS` | Two strings. |
| `W8` | The contract's own values, shown on the page as they are given: the kinds `human`, `agent`, `crawler`, `preview`, `feed`, `tool`, `unknown`; the forms `page` and `twin`; the device classes `phone`, `tablet`, `desktop`, `other`; the fixed sources `none`, `internal`, `other` and the sources' kinds `search`, `assistant`, `site`; and every visitor's and source's name. | The rules file, but the forms and the fixed sources, which are the spec's contract | Words in one data file; a change is a deploy of the guest. |
| `W9` | Draft, added by this plan: the page's description for a search result, `What the server counts for each page of the site: its rotations and its witnesses.`; its line in `llms.txt`, `what the server counts for each page, and where the counts are`; and the counts' document's line there, `every count of the site and of each page, as Markdown tables`. | `STATISTICS_WORDS` | Three strings. |
| `W10` | Draft, added by the revision of 2026-12-12 to the operator's decision of 08:11Z: the copy's fifth paragraph, the one sentence "The counts of visitors, sources, countries, languages, and devices cover whole days of Coordinated Universal Time, through yesterday." | `site/copy/statistics.md`, after `W4`'s four paragraphs | One sentence in one file. |

The liaison carries each to the operator. `W7`, `W9`, and the showing of
the contract's values as given (`W8`) are new with this plan and go to
the liaison with the plan's closing mail; `W10` goes with the revision's.
The page shows no date: the contract's `as_of`, `since`, `through`, and
`countries.since` are in the counts' text and in the two files, as the
spec places them. Since the operator's decision of 2026-12-12 08:11Z, the
page carrying no date lines is the operator's ruling and no longer the
plan's reading of the spec.

## Global Constraints

Every task holds to these.

- **Public text.** Both repositories are public, with their history. No
  credential, private host address, or work-store identifier appears in a
  file, a commit, or a patch; the change is named by its slug. Text gives
  the operator's choices with their technical reasons and nothing else of
  them. The library's books are named nowhere.
- **Nothing of a request in a diagnostic.** No program, unit, test output
  kept in a repository, or health condition prints a header, an address, a
  path's query, or a line of the access stream. The collector's messages
  are fixed words and numbers.
- **The kept logs stay.** No task, test on a live machine, or deploy step
  but D3 removes or truncates anything under `/var/log/caddy` on the live
  pages guest. weforge-infra's commit `aeaaf70` is not cherry-picked: Task
  2.5 writes its substance without its tmpfiles rule.
- **weforge-infra.** Work in the convoy's worktree by its literal path.
  Commit subjects are `<area>: <imperative summary>`. Nothing under `ops/`
  changes, and no file under `os/mixin/` changes: either would change
  Babbie's system and make the deploy restart Babbie. Build and evaluate
  through `bin/nix`; run checks through `tests/run --check <names>`, one
  Nix command at a time, as `flock /var/mnt/scratch/heavy-run.lock <cmd>`,
  after `free -m` shows at least 1 GiB available. A new file is
  `git add`ed before a check runs, since the flake sees tracked files
  only. The full `tests/run` belongs to the deploy steps, not to a task.
  Text is American English.
- **escapewheel.org.** `bin/check` from the repository's root is the
  check, run as `flock /var/mnt/scratch/heavy-run.lock bin/check`; a task
  runs the narrower commands its Verify names first. Text is American
  English with the serial comma; the site's prose follows
  `craft/voice/voice.md`. A commit's subject is one imperative sentence
  with no prefix. Nothing under `craft/` changes.
- **No commit carries** a `Co-Authored-By` or `Claude-Session` line or a
  session link. No em-dashes in any text.
- **A step that fails as the plan did not foresee stops** with a note on
  the task's bead for the Mayor. Task 3.1's failure goes further, as it
  says.

## What the plan's reading settled

Read in the pinned sources on 2026-12-12, so that no task meets these
blind.

1. **The PROXY header carries the rewritten source, by HAProxy's own
   source.** HAProxy 3.3.11 builds the version 2 header from the stream's
   client-side address (`src/connection.c`, `make_proxy_line_v2`:
   `src = sc_src(strm->scf)`), and `tcp-request content set-src` writes
   that same address (`src/tcp_act.c`, `tcp_action_req_set_src`, the case
   `ACT_F_TCP_REQ_CNT`). The run that proves it is still Task 3.1, first
   in part 3. Two consequences: `set-src` keeps the port, so the port's
   zero needs `set-src-port`; and where the rewritten source is IPv4 and
   the connection's destination is IPv6, the header is of the IPv6 family
   with the source as `::ffff:198.18.a.b`, so the collector reads the
   made-up range in both forms.
2. **`aeaaf70` deletes the kept logs** by the tmpfiles rule
   `R /var/log/caddy`, at each boot and activation. Everything else in it
   leaves the files where they are.
3. **Caddy's net writer prints a line it cannot send to its own standard
   error,** raw (`modules/logging/netwriter.go`, `redialerConn.Write`). A
   line longer than a datagram is such a line. Caddy's own messages go
   through its default log, which can be pointed at standard output. So
   the unit's standard error can be closed without silencing Caddy.
4. **A `log` directive with `hostnames` in the catch-all site maps those
   names to its logger and leaves every other host of that site unmapped,**
   and nothing then sets `skip_unmapped_hosts`
   (`caddyconfig/httpcaddyfile/httptype.go`, "add log associations"). An
   unmapped host's requests would go to the default access logger.
   Caddy's `host` matcher lowers a request's host and drops its port but
   keeps a last dot; its `header_regexp` matcher, given `Host`, reads the
   request's host as sent (`modules/caddyhttp/matchers.go`, `MatchHost`
   and `getHeaderFieldVals`).
5. **Server options are taken from the first `servers` block that matches
   a listener** (`serveroptions.go`, `applyServerOptions`), and are not
   merged. A `servers :443` block must repeat `protocols h1 h2` and stand
   before the general block.
6. **The PROXY wrapper's default policy for a source outside `allow` is
   `IGNORE`:** the connection is accepted, and a header it sends is read
   and not used (`modules/caddyhttp/proxyprotocol/listenerwrapper.go`).
7. **The backup's SQLite copy makes its scratch with `mktemp -d`,** which
   on a guest whose root is memory is memory
   (`os/mixin/backup-copy.sh`).
8. **Caddy matches a path after decoding and cleaning it**
   (`modules/caddyhttp/matchers.go`, `MatchPathRE` and the path matcher),
   so `/counts%2Fpages.json` matches a rule for `/counts/pages.json`. The
   request's address as sent is the placeholder `{http.request.orig_uri}`
   (`modules/caddyhttp/replacer.go`).
9. **A restore removes each backed-up and discarded path with `rm -rf`,
   extracts, and starts the declared services in the reverse of their
   order,** restarting nothing else (weforge-infra,
   `ops/src/cmd/backup_restore.rs`). A directory Caddy has bound must
   therefore not itself be discarded, only a directory beneath it. A unit
   stopped while its socket stays up is started again by the next
   datagram.
10. **Several of weforge-infra's checks hold exact lists that this change
    lengthens:** in `os/checks.nix`, `pages-caddy` (Caddy's read-only
    binds), `pages-health`, `pages-audio-route` (it counts `no-store` in
    the `https://` site), and `pages-backup`; in `tests/nixos/pages.nix`,
    the listing of `/var/lib` inside Caddy's namespace; in
    `os/lib/tenants-test.nix`, `testListFields`, the exact fields of each
    entry of the grants' exported list.
11. **In escapewheel.org the page for a missing address has a foot today:**
   it is drawn by `page()` like every other page. Only a face's own page,
   from `face.html`, has none. No script reads a setting from a page
   today, and the output check reads no `data-` attribute but `data-face`,
   which it takes for an address. The search page and the page for a
   missing address are written by `page()` directly, outside the `emit`
   closure; `assets/search.json` is written before both, from the records
   `emit` has gathered by then; and a preview writes `/design/` after the
   sitemap. `emit` makes a page's search record from all of its content.

## Decisions this plan makes

Choices the spec leaves to the plan. Each is the plan's own.

1. **The program is a package of its own,**
   `os/guest/pages/statistics/`, named `pages-statistics`, as `audio-place`
   is, so that the change alters the pages guest and no other. One binary,
   three modes: `collect`, `count`, and `begin`.
2. **The beginning mode is built in place of a seeding mode,** as Task
   2.4. The plan first built a seeding mode whatever `SEED` became. The
   operator's decision of 2026-12-12 08:11Z made `SEED` `no` before part
   2's build had reached that task, so no seeding mode is built, and the
   task builds the mode that empties the store at the counts' beginning.
   The act of beginning is D4's last step.
3. **One site, declared by name.** `weforge.pages.statistics.sites` is an
   attribute set, as `weforge.pages.audio.sites` is, and an assertion holds
   it to at most one site in this change: a second needs a port of its
   own. Every path carries the site's name, so a second site moves
   nothing.
4. **Paths and numbers on the guest.**

   | What | Value |
   | --- | --- |
   | The stream's socket | UDP `127.0.0.1:3006`, held by `pages-statistics.socket`, receive buffer 8 MiB (the option `receiveBufferBytes`) |
   | The account | `pages-statistics`, a system user |
   | The store | `/var/lib/pages-statistics/<site>/store.db`, directory mode 0700 |
   | The public files | `/var/lib/pages-counts/site/<site>/` |
   | Where a public file is made | `/var/lib/pages-counts/staging/<site>/` |
   | The counting's stamp, written after each run that ends well | `/var/lib/pages-counts/stamp/<site>/counted`, outside the directory Caddy binds and outside the backup |
   | The ceiling | 268435456 bytes (256 MiB), the option `ceilingBytes` |
   | The counting's rhythm | at boot plus one minute, then every five minutes |
   | The collector's memory ceiling | 128 MiB; the counting's, 256 MiB |
   | Processor weight of both | 20, against the default 100 of Caddy and git-pages |
   | The watchdog | 60 seconds, ended by `SIGKILL`, with `LimitCORE=0` |
   | edge's address, as `allow` | edge's IPv4 from the grants, as a `/32` |
   | The PROXY wrapper's timeout | 5 seconds |

   The staging directory and the public directory are under one directory
   that the counting's unit sees as one mount: a rename between two bind
   mounts of one filesystem fails with `EXDEV`.
5. **The backup's scratch lies on `/var`.** The pages guest sets
   `TMPDIR=/var/tmp` on its own `weforge-backup-copies` unit, in the pages
   module and not in the shared mixin. The database, its nightly copy, and
   the copy's scratch are then each at most the ceiling, 256 MiB, on an
   8 GiB `/var`: each under a tenth.
6. **The ceiling is SQLite's own.** The collector sets `max_page_count`
   from `ceilingBytes` when it opens the store, so a write at the ceiling
   fails in SQLite and is counted as dropped.
7. **What the collector could not store is counted in two numbers:** lines
   it read and could not write (the ceiling, a store error), kept in
   memory; and the kernel's count of datagrams dropped at its socket, read
   from `/proc/net/udp` by the socket's port. It prints both as one fixed
   line, `dropped: unwritten=<n> kernel=<n>`, when either has risen, at
   most once a minute.
8. **The journal is closed to the stream in two places.** Caddy's default
   log is sent to standard output, with the error shape `aeaaf70` gives
   it, and Caddy's unit has `StandardError=null`; so a line the net writer
   could not send goes nowhere, and Caddy's own errors still reach the
   journal. A Go panic's trace is lost with it; the unit's exit status
   still shows.
9. **The stream is the catch-all site's logger, skipped for every host
   but the declared.** The `log` directive in the `https://` site carries
   no `hostnames`; a `log_skip` in that site skips every request whose
   `Host`, read without regard to case, an optional port, and an optional
   last dot, is none of the declared names, by a `header_regexp` on
   `Host` under `not`. The collector applies the spec's own host rule
   again. Reading 4 is why neither `hostnames` nor the `host` matcher is
   used.
10. **The order within each public list** is fixed, so that the fixture is
    reproducible; a reader relies on none of it. Pages by address, in byte
    order. Kinds, and a page's kinds, in the rules' order. Days ascending.
    Names by kind in the rules' order, then by rotations descending, then
    by name. Sources: `none`, `internal`, the named by rotations
    descending then by name, then `other`. Countries and languages: the
    not known first, then by rotations descending, then by code. Devices
    in the rules' order.
11. **The JSON's form** is two-space indentation with a final newline, as
    `serde_json::to_string_pretty` writes it, the keys in the contract's
    order. **The Markdown's form** is the fixture's: the page's title; the
    four opening fields as one table; then `totals`, `kinds`, `forms`,
    `days`, `pages`, and `breakdowns` with `names`, `sources`, `countries`,
    `languages`, and `devices`, each under a heading that is the
    contract's own key, each table's columns the contract's own field
    names; then the credit. A cell is its value between single spaces, and
    an empty or null value is one space. So the Markdown adds no public
    word but the title and the credit.
12. **The shared fixture is three files in escapewheel.org,**
    `tools/frames/fixtures/counts/`, committed with this plan.
    weforge-infra holds a byte-for-byte copy, and each repository's tests
    hold the files to these digests (library record, 4 and 5):

    | File | SHA-256 |
    | --- | --- |
    | `pages.json` | `842e201d664b4188d8954675a9360207a6e2bf0f0822a7cc6511097bb11e2bc1` |
    | `site.json` | `747ea070149e5617f4cc0e90da4b91725131c25b41610c847bb4f3a1e1aa0886` |
    | `index.md` | `59e8dad3fbb1c166f02a96603c4c2029ea4409706c66afd1f4050d9691115af8` |

    The server's tests hold that its own writer, given the fixture's two
    JSON files as data, writes all three files byte for byte. The site's
    browser tests serve the same three files. A change of the contract's
    example changes the files and both digest lists together.
13. **Sample counts are served by the tests' own server,**
    `tools/frames/serve.mjs`, by its `mounts` and `routes`, with `.md`
    added to its types as `text/markdown; charset=utf-8`. The preview
    gains nothing.
14. **The browser tests stay in `tools/frames/test-site.mjs`,** as
    assertions of the kind it holds, with the fixture re-keyed to the
    rendered site's own addresses by a few lines of object handling. That
    is not logic of its own in ADR 0002's sense, so the language is not
    raised.
15. **A page's row on the Statistics page** has the `id` `page-` followed
    by its address without its first and last slash and with each inner
    slash as a hyphen; the home page's is `page-home`. The render refuses
    two pages with one `id`. The list holds every page the render writes
    through `page()` but two, which are uncounted and carry no foot link:
    the page for a missing address, and the preview's specimen, which is
    no page of the published site. The order is the sitemap's, then the
    rest in the order the render writes them.
16. **The foot's link carries what its script needs,** as `data-counts`
    (the counts' path) and `data-addresses` (the page's addresses, divided
    by one space). An uncounted page gets no link, by a new field of
    `Page`.
17. **A schema version from the first release,** in SQLite's
    `user_version`, set to 1; the store's opening refuses a version it does
    not know. A later change adds ordered migrations, each run once and
    never edited (library record, 2).
18. **The rollout is receiver first** (library record, 1): part 2's guest
    accepts the PROXY header before part 3's edge sends it, each state
    between is one the tests hold, and a rollback takes the two in
    reverse. The same reasoning orders G1 and G2, and puts the counts'
    beginning after edge's deploy: what is public follows the last step
    it depends on.
19. **Records in weforge-infra.** It has no series of decision records;
    its operations document and `AGENTS.md`'s "Where the work stands" are
    its record, and both cite the spec for the contract. The operator's
    decision of 2026-12-02 that no Pages site keeps an identifier of a
    visitor, which `aeaaf70` recorded, is written there with its date.
20. **Collection runs before the country, and the counts begin at a UTC
    midnight after it** (added 2026-12-12, to the operator's decision of
    08:11Z, which left this to the revision). Collection does not wait for
    D4: waiting would need collection switched off in the guest's
    declaration and a further deploy of the pages guest to switch it on,
    and D2 could then show nothing of the collector, the stream, or the
    store working on the live guest. Running it from D2 shows them a day
    early, and the rows it gathers before the beginning are deleted by
    it, unpublished. The beginning is a UTC day's start, not the moment
    of D4: the contract's days and its breakdowns are whole UTC days, and
    a beginning within a day would leave the first day partial for good,
    against the copy's sentence that the breakdowns cover whole days. The
    cost is that the page goes public on the first UTC day after D4's
    check, up to a day later than at D4 itself; that the requests with a
    country between D4's check and that day's start are deleted with the
    rest, so that the first day is whole; and that on the page's first
    day its five breakdowns stand empty, since with `Daily` the first
    release comes at the next midnight, about a day after the page and up
    to two after D4. The mode takes the day as
    an argument, so that a person may run it at any time within that day,
    and the deploy's record names the day. Its guard, a row with a
    country before the day, holds mechanically that the
    country was read before the counts began; that edge sent it all
    through the day is D4's record (T4 earlier than the day's start).

## File structure

**weforge-infra, part 2**

| File | What it holds |
| --- | --- |
| `os/guest/pages/statistics/Cargo.toml`, `Cargo.lock`, `package.nix` | The package, built as `audio-place` is |
| `os/guest/pages/statistics/src/main.rs` | The three modes and their arguments |
| `…/src/line.rs` | One line of Caddy's JSON to a plain `Line` |
| `…/src/admit.rs` | A `Line` to a `Row` or nothing: the spec's definitions and admission table |
| `…/src/store.rs` | The schema, its version, the upsert, the ceiling |
| `…/src/collect.rs` | The socket, the batches, the watchdog, the drop counts |
| `…/src/rules.rs` | The rules file and the classification |
| `…/src/count.rs` | The store's rows and the rules to `Counts`, as plain data |
| `…/src/public.rs` | `Counts` to the three files, and putting each in place |
| `…/src/begin.rs` | The beginning mode |
| `…/rules.toml` | The rules |
| `…/tests/fixture/` | The copy of the shared fixture |
| `os/guest/pages/statistics.nix` | The guest's side: the declaration, the units, Caddy's settings, the health conditions, the backup |
| `os/guest/pages/default.nix` | Imports it; gains nothing else |
| `os/checks.nix`, `flake.nix`, `tests/pages-caddy.nix` | The policy checks and two new flake checks |
| `tests/nixos/pages.nix`, `tests/nixos/guest-pages.nix`, `os/lib/tenants-test.nix` | The VM test and the renderer test `aeaaf70` carried |
| `docs/operations.md`, `AGENTS.md`, `docs/evidence/2026-12-wheel-statistics.md` | The documents |

**weforge-infra, part 3**

| File | What it holds |
| --- | --- |
| `tests/edge-country-header.nix` | The proof that the header carries the rewritten source |
| `os/lib/countries-map.nix` | The table, built from the country database |
| `os/lib/tenants.nix`, `os/lib/tenants-test.nix` | The grant's `countryNames`, the rendering, the policy hash |
| `os/host/metal-1/tenants.nix`, `tests/nixos/tenants.nix` | The pages grant names the site's four |
| `tests/nixos/pages.nix` | An edge node in front of the guest |

**escapewheel.org, parts 1 and 4**

| File | What it holds |
| --- | --- |
| `site/copy/colophon.md` | Part 1's one edit |
| `site/site.toml`, `tools/site/src/source.rs`, `check.rs`, `output.rs` | The setting `counts` and its checks |
| `site/copy/statistics.md` | The page's copy |
| `tools/site/src/render.rs`, `site/templates/page.html` | The page, its list, the navigation, the foot's link |
| `site/statistics.js`, `site/count.js` | The two scripts |
| `design/components/87-statistics.css`, `design/specimen/specimen.html` | The component and its specimen |
| `tools/frames/test-site.mjs`, `tools/frames/fixtures/counts/` | The browser tests and the fixture |
| `docs/adr/0026-…md`, `docs/adr/0012-…md`, `docs/adr/0020-…md`, `README.md`, `docs/site.md`, the bridges design | The records and the documents |

## Parts, in order

### Part 1: escapewheel.org, the colophon's sentence

Repository escapewheel.org, default branch `main`, rig `escapewheel.org`.
One task. Slung only once the operator has approved `COLOPHON`; until
then its words are a draft. It depends on no other part. The part is done
when its patch is merged; deploy step D1 publishes it. Before anything
else, the task reads this plan's Parameters and Global Constraints.

**Requirements**

1. The colophon's copy no longer holds the sentence that `COLOPHON` names,
   and holds nothing in its place.
2. `docs/site.md` records the removal beside its account of the colophon,
   with its date and its reason.

#### Task 1.1: the sentence leaves the colophon

**Covers:** 1, 2

**Files:**
- Modify: `site/copy/colophon.md`, `docs/site.md`

**Brief:**

`site/copy/colophon.md` ends with a paragraph of two sentences: "The text
is set in Source Serif 4 and IBM Plex Mono, both under the SIL Open Font
License and served from this site. The site loads nothing from another
host, sets no cookies, and runs no analytics." Remove the second sentence
whole and leave the first as the paragraph, rewrapped. Nothing replaces
it (the spec's "The public words"). No other file of the site holds the
sentence; `grep -rn 'runs no analytics' site tools` must then find
nothing.

In `docs/site.md`, under "The colophon", add one paragraph after the
section's last: that on the date of the operator's approval (read it from
the Mayor's sling note; write the date, not this instruction) the
colophon's sentence on other hosts, cookies, and analytics was removed
whole, with the reason: its last clause stops being true when the server
begins to count requests, its first two are a rule for builders that
ADR 0012 keeps, and the Statistics page says what is counted. Name the
spec by its path. The decision records are amended in part 4, with
ADR 0026.

Verify: `grep -rn 'runs no analytics' site tools` prints nothing;
`cargo test -p site` passes; `target/bin/site check` passes after
`sh tools/build-tool.sh site`; then
`flock /var/mnt/scratch/heavy-run.lock bin/check` ends with
`bin/check: everything passes`.

Commit: `Take the sentence on hosts, cookies, and analytics out of the colophon`.

- [ ] **Step 1: edit the two files.**
- [ ] **Step 2: run the Verify commands**; expected: each as stated.
- [ ] **Step 3: commit.**

### Part 2: weforge-infra, the server without the country

Repository weforge-infra, default branch `main`, rig `weforge-infra`.
One convoy over Tasks 2.1 to 2.9 in that order. It builds the program
(2.1 to 2.4), the guest (2.5 to 2.7), the VM test (2.8), and the
documents with the proof that only the pages guest changes (2.9). The
part is done when its patch is merged; deploy steps D2 and D3 follow, by
the deploy phase, and the beginning, at D4's end, uses its mode. Before
anything else, every task reads this plan's
Parameters, Global Constraints, What the plan's reading settled, and
Decisions, and the spec's sections its brief names. The kept logs under
`/var/log/caddy` on the live guest are not this part's to remove.

**Requirements**

1. A line of the access stream is admitted to a row or to nothing, by the
   spec's "What is counted" and "The store": the page grammar, the four
   forms, the statuses, the host rule, and each field of the admission
   table in its stated form.
2. The store is one SQLite database with the spec's grain and key, its
   repeating strings stored once, a schema version, and a ceiling; the
   collector reads the socket systemd holds, writes at most once, counts
   what it could not store, and prints nothing of a request.
3. The rules are one data file; the counting derives the public counts
   from the store, from the day the counts began, by them and writes the
   three files of the spec's contract, each put in place in one step, with
   the breakdowns released by `BREAKDOWNS`; before the beginning it writes
   no public file.
4. A beginning mode deletes, once, every row before a UTC day and every
   string no row then references, records the day, and leaves none of
   their bytes in the store's files; it refuses another day once begun, a
   day after today, and a store with no row of a country before the
   day.
5. No virtual host of the pages guest keeps an access log in a file and
   Caddy has no place to write one, while the files already kept stay;
   the stream carries the declared hosts' requests alone; nothing of a
   request reaches the journal; and the collector is never in a page's
   path.
6. The counts are served at `/counts/` under each declared host as the
   contract says, once they exist; the counting runs every five minutes;
   the health conditions and the backup hold the store.
7. The guest accepts the PROXY protocol on port 443 from edge's address
   alone, and reads a country only from the made-up range.
8. The VM test holds the spec's proofs for collection, the store, the
   beginning, the counting, the route, the backup, and the PROXY
   protocol's acceptance.
9. The documents describe it, and the change is shown to alter the pages
   guest alone.

#### Task 2.1: the package, a line, and its admission

**Covers:** 1

**Files:**
- Create: `os/guest/pages/statistics/Cargo.toml`, `Cargo.lock`,
  `package.nix`, `src/main.rs`, `src/line.rs`, `src/admit.rs`
- Modify: `flake.nix` (the check `pages-statistics`)

**Brief:**

Read the spec's "What is counted" and "The store" whole; the admission
table there is this task's specification, and its "How it is proven",
under Collection, names the cases.

Make the package as `os/guest/pages/audio-place/` is made: `package.nix`
with the same toolchain (`rust-bin.stable."1.98.0".minimal`),
`lib.fileset` over `Cargo.toml`, `Cargo.lock`, and `src` (a later task
adds `tests` and `rules.toml` to it when it makes them, since a fileset
of a missing path fails to evaluate), `doCheck = true`,
`meta.mainProgram = "pages-statistics"`.
Dependencies: `serde` with `derive`, `serde_json`, `toml`, and (from Task
2.2) `rusqlite` with `bundled`. Add the flake check `pages-statistics`
beside `audio-place` in `flake.nix`. `src/main.rs` in this task prints a
usage line and exits 2; the modes come in later tasks.

`src/line.rs` reads one line of Caddy's JSON access log into plain data
and nothing more. A line that is not JSON, or lacks a field, is `None`:

```rust
pub struct Line {
    pub ts: f64,              // "ts", seconds since the epoch
    pub status: u16,          // "status"
    pub method: String,       // request.method
    pub host: String,         // request.host, as sent
    pub uri: String,          // request.uri, as sent
    pub proto: String,        // request.proto, as "HTTP/2.0"
    pub remote_ip: String,    // request.remote_ip
    pub headers: std::collections::BTreeMap<String, Vec<String>>, // request.headers, names lowercased
}
pub fn read(line: &[u8]) -> Option<Line>;
```

`src/admit.rs` is pure:

```rust
pub struct Site { pub hosts: Vec<String>, pub audio: String, pub counts: String }
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Form { Page, Twin, File, Song }
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Description { pub user_agent: String, pub ch_ua: String, pub ch_mobile: String, pub ch_platform: String, pub signature_agent: String }
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Fetch { pub accept: String, pub site: String, pub mode: String, pub dest: String, pub user: String, pub purpose: String }
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Row {
    pub hour: i64,            // hours since the epoch, UTC, from ts
    pub host: String,         // the declared name, normalized
    pub path: String,         // the page's address, the fixed file, or the song
    pub form: Form,
    pub status: u16,          // 200, 206, or 304
    pub protocol: String,
    pub country: String,      // two capital letters, or empty
    pub language: String,
    pub description: Description,
    pub fetch: Fetch,
    pub referrer: String,     // a host, "." for the site itself, or empty
}
pub fn admit(line: &Line, site: &Site) -> Option<Row>;
```

The rules of `admit`, each from the spec:

- The host is `line.host` in lowercase, without a port and without a last
  dot; it must be one of `site.hosts`, else `None`.
- The path is `line.uri` up to its first `?`, read as sent, with no
  decoding. A path at or under `site.counts` or under `site.audio` is
  never a page's. A page is `^/([a-z0-9-]+/)*$`; the same followed by
  `index.html` is that page, form `Page`; followed by `index.md`, form
  `Twin`. The four fixed files `/feed.xml`, `/llms.txt`, `/sitemap.xml`,
  and `/robots.txt` are form `File`. `<audio>/<64 hex digits>.mp3` is form
  `Song`. Anything else is `None`.
- The method is `GET`, else `None`. The status is 200 or 304, and for a
  song 200 or 206, else `None`.
- Each field of the admission table, at its first value where a header is
  given twice, in its stated form or empty. The user agent's mark for a
  byte outside printable ASCII is `?`. The referrer is the host of the
  `Referer`, in lowercase; `.` where that host is one of `site.hosts`;
  empty where it has no host, or an address in a host's place. The
  language is the range of the highest weight, the first among equals, as
  its language and its region where given, never `*`, and empty for
  anything that is not two or three letters with an optional region of
  two letters or three digits. `From`, a cookie, and every other header
  are read by nothing.
- The country is read from `line.remote_ip` only where it is
  `198.18.<a>.<b>` or `::ffff:198.18.<a>.<b>` with `a` and `b` each the
  code of a capital letter (65 to 90); then it is those two letters. Any
  other address, `198.18.0.0` included, gives the empty country.

Tests, in `src/admit.rs` and `src/line.rs`, on plain data, one test for
each row of the admission table and each definition, with its boundary
values (library record, 3): a page, its `index.html`, and its twin are
one address in three forms; `/counts/index.md` is no page; an uppercase
letter, a dot, an encoded slash, and a path without its last slash are no
page; a `HEAD`, a 301, a 206 of a page, a 404, and an asset give `None`;
a song by 200 and by 206 is a `Song`, a 404 of a song is `None`; a host
that differs in case, in a port, or in a last dot is the declared host;
another host is `None`; a missing header and an empty one give equal
rows; each admitted field given a value outside its form (a mail address
as user agent stays as sent and cut at 512 bytes; an address as referrer;
a referrer with a path and a query keeps its host alone; a private-use
language tag; `Accept-Language: *`; a header sent twice) stores what the
table says; the hour is the hour of `ts`, and a `ts` one second before an
hour's turn and one second after are two hours; a made-up address in both
forms gives its country, `198.18.0.0` and a plain address give none.

Verify: `flock /var/mnt/scratch/heavy-run.lock tests/run --check pages-statistics rust-format`
passes.

Commit: `pages: admit a request's line to a row of the statistics' store`.

- [ ] **Step 1: write the tests**; expected: the package fails to build.
- [ ] **Step 2: write the package, `line.rs`, and `admit.rs`.**
- [ ] **Step 3: run Verify**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 2.2: the store and the collector

**Covers:** 2

**Files:**
- Create: `os/guest/pages/statistics/src/store.rs`, `src/collect.rs`,
  `tests/collect.rs`
- Modify: `os/guest/pages/statistics/src/main.rs`, `Cargo.toml`,
  `Cargo.lock`, `package.nix` (the fileset gains `tests`)

**Brief:**

Read the spec's "The store" and "Collection", and Decisions 4, 6, 7, and
17.

`src/store.rs` opens or makes the database with this schema, in WAL mode,
`synchronous = NORMAL`, a busy timeout of 5 seconds, `user_version = 1`,
and `max_page_count` set from the ceiling. A database whose
`user_version` is neither 0 (new) nor 1 is refused.

```sql
CREATE TABLE description (id INTEGER PRIMARY KEY, user_agent TEXT NOT NULL,
  ch_ua TEXT NOT NULL, ch_mobile TEXT NOT NULL, ch_platform TEXT NOT NULL,
  signature_agent TEXT NOT NULL,
  UNIQUE (user_agent, ch_ua, ch_mobile, ch_platform, signature_agent));
CREATE TABLE fetch (id INTEGER PRIMARY KEY, accept TEXT NOT NULL,
  site TEXT NOT NULL, mode TEXT NOT NULL, dest TEXT NOT NULL,
  user TEXT NOT NULL, purpose TEXT NOT NULL,
  UNIQUE (accept, site, mode, dest, user, purpose));
CREATE TABLE referrer (id INTEGER PRIMARY KEY, host TEXT NOT NULL UNIQUE);
CREATE TABLE path (id INTEGER PRIMARY KEY, path TEXT NOT NULL UNIQUE);
CREATE TABLE request (
  hour INTEGER NOT NULL, host TEXT NOT NULL,
  path INTEGER NOT NULL REFERENCES path(id),
  form TEXT NOT NULL CHECK (form IN ('page', 'twin', 'file', 'song')),
  status INTEGER NOT NULL, protocol TEXT NOT NULL,
  country TEXT NOT NULL, language TEXT NOT NULL,
  description INTEGER NOT NULL REFERENCES description(id),
  fetch INTEGER NOT NULL REFERENCES fetch(id),
  referrer INTEGER NOT NULL REFERENCES referrer(id),
  count INTEGER NOT NULL,
  PRIMARY KEY (hour, host, path, form, status, protocol, country, language,
               description, fetch, referrer)
) WITHOUT ROWID;
CREATE TABLE meta (key TEXT PRIMARY KEY, value TEXT NOT NULL) WITHOUT ROWID;
```

```rust
pub struct Store { /* a rusqlite connection */ }
impl Store {
    pub fn open(path: &Path, ceiling_bytes: u64) -> Result<Store, Error>;
    /// Adds each row's count to its key's, in one transaction.
    /// `Full` when SQLite refuses for the ceiling; the transaction is then rolled back.
    pub fn add(&mut self, rows: &[(Row, u64)]) -> Result<(), Error>;
    pub fn meta(&self, key: &str) -> Result<Option<String>, Error>;
}
```

`add` finds or makes each referenced string's row, then
`INSERT … ON CONFLICT DO UPDATE SET count = count + excluded.count`. The
table keeps no order of arrival and no column beside the key and the
count.

`src/collect.rs` is the mode `collect --config <file>`. The config is
TOML that the guest's module writes whole in Task 2.5: `site`, `hosts`,
`audio`, `counts`, `store`, `ceiling_bytes`, and `port`, which this mode
reads, and `rules`, `public`, `staging`, and `breakdowns`, which the
counting reads; each mode refuses a file that lacks a key it reads and
passes over the others. It takes the socket as descriptor 3
from systemd (`LISTEN_FDS=1`), or, given `--listen <address>`, binds one
itself, for the tests and for a person at a shell; with neither it refuses
to start, with a fixed message. It reads datagrams with a timeout of 10
seconds, admits each by
`line::read` and `admit::admit`, and writes what it has gathered: up to
256 rows or what one pass of the socket gives without waiting, in one
`add`. It tells systemd it is ready once, when the store is open and
before its first read (`READY=1`), and alive after each pass
(`WATCHDOG=1`), each a datagram to `NOTIFY_SOCKET`, by `std` alone. A row that
`add` refuses is dropped and counted, never retried, and never written to
a file or printed; Decision 7 gives the two counts and their one line.
Every message the program prints is fixed words and numbers.

Tests in `tests/collect.rs` run the binary as a child with `--listen` on
a loopback port the test chose, and send it datagrams: lines alike within
an hour become one row with their count; a line of another host leaves no
row; a line that is not JSON leaves no row and no byte of it in the
child's output; the child stopped and started again stores no line twice
(that a socket systemd holds loses none meanwhile is Task 2.8's to show);
with a ceiling of a few pages, rows stop being written, the store's
size stays at or under the ceiling, the `dropped:` line appears with a
rising `unwritten`, and it holds no byte of any line; a store with
`user_version = 2` is refused. Each test that searches output sends a
marker made for it in every header and in the query.

Verify: `flock /var/mnt/scratch/heavy-run.lock tests/run --check pages-statistics rust-format`
passes.

Commit: `pages: keep the statistics' rows in a store of their own, written from a socket`.

- [ ] **Step 1: write the tests**; expected: they fail to build.
- [ ] **Step 2: write `store.rs`, `collect.rs`, and the mode.**
- [ ] **Step 3: run Verify**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 2.3: the rules, the counting, and the public files

**Covers:** 3

**Files:**
- Create: `os/guest/pages/statistics/rules.toml`, `src/rules.rs`,
  `src/count.rs`, `src/public.rs`, `tests/fixture/pages.json`,
  `tests/fixture/site.json`, `tests/fixture/index.md`, `tests/count.rs`
- Modify: `os/guest/pages/statistics/src/main.rs`, `package.nix` (the
  fileset gains `rules.toml`, and the package installs it as
  `share/pages-statistics/rules.toml`)

**Brief:**

Read the spec's "The rules", "The counting", and "The contract" whole,
and Decisions 10, 11, and 12. The contract is the spec's; this task adds
no field.

**The fixture.** Copy the three files of
`tools/frames/fixtures/counts/` from escapewheel.org's checkout (the
directory beside the plan's `docs/`) to `tests/fixture/`, byte for byte.
A test holds each to its SHA-256 from Decision 12.

**The rules,** `rules.toml`, read by the counting each time it runs:

```toml
version = "2026-12-12.1"

[words]            # drafts W2 and W6, pending the operator
title = "Statistics"
credit = "IP geolocation by DB-IP"
credit_address = "https://db-ip.com"

[[kind]]           # in this order
name = "human"
reader = true
browser = true
# … agent (reader), crawler, preview, feed, tool, unknown

[[visitor]]        # ordered; the first that matches decides kind and name
kind = "agent"
name = "Claude-User"
product = ["Claude-User"]          # a whole product word of the user agent, any case
documentation = "https://support.claude.com/en/articles/8896518-does-anthropic-crawl-data-from-the-web-and-how-can-site-owners-block-the-crawler"

[[source]]         # ordered
kind = "search"
name = "Google"
hosts = ["google.com"]             # the host or any host under it
labels = ["google"]                # or: a host whose label before its public ending is this

[[device]]         # ordered; read for the kinds marked browser
name = "phone"
# …

languages = ["aa", "ab", "…"]      # the two-letter codes of ISO 639-1
```

A visitor's rule may hold `product` (whole product words, any of them),
`contains` (a substring, any case, for the general words), and `fetch`
conditions (`mode`, `dest`, and `purpose`, each a required value, with
the empty string meaning absent). The first rules, in this order, as the
spec's "The rules" orders them:

1. Agents: `Claude-User`, `ChatGPT-User`, `Perplexity-User`,
   `MistralAI-User`.
2. Crawlers by name: `ClaudeBot`, `Claude-SearchBot`, `GPTBot`,
   `OAI-SearchBot`, `Googlebot`, `bingbot`, `Applebot`, `PerplexityBot`,
   `CCBot`, `Amazonbot`, `DuckDuckBot`, `meta-externalagent`.
3. Previews: `facebookexternalhit`, `Twitterbot`, `Slackbot`,
   `Discordbot`, `TelegramBot`, `WhatsApp`, `LinkedInBot`.
4. Feed readers: `Feedly`, `Inoreader`, `NewsBlur`, `Miniflux`,
   `FreshRSS`, `NetNewsWire`, `Feedbin`.
5. Tools: `curl`, `Wget`, `python-requests`, `Go-http-client`,
   `HeadlessChrome`, `okhttp`, `axios`, `node-fetch`, `aiohttp`,
   `python-httpx`, `libwww-perl`.
6. Crawlers by the general words `bot`, `crawler`, and `spider`, by
   `contains`, with no vendor and so no documentation.
7. Browsers, kind `human`, each requiring `mode = "navigate"`,
   `dest = "document"`, and `purpose = ""`: `Edg` as Edge, `OPR` as
   Opera, `Firefox`, `Chrome`, and `Safari`, in that order, since one
   browser's user agent holds another's word.
8. Everything else: `unknown`, with the empty name. It needs no rule.

Each agent's and named crawler's rule gives the address of its vendor's
own page for that name. The pages, to be opened at the build and the
exact user agent string taken from each for the tests:
`https://support.claude.com/en/articles/8896518-does-anthropic-crawl-data-from-the-web-and-how-can-site-owners-block-the-crawler`,
`https://platform.openai.com/docs/bots`,
`https://docs.perplexity.ai/guides/bots`, `https://docs.mistral.ai/robots`,
`https://developers.google.com/search/docs/crawling-indexing/google-common-crawlers`,
`https://www.bing.com/webmasters/help/which-crawlers-does-bing-use-8c184ec0`,
`https://support.apple.com/en-us/119829`, `https://commoncrawl.org/ccbot`,
`https://developer.amazon.com/amazonbot`,
`https://duckduckgo.com/duckduckgo-help-pages/results/duckduckbot`, and
`https://developers.facebook.com/docs/sharing/webmasters/web-crawlers`.
Every name above keeps its rule whether or not its page can be opened
from the build. Where a page is opened, the test's request is the user
agent string that page gives, quoted. Where it cannot be, the test's
request is built from the product word alone, as
`Mozilla/5.0 (compatible; <name>/1.0; +<the documentation's address>)`,
and the test says that it is built and not quoted; no string is written
from memory as a vendor's. The closing note lists which were quoted and
which built. If no agent or no crawler at all can be quoted, stop with a
note for the Mayor. Sources: search engines (Google, Bing,
DuckDuckGo, Kagi, Brave, Ecosia, Startpage), AI assistants (ChatGPT at
`chatgpt.com`, Claude at `claude.ai`, Perplexity at `perplexity.ai`,
Gemini at `gemini.google.com` before Google, Copilot at
`copilot.microsoft.com`), and named sites (Hacker News at
`news.ycombinator.com`, Reddit, Bluesky at `bsky.app`, WeForge at
`weforge.build`), with the kinds `search`, `assistant`, and `site`.
Devices: `phone`, `tablet`, `desktop`, `other`, from the user agent's
platform words and `Sec-CH-UA-Mobile`. The languages are the entries with
a two-letter code in the pinned nixpkgs' ISO codes package
(`pkgs.isocodes`, its `iso_639-2.json`), written into the file once.

`src/rules.rs`:

```rust
pub struct Rules { /* parsed */ }
pub struct Visitor<'a> { pub kind: &'a str, pub name: &'a str }
impl Rules {
    pub fn read(text: &str) -> Result<Rules, String>;   // refuses a rule of an unknown kind, or an agent or named crawler without documentation
    pub fn visitor(&self, d: &Description, f: &Fetch) -> Visitor<'_>;
    pub fn source(&self, referrer: &str) -> (&str, &str);   // ("none",""), ("internal",""), (kind,name), ("other","")
    pub fn device(&self, d: &Description) -> &str;
    pub fn language(&self, admitted: &str) -> &str;     // the two-letter code where the list holds it, else ""
}
```

`src/count.rs` is pure over rows (library record, 3):

```rust
pub struct Counted { pub hour: i64, pub path: String, pub form: Form, pub status: u16,
    pub country: String, pub language: String, pub description: Description,
    pub fetch: Fetch, pub referrer: String, pub count: u64 }
pub struct Counts { /* the contract's two files, as data */ }
pub fn derive(rows: impl Iterator<Item = Counted>, rules: &Rules, as_of: i64, breakdowns: Breakdowns) -> Counts;
pub enum Breakdowns { Daily, EachRun }
```

A rotation is a row of form `Page` or `Twin`; `File` and `Song` rows make
no rotation and are in no public count. A witness is a rotation whose
kind the rules mark as a reader's. `since` is the first hour of any row,
or null. With `Daily` the breakdowns cover the rows before the day of
`as_of`, and `through` is the day before, or null where no row is older;
with `EachRun` they cover every row and `through` is the day of `as_of`.
`countries.since` is the first hour of a row with a country among the
rows the breakdowns cover, or null; so with `Daily` it stays null until
the first daily release after a country was read (revised 2026-12-12: an
hour within the day of `as_of` would release one request's timing before
the day's release, and the breakdowns hold the field). A
classification is computed once for each distinct description and fetch
together and kept for the run.

`src/public.rs` writes the two JSON files and the Markdown in Decision
11's forms and Decision 10's orders, each to the staging directory and
then renamed into the public directory, makes either directory where it
is missing, and removes from the public directory any name but the
three. A page's `kinds` are written in the rules' order, so they are an
ordered list of pairs in the program and not a sorted map. The mode `count --config <file>` opens
the store with `query_only` set, reads it in one read transaction, takes
`as_of` from the clock, and writes. It needs write access to the store's
directory all the same: a reader of a database in WAL mode writes the
`-shm` file beside it.

**Nothing public before the beginning** ([The counts'
beginning](#the-counts-beginning)). In the same read transaction the mode
reads the `meta` row `begun`, which Task 2.4's mode writes as a UTC day,
`YYYY-MM-DD`. Where it is absent, the mode writes no public file and
removes any of the three from the public directory, a missing file or
directory being no error. Where it is present,
the rows passed to `derive` are those of an hour at or after that day's
start (`WHERE hour >= ?`), so that a row of an earlier hour is in no
count, should one reach the store after the beginning. A value that is
not a real calendar day in that form is an error of the run, which then
writes no public file and leaves the stamp as it was. After each run that
ends well, written or dark, the mode replaces the stamp `counted`
(Decision 4), at the path of a config key this task adds, `stamp`, which
the counting alone reads, making its directory where it is missing; the health condition of Task 2.6 reads it. `derive` itself is unchanged: it
counts what it is given.

Tests. In `src/rules.rs`: each first kind by the request its vendor's
page gives; a browser's user agent that carries an agent's word is the
agent; a preview's name that holds `bot` is a preview; a navigation whose
`dest` is `iframe` is `unknown`; a prefetch and a prerender are
`unknown`; a browser's name with no fetch metadata is `unknown`; an empty
user agent is `unknown`; `www.google.de` is Google and
`gemini.google.com` is Gemini; a referrer of `.` is `internal`. In
`tests/count.rs`: the fixture's digests; `public::write` given the
fixture's two JSON files as data writes all three fixture files byte for
byte; an empty store that has begun gives files of zeros with `since`
null, `through` null, empty lists, and every kind and device at zero; a
store that has not begun, with rows in it, gives no public file, removes
a file of the three placed in the public directory beforehand, and
writes the stamp, and does so with no public directory at all; a
`begun` of `not-a-day` or `2026-02-30` fails the run, writes no public
file, and leaves the stamp's time as it was; a run of a begun store
replaces the stamp; a store begun on a day counts none of the rows of an
earlier hour written into it by hand after the beginning; with `Daily`,
a country read only within the day of `as_of` leaves `countries.since`
null; the sums the
contract states hold on a store of made-up rows that spans three days,
both forms, a file, and a song; with `Daily`, a row added in the day of
`as_of` moves the totals and leaves `breakdowns` byte for byte alike;
with `EachRun` it moves both; a language of a valid form that the list
lacks is counted under the empty language, and no string of a made-up
row but a page's address is in any of the three files; and a change of
the rules (a crawler's rule removed, so that its rows become `unknown`)
redraws the counts of rows already stored.

Verify: `flock /var/mnt/scratch/heavy-run.lock tests/run --check pages-statistics rust-format`
passes.

Commit: `pages: draw the public counts from the store by a file of rules`.

- [ ] **Step 1: copy the fixture and write the tests**; expected: fail.
- [ ] **Step 2: write `rules.toml`, `rules.rs`, `count.rs`, `public.rs`, and the mode.**
- [ ] **Step 3: run Verify**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 2.4: the beginning mode

**Covers:** 4

**Files:**
- Create: `os/guest/pages/statistics/src/begin.rs`, `tests/begin.rs`
- Modify: `os/guest/pages/statistics/src/main.rs`,
  `os/guest/pages/statistics/src/store.rs`

**Brief:**

Read [The counts' beginning](#the-counts-beginning) and Decisions 2 and
20. This task builds the mode; it is run once, by hand, at deploy step
D4's end. Nothing here touches a kept file.

The mode `begin --config <file> --day <YYYY-MM-DD>` reads the config's
`store` and `ceiling_bytes`, takes today's UTC day from the clock, and
opens the store as the collector does, the busy timeout set before any
other statement. `store.rs` gains the method that does the work,
`Store::begin(&mut self, day: Day, today: Day) -> Result<Begun, Error>`,
with `today` given so that the tests need no clock, and the mode is
argument handling and printing alone. A day that is not a real calendar
day in the form `YYYY-MM-DD` (`2026-02-30`, `2026-1-5`) is a usage error,
exit 2. In one transaction begun with `BEGIN IMMEDIATE`, so that the
write lock is taken first and waits on the busy timeout as any writer's
does, where a read lock upgraded later would fail at once:

1. Where the `meta` row `begun` holds another day, writes nothing and
   exits 3 with `refused: the counts have already begun`. Where it holds
   this day, it skips to the compaction below: a run that committed and
   then failed to compact is mended by running it again.
2. Where the day is after `today`, writes nothing and exits 3 with
   `refused: the day has not begun`.
3. Where no row of an hour before the day's start has a country, writes
   nothing and exits 3 with `refused: no country was read before the
   day`. This holds that edge was sending before the counts began.
4. Deletes every `request` row of an hour before the day's start; then
   every row of `description`, `fetch`, `referrer`, and `path` that no
   `request` row references; and inserts the `meta` row `begun` with the
   day.

**The compaction,** after the commit: `VACUUM`, then
`PRAGMA wal_checkpoint(TRUNCATE)`, whose result row
(`busy`, `log`, `checkpointed`) is read and the checkpoint tried again,
for up to 30 seconds, until `busy` is 0 and the `-wal` file is empty.
Only then does the mode print
`done: begun <day>, kept <n> requests, deleted <m> requests`, the counts
being of `request` rows, and exit 0. Where the compaction does not
finish, it prints `begun <day>; not compacted: run again` and exits 1;
the counts have begun, and a second run with the same day compacts. The
deploy step stops the counting's timer around the run, so that no
reader holds the checkpoint back. Every message is fixed words, numbers,
and the day the person gave. The collector may write while the mode
runs: its rows of the day are kept.

Tests in `tests/begin.rs`, on a store made in the test with rows written
by `Store::add`, with `today` given: rows of yesterday with and without a
country and rows of today; `begin` with today deletes yesterday's rows
and keeps today's, and a user agent, a referrer, and a path that only
yesterday's rows held are in neither the database file nor its `-wal`
file, read as bytes after the run; the `meta` row holds the day; a second
run with another day is refused and changes no row; a second run with
the same day compacts and changes no row; a day after `today` is
refused; a store whose rows before the day have no country is refused
and changed in nothing; a malformed or impossible day is a usage error;
with a second connection holding a read transaction open, the mode
waits, then compacts once it is closed, and with it held past 30 seconds
the mode reports `not compacted` and a later run finishes; with a second
connection writing rows of today meanwhile, every one of them is kept;
the output holds no string of any row.

Verify: `flock /var/mnt/scratch/heavy-run.lock tests/run --check pages-statistics rust-format`
passes.

Commit: `pages: begin the statistics' counts on a day, emptying the store of what came before`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write `begin.rs`, the store's method, and the mode.**
- [ ] **Step 3: run Verify**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 2.5: no file logs, the stream, and the collector's unit

**Covers:** 5

**Files:**
- Create: `os/guest/pages/statistics.nix`, `tests/pages-caddy.nix`
- Modify: `os/guest/pages/default.nix` (one import), `os/checks.nix`,
  `os/lib/tenants-test.nix`, `flake.nix`, `tests/nixos/guest-pages.nix`

**Brief:**

Read the spec's "Collection" and "What was verified"; read
`git show aeaaf70` in this repository, the commit this task takes up; and
readings 2, 3, and 4 and Decisions 3, 4, 8, and 9 above.

**From `aeaaf70`, everything but one rule.** Write, in
`os/guest/pages/statistics.nix` or `default.nix` as each belongs: every
virtual host's `logFormat` forced to null; Caddy's error log shaped as
that commit shapes it; `LogsDirectory` emptied and `/var/log` made
inaccessible to Caddy; git-pages' `LogFilterPatterns`; the policy check
`pages-keeps-no-visitor`; and the renderer test
`testHaproxyKeepsAndPassesNoAddress` in `os/lib/tenants-test.nix`. **Do
not write its tmpfiles rule `R /var/log/caddy`,** its policy line for
that rule, or the VM subtest's lines that plant and expect the removal:
the kept files stay until deploy step D3. The policy check instead holds
that no tmpfiles rule of the guest names `/var/log/caddy`. Do not
cherry-pick the commit; its message carries lines this repository's
commits no longer carry.

**The declaration.** Options under `weforge.pages.statistics`: `sites`
(an attribute set by short name, each with `hosts`, a list, and `path`,
default `/counts`), `ceilingBytes` (default 268435456), `breakdowns`
(an enumeration of `daily` and `each-run`, default `daily`), `port`
(default 3006), `receiveBufferBytes` (default 8388608), and `edge`
(edge's IPv4 from `config.weforge.render.list`, as `audio.from` reads
Babbie's; Task 2.7 uses it). Assertions: a site's
name and path have the forms audio's have; at most one site; a site's
path differs from that site's audio path. Declare
`sites.escapewheel.hosts` as the four names the audio declaration holds.
In `tests/nixos/guest-pages.nix` the fixture declares `site.example` and
`docs.weforge.page`, as it does for audio.

**The stream.** In the `https://` site: a `log` directive, with no
`hostnames`, whose output is `net udp/127.0.0.1:<port>` with no
`soft_start`, in JSON, with a `filter` that deletes `resp_headers`,
`request>tls`, `request>remote_port`, and `request>client_ip`; and a
`log_skip` for every request whose `Host` is none of the declared, by
Decision 9. Caddy's default log, the one `aeaaf70` shapes, gains
`output stdout`; Caddy's unit gains `StandardError = "null"`.

**The socket and the unit.** `pages-statistics.socket` with
`ListenDatagram=127.0.0.1:<port>` and `ReceiveBuffer` from the option,
wanted by `sockets.target`. `pages-statistics.service`: wanted by
`multi-user.target`, so that it runs from boot and not from the first
request; requiring and ordered after its socket; `Type=notify`; the mode
`collect` with the config file the module writes under `/etc`, holding
every key Task 2.2 names and the key `stamp` that Task 2.3 adds, Decision
4's paths among them and `rules` as
the package's installed `share/pages-statistics/rules.toml`; the account
`pages-statistics`; `StateDirectory=pages-statistics` at mode 0700;
`Restart=always` after 2 seconds; and Decision 4's watchdog, core,
memory, and processor settings. Its hardening is written out, not copied
from `pages-poll`, whose unit holds a capability and a view of
`/var/lib` that this one must not: no capability
(`CapabilityBoundingSet=` empty, no ambient set), `NoNewPrivileges`,
`ProtectSystem=strict`, `ProtectHome`, `PrivateTmp`, `PrivateDevices`,
the kernel, clock, hostname, and control-group protections, and
`RestrictAddressFamilies` of `AF_INET` and `AF_UNIX`; `/proc/net` stays
readable, for Decision 7. Caddy neither requires nor orders itself after
either unit. The package joins `environment.systemPackages`, so that
the beginning, at D4's end, finds the program, and so does the pinned
nixpkgs' `sqlite`, so that the deploy steps and the documented query
read the store on the live guest (Revised 2026-12-12: before the
beginning, the store is the only place collection shows).

**Checks.** Policy checks in `os/checks.nix`, in the style of
`pagesChecks`: `pages-statistics-stream` (the declaration, the socket,
the unit's wiring and settings, the package and `sqlite` among the
system's, Caddy's `StandardError`, no `soft_start`) and the amended
`pages-keeps-no-visitor`. A new flake check `pages-caddy-adapt`
(`tests/pages-caddy.nix`; the name `pages-caddy` is a policy check's
already): a `runCommand` that runs the pinned
`caddy adapt` over the real guest's generated Caddyfile and holds, with
`jq`, that no logger writes to a file; that the one access logger writes
to the socket and that the default log excludes it; that the `https://`
server's routes skip the log for an undeclared host; and that the
server's protocols are `h1` and `h2`.

Verify: `flock /var/mnt/scratch/heavy-run.lock tests/run --check guest-policy fixture-policy renderers pages-caddy-adapt`
passes. The VM test is Task 2.8's.

Commit: `pages: keep no access log in a file and send the declared site's requests to its collector`.

- [ ] **Step 1: write the policy checks and `tests/pages-caddy.nix`**; expected: fail.
- [ ] **Step 2: write the module.**
- [ ] **Step 3: run Verify**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 2.6: the counting's unit, the route, the health, and the backup

**Covers:** 6

**Files:**
- Modify: `os/guest/pages/statistics.nix`, `os/checks.nix`,
  `tests/pages-caddy.nix`

**Brief:**

Read the spec's "The contract" under "How they are served", "The store"
under the backup, and "What changes, by repository"; Decisions 4 and 5;
and readings 8, 9, and 10. Reading 10's exact lists are this task's to
lengthen: `pages-caddy`, `pages-health`, `pages-audio-route`, and
`pages-backup` in `os/checks.nix`.

**The counting.** `pages-statistics-count.service`, a oneshot of the mode
`count` as the same account, with Decision 4's memory and processor
settings, a start timeout of 2 minutes, ordered after the collector's
unit, with write access to `/var/lib/pages-counts` as one path and to the
store's directory (a reader in WAL mode writes beside the database), and
the same written-out hardening; and its timer, at boot plus one minute
and five minutes after each run. Directories by tmpfiles:
`/var/lib/pages-counts`, `site`, `site/<site>`, `staging/<site>`, and
`stamp/<site>`, the account's.

**The route,** for each site, ahead of the audio route and the label
route in the `https://` site, in the audio route's style. Under the
site's hosts, any path at or under the counts' path is the route's.
`GET` and `HEAD` of exactly `<path>/pages.json`, `<path>/site.json`, and
`<path>/index.md`, where the file exists in
`/var/lib/pages-counts/site/<site>`, are served from it. "Exactly" is
read on the address as sent: by reading 8 a path matcher alone would
serve `/counts%2Fpages.json`, so the route serves a file only where
`{http.request.orig_uri}`, up to its query, is one of the three, by an
`expression`, and everything else it took is the 404. They are served
with
`Cache-Control: max-age=60`, `X-Content-Type-Options: nosniff`, and the
type `application/json; charset=utf-8` or
`text/markdown; charset=utf-8`. Every other address under the path, the
bare path and the path with a slash included, is a 404 with
`Cache-Control: no-store`. Another method is a 405 with
`Allow: GET, HEAD`. Caddy's unit binds `/var/lib/pages-counts/site`
read-only.

**The health conditions,** fixed words, added to
`weforge.health.conditions`: the collector's unit is active; the
counting's stamp `counted` (Decision 4) exists and is younger than 30 minutes; the
store's file and its `-wal` file together are smaller than four fifths of
the ceiling. The second reads the stamp and not `pages.json`, since no
public file exists before the beginning, from D2 until D4's end (Revised
2026-12-12).

**The backup.** `weforge.backup.paths` gains
`/var/lib/pages-statistics`; `copies` gains the store as `sqlite`;
`services` gains the socket, the collector, and the counting's timer;
`stopped` gains the counting's service; `discard` gains
`/var/lib/pages-counts/site/<site>`, `staging/<site>`, and
`stamp/<site>`, the directories beneath the one Caddy binds and never
that one itself (reading 9), which the counting makes again. The stamp is
discarded so that, after a restore, the health condition fails until the
first counting has run (revised 2026-12-12). The pages guest's `weforge-backup-copies` unit
gets `TMPDIR=/var/tmp`, set here and not in the mixin.

**Checks.** Policy checks `pages-statistics-counting` (the units, the
timer, the directories, the conditions, the backup's declarations, the
copy unit's `TMPDIR`) and, in `tests/pages-caddy.nix`, that the adapted
configuration holds the counts' route for the declared hosts ahead of the
proxy to git-pages.

Verify: `flock /var/mnt/scratch/heavy-run.lock tests/run --check guest-policy fixture-policy pages-caddy-adapt`
passes.

Commit: `pages: count every five minutes, serve the counts, and back the store up`.

- [ ] **Step 1: write the checks**; expected: fail.
- [ ] **Step 2: write the units, the route, the conditions, and the backup's declarations.**
- [ ] **Step 3: run Verify**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 2.7: the PROXY protocol's acceptance

**Covers:** 7

**Files:**
- Modify: `os/guest/pages/statistics.nix`, `os/checks.nix`,
  `tests/pages-caddy.nix`

**Brief:**

Read the spec's "The country, at edge", step 1, and readings 1, 5, and 6
above.

In Caddy's global options, before the existing `servers` block, add a
block for port 443 alone that sets the listener wrappers
`proxy_protocol`, with `timeout 5s` and `allow <edge>/32`, then `tls`,
and repeats `protocols h1 h2` (reading 5). No `fallback_policy` is set:
the default leaves a connection from any other source as it is today
(reading 6). Ports 80 and 3005 keep no wrapper. While edge sends no
header nothing changes, which Task 2.8 holds.

Checks: the policy check `pages-statistics-proxy` (the global options
hold the block before the general one, with edge's address from the
grants), and in `tests/pages-caddy.nix` that the adapted server for port
443 holds the two wrappers in that order with that `allow` and timeout,
keeps `h1` and `h2`, and that no other server holds a wrapper.

Verify: `flock /var/mnt/scratch/heavy-run.lock tests/run --check guest-policy fixture-policy pages-caddy-adapt`
passes.

Commit: `pages: accept the PROXY protocol on 443 from edge alone`.

- [ ] **Step 1: write the checks**; expected: fail.
- [ ] **Step 2: add the block.**
- [ ] **Step 3: run Verify**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 2.8: the VM test

**Covers:** 8

**Files:**
- Modify: `tests/nixos/pages.nix`, `tests/nixos/guest-pages.nix`

**Brief:**

Read the spec's "How it is proven" for weforge-infra, whole: every proof
there under "Collection" and "The store and the counting" is a subtest
here, and of "The country" those that need no edge. Add them to
`tests/nixos/pages.nix`, after the subtests that leave `site.example`
and `docs.weforge.page` served, using its helpers. The seed machine
stands for a visitor, as it does in the song's subtests, and for edge:
the fixture sets `weforge.pages.statistics.edge` to the seed machine's
address, and `receiveBufferBytes` to 262144, so that a few dozen requests
overfill the socket (the policy check holds the real value). The pages
machine's disk is raised (`virtualisation.diskSize`) to hold subtest 10's
store with room under the guest's 90 percent condition. The existing
subtest that lists `/var/lib` inside Caddy's namespace gains
`pages-counts` (reading 10). Each subtest that searches for a string sends a marker made for
it, and searches while the failure lasts as well as after it. A helper
reads the store with `sqlite3 -readonly`, and a helper writes into it
with `sqlite3`, each as the account `pages-statistics` by `runuser`, so
that no side file of the store is ever made by root, which the
collector and the counting could then not open; a helper sends a request with
markers in every header the admission table names, in `From`, in a
cookie, and in the query.

Subtests, each named for what it holds:

1. **A visitor leaves no identifier on the guest,** `aeaaf70`'s subtest
   without its planted file: a served page, a failed request answered
   with a 502 (git-pages stopped), on a declared host and on an
   undeclared one, leave no marker in the whole journal, any unit's, nor
   under `/var/log` or `/var/lib` outside the store; the store holds
   markers only where the admission table admits them (the user agent as
   sent, the referrer's host). `/var/log/caddy`, planted before the
   test's first request, is still there at its end with its bytes.
2. **Rows.** A page, its `index.html`, and its twin are one address in
   two forms; the counts' own Markdown, a `HEAD`, a redirect, a ranged
   request of a page, a missing address, an asset, and a counts file
   leave no row; a placed song asked for whole and in part leaves rows of
   form `song`; a missing song none; a request to an undeclared host
   leaves nothing in the store or the journal; requests alike are one row
   with their count. A request whose `Host` is a declared name in capital
   letters, with `:443`, or with a last dot, sent through Caddy, is
   handled as the definitions say: where it is answered with the page it
   makes a row under the declared name, and where git-pages refuses it,
   none. This holds the `log_skip`'s expression, which no unit test
   reaches.
3. **Nothing of a request in the journal,** in each of four states: a
   request whose headers hold 80 KiB of marker, more than a datagram's
   65,507 bytes, which also leaves no row; the socket and the collector
   both stopped, so that the port is closed; the collector in a restart
   loop (its store's directory made unreadable, then mended); and the
   collector stopped alone with its socket up, where the next request
   starts it again, which the subtest also shows.
4. **Never in a page's path.** With the collector frozen by `SIGSTOP`,
   200 requests that each carry 16 KiB of harmless headers, which
   overfill the fixture's socket several times, are each answered within
   twice the median time measured with the collector running; the same
   holds with the socket and the collector both stopped, and in a restart
   loop; Caddy restarts and serves with both stopped. After `SIGCONT` the
   `dropped:` line shows a risen `kernel` count and holds no marker.
5. **At most once.** No line is stored twice across the collector's
   restart, and none sent while it was down and its socket up is lost
   short of the buffer: the sum of counts equals the requests sent.
6. **No core.** The collector, frozen until its watchdog ends it, leaves
   no core file and no core entry in the journal, and is started again.
7. **The beginning, the counting, and the route.** First, before the
   beginning: a counting run ends well, writes the stamp, and writes no
   public file; each of the three files under both declared hosts is a
   404 with `no-store`; and the guest's health check passes. The stamp
   set back by 31 minutes fails the health check, and the next counting
   run mends it. Then the beginning, by the mode as D4 runs it (the
   counting's timer stopped, `env TMPDIR=/var/tmp` after `runuser`): the
   subtest reads today's UTC day from the guest's clock and at once sends
   a fresh set of requests, whose rows are the ones it holds to, so that
   the subtest does not rest on the earlier subtests' day; with no row of
   a country in the store the mode is refused; made-up rows of the hours
   before today's start, one with a country and one with a marker as its
   user agent, are written; a day after today is refused; today is taken,
   and afterwards the earlier hours' rows are gone, the marker is in
   neither the store's file nor its `-wal`, the fresh rows are there, a
   run with another day is refused, and a run with the same day compacts
   and changes nothing. Then, after a counting run, the three files
   are served under both declared hosts with their types, `nosniff`, and
   `max-age=60`, hold the contract's opening fields, and their sums hold;
   the fresh requests' pages have the counts the subtest sent; for the
   bare path, the path with a slash, an unknown name,
   `/counts%2Fpages.json`, `/counts/%2e%2e/counts/pages.json`, and a
   staging file's name, the answer is a 404 with `no-store`; another
   method is a 405 naming `GET` and `HEAD`; no answer sets a cookie; an
   undeclared host's `/counts/pages.json` goes to git-pages as before; no
   string of a marker but a page's address is in any public file.
8. **The backup.** A backup made while requests arrive, restored by the
   restore's own commands after further requests changed the counts,
   brings back the backed-up totals at the first counting, with no `-wal`
   or `-shm` file left from before and no public file older than the
   restore; the counts are then served, through the bind Caddy held all
   along; and collection goes on.
9. **The PROXY protocol.** A connection from the seed machine (the
   fixture's edge) that sends a version 2 header with the source
   `198.18.68.69` and port 0, then TLS, then a request for a page, makes
   a row with the country `DE`; one with `198.18.0.0` makes a row with
   none; a connection from the guest itself with a header is not
   trusted and makes a row with none; a connection with no header, as
   every earlier subtest makes, is served as before; the redirect on
   port 80 and the issue of a certificate on demand for a new declared
   name still work. The header is sent by a few lines of Python in the
   test (the 12-byte signature, `0x21`, `0x11`, the length, the two
   addresses, the two ports), wrapped by `ssl` after it.
10. **The ceiling,** last, since it fills the disk. Made-up rows are
    written into the store by the writing helper, which the collector's
    ceiling does not bind, at hours of the beginning's day, so that the
    counting reads them; its vacuum runs with `TMPDIR=/var/tmp`. Past four fifths of the ceiling the warning's
    condition fails. At the ceiling the collector's rows stop being
    written, the `dropped:` line's `unwritten` rises, and the store's
    size holds; neither prints a marker. On that store, at its real
    ceiling of 256 MiB, a counting run ends within 60 seconds and within
    its memory ceiling while a page is still answered within twice its
    median time. The made-up rows are then deleted and the store
    vacuumed, so that the conditions hold again.

The health conditions' subtest at the test's end holds the three new
conditions with every unit up.

Verify: `flock /var/mnt/scratch/heavy-run.lock tests/run --check pages`
passes, and with it `guest-policy fixture-policy pages-caddy-adapt pages-statistics`.
This is the part's one run of the VM test unless a later task or a rebase
changes the guest.

Commit: `pages: hold the statistics' collection, counting, and route on a virtual machine`.

- [ ] **Step 1: write the subtests.**
- [ ] **Step 2: run Verify**; expected: pass. A failure that shows the
  guest wrong is mended in the module, with its policy check.
- [ ] **Step 3: commit.**

#### Task 2.9: the documents, and only the pages guest changes

**Covers:** 9

**Files:**
- Create: `docs/evidence/2026-12-wheel-statistics.md`
- Modify: `docs/operations.md`, `AGENTS.md`

**Brief:**

**The documents.** In `docs/operations.md`, under WeForge Pages, a
section "A site's statistics": what is declared and where; what is
counted and kept, by reference to the spec (name it by its path in
escapewheel.org and its repository, for the contract); the units and
where to read them; the three files and their route; the rules file, and
that a change of rules is a deploy of the guest; the query that lists the
commonest descriptions and referrers no rule names, to be read on the
guest as the account `pages-statistics` with `sqlite3 -readonly`, and
never published; the ceiling and what happens at it; the
backup and a restore's steps, and that once the counts have begun only a
backup that holds the `meta` row `begun` is restored: one made before the
beginning brings back a store that has not begun, and the beginning
cannot be run on it again for that day; the beginning mode, its command
as D4 runs it, that
nothing is public before it, and the operator's decision of 2026-12-12,
with its date and reason, that the public counts begin at zero once the
country is read; that the kept logs seed nothing, by the same decision,
and are removed by deploy step D3 alone; that, once the counts have
begun, edge is rolled back only after the collector's socket and unit
are stopped on the pages guest, so that no row without a country enters
the store, and that collection resumes only when edge sends again; and
the operator's decision of
2026-12-02, with its date, that no Pages site keeps an identifier of a
visitor, with what holds it. In
`AGENTS.md`, under "Where the work stands", a paragraph for this change
in the manner of the song-hosting paragraph, saying that its deploy has
not run. Start `docs/evidence/2026-12-wheel-statistics.md` with the
proof below; the deploy steps add to it.

**The proof.** Rebase on `rad/main`; if the rebase changed the guest,
run `tests/run --check guest-policy fixture-policy pages` once more.
Then, as the song-hosting plan's Task 1.11 did (read it in
`docs/superpowers/plans/2026-12-02-song-hosting.md`, Steps 2 to 5, for
the two scripts, and adapt their paths to this convoy's worktree and
`/var/mnt/scratch/wheel-statistics/`): list each guest's system
derivation at the branch's head and at the merge base, and read the
host's dry activation. Expected: the comparison names `pages` alone; the
dry activation stops or restarts `microvm@pages.service` and that
guest's own units alone, and no line that stops or restarts names
`babbie`, `edge`, `gazette`, `seed`, `releases`, or `custodian`. Any
other result stops the task for the Mayor, with the two lists. Write the
two lists and the dry activation's lines in the evidence file.

Verify: the evidence file holds the comparison, naming `pages` alone,
and the dry activation's lines as expected;
`flock /var/mnt/scratch/heavy-run.lock tests/run --quick` passes.

Commit: `docs: describe a site's statistics and record that only pages changes`.

- [ ] **Step 1: write the documents.**
- [ ] **Step 2: rebase, and run the proof's two halves.**
- [ ] **Step 3: run Verify**; expected: pass.
- [ ] **Step 4: commit.**

### Part 3: weforge-infra, the country at edge

Repository weforge-infra, default branch `main`, rig `weforge-infra`.
One convoy over Tasks 3.1 to 3.5 in that order, slung once part 2 is
merged. Its first task is the one point the design rests on that no run
has yet shown; if it fails, the part stops there. The part is done when
its patch is merged; deploy step D4 follows. Before anything else, every
task reads this plan's Parameters, Global Constraints, What the plan's
reading settled, and Decisions, and the spec's "The country, at edge".

**Requirements**

1. A run shows that the PROXY version 2 header HAProxy sends carries the
   rewritten source address and port zero, for an IPv4 client and for an
   IPv6 one.
2. A table built in Nix from the pinned country database gives, for each
   network, the made-up address that spells its country.
3. A grant may name the TLS names whose connections carry a country;
   edge's configuration sends those names' connections to a backend of
   their own that rewrites the source by the table and sends the PROXY
   protocol, and every other connection goes on as before; the names are
   validated and are part of the policy hash; pages names the site's
   four.
4. A VM test with edge in front of the pages guest holds the spec's
   proofs for the country, and edge's memory with the table loaded stays
   within its bound.
5. The documents describe it, and the change is shown to restart edge
   alone among the guests.

#### Task 3.1: the header carries the rewritten source

**Covers:** 1

**Files:**
- Create: `tests/edge-country-header.nix`, `tests/edge-country-header.py`
- Modify: `flake.nix`

**Brief:**

This is the design's one unproven point, and it comes first. Reading 1
above says, from HAProxy's source, that it will hold; this task shows it
by a run. A flake check `edge-country-header`, a `runCommand` in the Nix
sandbox with the pinned `haproxy` and `python3`, no VM:

- A map file of two lines: `127.0.0.0/8 198.18.68.69` and
  `::1/128 198.18.70.82`.
- An HAProxy configuration with one TCP frontend bound as edge's is,
  `bind :::<port> v4v6`, so that an IPv4 client arrives as it does in
  production, and one backend holding exactly the three lines the
  renderer will write in Task 3.3:

  ```text
  tcp-request content set-src src,map_ip_ip(<map>,198.18.0.0)
  tcp-request content set-src-port int(0)
  server tenant 127.0.0.1:<port> send-proxy-v2
  ```

- The Python script listens on that port, connects once over IPv4 and
  once over IPv6 through HAProxy, and reads what arrives on each: the
  12-byte signature; the version and command byte `0x21`; the family; and
  the source address and port. It fails unless, for the IPv4 client, the
  source is `198.18.68.69` (in the IPv4 form, or as `::ffff:198.18.68.69`
  in the IPv6 form) with port 0, and for the IPv6 client `198.18.70.82`
  likewise; and unless a client from an address the map lacks gives
  `198.18.0.0`: the map's first line is narrowed to `127.0.0.1/32` and
  the client binds its own source to `127.0.0.2` before it connects,
  since a connection to `127.0.0.2` otherwise leaves from `127.0.0.1`.
  Each client binds its source explicitly. The script prints which family
  each header had, since Task 3.4 and the collector's two forms rest on
  it.

**If the check fails for the source address,** the part stops. Write the
check's output in a note on the task's bead, and mail the liaison, as the
operator's envoy, with `gc mail send liaison --notify`: the subject
`wheel-statistics: the PROXY header does not carry the rewritten source`,
and in the body what the run printed and that the country's design rests
on it. Build nothing further of this part. A failure of form alone (the
port, the family) is the task's to mend in the three lines, which Task
3.3 then writes as mended.

Verify: `flock /var/mnt/scratch/heavy-run.lock tests/run --check edge-country-header`
passes, and its log names the family of each header.

Commit: `edge: show that the PROXY header carries a rewritten source`.

- [ ] **Step 1: write the check and the script.**
- [ ] **Step 2: run Verify**; expected: pass. On a failure for the source
  address, stop as the brief says.
- [ ] **Step 3: commit.**

#### Task 3.2: the table

**Covers:** 2

**Files:**
- Create: `os/lib/countries-map.nix`, `tests/countries-map.nix`
- Modify: `flake.nix`

**Brief:**

`os/lib/countries-map.nix` is a derivation that reads the pinned
nixpkgs' `dbip-country-lite` database (its `.mmdb` file) with
`python3Packages.maxminddb`, walks every network, and writes one line
for each network whose record names a country of two capital letters:
`<network> 198.18.<a>.<b>`, with `a` and `b` the codes of the two
letters. Adjacent networks of one country need no merging: the database's
tree already holds them merged. Its output is one file, sorted, for
HAProxy's `map_ip_ip`.

The check `countries-map`: every line has that form; the file holds more
than 100,000 lines and both families; for twenty addresses fixed in the
check, half of each family, the longest matching network in the file
spells the country the database itself gives for that address, read
through the library; and the pinned `haproxy -c` accepts a configuration
that loads the file. The check prints the file's line count and size,
which Task 3.4's bound reads.

Verify: `flock /var/mnt/scratch/heavy-run.lock tests/run --check countries-map`
passes.

Commit: `edge: build the table of networks and the addresses that spell their countries`.

- [ ] **Step 1: write the check**; expected: fail.
- [ ] **Step 2: write the derivation.**
- [ ] **Step 3: run Verify**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 3.3: the grant and edge's configuration

**Covers:** 3

**Files:**
- Modify: `os/lib/tenants.nix`, `os/lib/tenants-test.nix`,
  `os/host/metal-1/tenants.nix`, `tests/nixos/tenants.nix`,
  `os/checks.nix`

**Brief:**

Read `os/lib/tenants.nix` whole, its `haproxyConfig` and `policyHash`
above all, and the spec's "The country, at edge", step 2.

**The grant.** A tenant's grant may hold `countryNames`, a list of TLS
names, default empty. Validation, with the grants' other validations: a
tenant with `countryNames` has `names` or `fallback`; each name is a
lowercase host name; no name is declared by another tenant, as a name or
a country name; a name inside the host's zone is one of the tenant's own
`names`. The pages grant in `os/host/metal-1/tenants.nix` names the
site's four; the test grants in `tests/nixos/tenants.nix` name
`site.example` alone for pages, so that `docs.weforge.page` stays a
Pages name that carries no country. The field is read inside
`os/lib/tenants.nix` for the rendering and the hash and is **not** added
to the entries of the exported list (`testListFields` holds their exact
fields, reading 10): every guest reads that list, Babbie among them, and
a new field there could change another guest's system.

**The rendering.** For each tenant with country names: a backend
`<tenant>_country_tls`, in TCP mode, with Task 3.1's three lines, the map
being the store path of `os/lib/countries-map.nix`'s output; and in the
TLS frontend a `use_backend` for those names, before every other
`use_backend`. Where the tenant is not the fallback, its country names
also join the names the frontend accepts. Nothing changes for port 80,
for another name of the same tenant, or for another tenant. The comment
above `haproxyConfig`, which says that no PROXY protocol is added, is
rewritten to say what is now true: nothing is logged for a connection,
and a visitor's address is passed to no tenant; for the names a grant
lists, the tenant receives an address that spells the country.

**The policy hash** takes `countryNames` for a tenant that has any, as
`fallback` is taken.

**One list of names** (added 2026-12-12). A policy check in
`os/checks.nix`, `pages-country-names`, holds that the pages grant's
`countryNames` on metal-1 are exactly the hosts of every site the real
pages guest declares under `weforge.pages.statistics.sites`: a host
missing from the grant would be counted, and published after the
beginning, without a country.

**Tests,** in `os/lib/tenants-test.nix`: the validation's refusals, each;
the rendered backend and the order of the `use_backend` lines, exactly;
that a tenant without country names renders as before, byte for byte;
that the hash changes when a country name is added. The test
`testHaproxyKeepsAndPassesNoAddress` from part 2 becomes
`testHaproxyKeepsNoAddressAndPassesOnlyACountry`: still no log, capture,
or forwarding header; `send-proxy-v2` only on a `_country_tls` backend's
server line; and each such backend holds the `set-src` and `set-src-port`
lines before it. The `renderers` check's `haproxy -c` covers the new
configuration with the real map.

Verify: `flock /var/mnt/scratch/heavy-run.lock tests/run --check renderers guest-policy fixture-policy edge-country-header`
passes.

Commit: `edge: send a country, and no address, for the names a grant lists`.

- [ ] **Step 1: write the renderer tests**; expected: fail.
- [ ] **Step 2: write the grant's field, its validation, the rendering, and the hash.**
- [ ] **Step 3: run Verify**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 3.4: the VM test, with edge in front of the guest

**Covers:** 4

**Files:**
- Modify: `tests/nixos/pages.nix`, `tests/nixos/guest-pages.nix`

**Brief:**

Read the spec's "How it is proven", under "The country". Add to
`tests/nixos/pages.nix` a third machine, `edge`: the real edge guest
module with the test grants' rendering, its HAProxy configuration as
generated and unchanged.

**The setup, each point of which a first attempt is likely to miss:**

- The edge module brings its own sops file; the machine needs a fixture
  that overrides it, as `tests/nixos/guest-pages.nix` does for pages.
- So that the generated server lines and Caddy's `allow` hold as written,
  each machine has its address from the test grants as a further address
  on the test's network, with a prefix that puts the three on one link:
  edge's, pages', and the seed's, which is a named tenant. The fixture no
  longer overrides `weforge.pages.statistics.edge`.
- The test's network is given IPv6 addresses explicitly where the test
  driver gives none.
- Part 2's subtest 9 then sends its hand-made headers from the edge
  machine.
- The seed machine is the visitor, through edge, by resolving the
  declared names to edge. For a listed address, the visitor takes as
  further addresses one IPv4 and one IPv6 address of those fixed in Task
  3.2's check, and edge has a route back to each through the visitor;
  reverse-path filtering is relaxed where it would drop the answer.

Subtests:

1. **The address stops at edge.** A page of `site.example` fetched by
   the visitor through edge, over IPv4 and over IPv6, is served; the
   visitor's addresses are nowhere on the pages guest: not in the journal
   of any unit, not in the store, not in any file under `/var` or
   `/run`; and the row's client reads as the made-up range.
2. **A known network reads its country,** and an unlisted one reads as
   not known. From the visitor's own test addresses, unlisted, a row has
   the empty country. From its listed IPv4 address and from its listed
   IPv6 address, the row's country is the one the database gives for
   each.
3. **Others carry no header.** Caddy takes a connection from edge with a
   header or without one, so an answer alone shows nothing. From the
   visitor's listed address, a page of `docs.weforge.page`, a declared
   host that is no country name, makes a row with the empty country,
   where the same request for `site.example` makes one with the country:
   so edge sent no header for it. The seed's own name, a named tenant
   with no wrapper, answers through edge, which it could not if a header
   came before its TLS. `pages.weforge.build` through edge answers and
   makes no row.
4. **Trust.** Part 2's subtest 9 holds from the edge machine; a made-up
   address sent by the visitor directly to the guest, with a header,
   gives no country; the guest's direct probe without a header is served.
5. **The order and its reverse.** With the pages guest as part 2 left it
   and edge as before this part (HAProxy restarted with the rendering
   without country names), every site is served and rows have no
   country; with edge sending, they have one; back again, every site is
   still served.
6. **edge's memory.** With the real table loaded, HAProxy's memory
   (`MemoryCurrent` of its unit, after the visitor's requests) is under
   300 MiB, so that a reload's two processes fit in edge's 1 GiB. A
   reading over the bound stops the task for the Mayor, with the number
   and the table's size from Task 3.2.

Verify: `flock /var/mnt/scratch/heavy-run.lock tests/run --check pages renderers`
passes.

Commit: `pages: hold the country's path from edge to the store on virtual machines`.

- [ ] **Step 1: add the machine and the subtests.**
- [ ] **Step 2: run Verify**; expected: pass.
- [ ] **Step 3: commit.**

#### Task 3.5: the documents, and only edge restarts

**Covers:** 5

**Files:**
- Modify: `docs/operations.md`, `AGENTS.md`,
  `docs/evidence/2026-12-wheel-statistics.md`

**Brief:**

In `docs/operations.md`: in the account of edge, that a grant's
`countryNames` are sent with a made-up source in the PROXY protocol and
what that address is, that no visitor's address leaves edge, that the
table comes from the pinned country database and ages with it, and the
credit its license asks for where its data is shown; in "A site's
statistics", that the country begins with this change's deploy, and
that the public counts begin on the first UTC day after it, by the
beginning mode that deploy step D4 runs at its end. In `AGENTS.md`, the
paragraph part 2 wrote says that the country's step is merged and not
deployed, and that the counts have not begun.

The proof, as Task 2.9's, from this convoy's worktree. Expected: the
comparison names `edge` alone among the guests' systems; the host's dry
activation stops or restarts `microvm@edge.service` and that guest's own
units alone; `nftables.service` is in no line that stops or restarts;
and no such line names `babbie`, `pages`, `gazette`, `seed`, `releases`,
or `custodian`. Any other result stops the task for the Mayor. Add the
lists and lines to the evidence file.

Verify: the evidence file holds the comparison and the dry activation's
lines as expected;
`flock /var/mnt/scratch/heavy-run.lock tests/run --quick` passes.

Commit: `docs: describe the country's path and record that only edge restarts`.

- [ ] **Step 1: write the documents.**
- [ ] **Step 2: rebase on `rad/main`, and run the proof.**
- [ ] **Step 3: run Verify**; expected: pass.
- [ ] **Step 4: commit.**

### Part 4: escapewheel.org, the site

Repository escapewheel.org, default branch `main`, rig `escapewheel.org`.
One convoy over Tasks 4.1 to 4.5 in that order, slung beside part 2 and
built against the shared fixture in `tools/frames/fixtures/counts/`,
which this plan's commit holds. **Its patch is merged only at gate G2,**
once the counts have begun: the convoy is slung with publishing off, and
the Mayor publishes its patch then, rebased on `main`. Every public word it sets is a draft by the Parameters table; a
word the operator has changed by the build is taken from the Mayor's
sling note. Before anything else, every task reads this plan's
Parameters, Global Constraints, What the plan's reading settled, and
Decisions, and the spec's "The site", "The contract", and "The public
words".

**Requirements**

1. The site's settings name the counts' path; the render writes nothing
   under it, the checks refuse a colliding value, and a link under it is
   the host's to serve.
2. The Statistics page is rendered at `/statistics/` with its copy, its
   places, its list of every page with a foot, its twin, and its lines in
   `llms.txt`, the sitemap, and the search index.
3. The header holds Statistics as its third link and the footer repeats
   it; every page with a foot but the page for a missing address holds in
   its foot a link to its own row.
4. Two scripts of the site's own set the numbers from the counts' files,
   and say nothing of the page they run on; the browser tests hold the
   spec's proofs against the fixture.
5. The records and the documents are written.

#### Task 4.1: the setting and what it guards

**Covers:** 1

**Files:**
- Modify: `site/site.toml`, `tools/site/src/source.rs`,
  `tools/site/src/check.rs`, `tools/site/src/output.rs`,
  `tools/site/src/render.rs`, `tools/site/src/song.rs`,
  `tools/site/tests/check.rs`, `tools/site/tests/render.rs`
- Create: `tools/site/tests/counts_fixture.rs`

**Brief:**

`site/site.toml` gains, after `audio`, with a comment in the file's
manner (the counts are served by the host at this path, the site writes
nothing under it, and
`docs/superpowers/specs/2026-12-12-wheel-statistics-design.md` gives the
contract):

```toml
counts = "/counts"
```

`Settings` (`tools/site/src/source.rs`, the struct with
`deny_unknown_fields`) gains `pub counts: String`; the two inline
settings in tests (`render.rs`'s `fn settings()` and `song.rs`'s) gain
the key. In `check.rs`, `audio_path` becomes a check both settings share
(a path under the origin, of the same form), and `check` refuses a
`counts` that fails it or equals `audio` or lies under it, or over it,
with the message
`site/site.toml: counts is a path under the site's origin, as /counts, which the site writes nothing under and which is not the audio path`.
`WRITTEN_FIRST` gains `statistics` (Task 4.2 writes it; the list is what
a setting may not begin with). In `render.rs`, beside the guard that the
render writes nothing under the audio path, the same guard for the
counts' path. In `output.rs`, `check` takes the hosted paths as a slice
in place of `audio: &str`, and `hosted` holds for either; the caller
passes both.

Tests: in `tools/site/tests/check.rs`, beside
`the_audio_setting_is_a_path_the_site_writes_nothing_under`,
`the_counts_setting_is_a_path_the_site_writes_nothing_under` (bad
forms, `statistics`, a written name, the audio path itself, a path under
it); in `tools/site/tests/render.rs`,
`the_render_writes_nothing_under_the_counts_path`; in `output.rs`,
`the_output_check_leaves_the_counts_path_to_the_host` beside the audio
test. `tools/site/tests/counts_fixture.rs` holds the three fixture files
under `tools/frames/fixtures/counts/` to Decision 12's digests and their
JSON to the contract's sums.

Verify: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
and `cargo test -p site` pass.

Commit: `Name the counts' path in the site's settings and leave it to the host`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: add the setting, its checks, and the guard.**
- [ ] **Step 3: run Verify**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 4.2: the Statistics page

**Covers:** 2

**Files:**
- Create: `site/copy/statistics.md`,
  `design/components/87-statistics.css`
- Modify: `tools/site/src/render.rs`, `tools/site/src/check.rs`,
  `design/specimen/specimen.html`, `tools/site/tests/render.rs`,
  `tools/site/tests/check.rs`

**Brief:**

Read the spec's "The site" and "The public words", and Decisions 15 and
16. In `tools/site/src/render.rs`, read how `/philosophy/` is made (its
constant, its `emit` block in `render()`, `twin::page`), how
`Frame.twins`, `fn sitemap`, and `twin::llms` list a page, and
`tools/site/tests/render.rs`'s `approaches_has_a_twin_and_is_listed`,
the model for this page's test.

**The copy,** `site/copy/statistics.md`: the four paragraphs of the
spec's "The public words", as given (draft `W4`), and after them, as a
fifth paragraph, the one sentence of draft `W10`, which says that the
breakdowns cover whole days through yesterday. The page shows no date
anywhere else: no `as_of`, `since`, or `through` is set into it, by the
operator's decision of 2026-12-12 08:11Z. `check.rs`'s list of
copy pages gains `("statistics", "Statistics")`, so the copy sets no
title of its own; `site check` reads it for the voice with every other
copy file.

**The words,** one constant so that an answer changes one place:

```rust
/// The Statistics page's address.
const STATISTICS: &str = "/statistics/";
/// Its words. Drafts until the operator approves them.
struct StatisticsWords {
    label: &'static str, title: &'static str, foot: &'static str,
    description: &'static str, listed: &'static str, counts_listed: &'static str,
    rotations: &'static str, witnesses: &'static str, by_day: &'static str,
    pages: &'static str, visitors: &'static str, sources: &'static str,
    countries: &'static str, languages: &'static str, devices: &'static str,
    none_yet: &'static str, as_text: &'static str, not_known: &'static str,
    face: &'static str, credit: &'static str, credit_address: &'static str,
}
const STATISTICS_WORDS: StatisticsWords = StatisticsWords {
    label: "Statistics", title: "Statistics", foot: "Witnesses",
    description: "What the server counts for each page of the site: its rotations and its witnesses.",
    listed: "what the server counts for each page, and where the counts are",
    counts_listed: "every count of the site and of each page, as Markdown tables",
    rotations: "Rotations", witnesses: "Witnesses", by_day: "By day",
    pages: "Pages", visitors: "Visitors", sources: "Sources",
    countries: "Countries", languages: "Languages", devices: "Devices",
    none_yet: "No counts yet.", as_text: "The counts as text",
    not_known: "Not known", face: "face",
    credit: "IP geolocation by DB-IP", credit_address: "https://db-ip.com",
};
```

`label` is the navigation's word (Task 4.3) and `title` the page's; they
are two fields so that one can change without the other. `foot` is Task
4.3's.

**The list of pages, and when the page is written** (reading 11). The
render gathers, for each page it writes through `page()` that is not
uncounted, its path, its title without the site's suffix, and its
addresses: its own path and, for an entry whose face is kept, that
face's own path (`face_path`). `Page` gains `uncounted: bool`, true for
the page for a missing address and for the preview's specimen. The
`emit` closure gathers each page it writes; the search page, which is
written outside `emit` and after the search index, is added to the list
by its path and title before the Statistics page is written, as the
Statistics page itself is. The Statistics page is written after every
page `emit` writes and **before** `assets/search.json` is written, so
that its record is in the index. Its record is made from its copy
alone, pushed by hand, and not from its whole content as `emit` makes
one: the list of pages would otherwise put every page's title in its
record.

**The page.** Its HTML, inside `<article class="statistics">`, in this
order:

- `<h1>` with the title, then the copy.
- The totals: one element holding two blocks of one class, the label
  (`rotations`, `witnesses`) and an empty place for each number, marked
  `data-count="rotations"` and `data-count="witnesses"`; then two tables
  with no caption, the kinds (`data-list="kinds"`) and the forms
  (`data-list="forms"`), each with a head row of an empty cell and the
  count labels it needs, and an empty body.
- `<h2>` `by_day`, and a table with an empty body, `data-list="days"`.
- `<h2 id="pages">` `pages`, and the list: a table whose every row has
  the page's `id` by Decision 15, `data-addresses`, the page's title as a
  link to it, and empty places for its numbers. A row's `id` that another
  row has is an error of the render.
- Five `<section>`s, `visitors`, `sources`, `countries`, `languages`,
  and `devices`, each an `<h2>` and a table with an empty body
  (`data-list="names"` and so on); the credit, as a link, in the
  countries' section.
- A paragraph holding the link `as_text` to `<counts>/index.md`.
- One element, hidden until the script shows it, holding `none_yet`.
- On the `<article>`, for the script that Task 4.4 writes and loads:
  `data-counts` with the counts' path, and `data-word-not-known` and
  `data-word-face` with those two words (not `data-face`, which the
  output check takes for an address). This task writes no script tag.

The page's `description` is the constant's.

**The twin:** the title, the copy, a link to `<counts>/index.md` under
the words `as_text`, the two JSON files' addresses as a list, and the
credit. `Frame.twins` gains the path. **`llms.txt`:** the twin's line
with the other twins' under `## Optional`, after Approaches, as
`- [<title>](<origin>/statistics/index.md): <listed>`, and the counts'
document on a line of its own after it, as
`- [<as_text>](<origin><counts>/index.md): <counts_listed>`, since it is
no twin. **The sitemap:** after
`/approaches/`. **The search index** takes the page from `emit`, from
its copy. The colophon's list of pages is not changed.

**The component,** `design/components/87-statistics.css`, by
`design/README.md`'s "Adding a component": the two totals side by side
at one size, neither above the other; the tables in the manner of the
site's `data` lists; nothing but the tokens' custom properties. The
specimen gains a section that shows the totals and one table with sample
numbers.

Tests in `tools/site/tests/render.rs`:
`statistics_has_its_places_its_twin_and_is_listed` (the page's places
and labels; the copy's five paragraphs, the last of them `W10`'s; the twin's content; the `llms.txt` lines and their order; the
sitemap's order; a search record; the link to the counts' text taken by
the output check as the host's);
`the_statistics_page_lists_every_page_with_a_foot` (a row for the home
page with `id="page-home"`, for an entry with its `id` and both its
addresses where its face is kept and one where it is not, for the search
page, for the Statistics page itself; none for the page for a missing
address, none for a face's own page, and none for the specimen in a
preview; the sitemap's order first);
`the_statistics_page_is_searched_by_its_copy_alone` (a record for
`/statistics/` in `assets/search.json` that holds a phrase of the copy
and no other page's title);
`two_pages_with_one_row_id_are_refused`. In `tools/site/tests/check.rs`:
`the_statistics_copy_keeps_the_copys_rules`. The exact sitemap and
`llms.txt` strings in the existing tests are updated.

Verify: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
and `cargo test -p site` pass; `sh tools/build-tool.sh site` and then
`target/bin/site check` pass, the voice check of the new copy included.

Commit: `Render the Statistics page with its copy, its places, and its list of pages`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the copy, the page, the twin, the listings, and the component.**
- [ ] **Step 3: run Verify**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 4.3: the navigation and the foot's link

**Covers:** 3

**Files:**
- Modify: `tools/site/src/render.rs`, `site/templates/page.html`,
  `design/components/10-frame.css`, `tools/site/tests/render.rs`,
  `tools/frames/test-site.mjs`

**Brief:**

**The navigation.** `NAV` (`tools/site/src/render.rs`) becomes four
links: The Wheel, Glossary, Statistics, Search, the third from
`STATISTICS` and `STATISTICS_WORDS.label` (draft `W1`). The footer's Explore group takes it
with no further change, since it repeats every `NAV` entry but the
Wheel's. In `design/components/10-frame.css`, the header's row at
720 px and below: the four links hold one row at 360 px and at 390 px,
each on one line, by `white-space: nowrap` on a link and by the type's
size or the gap giving way, from the tokens. Where they cannot fit with
any size the tokens hold, stop with a note for the Mayor: the choice of
a shorter word is the operator's.

**The foot's link.** `Page` has `uncounted` from Task 4.2, true for the
page for a missing address and the preview's specimen.
`site/templates/page.html`'s foot line
gains a placeholder `{{count}}` after the feed's link; `page()` fills it,
for every page but an uncounted one, with

```html
<a class="count" href="/statistics/#page-…" data-counts="/counts" data-addresses="/entries/9-unison/ /faces/unison/">Witnesses</a>
```

the `href` to the page's own row by Decision 15, the path from the
setting, the addresses as Task 4.2 gathers them (one function gives
both), and the word `STATISTICS_WORDS.foot` (draft `W3`); and with
nothing for an uncounted page. The
mock template in `render.rs`'s unit test gains the placeholder. A face's
own page, from `face.html`, is unchanged. The output check then holds
every foot's link to a row that exists.

Tests. In `render.rs`'s unit tests,
`footer_repeats_the_header_and_maps_every_standalone_page` holds
Statistics under Explore. In `tools/site/tests/render.rs`: the exact
navigation strings in `an_empty_site_renders` and
`an_entry_page_carries_its_facts_links_and_sections` gain the link;
`every_page_with_a_foot_links_to_its_own_row` (the home page, an entry
with both addresses, the search page; the `href`'s fragment is an `id`
on the rendered Statistics page; none on `404.html`; none on a face's
own page; and in a preview none on `/design/`, whose render still passes
the output check). In `tools/frames/test-site.mjs`, the block that holds the
navigation to one row: the count becomes four, the Statistics page joins
`stands`, and for each link its height is one line's (its box no taller
than one and a half times its computed line height), so that no link's
words wrap; and `/statistics/` joins the list of pages held from
scrolling sideways at phone width.

Verify: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
and `cargo test -p site` pass; then
`flock /var/mnt/scratch/heavy-run.lock bin/check` ends with
`bin/check: everything passes`.

Commit: `Set Statistics in the header and a link to its own counts in every page's foot`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: change `NAV`, the template, `page()`, and the component.**
- [ ] **Step 3: run Verify**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 4.4: the two scripts and the browser tests

**Covers:** 4

**Files:**
- Create: `site/count.js`, `site/statistics.js`
- Modify: `tools/site/src/render.rs` (the scripts' list, and the
  Statistics page's script tag), `site/templates/page.html`,
  `tools/frames/test-site.mjs`, `tools/frames/serve.mjs` (the type of
  `.md`), `design/components/87-statistics.css`

**Brief:**

Read the spec's "The site" under "The foot's number" and "The Statistics
page", "The contract" under "Reading it", and "How it is proven" for
escapewheel.org's browser; and `site/search.js` and `site/share.js` for
the manner of the site's scripts. Both new files join the list of
scripts the render copies to `assets/`, where they are named by their
bytes; `page.html` loads `count.js` as a module on every page, and the
Statistics page ends with
`<script type="module" src="/assets/statistics.js">`.

**`site/count.js`.** Finds `a.count[data-counts]`; where there is none,
does nothing. Fetches `<counts>/pages.json` with
`{ referrerPolicy: "no-referrer", credentials: "omit", mode: "same-origin", redirect: "error" }`.
Where the answer is not 200, is not JSON, or its `contract` is not `1`,
it leaves the word alone. Otherwise it sets after the word, in a `span`
of its own, the sum of `pages[address].witnesses` over the link's
addresses, zero where the file holds none of them, as a whole number
with the grouping of `en-US`. It stores nothing: no cookie, no storage of
any kind. It marks `document.documentElement.dataset.count` as `set` or
`none` when it has finished, for the tests.

**`site/statistics.js`.** Fetches `pages.json` and `site.json` in the
same way, each judged apart. From `site.json`: the two totals, the kinds
(every kind the file gives, its rotations), the forms, the days with the
newest first, and the five breakdowns, a country and a language shown by
name from `Intl.DisplayNames` in English with the code where the browser
has no name, and the empty one as the `not known` word; a kind, a form,
a device's class, and a fixed source are shown as the file gives them
(`W8`). From
`pages.json`: for each row its two totals, its rotations by kind, and
the parts that came by its twin and, for a row with a second address, by
its face alone, summed over the row's addresses; zeros for a row the
file lacks; and for an address in the file that no row holds, a row
added at the list's end, named by its address, with the `id` Decision 15
gives it. Where a file is missing, unreadable, or of another contract,
its places stay empty and the `none yet` element is shown; the list and
the link to the text stand. It marks
`document.documentElement.dataset.statistics` as `set` or `none`.

**Browser tests,** in `tools/frames/test-site.mjs`, a block of its own in
the file's manner (bare blocks, `check`, the two browsers), against
`target/check-a` served by `serve.mjs` with the fixture mounted at
`/counts/pages.json`, `/counts/site.json`, and `/counts/index.md`, and,
where a test needs the fixture's addresses to be the rendered site's
own, with `routes` that return the fixture's JSON re-keyed: the record
of `/entries/9-unison/` under the rendered site's first entry's address,
and that of `/faces/unison/` under that entry's face's. The claims, each
a `check`, and each added to the file's opening list of claims:

- The foot shows the page's number: the home page's; an entry's with its
  face's added; zero for a page the file lacks.
- Without the file (no mount), with the fetch refused (Playwright's
  `route.abort()` on the counts' address), with a 500, with a body that
  is not JSON, and with `contract` 2, the foot shows the word alone and
  the page is whole.
- The foot's request carries no `referer` and no `cookie` header, read
  from Playwright's `request.allHeaders()`, with a cookie set for the
  origin by the test and a search query in the page's address; after it `document.cookie` is as the test set it,
  `localStorage` and `sessionStorage` are empty, and
  `indexedDB.databases()` is empty.
- The Statistics page sets both totals, at one computed font size and one
  top; the kinds', forms', and days' tables, the newest day first; each
  page's row; and a row at the list's end for `/gone/`, which the render
  does not know. It sets no date but the days' own in the By day table:
  outside `[data-list="days"]` the page's text holds nothing in the form
  `YYYY-MM-DD`, and nowhere does it hold the fixture's full times
  (`as_of`, `since`, `countries.since`). The fixture's days and
  `through` are the same strings as the table's days, so the test reads
  outside the table.
- With `breakdowns.through` null and the breakdowns' lists empty, as on
  the first day of the counts (a `route` returns the fixture's
  `site.json` so changed), the totals, the kinds, the forms, the days,
  and the list are set, the five sections stand with their headings and
  empty tables, `none yet` is not shown, and the page is whole.
- With scripts off, a page's foot link lands on its row (the row's `id`
  is the URL's fragment and the element exists) and the link to the
  counts' text is there.
- On every page visited in this block, every request went to the site's
  own origin.

Verify: `flock /var/mnt/scratch/heavy-run.lock bin/check` ends with
`bin/check: everything passes`.

Commit: `Set the counts into the Statistics page and each page's foot from the host's files`.

- [ ] **Step 1: write the browser tests**; expected: fail.
- [ ] **Step 2: write the two scripts and load them.**
- [ ] **Step 3: run Verify**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 4.5: the records and the documents

**Covers:** 5

**Files:**
- Create:
  `docs/adr/0026-the-site-s-statistics-are-drawn-from-its-own-server-s-requests-and-identify-no-visitor.md`
- Modify:
  `docs/adr/0012-the-site-loads-nothing-from-another-host-and-sets-no-cookies.md`,
  `docs/adr/0020-the-footer-maps-every-page-and-repeats-the-header.md`,
  `docs/superpowers/specs/2026-12-02-bridges-structure-design.md`,
  `docs/site.md`, `README.md`

**Brief:**

Read the spec's "The records" and "The operator's decisions", and
`AGENTS.md`'s "Writing here". Each record gives the operator's choice
with its date and its technical reason, and nothing else of them.

- **ADR 0026,** in the series' form: the twelve decisions of 2026-12-12
  with their reasons as the spec gives them, that where the third meets
  the sixth or the seventh the third governs, and what follows for a
  later change (the counts are drawn from the store by rules and can be
  redrawn; nothing public holds a string of a request but a page's
  address; a finer public view is a later decision of the operator's).
  The twelfth, of 08:11Z, is the spec's decision 12: the public counts
  begin at zero once the country is read, so the kept logs seed nothing,
  the page carries no date lines, and the page is published once the
  counts begin; the record says that it replaces, for what is public, the
  spec's order of collection before the country. It names the spec for the contract and weforge-infra for the
  server's side. Its Status is `Accepted`.
- **ADR 0012** keeps its decision. Its Status becomes
  `Accepted, amended 2026-12-12` with an `Amended 2026-12-12` paragraph
  that names ADR 0026; beside its sentences that the statistics are not
  yet designed, and that the colophon's words are the operator's to
  revisit, a dated line says what was since decided: the statistics are
  ADR 0026's, and the colophon's sentence was removed, as `docs/site.md`
  records under "The colophon". The line gives no date of its own for
  the removal, so this task needs nothing of part 1's patch. The earlier
  text stays.
- **ADR 0020:** its Status and a dated section, in the form
  `tools/test/test-adr-index.sh` holds: a Status of
  `Accepted, amended <dates>` needs, for each date it names, a paragraph
  that begins `Amended <date>` at the start of a line, and the record's
  section of 2026-12-07 is a heading today. With the reason: the
  header holds four links, The Wheel, Glossary, Statistics, and Search,
  and the footer's Explore holds Statistics, by the operator's decision
  of 2026-12-12 that the statistics have a first-class page in the main
  navigation.
- **The bridges design:** beside its fifth record, its account of what is
  not settled, and its non-goal on statistics, a dated line each that
  points to ADR 0026. Its words stay.
- **`docs/site.md`:** a section "Statistics" (the page, its list and the
  rows' `id`s, the foot's number and its script, the counts' path and
  that the host serves it, the contract's place in the spec, the fixture
  and its digests' two homes, that the counts began at zero on one UTC
  day once the country was read, and that the page is published only once
  they have begun); the navigation's account, where it says three
  links; the setting, beside the audio address; and "What follows a
  change here", that a renamed page's counts begin again under its new
  address.
- **`README.md`:** the index's rows for 0026, 0012, and 0020, as
  `tools/test/test-adr-index.sh` holds them, and the setting's mention
  where `site/` is described.

Verify: `sh tools/test/test-adr-index.sh` passes; then
`flock /var/mnt/scratch/heavy-run.lock bin/check` ends with
`bin/check: everything passes`.

Commit: `Record the statistics' decisions and describe the page, the foot's number, and the counts' path`.

- [ ] **Step 1: write the record and the amendments.**
- [ ] **Step 2: write the documents.**
- [ ] **Step 3: run Verify**; expected: pass.
- [ ] **Step 4: commit.**

## The deploys

The deploy phase's steps, in order, each run by whoever the Mayor
charges, each recorded with its commands and results (never a request's
data) in weforge-infra's `docs/evidence/2026-12-wheel-statistics.md`. A
weforge-infra deploy follows that repository's rule: on the merged
commit, after the full `tests/run`, by `bin/deploy --skip-checks .#metal-1`
from Babbie, whose guard refuses a deploy that would restart Babbie.

**D1, the colophon** (after part 1's merge). `target/bin/site publish`
from the seed's canonical `main`, by `docs/site.md`'s "Publishing". Then,
on each of the four hosts, the colophon's page, its twin, and the search
index no longer hold the sentence. The time the last host shows it is
`T1`.

**D2, collection** (after part 2's merge; gate G1: no sooner than `T1`
plus 61 minutes). See that Babbie's system would not change, as the
song-hosting plan's Task 1.12, Step 1; the full `tests/run`; the deploy.
Then (revised 2026-12-12; nothing is public before the beginning): each
of the three files under `/counts/` is a 404 with `no-store` on each of
the four hosts; on the guest (its shell reached as `admin` with the
operator key, as the song-hosting record did), a page fetched once with
a marker in its user agent raises that page's sum of counts in the
store, read with `runuser -u pages-statistics -- sqlite3 -readonly`
(never as root, whose side files the services could not open), above
the sum read just before,
within a minute; the counting's stamp is younger than ten minutes; the
journal since the deploy holds no marker; `/var/log/caddy` still holds
its files and none has grown since the deploy; and the health check
passes. The time is `T2`: collection is live, privately.

**D3, the kept logs** (after D2's checks; `SEED` is `no`, by the
operator's decision of 2026-12-12 08:11Z). On the guest, remove
`/var/log/caddy` and see it gone. The removal is recorded with the
decision's date. Nothing is seeded, and this is the one step that
removes the kept files. (The plan's first text gave D3 a seeding branch
and a pending one; the decision closed both.)

**D4, the country and the beginning** (after part 3's merge, and always
a deploy of its own after D2: the host starts its guests in no order, so
one deploy of both could let edge send the header before the guest
accepts it). The full `tests/run`; the deploy, which restarts edge and so
interrupts every tenant's ingress for the length of that restart. Then:
every tenant's name answers; the site's four hosts answer; on the pages
guest, a request from outside to a page of each of the four hosts makes
a row with a country, read as D2 reads the store. The time of the last
reading is `T4`. A rollback of edge before the beginning takes edge back
first; nothing public changes, since the counts have not begun, but a
rollback after `T4` voids `T4`: a new `T4` is read after edge is
deployed again, and the beginning's day moves with it.

**The beginning** is D4's last act, on the first UTC day `D` whose start
came after `T4`, at any time within that day. On the guest: first, a
request from outside to a page of the site makes a row of day `D` with a
country, so edge is still sending; then stop `pages-statistics-count.timer`;
run
`runuser -u pages-statistics -- env TMPDIR=/var/tmp pages-statistics begin --config <the config file the collector's unit names> --day <D>`;
expect `done: begun <D>` with its two numbers (on `not compacted`, run
it again with the same day); start `pages-statistics-count.service`
once, and the timer again. Then on each of the four hosts the three files
answer with their types and `max-age=60`, with `since` at or after `D`'s
start and small totals. A page fetched with a marker in its user agent
then raises that page's `rotations` in `/counts/pages.json` above the
count read just before, within ten minutes. The time the first host
serves the files is `T5`: the counts have begun, and G2 opens. At the
first daily release after it, `breakdowns.through` is `D`,
`countries.since` is not null, and a request from a known country has
raised that country's count. The night's archive after the beginning
holds the store with its `meta` row `begun`. After the beginning, edge is
not rolled back without the operator's word, and then only once the
collector's socket and unit are stopped on the pages guest: rows that
followed without a country would be public.

**D5, the site** (after part 4's merge, which waits for G2, so after
`T5`). `target/bin/site publish`. Then on each of the four hosts: the
Statistics page and its twin are served; a page's foot shows a number
that matches `/counts/pages.json`; `llms.txt` lists the twin and the
counts' text; and the page holds no date but the days' own.

**The morning after D2:** the night's archive holds the store, read as
the pages guest's other state is proven.

## What each part waits on

| Part | Slung when | Merged when |
| --- | --- | --- |
| 1 | The operator has approved `COLOPHON` | Built; D1 follows at once |
| 2 | Again, from this revision, once it is merged | Built; D2 waits for G1 |
| 3 | Part 2 is merged | Built; D4 follows D2, and the beginning follows D4 on the next UTC day |
| 4 | Once this revision is merged, with publishing off | Built and G2 is open (the counts have begun); published apart then |

## Left to the Mayor

- Clearing each rig for its convoy, and holding part 4 at G2: its convoy
  is slung with publishing off, and its patch is published once the
  counts have begun (`T5`).
- **Task 3.1's check ahead of its part.** It needs nothing of part 2: a
  hand can run that one check from a branch of weforge-infra while part 2
  builds, so that the country's one unproven point is shown by a run
  within minutes. The plan's own attempt in the plan phase did not get
  the heavy-run lock. The task stays first in part 3 either way. (Run
  ahead on 2026-12-12, it passed.)
- `tests/nixos/pages.nix` is the one VM test both weforge-infra parts
  change, so part 3 is slung on part 2's merge and not beside it.
- Each deploy's place among the city's other work on weforge-infra's
  `main`, so that no deploy restarts Babbie. D2 and D4 are two deploys.
- The record of the library's corrections, named under Library.

## The spec's proofs, mapped

| The spec's proof | Where it is held |
| --- | --- |
| The generated configuration | Tasks 2.5 to 2.7, the check `pages-caddy-adapt` |
| Collection: rows, forms, hours, admission | Tasks 2.1, 2.2; Task 2.8, subtests 1 and 2 |
| Nothing of a request in the journal | Task 2.2 (the program's output); Task 2.8, subtests 1 and 3 |
| Never in a page's path | Task 2.8, subtest 4 |
| At most once; the drop count | Task 2.2; Task 2.8, subtests 4 and 5 |
| No core dump | Task 2.8, subtest 6 |
| The country: the header's content, first | Task 3.1 |
| The country: networks, other names, trust, the order, memory | Task 2.8, subtest 9; Task 3.4 |
| The ceiling and the counting at the ceiling | Tasks 2.2, 2.8 (subtest 10) |
| The public files, zeros, whole days, no string of a request | Task 2.3; Task 2.8, subtest 7 |
| The beginning: nothing public before it, nothing before its day after it | Tasks 2.3, 2.4; Task 2.8, subtest 7; D2 and D4 |
| The rules | Task 2.3 |
| The route | Task 2.6 (`pages-caddy-adapt`); Task 2.8, subtest 7 |
| The backup and a restore | Task 2.8, subtest 8; the morning after D2 |
| The render | Tasks 4.1 to 4.3 |
| The browser | Tasks 4.3, 4.4 |
| `site check` reads the copy | Task 4.2 |
| On the live site | D1, D2, D4, D5 |

## Library

The need: how a build should order and test a change that spans two
deployed services and a static site (a compatible, reversible rollout in
steps; which properties to hold by unit tests on plain data and which by
tests of the whole; how two repositories keep one shared example of
their contract honest; and versioning a small embedded database's schema
from its first release), as techniques, to settle the plan's order and
its tests.

**Citations.** The design's questions (the store's shape, the delivery
guarantee, what is derived, the coarsening) are answered by the spec's
reading, in the spec's own Library section, and this plan reads nothing
again for them. For the plan's own questions a delegated reader read
passages of several books at the depth of a technique. The record holds
them:
`pentaxis93-library: citations/escapewheel.org/2026-12-12-wheel-statistics.md`.
The library supports the receiver-first order of Decision 18 and of the
two gates; the plain-data unit tests with boundary values of Tasks 2.1
and 2.3; one agreed example that both builds check, which Decision 12
makes of the fixture; and an ordered, versioned schema, which Decision 17
begins. It establishes none of the plan's local judgments: that a
rollback in reverse is safe here, that digests are enough to keep two
copies of a fixture alike, or what belongs on a virtual machine; those
are the plan's own, and the VM tests carry them. The library holds
nothing on SQLite's own versioning, on tests of a stalled or absent
consumer, of dropped datagrams, or of a full store, or on tests of whole
systems on virtual machines. The record lists three corrections to the
catalog.

## The review's round

One review of the plan at commit `86d3e5af`, run read-only from the
checkout on one brief, by a model of another family than the plan's
author. The run's own record names the model: the Antigravity run's
transcript names `gemini-4-neon-high` for every one of its 58 steps
(agy 1.5.20, Orchestrator (Neon), planner Gemini 4 Neon at high effort).
It gave 16 findings and confirmed the plan's eight readings of the
sources against the sources. Each finding that cites a file was checked
against that file before it was taken. None changes a decision of the
operator's or a ruling of the envoy's.

| | Finding | Taken? |
| --- | --- | --- |
| 1 | A reader of a database in WAL mode needs to write beside it; the counting's unit could not. | Taken: the counting's unit writes the store's directory and opens the store with `query_only`. |
| 2 | Caddy matches a path after decoding it, so an encoded separator would be served. | Taken; verified in `matchers.go` and `replacer.go`. The route serves a file only by the address as sent (reading 8). |
| 3 | The build's publish has no hold; parts 1 and 4 both edit `docs/site.md`; one deploy of the guest and edge together breaks the order. | Taken: part 4 is slung with publishing off and published at G2, after a rebase; Task 4.5 needs nothing of part 1's patch; D2 and D4 are two deploys, and the option to join them is gone. |
| 4 | The collector's unit: not started at boot, not bound to its socket, hardening copied from a unit with a capability, readiness sent late, and a stopped unit started again by its socket. | Taken, each: the unit's wiring and its hardening are written out; readiness is sent before the first read; the VM test's states are restated (reading 9). |
| 5 | The render: the search page is written outside `emit`; the search index is written before it; a preview's specimen comes after the sitemap; a search record takes the whole content; `data-face` is an address to the output check. | Taken, each; verified in `render.rs` (reading 11). The specimen is uncounted, the page is written before the search index with its record from its copy, and the attributes are renamed. Declined: making the Statistics page itself uncounted, since it has a foot and the spec gives every such page its number. |
| 6 | Discarding the directory Caddy binds leaves Caddy on a deleted directory after a restore. | Taken; verified in `ops/src/cmd/backup_restore.rs`. The directories beneath it are discarded, and the counting makes them again. |
| 7 | Task 3.4: a proof that cannot fail, a tenant with no address, no route back, no IPv6, no sops fixture. | Taken: the setup is listed, and the proof that others carry no header reads a country that is absent for one name and present for another. |
| 8 | 60 KiB is under a datagram's size, so the proof never met the case. | Taken: 80 KiB, with no row. |
| 9 | A vendor's page that cannot be opened would drop a name the spec gives; the ISO codes package's name; a page's kinds are ordered; a fileset of files not yet made; the config's keys. | Taken, each: no name is dropped, and a test says whether its request is quoted or built. |
| 10 | Two ceilings in one VM, the WAL's size, the VM's disk, and the number of requests to overfill 8 MiB. | Taken in part: the health condition counts the WAL, the disk is raised, the fixture lowers the socket's buffer, and the ceiling's subtest runs last on one real ceiling. A lowered ceiling by a drop-in is declined: the program's own tests hold a small ceiling. |
| 11 | Task 3.1: a connection to `127.0.0.2` leaves from `127.0.0.1`, and edge binds dual-stack. | Taken, both; the route was read on this host. |
| 12 | Deploy step D3 calls a program that is not among the system's. | Taken. |
| 13 | Exact lists in existing checks; the grant's field in the exported list; the form of an amended record. | Taken, each (reading 10): the field stays out of the exported list, which every guest reads. |
| 14 | The parameters' places and reach; words no parameter held; dates on the page. | Taken in part: the label and the title are two fields, the foot's word and the title's and credit's reach are corrected, and `W8` and `W9` name the words the plan had left to a builder. Declined: slots on the page for `as_of`, `since`, and the breakdowns' dates. The spec gives the page no date and places those four in the two files and the counts' text. |
| 15 | No test through Caddy of a host's case, port, or last dot; a fetch refused was only a bad body; the tests' server has no type for `.md`. | Taken, each. |
| 16 | The one unproven point waits behind all of part 2. | Taken in part: the task stays first in part 3, as the plan's charge sets it, and the Mayor may have its one check run ahead by a hand (Left to the Mayor). |

## The second review's round

One review of this revision at commit `cf459bc1`, run read-only from the
checkout on one brief, by a model of another family than the revision's
author. The run's own record names the model: the Antigravity run's
transcript names `gemini-4-neon-high` for every one of its 12 steps
(agy 1.5.20, Orchestrator (Neon), planner Gemini 4 Neon at high effort).
It gave 10 findings, 7 of them called blocking, and found the public-text
rules, the Library section and its record, and the cross-references
clean. Each finding that cites a file was checked against that file
before it was taken. None changes the operator's decision.

| | Finding | Taken? |
| --- | --- | --- |
| 1 | The beginning's transaction would upgrade a read lock and fail at once under a writer; the checkpoint's result row was unread; a failure after the commit could not be mended by a second run; no test of a concurrent connection; `today` from the clock in the store's method. | Taken, each: `BEGIN IMMEDIATE`, the busy timeout first, the checkpoint read and retried, a run with the same day compacts, the counting's timer stopped around the run, `today` passed in, a real calendar day required, the counts named as requests', and tests with a second connection. |
| 2 | The test that the page holds none of the fixture's dates would fail, since the fixture's days and `through` are the table's. | Taken: the test reads outside the days' table, and the full times nowhere. |
| 3 | A rollback of edge after `T4` leaves the guard satisfied; one host checked of four; no containment for a rollback after the beginning. | Taken, each: a rollback voids `T4`, D4 reads a row of day `D` with a country before the beginning and a row for each host, a policy check holds the grant's names to the declared hosts (Task 3.3), and the collector is stopped before any later rollback. |
| 4 | `sqlite3` run as root can leave side files the services cannot open; `TMPDIR` set before `runuser` may be dropped. | Taken: every reading and writing of the store is as the account, and `env TMPDIR` follows `runuser`. |
| 5 | A backup made before D4 cannot be begun again for the same day; a stamp in the backed-up directory shows health green after a restore. | Taken: only a backup holding the beginning is restored once the counts have begun, the archive after the beginning is checked for it, and the stamp lies in a discarded directory. |
| 6 | `countries.since` could release one request's hour within a day; a file's or a song's row could set `since`; a missing public directory and a malformed `begun` were not covered. | Taken in part: `countries.since` is read over the rows the breakdowns cover, and the dark run's edge cases are specified and tested. Declined: `since` stays the first hour the store holds, as the contract defines it; after the beginning it falls on the beginning's day either way. |
| 7 | The health condition before the beginning was not tested; the subtest could fail across a UTC midnight; `since` is null right after a midnight beginning. | Taken, each: the subtest checks the health before the beginning and a stale stamp, holds to fresh requests sent after reading the day, and D4 reads `since` after a request. |
| 8 | Two costs of a midnight beginning were not stated: empty breakdowns on the first day, and the requests between D4 and midnight deleted. | Taken: Decision 20 states both, and a browser test holds the first day's empty breakdowns. |
| 9 | The spec lacked dated lines on the rollback's supported state, on a restore, and among its proofs. | Taken, each. |
| 10 | The status line, `W10` against `each-run`, the keys the beginning reads, and two older slips of spelling and punctuation. | Taken, each, but one. Declined: a literal path for the config file. Task 2.5 chooses that path, and D4 names it as the one the collector's unit names. |
