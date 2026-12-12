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

## The guide

On December 12, 2026, the seven track titles, credits, and entry
addresses were checked against publication `f506141e` from source
`7a0e2e51`. At 21:19 UTC the liaison confirmed that the operator
had seen the exact guide and left its wording and attribution to
the liaison, who accepted both unchanged.

At 21:23 UTC `cmp` and `sha256sum` verified the seller's private
copy of the reviewed UTF-8 file. The seller keeps it with its digest
and dated review. The credits and addresses need another check
against the publication used for assembly.

This reading covers the guide and the offer that includes it.
No upload, offer, or purchase was made in this check.
