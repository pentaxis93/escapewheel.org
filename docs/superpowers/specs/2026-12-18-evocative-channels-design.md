# Evocative channels

Date: 2026-12-18
Slug: evocative-channels
Home: escapewheel.org
Status: Derived with the operator in the chair (2026-12-20), from the liaison's brief of 2026-12-18, on Gemini in the Gemini app (the export does not name the model). Reviewed 2026-12-20 by claude-opus-5-5 against escapewheel.org at `59eb539ad525`: 18 findings, 2 of them blocking. Approved 2026-12-20 by the liaison with a triage of every finding. Filed 2026-12-20 with that triage written into the body, which now agrees with it throughout; "The outside review" keeps the findings and their resolutions as the record. Amended 2026-12-20 by the liaison, as approver, on the plan's review: the moon's patch is built whatever Pujie's export proves to be (T6, #17).

Sources read at:
- `escapewheel.org` at `0d1f6dd593a3` on `main`, by the designer. `main` has since moved to `59eb539a`; the review and the filing read that commit.
- `weforge-method` `skills/derivation/SKILL.md` at `c0260fe4` (`main`, 2026-12-20 10:34Z).
- At filing, Android's Watch Face Format reference for its data sources (`developer.android.com/reference/wear-os/wff/common/attributes/source-type`), for the moon, weather, and wrist-motion sources the format defines.

Claims about any repository, the host, or Pujie that are not established by the sources above are marked `[unverified]`.

## Intent

The Escape Wheel's watch faces work below conscious attention: each glance at the wrist is a quiet charging loop, never a prompt to tap, configure, or inspect a utility dashboard. Of the 26 faces published at `59eb539a`, 16 read time alone and 10 read heart rate, steps, step goal, or battery; none reads weather, the moon's phase, or wrist motion. Meanwhile the craft (`pujie-sigils` and its Style Atlas) still carries "Tactile Interaction" as its sixth expressive dimension, lists `listTapActions` and `complication` slots as design tools, and embeds a short fixed list of live-signal tags inside the kinetic dimension.

This change brings the craft, the repository's capture check, and the site's rendering into line with one principle: a face evokes, and never asks the wearer to act. Every passive channel the watch receives from the world, the sky, the body, the wrist, or its own reserve is available as a degree of freedom, discovered live from Pujie's catalogs at build time rather than listed in the craft, and the channels join the Wheel's rotation as an expressive dimension of their own. Tap actions, the face's own settings, wearer-entered targets (such as step goals), complication slots, and notifications leave the craft's range. On `escapewheel.org`, a watch-supplied channel draws at a neutral state, the moon's phase is computed from the date as the watch computes it, and a face reading weather, the body, or wrist motion passes the capture check.

## Decided and proposed

### Decided by the operator before this session

- **Evocative channels as degrees of freedom, and exclusions (2026-12-18 16:43Z):**
  - A face evokes; it never asks the wearer to act. Every channel the face receives (the weather, the moon's phase, the body's signals such as heart rate and steps, the wrist's motion by the gyroscope) is a degree of freedom available to every face, used at the builder's discretion where its archetype calls for it and rotated across the Wheel as lineage and polarity are. None is a checklist, and no face is asked to use them all.
  - Out: tap actions, settings the wearer can change, and complication slots. Where a complication would carry data (weather, moon, date), that data is bound into the face's own form instead.
  - The gyroscope: the dial responds to the wrist; it never invites play.
  - *Reason:* The faces are evocative. The craft works below the wearer's conscious attention (the Transmutation Gate's reason, and the glance as a quiet charging loop), so whatever the face can receive and carry as evocation belongs to its range, and whatever asks the wearer to act engages the conscious mind the method is built to pass beneath. A complication slot is out because it brings both exclusions with it (a slot is tappable and the wearer fills it) and draws as a utility widget, against the craft's glance test. A per-face checklist is out because a dial carrying every channel reads as a dashboard and overrides the archetype's choice of medium.
- **Build-time discovery from Pujie's live catalogs (2026-12-18 16:51Z):**
  - The degrees of freedom are discovered from Pujie at build time, not encoded in the craft. The craft states the principle and has the builder read Pujie's live catalogs for what is available now and judge each channel by it; named channels and recipes may stand as examples, never as the list.
  - *Reason:* The condition must remain valid when Pujie adds interfaces later.
- **The craft encourages (2026-12-08):**
  - Everything the crafting circle reads is written to encourage and never to forbid. A passage states the quality wanted in positive language, and where it guards one of the operator's decisions, it keeps the same whole line in positive wording (`craft/AGENTS.md`, "A skill encourages").
  - *Reason:* In magic, as in hypnotism, there are really no negatives.
- **Face code and live browser rendering (ADR 0004, 2026-11-24 and 2026-11-25, amended 2026-12-02):**
  - A face is kept as its Watch Face Format code, and an entry draws the live face from that code in the browser, with no still image standing in for it on a page. A working's identity is its code; a face must render well on every surface, and small differences between surfaces do not matter when the code is the same.

### Decided by the operator in this session

#### Decision 1: Expressive dimension placement

- **Question put:** With **Tactile Interaction** removed as Dimension 6 of `pujie-sigils/SKILL.md`, where should evocative channels sit in the craft's expressive dimensions, and what happens to the sixth slot?
- **Options, as put:**
  - **Option A — Split Dimension 5 and make Evocative Channels Dimension 6 (7 dimensions):** Dimension 5 becomes *Kinetic & Threshold Physics* (time-driven loops, custom pivots, hand-alignment reveals, wake/sleep morphs). Dimension 6 becomes *Evocative Channels* (channels the face receives from the world, sky, body, wrist, or watch reserve—discovered from Pujie's live catalogs—with time-only stillness as a conscious posture among them).
  - **Option B — Keep channels inside Dimension 5, and move Density & Temperament from the Style Atlas into Dimension 6 (7 dimensions):** Dimension 5 becomes *Kinetic & Evocative Physics*; Dimension 6 takes *Density & Temperament* (currently Axis 4 of the Style Atlas, absent from `SKILL.md`'s list).
  - **Option C — Keep channels inside Dimension 5 and drop to Six Expressive Dimensions:** Remove Tactile Interaction without replacing the slot, renaming Dimension 5 to *Kinetic & Evocative Physics*.
- **Choice:** Option A.
- **Reason:** The operator chose the recommendation without giving a reason of their own; the reason recorded is the recommendation's: today `[moon_days]` and `[wthr_is_day]` already sit inside Dimension 5 (*Kinetic & Live-Signal Physics*), yet across all 24 published faces none reads weather, moon phase, or the gyroscope—and 16 read time alone. When received channels are bundled with time-driven loops and wake/sleep morphs, a builder satisfies Dimension 5 with a clockwork loop and never has to weigh external or somatic channels on their own terms. Giving **Evocative Channels** its own dimension puts them on equal rotational footing with lineage, topology, and polarity, so choosing time-only stillness becomes a deliberate decision rather than a habit.
- **Since the session:** The review found the reason's count stale, and the approver corrected it (T2): at `59eb539ad525`, 26 faces are published, 16 read time alone, and 10 read device data. Quick and Gossamer, both published since the designer's sources, read heart rate. None reads weather, the moon, or wrist motion. The reason stands as it was given.

#### Decision 2: Watch capture sensitivity and wearer-entered targets

- **Question put:** In `tools/check/src/personal.rs`, `PERSONAL_SOURCES` flags `HEART_RATE`, `STEP_`, `WEATHER`, `COMPLICATION`, `UNREAD_`, `NOTIFICATION`, `ACCELEROMETER_`, and `SENSOR_` as sources a capture must not show, while `NOT_SENSITIVE` currently exempts only `HEART_RATE`, `STEP_COUNT`, and `STEP_GOAL`. Which newly-available evocative channel families should be added to `NOT_SENSITIVE`, and which should remain guarded so that `captures_clear()` keeps live watch captures out?
- **Options, as put:**
  - **Option A — Exempt `ACCELEROMETER_*` and `STEP_PERCENT`; keep `WEATHER` and `SENSOR_` personal.**
  - **Option B — Exempt `ACCELEROMETER_*`, `STEP_PERCENT`, and `WEATHER` (all weather readings except any explicit location/city tag, if one exists).**
  - **Option C — Leave `NOT_SENSITIVE` unchanged (`HEART_RATE`, `STEP_COUNT`, `STEP_GOAL` only).**
- **Choice:** None of the three options verbatim. Allow all of those received environmental, somatic, and wrist-motion channels (`WEATHER`, `ACCELEROMETER_`, `SENSOR_`, alongside `HEART_RATE` and `STEP_COUNT`) in watch captures—not treated as sensitive—while disallowing `STEP_GOAL` as a channel for faces because it requires wearer input.
- **Reason:** The operator's reason as given: a face should respond to the environment (such as weather) or the wearer's condition (such as heart rate), not to something the wearer has to input by choice (such as a step goal); and weather or a pulse is not truly secret information, so the privacy/security concern does not need to block captures for those channels.
- **Since the session:** The approver read the choice's two halves as rules of two places (T3, T4): the capture check clears the received families whole, `STEP_PERCENT` with the rest of `STEP_*`, and weather with no carve-out for a place; the disallowing of `STEP_GOAL` is a rule of the craft, since Panthera reads it and published faces stay as they are. These readings are listed under Answered from silence (#14, #15, #16).

#### Decision 3: Browser rendering of new watch-supplied channels on `escapewheel.org`

- **Question put:** Every kept face on `escapewheel.org` is drawn live from its WFF XML by `wff_web` via `site/face.js`, which today passes static neutral `[person.sample_data]` from `faces/<face>/manifest.toml` for watch-supplied `DEVICE_DATA` (`HEART_RATE`, `STEP_COUNT`, `BATTERY_PERCENT`). Weather fits that static-sample path cleanly, whereas wrist motion / gyroscope raises a choice about what a live face on the web should do when there is no wrist to tilt it. (Choosing how a face reading a new channel, especially wrist motion / gyroscope, is drawn on `escapewheel.org`.)
- **Options, as put:**
  - **Option A — Static neutral `[person.sample_data]` for all watch-supplied channels (recommended):** Draw every watch-supplied channel (weather, sensors, wrist tilt) at a static neutral state from `[person.sample_data]` in `manifest.toml`, with no browser sensor hooks, no pointer input, and no synthetic tilt drift.
  - **Option B — Static `[person.sample_data]` for weather and sensors, plus a slow, automatic synthetic tilt drift in `site/face.js` for wrist-motion channels (no pointer input, paused under `prefers-reduced-motion`).**
  - **Option C — Static `[person.sample_data]` for weather and sensors, plus live device orientation on mobile and pointer parallax on desktop.**
- **Choice:** Option A.
- **Reason:** The operator chose the recommendation without giving a reason of their own; the reason recorded is the recommendation's: it uses the single mechanism `site/face.js` and `manifest.toml` already share for all `DEVICE_DATA`; it aligns with ADR 0004 (the code is the face's identity, and small rendering differences between watch and browser do not matter); and it preserves the evocative boundary on the site itself—no inviting play and no browser permission prompts.
- **Since the session:** The review found that the question overstated current practice (T12): only Panthera sets sample values, and every other face reading device data is drawn at `wff_web`'s 0. The choice is unaffected. A value the watch computes from the date, the moon's phase, is computed on the site rather than frozen in sample data (T6).

### Proposed by this design

- Add a section to `craft/skills/pujie-sigils/SKILL.md`, titled by the quality it calls up, that states the evocative principle, build-time discovery with a three-part judgment of a channel, illustrative channel families, the gyroscope test, and the boundary of action, each part of the boundary written as the quality wanted with its reason.
- Keep `SKILL.md` at Seven Expressive Dimensions, with Dimension 5 tightened to *Kinetic & Threshold Physics* and Dimension 6 made *Evocative Channels*, which rotates across the Wheel by reading each prior face's published reads line and its Morphology.
- Leave no pointer to `listTapActions`, `tapAction`, or Wear OS `complication` slots as a tool in `pujie-sigils/SKILL.md` or `references/style_atlas.md`, and frame every named Pujie tag in the atlas as an example confirmed in `listDataTags`.
- Narrow `PERSONAL_SOURCES` in `tools/check/src/personal.rs` to `COMPLICATION`, `UNREAD_`, and `NOTIFICATION`, and drop `NOT_SENSITIVE`, so that every face published today stays clear and a face reading received channels passes the keep gate.
- Leave `tools/check/src/gap.rs`, `site/face.js`, and the sample-data serializer unchanged in behavior, and give `gap::tests` explicit assertions for the device-data prefixes this design relies on.
- Draw the moon's phase on the site from the date, by a kept `wff_web` patch that computes the format's `MOON_PHASE_*` sources from the true new moon.
- Correct the repository's readers of the changed rules (`docs/face-code.md`, `docs/new-entry.md`) and record the decision in a new ADR.

## Design

### 3.1 Craft rules: `craft/skills/pujie-sigils/SKILL.md`

Each change below is scoped against `craft/skills/pujie-sigils/SKILL.md` at `59eb539a`, keeping Step 6's wording as it stands there, where the offer to install a face was removed.

**Every drafted passage in 3.1 and 3.2 is direction, not wording.** The craft is written to encourage (the operator's decision of 2026-12-08): each line names the act or quality it calls up, and a line that guards one of the operator's decisions keeps the whole of its line in positive form, as firmly as before. The passages below are drafted that way, and the build writes the craft's own words from them, keeping each boundary's whole line and its reason. Where a passage and the live craft's voice differ, the live craft's voice wins and the boundary stays whole.

#### 1. Opening summary (line 7)

From:

```markdown
Build the mark of a locked working into a Wear OS watch face through the Pujie Watch Faces MCP, across its vector, material, typographic, pictorial, kinetic, and interactive design space.
```

Toward:

```markdown
Build the mark of a locked working into a Wear OS watch face through the Pujie Watch Faces MCP, across its vector, material, typographic, pictorial, kinetic, and evocative design space.
```

*Reason:* The design space names what the face receives in place of what the wearer would do, as the decision of 2026-12-18 16:43Z sets it.

#### 2. `## Core Mandate: Buoyant Expression, Liquid Form & Adoration`, second bullet

The tail of `Form is liquid:` (`shift with biometric or celestial state, or physically morph across the wake/sleep boundary.`) becomes:

```markdown
shift with the weather, the sky, the body, the wrist's motion, or the watch's reserve, or physically morph across the wake/sleep boundary.
```

*Reason:* Names the full evocative range by its sources, with no closed list of tags.

#### 3. `## The Transmutation Gate`, fifth bullet

From:

```markdown
- **Kinetic Choreography & Live-Signal Loops:** Encode the archetype as motion, phase, and interaction—ascending thermals, drifting tides, custom-pivoted pendulums, moiré interference, hand-alignment reveals, wake/sleep morphs, or subtle biometric/celestial bindings—so routine time-checking doubles as a quiet charging loop.
```

Toward:

```markdown
- **Kinetic Choreography & Evocative Loops:** Encode the archetype as motion, phase, and passive response—ascending thermals, drifting tides, custom-pivoted pendulums, moiré interference, hand-alignment reveals, wake/sleep morphs, or subtle bindings to the weather, the sky, the body, the wrist's motion, or the watch's reserve—so routine time-checking doubles as a quiet charging loop.
```

*Reason:* The gate's kinetic encoding becomes passive response, in the evocative principle's terms.

#### 4. A new section on evocative channels

Inserted after `## The Transmutation Gate` and before `## Seven Expressive Dimensions & Rotation`. Its title names the quality, such as "Evocative Channels: The Face Receives". The section, as direction:

```markdown
## Evocative Channels: The Face Receives

A face evokes: all it does, it does from the time and from what the watch receives. The craft works below conscious attention, for the Transmutation Gate's reason and so that the glance stays a quiet charging loop. So every signal the watch receives from the world, the sky, the body, the wrist's natural movement, or its own reserve belongs to the face's expressive range, and the wearer's part is the glance alone.

### Finding the Channels at Each Build

The face's channels are found anew at each build. Query Pujie's live catalogs (`listDataTags`, `getLayerPropertySpecs`, `getElementPropertySpecs`, and any further signal or sensor catalog Pujie offers) for what the watch offers now, so the craft grows with Pujie as it adds interfaces. A channel belongs to the build when it is:

1. **Received:** the watch supplies it from the world, the sky, the body, the wrist, or its own reserve, and the face draws it as it arrives.
2. **Answering the wrist's natural arc:** where it moves with the wrist, it meets the gyroscope test below.
3. **Horological:** it binds into the dial's own lineage, geometry, light, or motion, so that the face passes the Glance Test as horology.

Each such channel is the builder's to use where the archetype calls for it. The archetype chooses its few: a dial holds the channels its medium asks for, and time alone is as full a choice as any.

### Channel Families, as Examples

- **Atmosphere and weather** (temperature, sky condition, daylight, and whatever else Pujie offers): glaze warmth, mist or cloud veils, horizon tint, barometric needles, thermal drift.
- **Sky and the celestial** (the moon's phase, the sun's arc, the day of the year): rolling moons, horizon bands, seasonal hour plates, tidal scales.
- **The body** (heart rate, the day's steps): pulse tempo, ember luminance, pulsometer scales, a day's cumulative trail.
- **The wrist's motion** (tilt and orientation, as Pujie offers them): a glint crossing guilloché or a bevel, a slight parallax between crystal and dial plate, a meniscus or a gimbaled plane settling.
- **The watch's reserve** (its battery): a marine chronometer's up-and-down power reserve, a spring's tension unwinding, an ember dimming.
- **Time alone:** a posture the archetype takes when it calls for undivided clockwork or silence.

### The Gyroscope Test

*The dial answers the wrist, and its motion is complete in the act of glancing.* Motion bound to the wrist's tilt registers the natural arc of raising or turning the arm to read the time (a glint catching an engraved facet, a quiet shift of depth, a surface settling) within a restrained range, so that it settles as the glance ends and the wearer's attention stays with the time.

### The Boundary of Action

- **The face is whole at a glance.** All it shows comes from the time and from what the watch receives, and the wearer's hand rests: a tap is a conscious act, and the face works beneath one.
- **Every value the face draws is received.** The build settles every choice of the face's own form, and a body signal is bound by its raw reading, such as the day's steps, in place of a target the wearer entered or a share of one, since a value the wearer chose answers conscious input. The watch's system preferences for telling the time (12- or 24-hour time, the locale) set how the time is told and are the face's to read.
- **Data is bound into the face's own form.** What a complication would carry (the weather, the moon, the date, the body, the reserve) lives in a `dynamicElement`, drawn as horology, since a slot is tappable, is filled by the wearer, and draws as a utility widget against the Glance Test.
- **The face carries the world, the sky, the body, and the watch's reserve.** Messages and their counts belong to the watch's own surfaces, since they call attention outward and carry personal content.
```

*Reason:* Carries the decisions of 2026-12-18 16:43Z and 16:51Z, Decision 2's reading that wearer-entered targets are out, and the derived judgment of a channel and the boundary on notifications, in the positive form the decision of 2026-12-08 asks for. The boundary on settings covers the face's own configuration (`UserConfigurations`, `CONFIGURATION.*`) and targets the wearer enters; the watch's system format preferences stay, since five published faces read them and they ask nothing of the wearer at the face.

#### 5. `## Seven Expressive Dimensions & Rotation`

Dimensions 5 and 6 become, as direction:

```markdown
5. **Kinetic & Threshold Physics:** Time-driven loops (`[unix_ms] % N`), custom pivots (`rotationCenterX/Y`), hand-alignment reveals, and interactive↔ambient transition morphs (`animation.target` / `customPose`).
6. **Evocative Channels:** Which channels found in Pujie's live catalogs (the weather, the sky, the body, the wrist's motion, the watch's reserve), or time alone, the dial binds into its form. Read what each recent Wheel face reads from its line on the site's Installation page, and how its form answers it from its Morphology's *Kinetic choreography*; weigh Pujie's live channels for every face, and move across the channel families as deliberately as across lineage, topology, and polarity, leaving a face to time alone by the archetype's choice.
```

*Reason:* Decision 1 (Option A). Rotation reads public sources alone, as the section's opening already requires: each face's published reads line, which the site derives from its code (`tools/site/src/package.rs`, `reads_line`), and its published Morphology. The reads line is the reliable record, since a published Morphology does not always name its channels (Gossamer's does not name its heart rate).

#### 6. `## Pujie Design Degrees of Freedom`

From:

```markdown
Query live catalogs (`getLayerPropertySpecs`, `getElementPropertySpecs`, `listDataTags`, `listFonts`, `listIcons`, `listTapActions`) when connected, and take tags, presets, and syntax from what they return. Combine across Pujie's five element engines (`staticElement`, `dynamicElement`, `watchHand`, `index`, `complication`), vector/typographic/image primitives, lineage-faithful surface effects, precision alignment (`getLayerDetails(include="bounds")`, `positionLayer`, `placeInLayer`, `arrangeLayers`, `scaleLayerToFit`, `positionElement`), and dry-run script verification (`evaluateExpression`). Use `startWatchFaceSession` for the face.
```

Toward:

```markdown
Query live catalogs (`getLayerPropertySpecs`, `getElementPropertySpecs`, `listDataTags`, `listFonts`, `listIcons`, and any further signal or sensor catalog Pujie offers) when connected, and take tags, ranges, presets, and syntax from what they return. Combine across the four element engines that draw the face's own form (`staticElement`, `dynamicElement`, `watchHand`, `index`), vector/typographic/image primitives, lineage-faithful surface effects, precision alignment (`getLayerDetails(include="bounds")`, `positionLayer`, `placeInLayer`, `arrangeLayers`, `scaleLayerToFit`, `positionElement`), and dry-run script verification (`evaluateExpression`). Use `startWatchFaceSession` for the face.
```

*Reason:* The builder's toolkit names the engines that draw the face's own form, so it points at no tap action and no complication slot.

#### 7. `## Execution Workflow` (Steps 3, 5, 6, 7) and `### Morphology`

- **Step 3 (*Concept, Name & Transmute*):** its first sentence also queries Pujie's live channel catalogs and contrasts recent faces across channels, as direction:

```markdown
3. **Concept, Name & Transmute:** Load `references/style_atlas.md` and query Pujie's live catalogs (`listDataTags`, `getLayerPropertySpecs`, `getElementPropertySpecs`) for the channels the watch offers now. Choose across the Seven Expressive Dimensions (intentionally contrasting recent faces in topology, polarity, medium, evocative channels, or the mark's rendering), …
```

  The rest of Step 3 stays as it is.

- **Step 5 (*Render, Simulate & Post-Proof Lift Pass*):** one sub-bullet after the one that freezes `time` via `setSimulation`, as direction:

```markdown
   - Where the face binds a received channel and Pujie's simulator offers that channel, sample representative states with `setSimulation`, so that the response reads cleanly across its range, holds to the Glance Test, and, for the wrist's motion, meets the gyroscope test.
```

  Its conditional wording stays true whichever channels Pujie's simulator offers.

- **Step 6 (*Validate, Read the Mark Back & Deliver*):** keep its wording as it stands at `59eb539a`, and change only `each subtle kinetic or somatic cue` to `each subtle kinetic or evocative-channel cue`, so that weather, celestial, and wrist-motion cues are delivered on the same footing.

- **Step 7 (*Archive Private Notes & Write the Entry Draft*):** the `crafting-notes.md` bullet also records Dimension 6's deliberation: the channels weighed from Pujie's live catalogs and the ones chosen, or the archetype's reason for time alone, and how any binding to the wrist's motion meets the gyroscope test. As direction, inserted after "the forms the recent faces gave the formula,":

```markdown
the channels weighed from Pujie's live catalogs and those chosen (or the archetype's reason for time alone, and how any binding to the wrist's motion meets the gyroscope test),
```

- **`### Morphology`:** one sentence after the *Parametric encoding* sentences, as direction:

```markdown
*Kinetic choreography* names each received channel the face binds, by its source (the weather, the moon's phase, heart rate, the day's steps, the wrist's motion, the watch's reserve), and how the form answers it, or says plainly that the dial runs on time alone.
```

*Reason:* Each face's channel posture is written where a later build reads it, in the published Morphology beside the reads line, and its deliberation in the working's private notes, without a fifth Morphology sub-heading.

---

### 3.2 Style Atlas: `craft/skills/pujie-sigils/references/style_atlas.md`

Every place in `style_atlas.md` that offers `tapAction`, `listTapActions`, or `complication` slots as a tool, or treats named live-signal tags as a closed list, changes as below. Each passage is direction, as 3.1 says.

#### 1. A note after `## The Five Orthogonal Axes`

The five spatial and horological axes stay. After the closing paragraph (`On the fifth axis...`), one short paragraph ties the atlas to live-catalog discovery:

```markdown
Evocative channels, the sixth dimension in `SKILL.md`, are orthogonal to all five axes here and are found at build time in Pujie's live catalogs (`listDataTags`, `getLayerPropertySpecs`, `getElementPropertySpecs`). Each tag a lineage's recipe or an idiom below names is an example: confirm its name, units, and range in Pujie at build time, and bind each received channel into the dial's own form in a `dynamicElement`.
```

#### 2. Lineage 8 (`Astronomical Tower Dials`)

`driven by [moon_days]` becomes `driven by the live lunar-phase tag from listDataTags (for example, [moon_days])`, in the line on the moon.

#### 3. Lineage 15 (`Painted Longcase Dials`)

`whose rotation follows [moon_days]` becomes `whose rotation follows the live lunar-phase tag from listDataTags (for example, [moon_days])`, in the line on the arch.

#### 4. Lineage 37 (`Marine Chronometers & Deck Watches`)

`a fan hand bound to [bat_w], the watch's own reserve` becomes `a fan hand bound to the watch's own reserve, its tag from listDataTags (for example, [bat_w])`.

#### 5. Lineage 40 (`Diver & Military Instruments`)

From:

```markdown
  - The bezel: a 60-minute `index` ring with a triangle pip, turned by a `tapAction` from `listTapActions` where the catalog offers a step, or set to the hour.
```

Toward:

```markdown
  - The bezel: a 60-minute `index` ring with a triangle pip, set to the hour or turned by a live time or received-channel expression.
```

#### 6. Lineage 41 (`Chronographs & Racing Scales`)

Toward:

```markdown
  - The pulsometer: a scale ring whose pointer is bound to the live heart-rate tag from `listDataTags` (for example, `[lst_heart]`), so the heart's own rate reads on the scale.
  - Subdials: native rings with `index` ticks and small `watchHand`s or `dynamicElement`s bound to live received tags from `listDataTags` (for example, the day's raw steps `[steps]`, or the watch's reserve `[bat_w]`).
```

#### 7. Lineage 42 (`Complications: Perpetual Calendar & Moonphase`)

The heading keeps horology's own sense of "complication", a function beyond the time. Its `Pujie Recipe:` bullets become:

```markdown
- **Pujie Recipe:**
  - The moonphase: a disc with two moons in a `dynamicElement` driven by the live lunar-phase tag from `listDataTags` (for example, `([moon_days] / 29.53) * 180` where the tag gives days since the new moon; confirm the tag's units and range in `listDataTags`), seen through an aperture cut by `combineShapes`.
  - The retrograde date: the Retrograde idiom on a fan from 1 to 31.
  - Subdials: native rings in `dynamicElement`s bound to live date, calendar, celestial, or weather tags from `listDataTags`.
```

#### 8. Lineage 44 (`LED & LCD Digital Watches`)

Toward:

```markdown
- **Pujie Recipe:** Olive-gray LCD (`#9BA88D`) with dark ink segments, or a black glass ground with red LED segments (`#FF2A1A`) lit on wake by `animation`; `dynamicElement` bars bound to live received tags from `listDataTags` (for example, the day's raw steps, the watch's battery, heart rate, the weather, or seconds); crisp hairline borders.
```

#### 9. `## WFF-Native Kinetic, Optical & Topological Idioms`

1. The `Live-Signal & Conjunction Kinetics:` bullet becomes three:

```markdown
- **Evocative-Channel Bindings, Found at Build Time:** Query Pujie's live catalogs (`listDataTags`, `getLayerPropertySpecs`, `getElementPropertySpecs`) for the channels the watch offers now, and bind them into the dial's lineage and material language inside `dynamicElement`s, drawn as horology. By family, for example:
  - *Atmosphere and weather:* weather tags from `listDataTags` (for example, daylight `[wthr_is_day]`, or whatever condition, temperature, wind, or sky tags Pujie offers) shift palette warmth, the opacity of a cloud or mist, a glaze's tint, or a barometric or thermal needle, woven into the dial's craft.
  - *The sky and the moon:* lunar or solar tags from `listDataTags` (for example, `[moon_days]` or a phase-fraction tag) turn a rolling moon disc, cut a phase aperture, or drive a tidal scale; confirm the tag's range and units before writing its expression.
  - *The body:* passive signals from `listDataTags` (for example, `[lst_heart]`, or the day's raw `[steps]`) pace an ember's pulse, move a pulsometer's needle, or build a day's trace.
  - *The watch's reserve:* its reserve tag from `listDataTags` (for example, `[bat_w]`) drives a chronometer's up-and-down fan or an unwinding spring.
- **Wrist-Motion Response:** Query Pujie's live catalogs for the wrist-tilt, gyroscope, or accelerometer tags and properties Pujie offers. Where they are offered, bind restrained shifts (a glint crossing guilloché or a bevel, a slight parallax between crystal and dial plate, a fluid meniscus settling) within a narrow travel, so that the dial answers the natural arc of raising the wrist to glance, by the gyroscope test in `SKILL.md`.
- **Conjunction Kinetics:** Align fragmented geometry across `watchHand` elements so a hidden form completes itself cleanly at specific hours.
```

2. In `Local Time & Expressions`, the fourth sub-bullet (`- Automations run in a dynamicElement or a complication.`) becomes:

```markdown
  - Automations run in a `dynamicElement`.
```

3. In `Bounded & Consumed Time`, `Seasonal plates`, the sentence on the day's length becomes:

```markdown
D is the day's length, a sinusoid on `[day_in_year]` at a latitude the build fixes: sunrise and sunset are computed from it, or bound to live daylight, sunrise, or sunset tags where `listDataTags` offers them (for example, `[wthr_is_day]`).
```

---

### 3.3 Watch capture privacy check: `tools/check/src/personal.rs`

By Decision 2, the received environmental, somatic, and wrist-motion families are not personal data in a watch capture, while complication slots, `COMPLICATION.*`, `UNREAD_*`, and `NOTIFICATION*` stay flagged. The check clears each family whole by its prefix: `HEART_RATE`, `STEP_*` (so `STEP_PERCENT` is clear, its value following from `STEP_COUNT` and `STEP_GOAL`, both clear today), `WEATHER*`, `ACCELEROMETER_*`, and `SENSOR_*`. Wearer-entered targets such as `STEP_GOAL` are a rule of the craft (3.1), not of the check, so published faces such as Panthera, which reads `STEP_GOAL`, stay clear.

Weather is cleared with no carve-out for a place: none of the format's weather sources names one. The format's reference, read at filing, lists `WEATHER.IS_AVAILABLE`, `IS_ERROR`, `CONDITION`, `CONDITION_NAME`, `IS_DAY`, `TEMPERATURE`, `TEMPERATURE_UNIT`, `DAY_TEMPERATURE_LOW` and `_HIGH`, `CHANCE_OF_PRECIPITATION`, `UV_INDEX`, `LAST_UPDATED`, and the hourly and daily forecasts of the same readings. Should the format later add a weather source that names a place, it is flagged by name.

The edit is named by content, not line numbers: the doc comment above `PERSONAL_SOURCES`, `PERSONAL_SOURCES` itself, `NOT_SENSITIVE`, and `is_personal`. They become:

```rust
/// Sources whose values are a person's own data, which a capture must not
/// show. The received families (heart rate, steps, weather, the wrist's
/// motion, the watch's sensors) are not, by the operator's decision of
/// 2026-12-20; a target the wearer enters, such as the step goal, is left
/// to the craft rather than flagged here.
const PERSONAL_SOURCES: [&str; 3] = ["COMPLICATION", "UNREAD_", "NOTIFICATION"];

fn is_personal(source: &str) -> bool {
    PERSONAL_SOURCES.iter().any(|p| source.starts_with(p))
}
```

`NOT_SENSITIVE` goes, since no exception is left to name.

`face-check face` gates the keeping of every new face, not only its captures. After this change, a face reading weather or the wrist's motion is kept with no flag to the operator, as Decision 2's reason intends, and `docs/face-code.md` says so.

*Reason:* Narrowing `PERSONAL_SOURCES` clears every source Pujie may emit under a received family with no list of exact names to keep, while a complication slot, a complication's data, and notifications stay flagged.

---

### 3.4 Coverage gap check, and the site's readers of a face's sources

**`tools/check/src/gap.rs`** changes in its tests alone. `DEVICE_DATA` already classifies `BATTERY_`, `STEP_`, `HEART_RATE`, `WEATHER`, `COMPLICATION`, `SENSOR_`, `ACCELEROMETER_`, `UNREAD_`, and `NOTIFICATION` as device data, "a known kind of difference, not a gap". `gap::tests` today asserts only `STEP_COUNT` among them, so it gains explicit assertions that `WEATHER.*`, `ACCELEROMETER_*`, `SENSOR_*`, `HEART_RATE`, and `BATTERY_*` sources are device data. An element or source a future face emits that `wff_web` does not cover and `DEVICE_DATA` does not name is reported when the face is unpacked, and is met then against `vendor/wff_web`.

**The moon's phase.** The format's moon sources are `MOON_PHASE_POSITION` (whole days since the new moon, 0 to 28), `MOON_PHASE_TYPE` (eight phases, 0 to 7), and `MOON_PHASE_TYPE_STRING`, which the watch computes from the date. Today a face reading them fails the keep gate: `gap.rs` does not count them as device data, its own test asserts `MOON_PHASE` as a gap, and `wff_web`, which names no moon source, draws an unknown source at 0. Under ADR 0004 and Decision 3, a value the watch computes from the date is computed on the site rather than frozen in sample data. A kept `wff_web` patch, by the face-code rule on kept patches (`vendor/wff_web/README.md`), computes the three sources from the date, by the days since the true new moon, tested against a published table of the moon's phases, and the coverage list remade from the patched source takes `MOON_PHASE_` out of the gaps. The patch is made whatever Pujie's lunar binding exports [unverified]: since the format's only moon sources are computed from the date, it keeps the renderer true to the format for any face that reads them, and a face that binds the moon by an expression on the time draws as it does today.

**`tools/site/src/package.rs`**, `reads()`, writes the Installation page's line saying what a face reads, and refuses a face whose code reads a source in no family of `FAMILIES` or holds an element in neither of its element lists. It knows `WEATHER` ("weather"), `ACCELEROMETER_` and the `Gyro` element ("motion"), and `MOON_PHASE_` (read as computed from the date), and no `SENSOR_` family. The format's reference names no `SENSOR_` source, so this design adds no word for one: a face that someday reads a `SENSOR_*` source is refused by the site check until its family gets a word, by the routine in `docs/site.md`. Clearing `SENSOR_` in `personal.rs` stands, and takes effect for a face once that word exists.

**`tools/site/src/served.rs`** refuses a text in the face's own font that shows a source whose values the site does not know, or one the face's sample data sets. A received channel drawn by form (an angle, an opacity, a position) passes; one shown as text in a carried font is refused, as today. This design changes neither reader.

---

### 3.5 Browser rendering and sample data: `site/face.js` and `manifest.toml`

By Decision 3 (Option A) and ADR 0004:

- **`site/face.js` keeps its behavior.** It passes `dataSources: JSON.parse(canvas.dataset.sample || "{}")` once at render time, with no `DeviceOrientationEvent` hooks, no pointer parallax, and no synthetic tilt drift.
- **`wff_web`'s 0 is the neutral default** for a watch-supplied source a face's manifest does not set. `wff_web` draws a `Gyro` while awake, and with no data its values are 0, the face at rest on the page. A face sets a value in `[person.sample_data]` only where 0 draws it wrongly, and then by the entry routine's existing hand on `[person]`. Such a value is chosen as neutral, never read from the watch; Panthera's values, which were read from its watch's drawing, are its own and set no convention. Dotted source names are quoted in TOML (`"WEATHER.TEMPERATURE" = 20`), so that TOML reads them as one key rather than a nested table.
- **The serializer is already general.** `tools/site/src/source.rs`'s `json_of` writes integers, finite floats, booleans, and strings, with each key escaped, into the canvas's `data-sample`. Nothing in it changes.

---

### 3.6 The crafting circle

The circle reads the craft from its checkout of this repository, which the private workings repository brings to `main` at each circle's start, and nothing there reads the renamed dimension names. So the change reaches the circle with Part 1's merge alone, with no separate act in that repository, and it is confirmed at the first circle that starts at or after Part 1's commit.

---

### 3.7 Drafted ADR

Filed as `docs/adr/<NNNN>-a-face-evokes-and-never-asks-the-wearer-to-act.md`, its number the next one free on `main` and not claimed by a change in flight: `face-packages-off` claims 0043, so 0044 unless the tree has moved further. The ADR states the decision plainly, since the circle does not read ADRs as craft:

```markdown
# <N>. A face evokes and never asks the wearer to act

Date: 2026-12-20

## Status

Accepted.

Recorded from the evocative-channels design
([2026-12-18-evocative-channels-design.md](../superpowers/specs/2026-12-18-evocative-channels-design.md)),
the operator's decisions of 2026-12-18 (16:43Z and 16:51Z), and the derivation
session of 2026-12-20.

## Context

Each working of the Escape Wheel works below conscious attention: the
Transmutation Gate removes overt sigil geometry so the conscious censor is not
roused, and routine glances at the wrist form a quiet charging loop. The
published faces read the time, and some the body or the watch's reserve; none
read weather, the moon's phase, or the wrist's motion. Meanwhile the
`pujie-sigils` craft listed Tactile Interaction, tap actions, and complication
slots among its tools and held a short fixed list of live tags inside its
kinetic dimension. The capture check flagged weather and the wrist's motion as
personal data, so a face reading them could not be kept without a flag, and
the site drew the moon's phase at 0.

## Decision

A face evokes; it never asks the wearer to act.

1. **Evocative channels as degrees of freedom.** Every channel the watch
   receives passively from the world, the sky, the body, the wrist's motion, or
   its own reserve is available to every face, used at the builder's discretion
   where the archetype calls for it and rotated across the Wheel as its own
   expressive dimension (Dimension 6, *Evocative Channels*). None is a
   checklist, and time alone remains a deliberate choice.
2. **Exclusions.** Tap actions, the face's own settings, wearer-entered targets
   (such as step goals and their percentage), complication slots, and
   notifications are out. The watch's system preferences for telling the time
   (12- or 24-hour time, the locale) stay. Where a complication would carry
   received data (weather, moon, date, body, reserve), that data is bound
   directly into the face's own form inside a `dynamicElement`.
3. **The gyroscope test.** The dial responds to the wrist; it never invites
   play.
4. **Build-time discovery.** The craft encodes no fixed list of channels. At
   each build, the builder reads Pujie's live catalogs and judges each offered
   channel against the principle, so the craft stays valid as Pujie adds
   interfaces. Named channels and recipes stand as examples only.
5. **Captures and the site.** Watch captures are clear for received
   environmental, somatic, and wrist-motion sources (`WEATHER*`,
   `ACCELEROMETER_*`, `SENSOR_*`, `HEART_RATE`, `STEP_*`), so a face reading
   them is kept with no flag; complication slots, `COMPLICATION`, `UNREAD_`,
   and `NOTIFICATION` remain flagged. The craft, not the check, keeps a
   wearer-entered target off a new face. On `escapewheel.org`, a
   watch-supplied source draws at a neutral state, `wff_web`'s 0 unless the
   face's `[person.sample_data]` sets a chosen value, with no browser sensor
   hooks, pointer input, or synthetic tilt drift, in keeping with ADR 0004. The
   moon's phase, which the watch computes from the date, is computed from the
   date on the site.

## Consequences

- `craft/skills/pujie-sigils/SKILL.md` and
  `craft/skills/pujie-sigils/references/style_atlas.md` hold the principle,
  the boundary of action, the gyroscope test, build-time discovery, and
  Dimension 6's rotation, in the craft's positive voice, and offer no tap
  action or complication slot as a tool.
- `tools/check/src/personal.rs` flags only `COMPLICATION`, `UNREAD_`, and
  `NOTIFICATION` sources, besides complication slots.
- The published faces stay as they are, Panthera's step goal among them; the
  rules govern the faces built after the craft change reaches the circle.
```

The README's ADR index gains its row.

## Tests

### What proves the change works

The commands are those of `docs/new-entry.md`: `cargo test -p face-check`, then `sh tools/build-tool.sh face-check` and, for each face, `target/bin/face-check face faces/<face>/face` and `target/bin/face-check gap faces/<face>/face vendor/wff_web/coverage.json`.

1. **`face-check` unit tests:**
   - `personal::tests::heart_rate_and_steps_leave_captures_clear` is replaced by a test that `HEART_RATE`, `STEP_COUNT`, `STEP_GOAL`, `STEP_PERCENT`, `WEATHER.TEMPERATURE`, `WEATHER.CONDITION`, `WEATHER.IS_DAY`, `ACCELEROMETER_ANGLE_X`, and a source under `SENSOR_` give an empty `personal_sources` and `captures_clear() == true`. `STEP_PERCENT` is asserted by name. The `SENSOR_` fixture's name is arbitrary under its prefix, and the test says so.
   - `personal::tests::complications_and_personal_sources_are_found` keeps its assertions and gains `COMPLICATION.TEXT` and a `NOTIFICATION`-prefixed source, each making `captures_clear()` false, beside the `ComplicationSlot` and `UNREAD_NOTIFICATION_COUNT` it holds.
   - `gap::tests` gains assertions that `WEATHER.*`, `ACCELEROMETER_*`, `SENSOR_*`, `HEART_RATE`, and `BATTERY_*` sources are device data and not gaps, while an uncovered source that is not device data is still caught.
2. **The moon's phase:** the patch's unit tests give each source at instants reckoned from a published table of the moon's phases, and the proof page draws a fixture reading `MOON_PHASE_POSITION`, `MOON_PHASE_TYPE`, and `MOON_PHASE_TYPE_STRING` at fixed dates whose phases are known, and the remade coverage list makes a face reading them clear of the gap check.
3. **Every published face:** `face-check face` and `face-check gap` for every face in `faces/`, and `target/bin/site check`, pass as before, with every face's capture clear.
4. **The craft, in review:**
   - Every mention in `craft/skills/pujie-sigils/` of a tap action, a setting, a target, or a slot states its boundary positively, and nothing there offers one as a tool, a dimension, or a recipe.
   - `SKILL.md` states the evocative principle, the boundary of action with each reason, the gyroscope test, build-time discovery from Pujie's live catalogs, Dimension 5 (*Kinetic & Threshold Physics*), Dimension 6 (*Evocative Channels*) with its rotation, and the channels' record in Morphology and the private notes.
   - Every named tag in `style_atlas.md` (`[moon_days]`, `[wthr_is_day]`, `[lst_heart]`, `[steps]`, `[bat_w]`) stands as an example confirmed in `listDataTags`.
   - `python3 craft/bin/check` passes.

### What no test may freeze

- The prose of `SKILL.md`, `style_atlas.md`, or the new ADR, so later editorial and visual-study passes stay free to refine the craft.
- Any closed list of Pujie data tags or channel families, against the decision of 2026-12-18 16:51Z.
- Any per-face channel quota or bar on a time-only face, since time alone by the archetype's choice is valid.
- Pixel-level parity between `wff_web` and the watch for sensor, weather, or wrist-motion channels, which ADR 0004 governs.

## The records

- **Add:** the ADR drafted in 3.7, with its row in the README's index.
- **No amendment to ADR 0004:** Decision 3 obeys ADR 0004 as written.
- **Correct:** `docs/face-code.md`, where it says what is checked of a sitting (lines 59–61) and which faces read the watch (lines 130–139: its "Nine faces read data from the watch" is ten at `59eb539a`, Tincture's battery the one it omits), so that it says a face reading weather or the wrist's motion is kept with no flag, and names the moon's patch among the renderer's departures; `docs/new-entry.md`, where `face` "names any source of a person's own data" (lines 326–328), so that it says which sources those now are.

## The parts, in order

1. **Part 1, `escapewheel.org`** (waits on this spec's approval and filing):
   - The craft: `craft/skills/pujie-sigils/SKILL.md` and `references/style_atlas.md` (3.1, 3.2), with Step 6's wording at `59eb539a` kept.
   - The check: `tools/check/src/personal.rs` and its tests, and `gap::tests` (3.3, 3.4).
   - The moon's phase on the site, by a kept `wff_web` patch (3.4).
   - The readers: `docs/face-code.md` and `docs/new-entry.md`, and any other reader the build finds of the changed names.
   - The ADR (3.7).
   - Two neighbors are in flight on the same files. `face-packages-off` edits `tools/check/src/personal.rs`, every `faces/*/manifest.toml`, and the site tools, and claims ADR 0043; the wheel-architecture plan edits `pujie-sigils` (prior faces' Morphology paths, and the hand-offs to the renderer). Whichever change lands second rebases on the first.

No other repository has a part: the crafting circle reads the craft from `main` (3.6).

## Completion

The change is done when all of the following are true:

- `craft/skills/pujie-sigils/SKILL.md` states, in the craft's positive voice, the evocative principle, the boundary of action with each reason (tap actions, the face's own settings, wearer-entered targets such as step goals and their percentage, complication slots, and notifications, with the watch's system format preferences available), the gyroscope test, build-time discovery from Pujie's live catalogs with no fixed list, Dimension 5 (*Kinetic & Threshold Physics*), Dimension 6 (*Evocative Channels*) joining the Wheel's rotation by each face's reads line and Morphology, and the channels' record in the private notes.
- `craft/skills/pujie-sigils/references/style_atlas.md` offers no `tapAction`, `listTapActions`, or Wear OS `complication` slot as a tool (Lineages 40, 42, and 44, and `Local Time & Expressions`), frames every named tag as an example confirmed in `listDataTags`, and holds the evocative-channel and wrist-motion idioms under build-time discovery and the gyroscope test.
- `tools/check/src/personal.rs` clears `WEATHER*`, `ACCELEROMETER_*`, `SENSOR_*`, `HEART_RATE`, and `STEP_*` while complication slots, `COMPLICATION.*`, `UNREAD_*`, and `NOTIFICATION*` stay flagged, with passing tests, and every published face passes as before.
- A face reading the format's `MOON_PHASE_*` sources passes the keep gate and is drawn from the date on the site.
- `site/face.js` draws from static sample data alone, with no sensor prompts, pointer parallax, or synthetic tilt drift.
- The ADR is filed with its index row, `docs/face-code.md` and `docs/new-entry.md` are corrected, Part 1 is merged to `main`, and the first circle that starts at or after its commit reads the changed craft.

## The outside review

Reviewed by claude-opus-5-5 (the model the run's record shows), read-only, against escapewheel.org at `59eb539ad525`, weforge-method at `c0260fe4`, and the private workings repository. It returned 18 findings, 2 of them blocking. The approver checked each one against the live repository before deciding it. All 18 are taken, T6 and T14 another way. Each resolution is written into the body above, as filed; this section is their record.

- **T1 (blocking), taken: the craft's wording.** A standing decision of the operator's (2026-12-08) says that everything the crafting circle reads is written to encourage and never to forbid. The drafted craft text forbade throughout ("never", "Exclusions", "fails the test"), while the live craft states its boundaries positively. So every drafted passage for `SKILL.md` and `style_atlas.md` is direction, not wording, and the build writes each boundary as the quality wanted, keeping its whole line and its reason. The new section takes a title that names the quality. Test 4 checks that each such mention states the boundary positively and that nothing offers one as a tool. The ADR may state the decision plainly. The designer's packet did not carry this decision. *In the body:* the decisions before the session, 3.1 and 3.2, Tests 4, and 3.7.
- **T2 (blocking), taken: the face counts.** At `59eb539ad525`, 26 faces are published: 16 read time alone, and 10 read device data. The Tests, Parts, Completion, Non-goals, and Constraints say "every published face", with no count, and the ADR's Context gives none. Decision 1's reason stands as given. `docs/face-code.md`'s "Nine faces read data from the watch" is corrected in the build. *In the body:* Intent, Decision 1's Since the session, The records, and the sections named.
- **T3, taken: `STEP_*` in the check.** Removing `STEP_` from `PERSONAL_SOURCES` clears `STEP_PERCENT`, whose value follows from `STEP_COUNT` and `STEP_GOAL`, both clear today. Decision 2's disallowing of `STEP_GOAL` is read as a rule of the craft, because Panthera reads it and published faces stay as they are. The test asserts `STEP_PERCENT` by name. *In the body:* 3.3, Tests 1, and Answered from silence #14 and #15.
- **T4, taken: weather and a place.** Option B's carve-out is not part of the choice, and the whole `WEATHER` prefix is cleared, on the reading that no format weather source names a place; the filing checked that reading against the format's reference. A face's sample values for weather and the wrist's motion are chosen neutral values, never read from the watch, and the claim of an "existing convention" in Panthera's values is struck. *In the body:* 3.3, 3.5, and #16.
- **T5, taken: readers the spec missed.** `tools/site/src/package.rs`'s `reads()` knows `WEATHER`, `ACCELEROMETER_`, `Gyro`, and `MOON_PHASE_`, and not `SENSOR_`, so a face reading a `SENSOR_*` source fails the site check. `tools/site/src/served.rs` refuses a text in the face's own font that shows a source whose values the site does not know. `docs/face-code.md` (lines 59–61, 130–139) and `docs/new-entry.md` are readers too. Clearing `SENSOR_` in `personal.rs` stands, and takes effect once a real `SENSOR_` source has a word on the Installation page. *In the body:* 3.4 and The records.
- **T6, taken another way: the moon's phase.** Moon phase is a channel the operator named, and today it fails the keep gate. A value the watch computes from the date is not frozen in sample data. If Pujie's lunar binding exports as a `MOON_PHASE_*` source, a kept `wff_web` patch computes it from the date and `MOON_PHASE_` leaves the gaps; if it exports as an expression on the time, nothing is needed. Which applies was left to the plan. *In the body:* 3.4, Tests 2, and #17.
  *Amended 2026-12-20 by the liaison, as approver, on F1 of the plan's review:* the plan could not establish Pujie's export, which answers only through Pujie on the operator's phone, and the liaison decided that the patch is built whatever the export is, computing the true new moon (Meeus's series) and tested against a published phase table, as the review's F2 asks. The moon's completion item became: a face reading the format's `MOON_PHASE_*` sources passes the keep gate and is drawn from the date on the site. *Reason, the liaison's:* the format's only moon sources are computed from the date, so the patch keeps the renderer true to the format under ADR 0004 whatever Pujie's export is; it costs nothing if Pujie uses a time expression, and it keeps the first moon face from being held at its keep gate; the condition first set cannot be settled from the city, and a probe by the operator's hand would gate the build for a fact that no longer changes the work. This amendment supersedes T6's condition, which is kept above.
- **T7, taken: the `personal.rs` edit** is named by content, not line numbers, since the block as drafted would not compile over the lines it named. *In the body:* 3.3.
- **T8, taken: a neighbor in flight.** `face-packages-off` edits `personal.rs`, every `faces/*/manifest.toml`, and the site tools, and claims ADR 0043. This change takes its ADR number at filing, and whichever change lands second rebases on the first. *In the body:* 3.7 and The parts.
- **T9, taken: sample data.** The serializer is already general (`json_of` in `tools/site/src/source.rs`), so the step to inspect and widen it is struck. A test may cover a check that refuses an unquoted dotted key, which TOML makes a nested table and which is silently dropped today; if one is added, it is listed as an answer from silence. *In the body:* 3.5.
- **T10, taken: which settings are out.** The settings boundary covers the face's own configuration (`UserConfigurations`, `CONFIGURATION.*`) and targets the wearer enters. The watch's system format preferences (12- or 24-hour time, the locale) stay, since five published faces read them. The operator would have answered this. *In the body:* 3.1 #4, 3.7, #18, and For the operator.
- **T11, taken: notifications.** Leaving notifications and unread counts out narrows "every channel the face receives", and is marked as one the operator would have answered. The design's answer stands until they say otherwise. *In the body:* #3 and For the operator.
- **T12, taken: sample-data practice.** Only Panthera sets sample values; every other face reading device data is drawn at `wff_web`'s 0, the neutral default. A face sets a value only where 0 draws wrongly, by the entry routine's existing hand on `[person]`. *In the body:* Decision 3's Since the session, 3.5, and #19.
- **T13, taken: rotation's source.** Published Morphology lines do not reliably name channels, so rotation reads each face's published reads line alongside its Morphology. The claim in #5 that a fifth sub-heading would break `site_entry_standard.md` or the templates is struck, since nothing reads those sub-headings' names; its choice stands on keeping Morphology's four. *In the body:* 3.1 #5 and #7, and #5.
- **T14, taken another way: the workings repository.** It brings its checkout of escapewheel.org to `main` at each circle's start and has no live reader of the renamed names, so it has no part. The change is complete when the next circle reads the craft at or after Part 1's commit. *In the body:* 3.6, The parts, and Completion.
- **T15, taken: claim corrections.** Since `0d1f6dd593a3`, `SKILL.md` changed in two places (Step 6's install offer, and the render note at line 88), `archetypal-invocation/SKILL.md` in one, and `tools/site` in several, and two faces were published. The opening summary is on line 7. Step 6 still holds "each subtle kinetic or somatic cue". The commands are `cargo test -p face-check`, `sh tools/build-tool.sh face-check`, and `face-check face` and `gap` for each face. `wff_web` names no `WEATHER`, `ACCELEROMETER`, or `SENSOR` source, draws `Gyro` while awake, and with no data its values are 0. Of the designer's unverified items, only Pujie's catalogs, simulator, and export remain. *In the body:* 3.1, 3.5, Tests, and the unverified claims.
- **T16, taken: the tests' claims.** `gap::tests` asserts only `STEP_COUNT` among device data, so it gains explicit assertions for the prefixes the design relies on, and fixture names such as a `SENSOR_` source are marked arbitrary under their prefix. *In the body:* 3.4 and Tests 1.
- **T17, taken: the keep gate.** `face-check face` gates keeping every new face, not only captures, so after this change a face reading weather or the wrist's motion is kept with no flag to the operator. *In the body:* 3.3, 3.7, and The records.
- **T18, taken: a second neighbor.** The wheel-architecture plan edits `pujie-sigils`; whichever change lands second rebases on the first. *In the body:* The parts.

Approved 2026-12-20 by the liaison, with this triage.

## Answered from silence

1. **The new section's place in `SKILL.md`:** after `## The Transmutation Gate` and before `## Seven Expressive Dimensions & Rotation`. *Reason:* The evocative boundary applies the Transmutation Gate's below-conscious-attention principle to what the face receives and asks, and it defines its terms before Dimension 6 uses them. *Made by:* the designer.
2. **The three-part judgment of a channel (received, answering the wrist's natural arc, horological).** *Reason:* It turns the decisions of 2026-12-18 16:43Z and 16:51Z into a test a builder can apply to any interface Pujie adds. *Made by:* the designer.
3. **Notifications and unread counts left out of the face's range.** *Reason:* They call conscious attention to outside messages, against the evocative principle, and they are already flagged as personal data in `personal.rs`. *Made by:* the designer, as one the operator would have answered (T11).
4. **Goal-derived ratios (such as `STEP_PERCENT`) left out with `STEP_GOAL` in the craft.** *Reason:* A ratio to a step goal depends on the goal the wearer entered, which Decision 2 excluded. *Made by:* the designer.
5. **Channel rotation recorded in Morphology's existing *Kinetic choreography*, with no fifth Morphology sub-heading.** *Reason:* Builders orient from published entries, never other workings' private notes, and Morphology keeps its four sub-headings. *Made by:* the designer; its reason amended by the approver (T13).
6. **The atlas's "Five Orthogonal Axes" kept at five, with Dimension 6 tied in by a short note and the Idioms section.** *Reason:* The atlas already keeps its spatial and horological axes apart from `SKILL.md`'s optical and kinetic dimensions, treating the latter in its Idioms; keeping that split states each rule once. *Made by:* the designer.
7. **Lineage 42's heading ("Complications: Perpetual Calendar & Moonphase") kept, its recipe drawing subdials as native rings.** *Reason:* In horology a complication is a function beyond the time; only Wear OS's tappable, wearer-filled slot leaves the craft. *Made by:* the designer.
8. **Lineage 40's bezel set to the hour or turned by a live expression, and Lineage 44's red LED lit on wake.** *Reason:* Both lineages stay whole while no tap action remains. *Made by:* the designer.
9. **Decision 2 carried out by narrowing `PERSONAL_SOURCES` and dropping `NOT_SENSITIVE`, rather than by widening `NOT_SENSITIVE`.** *Reason:* The received families are prefixes whose exact sources are found at build time; a list of exact names would fail silently on a new one, while the narrowed list matches the decision and keeps Panthera clear. *Made by:* the designer.
10. **`DEVICE_DATA` in `gap.rs` left as it is, with no speculative prefix added ahead of a real export.** *Reason:* The received families are already in it, and an unverified prefix could hide a real gap in `wff_web`'s coverage. *Made by:* the designer.
11. **A new ADR rather than an amendment to ADR 0004.** *Reason:* ADR 0004 governs how face code is kept and drawn, which Decision 3 obeys; the evocative boundary is a decision of its own. *Made by:* the designer.
12. **A wrist-motion source at rest is 0.** *Reason:* It is the timepiece at rest on the page, and it is `wff_web`'s default, so it needs no sample value (#19). *Made by:* the designer; amended by the approver (T4, T12).
13. **Step 6's cue phrase changed from "kinetic or somatic cue" to "kinetic or evocative-channel cue", the rest of Step 6 kept.** *Reason:* Delivery's cues meet weather, lunar, and wrist-motion bindings on the same footing, with no reopening of Step 6's settled wording. *Made by:* the designer.
14. **`STEP_PERCENT` cleared in the check with the rest of `STEP_*`.** *Reason:* Its value follows from `STEP_COUNT` and `STEP_GOAL`, both already clear. *Made by:* the approver (T3).
15. **Decision 2's disallowing of `STEP_GOAL` kept in the craft, not in the check.** *Reason:* Panthera reads it, and published faces stay as they are. *Made by:* the approver (T3).
16. **No carve-out for a weather source that names a place.** *Reason:* No format weather source names one, as the format's reference showed at filing; one that did would stay flagged. *Made by:* the approver (T4).
17. **The moon's phase on the site computed from the date by a kept `wff_web` patch, from the true new moon, whatever Pujie's lunar binding exports.** *Reason:* ADR 0004 and Decision 3; a value the watch computes from the date is not frozen in sample data; the format's only moon sources are computed from the date, so the patch keeps the renderer true to the format whatever Pujie's export is, at no cost if Pujie uses a time expression. *Made by:* the approver (T6), amended by the approver on 2026-12-20 from "if Pujie exports it as a `MOON_PHASE_*` source".
18. **The settings boundary covers the face's own configuration and targets the wearer enters, not the watch's system format preferences.** *Reason:* Five published faces read 12- or 24-hour time, and those preferences ask nothing of the wearer at the face. *Made by:* the approver, as one the operator would have answered (T10).
19. **`wff_web`'s 0 is the neutral default for an unset watch-supplied source, and a face sets a sample value only where 0 draws wrongly.** *Reason:* It is current practice, and it names who writes the value. *Made by:* the approver (T12).

## Non-goals

- Changing any published face, including Panthera, which reads `STEP_GOAL` and stays as it is.
- Changing `craft/skills/archetypal-invocation/SKILL.md` or its rule for the mark.
- Changing the songs (`suno-sigils`), the Field notes, or how the wearer is engaged anywhere outside a watch face.
- Adding browser sensor permissions, pointer parallax, or synthetic animation to `site/face.js`.
- Writing a fixed catalog of Pujie data tags or format sensor elements into the craft.

## Constraints

- **No closed channel list:** the craft stays valid without edits when Pujie adds passive sensor or environmental interfaces.
- **No excluded tool offered:** nothing in `pujie-sigils` or `style_atlas.md` points a builder toward a tap action, the face's own setting, a wearer-entered target, or a Wear OS `complication` slot, and every boundary is stated as the quality wanted.
- **Every published face unbroken:** each one, with its manifest, passes its checks as before, unchanged.
- **ADR 0004 intact:** every kept face is drawn live from its code on `escapewheel.org`, with no still image standing in for it.
- **Private notes stay private:** rotation reads each prior face's published reads line and Morphology, never another working's private notes.
- **Step 6 settled:** Step 6 of `pujie-sigils/SKILL.md` keeps the wording it has at `59eb539a`, but for its cue phrase.

## For the operator

Two boundaries of the operator's principle were drawn without them; each is answered by the approver (T10, T11), and they may answer it differently:

1. **Which wearer settings are out.** The boundary is read as the face's own configuration (`UserConfigurations`, `CONFIGURATION.*`) and targets the wearer enters (such as a step goal). The watch's system format preferences (12- or 24-hour time, the locale), which five published faces read, stay available.
2. **Notifications and unread counts.** They are received without action, yet the craft leaves them out of a face's range, because they call attention to outside messages and carry personal content.

## Unverified repository claims (for the plan)

1. What data tags, sensor channels, or element and layer properties Pujie's live catalogs offer beyond the tags the craft names, in particular whether and how Pujie offers the wrist's tilt and further weather and lunar tags.
2. Whether Pujie's `setSimulation` can set channel values beyond `time`.
3. Which format sources or elements Pujie emits when it exports a weather, lunar, or wrist-motion binding (`WEATHER.*`, `MOON_PHASE_*`, `ACCELEROMETER_*`, `<Gyro>`, or expressions on the time).

The craft's text is written so that it holds whatever the first two answers are, and the moon's patch is made whatever the third is (3.4).

## Mid-session asks

None.

## Left to the plan

- Plan the kept `wff_web` patch for the moon (3.4).
- Find every other reader of the changed names (`Tactile Interaction`, `Kinetic & Live-Signal Physics`, `listTapActions`, `NOT_SENSITIVE`, `PERSONAL_SOURCES`) in `escapewheel.org` and bring it into line.
- Take the ADR's number at filing, and order Part 1's tasks against the two neighbors in flight.
- Decide whether to add a check refusing an unquoted dotted key in `[person.sample_data]` (T9), and if it does, list it as an answer from silence.
