# Metadata cutover verification

The checks of metadata-emergence's Part 1 (ADR 0033), run on December 23,
2026. The compared revisions are the landing base
`6da80458` and the tested tree `b799c431`. Main then moved to `bbc9ef1e`, a
four-line mend in `tools/frames/cards.mjs`, which this change does not touch.
Rebased on it, the tree differs from the tested tree in that file alone.

## The landing inventory

The mechanical edit removes these values, gives each of the two concept gaps
`kind = "concept"`, and writes no claim.

```
entries/0-azimuth/entry.toml {"summary": "Azimuth takes Austin Osman Spare’s free belief as a standing capacity to commit or to wait. On the dial, a pale sun and its opposing shadow turn around the full horizon.", "concepts": ["Free belief", "Belief economy", "Banishing", "Baseline vacuity"], "images": ["A spirit bubble crossing the center of a bullseye level", "A gnomon shadow turning opposite a pale sun on a 24-hour dial", "A smooth red-clay bowl lifted and left resting on a tray"]}
entries/1-quick/entry.toml {"summary": "Quick takes its place at Strength as a study in bodily presence. A coral center swells and recedes under a dial of dark stone, and a boom-bap hip-hop song sets both feet on the ground.", "concepts": ["Zos", "Zoe"], "images": ["Dark stone around a breathing coral center and eleven curved windows", "Twelve recessed hour wells with the current hour lit peach-amber", "Bare heels on cool gray slate and warm daylight across the face"]}
entries/3-gossamer/entry.toml {"summary": "Gossamer names the touch of an ordinary breath. On an almond plate, two breath rings swell in turn where the silver-pearl and peach-colored dials touch, and an unaccompanied close-harmony song carries the wish.", "concepts": ["Vāyus", "Pañca-kośa"], "images": ["A silver-pearl dial and a peach-colored seconds dial meeting at a pearl-and-bronze bead", "Blue-mist and terracotta breath rings swelling in turn around their point of contact"]}
entries/5-cradle/entry.toml {"summary": "In Cradle a jade ball rolls up the curve of a banded jasper dial, its shadow traveling at the point of contact. In the lullaby a child feels the pull of the hill even at the top of the swing.", "concepts": ["Vāyus", "Pañca-kośa"], "images": ["A gold spot turning on a jade ball past a steady pale glint", "A dark patch that travels where the ball touches the innermost band", "A hollow in the clover the shape of the child curled inside it"]}
entries/8-camber/entry.toml {"summary": "Camber gives Udāna’s readiness to move the form of a gold arch and a rocking balance wheel on a midnight-blue dial. The arch carries eleven studs, and a cream aperture beneath twelve shows the hour.", "concepts": ["Vāyus", "Prayatna", "Letter wheel", "Jump hour", "Pañca-kośa"], "images": ["Gold arch with eleven studs", "Seven coils around a ruby jewel", "Vermilion seconds needle and three echoes"]}
entries/9-sinew/entry.toml {"summary": "Sinew gives Vyāna’s coordinated exertion the form of a bow drawn across an ivory dial. The limbs flex and the cord shortens together, between two gauges for pulse and steps.", "concepts": ["Vāyus", "Pañca-kośa", "Sandhi", "Vīryavanti karmāṇi", "Letter wheel", "Passive Kinetic Somatic Loop"], "images": ["Six slotted bronze bezel screws", "Twelve bronze arcs around the dial", "Cinnabar bow limbs and draw cord"]}
site/concept-gaps.toml gap 1: /entries/8-camber/ -> concept
site/concept-gaps.toml gap 2: /entries/5-cradle/ -> concept
6 affected working(s)
```

## The tracked data

Read with Git and a TOML parser at the two revisions:

- Each of the six entry files equals its base file without `summary`,
  `concepts`, and `images`. Their tags, song styles, and other facts are as
  they were.
- The two gaps equal the base's with `kind = "concept"` added.
- `site/lenses.toml` is new and holds no lens.
- `site/copy/` (with `door.md` and the Philosophy page's key and essays),
  each entry's section files, `site/wheel/` (its operations and seeds),
  `faces/`, `vendor/`, `library/`, and `site/glossary.toml` are unchanged.
- The inventory run on the tested tree finds 0 affected workings.

## The two renderings

Each revision was built from its own clean detached worktree with that
tree's own reader, rendered in publish mode, and listed with `site links`.
The path sets and bytes were then compared.

The link lists are equal. The files that differ are `index.html`,
`index.md`, `llms.txt`, `search/index.html`, `.site-assets.json`, and the two
content-addressed search assets. Every other file, among them the glossary
pages, the feeds, the sitemap, the share cards, the redirects, the fragment
data, and each entry's page and twin, is equal byte for byte.

- On the home page and in its twin, the cards of Gossamer, Quick, and
  Azimuth give their summary and footing way to the working's line.
- In `llms.txt`, the lines of Azimuth, Quick, Gossamer, Cradle, Camber, and
  Sinew give their summary way to the working's line, and the Search index
  link names the new data file.
- In the search data, the 266 records keep their order and paths. Only the
  record of `/` differs, and it equals the base's with each of the three
  cards' text replaced by the working's line.
- In the asset manifest, only the addresses of the search data and script
  differ. The two scripts are equal once the data file's address is
  substituted, and `search/index.html` differs only in the script's address.

## The checks

- `bin/check`, which includes `python3 craft/bin/check`, passed on the tested
  tree, exit 0 at 00:54:52 UTC on December 24.
- A walkthrough of the placement, the entry routine, and the glossary pass on
  made-up data passed 11 of 11 cases: a placement's claims stand in the
  entry; a later gathering adds a figure; a term of the site's own attaches to
  an extension and is refused on a `takes` or a figure; a `takes` claim on a
  family keeps its lens; a split that would lose the lens is refused and
  waits; a waiting candidate and a missing term are each queued with their
  kind; the former shape is refused; and an unread `takes` claim stays out.
