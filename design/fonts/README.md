# The site's fonts

Both families are under the SIL Open Font License 1.1, whose text is beside
them. Each file was fetched once from its pinned release, and its SHA-256 is
recorded here; the site serves them itself and loads no font from elsewhere.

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

Each file is a subset Fontsource cuts from its family's release: Latin, and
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

To confirm that the files are the ones recorded, run `sha256sum design/fonts/*`
from the repository's root and compare each line with the table.
