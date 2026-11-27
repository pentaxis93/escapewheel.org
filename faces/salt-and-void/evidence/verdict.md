# Salt & Void: the operator's verdict

**Salt & Void's drawing matches the watch, as it is.** The operator judged
every drawing they saw, live and in the evidence, to look exactly as the face
does on the watch. No fix is asked for, so wff_web is used at its pinned
commit with no kept patch.

Every difference in `differences.md` is accepted as measured:

- **The minute hand in always-on.** The watch redraws always-on once a
  minute, and the browser moves the hand smoothly.
- **The fitted instant.** It falls a steady 75 ms before each still's
  bracket midpoint, which is the capture's latency.
- **The moves into and out of always-on.** They were too quick for the
  stills to time, so the browser keeps wff_web's own transition.
- **Colour.** It is within ΔE 0.69 where a colour reads flat.
- **Element residuals.** They are higher on the Widdershins Vortex Arc and on
  element 125.
- **The watch's capture.** The screenshot badge, the bottom pill and the
  watch's own dimming are the capture's, not the face's.

The operator's reason: a face's identity is its code. When the code is the
same, small differences in how it is drawn do not matter, and a drawing must
be good on every surface without being identical across them.
