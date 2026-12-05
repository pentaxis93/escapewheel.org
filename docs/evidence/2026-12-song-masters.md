# Evidence: a song's master and the MP3 made from it (song-masters)

## Summary

By the operator's decision of 5 December 2026 (16:27Z), a song's master
is the WAV of its chosen clip, downloaded once and kept in the keepers'
store on Babbie. The MP3 the site serves is made from that master
automatically, at a variable bitrate. Their reason: the songs are the
masters of the site's works, and a download credit is a work the site can
use, so no song spends two.

In this repository the change is documentary.
[ADR 0011](../adr/0011-a-song-s-audio-is-kept-outside-the-repository-and-named-by-its-bytes.md)
records the decision beside the site's half, and leaves that half as it
was. [docs/new-entry.md](../new-entry.md) reads the MP3 alone from the
store, and takes only the four fields of `[song]` into `entry.toml`. The
site's address, `site song`, `site check`, `site publish` and the placing
are unchanged, since what the site serves is still a bare MP3 named by its
bytes.

The keeper, which keeps the master and makes the MP3, lives in a private
repository, at `sigil-workings/.agents/plugins/keeper/`. The craft's
instructions for keeping a song are in a second private repository, at
`sigil-craft/skills/suno-sigils/SKILL.md`. The change is made in both.

## The MP3's encoding

The operator's word, given at 16:41Z on the same day: the MP3 is the
site's distribution copy, and its encoding is to be chosen with care, as a
really nice variable-quality MP3. The choice and its reasons:

- **The encoder is LAME 3.100.** LAME is the reference MP3 encoder, and
  3.100 is its current release. It is pinned as the Nix flake output
  `github:NixOS/nixpkgs/b6018f87da91d19d0ab4cf979885689b469cdd41#lame`,
  whose store path is
  `/nix/store/r6pl82vbjjv6s3p75xjgl8iyllk6n1kb-lame-3.100`. A link at
  `~/.local/state/sigil-songs/lame` holds that path as a root against
  Nix's collection. Babbie's system is unchanged, and has no encoder on
  its path.
- **The setting is `-V 0`.** That is LAME's highest variable-bitrate
  quality. The bitrate rises where the music needs it, which leaves
  headroom over the standard `-V 2` for what a sparse song exposes: a
  plucked attack, a sibilant, a long decay.
- **The master's rate is kept.** At 48 kHz, LAME encodes the master
  without resampling it, as MPEG-1 Layer III in joint stereo. At `-V 0`
  it disables its polyphase lowpass filter.
- **`-q` is left at its default.** `-V 0` and `-V 0 -q 0` made
  byte-identical files.
- **The same master always makes the same MP3.** Two encodes of one WAV
  were byte-identical.
- **The file stays within the site's ceiling.** An eight-minute song,
  Suno's longest, would need more than 349 kbit/s on average to pass 20 MiB,
  which is above MPEG-1's 320 kbit/s ceiling.

Measured on 5 December 2026 with the pinned LAME. The input was the one
song kept so far: 84 s, decoded to a 48 kHz, 16-bit stereo WAV of
16,128,044 bytes. The source was Suno's own MP3, since that song's master
had not yet been downloaded.

| Setting | Bytes | Mean bitrate | Encode time |
|---|---|---|---|
| `-V 2` | 1,566,192 | 149 kbit/s | 0.95 s |
| `-V 0` | 1,988,736 | 189 kbit/s | 1.15 s |
| `-V 0 -q 0` | 1,988,736 (identical) | 189 kbit/s | 1.13 s |

The bitrates were measured on a transcode, so they show only how each
setting spends its bits. They say nothing of how the result sounds.

`site song` accepted every MP3 the pinned LAME made at the keeper's
setting from a made-up WAV, in each of these forms:

- 16-bit, 24-bit and 32-bit integer samples, and float samples
- a WAV that carries a `LIST` chunk
- a WAV with the streamed data size, `0xFFFFFFFF`

Each MP3 carried no ID3 or APE tag. The keeper strips any tag and refuses
an MP3 that still holds an APE tag, as the site's own rule does.

## How the keeper was proven

The keeper's tests are in `sigil-workings`, at
`.agents/plugins/keeper/keep.test.mjs`. Eleven pass, and they cover:

- A WAV is kept whole as the master, and the MP3 made from it is a bare
  MP3. Each file is named by its own hash.
- The same master makes the same MP3.
- An MP3 download is refused, and so is a WAV that was cut short. Nothing
  is stored for either.
- A file over a master's ceiling of 256 MiB is refused, whether its stated
  length or its bytes give it away.
- Where the MP3 cannot be made, the master stays kept, and the error gives
  its hash and size.
- Where the encoder's root is missing, the encoder is built from its pin,
  and after that it is taken from the root.
- A host other than Suno's is refused, and so is a redirect to one.

An outside review of the three diffs, read-only, found no blocking defect.
It made seven findings, and six were taken:

- a WAV cut short was accepted
- a partial file was left when a write failed
- the APE check had been dropped from the MP3
- the error gave the master's hash without its size, and named no retry
- a single-user Nix was not found
- the instructions did not name the encoder's link as a place the keeper
  writes

The seventh was a question that only a live download can answer: whether
Suno serves a WAV from the same host as an MP3. If it does not, the keeper
refuses the address and names the host, and the address can be handed to
it again once that host is added.

## Today's working

The one working with a song, cast on 5 December 2026, is to be met by
the new route. Its chosen clip is downloaded as a WAV with one more credit, which
the operator approved for that download alone. The keeper keeps it as the
master and makes the MP3, and the working's `[song]` is written again with
the MP3's hash and the master's. Suno's own MP3, kept before this change,
is then removed from the store.
