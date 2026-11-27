# Salt & Void: the watch against the browser

The watch's evidence is a sitting's stills: `interactive-01` and
`interactive-02`, and the dense run `dense-0001` to `dense-0047`. There is no
recording, so every measure below comes from the stills. The browser is
Playwright's Chromium 147.0.7727.15 drawing through wff_web at
`1c3729334c64ef44476de00b2c793a0ba5df8cfb`, at 426 × 426, in the watch's
time zone, en-US, on the 12-hour clock. The tolerance is ΔE 5.

## The whole face

- **Awake** (`interactive-02`, `dense-0038` to `dense-0047`): M1, the share of
  pixels beyond tolerance, is 0.6% (median of eleven stills), with a mean ΔE
  of 0.37 left after the fit. What is left is thin edges along every
  element's outline and the hands' sub-pixel position.
- **Awake, with the screenshot badge** (`dense-0001` to `dense-0004` and
  `dense-0008` to `dense-0014`): M1 is 2.7%. The badge accounts for the
  rest; see Capture below.
- **Always-on** (27 stills): M1 is 2.4% (median), 3.0% at most. The minute
  hand accounts for most of it; see Timing below.
- No still came back black.

## Differences

### Capture: the screenshot badge

- **Kind:** an overlay, not the face.
- **Size:** `dense-0001` to `dense-0019` carry Wear OS's screenshot badge, a
  camera icon at the bottom edge, about 2% of the round screen. It raises M1
  from 0.6% to 2.7% on those stills.
- **Cause:** the capture.

### Capture: the bottom pill

- **Kind:** an overlay, not the face.
- **Size:** a small white pill at the bottom edge of every watch still,
  about 0.2% of the round screen.
- **Cause:** the capture; the watch draws it over the face.

### Timing: the minute hand in always-on

- **Kind:** timing.
- **Size:** in the always-on stills, the browser's minute hand stands
  apart from the watch's. The fit cannot place them together, so 25 of the
  27 always-on stills are fitted at their bracket's edge. The exceptions are
  `interactive-01` and `dense-0031`. Their M1 is 2.4% (median).
- **Cause:** the watch. In always-on it redraws once a minute, so its minute
  hand stays where it stood at the minute's last redraw. The face's minute
  hand reads `([MINUTE] + [SECOND]/60)/60 * 360`, which wff_web draws at the
  exact instant. The always-on look has no second hand, so a still's
  instant is fixed only to the minute.

### Timing: the fitted instant

- **Kind:** timing (M2).
- **Size:** awake, the fitted instant is a median 75 ms before the
  midpoint of the still's bracket, and always inside the bracket.
- **Cause:** the capture's latency within its bracket. It is not a
  difference in the drawing.

### Timing: the moves into and out of always-on (M6)

- **Kind:** timing.
- **Size:** not measured.
  - Out of always-on: the first still after the wake-up key, at 0.96 s, is
    already fully awake, so the move takes less than a second. The
    measures record it as starting by 956 ms with no duration, since it
    fell between two stills.
  - Into always-on: not measurable. The watch had already dimmed on its own
    timeout before the sleep key (see the next entry), so no still catches
    the move, and `into_always_on` is null.
  - `ambient_transition_ms` is left unset, so the browser keeps wff_web's
    own transition.
- **Cause:** the evidence. The dense stills are about a second apart, and
    an always-on still takes about 3.5 s to capture.

### The watch's own dimming

- **Kind:** the capture's record, not the drawing.
- **Size:** 24 stills taken while the sitting's events say the watch was
  awake show the always-on look. They are `interactive-01`, `dense-0005` to
  `dense-0007` and `dense-0015` to `dense-0034`. The measures give each
  still both looks: `ambient`, the look read from the still, and
  `ambient_by_events`, the events' look. Each was measured against the look
  it shows.
- **Cause:** the watch dims on its own timeout, which the sitting does not
  record.

### Colour

- **Kind:** colour (M4).
- **Size:** where a declared colour reads flat on both drawings, ΔE is
  0.69 at most:
  - element 115: 0.00;
  - element 120: 0.34;
  - element 125: 0.00 to 0.69, on three stills;
  - element 135: 0.63.

  The cyan `#7df9ff` reads a little below its declared value on both
  drawings, between `#7af2f8` and `#7df8fe`, and the two agree within the
  figures above.
  The other palette points never
  read flat: `#3e5070` (element 54), and `#7df9ff` on elements 70, 130 and
  140. Glow and antialiasing blend them with what lies around them.
- **Cause:** none; within tolerance.

### Elements

- **Kind:** position and glow (M5).
- **Size:** awake, each moving element's mean ΔE over its own area is
  between 0.86 and 1.34 (median over eleven stills). There are two
  exceptions:
  - the Widdershins Vortex Arc, at 3.56;
  - element 125, an unnamed PartDraw, at 2.82.
- **Cause:** not yet known. They may come from wff_web's antialiasing along
  thin arcs, or from a small difference in a rotation's centre. Neither
  shows by eye with the two drawings side by side.

## Not found

- No font difference: the face draws no text.
- No data difference: the face reads no data source.
- No colour beyond tolerance.

## Where the evidence is

The watch's stills, the browser's frame and the difference at each still,
the measures and a side-by-side clip are kept with the sitting, outside the
repository. This file and the verdict are what the repository holds of
them.
