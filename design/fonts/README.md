# The site's fonts

Both families are under the SIL Open Font License 1.1, whose text is beside
them. Each file was fetched from its pinned release. The site serves
the WOFF2 subsets itself and loads no font from elsewhere.

| File | Source | SHA-256 |
|---|---|---|
| `source-serif-4-latin-400-normal.woff2` | `@fontsource/source-serif-4@5.1.0`, `files/` | `5e7fda9cec061fcef363f78ccd099988e89683633a3ed46bf0bfb460e7246a2c` |
| `source-serif-4-latin-400-italic.woff2` | `@fontsource/source-serif-4@5.1.0`, `files/` | `b9ca45ecab30d27712ffbd86c256adc615943e05a6dd7cb52f5f4241cab45299` |
| `source-serif-4-latin-600-normal.woff2` | `@fontsource/source-serif-4@5.1.0`, `files/` | `2847f4d3b333168cf9254cbdecb8b7735c8663469e701deab452b34c16e9092e` |
| `ibm-plex-mono-latin-400-normal.woff2` | `@fontsource/ibm-plex-mono@5.1.0`, `files/` | `3c5a451f9ec27a354b0c2bcca636c6ec17a651281aabf29f8427e210a1d31e85` |
| `ibm-plex-mono-latin-500-normal.woff2` | `@fontsource/ibm-plex-mono@5.1.0`, `files/` | `756026ff72eb76fd971ac4b7504cec55eef62109d2684c2cad8da32170b80b37` |
| `ibm-plex-mono-cyrillic-400-normal.woff2` | `@fontsource/ibm-plex-mono@5.1.0`, `files/` | `8bc4f83933a03c2059827a0228c3147ec4bee885c4ea0c363255dac2a782bac4` |
| `ibm-plex-mono-cyrillic-500-normal.woff2` | `@fontsource/ibm-plex-mono@5.1.0`, `files/` | `ff9257f12cc3f321f9f50fc51283d5cd68c545e8781d4123dcb88e5954136b80` |
| `OFL-source-serif-4.txt` | `@fontsource/source-serif-4@5.1.0`, `LICENSE` | `e10247b156f9d26f268773f29f25c5a3084e68d5b447809863ef79096e8df27e` |
| `OFL-ibm-plex-mono.txt` | `@fontsource/ibm-plex-mono@5.1.0`, `LICENSE` | `75bbaf6297cdb14f613e4a7344dbcb71d7b5383c5fed54d15ecce3189326f94a` |

Each WOFF2 file is a subset Fontsource cuts from its family's release: Latin, and
for IBM Plex Mono also the Cyrillic subset, which carries the numero sign
(№) the site sets before each entry's number. The stylesheet loads each by
its unicode range, and sets it `font-display: optional`: a font that
has not arrived by the page's first paint is not used on that page, so a
late font never reflows the text above a link's target and a section's
address keeps its heading in view. The site's head preloads the five Latin
files, which a page uses the most, so they arrive in time.

Neither Latin subset holds a precomposed letter of scholarly transliteration
(ā, ṇ, ḥ, ś and the like). Each holds the combining macron, acute, tilde and
dot below (U+0304, U+0301, U+0303, U+0323) with their anchors, and a browser
composes the letter from them, in every face. The mono's ranges name those
marks for that reason. The dot above (ṅ, ṁ), the caron and the half rings
for hamza and ayn (ʾ, ʿ) are in no face, so the site writes no word that
needs them; the modifier apostrophes (ʼ, ʻ) are in every face.

The First Turn's editable guide uses the full TrueType faces to keep
its diacritics in the printed edition. The Adobe desktop release
supplies the Source Serif 4 faces in `TTF/`. The IBM Plex Mono release
supplies the Plex faces in `fonts/complete/ttf/`.
[Guide source](../../guides/the-first-turn.html),
[Adobe release](https://github.com/adobe-fonts/source-serif/releases/tag/4.005R), and
[IBM release](https://github.com/IBM/plex/releases/tag/%40ibm/plex-mono%402.5.0).

| File | Release | SHA-256 |
|---|---|---|
| `SourceSerif4-Regular.ttf` | Source Serif 4.005R | `e5a4ee6a3d87bb9024796be390c6771e2a0eb1883dae25effaf57ca01668e24b` |
| `SourceSerif4-It.ttf` | Source Serif 4.005R | `9d2950a8f1da66e21502c35d646a1d2148e79f9ea43fd2158cf02f5232e7f430` |
| `SourceSerif4-Semibold.ttf` | Source Serif 4.005R | `36db62940cb5728b12b1802476dc7fcf4c6c519a7bdd476ba23a4e555fc4655f` |
| `IBMPlexMono-Regular.ttf` | IBM Plex Mono 2.5.0 | `7c6fbddca4b700be918f5f6183d9bd4464fa427fe435f0b480d77fe2bb8c5a43` |
| `IBMPlexMono-Medium.ttf` | IBM Plex Mono 2.5.0 | `98fbd727aae340b236955879dabed4d991aac9e8e90b3b2a67ce4a59221cc97c` |
| `OFL-source-serif-4.005.txt` | Adobe's `LICENSE.md`, trailing space trimmed | `c21d7293d87b6d7ab1d0229a2f55b77f33a7613a6a4e66f6693d68d7d8d09464` |
| `OFL-ibm-plex-mono-2.5.0.txt` | IBM's `LICENSE.txt` with LF line endings and trailing space trimmed | `d741e57d5f865e294df801f96b7b5161a88b211df65887e4358d271c9fc5fb4f` |

To confirm that the files are the ones recorded, run `sha256sum design/fonts/*`
from the repository's root and compare each line with the table.
