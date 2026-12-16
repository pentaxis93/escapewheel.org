# 11. A song's audio is kept outside the repository and named by its bytes

Date: 2026-12-02

## Status

Accepted, amended 2026-12-16.

Amended 2026-12-16 by [ADR 0031](0031-an-entry-s-morphology-stays-in-its-source-and-no-surface-shows-it.md): no surface shows an entry's Morphology, so
`site check` no longer holds a Sonic Transmutation beside a `[song]`. The
song's making stays in `crafting.md`, where later songs read it.

Recorded on 2026-12-03 from the bridges design
([2026-12-02-bridges-structure-design.md](../superpowers/specs/2026-12-02-bridges-structure-design.md)),
which gives the decision with its time.

## Context

An entry may carry a song. A song is audio, and audio is large beside the
text, the faces' code, and the cards that this repository keeps. The
repository is public and its history with it: a file committed once cannot
be taken back, and every clone would carry every song.

## Decision

The operator's decision, made at 02:58Z on 2 December 2026: a song's audio
is hosted by WeForge itself, with no new service. It stays out of this
repository, so that no clone carries the songs; it is served from WeForge's
own server at escapewheel.org's own address; and it is backed up there.
Their reason, as the liaison put it to them: a year of daily songs is
small for WeForge's own disk; WeForge Pages' limit is a setting for each
site and not a lack of storage; and another provider would add an account,
a bill, and another host.

The site's half of it:

- **The entry names the audio by its own bytes.** `entry.toml`'s `[song]`
  table holds the file's `sha256` and its size in `bytes`, as a prayer of
  the Escape Wheel is named and as a share card is. The file itself is
  never in the repository, and `site check` refuses an audio file anywhere
  under `entries/`.
- **The address is derived and never written.** It is the audio setting of
  `site/site.toml`, a path under the site's own origin and never another
  host, then the hash, then `.mp3`: `/audio/<sha256>.mp3`. The setting is
  the one place the path is written, and the render writes nothing under it.
- **A file is placed before its entry is published,** so that a page never
  names audio that is not there.
- **Three proofs hold the entry to the file.** `site song <file>` refuses,
  before the file is placed, any file that is not a bare MP3 within 20 MiB
  that carries no ID3 or APE tag, by the rule the host holds at its own
  door. `site check` proves the table's form. `site publish` asks the live
  site, by one `HEAD` for each song, for the address, and refuses to
  publish unless it answers 200 with a `Content-Length` equal to the
  entry's `bytes`; `site song --served <entry>` fetches the file whole and
  compares its hash and size with the entry's, for the day it is placed.
- **Placing a file, serving it with its media type and with byte ranges,
  and backing it up are weforge-infra's.** The contract between the two
  changes is the address, and that a file at an address never changes.

**The song's master,** by the operator's decision made at 16:27Z on 5
December 2026, which adds to the above and supersedes none of it: a song's
master is its WAV. A working's chosen clip is downloaded once, as WAV, and
kept in the keepers' store on Babbie; the MP3 the site serves is made from
that master, automatically, at a variable bitrate. Their reason: the songs
are the masters of the site's works, and a download credit is a work the
site can use, so no song spends two. The master is named by its own bytes
beside the MP3, in the store and in the working's record, and never
reaches the site: the entry names the MP3 alone, and the address, the
proofs and the placing above are the MP3's as before. The MP3 is the
site's distribution copy, which the operator asked to be a really nice
variable-quality MP3: LAME 3.100 at `-V 0`, at the master's own rate, for
the reasons and measurements in [the change's
evidence](../evidence/2026-12-song-masters.md).

Naming a file by its bytes gives four things. A file at an address never
changes, so it can be cached for good and backed up by plain copying. A
corrected song is a new address, so an old link cannot play the wrong
bytes. The entry itself, in the public record, says what the right bytes
are, so anyone can prove a served file against it. And no name has to be
invented or kept unique.

## Consequences

An entry that has a song says how it was made. By the operator's decision of
05:39Z on 2 December 2026, an entry with a song holds, in its Morphology, a
third group beside the Symbolic Reduction and the Horological Transmutation:
the Sonic Transmutation, the song's making. The operator's reason: the face
and the song are two sigils from one reduction, so the record shows both
makings side by side, and later songs read the earlier songs' sound from the
published entries. `site check` holds the two together: an entry with a
`[song]` holds a Sonic Transmutation with its list, once, and an entry
without one holds none. [docs/site.md](../site.md#a-song) gives the format.

Publishing waits on the audio. A song not yet placed, or placed with other
bytes than its entry names, stops `site publish` with the address and the
answer. With no song in any entry, `site publish` asks the live site
nothing.

The site's weight is its own: the songs are served apart from the pages and
are not counted in the ceiling that `site render` keeps against WeForge
Pages' limit.
