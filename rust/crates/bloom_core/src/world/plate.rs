//! Plates: the brass-rimmed panels, wells, pills and chips the talk window is made of.
//!
//! Each is one rounded rectangle, worked out per pixel from how far it is to the edge: a
//! fill that runs from light above to dark below, a metal rim that catches the light at one
//! corner, and a shadow just inside it. To make a new sort, add a line to `KINDS`.

use crate::color::{Canvas, Rgb};

/// One sort of plate. Lengths are in units of the page, not pixels.
pub struct Kind {
    pub name: &'static str,
    /// corner radius; anything larger than half the height makes a pill
    pub round: f32,
    /// the fill, above, a third of the way down, and at the foot
    pub fill: [u32; 3],
    /// the rim where the light falls, and where it does not
    pub rim: [u32; 2],
    pub wide: f32,
    /// how much brighter the upper lip of it is, 0..1
    pub gloss: f32,
    /// a breath of colour in the far corner, and how much
    pub glow: (u32, f32),
    /// darkness gathered inside the edge, as in something sunk
    pub sunk: f32,
}
const fn k(name: &'static str, round: f32, fill: [u32; 3], rim: [u32; 2], wide: f32, gloss: f32, glow: (u32, f32), sunk: f32) -> Kind {
    Kind { name, round, fill, rim, wide, gloss, glow, sunk }
}

pub const KINDS: &[Kind] = &[
    k("window", 20.0, [0x4A402A, 0x24211A, 0x14120E], [0xFFF0CC, 0x8C7244], 2.3, 0.10, (0x15271F, 0.75), 0.0),
    k("log", 13.0, [0x231F16, 0x15130F, 0x0F0D09], [0x3A352A, 0x37332A], 1.0, 0.0, (0, 0.0), 0.35),
    k("line", 9.0, [0x080705, 0x0D0B09, 0x110F0B], [0xB4A38B, 0x6E5A36], 1.3, 0.0, (0, 0.0), 0.5),
    k("line_on", 9.0, [0x0B0A07, 0x100E0A, 0x14120D], [0xF0D08C, 0xB08A48], 1.6, 0.0, (0, 0.0), 0.5),
    k("note", 9.0, [0x18160F, 0x181610, 0x191610], [0x5C543F, 0x443A26], 1.0, 0.0, (0, 0.0), 0.1),
    k("pill", 40.0, [0x55503E, 0x35301F, 0x1C1910], [0xC8B47E, 0x86754C], 1.3, 0.30, (0, 0.0), 0.0),
    k("pill_hot", 40.0, [0x767055, 0x4A442D, 0x2B2718], [0xFFE9B0, 0xC4A55E], 1.5, 0.35, (0, 0.0), 0.0),
    k("pill_on", 40.0, [0x4E7048, 0x2F4F2C, 0x1C3219], [0xD8F0B8, 0x86A862], 1.4, 0.30, (0, 0.0), 0.0),
    k("pill_off", 40.0, [0x2A2821, 0x201E18, 0x181611], [0x544C3A, 0x3E382A], 1.1, 0.08, (0, 0.0), 0.0),
    k("red", 40.0, [0xA5523A, 0x7C3520, 0x5C2114], [0xE09A74, 0x8E4A30], 1.3, 0.28, (0, 0.0), 0.0),
    k("red_hot", 40.0, [0xCC6A4C, 0x9E472C, 0x78301E], [0xFFC09A, 0xBE6642], 1.5, 0.32, (0, 0.0), 0.0),
    k("green", 40.0, [0x83C577, 0x4E9A4A, 0x2D7432], [0xDDF7CA, 0x6FB465], 1.3, 0.30, (0, 0.0), 0.0),
    k("green_hot", 40.0, [0xA4E096, 0x66B760, 0x3C8C40], [0xF4FFE6, 0x90D684], 1.5, 0.34, (0, 0.0), 0.0),
    k("chip", 40.0, [0x24382C, 0x1F3026, 0x1A281F], [0x5A8268, 0x3E5E4B], 1.1, 0.12, (0, 0.0), 0.0),
    k("chip_hot", 40.0, [0x355244, 0x2C473A, 0x223A2F], [0x9ED8B8, 0x5E9478], 1.3, 0.16, (0, 0.0), 0.0),
    k("chip_warm", 40.0, [0x4A3420, 0x3C2A1A, 0x2E2014], [0xC08A54, 0x7E5836], 1.1, 0.12, (0, 0.0), 0.0),
    k("track", 40.0, [0x050302, 0x0D0A07, 0x1A1409], [0x8C836F, 0x4E4430], 1.0, 0.0, (0, 0.0), 0.3),
    k("round", 60.0, [0x4A4433, 0x2A261B, 0x16130D], [0xE8D8B0, 0x8C7850], 1.4, 0.25, (0, 0.0), 0.0),
];

fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    let t = t.clamp(0.0, 1.0);
    [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t)
}
fn of(h: u32) -> [f32; 3] {
    let c = Rgb::hex(h);
    [c.0 as f32, c.1 as f32, c.2 as f32]
}
fn soft(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A plate so many units wide and high, at so many pixels to the unit. It has a margin of
/// one unit all round, for the edge to fade into.
pub fn draw(kind: &str, w: f32, h: f32, px: f32) -> Canvas {
    let q = KINDS.iter().find(|k| k.name == kind).unwrap_or(&KINDS[0]);
    let (cw, ch) = (((w + 2.0) * px).round().max(1.0) as i32, ((h + 2.0) * px).round().max(1.0) as i32);
    let mut c = Canvas::new(cw, ch);
    let r = q.round.min(h * 0.5).min(w * 0.5);
    let [f0, f1, f2] = q.fill.map(of);
    let [r0, r1] = q.rim.map(of);
    let glow = of(q.glow.0);
    let one = 1.0 / px;
    for iy in 0..ch {
        for ix in 0..cw {
            let (x, y) = ((ix as f32 + 0.5) * one - 1.0, (iy as f32 + 0.5) * one - 1.0);
            // how far inside the edge
            let (dx, dy) = ((x - w * 0.5).abs() - (w * 0.5 - r), (y - h * 0.5).abs() - (h * 0.5 - r));
            let d = -(dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0) - r);
            // a dark line round the outside, half a unit of it
            let cover = ((d + 0.8) * px + 0.5).clamp(0.0, 1.0);
            if cover <= 0.0 {
                continue;
            }
            let (u, v) = (x / w, y / h);
            let mut col = if v < 0.36 { mix(f0, f1, soft(0.0, 0.36, v)) } else { mix(f1, f2, soft(0.36, 1.0, v)) };
            if q.glow.1 > 0.0 {
                col = mix(col, glow, q.glow.1 * soft(0.45, 1.0, u) * soft(0.35, 1.0, v));
            }
            if q.gloss > 0.0 {
                // light along the upper lip, brighter where it comes from
                let lip = 1.0 - soft(q.wide, q.wide + h.min(60.0) * 0.42, y);
                col = mix(col, [255.0; 3], q.gloss * 0.42 * lip * (1.0 - 0.45 * u));
            }
            if q.sunk > 0.0 {
                col = mix(col, [0.0; 3], q.sunk * (1.0 - soft(q.wide, q.wide + 9.0, d)) * if y < h * 0.5 { 1.0 } else { 0.35 });
            }
            // the rim, and the line of shadow it throws inward
            let shade = 1.0 - soft(q.wide, q.wide + 1.6, d);
            col = mix(col, [8.0, 6.0, 3.0], 0.55 * shade);
            let on = ((q.wide - d) * px + 0.5).clamp(0.0, 1.0) * ((d) * px + 0.5).clamp(0.0, 1.0);
            let lit = (1.0 - (u * 0.62 + v * 0.55)).clamp(0.0, 1.0);
            // brass is not one colour: a second, fainter gleam low on the right
            let gleam = 0.22 * (1.0 - ((u - 0.93).hypot((v - 0.72) * h / w.max(1.0) * 3.0) * 7.0).min(1.0));
            col = mix(col, mix(r1, r0, lit.powf(1.35) + gleam), on);
            let out = ((-d) * px + 0.5).clamp(0.0, 1.0);
            col = mix(col, [10.0, 7.0, 3.0], out);
            let a = cover * if out > 0.0 { 1.0 - 0.35 * out } else { 1.0 };
            c.put(ix, iy, [col[0] as u8, col[1] as u8, col[2] as u8, (a * 255.0) as u8]);
        }
    }
    c
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn plates_are_solid_and_round_at_the_corners() {
        for k in KINDS {
            let c = draw(k.name, 120.0, 30.0, 2.0);
            let at = |x: i32, y: i32| c.px[(y * c.w + x) as usize];
            assert!(at(c.w / 2, c.h / 2)[3] == 255, "{} has a hole in it", k.name);
            assert!(at(0, 0)[3] == 0 && at(c.w - 1, c.h - 1)[3] == 0, "{} has square corners", k.name);
        }
        let t = std::time::Instant::now();
        let c = draw("window", 1162.0, 288.0, 1.0);
        eprintln!("{}x{} in {:?}", c.w, c.h, t.elapsed());
        // light above, dark below, and a rim brighter than either
        let at = |x: i32, y: i32| c.px[(y * c.w + x) as usize].iter().take(3).map(|v| *v as i32).sum::<i32>();
        assert!(at(500, 14) > at(500, 250) && at(60, 2) > at(500, 14));
    }
}
