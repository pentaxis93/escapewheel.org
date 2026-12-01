# sigil-library: implementation plan

Slug: `sigil-library`.
Home: escapewheel.org (`rad:z3qzBQqJpzAQnQ1NRfUXxUT7eXNb6`), a Radicle
repository, default branch `main`; Part 5 makes the public escapewheel.org a
fresh root from its clean tree.
Every part lands there.

**Spec:** `docs/superpowers/specs/2026-11-25-sigil-library-design.md`, cited
as "the spec".

> **For agentic workers:** REQUIRED SUB-SKILL: Use
> superpowers:subagent-driven-development (recommended) or
> superpowers:executing-plans to implement this plan task-by-task. Tasks use
> checkbox (`- [ ]`) syntax for tracking.
>
> The parts are built in order. Each part's tasks form one chain, each
> blocked by the one before it alone. escapewheel.org is not a rig of the
> city, so its parts' beads are made in the city's scope beneath the change's
> epic, labelled `sigil-library` and `member:escapewheel.org`. A task's brief
> is its section here, with this plan's Global Constraints and Decisions.
>
> The code is the authority on what is built. Each task of Parts 1 to 3
> names its intent, its files and its checks, and the files themselves hold
> the rest. Parts 4 and 5 are outlined: the Mayor sets their steps.
>
> Tasks marked **[operator's word]** or **[operator's eye]** wait for the
> operator, through the liaison, never directly. Tasks marked **[operator's
> hand]** need the operator to act themselves. Part 5's tasks are labelled
> **deploy**.

**Goal:** escapewheel.org live as the Wheel's public lab notes and sigil
library: a static site on WeForge Pages with a design system of its own. The
site tells the Wheel as one path, from its concepts through its arcs (the
Hub and the four Pantheons) to each working's entry. Entry #0, Salt & Void,
draws the live face from its kept Watch Face Format code. The same
repository keeps the Escape Wheel, whose prayers are the faces' code.

**Architecture:** the work falls into five parts.

1. **The design system.** `tools/tokens`, a small Rust compiler from W3C
   Design Tokens to CSS custom properties with a WCAG contrast check, and
   `design/`: the tokens, the components, the fonts and the mark.
2. **The site program and the general part.** `tools/site`, in Rust:
   - `check` validates the sources: the entries, their faces, the Escape
     Wheel, the arcs, the glossary and the copy;
   - `render` writes the site, draws its cards through a Node script in the
     pinned Chromium, and checks its own output;
   - `preview` serves the working tree with the specimen on the tailnet and
     loopback;
   - `publish` commits canonical `main`'s rendering to `pages`.

   The browser side is one ES module, `site/face.js`, which draws every face
   live with the pinned wff_web, and is tested in Chromium.
3. **The launch.** #0's entry and its prayer, the operator's judgment at the
   preview, and the merge at their word.
4. **The Wheel's documentation:** not made. `site/wheel/` is the one home
   of the Wheel's topology.
5. **Deploy.** The repository goes public, Pages serves it, and the domain
   points at it.

**Tech Stack:**

- **Rust:** edition 2024, toolchain pinned at 1.98.1 (`rust-toolchain.toml`),
  in the repository's workspace.
- **Crates:**
  - the workspace's `roxmltree`, `serde`, `serde_json`, `sha2`, `toml` and
    `tempfile`, at the versions `Cargo.toml` pins;
  - `pulldown-cmark` 0.13.0, with default features off and `html` on;
  - `face-unpack` and `tokens`, by path.
- **Node 24** with `playwright` 1.59.1, pinned in `tools/frames/`:
  - its Chromium headless shell for the tests;
  - its full Chromium build (`channel: "chromium"`) for the cards and the
    review pack (Decision 7).
- **wff_web** at the commit `vendor/wff_web/COMMIT` names, kept in
  `vendor/wff_web/`.
- **Fonts:** Source Serif 4 and IBM Plex Mono, as Fontsource 5.1.0's subset
  WOFF2 files, both under the SIL Open Font License 1.1, pinned by SHA-256
  in `design/fonts/README.md`.

**Outside Rust (commons ADR 0014).** Rust writes `tokens` and `site`. These
parts are not Rust, each for its reason:

- **`site/face.js`** is JavaScript, because it runs in the visitor's browser
  and calls wff_web, a TypeScript library that draws on a browser's canvas.
- **`tools/frames/cards.mjs`, `pack.mjs`, `test-site.mjs` and `serve.mjs`**
  are Node scripts, as face-code's `render.mjs` is. A card, a review still
  and the face module's test all need the browser itself, and Playwright in
  Node is how face-code pins it.
- **`bin/check`** is a POSIX shell script that runs the checks in order, as
  pentaxis93.dev's does.

---

## Global Constraints

- **The documents record the Wheel's topology, and nothing of ceremony.**
  The topology is the Wheel's arcs (the Hub and the four Pantheons), their
  passes and workings in their order, and what each face holds: its form,
  its code and its prayer. No document of this repository records how the
  practice is carried out, or any of its timing.
  The code and the tools are described in their own terms: a sitting copies
  a face's code off the watch, and an entry is published on the operator's
  word.
- **No personal face enters the repository or the site.** A face outside the
  Wheel's workings never enters it. Every entry, face or wheel in a test is
  made up, or is a kept Wheel face.
- **Public text names neither the operator's own record nor its tool, ids or
  address,** and quotes nothing of the operator's private notes. This holds
  for every commit message, file, bead and mail. Public text names the
  change by its slug, never by a store ID.
- **No working's statement of intent appears outside its own entry.**
- **Nothing goes public before the operator's word.** escapewheel.org stays
  private until Task 5.2, and `site publish` runs first in Task 5.4.
- **An entry's text comes only from what the operator has said is to be
  released.** The liaison gives it, and nothing else of the operator's notes
  enters the repository.
- **The operator's two acts stay theirs.** Registering the repository with
  WeForge (Task 5.3) and setting the domain's records at its registrar
  (Task 5.5) are the operator's, at their word. The build gives them the
  exact commands and records.
- **Each task ends green.** Before its commit, every task with code runs
  `bin/check` from the repository's root, and it passes. Before `bin/check`
  exists (Task 2.5), a task runs `cargo fmt --check`,
  `cargo clippy --all-targets -- -D warnings` and `cargo test`. A task that
  adds a crate to the workspace, or a dependency to a crate, lets its first
  `cargo` run update `Cargo.lock` and commits it.
- **Tools run on Babbie from `target/bin/`.** Babbie's `cargo` is the city's
  compute client, which builds on the compute host. `cargo test` runs there
  on the repository's own files, but `site render`, `site preview` and
  `site publish` need Babbie's Node, Chromium, tailnet and Radicle node. So
  the tools are built with `sh tools/build-tool.sh <tool>` and run as
  `target/bin/<tool>`.
- **Commits.** One commit per task or per change within it, its message an
  imperative sentence. Every commit adds its files by name, never with
  `git add --all`. Each part merges by one Radicle patch.

## Decisions this plan makes

Each answers a point the spec leaves to the plan, or a detail the spec does
not settle. None of them is the operator's to make.

1. **Five parts.** Each merges by its own patch.
   - **Part 1, the design system,** carries this plan and the spec to
     `main`.
   - **Part 2, the site program and the general part,** merges on review.
     `main` stays private, and nothing publishes before Part 5, so the
     tooling need not wait for the operator.
   - **Part 3, the launch,** holds #0 and merges at the operator's word.
   - **Part 4, the Wheel's documentation,** and **Part 5, deploy,** follow
     Part 3.
2. **The themes' layout in the tokens format.** `design/tokens.json` holds
   every token, with the light colours. `design/tokens.dark.json` overrides
   only colours, and the compiler writes it under
   `@media (prefers-color-scheme: dark)`. A colour is the format's object
   (`colorSpace`, `components`, `hex`), and the compiler reads its `hex`.
   An alias compiles to `var()` of its target, so a theme that overrides the
   target overrides the alias too.
3. **The contrast pairs** are declared in `design/contrast.json`, each an
   ink, a ground and its minimum: 4.5 for text, 3 for large text and marks.
   `tokens check` reads them in the base and in every theme, so
   `tools/tokens` stays generic.
4. **The check of the rendered output runs at the end of `site render`,**
   not as a command of its own. It also runs on the preview's render, which
   draws no cards, so there it does not ask for card files.
5. **The preview renders on demand.** Before serving a page, it renders
   again if any watched source is newer than the last render. It watches
   `entries/`, `design/`, `site/`, `wheel/`, `faces/` and `vendor/wff_web/`. Its port is 8460 unless `--port` says otherwise. It
   listens on Babbie's tailnet address and on loopback, and never on a
   public interface. Each connection has a thread of its own, waits at most
   five seconds for its request, and reads at most 8 KiB of it. It answers
   reads alone, and serves nothing outside its render.
6. **The cards.**
   - **An entry's card:** 1200 × 630 px, on true black, with the face drawn
     at 520 px beside the site's name, the entry's number and its name. The
     face is drawn at 10:09:15 UTC on the entry's `published` date, with its
     manifest's sample data, so the card is the same on every render.
   - **The mark's card:** on the paper ground, at `/card.png`, for every
     page that is not an entry.

   `render` writes a jobs file and runs `node tools/frames/cards.mjs`.
7. **Chromium's full build for anything with text.** Chromium's headless
   shell on Babbie refuses `@font-face` sources, and Babbie has no system
   fonts. So `cards.mjs` and `pack.mjs` launch Playwright's full Chromium
   (`channel: "chromium"`), which loads the site's own fonts. The face
   module's test stays on the headless shell, like face-code's proof test:
   it reads no text, and tests what is shown by display and `hidden`. No
   machine change is needed.
8. **A face serves what drawing it needs, and not its preview still.**
   Every kept package carries a still of the face, the resource `preview`.
   So `render` copies of a face's tree its XML, its strings, and every
   image and font but `preview`, unless the XML itself names `preview`. It
   writes a `resources.json` that lists just those. Every other resource is
   kept, since a face's XML may name one by an expression. The still stays
   in the repository's kept face, which face-code's form binds.
9. **A face is served only once its entry is published.** A working of
   `site/wheel/` may name a kept face before that. Until the entry exists,
   the working shows its name and line alone: no face is drawn, no tree is
   served, and the face has no twin and no line in `llms.txt` or the feed.
   The preview's specimen is the one exception: it draws the faces
   `design/specimen/faces.txt` names, with the sample data written in
   `specimen.html`.
10. **One page template, the rest in Rust.** `site/templates/page.html` is
    the frame, with `{{key}}` places. Every place must be filled, and every
    value must have a place. The pages' markup is written by `render.rs`.
    The words live in `site/copy/*.md`, `site/wheel/` and
    `site/glossary.toml`, so they change without code.
11. **Fonts as Fontsource subsets them.** Babbie has no font tools, so the
    subsets are Fontsource's: Latin for both families, and IBM Plex Mono's
    Cyrillic subset, which carries the numero sign (`№`) set before each
    entry's number. The stylesheet loads each file by its unicode range.
    A scholarly transliteration is set wherever the subsets can compose its
    marks; `design/fonts/README.md` says which those are.
12. **`publish` is pentaxis93.dev's.** `publish.rs`, `git.rs` and
    `radicle.rs`, with their tests, are ported from the pentaxis93.dev
    repository (MIT, the same owner). It renders with this site's `render`
    and its cards, and removes the render's mark file before it commits.
13. **Links.**
    - A link within the site is root-relative, so it works under the derived
      address, the label and the domain alike.
    - The canonical address and the card's address are absolute, under
      `https://escapewheel.org`.
    - A link into the repository goes through the Explorer, by the form the
      spec gives.
14. **The render's mark.** `render` writes `.site-render` into its output,
    and refuses a non-empty directory without it. So a render never mixes
    with files it did not make.
15. **Everything is in the Wheel's order.** The map lists the arcs in
    order, an arc's page lists its workings in order, and the entries follow
    their numbers from #0. The sitemap and `llms.txt` follow the same path.
    The feed alone lists the highest number first, as feeds do.
16. **No CI configuration.** `bin/check` runs on Babbie before each commit.
17. **A face's canvas is the dial's shown size times the device pixel
    ratio.** On an entry the dial shows at the watch's size, so this is the
    watch's pixel size times the ratio. A small dial on the map or an arc's
    page draws at its own small size. The canvas follows the dial when the
    window or a phone turns.
18. **A link in the copy or a section** goes to an `https`, `http` or
    `mailto` address, or within the site. `site check` refuses any other
    scheme, such as `javascript:`.
19. **An arc is a pair of files,** `site/wheel/<n>-<arc>.toml` and `.md`,
    numbered from 0 with no gap: the Hub is 0 and Pantheons I to IV are 1
    to 4. The code calls an arc a `Part`. The `.toml` holds `label`, `name`
    and `theme`, and the arc's workings in `[[set]]` tables, in order. A set
    may hold `group` (a heading over it and the sets after it, as a pass of
    the Hub), `heading`, `text` and its `[[set.working]]` tables. A working
    holds `name`, and may hold `line` and `face`. The `.md` is the arc's
    telling.
20. **The glossary links itself.** `site/glossary.toml` holds `[[term]]`
    tables, each with `name`, `forms` and `definition`. The first use of a
    term in each section, telling, line or definition links to the term's
    anchor on `/glossary/`. (Superseded on 2026-12-01 by the operator's
    decision that a term links once on each page, at its first use there;
    see the design's "The glossary's links".) A form is matched exactly, as whole words, the
    longest first. Nothing is linked inside a link, a heading, code or a
    block quote, nor within the term's own definition. A term's anchor is
    its name in lowercase with its marks dropped, and each run of other
    characters a hyphen. Each term ends with its locators, the pages that
    use it.
21. **Every page has a Markdown twin,** `index.md` beside its `index.html`,
    named in the page's head as its `text/markdown` alternate. `/llms.txt`
    lists the twins in the path's order. A link in a twin goes to the twin
    of the page it names. The specimen and the page for a missing address
    have no twin.
22. **An entry whose face's code is not kept** passes `site check`, with no
    face and no prayer. The preview renders it with an empty dial well and
    a line saying so. `site render` for publishing refuses it, since a
    face's code is its identity.
23. **`entry.toml` holds four facts and no other field:** `number`, `name`,
    `face` and `published`, a date alone. `published` dates the entry in the
    feed and the sitemap, and nothing in the output comes from the time of
    the build.

## File structure

```text
.gitattributes                    * -text (1.1)
.gitignore                        + /.claude/ and /.gc/ (1.1)
Cargo.toml                        workspace: + tools/tokens (1.1), + tools/site (2.1)
tools/tokens/                     Cargo.toml, src/lib.rs, src/main.rs (1.1)
design/tokens.json                every token, light colours (1.2)
design/tokens.dark.json           the dark theme's colours (1.2)
design/contrast.json              the ink-on-ground pairs (1.2)
design/fonts/                     seven WOFF2 subsets, two OFL texts, README.md (1.2)
design/components/*.css           base, frame, rule, well, entry, data, home, wheel,
                                  glossary, specimen (1.3)
design/mark.svg, mark-small.svg   the mark, and its small drawing (1.3)
design/README.md                  the design system's own guide (1.3)
design/specimen/                  specimen.html, faces.txt (2.2)
site/site.toml                    origin, repository, description, founded (2.1)
site/wheel/                       the arcs: <n>-<arc>.toml and .md (2.1)
site/glossary.toml                the glossary's terms (2.1)
site/templates/page.html          the page frame (2.2)
site/copy/                        home.md, method.md, colophon.md (2.2)
site/face.js                      the face module (2.2; tested in 2.4)
wheel/                            manifest, .gitattributes, docs/README.md (2.1)
tools/site/                       Cargo.toml, src/*.rs, tests/*.rs (2.1 to 2.3)
tools/frames/                     serve.mjs, cards.mjs, test-site.mjs, pack.mjs (2.4)
bin/check                         every check (2.5)
README.md, docs/site.md           what the repository is, and the routes (2.5)
entries/0-salt-and-void/          #0 (3.1)
wheel/<sha256>.xml                Salt & Void's prayer (3.1)
.weforge/                         config.toml, pages.toml (5.4, 5.5)
```

## Parts, in order

### Part 1: the design system (escapewheel.org)

The part's change: `tools/tokens` and `design/`'s tokens, contrast pairs,
fonts, components and mark. This plan and the spec reach `main` with it.
It is complete when its patch has merged.

#### Task 1.1: the tokens compiler

- [x] **Build `tools/tokens`,** a library and a command that know nothing of
  any site.

**Files:** `.gitattributes`, `.gitignore`, `Cargo.toml` (the workspace's
members), `tools/tokens/Cargo.toml`, `tools/tokens/src/lib.rs`,
`tools/tokens/src/main.rs`.

**Intent:**

- `.gitattributes` holds `* -text`. Git then never rewrites line endings in
  a face's XML or a prayer, either of which would change its hash and so its
  identity.
- `.gitignore` leaves out `/.claude/` and `/.gc/`, a session's own folders,
  since `site publish` refuses a checkout with untracked files.
- The library reads the subset of the Design Tokens format the system uses:
  the types `color`, `dimension`, `duration`, `fontFamily`, `fontWeight` and
  `number`, groups that pass their `$type` down, and aliases written
  `{group.token}`. It writes CSS custom properties, the base under `:root`
  and each theme under its media query. It computes WCAG contrast.
- The command has two forms, and exits 0 when done, 1 when the tokens, the
  pairs or their contrast are at fault, and 2 when it cannot run:

  ```text
  tokens css <tokens.json> [--dark <tokens.json>] [--out <file>]
  tokens check <tokens.json> [--dark <tokens.json>] --pairs <pairs.json>
  ```

**Checks:** the library's tests, written first, on made-up token files:
every type and alias is read; each fault is named; the base and a theme are
written; a theme overrides only what the base has; the ratio matches WCAG's;
the contrast check reads each theme and follows aliases; a pair needs every
field.

#### Task 1.2: the tokens, the contrast pairs and the fonts

- [x] **Write the system's values and fetch its fonts.**

**Files:** `design/tokens.json`, `design/tokens.dark.json`,
`design/contrast.json`, `design/fonts/` (the WOFF2 subsets, the two licence
texts and `README.md`).

**Intent:** the tokens hold colour, type, space, the dial's geometry and the
beat, as the spec's section on the look sets them. The contrast file
declares every ink-on-ground pair the components use. Each font file is
fetched once from its pinned Fontsource release, and `design/fonts/README.md`
records its source and SHA-256.

**Checks:**

```sh
target/bin/tokens check design/tokens.json --dark design/tokens.dark.json --pairs design/contrast.json
sha256sum design/fonts/*      # each line matches design/fonts/README.md
```

#### Task 1.3: the components and the mark

- [x] **Draw the components and the mark.**

**Files:** `design/components/*.css`, `design/mark.svg`,
`design/mark-small.svg`, `design/README.md`.

**Intent:**

- A component is one file, read in name order after the tokens' CSS, and
  built on the tokens' custom properties alone: the base (the fonts and the
  page's ground), the page frame, the minute-track rule, the dial well, the
  entry, the data list, the home page, the Wheel's map and working lists,
  the glossary, and the specimen's own layout.
- The mark is a fifteen-tooth escape wheel drawn in `currentColor`. Its
  small drawing is a solid wheel for 32 px and under, the page's head and
  the browser's tab, and carries the ink of both themes itself.
- `design/README.md` tells how to change a token and add a component.

**Checks:** the part's checks. The part's patch then opens from
`sigil-library`, carrying the spec and this plan, and merges on review.

### Part 2: the site program and the general part (escapewheel.org)

The part's change: `tools/site`, the site's sources for every page that is
not an entry, the empty Escape Wheel, the browser scripts, `bin/check` and
the write-up. It is complete when its patch has merged.

#### Task 2.1: the sources and their check

- [x] **Read the site's sources and prove their rules,** in `site check`.

**Files:** `Cargo.toml` (the workspace's members), `tools/site/Cargo.toml`,
`tools/site/src/lib.rs`, `main.rs`, `source.rs`, `check.rs`, `markdown.rs`,
`html.rs`; `tools/site/tests/check.rs`, `tests/common/mod.rs`;
`site/site.toml`, `site/wheel/`, `site/glossary.toml`; `wheel/manifest`,
`wheel/.gitattributes`, `wheel/docs/README.md`.

**Intent:** `source.rs` reads the settings, the entries, each entry's face,
the Escape Wheel's manifest, the arcs and the glossary. `markdown.rs` holds
the one rule on text: CommonMark with no raw HTML and no images, and the
link schemes of Decision 18. `check.rs` proves that:

- an entry's directory is named by its `number` and `face`, as
  `0-salt-and-void`, no two entries share a number, `entry.toml` holds only
  its four facts, and `published` is a date alone;
- an entry's section files come from the closed list, in this order on the
  page: `function.md`, `synthesis.md`, `formulation.md`, `crafting.md`,
  `reflections.md`, `field-notes.md`, each text alone;
- an entry's name is its face's, as the face's manifest gives it, and the
  face's tree is faithful to its package (`face-unpack`'s check);
- each published face's prayer is in the wheel, byte for byte that face's
  `watchface.xml`, named by its SHA-256, and the wheel holds no file the
  manifest does not list;
- the manifest lists the prayers in entry order, each under its entry's
  name, and keeps Prayer Wheel's rules: one prayer to a line as hash, two
  spaces, name; no blank line; no hash or name twice; a plain name; line
  feeds alone;
- the arcs come in pairs numbered from 0 with no gap, each with only its
  fields, plain lines and text alone, with no two anchors alike on its page
  and no two arcs sharing a name in the site's paths;
- no face is named by two workings, a working names a face by its plain
  name, and every entry's face is named by exactly one working, so every
  entry has its place in the Wheel;
- the glossary's terms, anchors and forms are each unique, every term has a
  form, and every definition is text alone;
- the copy is text alone and does not set its page's own title.

Zero entries and an empty wheel are valid.

**Checks:** `tools/site/tests/check.rs`, written first: one made-up site
that breaks each rule and one that passes, on the fixture of
`tests/common/mod.rs` (the repository's own templates, copy and design
system with kept faces, an empty wheel and no entries). The repository's own
arcs pass. `target/bin/site check` prints
`site check: <n> entries, every rule holds`.

#### Task 2.2: the render and its output check

- [x] **Render the site from the checked sources,** deterministically, and
  check what is rendered.

**Files:** `tools/site/src/render.rs`, `output.rs`;
`tools/site/tests/render.rs`; `site/templates/page.html`, `site/copy/home.md`,
`method.md`, `colophon.md`; `site/face.js`; `design/specimen/specimen.html`,
`faces.txt`.

**Intent:** `site render --out <dir>` writes one path, read in order.

- **`/`:** the concepts the Wheel rests on, then the map, headed "The Arcs":
  each arc's row with its label, name and theme, linked to its page, with a
  small live face for each of its workings' published entries.
- **`/wheel/<arc>/`:** an arc's telling, then its workings in order, grouped
  as the arc groups them. A working shows its name and its line. A working
  with a published entry also shows its face, drawn live, and links to the
  entry. The foot row names the arc before and after; the last arc's leads
  on to the method.
- **`/method/`:** the method on one page. It is linked from every page's
  footer beside the arcs and listed in the sitemap and `llms.txt`, and is
  not in the main navigation.
- **`/entries/<n>-<face>/`:** the entry's head (number, name, the working's
  line, its place in the Wheel, the day published), the large dial well
  with the Always-on switch, the data list (the face's code, its prayer's
  hash, the renderer's commit), the released sections in their fixed order,
  and the foot row naming the neighbouring entries and the entry's place.
- **`/glossary/`** (Decision 20) and **`/colophon/`.**
- **`/feed.xml`,** an Atom feed carrying each entry's released sections in
  full; **`/sitemap.xml`;** **`/404.html`,** which leads back to the map;
  **`/llms.txt`** and the twins (Decision 21).
- **`/assets/`:** the stylesheet (the tokens' CSS, then every component),
  `face.js`, the wff_web bundle, the mark and the fonts. **`/faces/<face>/`:**
  each published entry's face (Decision 8).

The main navigation names the Wheel, the glossary, the colophon and the
feed. The preview's render adds the specimen at `/design/` and draws no
cards.

`site/face.js` draws every face on a page: on the viewer's own clock, with
the manifest's sample data where a browser has no source, stopped while
off-screen, and once a minute under reduced motion. The Always-on switch
sits under an entry's and the specimen's wells, toggles wff_web's ambient
mode and redraws at once. Without script, or when drawing fails, the well
keeps its one line with a link to the code. There is no still fallback.

`output.rs` proves of the output that every internal link resolves, every
fragment finds its anchor, nothing is fetched from another host, every page
has exactly one title and names a card that exists, and a twin links to a
page's twin where the page has one.

**Checks:** `tools/site/tests/render.rs`, written first, with cards drawn as
made-up files: an empty site renders; two renders are alike byte for byte;
an entry's page carries its facts, links and sections; a face serves only
what drawing it needs; the preview adds the specimen and draws no cards; a
directory it did not make is refused; a source problem stops the render; the
path runs from the map to the method; every page has its twin and `llms.txt`
lists them; the feed, the sitemap and the missing page; the glossary's
links, locators and anchors; an arc's passes and strands; a face named but
not published shows nothing of itself; an entry whose code is not kept is
not published.

#### Task 2.3: the commands: preview and publish

- [x] **Serve the preview, and publish canonical `main` to `pages`.**

**Files:** `tools/site/src/preview.rs`, `publish.rs`, `git.rs`, `radicle.rs`,
`main.rs`; `tools/site/tests/publish.rs`.

**Intent:**

- `site preview [--port <n>]` renders the working tree into
  `target/preview/` and serves it as Decision 5 says. It runs in the
  foreground and is not a standing service.
- `site publish` needs a clean checkout at the seed's canonical `main`. It
  renders that commit, not the working tree, commits the rendering to
  `pages` as `Publish main at <commit>`, pushes it, and confirms that the
  seed serves it. The first publish is an orphan commit and each later one
  its child. It refuses uncommitted or untracked files, a checkout on
  `pages`, a `main` that is behind, ahead of or apart from the seed's, an
  identity without the rule for `refs/heads/pages`, a seed it cannot read,
  and a `pages` that has diverged. A refused publish changes nothing.
- `site` exits 0 when done, 1 when the sources or the publish are at fault,
  and 2 when it cannot run.

**Checks:** `tools/site/tests/publish.rs`, against real Git repositories
standing in for the checkout, its node and the seed, with `rad` faked;
`radicle.rs`'s and `preview.rs`'s own tests. Then the preview is tried once
on Babbie: it answers on the tailnet address and on 127.0.0.1.

#### Task 2.4: the browser side: cards, the face module's test and the pack

- [x] **Draw the cards, test the face module, and shoot the review pack.**

**Files:** `tools/frames/serve.mjs`, `cards.mjs`, `test-site.mjs`,
`pack.mjs`.

**Intent:**

- `serve.mjs` is a static server on 127.0.0.1 for the other three.
- `cards.mjs <rendered site> <jobs.json>` draws the cards of Decision 6
  into a rendered site. `site render` runs it, and the preview never does.
- `test-site.mjs` tests `site/face.js` on wff_web's own fixtures
  (`proof/test/`).
- `pack.mjs <rendered site> <out folder>` shoots every page, and the
  specimen when the preview rendered it, at 390 px and 1280 px wide in both
  themes, into a folder outside the repository. Its stills are for review
  and are never site content.

**Checks:** `node tools/frames/test-site.mjs` proves that a face draws; its
canvas follows the dial's size; a face off-screen stops drawing; under
reduced motion a face holds its instant; the switch toggles always-on and
redraws at once, and is hidden until the face is drawn; a face that cannot
be drawn keeps its note; and no page of the rendered site scrolls sideways
at a phone's width. Two renders with cards compare alike with `diff -r`.

#### Task 2.5: `bin/check`, the README and the routes

- [x] **Run every check from one script, and write up the routes.**

**Files:** `bin/check` (executable), `README.md`, `docs/site.md`.

**Intent:** `bin/check` runs, from the repository's root and in order: the
formatting, the lints and every Rust test; the sitting script's tests; the
frames' install; the tokens' contrast; `site check`; two renders compared
byte for byte, cards included; the face module's test and the proof page's
test. The README says what the repository is, its layout and its commands.
`docs/site.md` gives the routes: an entry's files, drafting an entry, the
preview, publishing, and going public.

**Checks:** `bin/check` ends with `bin/check: everything passes`. The part's
patch then opens and merges on review.

### Part 3: the launch: #0, its prayer and the operator's review (escapewheel.org)

The part's change: entry #0 and Salt & Void's prayer, and whatever the
operator's judgment at the preview changes. It is complete when the operator
has judged the general part and #0 good enough, and its patch has merged at
their word.

#### Task 3.1: #0's entry and its prayer [operator's word]

- [x] **Write entry #0 and add its prayer to the Escape Wheel.**

**Files:** `entries/0-salt-and-void/entry.toml` and one file for each
released section; `wheel/<sha256>.xml`; `wheel/manifest`.

**Intent:** the liaison gives the text of each section the operator
released, and nothing else of their notes is written. `entry.toml` holds:

```toml
number = 0
name = "Salt & Void"
face = "salt-and-void"
published = <the day the entry goes up, as YYYY-MM-DD>
```

A section not released has no file. The statement of intent is a block
quote in `formulation.md`, and appears nowhere else. The prayer is the
face's XML, byte for byte:

```sh
h=$(sha256sum faces/salt-and-void/face/watchface.xml | cut -d' ' -f1)
cp faces/salt-and-void/face/watchface.xml "wheel/$h.xml"
printf '%s  %s\n' "$h" "Salt & Void" > wheel/manifest
```

The Hub's file, `site/wheel/0-hub.toml`, names `salt-and-void` as the face
of its working, which gives #0 its place in the Wheel.

**Checks:** `bin/check`, with `site check: 1 entries, every rule holds`.

#### Task 3.2: the operator's review at the preview [operator's eye]

- [ ] **Show the operator the general part and #0, live, until they judge
  both good enough.**

**Intent:**

- Start the preview with `target/bin/site preview`, after
  `sh tools/build-tool.sh site`. Give the liaison its address,
  `http://<Babbie's tailnet address>:8460/`, and the `ssh -L` route from
  `docs/site.md`.
- Shoot the review pack with
  `node tools/frames/pack.mjs target/preview <a folder outside the repository>`,
  and give the liaison its path.
- Make what comes back in the sources: the words in `site/copy/`,
  `site/wheel/` and `site/glossary.toml`; the look in `design/`; the pages
  in `tools/site`, each with its test; #0's text only as the operator gives
  it. The preview renders again on the next page asked for.
- Stop the preview when the operator has seen it.

The spec states what the site is once judged. This plan and the spec are
kept true to the code in the same commits that change it.

**Checks:** `bin/check` before each commit.

#### Task 3.3: the merge [operator's word]

- [ ] **Open the part's patch and, at the operator's word, merge it.** The
  repository is still private.

### Part 4: the Wheel's documentation (escapewheel.org)

Not made. `site/wheel/` is the one home of the Wheel's topology: the site
renders its arcs from it, and the colophon links to it in the repository.

#### Task 4.1: not made

- [x] **Not made:** `site/wheel/` holds the topology.

### Part 5: deploy (escapewheel.org)

Every task here is labelled **deploy**. The part is complete when
`https://escapewheel.org/` serves the site from Pages with #0 drawn live.

The public escapewheel.org is a fresh root: a new Radicle repository whose
history begins with one commit, the clean tree of `main` once Part 3 has
merged. The present repository keeps its full history private on Babbie as
the archive and is never made public.
Its branches, its patches, `refs/weforge/proposals/*` and the local preview
branch stay behind in it. Going public waits on the operator's word.

Throughout, `<RID>` is the new repository's ID, which `rad init` gives in
Task 5.1. A session does on Babbie everything that needs no act only the
operator can do; the operator's hand is kept for that act, and for anything
on their own computers.

#### Task 5.1: the fresh root, and the check before going public [deploy]

- [ ] **Make the new repository from the clean tree, privately, and read
  everything that would publish.**

**Intent:** the tree is `main`'s, exported with no history:

```sh
git -C <archive checkout> archive main | tar -x -C <fresh>
cd <fresh>
git init -b main
git add -A
git commit -m "escapewheel.org"
rad init --private --name escapewheel.org --default-branch main \
  --description "A horological grimoire"
```

`rad init` gives `<RID>`. Every place in the tree that names the
repository for its public role names `<RID>`: `site/site.toml`'s
`repository`, the specs' and plans' Home lines and Explorer links, the
Pages records below, and the tests that pin the repository's address. The
archive's ID is named nowhere in the tree. The one commit is amended with
these changes, `bin/check` passes on it, and it is pushed to the private
repository as its only commit:

```sh
git grep -l <archive's ID> | xargs sed -i 's/<archive's ID>/<RID without rad:>/g'
bin/check
git commit -a --amend --no-edit
git push rad main --force
```

The check then reads everything the new repository would publish: its one
commit's tree and message, its identity document, and every ref it holds,
which is `main` alone. It reads them against the Global Constraints, and a
person reads every file under `faces/*/evidence/`. Every directory under
`faces/` is a Wheel working the operator has named. The computers' names
are fine to publish; the watch's time zone is not, and no manifest records
it. A finding is reported to the Mayor by its file, never by its text.

```sh
rad inspect --refs
git ls-tree -r --name-only main
git log --format='%H %s' main
```

**Checks:** `git rev-list --count main` is `1`; `rad inspect --visibility`
is `private`; `git grep <archive's ID>` finds nothing; the
check reports "clear".

#### Task 5.2: go public [deploy] [operator's word]

- [ ] **Make the new repository public,** at the operator's word and only
  after Task 5.1 reported "clear".

```sh
rad id update --visibility public --title "Make escapewheel.org public" \
  --description "The operator's word to go public, after the check before going public"
rad sync --announce
rad inspect --visibility
```

Expected: `public`, under `<RID>`. The archive stays private.

#### Task 5.3: registration [deploy] [operator's word]

- [ ] **Register the new repository with WeForge.** A session on
  Babbie runs `weforge init` there, whose node is the new repository's
  delegate, at the operator's word; it writes `.weforge/config.toml`
  (commons ADR 0009) with `[forge]` and `seed = "seed.weforge.build"`, which
  lands on `main` with `.weforge/pages.toml` (Task 5.4). The operator's hand
  is kept for any step that needs their own credential and that a session
  cannot take. `weforge status` then reports `Registered: yes` for `<RID>`.

#### Task 5.4: Pages at its WeForge addresses [deploy]

- [ ] **Serve the site from Pages at its derived address and at
  `https://escapewheel.weforge.page/`.**

**Intent:**

- The new identity gains the canonical rule for `refs/heads/pages`:

  ```sh
  rules='{"refs/heads/pages": {"allow": "delegates", "threshold": 1}}'
  rad id update --title "Configure pages canonical branch" --payload xyz.radicle.crefs rules "$rules"
  rad sync --announce
  ```

- `main` gains `.weforge/pages.toml`:

  ```toml
  enabled = true
  label = "escapewheel"
  ```

- #0's `published` is the day the site first serves it.
- The first publish runs from a clean checkout of the seed's `main` of
  `<RID>`:

  ```sh
  (cd tools/frames && corepack pnpm install --frozen-lockfile)
  sh tools/build-tool.sh site
  target/bin/site publish
  ```

**Checks:** `site publish` prints
`published main at <commit> as pages <commit>`. After Pages' poll of five
minutes, `https://pages.weforge.build/status/<RID>.json` lists the derived
address and `escapewheel.weforge.page` as serving, #0's page draws the face
live, and a missing address answers the site's `404.html` with status 404.
The Explorer links on #0's page and on the colophon are opened once in a
browser, since the Explorer answers 200 for any path and only a browser
shows whether a link lands on `<RID>`.

#### Task 5.5: the domain [deploy] [operator's hand]

- [ ] **Point escapewheel.org at Pages.**

**Intent:** the operator sets these records at the registrar, the one act
here that is theirs alone:

| Name | Type | Value |
|---|---|---|
| `_git-pages-repository.escapewheel.org` | TXT | `https://seed.weforge.build/<RID without rad:>.git` |
| `escapewheel.org` | A | `65.109.66.251` |
| `escapewheel.org` | AAAA | `2a01:4f9:5a:434a::10` |
| `www.escapewheel.org` | CNAME | `pages.weforge.build.` |
| `_git-pages-repository.www.escapewheel.org` | TXT | `https://seed.weforge.build/<RID without rad:>.git` |

Only once the apex's records resolve does `pages.toml` gain
`domains = ["escapewheel.org"]`, by a patch merged on review, and
`target/bin/site publish` runs. A domain declared before its records exist
waits on resolvers' cached absence. `www.escapewheel.org` joins `domains`
once its own records resolve; the apex alone closes the change.

**Checks:**

```sh
dig +short TXT _git-pages-repository.escapewheel.org
dig +short A escapewheel.org
dig +short AAAA escapewheel.org
```

Then `https://escapewheel.org/` serves the site with #0 drawn live, and the
status document lists the domain as serving.

## Notes for the Mayor

- **No machine change is asked.** Babbie has no system fonts, and the site
  needs none (Decision 7).
- **The Hub names every kept face.** `site/wheel/0-hub.toml` names six
  faces, each kept under `faces/`, and only the entries on `main` are
  served. The fresh root publishes every kept face's code and the arcs'
  files with its one commit; the operator's word to go public covers them.
- **The fresh root publishes one commit and nothing else.** The archive's
  history, branches, patches and proposals never reach the new repository,
  so Task 5.1 reads one tree, one message and one identity.
- **The sitting kit on Oreb is a copy.** Its new prompts reach it when a
  session packs a new kit on Babbie and the operator installs it.
- **Parts 3 and 5 wait on the operator** through the liaison: the merge,
  going public, registration's word and the records.
