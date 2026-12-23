//! The Wheel's figure: its domains drawn as one dial.
//!
//! The Wheel is a center and the domains that stand round it, travelled
//! clockwise. A compass with north at the top is also a dial of twenty-four
//! hours with midnight at the top, so the figure is both: the center's
//! stations are its inner track, as a minute track is, and the domains round
//! it are the arcs of its outer ring, the first centered on three o'clock,
//! which is east and dawn.
//!
//! The course is one line. It runs round the inner track, crosses out to the
//! ring, runs round the ring, and crosses back in to where it began. Both
//! tracks therefore break at one seam, where the last domain of the ring
//! ends and the first begins, and two curves cross between them there: one
//! out from the inner track's end to the ring's start, and one in from the
//! ring's end to the inner track's start. A line that goes twice round a
//! center must cross itself once, and it crosses there.
//!
//! The figure is one SVG in one system of coordinates, so it scales as a
//! piece. It takes every ink from the stylesheet, by class, and holds no
//! color of its own. This module knows nothing of the site's sources: it
//! draws what [`Dial`] describes.

use std::fmt::Write as _;

use crate::html::escape;

/// Half the figure's side: its view runs from `-VIEW` to `VIEW` both ways.
const VIEW: f64 = 176.0;
/// The ring's radius, and the center's rim's.
const RING: f64 = 166.0;
const RIM: f64 = 62.0;
/// Where a ring domain's label stands, between the rim and the ring.
const LABEL: f64 = 113.0;
/// Half the seam's width in degrees: each track stops this far short of it,
/// which leaves the two crossings room to run clockwise as they cross.
const SEAM: f64 = 20.0;
/// How far a crossing runs on along each circle before it turns, and how
/// far, in degrees, it leans in from the ring, so that it never bulges
/// outside it.
const REACH: (f64, f64) = (28.0, 40.0);
const LEAN: f64 = 14.0;
/// What a track keeps clear at each end of a domain's span, in degrees.
const PAD: f64 = 5.0;
/// The space between two passes, in ticks.
const GAP: f64 = 1.6;

/// What a station's tick shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tick {
    /// Still to come.
    Coming,
    /// Made: the station holds a face.
    Made,
    /// Made, and the station holds a chord: more than one face.
    Chord,
}

/// One domain of the Wheel, as the figure draws it.
pub struct Domain<'a> {
    /// Its page.
    pub href: String,
    /// Where it stands, as `Quarter I`; its name, as `East`; and its
    /// aspect, as `Air · Dawn`. The center shows its label alone.
    pub label: &'a str,
    pub name: &'a str,
    pub aspect: Option<String>,
    /// Its passes, each the stations in it in the Wheel's order: what each
    /// one's tick shows.
    pub passes: Vec<Vec<Tick>>,
    /// How many anchor seeds it has. They are drawn while it has no pass.
    pub seeds: usize,
}

/// The station the hand stands on: its domain, 0 for the center and then the
/// ring's in order, its pass in the domain, and its place in the pass.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hand {
    pub domain: usize,
    pub pass: usize,
    pub station: usize,
}

/// The Wheel: its center, and the domains round it in the order travelled.
pub struct Dial<'a> {
    pub center: Domain<'a>,
    pub ring: Vec<Domain<'a>>,
    /// Where the hand stands, where the Wheel has a station to point at.
    pub hand: Option<Hand>,
    /// What a reader who cannot see the figure is told it is.
    pub title: &'a str,
}

/// A point `r` from the center, `deg` clockwise from twelve o'clock.
fn at(r: f64, deg: f64) -> (f64, f64) {
    let t = deg.to_radians();
    (r * t.sin(), -r * t.cos())
}

/// The way a clockwise course runs at `deg`.
fn along(deg: f64) -> (f64, f64) {
    let t = deg.to_radians();
    (t.cos(), t.sin())
}

/// A number as the figure writes it: two places, with no trailing zero.
fn n(value: f64) -> String {
    let text = format!("{value:.2}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    if text == "-0" { "0" } else { text }.to_owned()
}

fn xy((x, y): (f64, f64)) -> String {
    format!("{} {}", n(x), n(y))
}

/// The arc of radius `r` from `from` clockwise to `to`, as a path's data.
fn arc(r: f64, from: f64, to: f64) -> String {
    let large = u8::from(to - from > 180.0);
    format!(
        "M{}A{} {} 0 {large} 1 {}",
        xy(at(r, from)),
        n(r),
        n(r),
        xy(at(r, to))
    )
}

/// An arrow's head on the circle of radius `r` at `deg`, pointing clockwise.
fn head(r: f64, deg: f64) -> String {
    let (x, y) = at(r, deg);
    let (tx, ty) = along(deg);
    // Across the course: outward from the center.
    let (ox, oy) = (ty, -tx);
    format!(
        "<path class=\"head\" d=\"M{}L{}L{}Z\"/>",
        xy((x - tx * 2.0 + ox * 3.4, y - ty * 2.0 + oy * 3.4)),
        xy((x + tx * 5.0, y + ty * 5.0)),
        xy((x - tx * 2.0 - ox * 3.4, y - ty * 2.0 - oy * 3.4)),
    )
}

/// The way a crossing runs where it meets the circle of radius `r` at
/// `deg`, and how far before it turns: along the circle, clockwise, and at
/// the ring leaning in by [`LEAN`], toward the center before it joins and
/// away from the ring's line as it leaves.
fn bearing(r: f64, deg: f64, leaving: bool) -> ((f64, f64), f64) {
    if r < RING {
        return (along(deg), REACH.0);
    }
    let lean = if leaving { LEAN } else { -LEAN };
    (along(deg + lean), REACH.1)
}

/// The curve by which the course leaves the circle of radius `from_r` at
/// `from` and joins the circle of radius `to_r` at `to`, running clockwise
/// at both ends, with a head where it arrives.
fn crossing(from_r: f64, from: f64, to_r: f64, to: f64) -> String {
    let (p0, p3) = (at(from_r, from), at(to_r, to));
    let ((t0, reach0), (t3, reach3)) = (bearing(from_r, from, true), bearing(to_r, to, false));
    let p1 = (p0.0 + t0.0 * reach0, p0.1 + t0.1 * reach0);
    let p2 = (p3.0 - t3.0 * reach3, p3.1 - t3.1 * reach3);
    format!(
        "<path class=\"handoff\" d=\"M{}C{} {} {}\"/>{}",
        xy(p0),
        xy(p1),
        xy(p2),
        xy(p3),
        head(to_r, to)
    )
}

/// The hand's target: its station's angle, and its track's radius.
struct Stand {
    deg: f64,
    r: f64,
}

/// A domain's stations as ticks inside the circle of radius `r`, from
/// `from` to `to`, a gap between its passes: inked where made. A station
/// that holds a chord has a short mark of its own beyond its tick, outside
/// the circle, on the side away from the hand, whose tip stands just inside
/// the tick. Returns the place of the station `hand` names, by its pass and
/// its place in it.
fn track(
    out: &mut String,
    passes: &[Vec<Tick>],
    hand: Option<(usize, usize)>,
    r: f64,
    (from, to): (f64, f64),
) -> Option<Stand> {
    let stations: usize = passes.iter().map(Vec::len).sum();
    let gaps = passes.iter().filter(|p| !p.is_empty()).count().max(1) - 1;
    if stations == 0 {
        return None;
    }
    #[allow(clippy::cast_precision_loss)]
    let step = (to - from) / (stations as f64 + gaps as f64 * GAP);
    let mut stand = None;
    let mut ticks = 0.0;
    for (i, pass) in passes.iter().enumerate().filter(|(_, p)| !p.is_empty()) {
        for (j, &tick) in pass.iter().enumerate() {
            let made = tick != Tick::Coming;
            let deg = from + (ticks + 0.5) * step;
            let (inner, class) = if made {
                (r - 14.0, "tick made")
            } else {
                (r - 11.0, "tick")
            };
            let (a, b) = (at(inner, deg), at(r - 3.0, deg));
            let _ = write!(
                out,
                "<line class=\"{class}\" x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\"/>",
                n(a.0),
                n(a.1),
                n(b.0),
                n(b.1)
            );
            if tick == Tick::Chord {
                let (a, b) = (at(r + 3.0, deg), at(r + 7.0, deg));
                let _ = write!(
                    out,
                    "<line class=\"chord-mark\" x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\"/>",
                    n(a.0),
                    n(a.1),
                    n(b.0),
                    n(b.1)
                );
            }
            if hand == Some((i, j)) {
                stand = Some(Stand { deg, r });
            }
            ticks += 1.0;
        }
        ticks += GAP;
    }
    stand
}

/// A domain's anchor seeds as lozenges on the circle of radius `r`, spread
/// from `from` to `to`.
fn seeds(out: &mut String, count: usize, r: f64, from: f64, to: f64) {
    #[allow(clippy::cast_precision_loss)]
    let step = (to - from) / count.max(1) as f64;
    let mut place = 0.5;
    for _ in 0..count {
        let deg = from + place * step;
        let (x, y) = at(r, deg);
        // A lozenge, its long axis along the radius.
        let (tx, ty) = along(deg);
        let (ox, oy) = (ty, -tx);
        let _ = write!(
            out,
            "<path class=\"seed\" d=\"M{}L{}L{}L{}Z\"/>",
            xy((x + ox * 6.0, y + oy * 6.0)),
            xy((x + tx * 4.0, y + ty * 4.0)),
            xy((x - ox * 6.0, y - oy * 6.0)),
            xy((x - tx * 4.0, y - ty * 4.0)),
        );
        place += 1.0;
    }
}

/// A domain's name on the figure, linked to its page: three lines round
/// (`x`, `y`) for a domain of the ring, and the label alone for the center.
fn label(domain: &Domain, x: f64, y: f64, center: bool) -> String {
    let href = escape(&domain.href);
    if center {
        return format!(
            "<a class=\"center\" href=\"{href}\"><circle class=\"hit\" r=\"{}\"/><text class=\"dial-label\" x=\"0\" y=\"{}\">{}</text></a>",
            n(RIM - 16.0),
            n(y),
            escape(domain.label)
        );
    }
    let mut out = format!(
        "<a href=\"{href}\"><rect class=\"hit\" x=\"{}\" y=\"{}\" width=\"92\" height=\"66\"/><text class=\"dial-label\" x=\"{}\" y=\"{}\">{}</text><text class=\"dial-name\" x=\"{}\" y=\"{}\">{}</text>",
        n(x - 46.0),
        n(y - 35.0),
        n(x),
        n(y - 22.0),
        escape(domain.label),
        n(x),
        n(y + 3.0),
        escape(domain.name),
    );
    if let Some(aspect) = &domain.aspect {
        let _ = write!(
            out,
            "<text class=\"dial-aspect\" x=\"{}\" y=\"{}\">{}</text>",
            n(x),
            n(y + 24.0),
            escape(aspect)
        );
    }
    out.push_str("</a>");
    out
}

/// The figure, as an inline SVG.
#[must_use]
pub fn draw(dial: &Dial) -> String {
    let mut marks = String::new();
    let mut labels = String::new();
    #[allow(clippy::cast_precision_loss)]
    let width = 360.0 / dial.ring.len().max(1) as f64;
    // The seam: where the ring's last domain ends and its first begins. The
    // first domain is centered on three o'clock. The seam and each end's
    // clearance take no more of a domain's span than leaves it room to run
    // forward, however many domains share the ring.
    let seam = 90.0 - width / 2.0;
    let (half, pad) = (SEAM.min(width / 4.0), PAD.min(width / 8.0));
    let ringed = !dial.ring.is_empty();
    // The center: its rim, and its stations' track inside it, which begin
    // and end at the seam where there is a ring to cross to.
    let (from, to) = if ringed {
        (seam + half, seam - half + 360.0)
    } else {
        (0.0, 360.0)
    };
    if ringed {
        let _ = write!(marks, "<path class=\"rim\" d=\"{}\"/>", arc(RIM, from, to));
    } else {
        let _ = write!(marks, "<circle class=\"rim\" r=\"{}\"/>", n(RIM));
    }
    let hand = |domain: usize| {
        dial.hand
            .filter(|hand| hand.domain == domain)
            .map(|hand| (hand.pass, hand.station))
    };
    let mut stand = track(
        &mut marks,
        &dial.center.passes,
        hand(0),
        RIM,
        (from + PAD, to - PAD),
    );
    labels.push_str(&label(&dial.center, 0.0, 30.0, true));
    if ringed {
        let _ = write!(
            marks,
            "<path class=\"ring\" d=\"{}\"/>",
            arc(RING, from, to)
        );
        // The two hand-offs: out to the ring's start, and in from its end.
        marks.push_str(&crossing(RIM, seam - half, RING, seam + half));
        marks.push_str(&crossing(RING, seam - half, RIM, seam + half));
    }
    let last = dial.ring.len().saturating_sub(1);
    for (i, domain) in dial.ring.iter().enumerate() {
        #[allow(clippy::cast_precision_loss)]
        let begin = seam + width * i as f64;
        let end = begin + width;
        // Each bound between two domains is crossed clockwise.
        if i > 0 {
            let (a, b) = (at(RING - 7.0, begin), at(RING + 7.0, begin));
            let _ = write!(
                marks,
                "<line class=\"bound\" x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\"/>{}",
                n(a.0),
                n(a.1),
                n(b.0),
                n(b.1),
                head(RING, begin + 2.6)
            );
        }
        let from = begin + if i == 0 { half } else { 0.0 } + pad;
        let to = end - if i == last { half } else { 0.0 } - pad;
        if domain.passes.iter().any(|p| !p.is_empty()) {
            if let Some(found) = track(&mut marks, &domain.passes, hand(i + 1), RING, (from, to)) {
                stand = Some(found);
            }
        } else {
            seeds(&mut marks, domain.seeds, RING, from, to);
        }
        let (x, y) = at(LABEL, begin + width / 2.0);
        labels.push_str(&label(domain, x, y, false));
    }
    let hand = stand.map_or_else(String::new, |s| {
        let (tip, tail) = (at(s.r - 18.0, s.deg), at(-11.0, s.deg));
        format!(
            "<line class=\"hand\" x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\"/><circle class=\"pivot\" r=\"3.4\"/>",
            n(tail.0),
            n(tail.1),
            n(tip.0),
            n(tip.1)
        )
    });
    format!(
        "<svg class=\"dial-figure\" viewBox=\"{} {} {} {}\" role=\"group\" aria-label=\"{}\" focusable=\"false\"><g aria-hidden=\"true\">{marks}</g>{labels}<g aria-hidden=\"true\">{hand}</g></svg>",
        n(-VIEW),
        n(-VIEW),
        n(VIEW * 2.0),
        n(VIEW * 2.0),
        escape(dial.title),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn domain(label: &'static str, passes: Vec<Vec<bool>>, seeds: usize) -> Domain<'static> {
        let passes = passes
            .into_iter()
            .map(|pass| {
                pass.into_iter()
                    .map(|made| if made { Tick::Made } else { Tick::Coming })
                    .collect()
            })
            .collect();
        ticked(label, passes, seeds)
    }

    fn ticked(label: &'static str, passes: Vec<Vec<Tick>>, seeds: usize) -> Domain<'static> {
        Domain {
            href: format!("/wheel/{}/", label.to_lowercase()),
            label,
            name: label,
            aspect: None,
            passes,
            seeds,
        }
    }

    fn at(domain: usize, pass: usize, station: usize) -> Hand {
        Hand {
            domain,
            pass,
            station,
        }
    }

    /// The two ends of each line of `class`, as `(x1, y1, x2, y2)`.
    fn lines(svg: &str, class: &str) -> Vec<(f64, f64, f64, f64)> {
        let attr = |line: &str, name: &str| -> f64 {
            line.split(&format!(" {name}=\""))
                .nth(1)
                .and_then(|t| t.split('"').next())
                .and_then(|t| t.parse().ok())
                .unwrap_or_default()
        };
        svg.split(&format!("<line class=\"{class}\""))
            .skip(1)
            .map(|l| (attr(l, "x1"), attr(l, "y1"), attr(l, "x2"), attr(l, "y2")))
            .collect()
    }

    #[test]
    fn a_station_holding_a_chord_has_one_mark_outside_its_tick() {
        let svg = draw(&Dial {
            center: ticked("Hub", vec![vec![Tick::Chord, Tick::Made, Tick::Coming]], 0),
            ring: vec![],
            hand: Some(at(0, 0, 1)),
            title: "The Wheel",
        });
        assert_eq!(count(&svg, "class=\"tick made\""), 2);
        assert_eq!(count(&svg, "class=\"tick\""), 1);
        let marks = lines(&svg, "chord-mark");
        assert_eq!(marks.len(), 1);
        let (x1, y1, x2, y2) = marks[0];
        let tick = lines(&svg, "tick made")[0];
        let far = tick.0.hypot(tick.1).max(tick.2.hypot(tick.3));
        assert!(x1.hypot(y1) > RIM && x2.hypot(y2) > RIM, "{svg}");
        assert!(x1.hypot(y1).min(x2.hypot(y2)) > far, "{svg}");
    }

    fn count(svg: &str, what: &str) -> usize {
        svg.matches(what).count()
    }

    #[test]
    fn a_tick_for_each_working_and_a_lozenge_for_each_seed() {
        let svg = draw(&Dial {
            center: domain("Hub", vec![vec![true, true], vec![true, false, false]], 0),
            ring: vec![
                domain("East", vec![], 2),
                domain("South", vec![], 3),
                domain("West", vec![], 6),
                domain("North", vec![], 4),
            ],
            hand: Some(at(0, 1, 0)),
            title: "The Wheel",
        });
        assert_eq!(count(&svg, "class=\"tick made\""), 3);
        assert_eq!(count(&svg, "class=\"tick\""), 2);
        assert_eq!(count(&svg, "class=\"seed\""), 15);
        assert_eq!(count(&svg, "class=\"hand\""), 1);
    }

    #[test]
    fn the_course_crosses_out_and_in_at_the_seam_and_no_arrow_joins_last_to_first() {
        let svg = draw(&Dial {
            center: domain("Hub", vec![vec![true]], 0),
            ring: vec![
                domain("East", vec![], 1),
                domain("South", vec![], 1),
                domain("West", vec![], 1),
                domain("North", vec![], 1),
            ],
            hand: Some(at(0, 0, 0)),
            title: "The Wheel",
        });
        // Two hand-offs, and a bound between each two domains but the last
        // and the first: North does not pass into East.
        assert_eq!(count(&svg, "class=\"handoff\""), 2);
        assert_eq!(count(&svg, "class=\"bound\""), 3);
        assert_eq!(count(&svg, "class=\"head\""), 5);
        // Both tracks break at the seam: neither is a whole circle.
        assert_eq!(count(&svg, "<circle class=\"rim\""), 0);
        assert!(svg.contains("<path class=\"ring\""));
    }

    #[test]
    fn a_domain_of_the_ring_with_passes_takes_ticks_for_its_seeds_and_the_hand() {
        let svg = draw(&Dial {
            center: domain("Hub", vec![vec![true, true]], 0),
            ring: vec![
                domain("East", vec![vec![true, false]], 2),
                domain("South", vec![], 2),
            ],
            hand: Some(at(1, 0, 0)),
            title: "The Wheel",
        });
        assert_eq!(count(&svg, "class=\"tick made\""), 3);
        // East's seeds give way to its ticks; South's stand.
        assert_eq!(count(&svg, "class=\"seed\""), 2);
        // The hand reaches the ring's track: its tip lies outside the rim.
        let hand = svg.split("class=\"hand\"").nth(1).unwrap_or_default();
        let x2: f64 = hand
            .split("x2=\"")
            .nth(1)
            .and_then(|t| t.split('"').next())
            .and_then(|t| t.parse().ok())
            .unwrap_or_default();
        let y2: f64 = hand
            .split("y2=\"")
            .nth(1)
            .and_then(|t| t.split('"').next())
            .and_then(|t| t.parse().ok())
            .unwrap_or_default();
        assert!(x2.hypot(y2) > RIM);
    }

    #[test]
    fn a_center_alone_is_a_whole_circle_with_no_hand_until_a_working_is_made() {
        let svg = draw(&Dial {
            center: domain("Hub", vec![vec![false, false]], 0),
            ring: vec![],
            hand: None,
            title: "The Wheel",
        });
        assert_eq!(count(&svg, "<circle class=\"rim\""), 1);
        assert_eq!(count(&svg, "class=\"hand\""), 0);
        assert_eq!(count(&svg, "class=\"handoff\""), 0);
    }

    #[test]
    fn a_ring_of_many_domains_gives_each_a_span_that_runs_forward() {
        // Twelve domains leave each thirty degrees, less than the seam's own
        // width: the seam gives way, and every domain keeps its marks.
        let svg = draw(&Dial {
            center: domain("Hub", vec![vec![true]], 0),
            ring: (0..12)
                .map(|_| domain("Q", vec![vec![false, false]], 0))
                .collect(),
            hand: Some(at(0, 0, 0)),
            title: "The Wheel",
        });
        assert_eq!(count(&svg, "class=\"tick\""), 24);
        assert!(!svg.contains("NaN") && !svg.contains("inf"), "{svg}");
        // Each domain's two ticks stand in order round the ring: the second
        // clockwise of the first.
        let angles: Vec<f64> = svg
            .split("<line class=\"tick\"")
            .skip(1)
            .map(|tick| {
                let value = |name: &str| -> f64 {
                    tick.split(&format!("{name}=\""))
                        .nth(1)
                        .and_then(|t| t.split('"').next())
                        .and_then(|t| t.parse().ok())
                        .unwrap_or_default()
                };
                value("x2")
                    .atan2(-value("y2"))
                    .to_degrees()
                    .rem_euclid(360.0)
            })
            .collect();
        for pair in angles.chunks(2) {
            let ahead = (pair[1] - pair[0]).rem_euclid(360.0);
            assert!(ahead > 0.0 && ahead < 30.0, "{pair:?}");
        }
    }

    #[test]
    fn each_domain_is_a_link_with_its_name_as_text() {
        let svg = draw(&Dial {
            center: domain("Hub", vec![], 0),
            ring: vec![domain("East", vec![], 1)],
            hand: Some(at(0, 0, 0)),
            title: "The Wheel's domains",
        });
        assert!(svg.contains("<a class=\"center\" href=\"/wheel/hub/\">"));
        assert!(svg.contains("<a href=\"/wheel/east/\">"));
        assert!(svg.contains(">East</text>"));
        assert!(svg.contains("aria-label=\"The Wheel&#39;s domains\""));
    }
}
