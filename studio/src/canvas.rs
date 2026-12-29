//! A solid sheet of pixels to lay chickens on, and saving it.

use floxxy_core::Drawing;
use std::borrow::Cow;
use std::collections::HashMap;
use std::error::Error;
use std::fs::File;
use std::io::BufWriter;
use std::path::Path;

pub type Result<T> = std::result::Result<T, Box<dyn Error>>;

/// Red, green, blue and alpha.
pub type Colour = [u8; 4];

/// Like a document window in light mode.
pub const LIGHT: Colour = [0xf4, 0xf3, 0xf0, 0xff];
/// Like a code editor in dark mode.
pub const DARK: Colour = [0x1f, 0x20, 0x23, 0xff];
/// The hardest backgrounds of all.
pub const WHITE: Colour = [0xff, 0xff, 0xff, 0xff];
pub const BLACK: Colour = [0, 0, 0, 0xff];
pub const CLEAR: Colour = [0, 0, 0, 0];

/// Pixels in rows from the top, with the colours multiplied by alpha.
#[derive(Clone)]
pub struct Canvas {
    pub width: usize,
    pub height: usize,
    pixels: Vec<u8>,
}

/// The most memory that the pixels of one command's pictures may take together:
/// a gigabyte, which is ten times what a sheet of twelve chickens needs.
const MOST_BYTES: usize = 1 << 30;

/// Checks that this many pictures of this size may be made, before any memory is
/// asked for. Returns the bytes that one of them takes.
pub fn check_room(width: usize, height: usize, count: usize) -> Result<usize> {
    let one = width
        .checked_mul(height)
        .and_then(|size| size.checked_mul(4));
    let all = one.and_then(|one| one.checked_mul(count));
    match (one, all) {
        (Some(one), Some(all)) if all <= MOST_BYTES => Ok(one),
        _ => {
            let what = if count == 1 {
                format!("a picture of {width} x {height} pixels is")
            } else {
                format!("{count} pictures of {width} x {height} pixels are")
            };
            let less = "try a smaller --height or --density, one --breed or fewer --frames";
            Err(format!("{what} too large to make; {less}").into())
        }
    }
}

impl Canvas {
    pub fn new(width: usize, height: usize, colour: Colour) -> Result<Self> {
        let bytes = check_room(width, height, 1)?;
        let mut pixels = Vec::new();
        pixels
            .try_reserve_exact(bytes)
            .map_err(|_| format!("there is no memory for {width} x {height} pixels"))?;
        pixels.extend(std::iter::repeat_n(colour, width * height).flatten());
        Ok(Self {
            width,
            height,
            pixels,
        })
    }

    /// Centre the still in a shorter cell while retaining the full GIF
    /// canvas for motion above and below this frame.
    pub fn paste_centred(&mut self, from: &Self, x: usize, y: usize, height: usize) {
        let stride = from.width * 4;
        let rows = from.pixels.chunks_exact(stride);
        let visible = |row: &[u8]| row.as_chunks::<4>().0.iter().any(|&p| p != LIGHT);
        let first = rows.clone().position(visible).unwrap();
        let last = rows.clone().rposition(visible).unwrap();
        assert!(last - first < height, "review cell is too short");
        let dy = (height - (last + 1 - first)) / 2;
        for (row, source) in rows.skip(first).take(last + 1 - first).enumerate() {
            let at = ((y + dy + row) * self.width + x) * 4;
            self.pixels[at..at + stride].copy_from_slice(source);
        }
    }

    pub fn fill(&mut self, x: usize, y: usize, width: usize, height: usize, colour: Colour) {
        for row in y..(y + height).min(self.height) {
            for column in x..(x + width).min(self.width) {
                let at = (row * self.width + column) * 4;
                self.pixels[at..at + 4].copy_from_slice(&colour);
            }
        }
    }

    /// Lays a picture down so that the chicken's spot on the ground lands on
    /// `x`, `y`. Whatever falls outside the sheet is left out.
    pub fn lay(&mut self, picture: &Drawing, x: i32, y: i32) {
        for row in 0..picture.height {
            for column in 0..picture.width {
                let to_x = x + picture.origin[0] + column as i32;
                let to_y = y + picture.origin[1] + row as i32;
                if to_x < 0 || to_y < 0 || to_x >= self.width as i32 || to_y >= self.height as i32 {
                    continue;
                }
                let from = (row * picture.width + column) * 4;
                let to = (to_y as usize * self.width + to_x as usize) * 4;
                let top = &picture.pixels[from..from + 4];
                let rest = 255 - u32::from(top[3]);
                for (below, above) in self.pixels[to..to + 4].iter_mut().zip(top) {
                    let shown = (u32::from(*below) * rest + 127) / 255;
                    *below = (u32::from(*above) + shown).min(255) as u8;
                }
            }
        }
    }

    /// Red, green, blue and alpha, with the colours not multiplied.
    fn straight(&self) -> Vec<u8> {
        Drawing {
            width: self.width,
            height: self.height,
            origin: [0, 0],
            pixels: self.pixels.clone(),
        }
        .straight_pixels()
    }

    pub fn save_png(&self, path: &Path) -> Result<()> {
        let mut encoder = png::Encoder::new(
            BufWriter::new(File::create(path)?),
            self.width as u32,
            self.height as u32,
        );
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header()?;
        writer.write_image_data(&self.straight())?;
        writer.finish()?;
        Ok(())
    }
}

/// Saves a looping GIF. `delay` is hundredths of a second for each frame.
pub fn save_gif(frames: &[Canvas], delay: u16, path: &Path) -> Result<()> {
    let first = frames.first().ok_or("no frames to save")?;
    let (width, height) = (u16::try_from(first.width)?, u16::try_from(first.height)?);
    let palette = palette(frames);
    let flat: Vec<u8> = palette.iter().flatten().copied().collect();

    let file = BufWriter::new(File::create(path)?);
    let mut encoder = gif::Encoder::new(file, width, height, &flat)?;
    encoder.set_repeat(gif::Repeat::Infinite)?;
    let mut nearest = HashMap::new();
    for frame in frames {
        let buffer: Vec<u8> = frame
            .pixels
            .as_chunks::<4>()
            .0
            .iter()
            .map(|p| {
                let colour = [p[0], p[1], p[2]];
                *nearest
                    .entry(colour)
                    .or_insert_with(|| closest(&palette, colour))
            })
            .collect();
        encoder.write_frame(&gif::Frame {
            width,
            height,
            delay,
            buffer: Cow::Owned(buffer),
            ..gif::Frame::default()
        })?;
    }
    Ok(())
}

/// The colours a GIF may use, shared by all its frames so that flat colours
/// never shimmer. Takes the commonest colours, but skips one that is hardly
/// different from a colour already taken.
fn palette(frames: &[Canvas]) -> Vec<[u8; 3]> {
    let mut counts: HashMap<[u8; 3], usize> = HashMap::new();
    for frame in frames {
        for p in frame.pixels.as_chunks::<4>().0 {
            *counts.entry([p[0], p[1], p[2]]).or_default() += 1;
        }
    }
    let mut colours: Vec<_> = counts.into_iter().collect();
    colours.sort_by_key(|&(colour, count)| (std::cmp::Reverse(count), colour));

    let mut gap = 0;
    loop {
        let mut chosen: Vec<[u8; 3]> = Vec::new();
        for &(colour, _) in &colours {
            if chosen.iter().all(|&other| apart(colour, other) > gap) {
                chosen.push(colour);
                if chosen.len() > 256 {
                    break;
                }
            }
        }
        if chosen.len() <= 256 {
            return chosen;
        }
        gap = if gap == 0 { 12 } else { gap * 5 / 4 };
    }
}

fn apart(a: [u8; 3], b: [u8; 3]) -> i32 {
    a.iter()
        .zip(b)
        .map(|(&a, b)| (i32::from(a) - i32::from(b)).pow(2))
        .sum()
}

fn closest(palette: &[[u8; 3]], colour: [u8; 3]) -> u8 {
    let best = palette
        .iter()
        .enumerate()
        .min_by_key(|(_, other)| apart(colour, **other));
    best.map_or(0, |(index, _)| index as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_that_is_too_large_is_refused_before_it_is_made() {
        // The sheet of twelve at the largest height and density, one that cannot
        // even be counted, and frames that are only too many together.
        for (width, height, count) in [
            (134_400, 312_162, 1),
            (usize::MAX, 2, 1),
            (1 << 20, 1 << 20, usize::MAX),
            (4096, 4096, 17),
        ] {
            let error = check_room(width, height, count).unwrap_err().to_string();
            assert!(
                error.contains(&format!("{width} x {height} pixels")),
                "{error}"
            );
            assert!(error.contains("--height"), "{error}");
        }
        assert!(Canvas::new(134_400, 312_162, WHITE).is_err());
        assert_eq!(check_room(4096, 4096, 16).unwrap(), 4096 * 4096 * 4);
        assert_eq!(Canvas::new(3, 2, DARK).unwrap().pixels, DARK.repeat(6));
    }
}
