//! What a face's files are served as: its fonts cut to the letters its texts
//! may set, and its images recompressed. The kept tree is never changed.

use read_fonts::FontRef;
use read_fonts::collections::IntSet;
use skera::{Plan, SubsetFlags, subset_font};

/// Whether this text of a face may set a letter that the face's files do not
/// hold: one written by its number, as `%c` does, or a time zone's name.
#[must_use]
pub fn any_letter(text: &str) -> bool {
    let mut formats = text.split('%').skip(1);
    formats.any(|format| matches!(format.chars().find(|c| c.is_alphabetic()), Some('c' | 'C')))
        || ["TIMEZONE", "icuText", "icuBestText"]
            .iter()
            .any(|source| text.contains(source))
}

/// Cuts a font to printable ASCII, the few signs that a time, a date, or a
/// measure is set with, and the letters of `written`, what the face's files
/// hold, in both cases.
///
/// # Errors
///
/// The font cannot be read or cut.
pub fn font(font: &[u8], written: &[String]) -> Result<Vec<u8>, String> {
    let written = written.iter().flat_map(|text| text.chars());
    let written = written.flat_map(|c| {
        [c].into_iter()
            .chain(c.to_lowercase())
            .chain(c.to_uppercase())
    });
    let letters = (' '..='~').chain("\u{a0}\u{202f}°·−–—‘’“”…".chars());
    let letters: IntSet<u32> = letters.chain(written).map(u32::from).collect();
    let font = FontRef::new(font).map_err(|e| e.to_string())?;
    let plan = Plan::new(
        &IntSet::empty(),
        &letters,
        &font,
        SubsetFlags::default(),
        &IntSet::empty(),
        &IntSet::all(),
        &IntSet::all(),
        &IntSet::all(),
        &IntSet::all(),
    );
    subset_font(&font, &plan).map_err(|e| e.to_string())
}

/// An image as served: `png` recompressed losslessly where that makes it
/// smaller, and otherwise as it is.
///
/// # Errors
///
/// The image cannot be read, or the recompressed one decodes to other pixels.
pub fn png(png: &[u8]) -> Result<Vec<u8>, String> {
    let mut options = oxipng::Options::from_preset(2);
    options.strip = oxipng::StripChunks::None;
    options.optimize_alpha = false;
    let mut smaller = oxipng::optimize_from_memory(png, &options).map_err(|e| e.to_string())?;
    if smaller.len() >= png.len() {
        smaller = png.to_vec();
    } else if pixels(png)? != pixels(&smaller)? {
        return Err("the recompressed image decodes to other pixels".to_owned());
    }
    Ok(smaller)
}

/// An image's size and pixels, each pixel as red, green, blue and alpha at
/// sixteen bits.
fn pixels(bytes: &[u8]) -> Result<Vec<u16>, String> {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    // A palette, a low bit depth and a transparent color become channels;
    // every sample is then taken at sixteen bits, so that two images of
    // different color types or depths compare by what they show.
    decoder.set_transformations(png::Transformations::EXPAND);
    let mut reader = decoder.read_info().map_err(|e| e.to_string())?;
    let mut raw = vec![
        0;
        reader
            .output_buffer_size()
            .ok_or("the image is too large")?
    ];
    let info = reader.next_frame(&mut raw).map_err(|e| e.to_string())?;
    raw.truncate(info.buffer_size());
    let samples: Vec<u16> = match info.bit_depth {
        png::BitDepth::Sixteen => raw
            .chunks(2)
            .map(|c| u16::from_be_bytes([c[0], c[1]]))
            .collect(),
        _ => raw.iter().map(|b| u16::from(*b) * 257).collect(),
    };
    let channels = match info.color_type {
        png::ColorType::Grayscale => 1,
        png::ColorType::GrayscaleAlpha => 2,
        png::ColorType::Rgb => 3,
        png::ColorType::Rgba => 4,
        png::ColorType::Indexed => return Err("the image keeps its palette".to_owned()),
    };
    let mut out = Vec::new();
    for n in [info.width, info.height] {
        out.extend([
            u16::try_from(n >> 16).unwrap_or(0),
            u16::try_from(n & 0xFFFF).unwrap_or(0),
        ]);
    }
    for px in samples.chunks(channels) {
        let (rgb, alpha) = match px {
            [g] => ([*g, *g, *g], u16::MAX),
            [g, a] => ([*g, *g, *g], *a),
            [r, g, b] => ([*r, *g, *b], u16::MAX),
            [r, g, b, a] => ([*r, *g, *b], *a),
            _ => return Err("the image's rows are cut short".to_owned()),
        };
        out.extend(rgb);
        out.push(alpha);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use read_fonts::TableProvider;
    use std::path::Path;

    fn kept(rel: &str) -> Vec<u8> {
        std::fs::read(Path::new("../../faces").join(rel)).unwrap()
    }

    #[test]
    fn a_font_keeps_the_letters_a_text_may_set_and_no_others() {
        let whole = kept("meniscus/face/assets/font/montserrat_500_v31.ttf");
        let served = font(&whole, &["Ж".to_owned()]).unwrap();
        let has = |font: &[u8], letter: char| {
            let cmap = FontRef::new(font).unwrap().cmap().unwrap();
            cmap.map_codepoint(letter).is_some()
        };
        assert!((' '..='~').chain("·’Жж".chars()).all(|c| has(&served, c)));
        assert!(has(&whole, 'Д') && !has(&served, 'Д'));
        assert!(font(b"no font", &[]).is_err());
    }

    #[test]
    fn a_letter_by_its_number_or_in_a_time_zones_name_may_be_any() {
        for (text, any) in [
            ("%d %1$c", true),
            ("%d %<c", true),
            ("[TIMEZONE]", true),
            ("100% %s", false),
        ] {
            assert_eq!(any_letter(text), any, "{text}");
        }
    }

    #[test]
    fn an_image_is_served_with_the_same_pixels_and_no_more_bytes() {
        let whole = kept("salt-and-void/face/assets/drawable/preview.png");
        let served = png(&whole).unwrap();
        assert!(served.len() <= whole.len());
        assert_eq!(pixels(&whole).unwrap(), pixels(&served).unwrap());
    }

    #[test]
    fn images_compare_by_what_they_show_whatever_their_color_type() {
        let encode = |color: png::ColorType, data: &[u8]| {
            let mut out = Vec::new();
            let mut encoder = png::Encoder::new(&mut out, 2, 1);
            encoder.set_color(color);
            encoder
                .write_header()
                .unwrap()
                .write_image_data(data)
                .unwrap();
            out
        };
        let rgba = encode(png::ColorType::Rgba, &[10, 10, 10, 255, 200, 200, 200, 255]);
        let gray = encode(png::ColorType::Grayscale, &[10, 200]);
        let other = encode(png::ColorType::Grayscale, &[10, 201]);
        assert_eq!(pixels(&rgba).unwrap(), pixels(&gray).unwrap());
        assert_ne!(pixels(&rgba).unwrap(), pixels(&other).unwrap());
    }
}
