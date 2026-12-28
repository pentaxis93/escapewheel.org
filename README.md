# escapewheel.org

[escapewheel.org](https://escapewheel.org) is a horological grimoire, a
book of magic written in the dials of Wear OS watches and in songs.

A *working* begins with a wish, which names a single archetype.
Its letters, reduced by a rule, give a mark, or *sigil*.
The mark takes the form of a watch face and, in many workings, of a song
as well. In [Interval](https://escapewheel.org/entries/interval/), the
letters of *EACH NOTE DISTINCT* give the widths of nine bars across the
lower part of the dial. The bars light blue, one by one. In the song,
*Clear Across the Room*, the same letters give the number of words in
each line outside the refrain.

This repository holds the site's source, the faces themselves, and the
craft by which the workings are made. It also holds the Escape Wheel,
a prayer wheel in which each face's code is a prayer.


Under the [licenses](#license), the content, including the faces, the
entries, and the craft, is free to use and adapt with credit under
CC BY 4.0, the software is under MIT, and the fonts and the renderer
wff_web keep their own licenses.

## The craft and the style atlas

The [style atlas](craft/skills/pujie-sigils/references/style_atlas.md)
describes 47 traditions of clocks and watches, each with a recipe for
building a face in [Pujie Watch Faces](https://pujie.io), the watch-face
design app.

In the Italian night clock of the seventeenth century, № 18 in the
atlas, an oil lamp lights the hour numeral from behind. The numeral
travels across a painted sky, marking the minutes as it goes. The
recipe cuts a semicircular opening in the painted plate, sets the
minute marks along its rim, and gives the numeral half a turn in an
hour.

The eight parts of the atlas run from time told by shadow, water,
fire, and sand to the digital watch. Five choices can be made
independently of one another in a design, from the tradition that
gives the dial its forms to the way it carries a mark. A regulator's
separate dials for hours, minutes, and seconds, for instance, can take
the surface of porcelain, lacquer, or blued steel. Five standards of
craft and twelve ways of working in Watch Face Format, the watch's own
language for drawing a face, follow the recipes.

The atlas borrows the forms and ornament of a tradition. It leaves
sacred scripts and texts in their sacred use, and deities, sacred
figures, and named sacred diagrams with their traditions.

The atlas stands on its own. A designer or an agent can read and adapt
it for a face with or without a sigil. Building from its recipes takes
Pujie's app. An agent building a face also needs Pujie's Model Context
Protocol (MCP) connection, through which it operates the app, a phone
with AI assistants enabled in Pujie, and a Wear OS watch.

### The sound atlas

The [sound atlas](craft/skills/suno-sigils/references/sound_atlas.md)
does the same work for the singing voice. It describes 40 musical
grammars in six families, grouped by the place of the voice in the
music. In a work song the leader varies the call and the crew returns
a refrain. In a round the same tune enters again in another voice
while the first is still singing.

The atlas stands on its own as a reference for making a song. Each
recipe for [Suno](https://suno.com), the app that generates the music, is a
hypothesis.
The atlas marks places where the sound may depart from it. Generating
a song takes a Suno account, and the advanced controls in the recipes
need a plan that grants them.

### The agent skills

The *crafting circle* is the session in which the maker and the agents
work together. Four of its nine [Agent Skills](https://agentskills.io)
hold the making of a working.

- [Archetypal Correspondences](craft/skills/archetypal-correspondences/SKILL.md)
  formulates the wish.
- [Archetypal Invocation](craft/skills/archetypal-invocation/SKILL.md)
  reduces the statement to its mark, gives it to the two agents that
  render it, and places the working on the Wheel.
- [Pujie Sigils](craft/skills/pujie-sigils/SKILL.md) builds the face in
  Pujie's app and checks it through Pujie's renders; the operator sends it
  to the watch from there. Its last section records what the hardware,
  the connection to the phone, and Watch Face Format allow, down to
  which shapes can change as the watch runs.
- [Suno Sigils](craft/skills/suno-sigils/SKILL.md) makes the song and
  gives the listening tests by which a recording is kept.

The [five other skills](craft/README.md) open and close a circle, keep
observations made while a face is worn, and write the Field notes. The [map of the circle](craft/docs/workflows.md)
gives the skills that take part in each act.

The skills were written for a circle in Antigravity, in the private
repository `sigil-workings`. They read private working folders and
expect a checkout of this repository as a Git submodule at
`.agents/escapewheel.org`. The song's agent uses a paid Suno plan,
Suno's MCP tools, and a private service that keeps the recording.

Outside the circle the skills are best read and adapted. The plugin
manifests for Claude, Codex, and Gemini describe the circle as a whole.
Whether an agent harness installs the plugin from those manifests in
the `craft/` subdirectory has not been established.

### The site's voice and glossary

The [voice reference](craft/voice/voice.md) gives each rule of the
site's prose with its reason and a sentence on either side of the
rule. Its [companion](craft/voice/voice-passages.md) sets passages
side by side at the length of an entry's sections. The site's check
reads the rules it can test from the reference itself.

Two skills stand outside the circle. One
[edits the prose with its author](craft/voice/edit-escapewheel-prose/SKILL.md).
The other [checks the glossary against its sources](craft/glossary/glossary-pass/SKILL.md).
Both procedures can be adapted independently of the circle. As written,
the first draws on the site's revisions, and the second uses its
glossary and the `site` program.

## The site, the faces, and the Escape Wheel

### The entries

[The Wheel](https://escapewheel.org/wheel/) is a sequence of places,
or *stations*, at the center, the Hub, and in the four Quarters of
the compass. Several workings can share a station. At Strength,
Panthera names the strength of a tiger and Marrow names animal vitality.

A working's page is its *entry*. Of the 28 faces here, 27 have places
at the Hub. Unison's station is still unknown. Each entry shows its
face running to the browser's clock, gives the wish and the account
of its formulation, and holds the Field notes where there are any.
Sixteen entries have songs, free to hear beside the faces.

[Method](https://escapewheel.org/method/) gives the two ways of
reducing a wish to a mark. The [Philosophy essays](https://escapewheel.org/philosophy/)
give the Wheel's account of its practice, and the
[glossary](https://escapewheel.org/glossary/) gives 161 terms, with
sources for those borrowed from traditions. Each page of text has a
Markdown copy, and [llms.txt](https://escapewheel.org/llms.txt) indexes
the site for agents.

The [entries here](entries/) hold one section more. The *Morphology*
in each entry's `crafting.md` gives the rules by which the letters
entered the dial and, where there is a song, the music.
[Interval's Morphology](entries/interval/crafting.md) gives the
steps between the letters, the width of each bar, and the word counts
of the lyric. The site leaves this section in the source.

*The First Turn* is sold through [Approaches](https://escapewheel.org/approaches/)
as a ZIP file. It holds a printable listener's guide in PDF and plain
text, the seven songs of the Wheel's initial opening sequence, and a
playlist. Each song is free to hear on its entry.

The repository holds the lyrics and the
[editable HTML source of the listener's guide](guides/the-first-turn.html),
both under [CC BY 4.0](#license). The recordings are kept outside the
repository.


### A face on a screen, in an app, and on a watch

Each face has an address of its own, listed on
[Approaches](https://escapewheel.org/approaches/). At
[Interval's address](https://escapewheel.org/faces/interval/), for
instance, the dial runs alone on black. A spare phone or tablet left
at that address in full screen serves as a clock.

Each [kept face](faces/) is the contents of the package copied off the
watch, unpacked byte for byte, with the package's SHA-256 in its
manifest. The package itself, which Pujie built and signed, is not kept
([ADR 0043](docs/adr/0043-the-faces-packages-are-not-published.md)). Wear OS draws the face
from a description in XML, Watch Face Format (WFF) version 4, with
its images and any fonts it carries. The browser draws it from the
same description with a [pinned copy of wff_web](vendor/wff_web/README.md).
The [colophon](https://escapewheel.org/colophon/) says what stands
in for readings the browser lacks.

The [proof page](proof/index.html) draws any of the faces from a
local checkout, without a build, a watch, or Pujie. The
[commands below](#a-face-in-a-local-browser) give an example.

A maker of watch-face apps may adapt and ship a face, commercially
too, under [the face's license](#license). The maker builds
and signs a package from the unpacked `face/` tree.

[Installation](https://escapewheel.org/install/) gives the route to a
Wear OS watch through Pujie's public library, where every face here is
listed under the name pentaxis93: in Pujie's app, a search of the library
for that name leads to the maker's profile, which lists every face, and a
search for a face's own name finds that face.

### The Escape Wheel

The [Escape Wheel](wheel/docs/README.md) is a prayer wheel. Each of
its 28 prayers is the whole of one face's `watchface.xml`, named by
the SHA-256 digest of its bytes. The [manifest](wheel/manifest) gives
their order. The prayers of faces at the same station turn side by
side.

The prayers can be read here, and `site check` compares each with the
face's XML byte for byte. The separate
[Prayer Wheel](https://weforge.build/nodes/seed.weforge.build/rad:z3V6mdzcLjXgLXF8PJ9e7HXZFkLJw)
program turns them in memory. In the Wheel's own account, a page that
draws a face passes its prayer through the browser once.

### The design system

The site's [design system](design/README.md) can be used on another
site. Its design tokens give names and values to the colors, type,
spacing, and proportions of the page. The `tokens` program writes
them as CSS and checks the contrast of ink against ground in both
the light and dark themes. The program needs nothing of the Wheel.

The [components](design/components/) are built on the tokens alone.
Several style the Wheel's own pages, among them the entries and the
pages that show a face alone on black. The base stylesheet, the page
frame, and the minute-track rules serve any site. The base stylesheet
expects the fonts at `/assets/fonts/`.


## Source

This repository's source is on Radicle, at `rad:z3qzBQqJpzAQnQ1NRfUXxUT7eXNb6`;
read it at
<https://weforge.build/nodes/seed.weforge.build/rad:z3qzBQqJpzAQnQ1NRfUXxUT7eXNb6>,
or clone it without credentials from
<https://seed.weforge.build/z3qzBQqJpzAQnQ1NRfUXxUT7eXNb6.git>. Any copy of it
on GitHub is a read-only mirror of its main branch and tags. GitHub is not the
forge this repository is developed with: it takes no issues or pull requests.
Propose a change, or report a problem, with a patch or an issue on Radicle.

## Contact

pentaxis93, who made the Wheel and holds its copyright, reads
<a href="mailto:contact@escapewheel.org">contact@escapewheel.org</a> for questions
and word of what has been made with a face or the atlas. Anyone
without a [Radicle](#source) identity can also propose a change or
report a problem at that address.

## License

The repository is under two licenses, both granted by pentaxis93, who holds
its copyright: its content under [Creative Commons Attribution 4.0
International](LICENSE) (CC BY 4.0), and its code under the [MIT
License](LICENSE-CODE). The parts that others made keep their own licenses.
pentaxis93 chose the two on 18 December 2026 for this reason: CC BY 4.0 is
the standard open license for creative work, so anyone, the maker of a
watch-face app included, may use, adapt, and ship the faces, the entries,
and the craft, crediting their author; and MIT covers the software, as it
covers tesserine-commons.
[ADR 0039](docs/adr/0039-the-code-is-under-mit-the-content-under-cc-by-4-0-and-a-face-is-content.md)
records the decision.

A file is under the first of these that names it:

1. **Its maker's own license**, for a part made by others:
   - a text of the Wheel's library and its figures, `text.md` and the PNG
     files in `library/texts/<text>/`: the public domain, or the open license
     that the text's `text.toml` names;
   - the site's fonts in `design/fonts/` (`*.woff2`, `*.ttf`): the SIL Open
     Font License 1.1, whose texts are beside them;
   - a font a face carries, in `faces/<face>/face/assets/font/`: the
     license its face's `manifest.toml`
     names under `licence_fonts`, which is the SIL Open Font License 1.1
     for every font but Roboto, in Datum Zero, under the Apache License 2.0,
     whose text is in [docs/licenses/Apache-2.0.txt](docs/licenses/Apache-2.0.txt);
   - wff_web's bundle in `vendor/wff_web/dist/` and its fixtures in
     `proof/test/`, except `proof/test/moon-phase/`, which is this
     repository's own: wff_web's ISC License, copyright Patrick Auld, in
     [vendor/wff_web/LICENSE](vendor/wff_web/LICENSE);
   - the licenses' own texts: `LICENSE`, `LICENSE-CODE`,
     `docs/licenses/`, and those beside the parts above, each under its
     author's terms.
2. **MIT**, for the code: `bin/`; `tools/`, with its tests and their
   fixtures; `proof/`; the site's scripts (`site/*.js`), page template
   (`site/templates/`), and settings (`site/site.toml`); the design
   system's tokens (`design/tokens.json`, `design/tokens.dark.json`,
   `design/contrast.json`), components (`design/components/`), and specimen
   (`design/specimen/`); the craft's programs (`craft/bin/`, `craft/tools/`,
   and `book.py` and `round.sh` in `craft/docs/evidence/field-notes-voice/`);
   the record of wff_web's pin (`vendor/wff_web/COMMIT` and
   `vendor/wff_web/coverage.json`); and the build's and the repository's
   settings (`Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`,
   `.gitattributes`, `.gitignore`, and `.weforge/`).
3. **CC BY 4.0**, for the content, which is everything else: `entries/`,
   `faces/`, `wheel/`, `craft/`, `guides/`, `docs/`, the rest of `library/`,
   the site's copy
   (`site/copy/`), its studies (`site/studies/`), its Wheel (`site/wheel/`), its glossary and tags (the
   rest of `site/`), the mark and the icons in `design/`, and every other
   document, this README among them.

A quotation from another's work, credited where it stands, is its author's,
and neither license covers it. So is a library text: CC BY 4.0 covers the
records and lines the site sets around it, and not its words.

### A face's license

A face is content, under CC BY 4.0, whole: the Watch Face Format XML and
images unpacked from the package copied off the watch (`face/`), its
`manifest.toml`, and its evidence. Its XML
is code in kind, but it is the face itself, so it is licensed with the face;
the same XML in `wheel/`, as a prayer of the Escape Wheel, is content too.
The one exception is a font the face carries, which keeps its own license,
as the first rule above says.

CC BY 4.0 grants pentaxis93's rights in the face, and no trademark. Each
face's package was built and signed by Pujie, the app the face was made in,
whose name its identifier, signature, and strings carry, so the repository
keeps no package. A maker who ships a face
in their own app builds and signs its package themselves, from the face's
`face/` tree.

So anyone may use, share, adapt, and ship a face, in an app or otherwise,
commercially too, on CC BY 4.0's terms in [LICENSE](LICENSE). In short, one
who shares a face credits pentaxis93, links the license, keeps the notices
that come with the face, says whether they changed it, and adds no terms or
technical measures, such as a lock on copying, that stop others from doing
what the license allows. Each font goes with its own license. A credit in
this form serves: “Tincture” by pentaxis93, from
<https://escapewheel.org>, licensed under CC BY 4.0
(<https://creativecommons.org/licenses/by/4.0/>).

## Layout

| Path | What it holds |
|---|---|
| `entries/<face>/` | One published entry, with `entry.toml` and a Markdown file for each section; a song that answers a closed face takes its own name in place of the face's. `crafting.md` holds the Morphology, kept in the source alone. |
| `faces/<face>/` | One of the 28 kept WFF version 4 faces: its unpacked tree, its manifest with the package's SHA-256, and any evidence. [docs/face-code.md](docs/face-code.md) explains how a face is copied off the watch, and [docs/sitting-steps.md](docs/sitting-steps.md) gives the steps of a sitting, the session in which the copy is made. |
| `library/` | The Wheel's library of source texts: a directory for each text with its record, its words, and its figures. The shelves are `site/copy/library.md`. [docs/library.md](docs/library.md) gives the routine that fills a shelf, and [docs/site.md](docs/site.md#the-library) the files. |
| `site/studies/` | The Wheel's own [studies](docs/site.md#research), one file to each. |
| `wheel/` | The Escape Wheel's 28 prayers and their manifest, in [Prayer Wheel](https://weforge.build/nodes/seed.weforge.build/rad:z3V6mdzcLjXgLXF8PJ9e7HXZFkLJw)'s format ([wheel/docs/README.md](wheel/docs/README.md)). |
| `design/` | The design system's tokens, components, fonts, mark, icons, and specimen ([design/README.md](design/README.md)). |
| `guides/` | The editable HTML source of [The First Turn's listener's guide](guides/the-first-turn.html). |
| `site/` | The site's settings, page template, copy, glossary, and scripts for the faces, search, sharing, and statistics. `site.toml` names the paths at which the host serves audio and [counts](docs/site.md#statistics). `site/wheel/` gives the Hub and the four Quarters, their anchor seeds, passes, and stations in order. `site/insights/` holds the Wheel's [insights](docs/site.md#the-insights), one file to each. `site/tags.toml` gives the display forms of tags whose wording differs from their names in the source. |
| `tools/` | The Rust programs `tokens`, `site`, `song-release`, and `starter-kit`, the scripts `take-entry.sh` and `take-release.sh`, the browser driver that draws frames, and the tools that unpack, check, and measure faces. |
| `tools/course/` | The Guided Practice service, the tool for preparing a private edition, the database migrations, and the test fixture. [docs/course.md](docs/course.md) gives the release procedure. |
| `craft/` | The [style atlas](craft/skills/pujie-sigils/references/style_atlas.md), the [sound atlas](craft/skills/suno-sigils/references/sound_atlas.md), the circle's skills, the voice reference, the skills for editing prose and checking the glossary, and the craft's own rules and check ([craft/README.md](craft/README.md), [ADR 0025](docs/adr/0025-the-craft-is-kept-in-this-repository-and-a-commit-is-checked-by-the-rules-it-holds.md)). |
| `proof/`, `vendor/wff_web/` | The browser page that draws a kept face without a build, and the [pinned renderer](vendor/wff_web/README.md). |

## Commands

The commands below run from the repository's root.

### A face in a local browser

Python 3 can serve the checkout to a browser on the same machine.

```sh
python3 -m http.server 8000 --bind 127.0.0.1
```

While the server runs,
[the local proof of Interval](http://127.0.0.1:8000/proof/index.html?tree=../faces/interval/face&w=480&h=480)
draws the face at the watch's resolution. The `tree` parameter names
the unpacked face relative to `proof/`, and `w` and `h` give its width
and height in pixels. The control below the dial switches it to its
always-on form. [docs/face-code.md](docs/face-code.md) gives the other
modes of the proof.

### Local builds and checks

The Rust toolchain is pinned in `rust-toolchain.toml`. On an ordinary
host `tools/build-tool.sh` builds with Cargo and copies the executable
from `target/release/` to `target/bin/`. Babbie is the maintainer's
own host. There, `cargo` builds on a separate compute host, and the
same script fetches the executable back.

```sh
sh tools/build-tool.sh site            # target/bin/site
sh tools/build-tool.sh song-release    # target/bin/song-release
sh tools/build-tool.sh starter-kit     # target/bin/starter-kit
sh tools/build-tool.sh tokens          # target/bin/tokens

target/bin/site check                  # the sources and the site's voice
target/bin/site seal <name>            # a glossary term's seal
target/bin/site sources [<lineage>]    # the glossary's sources, by lineage
target/bin/site lenses [<id>]          # each lens, and the claims that meet on it
sh tools/glossary-links.sh list [<page>]  # the rendered site's term links
sh tools/glossary-links.sh diff [...]     # those a change makes or unmakes
target/bin/site song <file>            # whether a song may be placed, and its hash and size
python3 craft/bin/check                # the craft's own check

target/bin/tokens css design/tokens.json --dark design/tokens.dark.json --out target/tokens.css
target/bin/tokens check design/tokens.json --dark design/tokens.dark.json --pairs design/contrast.json
```

The craft's check needs Python 3 and Git. The glossary comparison
uses the local `HEAD` by default. Its `--published` option fetches
`pages` from the Radicle remote.

### Rendering and preview

A local rendering without the cards that accompany shared links
needs only the built `site` program. It includes the design specimen
at `/design/`. A local HTTP server can serve the result.

```sh
target/bin/site render --preview --out target/local-site
python3 -m http.server 8000 --bind 127.0.0.1 --directory target/local-site
```

The full rendering draws the cards with Node and Playwright's
Chromium. The preview server that follows changes to the source
needs a Tailscale address and listens there and on loopback. Its
optional audio directory supplies the MP3s that Git does not hold.
The check of a served song needs access to the live site.

```sh
target/bin/site render --out <dir>     # the site, with its cards
target/bin/site preview [--audio <dir>] # the preview, on the tailnet and loopback
target/bin/site song --served <entry>  # whether the live site serves an entry's song
```

[docs/site.md](docs/site.md) gives the routes for drafting an entry,
previewing the site, and publishing it.

### The repository checks

The full check runs from the public checkout. It needs the pinned
Rust toolchain, Node 24 with Corepack and pnpm, the Chromium builds
of the Playwright version pinned in `tools/frames/`, Python 3,
`ffmpeg`, `ffprobe`, and PostgreSQL. The runners can take the browsers,
the media tools, and the database tools from Nix at the pin in
`tools/song-release/ffmpeg-pin`. [AGENTS.md](AGENTS.md) gives the
prerequisites and, for a host without Nix, the browser installation
command.

```sh
bin/check                              # repository checks and the loopback browser fixture
sh tools/test/course-db.sh              # isolated PostgreSQL transaction checks
```

### Publishing and the maintainer's services

Publishing needs a clean checkout of the Radicle seed's canonical
`main` and a delegate's authority to publish. The command renders
that commit, pushes the result to `pages`, and checks it at the seed.

```sh
target/bin/site publish                # canonical main's rendering, to pages
```

[docs/new-entry.md](docs/new-entry.md) gives the maintainer's route
from the notice of a finished working to its entry on the site, and
[docs/insights.md](docs/insights.md) the pass that follows, which carries the
insights of the Wheel's formulations to the site.
`tools/take-entry.sh` and `tools/take-release.sh` need access to a private
repository: its deploy key at `~/.ssh/id_ed25519_workings`, checked against
the GitHub host keys in `/etc/github-mirrors/known_hosts`, or, until that
key is added at GitHub, the `gh` sign-in. Copying a new face from a watch
takes `adb`, the Android Debug Bridge, and a watch paired for wireless
debugging.

The release programs build locally. Their work for the Wheel needs
more than the checkout.

- `song-release` runs on Babbie with the maintainer's recordings,
  private services, and YouTube grant. [docs/song-release.md](docs/song-release.md)
  gives its operation, grant, and recovery.
- `starter-kit` assembles the guide and album outside the site from
  recordings kept outside Git. [docs/starter-kit.md](docs/starter-kit.md)
  gives the checks before release and the procedure for correction
  and withdrawal.
- A deployment of Guided Practice needs a private edition, a database,
  a mail service, and merchant access. [docs/course.md](docs/course.md)
  gives the procedure. The public site builds without that service.

## Decisions

The decisions of architecture that shape the site, its machinery and its
published form, are recorded in [docs/adr/](docs/adr/), by
[ADR 0001](docs/adr/0001-escapewheel-org-records-the-decisions-of-its-public-face-here.md).
The table lists every record, newest first; each title states the decision,
and the status says whether the record still binds. A decision made before
the records began is dated when it was made, so the dates do not follow the
numbers.

| ADR | Title | Date | Status |
| --- | --- | --- | --- |
| [0050](docs/adr/0050-the-wheel-s-own-research-is-published-as-studies-beside-the-library.md) | The Wheel's own research is published as studies, beside the Library | 2026-12-28; amended 2026-12-28 | Accepted, amended |
| [0049](docs/adr/0049-a-station-s-page-is-its-primer-and-a-harmonic-s-address-is-its-name.md) | A station's page is its primer, and a harmonic's address is its name | 2026-12-27 | Accepted |
| [0048](docs/adr/0048-an-insight-of-the-wheel-s-workings-is-a-record-of-its-own-shown-where-its-stations-stand.md) | An insight of the Wheel's workings is a record of its own, shown where its stations stand | 2026-12-23; amended 2026-12-27 | Accepted, amended |
| [0047](docs/adr/0047-a-song-may-answer-a-closed-face-as-a-working-of-its-own.md) | A song may answer a closed face, as a working of its own | 2026-12-23 | Accepted |
| [0046](docs/adr/0046-a-face-evokes-and-never-asks-the-wearer-to-act.md) | A face evokes and never asks the wearer to act | 2026-12-20 | Accepted |
| [0045](docs/adr/0045-a-correspondence-table-enters-by-admission-after-its-back-test.md) | A correspondence table enters by admission after its back test | 2026-12-19 and 2026-12-22 | Accepted |
| [0044](docs/adr/0044-the-wheel-keeps-a-library-of-its-source-texts.md) | The Wheel keeps a library of its source texts | 2026-12-19, 2026-12-20, and 2026-12-22; amended 2026-12-23 | Accepted, amended |
| [0043](docs/adr/0043-the-faces-packages-are-not-published.md) | The faces' packages are not published | 2026-12-20 | Accepted |
| [0042](docs/adr/0042-the-faces-are-found-in-pujie-s-library-by-one-search.md) | The faces are found in Pujie's library by one search | 2026-12-20; amended 2026-12-20 and 2026-12-21 | Accepted, amended |
| [0041](docs/adr/0041-pujie-may-be-named-wherever-it-helps-the-reader.md) | Pujie may be named wherever it helps the reader | 2026-12-19; amended 2026-12-20 | Accepted, amended |
| [0040](docs/adr/0040-pujie-is-named-on-the-installation-page-and-the-colophon-and-its-marks-nowhere.md) | Pujie is named on the Installation page and the colophon, and its marks nowhere | 2026-12-01; amended 2026-12-19 | Superseded |
| [0039](docs/adr/0039-the-code-is-under-mit-the-content-under-cc-by-4-0-and-a-face-is-content.md) | The code is under MIT, the content under CC BY 4.0, and a face is content | 2026-12-18; amended 2026-12-19, 2026-12-20, and 2026-12-22 | Accepted, amended |
| [0038](docs/adr/0038-the-glossary-excludes-lineages-by-an-ignore-list.md) | The glossary excludes lineages by an ignore list | 2026-12-17 | Accepted |
| [0037](docs/adr/0037-a-new-entry-follows-the-sealing-and-field-notes-close.md) | A new entry follows the sealing and Field Notes close | 2026-12-17; amended 2026-12-23 and 2026-12-25 | Accepted, amended |
| [0036](docs/adr/0036-published-entries-are-revised-under-change-warrant.md) | Published entries are living records revised under change warrant, with one empirical guard | 2026-12-16 | Accepted, amended |
| [0035](docs/adr/0035-passes-follow-their-traditions-native-sequence-across-three-tracks.md) | Passes follow their tradition's native sequence across three tracks | 2026-12-16 | Accepted, amended |
| [0034](docs/adr/0034-the-map-and-the-thread-are-separate.md) | The Map and the Thread are separate, and URLs carry no numbers | 2026-12-16 | Accepted, amended |
| [0033](docs/adr/0033-a-destination-s-metadata-is-claims-indexed-by-the-wheel-s-own-lenses.md) | A destination's metadata is claims that say where they come from, indexed by the Wheel's own lenses | 2026-12-16 | Accepted, amended |
| [0032](docs/adr/0032-cognitive-instructions-are-removed-from-published-pages.md) | Cognitive instructions are removed from published pages | 2026-12-16 | Accepted, amended |
| [0031](docs/adr/0031-an-entry-s-morphology-stays-in-its-source-and-no-surface-shows-it.md) | An entry's Morphology stays in its source, and no surface shows it | 2026-12-16 | Accepted |
| [0030](docs/adr/0030-guided-practice-has-a-separate-member-service-and-one-public-practice.md) | Guided Practice has a separate member service and one public practice | 2026-12-16; amended 2026-12-16 | Accepted, amended |
| [0029](docs/adr/0029-every-destination-carries-multi-resolution-metadata-in-toml.md) | Every destination carries typed metadata and takes its structural facts from the graph | 2026-12-15; amended 2026-12-16 and 2026-12-26 | Accepted, amended |
| [0028](docs/adr/0028-the-site-s-statistics-are-drawn-from-its-own-server-s-requests-and-identify-no-visitor.md) | The site's statistics are drawn from its own server's requests and identify no visitor | 2026-12-12; amended 2026-12-16 and 2026-12-19 | Accepted, amended |
| [0027](docs/adr/0027-best-practice-navigation-in-the-header-and-footer-is-the-top-priority.md) | Navigation is a priority throughout the site | 2026-12-14; amended 2026-12-15, 2026-12-16, and 2026-12-19 | Accepted, amended |
| [0026](docs/adr/0026-the-starter-kit-is-built-outside-the-public-site.md) | The starter kit is built outside the public site | 2026-12-12; amended 2026-12-15 and 2026-12-23 | Accepted, amended |
| [0025](docs/adr/0025-the-craft-is-kept-in-this-repository-and-a-commit-is-checked-by-the-rules-it-holds.md) | The craft is kept in this repository, and a commit is checked by the rules it holds | 2026-12-09 | Accepted |
| [0024](docs/adr/0024-the-craft-s-rules-are-kept-privately.md) | The craft's rules are kept privately | 2026-12-08 | Superseded |
| [0023](docs/adr/0023-a-song-goes-up-on-youtube-by-a-job-that-reads-the-live-site.md) | A song goes up on YouTube by a job that reads the live site | 2026-12-05, 2026-12-06, 2026-12-16, 2026-12-25 | Accepted, amended |
| [0022](docs/adr/0022-each-method-has-a-section-and-an-entrys-engine-links-to-it.md) | Each method has a section, and an entry's Engine links to it | 2026-12-07 | Superseded in part |
| [0021](docs/adr/0021-a-page-names-its-assets-by-their-bytes-and-publishing-keeps-earlier-sets.md) | A page names its assets by their bytes, and publishing keeps earlier sets | 2026-12-06 | Accepted |
| [0020](docs/adr/0020-the-footer-maps-every-page-and-repeats-the-header.md) | The footer maps every page and repeats the header | 2026-12-06 | Superseded |
| [0019](docs/adr/0019-the-home-page-is-the-operator-s-welcome-and-the-wheel-and-its-ideas-have-pages-of-their-own.md) | The home page opens with a playable working, and the Wheel and its ideas have pages of their own, including the Philosophy essays | 2026-12-06; amended 2026-12-07, 2026-12-08, 2026-12-13, 2026-12-14, and 2026-12-15, and 2026-12-16 | Accepted, amended |
| [0018](docs/adr/0018-an-entry-leads-with-its-art-and-its-text-opens-with-the-lyrics.md) | An entry leads with its art, and its text opens with the lyrics | 2026-12-05; amended 2026-12-06, 2026-12-07, 2026-12-08, 2026-12-12, 2026-12-15, and 2026-12-16 | Accepted, amended |
| [0017](docs/adr/0017-whether-a-working-clears-or-charges-is-said-once-by-the-strand-it-stands-in.md) | Whether a working clears or charges is said once, by the strand it stands in | 2026-12-05 | Superseded in part |
| [0016](docs/adr/0016-an-entry-proceeds-from-what-can-be-checked-to-what-was-observed-and-nothing-on-the-site-is-folded.md) | An entry proceeds from what can be checked to what was observed, and nothing on the site is folded | 2026-12-03 | Superseded in part |
| [0014](docs/adr/0014-the-site-keeps-nothing-that-is-no-longer-true.md) | The site keeps nothing that is no longer true | 2026-12-02; amended 2026-12-05, 2026-12-09, 2026-12-12, and 2026-12-16 | Accepted, amended |
| [0013](docs/adr/0013-a-face-of-the-wheel-is-a-sibling-at-its-station-or-has-no-station-yet.md) | A face of the Wheel is a sibling at its station, or has no station yet | 2026-12-02; amended 2026-12-16 and 2026-12-23 | Accepted, amended |
| [0011](docs/adr/0011-a-song-s-audio-is-kept-outside-the-repository-and-named-by-its-bytes.md) | A song's audio is kept outside the repository and named by its bytes | 2026-12-02; amended 2026-12-16 | Accepted, amended |
| [0010](docs/adr/0010-an-entry-leads-with-the-experience-and-folds-its-provenance.md) | An entry leads with the experience, and its provenance is folded | 2026-12-02 | Superseded in part |
| [0009](docs/adr/0009-agents-are-first-class-visitors-and-the-site-serves-them-at-full-depth.md) | Agents are first-class visitors, and the site serves them at full depth | 2026-12-02 | Accepted |
| [0008](docs/adr/0008-a-station-of-the-wheel-holds-its-faces-as-a-chord.md) | A station of the Wheel holds its faces as a chord | 2026-12-01; amended 2026-12-02 and 2026-12-08, and 2026-12-16 | Accepted, amended |
| [0006](docs/adr/0006-the-site-s-prose-is-american-english-in-an-erudite-register-with-the-serial-comma.md) | The site's prose is American English in an erudite register, with the serial comma | 2026-11-27 | Accepted, amended |
| [0005](docs/adr/0005-entries-are-numbered-in-the-wheel-s-order-from-zero.md) | Entries are numbered in the Wheel's order from zero | 2026-11-24 | Superseded in part |
| [0004](docs/adr/0004-a-face-is-kept-as-its-code-and-an-entry-draws-it-live-from-that-code.md) | A face is kept as its code, and an entry draws it live from that code | 2026-11-24, 2026-11-25; amended 2026-12-02 and 2026-12-20 | Accepted, amended |
| [0003](docs/adr/0003-the-site-is-the-wheel-s-sigil-library-and-the-notes-of-its-workings.md) | The site is the Wheel's sigil library and the notes of its workings | 2026-11-22, 2026-11-24; amended 2026-11-26, 2026-11-30, and 2026-12-14 | Accepted, amended |
| [0002](docs/adr/0002-machinery-built-for-escapewheel-org-is-written-in-rust.md) | Machinery built for escapewheel.org is written in Rust | 2026-12-01 | Accepted, amended |
| [0001](docs/adr/0001-escapewheel-org-records-the-decisions-of-its-public-face-here.md) | escapewheel.org records the decisions of its public face here | 2026-12-01 | Accepted, amended |
