//! How a material is worked: hammered, planed, plaited, quilted, etched. Each of these is a small drawing that goes on
//! for ever, a step or two lighter here and darker there; the light underneath (`paint.rs`) stays where it was put.
//! None of them needs more than the six colours there are.

use crate::dice::{at, Dice};
use crate::paint::{Facing, Lit, Mat};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Weave {
    /// As it came from the hammer or the mould: patches, and nothing else.
    Plain,
    /// Squares, light and dark by turns: cut chequering on a grip.
    Check,
    /// Upright ribs, light and dark by turns.
    Ribs,
    /// Long streaks along the piece: planed wood.
    Grain,
    /// Large patches of quite different steps, squared off.
    Camo,
    /// Dark, with bright veins running through it.
    Vein,
    /// Slanting turns: tape, bandage, silk.
    Wrap,
    /// Eaten away: pits, and what has come up out of them.
    Rot,
    /// Smooth, with a slanting glint: glass, lacquer, polish.
    Glass,
    /// Grooves along the piece.
    Flute,
    /// Scales, one row over the next.
    Scale,
    /// Sheet in lengths, seam after seam, a rivet in every corner.
    Plate,
    /// Quilted: hide over horsehair.
    Hide,
    /// Folded and etched: one wave under the other.
    Damask,
    /// Struck stone: flat chips, each with a light edge and a dark one.
    Stone,
    /// Honeycomb.
    Hex,
    /// Punched full of holes.
    Mesh,
    /// Pale grains in even rows: ray skin, stippling.
    Pebble,
    /// Laid rope.
    Rope,
    /// Rubbed one way: faint lines along the piece.
    Brush,
    /// Herringbone.
    Twill,
}
impl Weave {
    pub const ALL: &'static [Weave] = &[
        Weave::Plain, Weave::Check, Weave::Ribs, Weave::Grain, Weave::Camo, Weave::Vein, Weave::Wrap, Weave::Rot, Weave::Glass, Weave::Flute, Weave::Scale,
        Weave::Plate, Weave::Hide, Weave::Damask, Weave::Stone, Weave::Hex, Weave::Mesh, Weave::Pebble, Weave::Rope, Weave::Brush, Weave::Twill,
    ];
}

/// Which step of the ramp every square of a face is on.
pub fn woven(m: &Mat, l: &Lit, w: i32, h: i32, seed: u64) -> Vec<i8> {
    let i = |u: i32, v: i32| (v * w + u) as usize;
    // the light, and `much` of the hand that put it there: never more than a step off
    let calm = |u: i32, v: i32, much: f32| {
        let (p, s) = (l.plan[i(u, v)], l.stray[i(u, v)]);
        let a = p.round();
        (p + s * m.grain * much).round().clamp(a - 1.0, a + 1.0) as i32
    };
    let from = (seed % 5) as i32;
    let below = (l.way == Facing::Lower) as i32;
    let mut k = vec![0i32; (w * h) as usize];
    let mut each = |f: &dyn Fn(i32, i32) -> i32| for v in 0..h { for u in 0..w { k[i(u, v)] = f(u, v) } };
    // on something as thin as a wire there is no room for a drawing
    let room = w > 2 && h > 1;
    match m.weave {
        Weave::Check if w * h > 2 => each(&|u, v| calm(u, v, 0.35) + if (u + v + from) & 1 == 0 { 1 } else { -1 }),
        Weave::Ribs if w > 2 => {
            let three = w > 11 && w & 1 == 0;
            each(&|u, v| calm(u, v, 0.3) + if three { [1, 0, -2][(u % 3) as usize] } else { [-1, 1][(u & 1) as usize] });
        }
        Weave::Grain if room => each(&|u, v| {
            // every row is a board of its own: as light as it is, in runs of three to seven squares
            let long = 3.0 + 4.0 * at(v, 9, seed);
            let run = at((u as f32 / long + at(v, 7, seed) * 9.0).floor() as i32, v, seed ^ 3);
            let lane = [0, -1, 0, 1, 0, -1][((v + from) % 6) as usize];
            calm(u, v, 0.0) + if run < 0.24 { -1 } else if run > 0.80 { 1 } else if lane != 0 && run > 0.4 { lane } else { 0 }
        }),
        Weave::Camo if room => each(&|u, v| {
            let row = v.div_euclid(2);
            let slip = (at(row, 21, seed) * 7.0) as i32 + (v & 1) * (at(row, 22, seed) * 2.0) as i32;
            let big = at((u + slip).div_euclid(3), row, seed ^ 17);
            let tone = if big < 0.26 { 0 } else if big < 0.52 { 2 } else if big < 0.80 { 3 } else { 5 };
            tone + if l.plan[i(u, v)] < 1.4 { -1 } else if l.plan[i(u, v)] > 3.7 { 1 } else { 0 }
        }),
        Weave::Vein if room => {
            each(&|u, v| (calm(u, v, 0.4) - 1).min(2));
            // a few of them, each on its way from one end to somewhere
            let mut d = Dice::new(seed ^ 0x7E1);
            for _ in 0..1 + w * h / 34 {
                let (mut u, mut v) = (d.int(0, w - 1), d.int(0, h - 1));
                for n in 0..(w * 2 / 3).max(4) {
                    k[i(u, v)] = if n % 4 == 0 { 5 } else { 4 };
                    if d.chance(0.36) { v = (v + if d.chance(0.5) { 1 } else { -1 }).clamp(0, h - 1) } else { u += 1 }
                    if u >= w {
                        break;
                    }
                }
            }
        }
        // turn beside turn, three squares to each: its lit side, its body, and the dark where the next one begins. They lean, but
        // no more than one square on the whole of a face, or it is not cord any more but a chessboard. And every face begins with
        // the same one, for what goes round a thing has to meet itself on the way
        Weave::Wrap if w > 2 => each(&|u, v| calm(u, v, 0.0) + [1, 0, -1][(u + v * 2 / h + below * 2).rem_euclid(3) as usize]),
        Weave::Rope if w > 2 => each(&|u, v| calm(u, v, 0.0) + [1, 0, -2][(u + v + below * h).rem_euclid(3) as usize]),
        Weave::Rot if room => each(&|u, v| {
            // it starts at the edges and at the foot, and what is eaten is eaten in patches
            let rim = (u.min(w - 1 - u)).min(v + 1).min(h - 1 - v);
            let q = at((u + (at(v, 5, seed) * 3.0) as i32).div_euclid(2), v, seed ^ 19);
            calm(u, v, 0.4) + if q < if rim == 0 { 0.46 } else { 0.16 } { -1 } else if q > 0.86 { 1 } else { 0 }
        }),
        Weave::Glass => {
            each(&|u, v| calm(u, v, 0.0));
            if w > 3 && h > 2 {
                // one glint, leaning, and the bright square it begins with
                let a = w / 4 + from % 2;
                for v in 0..h - 1 {
                    for x in 0..1 + (w > 7) as i32 {
                        let u = a + (h - 2 - v) / 2 + x;
                        if u < w {
                            k[i(u, v)] += 1;
                        }
                    }
                }
                let u = (a + (h - 2) / 2).min(w - 1);
                k[i(u, (h > 4) as i32)] = 5;
                // and what light has gone through it lies along the foot
                (1..w - 1).for_each(|u| k[i(u, h - 1)] += 1);
            }
        }
        Weave::Flute if h > 2 => each(&|u, v| calm(u, v, 0.2) + if h > 5 { [1, 0, -2][(v % 3) as usize] } else { [1, -1][(v & 1) as usize] }),
        Weave::Scale if room => each(&|u, v| {
            let row = v / 2;
            let x = (u + (row & 1) * 2 + from) % 4;
            // the light on the back of each, the dark under its lip
            calm(u, v, 0.0) + if v & 1 == 0 { [-1, 1, 1, -1][x as usize] } else { [-2, 0, 0, -2][x as usize] }
        }),
        Weave::Plate if w > 5 && h > 3 => {
            let long = 6 + (seed >> 8 & 3) as i32;
            let long = w / (w / long).max(1);
            each(&|u, v| {
                let (x, rim) = (u % long, v == 1 || v == h - 2);
                let last = u / long * long + long > w;
                calm(u, v, 0.4) + if x == 0 && u > 0 && !last { -2 } else if rim && (x == 1 || x == long - 1) { 2 } else { 0 }
            });
        }
        Weave::Hide if room => each(&|u, v| {
            // cushions, three squares by three, each row half a cushion on
            let row = v / 3;
            let x = (u + (row & 1) * 2 + from) % 4;
            let y = v % 3;
            calm(u, v, 0.0) + if y == 2 || x == 3 { -2 } else if y == 0 && x < 2 { 1 } else { 0 }
        }),
        Weave::Damask if room => each(&|u, v| {
            let wave = ((u as f32 * 0.50 + from as f32 * 1.3).sin() * 1.4).round() as i32;
            calm(u, v, 0.0) + [1, 0, -2][(v + wave).rem_euclid(3) as usize]
        }),
        Weave::Stone if room => {
            // every square belongs to the chip whose middle is nearest
            let chip = |u: i32, v: i32| {
                let mut best = (f32::MAX, 0i64);
                for y in v / 3 - 1..=v / 3 + 1 {
                    for x in u.div_euclid(4) - 1..=u.div_euclid(4) + 1 {
                        let (a, b) = (x as f32 * 4.0 + at(x, y, seed ^ 5) * 4.0, y as f32 * 3.0 + at(x, y, seed ^ 6) * 3.0);
                        let q = (a - u as f32).powi(2) + ((b - v as f32) * 1.4).powi(2);
                        if q < best.0 {
                            best = (q, (x as i64) << 20 ^ y as i64);
                        }
                    }
                }
                best.1
            };
            each(&|u, v| {
                let own = chip(u, v);
                let tone = at(own as i32, (own >> 20) as i32, seed ^ 7);
                let edge = if chip(u, v - 1) != own && v > 0 || chip(u - 1, v) != own && u > 0 { 1 } else if chip(u, v + 1) != own && v < h - 1 { -1 } else { 0 };
                calm(u, v, 0.0) + if tone < 0.3 { -1 } else if tone > 0.8 { 1 } else { 0 } + edge
            });
        }
        Weave::Hex if w > 4 && h > 3 => each(&|u, v| {
            const COMB: [&[u8; 6]; 4] = [b"##....", b"..#..#", b"...##.", b"..#..#"];
            calm(u, v, 0.0) + if COMB[((v + from) % 4) as usize][((u + from) % 6) as usize] == b'#' { -2 } else { 0 }
        }),
        Weave::Mesh if room => each(&|u, v| if u & 1 == 1 && v & 1 == 1 && u < w - 1 && (v < h - 1 || h < 3) { 0 } else { calm(u, v, 0.0) + 1 }),
        Weave::Pebble if room => each(&|u, v| calm(u, v, 0.0) + if (u + (v & 1) + from) % 2 == 0 { 1 } else { -1 }),
        Weave::Brush if room => each(&|u, v| {
            let run = at((u as f32 / 6.0 + at(v, 7, seed) * 9.0).floor() as i32, v, seed ^ 3);
            calm(u, v, 0.0) + if run < 0.30 { -1 } else if run > 0.78 { 1 } else { 0 }
        }),
        Weave::Twill if room => each(&|u, v| {
            let lean = if (u.div_euclid(3)) & 1 == 0 { v } else { -v };
            calm(u, v, 0.0) + [1, 0, -2][(u + lean + from).rem_euclid(3) as usize]
        }),
        _ => each(&|u, v| calm(u, v, 1.0)),
    }
    k.iter().map(|k| (*k).clamp(0, 5) as i8).collect()
}
