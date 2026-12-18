# escapewheel.org

The source of [escapewheel.org](https://escapewheel.org), a horological
grimoire: the Wheel's sigil library, and the notes of its workings. Each working's watch face is kept as its own
Watch Face Format code and drawn live from that code in the browser. The same
repository keeps the Escape Wheel, a prayer wheel whose prayers are those
faces' code, and documents the Wheel itself.

## Source

This repository's source is on Radicle, at `rad:z3qzBQqJpzAQnQ1NRfUXxUT7eXNb6`;
read it at
<https://weforge.build/nodes/seed.weforge.build/rad:z3qzBQqJpzAQnQ1NRfUXxUT7eXNb6>.
GitHub holds a read-only mirror of its main branch and tags at
<https://github.com/pentaxis93/escapewheel.org>. GitHub is not the forge this
repository is developed with: it takes no issues or pull requests. Propose a
change, or report a problem, with a patch or an issue on Radicle.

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
   - the site's fonts in `design/fonts/` (`*.woff2`, `*.ttf`): the SIL Open
     Font License 1.1, whose texts are beside them;
   - a font a face carries, in `faces/<face>/face/assets/font/` and in the
     same face's `package.apk`: the license its face's `manifest.toml`
     names under `licence_fonts`, which is the SIL Open Font License 1.1
     for every font but Roboto, in Datum Zero, under the Apache License 2.0,
     whose text is in [docs/licenses/Apache-2.0.txt](docs/licenses/Apache-2.0.txt);
   - wff_web's bundle in `vendor/wff_web/dist/` and its fixtures in
     `proof/test/`: wff_web's ISC License, copyright Patrick Auld, in
     [vendor/wff_web/LICENSE](vendor/wff_web/LICENSE);
   - the licenses' own texts: `LICENSE`, `LICENSE-CODE`,
     `docs/licenses/`, and those beside the parts above, each under its
     author's terms.
2. **MIT**, for the code: `bin/`; `tools/`, with its tests and their
   fixtures; `proof/`; the site's scripts (`site/*.js`), page template
   (`site/templates/`), and settings (`site/site.toml`); the design
   system's tokens (`design/tokens.json`, `design/tokens.dark.json`,
   `design/contrast.json`), components (`design/components/`), and specimen
   (`design/specimen/`); the craft's programs (`craft/bin/`, and `book.py`
   and `round.sh` in `craft/docs/evidence/field-notes-voice/`); the record
   of wff_web's pin (`vendor/wff_web/COMMIT` and
   `vendor/wff_web/coverage.json`); and the build's and the repository's
   settings (`Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`,
   `.gitattributes`, `.gitignore`, and `.weforge/`).
3. **CC BY 4.0**, for the content, which is everything else: `entries/`,
   `faces/`, `wheel/`, `craft/`, `guides/`, `docs/`, the site's copy
   (`site/copy/`), its Wheel (`site/wheel/`), its glossary and tags (the
   rest of `site/`), the mark and the icons in `design/`, and every other
   document, this README among them.

A quotation from another's work, credited where it stands, is its author's,
and neither license covers it.

### A face's license

A face is content, under CC BY 4.0, whole: its package as copied off the
watch (`faces/<face>/package.apk`), the Watch Face Format XML and images
unpacked from it (`face/`), its `manifest.toml`, and its evidence. Its XML
is code in kind, but it is the face itself, so it is licensed with the face;
the same XML in `wheel/`, as a prayer of the Escape Wheel, is content too.
The one exception is a font the face carries, which keeps its own license,
as the first rule above says.

CC BY 4.0 grants pentaxis93's rights in the face, and no trademark. Each
package was built and signed by Pujie, the app the face was made in, whose
name its identifier, signature, and strings carry. A maker who ships a face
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
| `entries/<n>-<face>/` | One published entry: `entry.toml` and a Markdown file for each section it holds. |
| `faces/<face>/` | A kept face: its package, its unpacked tree, its manifest and its evidence. [docs/face-code.md](docs/face-code.md) explains how a face is copied off the watch, and [docs/sitting-steps.md](docs/sitting-steps.md) gives the steps of a sitting. |
| `wheel/` | The Escape Wheel, in [Prayer Wheel](https://weforge.build/nodes/seed.weforge.build/rad:z3V6mdzcLjXgLXF8PJ9e7HXZFkLJw)'s format ([wheel/docs/README.md](wheel/docs/README.md)). |
| `design/` | The design system: its tokens, components, fonts, mark, icons and specimen ([design/README.md](design/README.md)). |
| `guides/` | The editable HTML source of [The First Turn's listener's guide](guides/the-first-turn.html). |
| `site/` | The site's settings, page template, copy, and scripts for the faces, search, sharing, and statistics. `site.toml` names the host-served audio and [counts](docs/site.md#statistics) paths. `site/wheel/` is the Wheel's topology: its five domains, the Hub and the four Quarters, with their anchor seeds, passes and stations in order. `site/tags.toml` gives the words of the tags that the site shows otherwise than they are written. |
| `tools/` | `tokens`, `site`, `song-release`, and `starter-kit` (Rust), the take tools `take-entry.sh` and `take-release.sh`, the frames driver, and face-code's tools. |
| `tools/course/` | The Guided Practice service, private edition tool, migrations, and test fixture. [docs/course.md](docs/course.md) gives the release procedure. |
| `craft/` | The craft that makes the workings and the site's text: its skills, the voice reference, the skill for editing the site's prose, the glossary pass, and its own rules and check ([craft/README.md](craft/README.md), [ADR 0025](docs/adr/0025-the-craft-is-kept-in-this-repository-and-a-commit-is-checked-by-the-rules-it-holds.md)). |
| `proof/`, `vendor/wff_web/` | face-code's proof page, and the pinned renderer. |

## Commands

Run from the repository's root. On Babbie, `cargo` builds on the compute
host, so the tools are built with `tools/build-tool.sh` and run from
`target/bin/`.

```sh
sh tools/build-tool.sh site            # target/bin/site
sh tools/build-tool.sh song-release    # target/bin/song-release
sh tools/build-tool.sh starter-kit     # target/bin/starter-kit
target/bin/site check                  # the sources, and the voice by craft/voice/
target/bin/site seal <name>            # a glossary term's seal
target/bin/site sources [<lineage>]    # the glossary's sources, by lineage
sh tools/glossary-links.sh list [<page>]  # the rendered site's term links
sh tools/glossary-links.sh diff [...]     # those a change makes or unmakes
target/bin/site preview [--audio <dir>] # the preview, on the tailnet and loopback
target/bin/site song <file>            # whether a song may be placed, and its hash and size
target/bin/site song --served <entry>  # whether the live site serves an entry's song
target/bin/site render --out <dir>     # the site, with its cards
target/bin/site publish                # canonical main's rendering, to pages
bin/check                              # repository checks and the loopback browser fixture
sh tools/test/course-db.sh              # isolated PostgreSQL transaction checks
```

[docs/site.md](docs/site.md) gives the routes: drafting an entry, the
preview, publishing, and going public. [docs/new-entry.md](docs/new-entry.md)
is the routine that carries each new entry from the liaison's mail to the
site.
`song-release` uploads each live song to YouTube; [docs/song-release.md](docs/song-release.md)
gives its operation, grant, and recovery.
`starter-kit` assembles the guide and album outside the site.
[docs/starter-kit.md](docs/starter-kit.md) gives the checks before release
and the procedure for correction and withdrawal.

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
| [0039](docs/adr/0039-the-code-is-under-mit-the-content-under-cc-by-4-0-and-a-face-is-content.md) | The code is under MIT, the content under CC BY 4.0, and a face is content | 2026-12-18 | Accepted |
| [0038](docs/adr/0038-the-glossary-excludes-lineages-by-an-ignore-list.md) | The glossary excludes lineages by an ignore list | 2026-12-17 | Accepted |
| [0037](docs/adr/0037-a-new-entry-follows-the-sealing-and-field-notes-close.md) | A new entry follows the sealing and Field Notes close | 2026-12-17 | Accepted |
| [0036](docs/adr/0036-published-entries-are-revised-under-change-warrant.md) | Published entries are living records revised under change warrant, with one empirical guard | 2026-12-16 | Accepted |
| [0035](docs/adr/0035-passes-follow-their-traditions-native-sequence-across-three-tracks.md) | Passes follow their tradition's native sequence across three tracks | 2026-12-16 | Accepted |
| [0034](docs/adr/0034-the-map-and-the-thread-are-separate.md) | The Map and the Thread are separate, and URLs carry no numbers | 2026-12-16 | Accepted |
| [0033](docs/adr/0033-a-destination-s-metadata-is-claims-indexed-by-the-wheel-s-own-lenses.md) | A destination's metadata is claims that say where they come from, indexed by the Wheel's own lenses | 2026-12-16 | Accepted, amended |
| [0032](docs/adr/0032-cognitive-instructions-are-removed-from-published-pages.md) | Cognitive instructions are removed from published pages | 2026-12-16 | Accepted, amended |
| [0031](docs/adr/0031-an-entry-s-morphology-stays-in-its-source-and-no-surface-shows-it.md) | An entry's Morphology stays in its source, and no surface shows it | 2026-12-16 | Accepted |
| [0030](docs/adr/0030-guided-practice-has-a-separate-member-service-and-one-public-practice.md) | Guided Practice has a separate member service and one public practice | 2026-12-16; amended 2026-12-16 | Accepted, amended |
| [0029](docs/adr/0029-every-destination-carries-multi-resolution-metadata-in-toml.md) | Every destination carries typed metadata and takes its structural facts from the graph | 2026-12-15; amended 2026-12-16 | Accepted, amended |
| [0028](docs/adr/0028-the-site-s-statistics-are-drawn-from-its-own-server-s-requests-and-identify-no-visitor.md) | The site's statistics are drawn from its own server's requests and identify no visitor | 2026-12-12; amended 2026-12-16 | Accepted, amended |
| [0027](docs/adr/0027-best-practice-navigation-in-the-header-and-footer-is-the-top-priority.md) | Navigation is a priority throughout the site | 2026-12-14; amended 2026-12-15, and 2026-12-16 | Accepted, amended |
| [0026](docs/adr/0026-the-starter-kit-is-built-outside-the-public-site.md) | The starter kit is built outside the public site | 2026-12-12; amended 2026-12-15 | Accepted, amended |
| [0025](docs/adr/0025-the-craft-is-kept-in-this-repository-and-a-commit-is-checked-by-the-rules-it-holds.md) | The craft is kept in this repository, and a commit is checked by the rules it holds | 2026-12-09 | Accepted |
| [0024](docs/adr/0024-the-craft-s-rules-are-kept-privately.md) | The craft's rules are kept privately | 2026-12-08 | Superseded |
| [0023](docs/adr/0023-a-song-goes-up-on-youtube-by-a-job-that-reads-the-live-site.md) | A song goes up on YouTube by a job that reads the live site | 2026-12-05, 2026-12-06, 2026-12-16 | Accepted, amended |
| [0022](docs/adr/0022-each-method-has-a-section-and-an-entrys-engine-links-to-it.md) | Each method has a section, and an entry's Engine links to it | 2026-12-07 | Superseded in part |
| [0021](docs/adr/0021-a-page-names-its-assets-by-their-bytes-and-publishing-keeps-earlier-sets.md) | A page names its assets by their bytes, and publishing keeps earlier sets | 2026-12-06 | Accepted |
| [0020](docs/adr/0020-the-footer-maps-every-page-and-repeats-the-header.md) | The footer maps every page and repeats the header | 2026-12-06 | Superseded |
| [0019](docs/adr/0019-the-home-page-is-the-operator-s-welcome-and-the-wheel-and-its-ideas-have-pages-of-their-own.md) | The home page opens with a playable working, and the Wheel and its ideas have pages of their own, including the Philosophy essays | 2026-12-06; amended 2026-12-07, 2026-12-08, 2026-12-13, 2026-12-14, and 2026-12-15, and 2026-12-16 | Accepted, amended |
| [0018](docs/adr/0018-an-entry-leads-with-its-art-and-its-text-opens-with-the-lyrics.md) | An entry leads with its art, and its text opens with the lyrics | 2026-12-05; amended 2026-12-06, 2026-12-07, 2026-12-08, 2026-12-12, 2026-12-15, and 2026-12-16 | Accepted, amended |
| [0017](docs/adr/0017-whether-a-working-clears-or-charges-is-said-once-by-the-strand-it-stands-in.md) | Whether a working clears or charges is said once, by the strand it stands in | 2026-12-05 | Superseded in part |
| [0016](docs/adr/0016-an-entry-proceeds-from-what-can-be-checked-to-what-was-observed-and-nothing-on-the-site-is-folded.md) | An entry proceeds from what can be checked to what was observed, and nothing on the site is folded | 2026-12-03 | Superseded in part |
| [0014](docs/adr/0014-the-site-keeps-nothing-that-is-no-longer-true.md) | The site keeps nothing that is no longer true | 2026-12-02; amended 2026-12-05, 2026-12-09, 2026-12-12, and 2026-12-16 | Accepted, amended |
| [0013](docs/adr/0013-a-face-of-the-wheel-is-a-sibling-at-its-station-or-has-no-station-yet.md) | A face of the Wheel is a sibling at its station, or has no station yet | 2026-12-02; amended 2026-12-16 | Accepted, amended |
| [0011](docs/adr/0011-a-song-s-audio-is-kept-outside-the-repository-and-named-by-its-bytes.md) | A song's audio is kept outside the repository and named by its bytes | 2026-12-02; amended 2026-12-16 | Accepted, amended |
| [0010](docs/adr/0010-an-entry-leads-with-the-experience-and-folds-its-provenance.md) | An entry leads with the experience, and its provenance is folded | 2026-12-02 | Superseded in part |
| [0009](docs/adr/0009-agents-are-first-class-visitors-and-the-site-serves-them-at-full-depth.md) | Agents are first-class visitors, and the site serves them at full depth | 2026-12-02 | Accepted |
| [0008](docs/adr/0008-a-station-of-the-wheel-holds-its-faces-as-a-chord.md) | A station of the Wheel holds its faces as a chord | 2026-12-01; amended 2026-12-02 and 2026-12-08, and 2026-12-16 | Accepted, amended |
| [0006](docs/adr/0006-the-site-s-prose-is-american-english-in-an-erudite-register-with-the-serial-comma.md) | The site's prose is American English in an erudite register, with the serial comma | 2026-11-27 | Accepted, amended |
| [0005](docs/adr/0005-entries-are-numbered-in-the-wheel-s-order-from-zero.md) | Entries are numbered in the Wheel's order from zero | 2026-11-24 | Superseded in part |
| [0004](docs/adr/0004-a-face-is-kept-as-its-code-and-an-entry-draws-it-live-from-that-code.md) | A face is kept as its code, and an entry draws it live from that code | 2026-11-24, 2026-11-25 | Accepted, amended |
| [0003](docs/adr/0003-the-site-is-the-wheel-s-sigil-library-and-the-notes-of-its-workings.md) | The site is the Wheel's sigil library and the notes of its workings | 2026-11-22, 2026-11-24; amended 2026-11-26, 2026-11-30, and 2026-12-14 | Accepted, amended |
| [0002](docs/adr/0002-machinery-built-for-escapewheel-org-is-written-in-rust.md) | Machinery built for escapewheel.org is written in Rust | 2026-12-01 | Accepted, amended |
| [0001](docs/adr/0001-escapewheel-org-records-the-decisions-of-its-public-face-here.md) | escapewheel.org records the decisions of its public face here | 2026-12-01 | Accepted, amended |
