//! Desktop pixels and source pixels usually correspond one-to-one. Above
//! the core's raster budget the desktop rectangle stays full size. Resample
//! the four premultiplied channels together, aligned at pixel centres.
use crate::interface::Picture;

fn taps(i: usize, source: usize, target: usize) -> (usize, usize, u32) {
    let u = ((2 * i + 1) * source * 128 / target).saturating_sub(128);
    let a = (u >> 8).min(source - 1);
    (a, (a + 1).min(source - 1), (u & 255) as u32)
}
fn mix(a: u8, b: u8, t: u32) -> u32 {
    (a as u32) * (256 - t) + (b as u32) * t
}

pub fn copy_picture(
    p: &Picture<'_>,
    width: usize,
    height: usize,
    out: &mut [u8],
) -> Result<(), &'static str> {
    let (w, h) = (p.width_px as usize, p.height_px as usize);
    let len = |x: usize, y: usize| x.checked_mul(y)?.checked_mul(4);
    if w == 0
        || h == 0
        || width == 0
        || height == 0
        || len(w, h) != Some(p.pixels.len())
        || len(width, height) != Some(out.len())
    {
        return Err("The chicken picture has invalid dimensions.");
    }
    if (width, height) == (w, h) {
        out.copy_from_slice(p.pixels);
        return Ok(());
    }
    let columns: Vec<_> = (0..width).map(|i| taps(i, w, width)).collect();
    let pixels = p.pixels.as_chunks::<4>().0;
    for (y, row) in out
        .as_chunks_mut::<4>()
        .0
        .chunks_exact_mut(width)
        .enumerate()
    {
        let (top, bottom, ty) = taps(y, h, height);
        let a = &pixels[top * w..][..w];
        let b = &pixels[bottom * w..][..w];
        for (dst, &(left, right, tx)) in row.iter_mut().zip(&columns) {
            for (ch, value) in dst.iter_mut().enumerate() {
                let upper = mix(a[left][ch], a[right][ch], tx);
                let lower = mix(b[left][ch], b[right][ch], tx);
                *value = ((upper * (256 - ty) + lower * ty + 32768) >> 16) as u8;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Engine;
    use crate::interface::*;
    use crate::model::{Bounds, screen};

    #[test]
    fn transparent_edges_stay_premultiplied() {
        let p = Picture {
            id: 1,
            x: -10.6,
            y: -1.2,
            w: 3.,
            h: 1.,
            width_px: 2,
            height_px: 1,
            pixels: &[0, 0, 0, 0, 40, 80, 200, 200],
            changed: true,
        };
        let mut out = [0; 12];
        copy_picture(&p, 3, 1, &mut out).unwrap();
        assert_eq!(out, [0, 0, 0, 0, 20, 40, 100, 100, 40, 80, 200, 200]);
        assert_eq!(
            Bounds::from(&p),
            Bounds {
                x: -11,
                y: -1,
                w: 3,
                h: 1
            }
        );
        assert!(copy_picture(&p, 4, 1, &mut out).is_err());
    }
    #[test]
    fn desktop_sizes_and_margins() {
        let mut checked = 0;
        let mut scaled = 0;
        for item in Engine::catalog() {
            for size in [Size::Small, Size::Medium, Size::Large] {
                for dpi in (96..=480).step_by(24) {
                    let mut sim = Engine::new(Config {
                        seed: 1,
                        pixel_order: PixelOrder::Bgra,
                    });
                    sim.set_chicken(item.id);
                    sim.set_size(size);
                    let left = checked % 2 == 0;
                    let pointer = if left {
                        Point {
                            x: -2048.,
                            y: 1500.,
                        }
                    } else {
                        Point {
                            x: 2048.,
                            y: -1500.,
                        }
                    };
                    let screens = [
                        screen(0, 0, 4096, 3000, 96),
                        screen(-4096, 0, 0, 3000, dpi),
                        screen(0, -3000, 4096, 0, dpi),
                    ];
                    let input = Input {
                        pointer,
                        dt: 1. / 60.,
                        screens: &screens,
                        ..Default::default()
                    };
                    sim.step(&input);
                    let p = sim.picture(0);
                    let bounds = Bounds::from(&p);
                    assert_eq!((bounds.x < 0, bounds.y < 0), (left, !left));
                    assert!(
                        (p.x - bounds.x as f32).abs() <= 0.5
                            && (p.y - bounds.y as f32).abs() <= 0.5
                    );
                    let (w, h) = (bounds.w as usize, bounds.h as usize);
                    assert!(w > 0 && h > 0);
                    let mut out = vec![0u8; w * h * 4];
                    copy_picture(&p, w, h, &mut out).unwrap();
                    if w != p.width_px as usize || h != p.height_px as usize {
                        scaled += 1;
                    }
                    let pixels = out.as_chunks::<4>().0;
                    assert!(pixels.iter().any(|p| p[3] == 255));
                    let edge = (0..w)
                        .flat_map(|x| [x, (h - 1) * w + x])
                        .chain((0..h).flat_map(|y| [y * w, y * w + w - 1]));
                    let border = edge.map(|i| pixels[i][3]).max().unwrap();
                    assert_eq!(border, 0, "{} {size:?}, {dpi} dpi, {bounds:?}", item.name);
                    checked += 1;
                }
            }
        }
        println!("Desktop margin checks: {checked} pictures, {scaled} rescaled");
        assert!(scaled > 0);
    }
}
