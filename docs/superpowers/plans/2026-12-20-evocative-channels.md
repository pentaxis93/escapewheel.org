# Evocative Channels Implementation Plan

> **For agentic workers:** Use superpowers:executing-plans for the tasks
> in order, or superpowers:subagent-driven-development with a fresh
> context for each task. Steps use checkbox (`- [ ]`) syntax. Read this
> plan with the approved design beside it: a task that writes the craft
> takes its direction from the design's section it names.

**Goal:** Make the craft take every channel a watch receives as a degree
of freedom found at build time, and nothing that asks the wearer to act,
and make the capture check and the site treat a face that reads those
channels truly.

**Architecture:** The craft (`pujie-sigils/SKILL.md` and its atlas)
gains a section on what the face receives and a sixth dimension for it,
written in the craft's positive voice. The capture check narrows its
personal sources to complications and notifications. A kept `wff_web`
patch computes the format's moon sources from the date, and the
coverage list remade from the patched source takes them out of the
gaps. The readers and a new ADR record it.

**Tech Stack:** Rust for the check (`tools/check`), TypeScript for the
kept `wff_web` patch (built to the vendored ES module), Node for the
proof page's test, and Markdown for the craft, the documents, and the
ADR. The patch is to the renderer this repository already vendors in
TypeScript, as
[ADR 0002](../../adr/0002-machinery-built-for-escapewheel-org-is-written-in-rust.md)
allows for code that is not this repository's own machinery.

---

Slug: `evocative-channels`

Home: escapewheel.org

Date: 2026-12-20

**Spec:** `docs/superpowers/specs/2026-12-18-evocative-channels-design.md`

## What the plan settles

The design left four things to the plan. Each is settled here, with its
reason.

1. **The moon's patch is built whatever Pujie's export proves to be.**
   The design keeps the patch for the case where Pujie's lunar binding
   exports as a `MOON_PHASE_*` source, and asks the plan to establish
   which case holds. Pujie's export can be read only through Pujie on
   the operator's phone, and the brief puts any such reading in the
   operator's hands with nothing waiting on it, so the plan cannot read
   it. What can be read settles the choice: the Watch Face Format's only
   lunar sources are `MOON_PHASE_POSITION`, `MOON_PHASE_TYPE`, and
   `MOON_PHASE_TYPE_STRING`, which the watch computes from the date;
   `tools/site/src/package.rs` already reads `MOON_PHASE_` as computed
   from the date; and `wff_web` at the pin names none of them, so a face
   reading them waits at the keep gate today. Built now, the patch makes
   the renderer true to the format for any face that reads the format's
   own moon sources, and a face that binds the moon by an expression on
   the time draws as it does today. Without it, the first circle that
   binds the moon would find its face held at sealing. The patch finds
   the true new moon, since a mean month can miss the day near one, and
   is dropped when upstream draws the moon.
2. **Other readers of the changed names.** At `59eb539a`, `git grep`
   finds `Tactile Interaction`, `Kinetic & Live-Signal Physics`,
   `listTapActions`, `tapAction`, and `complication` slots only in
   `pujie-sigils/SKILL.md` and `references/style_atlas.md`, and
   `NOT_SENSITIVE` and `PERSONAL_SOURCES` only in
   `tools/check/src/personal.rs`. `docs/face-code.md` and
   `docs/new-entry.md` read the rules the change moves. Task 1.6 greps
   again on the tree it lands on.
3. **The ADR's number.** `face-packages-off` claims 0043, so this change
   files 0044, unless `main` holds 0044 when Task 1.6 runs, in which case
   it takes the next free number.
4. **No check on unquoted dotted keys.** The design allows a check that
   refuses an unquoted dotted key in `[person.sample_data]`. The plan adds
   none: no face sets a weather value today, a face sets one only where
   0 draws wrongly (the design's 3.5), and the entry routine's hand on
   `[person]` writes it. If a check is wanted, it belongs with the first
   face that sets such a value. This is an answer from silence, made by
   the plan.

## Order and time

| Stage | What | Start and finish |
| --- | --- | --- |
| 1 | Tasks 1.1 to 1.6 | Start once this plan is approved. Each task commits on the part's branch. |
| 2 | Task 1.7 | Rebase on `main` as it then stands, run every check, open one patch, and have it reviewed. |
| 3 | Merge | The patch changes the craft, so it merges outside the crafting circle's hours, which run from 05:30 UTC until the liaison's mail that the day's circle has closed. The Mayor keeps the hours. |

**Two neighbors are in flight on the same files.** `face-packages-off`
edits `tools/check/src/personal.rs`, every `faces/*/manifest.toml`, the
site tools, `docs/face-code.md`, `docs/new-entry.md`, and `docs/site.md`,
and claims ADR 0043. The wheel-architecture plan edits `pujie-sigils`
(prior faces' Morphology paths and the hand-offs to the renderer).
Whichever change lands second rebases on the first. The edits here are
small and named by content, so a rebase keeps each one's sense: in
`personal.rs`, `face-packages-off` moves the certificate code out and
leaves `PERSONAL_SOURCES`, `NOT_SENSITIVE`, and `is_personal` where they
are. Where a rebase meets a sentence the neighbor rewrote, this change's
sentence is written again into the neighbor's text, saying the same
thing.

## Where the work lives

| Responsibility | Files |
| --- | --- |
| The capture check | `tools/check/src/personal.rs` |
| The gap check's tests | `tools/check/src/gap.rs` (tests only) |
| The moon on the site | `vendor/wff_web/patches/0002-compute-the-moon-phase-from-the-date.{patch,md}`, `vendor/wff_web/dist/index.js`, `vendor/wff_web/coverage.json`, `proof/test/moon-phase/`, `tools/frames/test-proof.mjs` |
| The craft | `craft/skills/pujie-sigils/SKILL.md`, `craft/skills/pujie-sigils/references/style_atlas.md`, `craft/docs/workflows.md` (the build row) |
| The readers and the record | `docs/face-code.md`, `docs/new-entry.md`, `docs/adr/0044-a-face-evokes-and-never-asks-the-wearer-to-act.md`, `README.md` (its ADR index) |

## Parts in order

### Part 1: escapewheel.org, the craft takes what a face receives and the site draws it true

The craft states that a face evokes and never asks the wearer to act:
every channel the watch receives from the world, the sky, the body, the
wrist's motion, or its own reserve is a degree of freedom the builder
finds in Pujie's live catalogs at each build, and the channels rotate
across the Wheel as Dimension 6. Tap actions, the face's own settings,
targets the wearer enters, complication slots, and notifications leave
the craft's range, each boundary written as the quality wanted. The
capture check holds the received families not personal, so a face
reading them is kept with no flag. The site computes the moon's phase
from the date by a kept `wff_web` patch. The readers say so, and ADR
0044 records the decision. Done when one reviewed patch has merged to
`main` outside the circle's hours, with `bin/check` passing on the tree
it merges, and the first circle that starts at or after the merge reads
the changed craft. No published face changes, and no page's text
changes. The site's output does change in one file: the next render
carries the patched renderer as a new `assets/wff_web.js`, which the
next canonical publication from `main` deploys (`docs/site.md`,
"Publishing"). The change's completion waits on no publication.

**Requirements**

1. `tools/check/src/personal.rs` flags as personal only `COMPLICATION`,
   `UNREAD_`, and `NOTIFICATION` sources, beside complication slots, and
   `NOT_SENSITIVE` is gone. Its tests prove that `HEART_RATE`,
   `STEP_COUNT`, `STEP_GOAL`, `STEP_PERCENT` (by name), weather, wrist
   motion, and a `SENSOR_` source leave captures clear, and that each of
   a complication's data, an unread count, and a notification source
   alone does not.
2. `gap::tests` asserts that weather, wrist-motion, `SENSOR_`, heart-rate,
   battery, and step sources are device data and not gaps, and that a
   source neither covered nor device data is still a gap.
3. A kept `wff_web` patch computes `MOON_PHASE_POSITION`,
   `MOON_PHASE_TYPE`, and `MOON_PHASE_TYPE_STRING` from the instant, by
   the days since the true new moon and the bands of the format's
   reference, tested against a published table of the moon's phases,
   with its upstream report beside it. The vendored bundle is rebuilt from the pin with both kept
   patches, and the coverage list is remade from the patched source, so
   a face reading the moon is clear of the gap check. A proof fixture
   draws the three sources at known dates.
4. `pujie-sigils/SKILL.md` carries the design's 3.1 in the craft's
   positive voice: the opening, the Core Mandate, the Transmutation
   Gate, a new section on what the face receives (finding channels at
   build time, the three-part judgment, the example families, the
   gyroscope test, and the boundary of action with each reason),
   Dimensions 5 and 6 with rotation by the reads line and Morphology, the
   toolkit's four engines, Steps 3, 5, 6, and 7, and Morphology. Step 6
   keeps its wording but for its cue phrase. The new section is the one
   home of the judgment and the boundary, and the craft's workflow map
   names the channels among what the face's renderer writes.
5. `references/style_atlas.md` carries the design's 3.2: the note after
   the five axes, Lineages 8, 15, 37, 40, 41, 42, and 44, the idioms,
   `Local Time & Expressions`, and the seasonal plates. Every named tag
   stands as an example confirmed in `listDataTags`, and nothing offers a
   tap action or a complication slot as a tool.
6. `docs/face-code.md` and `docs/new-entry.md` say what the check now
   flags, that a face reading weather or the wrist's motion is kept with
   flag from the personal-data check, which faces read the watch (ten),
   the kept moon patch among the renderer's departures, the proof
   fixture, and the sample data's rule beside the manifest's `[person]`
   table. ADR 0044 is filed
   from the design's 3.7 with its row in the README's index.
7. `cargo test -p face-check`, `face-check face` and `face-check gap` on
   every face, the proof page's test, `python3 craft/bin/check`,
   `bin/check`, and `tools/test/course-db.sh` pass on the rebased tree, and the patch is reviewed and
   merged outside the circle's hours.

#### Task 1.1: the capture check clears what the watch receives

**Covers:** 1

**Files:** Modify `tools/check/src/personal.rs` (the doc comment above
`PERSONAL_SOURCES`, `PERSONAL_SOURCES`, `NOT_SENSITIVE`, `is_personal`,
and the module's tests).

- [ ] **Write the failing tests.**

In the `tests` module of `tools/check/src/personal.rs`, replace
`heart_rate_and_steps_leave_captures_clear` whole with:

```rust
    #[test]
    fn received_channels_leave_captures_clear() {
        // SENSOR_LIGHT is an arbitrary name under its prefix: the format
        // defines no SENSOR_ source today.
        let xml = r#"<WatchFace><Scene><PartText><Text>[HEART_RATE] [STEP_COUNT]/[STEP_GOAL] [STEP_PERCENT]</Text></PartText><PartText><Text>[WEATHER.TEMPERATURE] [WEATHER.CONDITION] [WEATHER.IS_DAY]</Text></PartText><PartText><Text>[ACCELEROMETER_ANGLE_X] [SENSOR_LIGHT]</Text></PartText></Scene></WatchFace>"#;
        let r = face(xml, &[]).unwrap();
        assert!(
            !r.personal_sources.contains("STEP_PERCENT"),
            "the step goal's share follows from two clear sources"
        );
        assert!(r.personal_sources.is_empty(), "{:?}", r.personal_sources);
        assert!(r.captures_clear());
    }
```

At the end of `complications_and_personal_sources_are_found`, after its
last assertion, add:

```rust
        // Each of these alone keeps a capture from being clear.
        // NOTIFICATION_COUNT is an arbitrary name under its prefix.
        for source in [
            "COMPLICATION.TEXT",
            "UNREAD_NOTIFICATION_COUNT",
            "NOTIFICATION_COUNT",
        ] {
            let xml = format!(
                "<WatchFace><Scene><PartText><Text>[{source}]</Text></PartText></Scene></WatchFace>"
            );
            let r = face(&xml, &[]).unwrap();
            assert!(r.personal_sources.contains(source), "{source}");
            assert!(!r.captures_clear(), "{source}");
        }
```

- [ ] **Run them and see the first fail.**

Run: `cargo test -p face-check personal::tests`
Expected: `received_channels_leave_captures_clear` FAILS at its first
assertion, printing "the step goal's share follows from two clear
sources" (today `STEP_PERCENT` is flagged; the later assertions are not
reached). `complications_and_personal_sources_are_found` passes.

- [ ] **Narrow the personal sources.**

Replace the doc comment, `PERSONAL_SOURCES`, `NOT_SENSITIVE` (with its
doc comment), and `is_personal` with:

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

- [ ] **Run the crate's tests.**

Run: `cargo test -p face-check`
Expected: all pass. Run `cargo clippy -p face-check --all-targets -- -D warnings`
and `cargo fmt --check -p face-check`; both are clean.

- [ ] **Commit.**

```bash
git add tools/check/src/personal.rs
git commit -m "Hold weather, the body, and the wrist's motion not personal in the capture check"
```

Verify: `cargo test -p face-check` passes, and `grep -n NOT_SENSITIVE
tools/check/src/personal.rs` prints nothing.

#### Task 1.2: the gap check's tests name the device data the design relies on

**Covers:** 2

**Files:** Modify `tools/check/src/gap.rs` (tests only).

`DEVICE_DATA` already holds every prefix below, so this test passes at
once: it fixes in a test what the design relies on, which today only
`STEP_COUNT` asserts.

- [ ] **Add the test.**

In the `tests` module of `tools/check/src/gap.rs`, after
`gaps_are_named`, add:

```rust
    #[test]
    fn received_channels_are_device_data() {
        // SENSOR_LIGHT is an arbitrary name under its prefix.
        let xml = r#"<WatchFace><Scene><PartText><Text>[WEATHER.TEMPERATURE] [WEATHER.IS_DAY] [ACCELEROMETER_ANGLE_X] [SENSOR_LIGHT] [HEART_RATE] [BATTERY_PERCENT] [STEP_PERCENT] [ORBIT_COUNT]</Text></PartText></Scene></WatchFace>"#;
        let r = check(xml, &coverage(), &BTreeSet::new()).unwrap();
        for s in [
            "WEATHER.TEMPERATURE",
            "WEATHER.IS_DAY",
            "ACCELEROMETER_ANGLE_X",
            "SENSOR_LIGHT",
            "HEART_RATE",
            "BATTERY_PERCENT",
            "STEP_PERCENT",
        ] {
            assert!(r.device_data.contains(s), "{s} is device data");
            assert!(!r.sources.contains(s), "{s} is not a gap");
        }
        assert!(
            r.sources.contains("ORBIT_COUNT"),
            "a source neither covered nor device data is a gap"
        );
        assert!(!r.clear());
    }
```

- [ ] **Run it.**

Run: `cargo test -p face-check gap::tests`
Expected: all pass, the new test among them. Clippy and fmt as in
Task 1.1 are clean.

- [ ] **Commit.**

```bash
git add tools/check/src/gap.rs
git commit -m "Assert in the gap check's tests that every received family is device data"
```

Verify: `cargo test -p face-check gap::tests::received_channels_are_device_data`
passes.

#### Task 1.3: the site computes the moon's phase from the date

**Covers:** 3

**Files:** Create
`vendor/wff_web/patches/0002-compute-the-moon-phase-from-the-date.patch`
and `.md`, `proof/test/moon-phase/{watchface.xml,resources.json,fixture.json}`
and its three `expected-*.png`; modify `vendor/wff_web/dist/index.js`,
`vendor/wff_web/coverage.json`, `vendor/wff_web/README.md` (only if its
line on `patches/` reads as if it holds one patch),
`tools/frames/test-proof.mjs`.

The work is done in a fresh scratch clone of `wff_web`, and only the
patch, the built bundle, and the remade coverage list come back to the
repository. Every block below names its paths in full, so each runs in a
fresh shell from the repository's root. Each block stops at its first
failure (`set -eu`).

- [ ] **Set up the frames tools and Chromium.**

The proof page's test needs `tools/frames`' dependencies and the
Playwright Chromium it pins, which `bin/check` would otherwise install
only in Task 1.7:

```bash
set -eu
(cd tools/frames && corepack pnpm install --frozen-lockfile)
[ -n "${PLAYWRIGHT_BROWSERS_PATH:-}" ] || (cd tools/frames && corepack pnpm exec playwright install chromium chromium-headless-shell)
node tools/frames/test-proof.mjs
```

Expected: the three existing fixtures pass.

- [ ] **Rebuild the kept bundle from the pin and prove the build reproduces it.**

```bash
set -eu
r=$(git rev-parse --show-toplevel)
w=/var/mnt/scratch/evocative-channels/build/wff_web
rm -rf /var/mnt/scratch/evocative-channels/build && mkdir -p /var/mnt/scratch/evocative-channels/build
git clone -q https://github.com/PatrickAuld/wff_web.git "$w"
git -C "$w" checkout -q "$(cat "$r/vendor/wff_web/COMMIT")"
git -C "$w" apply "$r/vendor/wff_web/patches/0001-keep-active-scale-for-ambient-variants.patch"
git -C "$w" -c user.name=hand -c user.email=hand@localhost commit -qam "0001"
(cd "$w" && corepack pnpm install --frozen-lockfile && corepack pnpm build)
cmp "$w/dist/index.js" "$r/vendor/wff_web/dist/index.js"
cmp "$w/dist/index.d.ts" "$r/vendor/wff_web/dist/index.d.ts"
sh "$r/tools/build-tool.sh" face-check
"$r/target/bin/face-check" coverage "$(cat "$r/vendor/wff_web/COMMIT")" "$w/docs/wff-v4-coverage.md" "$w/docs/wff-v5-coverage.md" "$w/src" | cmp - "$r/vendor/wff_web/coverage.json"
```

Expected: every `cmp` prints nothing. If one differs, stop and write the
difference on the part's bead: the patch must not carry a change of
toolchain with it.

- [ ] **Confirm the reference times.**

The tests below rest on five published times, in UTC: the new moons of
2024-01-11 11:57, 2024-06-06 12:38, and 2024-07-05 22:57, and the full
moons of 2024-01-25 17:54 and 2024-06-22 01:08. Confirm each in a
published table of the moon's phases for 2024 (the U.S. Naval
Observatory's, or an observatory's that cites it), and name the table in
the patch's report. If a time differs by more than a minute, recompute
the cases that rest on it before writing them.

- [ ] **Write the failing tests in `wff_web`.**

In `/var/mnt/scratch/evocative-channels/build/wff_web/src/expressions.test.ts`,
change the import line to

```ts
import { evaluateExpression, buildDataSources, localizedDataSources, lastNewMoonMs, moonPhaseSources } from "./expressions.js";
```

and add at the end of the file:

```ts
// ---------------------------------------------------------------------------
// The moon's phase, computed from the date
// ---------------------------------------------------------------------------

describe("moon phase", () => {
  const dayMs = 86400000;
  // Each instant is at least an hour from a band's edge, reckoned from the
  // published new moon before it.
  it.each([
    // An hour after the new moon of 2024-07-05 22:57.
    ["2024-07-05T23:57:00Z", 0, 0, "New Moon"],
    // From the new moon of 2024-06-06 12:38: 2.97 days.
    ["2024-06-09T12:00:00Z", 2, 1, "Evening Crescent"],
    // 7.22 days.
    ["2024-06-13T18:00:00Z", 7, 2, "First Quarter"],
    // 9.97 days.
    ["2024-06-16T12:00:00Z", 9, 3, "Waxing Gibbous"],
    // The full moon of 2024-01-25 17:54, 14.25 days after its new moon.
    ["2024-01-25T17:54:00Z", 14, 4, "Full Moon"],
    // The full moon of 2024-06-22 01:08 came 15.52 days after its new moon,
    // and the format names a phase by its age, so it is in the waning band.
    ["2024-06-22T01:08:00Z", 15, 5, "Waning Gibbous"],
    // 20.97 days.
    ["2024-06-27T12:00:00Z", 20, 6, "Last Quarter"],
    // 26.97 days.
    ["2024-07-03T12:00:00Z", 26, 7, "Morning Crescent"],
    // An hour before the new moon of 2024-07-05 22:57: 29.39 days.
    ["2024-07-05T21:57:00Z", 28, 0, "New Moon"],
  ] as const)("at %s", (iso, position, type, name) => {
    const s = buildDataSources(new Date(iso)).sources;
    expect([s.MOON_PHASE_POSITION, s.MOON_PHASE_TYPE, s.MOON_PHASE_TYPE_STRING]).toEqual([position, type, name]);
  });

  it("finds the published new moon within ten minutes", () => {
    for (const iso of ["2024-01-11T11:57:00Z", "2024-06-06T12:38:00Z", "2024-07-05T22:57:00Z"]) {
      const published = Date.parse(iso);
      expect(Math.abs(lastNewMoonMs(published + dayMs) - published)).toBeLessThan(10 * 60000);
    }
  });

  it("counts whole days exactly, and rolls over at the new moon", () => {
    const newMoon = lastNewMoonMs(Date.parse("2024-07-06T00:00:00Z"));
    expect(moonPhaseSources(newMoon).MOON_PHASE_POSITION).toBe(0);
    expect(moonPhaseSources(newMoon + 7 * dayMs - 1).MOON_PHASE_POSITION).toBe(6);
    expect(moonPhaseSources(newMoon + 7 * dayMs).MOON_PHASE_POSITION).toBe(7);
    expect(moonPhaseSources(newMoon - 1).MOON_PHASE_POSITION).toBe(28);
  });

  it("gives exactly 27.5 days to the new moon", () => {
    // The format's reference leaves the instant unassigned.
    const newMoon = lastNewMoonMs(Date.parse("2024-07-06T00:00:00Z"));
    expect(moonPhaseSources(newMoon + 27.5 * dayMs).MOON_PHASE_TYPE).toBe(0);
  });

  it("reads the instant, not the wall clock", () => {
    // 0.45 days after the new moon of 2024-07-05 22:57. Fourteen hours
    // ahead, the wall clock would put the moon past its first day and into
    // the evening crescent.
    const s = localizedDataSources(new Date("2024-07-06T09:45:00Z"), {}, true, "en-US", "Pacific/Kiritimati").sources;
    expect([s.MOON_PHASE_POSITION, s.MOON_PHASE_TYPE]).toEqual([0, 0]);
  });
});
```

Run: `(cd /var/mnt/scratch/evocative-channels/build/wff_web && corepack pnpm exec vitest run src/expressions.test.ts)`
Expected: red from the two missing exports and nothing else. Vitest
either refuses the file because `lastNewMoonMs` and `moonPhaseSources`
are not exported, or loads it with both undefined: then every new case
fails (each dated case at its first element, the moon's sources being
`undefined`; the others with a `TypeError` calling an undefined
function), and every earlier case passes. Any other failure is a setup
fault to mend before going on.

- [ ] **Compute the three sources.**

Every constant and comment the patch adds is in lower case or mixed
case, since the coverage list takes each upper-case word of three
letters or more in the source as a source `wff_web` supplies; the only
upper-case words it adds are the three source keys.

In `/var/mnt/scratch/evocative-channels/build/wff_web/src/expressions.ts`,
above `export function buildDataSources`, add:

```ts
// The format computes the moon's phase from the date, by the days since
// the most recent new moon. The new moon is found by the largest terms of
// Meeus's series for the true phase (Astronomical Algorithms, chapter 49),
// which keep it within a few minutes of the published times.
const dayMs = 86400000;
const moonPhaseNames = [
  "New Moon", "Evening Crescent", "First Quarter", "Waxing Gibbous",
  "Full Moon", "Waning Gibbous", "Last Quarter", "Morning Crescent",
];

function newMoonMs(k: number): number {
  const t = k / 1236.85;
  const rad = Math.PI / 180;
  const jde = 2451550.09766 + 29.530588861 * k + 0.00015437 * t * t
    - 0.00000015 * t ** 3 + 0.00000000073 * t ** 4;
  const e = 1 - 0.002516 * t - 0.0000074 * t * t;
  const m = (2.5534 + 29.1053567 * k - 0.0000014 * t * t - 0.00000011 * t ** 3) * rad;
  const mp = (201.5643 + 385.81693528 * k + 0.0107582 * t * t + 0.00001238 * t ** 3
    - 0.000000058 * t ** 4) * rad;
  const f = (160.7108 + 390.67050284 * k - 0.0016118 * t * t - 0.00000227 * t ** 3
    + 0.000000011 * t ** 4) * rad;
  const om = (124.7746 - 1.56375588 * k + 0.0020672 * t * t + 0.00000215 * t ** 3) * rad;
  const correction = -0.4072 * Math.sin(mp) + 0.17241 * e * Math.sin(m)
    + 0.01608 * Math.sin(2 * mp) + 0.01039 * Math.sin(2 * f)
    + 0.00739 * e * Math.sin(mp - m) - 0.00514 * e * Math.sin(mp + m)
    + 0.00208 * e * e * Math.sin(2 * m) - 0.00111 * Math.sin(mp - 2 * f)
    - 0.00057 * Math.sin(mp + 2 * f) + 0.00056 * e * Math.sin(2 * mp + m)
    - 0.00042 * Math.sin(3 * mp) + 0.00042 * e * Math.sin(m + 2 * f)
    + 0.00038 * e * Math.sin(m - 2 * f) - 0.00024 * e * Math.sin(2 * mp - m)
    - 0.00017 * Math.sin(om);
  // Julian ephemeris days to Unix milliseconds; the minute between
  // ephemeris and civil time is below the series' own error.
  return Math.round((jde + correction - 2440587.5) * dayMs);
}

export function lastNewMoonMs(utcMs: number): number {
  let k = Math.floor((utcMs - newMoonMs(0)) / (29.530588861 * dayMs));
  while (newMoonMs(k) > utcMs) k--;
  while (newMoonMs(k + 1) <= utcMs) k++;
  return newMoonMs(k);
}

export function moonPhaseSources(utcMs: number): Record<string, number | string> {
  // Whole milliseconds, so that a whole day counts exactly.
  const ageMs = utcMs - lastNewMoonMs(utcMs);
  const age = ageMs / dayMs;
  // The bands of the format's phase names. Its reference leaves exactly
  // 27.5 days unassigned; here it is the new moon's.
  const type = age < 0.5 || age >= 27.5 ? 0
    : age < 6.5 ? 1 : age < 7.5 ? 2 : age < 13.5 ? 3
    : age < 14.5 ? 4 : age < 20.5 ? 5 : age < 21.5 ? 6 : 7;
  return {
    MOON_PHASE_POSITION: Math.min(28, Math.floor(ageMs / dayMs)),
    MOON_PHASE_TYPE: type,
    MOON_PHASE_TYPE_STRING: moonPhaseNames[type],
  };
}
```

The two functions are exported from `expressions.ts` for its tests;
`src/index.ts` does not export them, so the bundle's types do not
change.

In `buildDataSources`, after the `sources` object's closing `};` and
before `// Configuration sources`, add:

```ts
  Object.assign(sources, moonPhaseSources(utcTimestamp));
```

In `localizedDataSources`, after the `Object.assign(result.sources, {
UTC_TIMESTAMP: utc, ... })` line, add:

```ts
  Object.assign(result.sources, moonPhaseSources(utc));
```

(`buildDataSources` there is given the wall clock as a UTC date; this
line puts the moon back on the true instant.)

Run: `(cd /var/mnt/scratch/evocative-channels/build/wff_web && corepack pnpm exec vitest run src/expressions.test.ts && corepack pnpm exec vitest run --config vitest.unit.config.ts)`
Expected: all pass. If a dated case fails by its type or position, read
the age the function gives against the published time before changing
anything: a published time off by more than a few minutes is the first
suspect.

- [ ] **Keep the patch and its report.**

```bash
set -eu
r=$(git rev-parse --show-toplevel)
w=/var/mnt/scratch/evocative-channels/build/wff_web
git -C "$w" diff HEAD -- src/expressions.ts src/expressions.test.ts > "$r/vendor/wff_web/patches/0002-compute-the-moon-phase-from-the-date.patch"
```

Write `vendor/wff_web/patches/0002-compute-the-moon-phase-from-the-date.md`
in the form of `0001-keep-active-scale-for-ambient-variants.md`: what
the pinned renderer did (it names no moon source, so a face reading one
drew it at 0 and the gap check held it as a gap); what the patch does
(finds the most recent true new moon by Meeus's series and gives the
three sources by the format's bands, on the true instant where a zone is
given, with the 27.5-day tie given to the new moon); that the format's
reference defines the values and the bands and not the watch's own
computation, so the patch's day can differ from the watch's within the
series' minutes of a boundary; that it applies to `src/expressions.ts`
and `src/expressions.test.ts` at the commit in `../COMMIT` after 0001,
with `git apply`, and the bundle is built after; that the coverage list
now names the three sources; that it is dropped when the pin includes an
upstream moon; and what proved it (the unit cases, the published table
they rest on, and the proof fixture below). If `vendor/wff_web/README.md`'s
line on `patches/` reads as if it holds one patch, make it read for
several; otherwise leave it.

- [ ] **Rebuild from the pin with both kept patches, and vendor the result.**

The vendored files are built from a clean clone with the two kept
patches applied, so that what is kept is what the patches make:

```bash
set -eu
r=$(git rev-parse --show-toplevel)
c=/var/mnt/scratch/evocative-channels/build/clean
rm -rf "$c"
git clone -q https://github.com/PatrickAuld/wff_web.git "$c"
git -C "$c" checkout -q "$(cat "$r/vendor/wff_web/COMMIT")"
git -C "$c" apply "$r/vendor/wff_web/patches/0001-keep-active-scale-for-ambient-variants.patch"
git -C "$c" apply "$r/vendor/wff_web/patches/0002-compute-the-moon-phase-from-the-date.patch"
(cd "$c" && corepack pnpm install --frozen-lockfile && corepack pnpm exec vitest run src/expressions.test.ts && corepack pnpm build)
cmp "$c/dist/index.d.ts" "$r/vendor/wff_web/dist/index.d.ts"
cp "$c/dist/index.js" "$r/vendor/wff_web/dist/index.js"
"$r/target/bin/face-check" coverage "$(cat "$r/vendor/wff_web/COMMIT")" "$c/docs/wff-v4-coverage.md" "$c/docs/wff-v5-coverage.md" "$c/src" > "$r/vendor/wff_web/coverage.json"
git -C "$r" diff --stat -- vendor/wff_web
python3 -I -c 'import json,subprocess,sys
new=json.load(open(sys.argv[1]))
old=json.loads(subprocess.run(["git","-C",sys.argv[2],"show","HEAD:vendor/wff_web/coverage.json"],capture_output=True,text=True,check=True).stdout)
added=sorted(set(new["names"])-set(old["names"])); gone=sorted(set(old["names"])-set(new["names"]))
print("names added:",added,"gone:",gone)
print("identifiers added:",sorted(set(new["identifiers"])-set(old["identifiers"])))
assert added==["MOON_PHASE_POSITION","MOON_PHASE_TYPE","MOON_PHASE_TYPE_STRING"] and not gone
assert new["elements"]==old["elements"] and new["words"]==old["words"]' "$r/vendor/wff_web/coverage.json" "$r"
```

Expected: the types are unchanged; the bundle's diff adds the moon's
lines alone; `names` gains exactly the three source keys and loses none;
`elements` and `words` are unchanged. Read the printed `identifiers`
added: they are the patch's own words (its function and constant names
and the words of its comments) and the three keys; none is the name of a
format element or attribute, which would mark something as handled that
is not.

- [ ] **Draw the moon on the proof page.**

Create `proof/test/moon-phase/resources.json`:

```json
{
  "xml": "watchface.xml",
  "assets": [],
  "strings": []
}
```

Create `proof/test/moon-phase/watchface.xml`:

```xml
<WatchFace width="450" height="450">
  <Metadata key="CLOCK_TYPE" value="ANALOG"/>
  <Metadata key="PREVIEW_TIME" value="12:00:00"/>
  <Scene backgroundColor="#101820">
    <!-- The moon's age in whole days: twelve degrees a day. -->
    <PartDraw x="0" y="0" width="450" height="450" pivotX="0.5" pivotY="0.5" angle="0">
      <Transform target="angle" value="[MOON_PHASE_POSITION] * 12"/>
      <Line startX="225" startY="225" endX="225" endY="40">
        <Stroke color="#F2E6C9" thickness="10" cap="ROUND"/>
      </Line>
    </PartDraw>
    <!-- The phase's type: one eighth of a turn each. -->
    <PartDraw x="0" y="0" width="450" height="450" pivotX="0.5" pivotY="0.5" angle="0">
      <Transform target="angle" value="[MOON_PHASE_TYPE] * 45"/>
      <Line startX="225" startY="225" endX="225" endY="120">
        <Stroke color="#6FB7FF" thickness="18" cap="ROUND"/>
      </Line>
    </PartDraw>
    <!-- The phase's name: a full moon lights the center. -->
    <Condition>
      <Expressions>
        <Expression name="full"><![CDATA[[MOON_PHASE_TYPE_STRING] == "Full Moon"]]></Expression>
      </Expressions>
      <Compare expression="full">
        <PartDraw x="175" y="175" width="100" height="100">
          <Ellipse x="0" y="0" width="100" height="100">
            <Fill color="#F2E6C9"/>
          </Ellipse>
        </PartDraw>
      </Compare>
      <Default>
        <PartDraw x="175" y="175" width="100" height="100">
          <Ellipse x="0" y="0" width="100" height="100">
            <Stroke color="#F2E6C9" thickness="4"/>
          </Ellipse>
        </PartDraw>
      </Default>
    </Condition>
  </Scene>
</WatchFace>
```

Create `proof/test/moon-phase/fixture.json` (its scenarios' `threshold`
and `maxDiffPixelPercent` follow wff_web's fixtures' form; the runner
compares bytes and reads neither):

```json
{
  "name": "Moon Phase",
  "description": "The format's three moon sources, computed from the date by the kept patch 0002: the age as a long hand, the type as a short one, and a full moon's name as a filled disc.",
  "scenarios": [
    { "name": "new-moon", "time": "2024-07-05T23:57:00", "ambient": false, "threshold": 0.08, "maxDiffPixelPercent": 2.5 },
    { "name": "waxing-gibbous", "time": "2024-06-16T12:00:00", "ambient": false, "threshold": 0.08, "maxDiffPixelPercent": 2.5 },
    { "name": "full-moon", "time": "2024-01-25T17:54:00", "ambient": false, "threshold": 0.08, "maxDiffPixelPercent": 2.5 }
  ]
}
```

In `tools/frames/test-proof.mjs`, add `"moon-phase"` to `fixtures`, and
make the opening comment say the page draws three of wff_web's own
fixtures and one of this repository's, for the kept moon patch.

`--accept` writes every fixture's expected files, so take only the new
fixture's:

```bash
set -eu
node tools/frames/test-proof.mjs --accept
git status --short proof/test
```

Expected: `git status` lists `proof/test/moon-phase/` alone. If an
existing fixture's `expected-*.png` is listed as changed, restore it
(`git checkout -- proof/test/<fixture>`) and stop: the new bundle has
changed how an existing fixture draws, which this patch must not do.

Then read each of the three `proof/test/moon-phase/expected-*.png` by
eye: at the new moon, both hands point to 12 and the disc is an outline;
at the waxing gibbous, the long hand points to 108 degrees and the short
one to 135, the disc an outline; at the full moon, the long hand points
to 168 degrees, the short one to 180 (straight down), and the disc is
filled, which is the browser's proof of the string source. Then run
`node tools/frames/test-proof.mjs` without `--accept`; expected: every
fixture passes.

- [ ] **Prove a face reading the moon is clear of the gap check.**

Run: `target/bin/face-check gap proof/test/moon-phase vendor/wff_web/coverage.json`
Expected: exit 0; the report lists `MOON_PHASE_POSITION`,
`MOON_PHASE_TYPE`, and `MOON_PHASE_TYPE_STRING` among the sources used
and no source as a gap.

- [ ] **Commit.**

```bash
git add vendor/wff_web proof/test/moon-phase tools/frames/test-proof.mjs
git commit -m "Compute the moon's phase from the date in the kept renderer, so a face reading it is drawn and kept"
```

Verify: `node tools/frames/test-proof.mjs` passes; `face-check gap` on
the moon fixture exits 0; the coverage list's names differ from the
pin's by the three keys alone; `git show --stat HEAD` changes only the
files named above.

#### Task 1.4: the craft takes what the face receives

**Covers:** 4

**Files:** Modify `craft/skills/pujie-sigils/SKILL.md`.

The design's 3.1 gives each change as direction, not wording. Write each
in the skill's own voice: a line names the act or the quality it calls
up, and a line that guards a boundary states the quality wanted, keeping
the whole of the boundary and its reason (`craft/AGENTS.md`, "A skill
encourages"). No line of the result forbids. Line numbers are at
`59eb539a`; after a rebase, find each place by its text.

**One home.** The new section is the one home of build-time discovery,
the judgment of a channel, the gyroscope test, and the boundary of
action with its reasons (`craft/AGENTS.md`, "One home for each rule").
Every other place this task or Task 1.5 touches states its own act or
example and points to the section by its title for the rule: the
toolkit names the catalogs to query and the engines, Step 3 says to
query them, and the atlas gives recipes. None of them restates the
judgment or the boundary.

- [ ] **The opening, the Core Mandate, and the Transmutation Gate.**

Line 7: "kinetic, and interactive design space" becomes "kinetic, and
evocative design space". Line 19: the tail of `Form is liquid:` becomes
the design's 3.1 #2. Line 31: the fifth bullet becomes the design's 3.1
#3, *Kinetic Choreography & Evocative Loops*.

- [ ] **The new section.**

After the Glance Test paragraph (line 33) and before `## Seven
Expressive Dimensions & Rotation`, add the section the design's 3.1 #4
gives as direction, under a title naming the quality (the design offers
"Evocative Channels: The Face Receives"). It holds, in this order: the
principle, with its reason tied to the Transmutation Gate and the glance
as a charging loop; finding the channels in Pujie's live catalogs at each
build, so that the craft grows with Pujie; the three-part judgment
(received, answering the wrist's natural arc, horological) and that each
channel passing it is the builder's to use where the archetype calls,
time alone as full a choice as any; the channel families as examples,
each with what it can carry; the gyroscope test; and the boundary of
action, its four lines each with its reason: the face whole at a glance
with the wearer's hand at rest (taps); every value received, the build
settling the face's own form and the body bound by its raw reading in
place of a target the wearer entered or its share, the watch's 12- or
24-hour and locale preferences the face's to read (settings and
targets); data bound into the face's own form in a `dynamicElement`, a
slot being tappable, wearer-filled, and a utility widget (complications);
and the face carrying the world, the sky, the body, and the reserve, with
messages and their counts left to the watch's own surfaces (notifications).

- [ ] **Dimensions 5 and 6, and the toolkit.**

Lines 43–44 become the design's 3.1 #5: Dimension 5 *Kinetic & Threshold
Physics* (its tag list goes to Dimension 6's channels), Dimension 6
*Evocative Channels*, reading each recent face's line on the site's
Installation page for what it reads and its Morphology's *Kinetic
choreography* for how its form answers. Line 49 becomes the design's 3.1
#6: the catalogs without `listTapActions`, and the four engines that draw
the face's own form, pointing to the new section for how a channel is
judged.

- [ ] **Steps 3, 5, 6, and 7, and Morphology.**

Step 3 (line 55): its first sentence also queries the live catalogs for
the channels on offer, judged by the new section, and contrasts recent
faces across evocative channels; the rest of the step stays. Step 5: after the sub-bullet that
freezes `time` (line 58), the design's 3.1 #7 sub-bullet on sampling a
received channel with `setSimulation`, in its conditional form. Step 6
(line 66): "each subtle kinetic or somatic cue" becomes "each subtle
kinetic or evocative-channel cue", and nothing else in the step changes.
Step 7 (line 68): after "the forms the recent faces gave the formula,"
the channels weighed and chosen, or the archetype's reason for time
alone, and how any binding to the wrist's motion meets the gyroscope
test. Morphology (line 74): after the *Parametric encoding* sentences,
the sentence that *Kinetic choreography* names each received channel by
its source and how the form answers it, or says the dial runs on time
alone.

- [ ] **Read it whole, and check it.**

Read the skill whole. Check the four lines of the boundary by meaning,
each against its decision: the face whole at a glance with no tap; the
face's own settings and the targets the wearer enters, a target's
percentage among them, given way to raw readings, while the watch's 12-
or 24-hour and locale preferences stay the face's to read; complication
data bound into the face's own form, with the slot's reasons; and
messages and their counts left to the watch's own surfaces, with their
reason. Then run:

```bash
python3 craft/bin/check
grep -n -i "tactile\|tapaction\|listTapActions\|complication\|never\|must not\|forbid" craft/skills/pujie-sigils/SKILL.md
```

Expected: the check passes. Each grep hit either names horology's
complications in the atlas's sense, states a boundary in positive form,
or was there before this change and is no part of it (read each one). No
hit offers a tap action or a complication slot as a tool, and no line
this task wrote forbids.

- [ ] **The workflow map.**

Step 7 adds the channels to what the face's renderer writes in
`crafting-notes.md`, and the craft's map moves with what a skill writes
(`craft/AGENTS.md`, "The map moves with the skills"). In
`craft/docs/workflows.md`, the build row's writes cell, where it says
"The face's renderer writes `crafting-notes.md`", add that the notes
hold the channels it weighed, by `pujie-sigils`' Step 7. Run
`python3 craft/bin/check` again.

- [ ] **Commit.**

```bash
git add craft/skills/pujie-sigils/SKILL.md craft/docs/workflows.md
git commit -m "Give the face's builder every channel the watch receives, found at each build, and a face that asks nothing of the wearer"
```

Verify: the design's Tests 4, read against `SKILL.md`: the principle,
the boundary with each reason, the gyroscope test, build-time discovery,
Dimensions 5 and 6 with rotation, and the channels' record in Morphology
and the private notes are each present; Step 6 differs from `59eb539a`
by its cue phrase alone (`git diff 59eb539a -- craft/skills/pujie-sigils/SKILL.md`
shows one changed line in Step 6); `python3 craft/bin/check` passes.

#### Task 1.5: the atlas frames every tag as an example

**Covers:** 5

**Files:** Modify `craft/skills/pujie-sigils/references/style_atlas.md`.

As in Task 1.4, the design's 3.2 is direction, written in the atlas's
voice, with no line that forbids. Line numbers are at `59eb539a`.

- [ ] **The note after the five axes.**

After the paragraph that begins "On the fifth axis" (line 55), the
design's 3.2 #1 paragraph: evocative channels as the sixth dimension,
judged as `SKILL.md`'s section on them says, and every bracketed tag in
the atlas, time tags such as `[day_in_year]`, `[h24]`, and `[unix_ms]`
as well as received ones, an example whose name, units, and range the
build confirms in `listDataTags`.

- [ ] **The lineages.**

Line 128 (Lineage 8) and line 187 (Lineage 15): `[moon_days]` becomes the
live lunar-phase tag from `listDataTags`, for example `[moon_days]`.
Line 360 (Lineage 37): the fan hand is bound to the watch's own reserve,
its tag from `listDataTags`, for example `[bat_w]`. Line 382 (Lineage 40):
the bezel keeps its 60-minute `index` ring and triangle pip, set to the
hour; where it turns, the ring's ticks are drawn in a `dynamicElement`
turned by a live time or received-channel expression, since the atlas
keeps automations in a `dynamicElement` and its `index` rings still
(line 310). Lines 390–391 (Lineage 41): the design's 3.2 #6, the
subdials bound to the day's raw steps or the reserve. Lines 398–400
(Lineage 42): the design's 3.2 #7; the heading and the Essence stay.
Line 415 (Lineage 44): the design's 3.2 #8, lit on wake by `animation`.

- [ ] **The idioms, local time, and the seasonal plates.**

Line 459: the `Live-Signal & Conjunction Kinetics:` bullet becomes the
design's 3.2 #9's three bullets (evocative-channel bindings by family,
wrist-motion response under the gyroscope test, conjunction kinetics).
Line 464: "Automations run in a `dynamicElement`." Line 469: the seasonal
plates' last sentence, from the design's 3.2 #9.3, with each tag doing
what it can: sunrise and sunset computed from the sinusoid, or turned to
live sunrise and sunset tags, in units an angle can be made from, where
`listDataTags` offers them, and a live daylight Boolean (for example,
`[wthr_is_day]`) choosing between the day and the night plates.

- [ ] **Check it.**

```bash
python3 craft/bin/check
grep -n -i "tapAction\|listTapActions\|complication" craft/skills/pujie-sigils/references/style_atlas.md
grep -n -o "\[[a-z_0-9]*\]" craft/skills/pujie-sigils/references/style_atlas.md | sort -t: -k2 -u
```

Expected: the check passes. The first grep finds only Lineage 42's
heading and Essence, in horology's sense, and nothing offering a slot or
a tap. The second lists every bracketed tag the atlas names; each is
covered by the note after the five axes as an example to confirm, and
each received tag is used in a recipe that binds it into the dial's own
form.

- [ ] **Commit.**

```bash
git add craft/skills/pujie-sigils/references/style_atlas.md
git commit -m "Frame every channel in the style atlas as an example found in Pujie's live catalogs, bound into the dial's own form"
```

Verify: the design's Tests 4 for the atlas: no tap action or
complication slot offered as a tool, and every named tag framed as an
example confirmed in `listDataTags`; `python3 craft/bin/check` passes.

#### Task 1.6: the readers and the record

**Covers:** 6

**Files:** Modify `docs/face-code.md`, `docs/new-entry.md`, `README.md`;
create `docs/adr/0044-a-face-evokes-and-never-asks-the-wearer-to-act.md`.

- [ ] **Find every reader on this tree.**

```bash
git grep -n -i "Tactile Interaction\|Live-Signal\|listTapActions\|tapAction\|complication slot\|NOT_SENSITIVE\|PERSONAL_SOURCES\|Nine faces\|own data\|three of wff_web" -- ':!docs/superpowers' ':!vendor'
```

Read each hit by its meaning. Expected at `59eb539a`, besides the craft
and `personal.rs` already changed: `docs/face-code.md` (its count of
faces and the proof page's test), `docs/new-entry.md` (its line on
`face`), `docs/site.md` (complication slots, still true of the site
check), `tools/check/src/main.rs` (the `personal_sources` field, true as
it stands), and a comment in `tools/frames/test-site.mjs` (true as it
stands). Any hit that the change makes untrue is a reader to bring into
line in this task.

- [ ] **`docs/face-code.md`.**

Where it says what is checked of a sitting (lines 59–61), add that the
personal-data check holds the body's signals, the weather, and the
wrist's motion not personal, so it raises no flag for a face that reads
them, while complications and notifications stay flagged. Say that the
face's other gates stand as they are: a source in no family of the
Installation page (`SENSOR_*` today) waits for its word, and a text in
the face's own font that shows a reading, the moon's name among them,
meets the served-font check. Where it counts the faces
that read the watch (line 130), "Nine faces" becomes "Ten faces", and
Tincture is named with its battery among them; read every face's code
again to confirm (`grep -o '\[\(HEART_RATE\|STEP_\|BATTERY_\|WEATHER\|ACCELEROMETER_\|MOON_PHASE\)[A-Z_.]*\]' faces/*/face/watchface.xml`).
In "The renderer", name the second kept patch beside the first, saying
that it computes the moon's phase from the date, and where it says the
proof page's test checks three of wff_web's fixtures, add the moon
fixture.

- [ ] **`docs/new-entry.md`.**

Its line on `face` (lines 326–328) says it names "any source of a
person's own data, and every complication slot": make it say which
those now are, a complication's data, unread counts, and notifications,
beside every complication slot.

Where it has the manifest's `[person]` table written by hand (line 387
on), add the sample data's rule from the design's 3.5: a watch-supplied
source the face reads is drawn at `wff_web`'s 0 unless the face draws
wrongly there; then `[person.sample_data]` sets a chosen neutral value,
never one read from the watch, with a dotted source's name quoted
(`"WEATHER.TEMPERATURE" = 20`); the moon's phase is computed from the
date and takes no sample value.

- [ ] **The ADR.**

Read the numbers against canonical `main` and the changes in flight,
not this checkout: `git fetch rad && git ls-tree --name-only rad/main
docs/adr/ | tail -3`, and the ADRs that open changes claim (at this
plan's writing, `face-packages-off` claims 0043; read each open patch's
and in-flight branch's `docs/adr/` additions). Take 0044 unless one of
them holds it, then the next number free of both, and use it in the
file name, its heading, and the index. Task 1.7 checks it again after
the rebase. Write the record from the
design's 3.7. Its Decision 5's last sentence keeps the moon "computed
from the date on the site". Add its row at the top of the README's
index table:

```markdown
| [0044](docs/adr/0044-a-face-evokes-and-never-asks-the-wearer-to-act.md) | A face evokes and never asks the wearer to act | 2026-12-20 | Accepted |
```

- [ ] **Check and commit.**

```bash
sh tools/test/test-adr-index.sh
git add docs/face-code.md docs/new-entry.md docs/adr README.md
git commit -m "Record that a face evokes and never asks the wearer to act, and bring the face-code and entry routines into line"
```

Verify: `sh tools/test/test-adr-index.sh` passes; `ls docs/adr | cut -c1-4 | sort | uniq -d`
prints nothing (no two records share a number, which the index test
does not check); the first step's grep, run again, finds no reader left
that contradicts the change.

#### Task 1.7: every check, the review, and the merge

**Covers:** 7

- [ ] **Rebase on `main`.**

`git fetch rad && git rebase rad/main`. Where `face-packages-off` or the
wheel-architecture change has landed, resolve each conflict by keeping
the neighbor's text and writing this change's sentence or edit into it,
as "Order and time" says: keep `face-packages-off`'s package and
manifest edits and its move of the certificate code whole. Where the
wheel-architecture change has landed, read Dimension 6's rotation
against the tree it leaves: the path a prior face's `crafting.md` is
read from, where the Installation page's reads line is found, and the
renderer's hand-off, and bring the sentence into line with them; its
Morphology is still read from the repository's source, by ADR 0031.
Check the ADR's number again as Task 1.6 does, renumbering the record,
its heading, and its index row if a neighbor has taken it. Rerun Tasks
1.1 to 1.6's own checks after the rebase.

- [ ] **Run the checks on the rebased tree.**

```bash
set -eu
cargo test -p face-check
sh tools/build-tool.sh face-check
failed=0
for f in faces/*/; do
  target/bin/face-check face "${f}face" >/dev/null || { echo "FAIL face $f"; failed=1; }
  target/bin/face-check gap "${f}face" vendor/wff_web/coverage.json >/dev/null || { echo "FAIL gap $f"; failed=1; }
done
[ "$failed" -eq 0 ]
node tools/frames/test-proof.mjs
python3 craft/bin/check
flock /var/mnt/scratch/heavy-run.lock bin/check
flock /var/mnt/scratch/heavy-run.lock sh tools/test/course-db.sh
```

Expected: no line beginning `FAIL`, and the block exits 0 (it stops at
the first command that fails). `bin/check` runs `target/bin/site check`,
which covers the site's checks on every face. If
`face-packages-off` has landed, the faces' trees are read where it keeps
them; follow `docs/new-entry.md` as it then stands for the two commands.

- [ ] **Open the patch and have it reviewed.**

Open one Radicle patch to `main` by the WeForge pack's radicle skill,
titled "A face evokes and never asks the wearer to act", its description
naming the design and this plan by path. Have it reviewed by a model of
another family than its author's, as the ship skill says, and answer
each finding.

If the reviewed tree changes before the merge (a later rebase, a
finding's fix), run this task's checks again on it, and have the
change reviewed again where it touches more than the finding asked.

- [ ] **Merge outside the circle's hours.**

The patch changes the craft, so it merges only after the Mayor confirms
the day's circle has closed and before 05:30 UTC. Write on the part's
bead that the change waits for the first circle that starts at or after
the merge to read it, and the Mayor confirms that at that circle.

Verify: the patch is merged to `main` and its merge commit is on the
part's bead; `bin/check` passed on the merged tree; the first circle
after the merge reads the changed craft, as the Mayor confirms.

## The spec, covered

| Spec | Where |
| --- | --- |
| 3.1 Craft rules | Task 1.4 |
| 3.2 Style Atlas | Task 1.5 |
| 3.3 The capture check | Task 1.1 |
| 3.4 The gap check, the moon, and the site's readers | Tasks 1.2 and 1.3; `package.rs` and `served.rs` change in no task, as 3.4 says |
| 3.5 Sample data and `site/face.js` | No task: nothing changes, as 3.5 says |
| 3.6 The crafting circle | Task 1.7's last step |
| 3.7 The ADR | Task 1.6 |
| Tests 1 | Tasks 1.1 and 1.2 |
| Tests 2 | Task 1.3 |
| Tests 3 | Task 1.7 |
| Tests 4 | Tasks 1.4 and 1.5 |
| The records | Task 1.6 |
| Completion | Task 1.7 |
