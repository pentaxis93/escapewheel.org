//! CIELAB (D65) and the CIE 1976 colour difference, delta-E.

fn linear(c: u8) -> f64 {
    let c = c as f64 / 255.0;
    if c <= 0.040_45 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn f(t: f64) -> f64 {
    const D: f64 = 6.0 / 29.0;
    if t > D * D * D {
        t.cbrt()
    } else {
        t / (3.0 * D * D) + 4.0 / 29.0
    }
}

/// An sRGB colour in CIELAB, D65 white.
pub fn lab(rgb: [u8; 3]) -> [f64; 3] {
    let (r, g, b) = (linear(rgb[0]), linear(rgb[1]), linear(rgb[2]));
    let x = (0.412_456_4 * r + 0.357_576_1 * g + 0.180_437_5 * b) / 0.950_47;
    let y = 0.212_672_9 * r + 0.715_152_2 * g + 0.072_175 * b;
    let z = (0.019_333_9 * r + 0.119_192 * g + 0.950_304_1 * b) / 1.088_83;
    let (fx, fy, fz) = (f(x), f(y), f(z));
    [116.0 * fy - 16.0, 500.0 * (fx - fy), 200.0 * (fy - fz)]
}

/// A table of every 8-bit channel's linear value would be faster still; the
/// cache of whole colours keeps the fit quick on faces of few colours.
#[derive(Default)]
pub struct LabCache {
    map: std::collections::HashMap<[u8; 3], [f64; 3]>,
}

impl LabCache {
    pub fn get(&mut self, rgb: [u8; 3]) -> [f64; 3] {
        *self.map.entry(rgb).or_insert_with(|| lab(rgb))
    }
}

pub fn delta_e(a: [f64; 3], b: [f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

#[cfg(test)]
mod tests {
    use super::{delta_e, lab};

    #[test]
    fn white_and_black_are_the_ends_of_lightness() {
        let w = lab([255, 255, 255]);
        let k = lab([0, 0, 0]);
        assert!(
            (w[0] - 100.0).abs() < 0.01 && w[1].abs() < 0.01 && w[2].abs() < 0.01,
            "{w:?}"
        );
        assert!(k[0].abs() < 0.01);
        assert!((delta_e(w, k) - 100.0).abs() < 0.01);
    }

    #[test]
    fn a_known_red() {
        let r = lab([255, 0, 0]);
        assert!(
            (r[0] - 53.24).abs() < 0.05
                && (r[1] - 80.09).abs() < 0.05
                && (r[2] - 67.20).abs() < 0.05,
            "{r:?}"
        );
    }
}
