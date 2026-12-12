# The free song and starter kit

Release evidence for [wheel-revenue](../superpowers/plans/2026-12-12-wheel-revenue.md).

## White in the Kiln

On December 12, 2026, at 20:54 UTC, the live
[song on Calx](https://escapewheel.org/entries/2-calx/#song) played
without a purchase. The publication was `f506141e`, from source
`7a0e2e51`. No new page was needed.

- The served HTML, Markdown twin, and Atom feed matched that
  publication byte for byte. The page and twin named the same
  recording as the [entry](../../entries/2-calx/entry.toml).
  The enclosure gave its address and length.
- `target/bin/site song --served 2-calx` confirmed the recording's
  SHA-256 and length of 3,966,720 bytes.
- In Chromium, with JavaScript enabled and again with it disabled,
  the song title named the native control. Focusing it left the
  recording unloaded. Pressing Space started playback and pressing
  it again paused it. The browser contacted only escapewheel.org.

This check covers the free song. It exercises no checkout or download
of the kit.
