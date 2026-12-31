# 46. A face evokes and never asks the wearer to act

Date: 2026-12-20

## Status

Accepted, amended 2026-12-31.

Recorded from the evocative-channels design
([2026-12-18-evocative-channels-design.md](../superpowers/specs/2026-12-18-evocative-channels-design.md)),
the operator's decisions of 2026-12-18 (16:43Z and 16:51Z), and the
derivation session of 2026-12-20.

## Context

Each working of the Escape Wheel works below conscious attention: the
Transmutation Gate removes overt sigil geometry so the conscious censor is
not roused, and routine glances at the wrist form a quiet charging loop.
The published faces read the time, and some the body or the watch's
reserve; none read weather, the moon's phase, or the wrist's motion.
Meanwhile the `pujie-sigils` craft listed Tactile Interaction, tap actions,
and complication slots among its tools and held a short fixed list of live
tags inside its kinetic dimension. The capture check flagged weather and
the wrist's motion as personal data, so a face reading them could not be
kept without a flag, and the site drew the moon's phase at 0.

The operator's reason: the faces are evocative. The craft works below the
wearer's conscious attention, so whatever the face can receive and carry as
evocation belongs to its range, and whatever asks the wearer to act engages
the conscious mind the method is built to pass beneath.

## Decision

A face evokes; it never asks the wearer to act.

1. **Evocative channels as degrees of freedom.** Every channel the watch
   receives passively from the world, the sky, the body, the wrist's
   motion, or its own reserve is available to every face, used at the
   builder's discretion where the archetype calls for it and rotated across
   the Wheel as its own expressive dimension (Dimension 6, *Evocative
   Channels*). None is a checklist, and time alone remains a deliberate
   choice.
2. **Exclusions.** Tap actions, the face's own settings, wearer-entered
   targets (such as step goals and their percentage), complication slots,
   and notifications are out. The watch's system preferences for telling
   the time (12- or 24-hour time, the locale) stay. Where a complication
   would carry received data (weather, moon, date, body, reserve), that
   data is bound directly into the face's own form inside a
   `dynamicElement`.
3. **The gyroscope test.** The dial responds to the wrist; it never invites
   play.
4. **Build-time discovery.** The craft encodes no fixed list of channels.
   At each build, the builder reads Pujie's live catalogs and judges each
   offered channel against the principle, so the craft stays valid as Pujie
   adds interfaces. Named channels and recipes stand as examples only.
5. **Captures and the site.** Watch captures are clear for received
   environmental, somatic, and wrist-motion sources (`WEATHER*`,
   `ACCELEROMETER_*`, `SENSOR_*`, `HEART_RATE`, `STEP_*`), so a face
   reading them is kept with no flag from the personal-data check;
   complication slots, `COMPLICATION`, `UNREAD_`, and `NOTIFICATION` remain
   flagged. The craft, not the check, keeps a wearer-entered target off a
   new face. On `escapewheel.org`, a watch-supplied source draws at a
   neutral state, `wff_web`'s 0 unless the face's `[person.sample_data]`
   sets a chosen value, with no browser sensor hooks, pointer input, or
   synthetic tilt drift, in keeping with
   [ADR 0004](0004-a-face-is-kept-as-its-code-and-an-entry-draws-it-live-from-that-code.md). The
   moon's phase, which the watch computes from the date, is computed from
   the date on the site.

## Consequences

- `craft/skills/pujie-sigils/SKILL.md` and
  `craft/skills/pujie-sigils/references/style_atlas.md` hold the principle,
  the boundary of action, the gyroscope test, build-time discovery, and
  Dimension 6's rotation, in the craft's positive voice, and offer no tap
  action or complication slot as a tool.
- `tools/check/src/personal.rs` flags only `COMPLICATION`, `UNREAD_`, and
  `NOTIFICATION` sources, besides complication slots.
- A kept `wff_web` patch computes the format's `MOON_PHASE_*` sources, so a
  face that reads them passes the gap check and is drawn from the date. The
  patch is dropped when upstream draws the moon.
- The published faces stay as they are, Panthera's step goal among them; the
  rules govern the faces built after the craft change reaches the circle.

## Amendment

Amended 2026-12-31. At 11:45 UTC the operator withdrew the part of decision 1 that asked
faces to rotate across channels. On December 30 they gave the reason
that mechanical defenses against habit breed habits and narrow what a
maker can reach. The archetype governs the choice. The maker still weighs
every channel the live catalogs offer, and time alone remains a
deliberate choice.
