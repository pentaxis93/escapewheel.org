# Song map

The song finisher writes a map after the kept WAV, MP3, receipt, and maker's
hearing have arrived. Build the tool from the repository root with
`sh tools/build-tool.sh song-map`. The output is a whole replacement of the
chosen path; keep an earlier map under another name if it is still needed.

```sh
target/bin/song-map write song-notes.md receipts.json take.wav take.mp3 song-map.md
```

The command reads local files. It checks both kept files against exactly one
receipt matching the hearing's `clip_id`, and it checks the WAV length against
`heard_ms` within `precision_ms`. A mismatch, missing input, or invalid map
leaves the previous output in place. The approved key begins the output; the
fenced JSON after it contains the measured recording identity and the lines
of the map. Times in that object are decimal seconds. Its frame count and
sample rate give the exact clock.

`receipts.json` is an array of objects. Each has a `clip_id` and `wav` and
`mp3` objects; each file object has its lowercase `sha256` and integer `bytes`.
The receipt and the notes may arrive in either order. The command needs both
before it writes.

The notes contain exactly one JSON fence under `## Hearing`. Its `clip_id`,
`heard_ms`, `precision_ms`, and `parts` are required. Each part has an `id`
(`p` followed by digits), an uppercase one-letter `letter` or null,
`start_ms`, `end_ms`, `precision_ms`, and a `mood` from the mood atlas. Use
unique IDs for repeated parts and the same letter for their recurring music.
A gap between parts remains unknown. Times are measured from zero; intervals
include their start and exclude their end.

Optional `voice`, `instruments`, `silences`, `struck_notes`, and `beat` arrays
hold the maker's observations in time order. Omit a line or set it to null
when it is unknown; an empty array says that the maker observed none. Voice,
instrument, and silence spans have `start_ms`, `end_ms`, and `precision_ms`.
Voice also has `count` and `contour`, each nullable; contour is `rising`,
`falling`, `level`, or `mixed`. An instrument span has a `name`: `piano`,
`organ`, `synthesizer`, `guitar`, `bass`, `drums`, `percussion`, `violin`,
`viola`, `cello`, `double-bass`, `harp`, `flute`, `clarinet`, `oboe`,
`bassoon`, `saxophone`, `trumpet`, `trombone`, `horn`, `tuba`, `strings`,
`brass`, `woodwinds`, `bells`, or `chimes`. A struck note has `time_ms` and
`precision_ms`. A beat has `time_ms`, optional `precision_ms`, and a
`downbeat` of true, false, or null. The map keeps the observed beats; it does
not infer a regular grid.

The tool computes linear RMS over all channels in successive 50 ms windows,
including the last partial window. It marks whether the recording supports a
heard silence or struck note: quiet candidates are at or below 0.01 RMS for at
least 0.1 seconds, and attack candidates rise by at least 0.05 RMS between
windows. These measurements qualify the maker's observations; they do not
turn unheard candidates into events.

## Check a map and generate its clock

```sh
song-map check <song-map.md> <receipts.json> <take.wav>
song-map clock <song-map.md> <receipts.json> <take.wav> <clock.blood>
```

Both commands validate the map and match the WAV's bytes and digest to exactly
one receipt. They print the SHA-256 of the entire map on success. A changed map
has a different identity even if the recording is unchanged. `clock` writes its
unit only after the check succeeds, replacing the destination atomically. Its
namespace is `bloodshot.song_clock`. Its qualified constants are
`bloodshot.song_clock.RATE_HZ`, `bloodshot.song_clock.LENGTH_S`,
`bloodshot.song_clock.BEAT_KNOWN`, `bloodshot.song_clock.BEAT_S`,
`bloodshot.song_clock.SWELL_KNOWN`, `bloodshot.song_clock.SWELL_S`, and
`bloodshot.song_clock.SWELL_RMS`. `BEAT_KNOWN` distinguishes an
unknown line from a known empty array, and `SWELL_RMS` uses `Option<f64>` to
distinguish unknown values from measured zero. `SWELL_KNOWN` distinguishes an
unknown line from a known empty one. Errors exit 1; invalid command usage exits 2.
The library exposes the same checked seconds and digest through `check_map`.

## Film and entry checks

`film-frames <sample-frames> <sample-rate>` prints the number of pictures at
24 fps. `film-check <ffprobe> <file> <sample-frames> <sample-rate>
<silent|finished>` checks the stream profile, every video timestamp, and the
finished file's size and duration. The shared `film` module also checks the
film record and can verify a file's digest and length. A partially gathered
record waits.

`entry-check <sparse-clone> <working> <revision>` checks the sparse metadata
against the exact revision and inspects release tree names and modes without
reading release blobs. It rejects a film without a complete record and regular
`film.json`, or a film with `youtube.json` alongside it.

The keeper encodes silent pictures as H.264 yuv420p at CRF 18. It copies that
video into a fast-start MP4 and encodes the master as 48 kHz stereo AAC-LC,
targeting 384 kb/s, before extracting the nominated frame for the cover.
