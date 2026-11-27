//! M1 to M6.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::compare::{Comparer, hex, palette_point, parse_colour};
use crate::face::FaceXml;
use crate::fit::{fit, line, unwrap};
use crate::image::Image;
use crate::render::{Draw, Frame};

#[derive(Debug, Serialize)]
pub struct ElementResidual {
    pub index: usize,
    pub element: String,
    pub name: String,
    /// Pixels the element draws at the fitted instant; zero when it is not
    /// visible then.
    pub area: usize,
    pub residual: f64,
}

#[derive(Debug, Serialize)]
pub struct PalettePoint {
    pub declared: String,
    /// The element that declares the colour, by its place in document order.
    pub owner: usize,
    /// A colour with transparency blends with what lies beneath it, so it
    /// cannot be read flat; it is named, not measured.
    pub translucent: bool,
    pub browser: Option<String>,
    pub watch: Option<String>,
    pub pixels: usize,
    pub delta_e: Option<f64>,
}

#[derive(Debug, Serialize)]
pub struct Still {
    pub name: String,
    /// The look the still shows, read from the still: the one that fits it.
    pub ambient: bool,
    /// The look the sitting's events give. The watch also dims on its own
    /// timeout, which no event records, so the two can differ.
    pub ambient_by_events: bool,
    pub bracket_ms: (f64, f64),
    /// M2: the fitted instant's offset from the bracket's midpoint.
    pub offset_ms: f64,
    pub at_bracket_edge: bool,
    /// M2: the fitted point of the animation timeline, and each
    /// Animation's phase within its own period.
    pub elapsed_ms: f64,
    pub phases_ms: BTreeMap<usize, f64>,
    /// M2: the mean delta-E left after the fit, over the round screen.
    pub residual: f64,
    pub elements: Vec<ElementResidual>,
    /// M1: the share of pixels beyond the tolerance.
    pub m1_share: f64,
    /// M4.
    pub palette: Vec<PalettePoint>,
    /// True when the watch's still is black over the whole round screen: an
    /// always-on still the watch refused to show; M5 then reads the
    /// photograph, by eye.
    pub black: bool,
}

/// One still of the watch, with its bracket.
pub struct Capture {
    pub name: String,
    pub image: Image,
    pub bracket: (f64, f64),
    pub ambient: bool,
}

#[derive(Debug, Serialize)]
pub struct AnimationTiming {
    pub index: usize,
    pub declared_period_ms: f64,
    pub fitted_period_ms: f64,
    pub phase_ms: f64,
}

#[derive(Debug, Serialize)]
pub struct Transition {
    pub from_ms: f64,
    pub duration_ms: f64,
}

/// The stills, with M3 read from their fits (the timeline's rate and each
/// Animation's period and phase) and, when the captures hold dense stills,
/// M6 from those.
#[derive(Debug, Serialize)]
pub struct Stills {
    pub stills: Vec<Still>,
    pub timeline_start_ms: f64,
    pub timeline_rate: f64,
    pub animations: Vec<AnimationTiming>,
    pub into_always_on: Option<Transition>,
    pub out_of_always_on: Option<Transition>,
}

fn is_black(c: &Comparer, image: &Image) -> bool {
    (0..image.height).all(|y| {
        (0..image.width)
            .all(|x| !c.mask[y * image.width + x] || image.rgb(x, y).iter().all(|&v| v < 16))
    })
}

fn timings(face: &FaceXml, e0: f64, rate: f64) -> Vec<AnimationTiming> {
    face.animations
        .iter()
        .filter(|a| a.duration_ms > 0.0)
        .map(|a| AnimationTiming {
            index: a.index,
            declared_period_ms: a.duration_ms,
            fitted_period_ms: a.duration_ms / rate,
            phase_ms: e0.rem_euclid(a.duration_ms),
        })
        .collect()
}

/// The timeline's start and rate from fitted (instant, elapsed) pairs.
fn timeline(points: &[(f64, f64)], span: f64) -> (f64, f64) {
    if span <= 0.0 || points.len() < 2 {
        return (points.first().map_or(0.0, |p| p.1), 1.0);
    }
    let base = points[0].0;
    let rel: Vec<(f64, f64)> = points
        .iter()
        .map(|&(t, e)| (t - base, e.rem_euclid(span)))
        .collect();
    let (a, b) = line(&unwrap(&rel, span));
    (a, if b == 0.0 { 1.0 } else { b })
}

/// M1, M2, M4 and M5 on each still, writing each fitted browser frame and
/// difference image into `out`; M3 from the stills' fits; and M6 from any
/// dense stills, whose moves are the `dense-sleep-before` and
/// `dense-wakeup-before` events.
pub fn stills(
    draw: &mut dyn Draw,
    cmp: &mut Comparer,
    face: &FaceXml,
    captures: &[Capture],
    events: &BTreeMap<String, f64>,
    out: &Path,
) -> Result<Stills, String> {
    let span = face.loop_span();
    let steps = face.loop_steps();
    let sleep = events.get("dense-sleep-before").copied();
    let wake = events.get("dense-wakeup-before").copied();
    let mut result = Vec::new();
    let mut points = Vec::new();
    let mut looks = Vec::new();
    let mut times = Vec::new();
    let mut steady = Vec::new();
    for c in captures {
        // Each look is fitted, and the still is read as the one that fits it
        // clearly better; a close call keeps the events' look.
        let by_events = fit(
            draw,
            cmp,
            &c.image,
            c.bracket,
            (0.0, span),
            steps,
            c.ambient,
        )?;
        let other = fit(
            draw,
            cmp,
            &c.image,
            c.bracket,
            (0.0, span),
            steps,
            !c.ambient,
        )?;
        let (f, ambient) = if other.mean < 0.5 * by_events.mean {
            (other, !c.ambient)
        } else {
            (by_events, c.ambient)
        };
        let mid = (c.bracket.0 + c.bracket.1) / 2.0;
        let (share, diff) = cmp.difference(&c.image, &f.image);
        f.image
            .write(&out.join(format!("browser-{}.png", c.name)))?;
        diff.write(&out.join(format!("difference-{}.png", c.name)))?;
        // Each element's drawn area at the fitted instant: the pixels that
        // change when it is taken out.
        let mut areas: BTreeMap<usize, Vec<bool>> = BTreeMap::new();
        let owners = face
            .moving
            .iter()
            .map(|m| m.index)
            .chain(face.palette.iter().filter(|p| !p.whole).map(|p| p.owner));
        for index in owners {
            if areas.contains_key(&index) {
                continue;
            }
            let without = draw.draw(&Frame {
                t: f.t,
                elapsed: f.elapsed,
                ambient,
                remove: vec![index],
                ..Frame::default()
            })?;
            areas.insert(index, cmp.changed(&f.image, &without));
        }
        let mut elements = Vec::new();
        for m in &face.moving {
            let area = &areas[&m.index];
            let n = area.iter().filter(|&&a| a).count();
            let residual = if n == 0 {
                0.0
            } else {
                cmp.mean(&c.image, &f.image, Some(area))
            };
            elements.push(ElementResidual {
                index: m.index,
                element: m.element.clone(),
                name: m.name.clone(),
                area: n,
                residual,
            });
        }
        let mut palette = Vec::new();
        for p in &face.palette {
            let Some((rgb, opaque)) = parse_colour(&p.hex) else {
                continue;
            };
            let whole = vec![true; f.image.width * f.image.height];
            let area = if p.whole { &whole } else { &areas[&p.owner] };
            let point = if opaque {
                palette_point(cmp, &f.image, &c.image, rgb, area)
            } else {
                None
            };
            palette.push(match point {
                Some((b, w, n)) => PalettePoint {
                    declared: p.hex.clone(),
                    owner: p.owner,
                    translucent: false,
                    browser: Some(hex(b)),
                    watch: Some(hex(w)),
                    pixels: n,
                    delta_e: Some(crate::lab::delta_e(crate::lab::lab(b), crate::lab::lab(w))),
                },
                None => PalettePoint {
                    declared: p.hex.clone(),
                    owner: p.owner,
                    translucent: !opaque,
                    browser: None,
                    watch: None,
                    pixels: 0,
                    delta_e: None,
                },
            });
        }
        let edge =
            c.bracket.1 > c.bracket.0 && (f.t <= c.bracket.0.round() || f.t >= c.bracket.1.round());
        let phases_ms = face
            .animations
            .iter()
            .filter(|a| a.duration_ms > 0.0)
            .map(|a| (a.index, f.elapsed.rem_euclid(a.duration_ms)))
            .collect();
        if !ambient {
            points.push((f.t, f.elapsed));
        }
        // Near a dense move, the still against both of the face's looks.
        let near = |at: Option<f64>| at.is_some_and(|a| f.t >= a - 1000.0 && f.t <= a + 6000.0);
        if c.name.starts_with("dense-") && (near(sleep) || near(wake)) {
            let other = draw.draw(&Frame {
                t: f.t,
                elapsed: f.elapsed,
                ambient: !ambient,
                ..Frame::default()
            })?;
            let r_other = cmp.mean(&c.image, &other, None);
            looks.push(Some(if ambient {
                (r_other, f.mean)
            } else {
                (f.mean, r_other)
            }));
        } else {
            looks.push(None);
            if !ambient {
                steady.push(f.mean);
            }
        }
        times.push(f.t);
        result.push(Still {
            name: c.name.clone(),
            ambient,
            ambient_by_events: c.ambient,
            bracket_ms: c.bracket,
            offset_ms: f.t - mid,
            at_bracket_edge: edge,
            elapsed_ms: f.elapsed,
            phases_ms,
            residual: f.mean,
            elements,
            m1_share: share,
            palette,
            black: is_black(cmp, &c.image),
        });
    }
    let (e0, rate) = timeline(&points, span);
    let threshold = (2.0 * median(steady) + 0.5).max(1.0);
    let into_before = look_before(&result, &times, sleep);
    let out_before = look_before(&result, &times, wake);
    Ok(Stills {
        stills: result,
        timeline_start_ms: e0,
        timeline_rate: rate,
        animations: timings(face, e0, rate),
        into_always_on: transition(&looks, &times, sleep, true, threshold, into_before),
        out_of_always_on: transition(&looks, &times, wake, false, threshold, out_before),
    })
}

/// Whether the last still before `at` shows the always-on look.
fn look_before(stills: &[Still], times: &[f64], at: Option<f64>) -> Option<bool> {
    let at = at?;
    (0..stills.len())
        .filter(|&k| times[k] < at)
        .max_by(|&a, &b| times[a].total_cmp(&times[b]))
        .map(|k| stills[k].ambient)
}

#[derive(Debug, Serialize)]
pub struct Recording {
    pub frame_ms: f64,
    /// M3: the recording's clock offset: from the record-launch stamp to its
    /// first frame.
    pub start_latency_ms: f64,
    /// M3: how far the fitted instants drift from the recording's own clock,
    /// in ms per minute.
    pub drift_ms_per_minute: f64,
    pub timeline_start_ms: f64,
    pub timeline_rate: f64,
    pub animations: Vec<AnimationTiming>,
    /// M3: the mean delta-E of each frame against the browser drawn at its
    /// fitted instant.
    pub residuals: Vec<f64>,
    /// M6.
    pub into_always_on: Option<Transition>,
    pub out_of_always_on: Option<Transition>,
}

fn median(mut v: Vec<f64>) -> f64 {
    if v.is_empty() {
        return 0.0;
    }
    v.sort_by(|a, b| a.total_cmp(b));
    v[v.len() / 2]
}

/// M6 at one move. `looks` holds, for each frame or still near a move, its
/// mean delta-E against the browser's interactive and always-on drawings at
/// its fitted instant, and `times` each one's instant. The move begins at
/// the first from `at` on that has left the look it starts from (beyond
/// `threshold`), and ends at the first that shows the look it goes to.
fn transition(
    looks: &[Option<(f64, f64)>],
    times: &[f64],
    at: Option<f64>,
    entering: bool,
    threshold: f64,
    before: Option<bool>,
) -> Option<Transition> {
    let at = at?;
    // When the last still before the key already shows the look the move
    // leads to, the watch made the move earlier, unseen; nothing is measured.
    if before == Some(entering) {
        return None;
    }
    let window: Vec<(usize, f64, f64)> = (0..looks.len())
        .filter(|&k| times[k] >= at && times[k] <= at + 6000.0)
        .filter_map(|k| looks[k].map(|(i, a)| if entering { (k, i, a) } else { (k, a, i) }))
        .collect();
    let start = window.iter().position(|&(_, leave, _)| leave > threshold)?;
    let end = window[start..]
        .iter()
        .position(|&(_, _, arrive)| arrive <= threshold)?
        + start;
    Some(Transition {
        from_ms: times[window[start].0] - at,
        duration_ms: times[window[end].0] - times[window[start].0],
    })
}

/// A recording's frame, which must be the watch's size.
fn frame(cmp: &Comparer, path: &Path) -> Result<Image, String> {
    let image = Image::read(path)?;
    if (image.width, image.height) != (cmp.width, cmp.height) {
        return Err(format!(
            "{} is {}x{}, not the watch's {}x{}",
            path.display(),
            image.width,
            image.height,
            cmp.width,
            cmp.height
        ));
    }
    Ok(image)
}

/// M3 and M6 from the recording's frames (PNG files, in order), taken at
/// `fps`, with each browser frame of the side-by-side clip written into
/// `out` as browser-NNNNN.png.
#[allow(clippy::too_many_arguments)]
pub fn recording(
    draw: &mut dyn Draw,
    cmp: &mut Comparer,
    face: &FaceXml,
    frames: &[PathBuf],
    fps: f64,
    events: &BTreeMap<String, f64>,
    out: &Path,
) -> Result<Recording, String> {
    let frame_ms = 1000.0 / fps;
    let launch = *events
        .get("record-launch")
        .ok_or("the events hold no record-launch")?;
    let sleep = events.get("sleep-before").copied();
    let ambient_at = events.get("ambient").copied().or(sleep);
    let wake = events.get("wakeup-before").copied();
    let span = face.loop_span();
    let steps = face.loop_steps();
    let pts: Vec<f64> = (0..frames.len()).map(|k| k as f64 * frame_ms).collect();
    let estimate = |k: usize| launch + 1500.0 + pts[k];
    let interactive = |k: usize| {
        let t = estimate(k);
        sleep.is_none_or(|s| t < s - 3500.0) || wake.is_some_and(|w| t > w + 3500.0)
    };

    // The start latency, from up to five interactive frames a second apart.
    let mut latencies = Vec::new();
    let mut last = f64::NEG_INFINITY;
    for k in 0..frames.len() {
        if latencies.len() == 5 {
            break;
        }
        if interactive(k) && pts[k] - last >= 1000.0 {
            last = pts[k];
            let image = frame(cmp, &frames[k])?;
            let f = fit(
                draw,
                cmp,
                &image,
                (launch + pts[k], launch + pts[k] + 3000.0),
                (0.0, span),
                steps,
                false,
            )?;
            latencies.push(f.t - launch - pts[k]);
        }
    }
    let latency = median(latencies);

    // The drift and the timeline, from interactive frames two seconds apart.
    let mut drift = Vec::new();
    let mut points = Vec::new();
    let mut last = f64::NEG_INFINITY;
    let mut predicted: Option<(f64, f64)> = None;
    for k in 0..frames.len() {
        if !interactive(k) || pts[k] - last < 2000.0 {
            continue;
        }
        last = pts[k];
        let t = launch + latency + pts[k];
        let (e_span, e_steps) = match predicted {
            Some((p, e)) if span > 0.0 => {
                let guess = e + (pts[k] - p);
                ((guess - span / 12.0, guess + span / 12.0), 24)
            }
            _ => ((0.0, span), steps),
        };
        let image = frame(cmp, &frames[k])?;
        let f = fit(
            draw,
            cmp,
            &image,
            (t - 200.0, t + 200.0),
            e_span,
            e_steps,
            false,
        )?;
        drift.push((pts[k], f.t - t));
        if span > 0.0 {
            points.push((launch + latency + pts[k], f.elapsed));
            predicted = Some((pts[k], f.elapsed));
        }
    }
    let (d0, d1) = line(&drift);
    let (e0, rate) = timeline(&points, span);

    // Every frame against the browser at its fitted instant; near a move
    // into or out of always-on, against both of the face's looks.
    let times: Vec<f64> = (0..frames.len())
        .map(|k| launch + latency + pts[k])
        .collect();
    let first = points
        .first()
        .map_or(times.first().copied().unwrap_or(0.0), |p| p.0);
    let near = |k: usize, at: Option<f64>| {
        at.is_some_and(|a| times[k] >= a - 1000.0 && times[k] <= a + 6000.0)
    };
    let mut residuals = Vec::new();
    let mut looks: Vec<Option<(f64, f64)>> = vec![None; frames.len()];
    let mut steady = Vec::new();
    for (k, path) in frames.iter().enumerate() {
        let image = frame(cmp, path)?;
        let t = times[k] + d0 + d1 * pts[k];
        let elapsed = e0 + rate * (times[k] - first);
        let ambient = ambient_at.is_some_and(|a| t >= a) && wake.is_none_or(|w| t < w);
        let b = draw.draw(&Frame {
            t,
            elapsed,
            ambient,
            ..Frame::default()
        })?;
        let r = cmp.mean(&image, &b, None);
        residuals.push(r);
        b.write(&out.join(format!("browser-{:05}.png", k + 1)))?;
        if near(k, sleep) || near(k, wake) {
            let other = draw.draw(&Frame {
                t,
                elapsed,
                ambient: !ambient,
                ..Frame::default()
            })?;
            let r_other = cmp.mean(&image, &other, None);
            looks[k] = Some(if ambient { (r_other, r) } else { (r, r_other) });
        } else if !ambient {
            steady.push(r);
        }
    }
    let threshold = (2.0 * median(steady) + 0.5).max(1.0);
    Ok(Recording {
        frame_ms,
        start_latency_ms: latency,
        drift_ms_per_minute: d1 * 60_000.0,
        timeline_start_ms: e0,
        timeline_rate: rate,
        animations: timings(face, e0, rate),
        residuals,
        into_always_on: transition(&looks, &times, sleep, true, threshold, None),
        out_of_always_on: transition(&looks, &times, wake, false, threshold, None),
    })
}
