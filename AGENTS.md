# Project instructions

This repository is the source of escapewheel.org: the site, the Wheel's kept
faces with their code, and the Escape Wheel. [README.md](README.md) maps its
layout and gives its commands. [docs/site.md](docs/site.md) is the reference
for what an entry, a domain of the Wheel and a published page are, and
[docs/new-entry.md](docs/new-entry.md) is the routine that carries a new entry
to the site.

Checks: `bin/check`, run from the repository's root. It builds the Rust tools
with the toolchain that `rust-toolchain.toml` pins, and drives a browser for
the icons and the site's and proof page's tests, so it also needs Node 24 with
corepack and the Chromium builds of the Playwright that `tools/frames/` pins.
It also needs `ffmpeg` and `ffprobe`, from `PATH` or through Nix at the
commit pinned in `tools/song-release/ffmpeg-pin`.
Where `PLAYWRIGHT_BROWSERS_PATH` does not already provide them, install them
once in `tools/frames/` with
`corepack pnpm exec playwright install chromium chromium-headless-shell`.
It also needs `SIGIL_CRAFT`, naming a checkout of sigil-craft, the private
repository that keeps the voice's rules for `site check`.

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
- No credential, private host address or work-store identifier appears in a
  file, a commit message or a patch.

## Kept and pinned bytes

- In `faces/<face>/`, `package.apk` and its unpacked `face/` are the bytes
  copied off the watch, the record an entry and the Installation page rest on.
  They change only by a new copy from the watch
  ([docs/face-code.md](docs/face-code.md#the-kept-face)).
- `vendor/wff_web/` is the renderer at one commit. Moving it is one
  deliberate change, by [its README](vendor/wff_web/README.md).
- The site's icons are drawn from the small mark, never edited by hand
  ([docs/site.md](docs/site.md#publishing)).

## Writing here

- The repository's text is in American English with the serial comma. The
  site's prose follows the voice reference that sigil-craft keeps at
  `voice/voice.md`, with its companion `voice/voice-passages.md`, and the
  further rules of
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
