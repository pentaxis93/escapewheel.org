//! Pixel comparisons inside the watch's round screen.

use crate::image::Image;
use crate::lab::{LabCache, delta_e};

/// M1's perceptual tolerance: a pixel differs when its delta-E (CIE 1976)
/// is above this. A method setting, fixed for every face; not a pass mark.
pub const TOLERANCE: f64 = 5.0;

/// The pixels inside the round screen: the circle inscribed in the image,
/// one pixel in from its edge, which antialiasing blurs.
pub fn round_mask(width: usize, height: usize) -> Vec<bool> {
    let (cx, cy) = (width as f64 / 2.0, height as f64 / 2.0);
    let r = width.min(height) as f64 / 2.0 - 1.0;
    let mut m = vec![false; width * height];
    for y in 0..height {
        for x in 0..width {
            let (dx, dy) = (x as f64 + 0.5 - cx, y as f64 + 0.5 - cy);
            m[y * width + x] = dx * dx + dy * dy <= r * r;
        }
    }
    m
}

pub struct Comparer {
    /// The watch's screen, in pixels; every image compared must be this size.
    pub width: usize,
    pub height: usize,
    pub mask: Vec<bool>,
    cache: LabCache,
}

impl Comparer {
    pub fn new(width: usize, height: usize) -> Comparer {
        Comparer {
            width,
            height,
            mask: round_mask(width, height),
            cache: LabCache::default(),
        }
    }

    fn de(&mut self, a: &Image, b: &Image, x: usize, y: usize) -> f64 {
        let la = self.cache.get(a.rgb(x, y));
        let lb = self.cache.get(b.rgb(x, y));
        delta_e(la, lb)
    }

    /// The mean delta-E over the pixels of `area` (the round screen when
    /// `None`).
    pub fn mean(&mut self, a: &Image, b: &Image, area: Option<&[bool]>) -> f64 {
        let (mut sum, mut n) = (0.0, 0usize);
        for y in 0..a.height {
            for x in 0..a.width {
                let i = y * a.width + x;
                if self.mask[i] && area.is_none_or(|m| m[i]) {
                    sum += self.de(a, b, x, y);
                    n += 1;
                }
            }
        }
        if n == 0 { 0.0 } else { sum / n as f64 }
    }

    /// M1: the share of the round screen's pixels that differ by more than
    /// the tolerance, and the difference image (delta-E times ten, as grey).
    pub fn difference(&mut self, a: &Image, b: &Image) -> (f64, Image) {
        let mut out = Image::new(a.width, a.height);
        let (mut over, mut n) = (0usize, 0usize);
        for y in 0..a.height {
            for x in 0..a.width {
                let i = y * a.width + x;
                if !self.mask[i] {
                    out.set(x, y, [0, 0, 0, 255]);
                    continue;
                }
                let d = self.de(a, b, x, y);
                n += 1;
                if d > TOLERANCE {
                    over += 1;
                }
                let g = (d * 10.0).min(255.0) as u8;
                out.set(x, y, [g, g, g, 255]);
            }
        }
        (if n == 0 { 0.0 } else { over as f64 / n as f64 }, out)
    }

    /// The pixels where two drawings differ visibly (delta-E above 2): an
    /// element's drawn area, from the face drawn with and without it.
    pub fn changed(&mut self, a: &Image, b: &Image) -> Vec<bool> {
        let mut out = vec![false; a.width * a.height];
        for y in 0..a.height {
            for x in 0..a.width {
                let i = y * a.width + x;
                out[i] = self.mask[i] && self.de(a, b, x, y) > 2.0;
            }
        }
        out
    }
}

/// The colour in `hex` (`#RRGGBB` or `#AARRGGBB`), and whether it is opaque.
pub fn parse_colour(hex: &str) -> Option<([u8; 3], bool)> {
    let h = hex.strip_prefix('#')?;
    let v = u32::from_str_radix(h, 16).ok()?;
    let rgb = [(v >> 16) as u8, (v >> 8) as u8, v as u8];
    match h.len() {
        6 => Some((rgb, true)),
        8 => Some((rgb, v >> 24 == 0xff)),
        _ => None,
    }
}

pub fn hex(rgb: [u8; 3]) -> String {
    format!("#{:02x}{:02x}{:02x}", rgb[0], rgb[1], rgb[2])
}

/// M4 at one palette point: within `area`, the drawn area of the element
/// that declares the colour, the pixels of the browser's drawing within
/// delta-E 3 of the declared colour, and the median colour there in each
/// drawing. `None` when fewer than nine pixels show the colour flat.
pub fn palette_point(
    c: &mut Comparer,
    browser: &Image,
    watch: &Image,
    declared: [u8; 3],
    area: &[bool],
) -> Option<([u8; 3], [u8; 3], usize)> {
    let target = c.cache.get(declared);
    let mut bs: [Vec<u8>; 3] = Default::default();
    let mut ws: [Vec<u8>; 3] = Default::default();
    for y in 0..browser.height {
        for x in 0..browser.width {
            if !c.mask[y * browser.width + x] || !area[y * browser.width + x] {
                continue;
            }
            let b = browser.rgb(x, y);
            if delta_e(c.cache.get(b), target) <= 3.0 {
                let w = watch.rgb(x, y);
                for k in 0..3 {
                    bs[k].push(b[k]);
                    ws[k].push(w[k]);
                }
            }
        }
    }
    let n = bs[0].len();
    if n < 9 {
        return None;
    }
    let median = |v: &mut Vec<u8>| {
        v.sort_unstable();
        v[v.len() / 2]
    };
    let b = [median(&mut bs[0]), median(&mut bs[1]), median(&mut bs[2])];
    let w = [median(&mut ws[0]), median(&mut ws[1]), median(&mut ws[2])];
    Some((b, w, n))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn filled(w: usize, h: usize, rgb: [u8; 3]) -> Image {
        let mut img = Image::new(w, h);
        for y in 0..h {
            for x in 0..w {
                img.set(x, y, [rgb[0], rgb[1], rgb[2], 255]);
            }
        }
        img
    }

    #[test]
    fn the_mask_is_the_inscribed_circle() {
        let m = round_mask(10, 10);
        assert!(m[5 * 10 + 5]);
        assert!(!m[0]);
        assert!(!m[9 * 10 + 9]);
    }

    #[test]
    fn a_known_difference_is_found_and_measured() {
        let a = filled(40, 40, [0, 0, 0]);
        let mut b = a.clone();
        for y in 15..25 {
            for x in 15..25 {
                b.set(x, y, [255, 255, 255, 255]);
            }
        }
        let mut c = Comparer::new(40, 40);
        let (share, diff) = c.difference(&a, &b);
        let inside = c.mask.iter().filter(|&&m| m).count();
        assert!((share - 100.0 / inside as f64).abs() < 1e-9);
        assert_eq!(diff.rgb(20, 20), [255, 255, 255]);
        assert_eq!(diff.rgb(10, 20), [0, 0, 0]);
        assert_eq!(c.difference(&a, &a).0, 0.0);
        assert_eq!(c.changed(&a, &b).iter().filter(|&&m| m).count(), 100);
    }

    #[test]
    fn a_palette_point_reads_both_drawings() {
        let browser = filled(30, 30, [0x40, 0x80, 0xc0]);
        let watch = filled(30, 30, [0x42, 0x80, 0xbe]);
        let mut c = Comparer::new(30, 30);
        let all = vec![true; 30 * 30];
        let (b, w, n) = palette_point(&mut c, &browser, &watch, [0x40, 0x80, 0xc0], &all).unwrap();
        assert_eq!(hex(b), "#4080c0");
        assert_eq!(hex(w), "#4280be");
        assert!(n > 9);
        assert!(palette_point(&mut c, &browser, &watch, [255, 0, 0], &all).is_none());
        let none = vec![false; 30 * 30];
        assert!(palette_point(&mut c, &browser, &watch, [0x40, 0x80, 0xc0], &none).is_none());
        assert_eq!(parse_colour("#FF4080C0"), Some(([0x40, 0x80, 0xc0], true)));
        assert_eq!(parse_colour("#804080C0"), Some(([0x40, 0x80, 0xc0], false)));
    }
}
