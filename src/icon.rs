//! The DELTA CLIP icons (assets/delta-clip*.svg), drawn as vectors so they
//! stay smooth at any size.

use alloc::vec::Vec;
use core::sync::atomic::{AtomicU32, Ordering};

/// The app icon's mark colour (0xRRGGBB).
pub static ACCENT: AtomicU32 = AtomicU32::new(0xceeb62);

const MARK: [(f32, f32); 18] = [(26.0, 47.0),(45.5, 47.0),(32.5, 23.0),(22.2, 41.5),(27.6, 43.2),(14.5, 47.8),(9.2, 35.0),(14.6, 37.2),(28.4, 11.8),(30.1, 9.9),(32.5, 9.2),(34.9, 9.9),(36.6, 11.8),(56.8, 49.2),(57.4, 52.0),(56.0, 54.5),(53.0, 55.6),(26.0, 55.6)];

fn in_mark(x: f32, y: f32) -> bool {
    let mut inside = false;
    let mut j = MARK.len() - 1;
    for i in 0..MARK.len() {
        let ((xi, yi), (xj, yj)) = (MARK[i], MARK[j]);
        if (yi > y) != (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi {
            inside = !inside;
        }
        j = i;
    }
    inside
}

/// Signed distance to the tile's rounded square, in the SVG's 512 space.
fn tile_distance(x: f32, y: f32) -> f32 {
    let q = |v: f32| ((v - 256.0).max(256.0 - v) - 136.0).max(0.0);
    let (dx, dy) = (q(x), q(y));
    let mut d = dx * dx + dy * dy;
    // Newton's square root: f32::sqrt isn't available without std.
    let mut r = 104.0;
    for _ in 0..6 {
        r = 0.5 * (r + d / r);
    }
    d = r - 104.0;
    d
}

/// Colour of one point of the artwork, or None where it is clear.
fn sample(x: f32, y: f32, tile: bool) -> Option<[u8; 3]> {
    if !tile {
        return in_mark((x - 48.0) / 6.5, (y - 48.0) / 6.5).then_some([0xf2, 0xf4, 0xf7]);
    }
    let d = tile_distance(x, y);
    if d > 2.0 {
        None
    } else if d > -2.0 {
        Some([0x2d, 0x32, 0x3d])
    } else if in_mark((x - 89.6) / 5.2, (y - 89.6) / 5.2) {
        {
        let [_, r, g, b] = ACCENT.load(Ordering::Relaxed).to_be_bytes();
        Some([r, g, b])
    }
    } else {
        Some([0x12, 0x13, 0x16])
    }
}

fn render(size: u32, tile: bool, opacity: f32) -> Vec<u8> {
    const N: u32 = 6;
    let step = 512.0 / (size * N) as f32;
    let mut out = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            let (mut sum, mut hits) = ([0u32; 3], 0u32);
            for sy in 0..N {
                for sx in 0..N {
                    let (u, v) = ((x * N + sx) as f32 + 0.5, (y * N + sy) as f32 + 0.5);
                    if let Some(c) = sample(u * step, v * step, tile) {
                        hits += 1;
                        for i in 0..3 {
                            sum[i] += c[i] as u32;
                        }
                    }
                }
            }
            let rgb = sum.map(|c| c.checked_div(hits).unwrap_or(0) as u8);
            let a = (hits * 255 / (N * N)) as f32 * opacity;
            out.extend_from_slice(&[rgb[0], rgb[1], rgb[2], a as u8]);
        }
    }
    out
}

/// The app icon.
pub fn tile(size: u32) -> Vec<u8> {
    render(size, true, 1.0)
}

/// The tray icon.
pub fn glyph(size: u32, _rgb: [u8; 3], opacity: f32) -> Vec<u8> {
    render(size, false, opacity)
}

/// The icon with a red dot in the corner, shown while recording.
pub fn glyph_recording(size: u32, rgb: [u8; 3]) -> Vec<u8> {
    let mut out = glyph(size, rgb, 1.0);
    let (centre, radius) = (size as i32 * 3 / 4, size as i32 / 4);
    for (i, px) in out.chunks_exact_mut(4).enumerate() {
        let (x, y) = ((i as u32 % size) as i32, (i as u32 / size) as i32);
        let (dx, dy) = (x - centre, y - centre);
        if dx * dx + dy * dy <= radius * radius {
            px.copy_from_slice(&[0xe8, 0x3b, 0x3b, 0xff]);
        }
    }
    out
}
