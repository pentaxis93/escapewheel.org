# Project instructions

This repository is the source of escapewheel.org: the site, the Wheel's kept
faces with their code, the Escape Wheel, and the craft that makes them.
[README.md](README.md) maps its layout and gives its commands.
[docs/site.md](docs/site.md) is the reference
for what an entry, a domain of the Wheel and a published page are, and
[docs/new-entry.md](docs/new-entry.md) is the routine that carries a new entry
to the site.

The operator is pentaxis93, the maintainer, who made the Wheel and
decides for it. The crafting circle is the session in which the operator
and the agents make a working. Babbie is the maintainer's main computer,
where the agents run and the site is built and published. Oreb is the
maintainer's side computer, which reaches the watch and runs `seal`.
Gas City (command `gc`) coordinates agent sessions on Babbie. Those
sessions make up the city. The Mayor is its coordinating session, and
the liaison speaks for the operator in the city. A rig is a repository the city works in, with its checkout
on Babbie. A hand is a session the city starts for one piece of work.

Checks: `bin/check`, run from the repository's root. It builds the Rust tools
with the toolchain that `rust-toolchain.toml` pins, and drives a browser for
the icons and the site's and proof page's tests, so it also needs Node 24 with
corepack and the Chromium builds of the Playwright that `tools/frames/` pins.
It also needs `ffmpeg` and `ffprobe`, from `PATH` or through Nix at the
commit pinned in `tools/song-release/ffmpeg-pin`.
Where Nix is, `tools/frames/chromium.mjs` takes the Chromium builds from the
same commit and passes over the host's browsers, so that an update of the host
cannot move them. That commit's `playwright-driver` must be the version
`tools/frames/` pins, so the two move together. Without Nix, install the
builds once in `tools/frames/` with
`corepack pnpm exec playwright install chromium chromium-headless-shell`.
It also needs Python 3 for the craft's own check and PostgreSQL for the
loopback course fixture. Use `initdb` and `pg_ctl` from `PATH` or let the
runner use PostgreSQL from the same Nix pin. Run `sh tools/test/course-db.sh`
separately for the isolated course database checks.

Delivery: Radicle patches to `main` of `rad:z3qzBQqJpzAQnQ1NRfUXxUT7eXNb6`, by
the WeForge pack's radicle skill. A change is done once its patch is merged.
What it changes on the site reaches escapewheel.org only when
`target/bin/site publish` runs from the seed's canonical `main`
([docs/site.md](docs/site.md#publishing)).

## Everything committed is public

The repository is public, and its history with it: every commit and branch,
every patch with its comments, every design document. A detail committed once
cannot be taken back by a later change, so it is kept out from the start.

- A private repository, such as `sigil-workings`, is named with a file's path
  and never with what the file holds
  ([docs/new-entry.md](docs/new-entry.md#what-holds-for-every-entry) gives
  what an entry takes from it).
- Nothing of a personal face outside the Wheel's workings is committed.
- No page of a source that is not the work is committed, such as a scanner's
  page of thanks or a lending library's stamp, and no words of a text that
  its license keeps off a shelf, in a text, a figure, a test's fixture, or a
  commit message ([docs/library.md](docs/library.md)). The rule keeps a text
  that the Library may not hold from entering the repository by another way.
  A short passage quoted as evidence, no longer than its argument needs and
  credited with its author, work, and place, is not such a text.
- No credential, private host address or work-store identifier appears in a
  file, a commit message or a patch.
- The craft, under `craft/`, is held to the same rule. A skill, the voice
  reference, and every file beside them hold nothing from a working's
  private folder, name no book as one the operator holds, and hold nothing
  of the private reference's kept text beyond what a page of the site
  quotes.

## Kept and pinned bytes

- A text of the Wheel's library, in `library/texts/<text>/`, changes only by
  the library step, and a table of correspondences enters `library/tables/`
  only by an admission. [docs/library.md](docs/library.md) gives both.
- In `faces/<face>/`, `face/` is the tree unpacked from the package copied
  off the watch, and `manifest.toml` records that package's SHA-256 and the
  facts the Installation page states of it: the record an entry and the
  Installation page rest on. They change only by a new copy from the watch
  ([docs/face-code.md](docs/face-code.md#the-kept-face)). The package itself
  is never committed
  ([ADR 0043](docs/adr/0043-the-faces-packages-are-not-published.md)).
- `vendor/wff_web/` is the renderer at one commit. Moving it is one
  deliberate change, by [its README](vendor/wff_web/README.md).
- The site's icons are drawn from the small mark, never edited by hand
  ([docs/site.md](docs/site.md#publishing)).

## The craft

`craft/` is the craft of the Wheel's workings and of the site's text
([ADR 0025](docs/adr/0025-the-craft-is-kept-in-this-repository-and-a-commit-is-checked-by-the-rules-it-holds.md)).
[craft/AGENTS.md](craft/AGENTS.md) holds its rules for a change, which hold
beside these. The crafting circle reads it from a checkout of this
repository that follows `main`, so a patch that changes `craft/` is merged
outside the circle's hours, which the city's Mayor keeps. The craft's
skills are a circle's alone: nothing links `craft/skills/` into a
harness's skills on a host.

## Writing here

- The repository's text is in American English with the serial comma. The
  site's prose follows the voice reference at `craft/voice/voice.md`, with
  its companion `craft/voice/voice-passages.md`, and the further rules of
  [docs/new-entry.md](docs/new-entry.md#what-holds-for-every-entry).
- A document that holds a decision of the operator's gives its date and
  reason beside the rule it sets. A later decision is recorded beside it,
  saying which it supersedes, and the first is kept.
- A change of design is specified in `docs/superpowers/specs/` and planned in
  `docs/superpowers/plans/`, each file named by its date.
- The decisions of architecture that shape the site, its machinery and its
  published form, are recorded in `docs/adr/`, indexed in the README. A change
  that makes such a decision, or meets one not yet recorded, writes or amends
  its record in the same change and updates the index
  ([ADR 0001](docs/adr/0001-escapewheel-org-records-the-decisions-of-its-public-face-here.md)).
- A commit's subject is one imperative sentence saying what changed, with no
  prefix; its body gives the reason where the subject cannot.
