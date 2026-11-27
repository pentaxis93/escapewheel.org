//! RGBA images, read from and written to PNG.

use std::fs::File;
use std::io::BufWriter;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Image {
    pub width: usize,
    pub height: usize,
    /// RGBA, row by row.
    pub pixels: Vec<u8>,
}

impl Image {
    pub fn new(width: usize, height: usize) -> Image {
        Image {
            width,
            height,
            pixels: vec![0; width * height * 4],
        }
    }

    pub fn rgb(&self, x: usize, y: usize) -> [u8; 3] {
        let i = (y * self.width + x) * 4;
        [self.pixels[i], self.pixels[i + 1], self.pixels[i + 2]]
    }

    pub fn set(&mut self, x: usize, y: usize, rgba: [u8; 4]) {
        let i = (y * self.width + x) * 4;
        self.pixels[i..i + 4].copy_from_slice(&rgba);
    }

    pub fn read(path: &Path) -> Result<Image, String> {
        let file = File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut decoder = png::Decoder::new(std::io::BufReader::new(file));
        decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
        let mut reader = decoder
            .read_info()
            .map_err(|e| format!("{}: {e}", path.display()))?;
        let mut buf = vec![
            0;
            reader
                .output_buffer_size()
                .ok_or("the image is too large")?
        ];
        let info = reader
            .next_frame(&mut buf)
            .map_err(|e| format!("{}: {e}", path.display()))?;
        let (w, h) = (info.width as usize, info.height as usize);
        let data = &buf[..info.buffer_size()];
        let mut img = Image::new(w, h);
        for p in 0..w * h {
            let rgba = match info.color_type {
                png::ColorType::Rgba => [
                    data[p * 4],
                    data[p * 4 + 1],
                    data[p * 4 + 2],
                    data[p * 4 + 3],
                ],
                png::ColorType::Rgb => [data[p * 3], data[p * 3 + 1], data[p * 3 + 2], 255],
                png::ColorType::GrayscaleAlpha => {
                    [data[p * 2], data[p * 2], data[p * 2], data[p * 2 + 1]]
                }
                png::ColorType::Grayscale => [data[p], data[p], data[p], 255],
                png::ColorType::Indexed => {
                    return Err(format!(
                        "{}: an indexed PNG was not expanded",
                        path.display()
                    ));
                }
            };
            img.pixels[p * 4..p * 4 + 4].copy_from_slice(&rgba);
        }
        Ok(img)
    }

    pub fn write(&self, path: &Path) -> Result<(), String> {
        let file = File::create(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut encoder =
            png::Encoder::new(BufWriter::new(file), self.width as u32, self.height as u32);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().map_err(|e| e.to_string())?;
        writer
            .write_image_data(&self.pixels)
            .map_err(|e| e.to_string())
    }
}
