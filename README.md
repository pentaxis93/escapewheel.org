# escapewheel.org

The source of [escapewheel.org](https://escapewheel.org), a horological
grimoire: the Wheel's sigil library, and the notes of its workings. Each working's watch face is kept as its own
Watch Face Format code and drawn live from that code in the browser. The same
repository keeps the Escape Wheel, a prayer wheel whose prayers are those
faces' code, and documents the Wheel itself.

## Layout

| Path | What it holds |
|---|---|
| `entries/<n>-<face>/` | One published entry: `entry.toml` and a Markdown file for each section it holds. |
| `faces/<face>/` | A kept face: its package, its unpacked tree, its manifest and its evidence. [docs/face-code.md](docs/face-code.md) explains how a face is copied off the watch, and [docs/sitting-steps.md](docs/sitting-steps.md) gives the steps of a sitting. |
| `wheel/` | The Escape Wheel, in [Prayer Wheel](https://weforge.build/nodes/seed.weforge.build/rad:z3V6mdzcLjXgLXF8PJ9e7HXZFkLJw)'s format ([wheel/docs/README.md](wheel/docs/README.md)). |
| `design/` | The design system: its tokens, components, fonts, mark, icons and specimen ([design/README.md](design/README.md)). |
| `site/` | The site's settings, page template, copy, and its scripts: the face module, search and share. `site/wheel/` is the Wheel's topology: its five domains, the Hub and the four Quarters, with their anchor seeds, passes and workings in order. `site/tags.toml` gives the words of the tags that the site shows otherwise than they are written. |
| `tools/` | `tokens` and `site` (Rust), the frames driver, and face-code's tools. |
| `skills/` | The glossary pass, the skill that defines, sources and links each entry's terms of art. |
| `proof/`, `vendor/wff_web/` | face-code's proof page, and the pinned renderer. |

## Commands

Run from the repository's root. On Babbie, `cargo` builds on the compute
host, so the tools are built with `tools/build-tool.sh` and run from
`target/bin/`.

```sh
sh tools/build-tool.sh site            # target/bin/site
target/bin/site check                  # the sources
target/bin/site seal <name>            # a glossary term's seal
target/bin/site sources [<lineage>]    # the glossary's sources, by lineage
sh tools/glossary-links.sh list [<page>]  # the rendered site's term links
sh tools/glossary-links.sh diff [...]     # those a change makes or unmakes
target/bin/site preview                # the preview, on the tailnet and loopback
target/bin/site render --out <dir>     # the site, with its cards
target/bin/site publish                # canonical main's rendering, to pages
bin/check                              # every check and test
```

[docs/site.md](docs/site.md) gives the routes: drafting an entry, the
preview, publishing, and going public. [docs/new-entry.md](docs/new-entry.md)
is the routine that carries each new entry from the liaison's mail to the
site.
