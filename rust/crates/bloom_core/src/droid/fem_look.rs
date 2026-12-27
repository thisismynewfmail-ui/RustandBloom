//! Twenty faces: how each fembot looks when nobody has said anything to her yet, and the one thing on her face that nobody else
//! has. What the letters of the maps mean is in `fem_face`.

use super::fem_face::*;
use super::shell::written;
use super::visage::{self, Mask};
use crate::body::face::{FaceState, FACE};
use crate::color::{Canvas, Rgb};

/// So many marks on somebody's face, thrown about over a part of it.
#[allow(clippy::too_many_arguments)]
fn flecks(c: &mut Canvas, m: &Mask, n: i64, (x0, y0, w, h): (f32, f32, f32, f32), col: u32, k: f32, tag: i64) {
    for i in 0..n {
        c.over((x0 + w * m.h(i, tag)) as i32, (y0 + h * m.h(i, tag + 1)) as i32, Rgb::hex(col), k * (0.7 + 0.5 * m.h(i, tag + 2)));
    }
}
/// A smear of something, longer than it is high.
fn smear(c: &mut Canvas, m: &Mask, (x, y): (f32, f32), (w, h): (f32, f32), col: u32, k: f32, tag: i64) {
    for py in (y - h) as i32..=(y + h) as i32 {
        for px in (x - w) as i32..=(x + w) as i32 {
            let d = visage::oval(px as f32 + 0.5 - x - (py as f32 - y) * 0.6, py as f32 + 0.5 - y, w, h, 2.0);
            let n = m.h(px as i64 / 2, py as i64 * 3 + tag);
            if d < 1.0 && n > 0.18 + 0.4 * d {
                c.over(px, py, Rgb::hex(col), k * (1.0 - 0.4 * d));
            }
        }
    }
}
fn put(c: &mut Canvas, map: &[&str], x: i32, y: i32, ink: impl Fn(u8) -> Option<Rgb>) {
    for (j, r) in map.iter().enumerate() {
        for (i, v) in r.bytes().enumerate() {
            if let Some(q) = ink(v) { c.set(x + i as i32, y + j as i32, q) }
        }
    }
}

// ---------------------------------------------------------------- 1 .. 5

pub const VESPER: Looks = Looks {
    skin: 0xDDC0C2, bones: Bones { jaw: 0.95, chin: 0.88, cheek: 0.16, ..BONES }, hair: 0x2C1A28, over: 12.4, mouth: 41.6, lid: 0.74, smile: 0.10,
    eyes: Eyes {
        at: [10.7, 22.4, 8.0], up: [0.3, 3.0, 4.0, 4.2, 3.0], low: [0.5, 2.8, 3.4, 2.4, -2.0], ring: 0xE8962E, core: 0xFFF2C8, rim: 0x1F171F, shade: Some(0x63305A), wing: 3, lash: 2, under: true,
        map: &["  RRR  ", " RRmRR ", "RRmCmRR", "RmCCCmR", "RRmCmRR", " RRmRR ", "  RRR  "], ..EYES
    },
    brow: &[".......XXXX...", "....XXXX..XXx.", ".XXXX.......xx", "XXx..........."],
    lips: &["  UU.UU  ", " UUUUUUU ", "dUUUUUUUd", " LLLLLLL ", " llllhhl ", "  lllll  "], rouge: [0x5C1C40, 0x8A345E],
    lamps: &["  o  ", " ooo ", "ooOoo", " ooo ", "  o  "], flush: 0xD0587C, cheek: [18.0, 34.6],
    mark: |c, _, _, when| {
        // a spade, no larger than a tear, and where one would be
        if when == 1 {
            put(c, &["..X..", ".XXX.", "XXXXX", "XX.XX", "..X..", ".XXX."], 36, 29, |v| (v == b'X').then_some(Rgb::hex(0x2A1826)));
            c.over(29, 46, Rgb::hex(0x2A1826), 0.9);
        }
    },
    ..LOOKS
};

pub const HALCYON: Looks = Looks {
    skin: 0xEAD6C6, bones: Bones { chin: 0.94, cheek: 0.14, ..BONES }, hair: 0xA08260, over: 12.2, lid: 1.0, smile: 0.30, apart: 0.16,
    eyes: Eyes {
        at: [10.5, 22.0, 7.3], up: [0.4, 3.8, 4.8, 4.4, 1.6], low: [0.6, 3.0, 3.8, 3.0, -0.6], ring: 0x36BEB6, core: 0xF2FFFC, rim: 0x1E2A36, shade: Some(0x8CC2DE), wing: 1, lash: 3, under: true,
        map: &[" RRRRR ", "RmmmmmR", "RmRRRmR", "RmRCRmR", "RmRRRmR", "RmmmmmR", " RRRRR "], ..EYES
    },
    brow: &["...XXXXXXX....", "XXXX.....XXX..", "............xx"],
    lips: &[" UUU.UUU ", "UUUUUUUUU", "dLLLLLLLd", " llllhhl ", "  lllll  "], rouge: [0xA8383C, 0xC85A50],
    lamps: &["oooo", "oooo", "    ", "oooo", "oooo"], flush: 0xE08078, cheek: [18.6, 35.0],
    mark: |c, _, _, when| {
        // a line of white under each brow, as the manual says
        if when == 0 {
            for x in 0..7 {
                for s in [38 + x, 13 - x] { c.over(s, 14, Rgb::hex(0xFFFFFF), 0.55) }
            }
        }
    },
    ..LOOKS
};

pub const ROSALIND: Looks = Looks {
    skin: 0xE0CDBA, bones: Bones { jaw: 0.95, chin: 0.90, nose: 0.95, ..BONES }, hair: 0x6E3822, over: 11.2, mouth: 41.8, lid: 0.86, smile: -0.02,
    eyes: Eyes {
        at: [10.2, 22.8, 6.8], up: [0.4, 3.2, 3.9, 3.2, 0.8], low: [0.6, 2.8, 3.5, 3.0, 1.0], ring: 0xC04A5C, core: 0xFFE9D8, rim: 0x261C20, wing: 0, lash: 1, under: true,
        map: &[" RRRRR ", "RmmmmmR", "RmhhhmR", "RCCCCCR", "RmmmmmR", "RmmmmmR", " RRRRR "], ..EYES
    },
    brow: &["XX............", ".XXXXX........", "......XXXXX...", "...........XXx"],
    lips: &["  UU.UU  ", " UUUUUUU ", " LLLLLLL ", "  llhll  "], rouge: [0x7E2C3A, 0xA0505A],
    lamps: &[" oo ", "oooo", "oooo", " oo "], flush: 0xC86A64, cheek: [17.8, 35.0],
    mark: |c, m, _, when| {
        if when == 1 {
            // typed, stuck on, and forgotten about
            let (x0, y0) = (12, 2);
            for y in 0..9 {
                for x in 0..19 {
                    let edge = x == 0 || y == 0 || x == 18 || y == 8;
                    if (x, y) == (18, 0) || (x, y) == (0, 8) && m.age() > 1.0 { continue }
                    c.set(x0 + x, y0 + y, Rgb::hex(if edge { 0xC4B48E } else { 0xE9DFC4 }));
                    if written("POOL", x - 2, y - 2) { c.set(x0 + x, y0 + y, Rgb::hex(0x2A2632)) }
                }
            }
            // where she has pushed her hair back with the wrong hand
            smear(c, m, (39.0, 39.0), (5.0, 1.8), 0x23202E, 0.62, 3);
            smear(c, m, (22.0, 47.0), (2.6, 1.2), 0x23202E, 0.50, 5);
        }
    },
    ..LOOKS
};

pub const KESTREL: Looks = Looks {
    skin: 0xC6946C, bones: Bones { jaw: 1.02, nose: 1.12, cheek: 0.20, ..BONES }, hair: 0x7E381A, over: 9.4, lid: 0.96, smile: 0.18,
    eyes: Eyes {
        at: [10.6, 22.0, 7.4], up: [0.3, 2.9, 3.6, 3.3, 0.9], low: [0.6, 3.0, 3.8, 2.9, 0.0], ring: 0xEDBE34, core: 0xFFF8DC, rim: 0x27211F, wing: 0, lash: 0, under: false,
        map: &[" RRRRR ", "RRbbbRR", "RbhbbbR", "RbbCbbR", "RbbbbbR", "RRbbbRR", " RRRRR "], ..EYES
    },
    brow: &["XXXX.XXXXX....", "XXXXXXXX.XXX..", "..........xXX."],
    lips: &[" uuu.uuu ", "dLLLLLLLd", " lllllll ", "  vvvvv  "], rouge: [0x9A5A44, 0xB47660],
    lamps: &["ooooo ", "      ", " ooooo", "      ", "ooooo "], flush: 0xD0683C, cheek: [18.0, 35.0],
    mark: |c, m, _, when| {
        if when == 0 {
            // a falcon has them too: they keep the sun out of her eyes
            for y in 26..38 {
                let w = if y < 29 { 4 } else if y < 34 { 3 } else { 2 };
                for x in 0..w {
                    let o = 9 + (y - 26) / 4;
                    for px in [25 - o - x, 26 + o + x] { c.over(px, y, Rgb::hex(0x34333A), if y > 35 { 0.7 } else { 0.92 }) }
                }
            }
            flecks(c, m, 16, (6.0, 6.0, 40.0, 40.0), 0x6E5038, 0.40, 71);
        } else {
            // cloth tape, over something on the bridge of her nose
            for x in 0..11 {
                for y in 0..4 {
                    let (px, py) = (20 + x, 28 + y + (x > 7) as i32);
                    c.set(px, py, Rgb::hex(if y == 3 { 0xB8AE9A } else if (x + y) % 3 == 0 { 0xD2C8B4 } else { 0xDDD4C2 }));
                }
            }
        }
    },
    ..LOOKS
};

/// What runs across her forehead: whatever suits the moment, and otherwise the only thing anybody ever typed in.
fn ticker(m: &Mask, st: &FaceState) -> &'static str {
    if !m.on { "" } else if m.charge < 0.16 { "LAST DAY" } else if st.open > 0.12 { "-" } else if st.tears > 0.25 { "SOLD" } else if st.teeth > 0.45 { "ERR" } else if st.furrow[0] > 0.4 { "CLOSED" } else if st.smile > 0.5 { "NEW IN" } else if st.lid[0] < 0.1 { "Z Z Z" } else { "SALE" }
}
pub const MIRAGE: Looks = Looks {
    skin: 0xCFC8E2, bones: Bones { jaw: 0.90, chin: 0.80, cheek: 0.30, nose: 0.95, ..BONES }, hair: 0x4A3A86, over: 9.2, mouth: 42.0, lid: 0.94, smile: 0.06,
    eyes: Eyes {
        at: [10.9, 24.0, 8.2], up: [0.3, 3.6, 4.8, 4.8, 2.8], low: [0.5, 2.8, 3.5, 2.6, -1.4], ring: 0x2EC0C4, core: 0xF2EAFF, rim: 0x18142A, shade: Some(0x2E7E9A), wing: 3, lash: 3, under: true,
        map: &[" RRRRR ", "rrrrrrr", "RRCCCRR", "rrCCCrr", "RRCCCRR", "rrrrrrr", " RRRRR "], ..EYES
    },
    brow: &["..........XXXX", "....XXXXXXX...", "XXXXX........."],
    lips: &["  UUU.UUU  ", " UUUUUUUUU ", "dLLLLLLLLLd", " llhhhllll ", "  lllllll  "], rouge: [0x6E2E8E, 0xA05ABA],
    lamps: &["  oo", " ooo", "oooo", "ooo ", "oo  "], flush: 0xC060C8, cheek: [18.4, 35.0],
    mark: |c, m, st, when| {
        if when == 1 {
            for y in 0..11 {
                for x in 0..FACE {
                    let dot = (x + y) % 2 == 0;
                    c.set(x, y, Rgb::hex(if y == 0 || y == 10 { 0x0B0A10 } else if dot { 0x1C1820 } else { 0x141218 }));
                }
            }
            let s = ticker(m, st);
            let n = super::shell::long(s);
            let run = 0;
            for y in 0..5 {
                for x in 0..n {
                    if written(s, x, y) {
                        let px = 26 - n / 2 + x + run;
                        if (1..FACE - 1).contains(&px) { c.put(px, 3 + y, [0xFF, 0x86, 0x3A, crate::body::paint::GLOW]) }
                    }
                }
            }
        }
    },
    ..LOOKS
};

// ---------------------------------------------------------------- 6 .. 10

pub const SAFFRON: Looks = Looks {
    skin: 0xBE885A, bones: Bones { jaw: 1.04, wing: 1.30, cheek: 0.34, lips: 0.12, ..BONES }, hair: 0x1F1715, over: 10.6, lid: 1.0, smile: 0.38,
    eyes: Eyes {
        at: [10.4, 22.0, 7.6], up: [0.5, 3.8, 4.8, 4.0, 1.0], low: [0.6, 3.0, 3.9, 3.2, 0.2], ring: 0xF0862A, core: 0xFFE4A8, rim: 0x211611, shade: Some(0x7E4C2C), wing: 1, lash: 2, under: true,
        map: &["R  R  R", "  mRm  ", " mbbbm ", "RRbCbRR", " mbbbm ", "  mRm  ", "R  R  R"], ..EYES
    },
    brow: &["...XXXXXXXX...", ".XXXXXXXXXXXX.", "XXXX......XXXX"],
    lips: &["  UUU.UUU  ", " UUUUUUUUU ", "dLLLLLLLLLd", " lllllhhll ", "  lllllll  "], rouge: [0x8E3A2C, 0xAE5440],
    lamps: &[" ooo ", "ooooo", "ooooo", "ooooo", " ooo "], flush: 0xD8603A, cheek: [18.0, 35.0],
    mark: |c, m, _, when| {
        if when == 0 {
            smear(c, m, (38.0, 33.0), (6.0, 2.4), 0x1E1814, 0.55, 7);
            smear(c, m, (14.0, 7.0), (6.0, 2.0), 0x1E1814, 0.45, 9);
            smear(c, m, (30.0, 48.0), (3.4, 1.4), 0x1E1814, 0.45, 11);
        } else {
            c.set(21, 34, Rgb::hex(0xF0D080));
            c.set(21, 35, Rgb::hex(0xB08030));
        }
    },
    ..LOOKS
};

pub const JUNO: Looks = Looks {
    skin: 0x96694E, bones: Bones { brow: 1.02, jaw: 1.06, chin: 1.14, nose: 1.05, wing: 1.35, cheek: 0.20, lips: 0.10, ridge: 0.0 }, hair: 0x72706E, over: 11.0, mouth: 41.8, lid: 0.76, smile: 0.16,
    eyes: Eyes {
        at: [11.2, 23.0, 7.9], up: [0.4, 3.2, 3.9, 3.4, 0.6], low: [0.6, 2.7, 3.4, 2.8, 1.0], ring: 0x86DCB4, core: 0xF4FFF8, rim: 0x1D1715, shade: Some(0x704A38), wing: 0, lash: 0, under: true,
        map: &[" RRRRR ", "RRmCmRR", "RmmCmmR", "RCCCCCR", "RmmCmmR", "RRmCmRR", " RRRRR "], ..EYES
    },
    brow: &[".XXXXXXXXX....", "XXXXXXXXXXXX..", "...........xXX"],
    lips: &[" UUUU.UUUU ", "UUUUUUUUUUU", "dLLLLLLLLLd", " llllllhhl ", "  lllllll  "], rouge: [0x6E3A34, 0x925A4E],
    lamps: &[" oooo ", "oooooo", "oooooo", " oooo "], flush: 0xC46450, cheek: [18.6, 35.0],
    mark: |c, _, st, when| {
        if when == 1 {
            // she has been doing this for some time: what laughing leaves, and what the other thing does
            let ink = Rgb::hex(0x5E3E2E);
            for (x, y) in [(17, 37), (16, 38), (16, 39), (15, 40), (15, 41), (15, 42)] {
                for px in [x, 51 - x] { c.over(px, y, ink, 0.50 + 0.3 * st.smile.max(0.0)) }
            }
            for (x, y) in [(11, 29), (12, 30), (13, 30), (14, 30), (15, 30), (4, 22), (3, 24), (4, 26)] {
                for px in [x, 51 - x] { c.over(px, y, ink, 0.42) }
            }
        }
    },
    ..LOOKS
};

pub const ONYX: Looks = Looks {
    skin: 0x34333B, bones: Bones { chin: 0.94, cheek: 0.34, nose: 1.06, ..BONES }, hair: 0xA2A8B2, over: 11.8, lid: 0.97, smile: -0.08, line: Some(0x8A8F99),
    eyes: Eyes {
        at: [10.8, 22.0, 8.2], up: [0.3, 3.7, 4.6, 4.4, 2.8], low: [0.3, 3.1, 4.0, 2.8, -1.4], ring: 0xD4DAE4, core: 0xFFFFFF, rim: 0x0B0B0F, shade: Some(0x1B1A1F), wing: 3, lash: 0, under: false,
        map: &[" RRRRR ", "RR   RR", "R     R", "R  C  R", "R     R", "RR   RR", " RRRRR "], ..EYES
    },
    brow: &["......XXXXXXX.", "XXXXXXX......x"],
    lips: &["  UUU.UUU  ", " UUUUUUUUU ", "dLLLLLLLLLd", "  llllhll  "], rouge: [0x4A1420, 0x6A2434],
    lamps: &["ooooooo"], flush: 0x8A3040, cheek: [17.0, 35.0],
    seams: &[&[(3.0, 9.0), (3.0, 26.0), (4.0, 33.0), (7.0, 42.0), (13.5, 48.5)], &[(25.0, 0.0), (25.0, 9.0)]],
    mark: |c, _, st, when| {
        if when == 1 {
            // she is paid by the hour to weep, and it was spoiling the lacquer: so it has somewhere to run
            let (s, d) = (Rgb::hex(0xC9CFD8), Rgb::hex(0x15141A));
            for y in 26..50 {
                let o = 10 + ((y - 26) as f32 * -0.16 + if y > 40 { (y - 40) as f32 * 0.14 } else { 0.0 }) as i32;
                for (px, q) in [(25 - o, -1), (26 + o, 1)] {
                    c.set(px, y, if st.tears > 0.05 && y % 3 != 1 { Rgb::hex(0xA8F4EE) } else { s });
                    c.over(px + q, y, d, 0.75);
                }
            }
        }
    },
    ..LOOKS
};

pub const TALLOW: Looks = Looks {
    skin: 0xE0CC86, bones: Bones { jaw: 1.06, nose: 0.78, wing: 1.10, ..BONES }, hair: 0xA2642E, over: 10.4, lid: 0.92, smile: 0.0, askew: [0.7, 2.6], slip: [1.0, 1.0],
    eyes: Eyes {
        at: [10.4, 21.6, 7.0], up: [0.4, 3.2, 4.0, 3.4, 0.8], low: [0.6, 2.8, 3.6, 3.0, 0.6], ring: 0xD8A440, core: 0xFFF4C8, rim: 0x3C3024, wing: 0, lash: 1, under: true,
        map: &[" RRRRR ", "RrrrrrR", "RrCCrrR", "RrCCrrR", "RrrrrrR", "RrrrrrR", " RRRRR "], ..EYES
    },
    brow: &[".XXXXX.XX.....", "XX..XXXXX.XXx."],
    lips: &[" UUU.UUUU ", " UUUUUUUU ", "dLLLLLLLLd", "  llllll  "], rouge: [0xB65A4C, 0xCC7664],
    lamps: &["ooooo", "ooooo", "ooooo"], flush: 0xD87A5C, cheek: [17.0, 36.0],
    mark: |c, m, _, when| {
        if when == 0 {
            // it was still soft when they stood her up
            for i in 0..9i64 {
                let (x, y) = ((4.0 + 44.0 * m.h(i, 81)) as i32, (4.0 + 26.0 * m.h(i, 82)) as i32);
                let long = 6 + (16.0 * m.h(i, 83)) as i32;
                for j in 0..long {
                    c.over(x, y + j, Rgb::hex(0xA8883E), 0.34);
                    c.over(x + 1, y + j, Rgb::hex(0xFBEFC0), 0.30);
                }
                c.over(x, y + long, Rgb::hex(0xF6E6AE), 0.6);
                c.over(x + 1, y + long, Rgb::hex(0xA8883E), 0.5);
            }
        } else {
            // where the two halves of the mould did not meet
            for y in 0..FACE {
                let x = 27 + (y % 9 == 4) as i32;
                if !(32..37).contains(&y) && !(39..46).contains(&y) {
                    c.over(x, y, Rgb::hex(0xF4E6B2), 0.62);
                    c.over(x + 1, y, Rgb::hex(0x94743A), 0.52);
                }
            }
            for y in 0..5 {
                for x in 0..7 {
                    if written("12", x, y) { c.over(36 + x, 5 + y + x / 4, Rgb::hex(0x7A5A2C), 0.85) }
                }
            }
        }
    },
    ..LOOKS
};

pub const ISOLDE: Looks = Looks {
    skin: 0xE2D2BC, bones: Bones { jaw: 0.98, chin: 0.95, nose: 1.26, cheek: 0.24, lips: 0.14, ..BONES }, hair: 0x4C3022, over: 12.6, mouth: 42.0, lid: 0.58, smile: 0.04,
    eyes: Eyes {
        at: [11.0, 22.8, 8.5], up: [0.4, 3.6, 4.6, 4.2, 1.6], low: [0.6, 3.0, 3.8, 2.8, -0.4], ring: 0xD49C40, core: 0xFFEBB8, rim: 0x231B17, shade: Some(0x9A7440), wing: 2, lash: 3, under: true,
        map: &[" RRRRR ", "RRbCbRR", "RbbCbbR", "RbbCbbR", "RbbbbbR", "RRbbbRR", " RRRRR "], ..EYES
    },
    brow: &["....XXXXXXX...", "..XXXX...XXXX.", "XXXX........xx"],
    lips: &["  UUU.UUU  ", " UUUUUUUUU ", "dUUUUUUUUUd", " LLLLLLLLL ", " lllllhhll ", "  lllllll  "], rouge: [0x7A2428, 0xA84240],
    lamps: &[" ooo ", "ooooo", " ooo "], flush: 0xC4685A, cheek: [18.0, 35.4],
    mark: |c, _, st, when| {
        if when == 1 {
            // three slots under the lip: the low notes come out there
            for i in 0..3 {
                for x in 0..5 { c.over(24 + x - i / 2, 47 + i, Rgb::hex(0x3A2C22), if st.open > 0.1 { 0.9 } else { 0.0 }) }
            }
            c.over(37, 38, Rgb::hex(0x3A2420), 0.9);
        }
    },
    ..LOOKS
};

// ---------------------------------------------------------------- 11 .. 15

pub const PIXEL: Looks = Looks {
    skin: 0x34334A, bones: Bones { jaw: 0.98, chin: 0.92, cheek: 0.10, ..BONES }, hair: 0xD83A98, over: 9.6, mouth: 41.0, lid: 1.0, smile: 0.16, line: Some(0x24D8E0),
    eyes: Eyes {
        sight: Sight::Nine, at: [10.6, 22.0, 5.8], up: [5.2, 5.2, 5.2, 5.2, 5.2], low: [5.2, 5.2, 5.2, 5.2, 5.2], ring: 0x2AD8E4, core: 0xF4FFFF, rim: 0x0C0B14, shade: Some(0x23223A), wing: 0, lash: 0, under: false, map: RING,
    },
    brow: &["....XXXXXX", "....XXXXXX", "XXXX......", "XXXX......"],
    lips: &["UUUU..UUUU", "UUUU..UUUU", "LLLLLLLLLL", "..llllll..", "..llllhh.."], rouge: [0xC02E88, 0xE05AAC],
    lamps: &["oo..oo", "oo..oo", "..oo..", "..oo..", "oo..oo", "oo..oo"], flush: 0xF050A8, cheek: [18.6, 36.0],
    seams: &[&[(3.0, 10.0), (3.0, 34.0), (9.0, 34.0), (9.0, 48.0)]],
    mark: |c, _, _, when| {
        if when == 0 {
            // a gradient, the way it was done when there were sixteen colours
            for y in 30..FACE {
                for x in 0..FACE {
                    let bayer = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]][(y / 2 % 4) as usize][(x / 2 % 4) as usize];
                    if (y - 30) as f32 / 34.0 * 16.0 > bayer as f32 + 0.5 { c.over(x, y, Rgb::hex(0x5A2E72), 0.55) }
                }
            }
        }
    },
    ..LOOKS
};

pub const MARLOWE: Looks = Looks {
    skin: 0xCFAE92, bones: Bones { jaw: 1.04, chin: 1.06, nose: 1.20, cheek: 0.10, ..BONES }, hair: 0x4A3022, over: 10.0, mouth: 42.2, lid: 0.80, smile: -0.10,
    eyes: Eyes {
        sight: Sight::Lens, at: [10.8, 22.4, 7.2], up: [0.4, 3.0, 3.7, 3.2, 0.8], low: [0.6, 2.7, 3.4, 2.8, 0.6], ring: 0xC08C44, core: 0xFFF2D8, rim: 0x261E1A, wing: 0, lash: 0, under: true,
        map: &[" RRRRR ", "RRmmmRR", "RmhCmmR", "RmCCCmR", "RmmCmmR", "RRmmmRR", " RRRRR "], ..EYES
    },
    brow: &["XXXXXXXXXX....", "XXXXXXXXXXXXx.", "...........xX."],
    lips: &["  uuu.uuu  ", " UUUUUUUUU ", "dLLLLLLLLLd", "  lllllll  ", "   vvvvv   "], rouge: [0x8E5A4E, 0xA87666],
    lamps: &[" ooo ", "ooooo", " ooo "], flush: 0xB86A54, cheek: [18.0, 36.0],
    mark: |c, _, _, when| {
        if when == 1 {
            let ink = Rgb::hex(0x7A5C48);
            // not enough sleep, and a door that somebody opened from the other side
            for (x, y) in [(9, 28), (10, 29), (11, 29), (12, 29), (13, 29), (14, 29), (19, 38), (18, 39), (18, 40), (17, 41), (32, 38), (33, 39), (33, 40), (34, 41)] { c.over(x, y, ink, 0.55) }
            for i in 0..5 { c.over(9 + i / 2, 8 + i, Rgb::hex(0xEAD2BC), 0.85) }
        }
    },
    ..LOOKS
};

pub const CALYPSO: Looks = Looks {
    skin: 0xE2A88A, bones: Bones { chin: 0.95, nose: 0.96, cheek: 0.20, ..BONES }, hair: 0x35504E, over: 10.8, lid: 1.0, smile: 0.26,
    eyes: Eyes {
        at: [10.6, 22.0, 7.5], up: [0.4, 3.5, 4.4, 3.9, 1.4], low: [0.6, 3.0, 3.9, 3.0, -0.4], ring: 0x3EBE9E, core: 0xF4FFF4, rim: 0x1B2B36, shade: Some(0x62A89A), wing: 1, lash: 2, under: true,
        map: &[" RRRRR ", "RmmmmmR", "RmmCwmR", "RrrCCrR", "RRRRRRR", "RRRRRRR", " RRRRR "], ..EYES
    },
    brow: &["....XXXXXXX...", "XXXXXX...XXXx.", "............xx"],
    lips: &[" UUU.UUU ", "UUUUUUUUU", "dLLLLLLLd", " lllhhll ", "  lllll  "], rouge: [0xB24A42, 0xD8745F],
    lamps: &["  ooo", " oooo", "oooo ", "ooo  "], flush: 0xE06850, cheek: [18.2, 35.0],
    mark: |c, m, _, when| {
        if when == 0 {
            flecks(c, m, 22, (8.0, 28.0, 36.0, 10.0), 0x9C5C42, 0.60, 91);
        } else {
            // zinc, so that she does not blister
            for x in 0..18 {
                for y in 0..3 {
                    let edge = m.h(x as i64, 95 + y as i64) < if y == 1 { 0.0 } else { 0.30 };
                    if !edge { c.over(17 + x, 30 + y + (x < 3 || x > 14) as i32, Rgb::hex(0xF2F4EE), 0.88) }
                }
            }
        }
    },
    ..LOOKS
};

pub const DAHLIA: Looks = Looks {
    skin: 0xB07C58, bones: Bones { jaw: 0.95, chin: 0.86, nose: 0.96, wing: 1.15, lips: 0.12, cheek: 0.16, ..BONES }, hair: 0x3E1E1A, over: 11.0, lid: 0.86, smile: 0.14,
    eyes: Eyes {
        at: [10.4, 22.2, 7.6], up: [0.4, 3.6, 4.5, 4.0, 1.8], low: [0.6, 3.0, 3.8, 2.8, -0.8], ring: 0x98C24E, core: 0xFFF0B0, rim: 0x1B1915, shade: Some(0x74322F), wing: 2, lash: 2, under: true,
        map: &[" R R R ", "RrRRRrR", " RmCmR ", "RRCCCRR", " RmCmR ", "RrRRRrR", " R R R "], ..EYES
    },
    brow: &["...XXXXXXX....", ".XXX....XXXX..", "XXx.........x."],
    lips: &["  UU.UU  ", " UUUUUUU ", "dLLLLLLLd", "  lllhl  ", "   lll   "], rouge: [0x8A1E2C, 0xB83C46],
    lamps: &[" o o ", "ooooo", " ooo ", "  o  "], flush: 0xC8483E, cheek: [18.0, 35.0],
    mark: |c, m, _, when| {
        if when == 0 {
            // put there with four touches of a brush by the woman who did the pots
            for (dx, dy) in [(0, -2), (2, 0), (0, 2), (-2, 0)] {
                for (a, b) in [(0, 0), (1, 0), (0, 1), (1, 1)] { c.set(42 + dx + a, 34 + dy + b, Rgb::hex(0xF0E4C8)) }
            }
            for (a, b) in [(0, 0), (1, 0), (0, 1), (1, 1)] { c.set(42 + a, 34 + b, Rgb::hex(0xD8A030)) }
            for (x, y) in [(39, 38), (38, 39), (37, 39), (46, 37), (47, 38)] { c.set(x, y, Rgb::hex(0x4A7A44)) }
            smear(c, m, (13.0, 40.0), (4.6, 2.0), 0x4A3224, 0.62, 13);
            smear(c, m, (24.0, 6.0), (5.0, 1.8), 0x4A3224, 0.46, 15);
        }
    },
    ..LOOKS
};

/// What the heat has done to steel, from nothing (0) through straw and purple to blue (1).
pub fn temper(t: f32) -> Rgb {
    const T: [(f32, u32); 7] = [(0.0, 0xA7A39C), (0.22, 0xB6A680), (0.40, 0xC29A4A), (0.56, 0xA8683C), (0.70, 0x84466A), (0.84, 0x4E54A0), (1.0, 0x5E88B0)];
    let t = t.clamp(0.0, 1.0);
    let i = T.windows(2).position(|w| t <= w[1].0).unwrap_or(5);
    let ((a, p), (b, q)) = (T[i], T[i + 1]);
    Rgb::hex(p).mix(Rgb::hex(q), (t - a) / (b - a))
}
pub const EMBER: Looks = Looks {
    skin: 0xB4AFA6, bones: Bones { jaw: 1.06, chin: 1.04, nose: 1.04, wing: 1.10, cheek: 0.26, ..BONES }, hair: 0x2C201C, over: 10.2, lid: 0.92, smile: 0.32,
    eyes: Eyes {
        at: [10.6, 22.0, 7.4], up: [0.5, 3.6, 4.4, 3.8, 1.0], low: [0.6, 3.0, 3.9, 3.0, 0.2], ring: 0xFF7A28, core: 0xFFF0C4, rim: 0x191311, shade: Some(0x7A5038), wing: 0, lash: 0, under: true,
        map: &["RRRRRR ", "R    RR", "R RR  R", "R RCR R", "R  RR R", "RR    R", " RRRRRR"], ..EYES
    },
    // (what was left of them)
    brow: &["XX.XXX..X.....", "XXXX.XXXX.x..."],
    lips: &["  UUU.UUU  ", "UUUUUUUUUUU", "dLLLLLLLLLd", " lllhlvlll ", "  lllvlll  "], rouge: [0x74402F, 0x9A5E4C],
    lamps: &["o o o", " o o ", "o o o"], flush: 0xFF6A30, cheek: [18.0, 35.0],
    mark: |c, m, _, when| {
        if when == 0 {
            // hottest where it is thinnest: along the jaw and over the temples
            for y in 0..FACE {
                let e = edge(&EMBER.bones, y as f32 + 0.5).0 * 4.0;
                for x in 0..FACE {
                    let d = (e - (x as f32 + 0.5 - 26.0).abs()).min(51.0 - y as f32);
                    let n = crate::noise::tile_value(m.seed ^ 0xE3B, x as f32 / 7.0, y as f32 / 8.0, 64) - 0.5;
                    let t = 0.98 - d / 13.0 + n * 0.5;
                    if t > 0.08 { c.over(x, y, temper(t), 0.86) }
                }
            }
        } else {
            for (x, y) in [(6, 14), (6, 31), (17, 5)] {
                for px in [x, 51 - x] {
                    c.set(px, y, Rgb::hex(0xDCD8D0));
                    c.set(px, y + 1, Rgb::hex(0x4E4A48));
                }
            }
            smear(c, m, (36.0, 10.0), (5.0, 2.0), 0x1B1714, 0.5, 17);
        }
    },
    ..LOOKS
};

// ---------------------------------------------------------------- 16 .. 20

pub const SERAPH: Looks = Looks {
    skin: 0xD4AE58, bones: Bones { jaw: 0.95, chin: 0.90, nose: 1.10, cheek: 0.20, ..BONES }, hair: 0x7A5C28, over: 11.8, mouth: 42.0, lid: 0.62, smile: 0.05,
    eyes: Eyes {
        at: [10.7, 22.8, 8.0], up: [0.3, 3.2, 4.0, 3.6, 0.8], low: [0.5, 2.6, 3.3, 2.7, 0.8], ring: 0xFFC02E, core: 0xFFF4C8, rim: 0x2C2418, shade: Some(0xA88440), wing: 0, lash: 0, under: true,
        map: &[" RRRRR ", "RRrrrRR", "RrRRRrR", "RrRbRrR", "RrRRRrR", "RRrrrRR", " RRRRR "], ..EYES
    },
    brow: &["....XXXXXXXX..", "XXXXX.......XX"],
    lips: &["  UU.UU  ", " UUUUUUU ", "dLLLLLLLd", "  llhll  ", "   vvv   "], rouge: [0x96692A, 0xB88C42],
    lamps: &["  o  ", " ooo ", "  o  "], flush: 0xE08A40, cheek: [17.6, 35.0],
    mark: |c, m, _, when| {
        if when == 0 {
            // leaf by leaf; there is none left on the cheek that is kissed at festivals, nor where a verger wipes it afterwards
            for y in 0..FACE {
                for x in 0..FACE {
                    let (fx, fy) = (x as f32, y as f32);
                    let leaf = m.h(x as i64 / 9, y as i64 / 8);
                    if x % 9 == 0 || y % 8 == 0 { c.over(x, y, Rgb::hex(0xF6DA8A), 0.30) } else { c.over(x, y, Rgb::hex(0xA87E30), 0.16 * leaf) }
                    let n = crate::noise::tile_value(m.seed ^ 0x601D, fx / 7.5, fy / 6.5, 64) + 0.16 * m.h(x as i64 / 2, y as i64 + 400);
                    let worn = (1.0 - visage::oval(fx - 15.0, fy - 38.0, 13.0, 11.0, 2.0)).max(0.0) * 0.55 + (1.0 - visage::oval(fx - 34.0, fy - 6.0, 14.0, 8.0, 2.0)).max(0.0) * 0.40 + 0.03 * m.age();
                    if n < 0.18 + worn { c.set(x, y, Rgb::hex(0x86878E).scale(0.92 + 0.12 * leaf)) } else if n < 0.23 + worn { c.over(x, y, Rgb::hex(0xF8E4A4), 0.55) }
                }
            }
        } else {
            // green, from the corners of her eyes down
            for (x0, y0, long) in [(9, 27, 13), (12, 28, 8), (39, 28, 15), (43, 27, 7)] {
                for j in 0..long { c.over(x0 + (j > long / 2) as i32, y0 + j, Rgb::hex(0x4E9A86), 0.60 - 0.02 * j as f32) }
            }
        }
    },
    ..LOOKS
};

pub const COBALT: Looks = Looks {
    skin: 0xE0BE9E, bones: Bones { jaw: 1.02, nose: 0.90, cheek: 0.28, ..BONES }, hair: 0x26305A, over: 10.0, mouth: 41.2, lid: 0.97, smile: 0.18,
    eyes: Eyes {
        at: [10.4, 22.8, 7.2], up: [0.5, 3.6, 4.4, 3.8, 1.0], low: [0.6, 3.0, 3.9, 3.0, 0.2], ring: 0x4482EA, core: 0xF4F8FF, rim: 0x1B1F2E, wing: 0, lash: 1, under: true,
        map: &[" RRRRR ", "RRmmmRR", "RmCCwm ", "RmCCm  ", "RmmmmmR", "RRmmmRR", " RRRRR "], ..EYES
    },
    brow: &["XXXXXXXXXXX...", "XXXXXXXXXXXXx."],
    lips: &["  UU.UU  ", " UUUUUUU ", "dLLLLLLLd", "  lllhl  "], rouge: [0xA2483E, 0xC06E60],
    lamps: &[" oo ", "oooo", "oooo", " oo "], flush: 0xD8705C, cheek: [18.4, 35.4],
    mark: |c, _, _, when| {
        if when == 1 {
            // the same hole as in a ticket. She did it herself, to see
            for (dx, dy) in [(0, 0), (1, 0), (2, 0), (-1, 1), (0, 1), (1, 1), (2, 1), (3, 1), (-1, 2), (0, 2), (1, 2), (2, 2), (3, 2), (0, 3), (1, 3), (2, 3)] { c.set(40 + dx, 37 + dy, Rgb::hex(0x0E0C10)) }
            for (dx, dy) in [(0, 4), (1, 4), (2, 4), (3, 3), (4, 2)] { c.over(40 + dx, 37 + dy, Rgb::hex(0xFFF0DC), 0.6) }
        }
    },
    ..LOOKS
};

pub const NYX: Looks = Looks {
    skin: 0xBDB6C8, bones: Bones { jaw: 0.94, chin: 0.90, cheek: 0.20, ..BONES }, hair: 0x40344E, over: 10.8, mouth: 41.8, lid: 0.54, smile: -0.05,
    eyes: Eyes {
        at: [10.2, 23.2, 6.8], up: [0.3, 2.9, 3.6, 3.0, 0.4], low: [0.6, 2.7, 3.5, 2.9, 1.2], ring: 0x9068D0, core: 0xEEE4FF, rim: 0x201B28, shade: Some(0x74608A), wing: 0, lash: 0, under: true,
        map: &[" rrrrr ", "rmmmmmr", "RmCCwmR", "RmCCwmR", "RmmmmmR", "RRmmmRR", " RRRRR "], ..EYES
    },
    brow: &["XXXX..........", "...XXXXXXX....", "..........XXx."],
    lips: &["  uu.uu  ", " UUUUUUU ", "dLLLLLLLd", "  lllll  "], rouge: [0x7E5E74, 0xA080A0],
    lamps: &["oooo", "oooo"], flush: 0xA868B8, cheek: [17.8, 35.4],
    mark: |c, m, _, when| {
        if when == 1 {
            // four hours short, every day, for as long as anybody has had her
            for (x, y, k) in [(9, 28, 0.5f32), (10, 29, 0.6), (11, 30, 0.6), (12, 30, 0.7), (13, 30, 0.7), (14, 30, 0.7), (15, 30, 0.7), (16, 30, 0.6), (17, 29, 0.6), (18, 28, 0.5), (12, 31, 0.3), (13, 31, 0.35), (14, 31, 0.35), (15, 31, 0.3)] {
                for px in [x, 51 - x] { c.over(px, y, Rgb::hex(0x5E4A78), k) }
            }
            smear(c, m, (37.0, 42.0), (4.6, 1.5), 0x5A5866, 0.5, 19);
        }
    },
    ..LOOKS
};

pub const BRONWEN: Looks = Looks {
    skin: 0xEAC8A6, bones: Bones { brow: 1.02, jaw: 1.06, nose: 1.05, wing: 1.40, cheek: 0.34, ..BONES }, hair: 0x9E4C20, over: 11.2, mouth: 41.6, lid: 1.0, smile: 0.34,
    eyes: Eyes {
        at: [10.9, 22.0, 7.9], up: [0.5, 4.1, 5.1, 4.4, 1.4], low: [0.6, 3.2, 4.1, 3.2, -0.2], ring: 0xB06A2C, core: 0xFFF2DC, rim: 0x2C1E16, wing: 1, lash: 4, under: true,
        map: &[" RRRRRR ", "RRmmmmRR", "RmhhmmmR", "RmhCCwmR", "RmmCCwmR", "RmmwwmmR", "RRmmmmRR", " RRRRRR "], ..EYES
    },
    brow: &["..XXXXXXXXX...", "XXXXXXXXXXXXX.", "XX..........XX"],
    lips: &["  uuu.uuu  ", " UUUUUUUUU ", "dLLLLLLLLLd", " lllllhlll ", "  vvvvvvv  "], rouge: [0xB25C48, 0xD08468],
    lamps: &[" oooo ", "oooooo", "oooooo", "oooooo", " oooo "], flush: 0xE07A5C, cheek: [18.2, 35.0],
    mark: |c, m, _, when| {
        if when == 0 {
            // it goes over one eye, as it does on some of them
            for y in 0..FACE {
                for x in 0..FACE {
                    let d = visage::oval(x as f32 - 11.0, y as f32 - 14.0, 13.0, 15.0, 2.2) + 0.34 * (crate::noise::tile_value(m.seed ^ 0xC0, x as f32 / 5.0, y as f32 / 5.0, 64) - 0.5);
                    if d < 0.92 { c.over(x, y, Rgb::hex(0x9C6238), 0.92) } else if d < 0.99 { c.over(x, y, Rgb::hex(0x9C6238), 0.45) }
                }
            }
            flecks(c, m, 34, (8.0, 29.0, 36.0, 10.0), 0xA8643A, 0.66, 97);
        } else {
            for (x, y) in [(33, 48), (34, 48), (33, 47), (10, 44), (11, 45), (44, 40)] { c.over(x, y, Rgb::hex(0x5A4028), 0.85) }
        }
    },
    ..LOOKS
};

pub const SABLE: Looks = Looks {
    skin: 0xE8DAC4, bones: Bones { jaw: 0.92, chin: 0.84, cheek: 0.30, nose: 0.96, ..BONES }, hair: 0x301E16, over: 13.0, mouth: 42.0, lid: 0.68, smile: 0.03,
    eyes: Eyes {
        at: [10.9, 23.4, 8.2], up: [0.3, 3.3, 4.2, 4.0, 2.2], low: [0.4, 2.8, 3.5, 2.7, -0.4], ring: 0xB07C44, core: 0xFFF0D8, rim: 0x1F1713, shade: Some(0x5A4232), wing: 2, lash: 2, under: true,
        map: &[" RRRRR ", "RrrrrrR", "RrCrCrR", "RrrrrrR", "RrCrCrR", "RrrrrrR", " RRRRR "], ..EYES
    },
    brow: &["......XXXXX...", "...XXXx...XXx.", ".XXx.........x", "Xx............"],
    lips: &["  UU.UU  ", "  UUUUU  ", "  LLLLL  ", "   lhl   "], rouge: [0x6A1820, 0x962E36],
    lamps: &[" ooo ", "ooOoo", "oOOOo", "ooOoo", " ooo "], flush: 0xD0746A, cheek: [17.6, 34.8],
    mark: |c, _, _, when| {
        if when == 1 {
            // lashes, drawn on underneath: it was the fashion, that year
            for (x, y) in [(6, 29), (9, 30), (12, 31), (15, 31), (18, 30)] {
                for px in [x, 51 - x] {
                    c.over(px, y, Rgb::hex(0x2A1C16), 0.85);
                    c.over(if px < 26 { px - 1 } else { px + 1 }, y + 1, Rgb::hex(0x2A1C16), 0.6);
                }
            }
            // one curl of her hair, stuck down with sugar and water and then varnished over
            put(c, &["..XXXX.", ".X....X", "X..XX.X", "X.X..xX", "X.XX.X.", ".X..x..", "..XX..."], 35, 2, |v| match v { b'X' => Some(Rgb::hex(0x4A2E20)), b'x' => Some(Rgb::hex(0x7A5644)), _ => None });
            // it had come open at the jaw, and she had the thread
            for (x, y) in [(44i32, 34i32), (44, 37), (43, 40), (41, 43), (39, 45)] {
                for d in -1..=1 { c.set(x + d, y + d, Rgb::hex(0x9E2E34)) }
            }
        }
    },
    ..LOOKS
};
