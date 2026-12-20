# Keep the active scale when an ambient variant sets it

Gossamer's breath rings, halo, date, and ten ribs share a group that
shrinks to 0.92 in ambient mode. Its XML leaves the active scale
implicit. The pinned renderer defaulted the active value to zero for
each scale axis that had an ambient variant, so the entire group
disappeared while the face was awake.

The patch takes the default attributes from
[upstream commit 4b981f1](https://github.com/PatrickAuld/wff_web/commit/4b981f12e472f612b63447737c327c4b14a2365d).
It applies to `src/attributes.ts` at the commit in `../COMMIT`.
Build the bundle after applying the patch with `git apply`. The coverage
list is unchanged. Drop the patch when the pin includes the upstream fix.

The proof page drew the sealed XML at the start and midpoint of a
twelve-second breath. Both awake frames matched the diagnostic renders
with explicit identity scales, and the ambient frame was byte-identical
to the one from the prior bundle. The existing proof fixtures also
matched their baselines.
