# The song's package for YouTube

The act gathers `release/youtube.json` for an ordinary song, or
`release/film.json` for a film, in the working's folder outside `entry/`,
so that retiring the draft leaves it. Keep the chosen name on every retry
and repair, as `archetypal-invocation` directs. The package is YouTube's
video resource, in the parts an upload sends:

```json
{
  "snippet": {
    "title": "<[song].title>",
    "description": "<the description, below>",
    "tags": ["<[song.youtube].tags>"],
    "categoryId": "10",
    "defaultLanguage": "en",
    "defaultAudioLanguage": "<[song.youtube].language>"
  },
  "status": {
    "privacyStatus": "public",
    "selfDeclaredMadeForKids": false,
    "containsSyntheticMedia": true,
    "license": "youtube",
    "embeddable": true
  }
}
```

Replace each placeholder with its value; `tags` takes the whole array of
YouTube's tags, as the array itself. `snippet` and `status` are the only
top-level keys, and their keys are exactly those shown, except that
`defaultAudioLanguage` belongs to a song with words alone.
`defaultLanguage` is `en` for every song: it is the language of the title
and description, while `defaultAudioLanguage` is the language sung. The
cast's day is private, so the package's only dates are the ones YouTube
itself stamps.

## The description

Take the credit from `[song].credit` and the lyrics from `entry/song.md`.
For a retired draft, follow **A song asked for in a later circle** in
`archetypal-invocation`. Join those of these parts that the song has,
in this order:

1. The credit line, where there is one.
2. The lyrics, stanza by stanza, where the song has words. A wordless
   song's `entry/song.md` holds its vowel lines, which stay there.
3. The closing line:

   ```text
   The working this song belongs to: https://escapewheel.org/entries/<the face's directory>/
   ```

The release reader recognizes this line and the earlier line, “How this song
was made, and the working it belongs to:”, as `docs/song-release.md` records.

The closing line's address is the one the entry's item in the site's feed
bears as its ID. For a working not yet published, it is the address shown,
with the face's directory. For a published working, read `/feed.xml` with
`read_escapewheel` and take the `<id>` of the entry's own item. `entry` in
`working.toml` is the address of the entry's page, for reading it: an entry
published before the site's addresses lost their numbers keeps its first
address as its ID, and that address still leads to the page. The directory
is the face's name in lowercase, its diacritics dropped, "&" written "and",
and each other run of characters that are not letters or digits made one
hyphen, as Salt & Void's is `salt-and-void`. A working that answers is
named by its song, so its directory is made from `[song].title` by the same
rule.

Every line ends on its last visible character. A stanza is its lines joined by one
newline; the credit, each stanza, and the closing line are joined by one
blank line, and the closing line ends the description. In the JSON, write
each newline as `\n`.

The closing line meets the voice reference's clauses 4 and 12 by giving the
entry's address alone.
