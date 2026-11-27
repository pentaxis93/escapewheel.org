//! The fit: for a capture of the watch, the browser instant within the
//! capture's bracket, and the animation timeline's phase, that draw closest
//! to it (the smallest mean delta-E). Fitting rather than detecting keeps the
//! measures free of any detector built for one face.

use std::collections::HashMap;

use crate::compare::Comparer;
use crate::image::Image;
use crate::render::{Draw, Frame};

#[derive(Debug, Clone)]
pub struct Fit {
    pub t: f64,
    pub elapsed: f64,
    pub mean: f64,
    pub image: Image,
}

/// Evenly spaced values from `a` to `b`, both included.
fn steps(a: f64, b: f64, n: usize) -> Vec<f64> {
    if n <= 1 || b <= a {
        return vec![a];
    }
    (0..n)
        .map(|i| a + (b - a) * i as f64 / (n - 1) as f64)
        .collect()
}

struct Search<'a> {
    draw: &'a mut dyn Draw,
    cmp: &'a mut Comparer,
    watch: &'a Image,
    ambient: bool,
    seen: HashMap<(i64, i64), f64>,
    best: Option<Fit>,
}

impl Search<'_> {
    fn try_at(&mut self, t: f64, elapsed: f64) -> Result<(), String> {
        let key = (t.round() as i64, elapsed.round() as i64);
        if self.seen.contains_key(&key) {
            return Ok(());
        }
        let frame = Frame {
            t: key.0 as f64,
            elapsed: key.1 as f64,
            ambient: self.ambient,
            ..Frame::default()
        };
        let image = self.draw.draw(&frame)?;
        let mean = self.cmp.mean(self.watch, &image, None);
        self.seen.insert(key, mean);
        if self.best.as_ref().is_none_or(|b| mean < b.mean) {
            self.best = Some(Fit {
                t: frame.t,
                elapsed: frame.elapsed,
                mean,
                image,
            });
        }
        Ok(())
    }
}

/// Fits one capture. `t0..t1` is its bracket on the watch's clock, in ms;
/// `elapsed0..elapsed1` the span of the animation timeline to search (equal
/// ends when nothing loops), in `e_steps` coarse steps.
pub fn fit(
    draw: &mut dyn Draw,
    cmp: &mut Comparer,
    watch: &Image,
    (t0, t1): (f64, f64),
    (e0, e1): (f64, f64),
    e_steps: usize,
    ambient: bool,
) -> Result<Fit, String> {
    let mut s = Search {
        draw,
        cmp,
        watch,
        ambient,
        seen: HashMap::new(),
        best: None,
    };
    // A coarse grid: the bracket in steps of at most 100 ms (up to 31), the
    // timeline's span in 24.
    let tn = (((t1 - t0) / 100.0).ceil() as usize + 1).clamp(1, 31);
    let en = if e1 > e0 { e_steps.max(2) } else { 1 };
    for &t in &steps(t0, t1, tn) {
        for &e in &steps(e0, e1, en) {
            s.try_at(t, e)?;
        }
    }
    // Then three rounds around the best, each a quarter of the last's step,
    // kept within the bracket and the span.
    let mut t_step = if tn > 1 {
        (t1 - t0) / (tn - 1) as f64
    } else {
        0.0
    };
    let mut e_step = if en > 1 {
        (e1 - e0) / (en - 1) as f64
    } else {
        0.0
    };
    for _ in 0..3 {
        let b = s.best.as_ref().ok_or("nothing was drawn")?;
        let (bt, be) = (b.t, b.elapsed);
        if e_step > 0.0 {
            for e in steps((be - e_step).max(e0), (be + e_step).min(e1), 9) {
                s.try_at(bt, e)?;
            }
        }
        let be = s.best.as_ref().map(|b| b.elapsed).unwrap_or(be);
        if t_step > 0.0 {
            for t in steps((bt - t_step).max(t0), (bt + t_step).min(t1), 9) {
                s.try_at(t, be)?;
            }
        }
        t_step /= 4.0;
        e_step /= 4.0;
    }
    s.best.ok_or_else(|| "nothing was drawn".to_string())
}

/// A straight line through points, by least squares: (intercept, slope).
pub fn line(points: &[(f64, f64)]) -> (f64, f64) {
    let n = points.len() as f64;
    if points.len() < 2 {
        return (points.first().map(|p| p.1).unwrap_or(0.0), 0.0);
    }
    let mx = points.iter().map(|p| p.0).sum::<f64>() / n;
    let my = points.iter().map(|p| p.1).sum::<f64>() / n;
    let sxx: f64 = points.iter().map(|p| (p.0 - mx).powi(2)).sum();
    let sxy: f64 = points.iter().map(|p| (p.0 - mx) * (p.1 - my)).sum();
    let slope = if sxx == 0.0 { 0.0 } else { sxy / sxx };
    (my - slope * mx, slope)
}

/// Phases fitted modulo `span`, unwrapped into one rising timeline.
pub fn unwrap(xs: &[(f64, f64)], span: f64) -> Vec<(f64, f64)> {
    let mut out: Vec<(f64, f64)> = Vec::with_capacity(xs.len());
    for &(x, e) in xs {
        let v = match out.last() {
            None => e,
            Some(&(px, pe)) => {
                let expected = pe + (x - px);
                let k = ((expected - e) / span).round();
                e + k * span
            }
        };
        out.push((x, v));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::{Draw, Frame};

    /// A made-up face: a white dot that circles every two seconds by the clock,
    /// and a bar whose length breathes on a 4 s loop of the timeline.
    struct Synthetic;

    impl Draw for Synthetic {
        fn draw(&mut self, f: &Frame) -> Result<Image, String> {
            let mut img = Image::new(64, 64);
            for y in 0..64 {
                for x in 0..64 {
                    img.set(x, y, [0, 0, 0, 255]);
                }
            }
            let angle = (f.t / 2_000.0).fract() * std::f64::consts::TAU;
            let (cx, cy) = (32.0 + 20.0 * angle.sin(), 32.0 - 20.0 * angle.cos());
            for y in 0..64 {
                for x in 0..64 {
                    if (x as f64 - cx).powi(2) + (y as f64 - cy).powi(2) <= 25.0 {
                        img.set(x, y, [255, 255, 255, 255]);
                    }
                }
            }
            let phase = (f.elapsed / 4000.0).fract();
            let len = 4 + (phase * 20.0) as usize;
            for x in 22..22 + len {
                img.set(x, 40, [255, 0, 0, 255]);
                img.set(x, 41, [255, 0, 0, 255]);
            }
            Ok(img)
        }
    }

    #[test]
    fn the_fit_recovers_a_known_instant_and_phase() {
        let truth = Frame {
            t: 1_795_566_849_120.0,
            elapsed: 2_600.0,
            ..Frame::default()
        };
        let watch = Synthetic.draw(&truth).unwrap();
        let mut cmp = Comparer::new(64, 64);
        let f = fit(
            &mut Synthetic,
            &mut cmp,
            &watch,
            (truth.t - 80.0, truth.t + 60.0),
            (0.0, 4000.0),
            24,
            false,
        )
        .unwrap();
        assert!(f.mean < 0.5, "residual {}", f.mean);
        assert!((f.t - truth.t).abs() <= 40.0, "t off by {}", f.t - truth.t);
        let de = (f.elapsed - truth.elapsed).rem_euclid(4000.0);
        assert!(de.min(4000.0 - de) <= 200.0, "phase off by {de}");
    }

    #[test]
    fn a_line_and_an_unwrapped_timeline() {
        let (a, b) = line(&[(0.0, 1.0), (1.0, 3.0), (2.0, 5.0)]);
        assert!((a - 1.0).abs() < 1e-9 && (b - 2.0).abs() < 1e-9);
        let u = unwrap(&[(0.0, 3500.0), (1000.0, 500.0), (2000.0, 1500.0)], 4000.0);
        assert_eq!(
            u.iter().map(|p| p.1).collect::<Vec<_>>(),
            [3500.0, 4500.0, 5500.0]
        );
    }
}
