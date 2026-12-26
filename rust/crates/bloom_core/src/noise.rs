//! Coherent noise used by terrain, textures and hides.

use crate::rng::hash;

#[inline]
fn fade(t: f32) -> f32 {
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}
#[inline]
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
#[inline]
fn h2(seed: u32, x: i32, y: i32) -> u32 {
    let mut h = seed ^ (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    h ^ (h >> 15)
}
#[inline]
fn h3(seed: u32, x: i32, y: i32, z: i32) -> u32 {
    h2(seed ^ (z as u32).wrapping_mul(0xC2B2_AE3D).rotate_left(13), x, y)
}

#[inline]
fn g2(h: u32, x: f32, y: f32) -> f32 {
    // 8 evenly spaced gradients
    let (a, b) = match h & 7 {
        0 => (1.0, 0.0),
        1 => (-1.0, 0.0),
        2 => (0.0, 1.0),
        3 => (0.0, -1.0),
        4 => (0.7071, 0.7071),
        5 => (-0.7071, 0.7071),
        6 => (0.7071, -0.7071),
        _ => (-0.7071, -0.7071),
    };
    a * x + b * y
}
#[inline]
fn g3(h: u32, x: f32, y: f32, z: f32) -> f32 {
    let u = if h & 8 == 0 { x } else { y };
    let v = if h & 12 < 4 {
        y
    } else if h & 13 == 12 {
        x
    } else {
        z
    };
    (if h & 1 == 0 { u } else { -u }) + (if h & 2 == 0 { v } else { -v })
}

/// Gradient noise in roughly `[-1, 1]`.
pub fn perlin2(seed: u32, x: f32, y: f32) -> f32 {
    let (xi, yi) = (x.floor(), y.floor());
    let (xf, yf) = (x - xi, y - yi);
    let (xi, yi) = (xi as i32, yi as i32);
    let (u, v) = (fade(xf), fade(yf));
    let a = g2(h2(seed, xi, yi), xf, yf);
    let b = g2(h2(seed, xi + 1, yi), xf - 1.0, yf);
    let c = g2(h2(seed, xi, yi + 1), xf, yf - 1.0);
    let d = g2(h2(seed, xi + 1, yi + 1), xf - 1.0, yf - 1.0);
    lerp(lerp(a, b, u), lerp(c, d, u), v) * 1.45
}

pub fn perlin3(seed: u32, x: f32, y: f32, z: f32) -> f32 {
    let (xi, yi, zi) = (x.floor(), y.floor(), z.floor());
    let (xf, yf, zf) = (x - xi, y - yi, z - zi);
    let (xi, yi, zi) = (xi as i32, yi as i32, zi as i32);
    let (u, v, w) = (fade(xf), fade(yf), fade(zf));
    let c = |dx: i32, dy: i32, dz: i32| {
        g3(
            h3(seed, xi + dx, yi + dy, zi + dz) >> 7,
            xf - dx as f32,
            yf - dy as f32,
            zf - dz as f32,
        )
    };
    let x00 = lerp(c(0, 0, 0), c(1, 0, 0), u);
    let x10 = lerp(c(0, 1, 0), c(1, 1, 0), u);
    let x01 = lerp(c(0, 0, 1), c(1, 0, 1), u);
    let x11 = lerp(c(0, 1, 1), c(1, 1, 1), u);
    lerp(lerp(x00, x10, v), lerp(x01, x11, v), w)
}

pub fn fbm2(seed: u32, x: f32, y: f32, octaves: u32) -> f32 {
    let (mut a, mut f, mut s, mut n) = (0.5, 1.0, 0.0, 0.0);
    for i in 0..octaves {
        s += a * perlin2(seed.wrapping_add(i * 1013), x * f, y * f);
        n += a;
        a *= 0.5;
        f *= 2.03;
    }
    s / n
}

pub fn fbm3(seed: u32, x: f32, y: f32, z: f32, octaves: u32) -> f32 {
    let (mut a, mut f, mut s, mut n) = (0.5, 1.0, 0.0, 0.0);
    for i in 0..octaves {
        s += a * perlin3(seed.wrapping_add(i * 1013), x * f, y * f, z * f);
        n += a;
        a *= 0.5;
        f *= 2.03;
    }
    s / n
}

/// Sharp mountain ridges in `[0, 1]`.
pub fn ridged2(seed: u32, x: f32, y: f32, octaves: u32) -> f32 {
    let (mut a, mut f, mut s, mut n, mut prev) = (0.5, 1.0, 0.0, 0.0, 1.0f32);
    for i in 0..octaves {
        let r = 1.0 - perlin2(seed.wrapping_add(i * 7919), x * f, y * f).abs();
        let r = r * r;
        s += r * a * prev;
        n += a;
        prev = r;
        a *= 0.5;
        f *= 2.07;
    }
    s / n
}

/// Distance to the nearest jittered lattice point, plus that cell's hash.
pub fn worley2(seed: u32, x: f32, y: f32) -> (f32, f32, u32) {
    let (xi, yi) = (x.floor() as i32, y.floor() as i32);
    let (mut d1, mut d2, mut id) = (9.0f32, 9.0f32, 0u32);
    for dy in -1..=1 {
        for dx in -1..=1 {
            let h = h2(seed, xi + dx, yi + dy);
            let px = (xi + dx) as f32 + (h & 0xFFFF) as f32 / 65536.0;
            let py = (yi + dy) as f32 + (h >> 16) as f32 / 65536.0;
            let d = ((px - x).powi(2) + (py - y).powi(2)).sqrt();
            if d < d1 {
                d2 = d1;
                d1 = d;
                id = h;
            } else if d < d2 {
                d2 = d;
            }
        }
    }
    (d1, d2, id)
}

/// Value noise that wraps every `period` cells; the texture painter's staple.
pub fn tile_value(seed: u64, x: f32, y: f32, period: i32) -> f32 {
    let (xi, yi) = (x.floor() as i32, y.floor() as i32);
    let (u, v) = (fade(x - xi as f32), fade(y - yi as f32));
    let g = |a: i32, b: i32| {
        (hash(seed, &[a.rem_euclid(period) as i64, b.rem_euclid(period) as i64]) >> 48) as f32 / 65535.0
    };
    lerp(
        lerp(g(xi, yi), g(xi + 1, yi), u),
        lerp(g(xi, yi + 1), g(xi + 1, yi + 1), u),
        v,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounded() {
        for i in 0..5000 {
            let (x, y, z) = (i as f32 * 0.173, i as f32 * 0.071, i as f32 * 0.031);
            assert!(perlin2(1, x, y).abs() <= 1.2);
            assert!(perlin3(1, x, y, z).abs() <= 1.2);
            assert!((0.0..=1.01).contains(&ridged2(1, x, y, 4)));
        }
    }
    #[test]
    fn tiles() {
        for i in 0..64 {
            let y = i as f32 * 0.13;
            assert!((tile_value(5, 0.3, y, 8) - tile_value(5, 8.3, y, 8)).abs() < 1e-5);
        }
    }
}
