//! What is on the Tailor's drawings: each of the things that somebody is made into here, from the side, as large as life; in white what the house brings, and in red what is theirs.

use crate::dice::Dice;
use crate::paint::Tile;

/// So many there are (`cradle::WARES`), and so wide and high is a sheet, metres.
pub const KINDS: usize = 23;
pub const WIDE: f32 = 1.16;
pub const HIGH: f32 = 1.94;

/// One stroke, in thirty-seconds of a metre from the upper left corner: a line, a ring, a box; a hand of theirs, their head.
#[derive(Clone, Copy)]
enum K {
    L(i32, i32, i32, i32),
    C(i32, i32, i32),
    B(i32, i32, i32, i32),
    /// (which way its fingers go: 1 down, -1 up)
    H(i32, i32, i32),
    F(i32, i32),
}
use K::*;

fn strokes(kind: usize) -> &'static [K] {
    match kind {
        // hound: it goes on her hands
        1 => &[B(8, 27, 26, 35), L(10, 35, 8, 44), L(8, 44, 11, 52), L(13, 35, 12, 44), L(12, 44, 15, 52), L(22, 35, 23, 48), L(26, 34, 28, 48), H(23, 49, 1), H(28, 49, 1), L(26, 28, 29, 24), F(31, 19), L(8, 28, 4, 24)],
        // burden: two baskets, and her hands are the clasps
        2 => &[B(7, 31, 27, 38), B(7, 20, 16, 30), B(18, 20, 27, 30), H(11, 23, 1), H(22, 23, 1), L(9, 38, 9, 53), L(13, 38, 13, 53), L(22, 38, 22, 53), L(26, 38, 26, 53), L(27, 32, 30, 28), F(32, 23)],
        // scout: an eye that flies
        3 => &[C(18, 28, 8), C(18, 28, 4), F(18, 28), L(3, 13, 15, 13), L(21, 13, 33, 13), L(9, 13, 13, 22), L(27, 13, 23, 22), L(12, 36, 9, 43), L(24, 36, 27, 43), H(9, 44, 1), H(27, 44, 1)],
        // orderly: two hands, a bag, wheels
        4 => &[F(18, 9), B(13, 16, 23, 34), L(18, 34, 18, 44), C(12, 50, 5), C(24, 50, 5), L(12, 45, 24, 45), L(13, 18, 6, 27), L(23, 18, 30, 27), H(6, 28, 1), H(30, 28, 1), L(16, 24, 20, 24), L(18, 22, 18, 26)],
        // post: it stands at a corner and points
        5 => &[F(18, 9), L(18, 15, 18, 58), L(17, 15, 17, 58), B(13, 56, 23, 59), L(18, 22, 7, 22), L(18, 28, 29, 28), H(5, 21, -1), H(31, 27, -1)],
        // shellback: her back
        6 => &[L(9, 12, 27, 12), L(9, 12, 7, 24), L(27, 12, 29, 24), L(7, 24, 12, 44), L(29, 24, 24, 44), L(12, 44, 24, 44), L(18, 12, 18, 44), L(10, 20, 26, 20), L(9, 27, 27, 27), L(11, 34, 25, 34), C(14, 24, 1), C(23, 31, 1)],
        // brolly
        7 => &[L(4, 24, 9, 14), L(9, 14, 18, 9), L(18, 9, 27, 14), L(27, 14, 32, 24), L(4, 24, 11, 22), L(11, 22, 18, 24), L(18, 24, 25, 22), L(25, 22, 32, 24), L(18, 5, 18, 48), H(18, 49, 1)],
        // hindsight: a helm, and at the back of it two eyes
        8 => &[C(18, 26, 12), L(7, 32, 29, 32), L(9, 32, 10, 40), L(27, 32, 26, 40), L(10, 40, 26, 40), F(18, 25)],
        // doorward: a door, and she is over it and at the bolt
        9 => &[B(6, 14, 30, 59), B(8, 17, 28, 57), F(18, 8), L(28, 34, 24, 34), H(24, 33, 1), L(18, 14, 18, 17), L(11, 24, 25, 24), L(11, 46, 25, 46)],
        // night watch: a little roof on two shoulders
        10 => &[L(5, 14, 18, 5), L(18, 5, 31, 14), L(5, 14, 31, 14), B(9, 14, 27, 44), F(18, 23), L(9, 30, 4, 34), L(27, 30, 32, 34), H(4, 35, 1), H(32, 35, 1), B(12, 34, 24, 42)],
        // journeyman: a bench with two more hands
        11 => &[B(3, 34, 33, 37), L(6, 37, 6, 57), L(30, 37, 30, 57), L(6, 50, 30, 50), L(10, 34, 11, 26), L(26, 34, 25, 26), H(12, 25, -1), H(24, 25, -1), F(18, 28)],
        // wireless
        12 => &[B(5, 24, 31, 46), B(7, 26, 29, 44), C(12, 32, 3), F(22, 34), L(9, 40, 15, 40), L(9, 42, 15, 42), L(18, 24, 24, 9)],
        // roadster: two wheels
        13 => &[C(9, 46, 8), C(28, 46, 8), L(9, 46, 16, 34), L(16, 34, 27, 32), L(16, 34, 18, 46), L(18, 46, 27, 32), L(9, 46, 18, 46), L(27, 32, 28, 46), L(27, 32, 26, 26), F(29, 20), H(23, 25, 1), L(13, 33, 19, 33)],
        // backbone: a whip
        14 => &[L(18, 8, 18, 20), L(18, 20, 24, 26), L(24, 26, 26, 34), L(26, 34, 20, 40), L(20, 40, 11, 42), L(11, 42, 8, 50), L(8, 50, 14, 56), L(14, 56, 26, 57), L(16, 11, 20, 11), L(16, 14, 20, 14), L(16, 17, 20, 17), L(22, 28, 27, 26), L(23, 34, 28, 34), L(18, 37, 21, 42), L(12, 40, 13, 45), H(18, 6, -1)],
        // sidearm: one holds it by the hand
        15 => &[B(8, 22, 28, 26), L(28, 23, 33, 23), L(12, 26, 10, 34), L(18, 26, 16, 34), H(13, 35, 1), C(20, 29, 2)],
        // longeye
        16 => &[L(18, 3, 18, 36), L(19, 3, 19, 36), B(15, 34, 22, 44), L(16, 44, 13, 58), L(21, 44, 22, 58), L(13, 58, 22, 58), F(26, 30), H(13, 32, -1)],
        // helve: a spade
        17 => &[L(18, 8, 18, 44), L(19, 8, 19, 44), B(12, 44, 25, 58), L(18, 58, 18, 60), H(18, 26, 1), L(14, 8, 23, 8)],
        // lantern: her hands round the light
        18 => &[C(18, 12, 4), L(18, 16, 18, 20), F(18, 28), L(10, 20, 26, 20), L(10, 40, 26, 40), H(10, 32, -1), H(26, 32, -1), L(12, 20, 11, 40), L(24, 20, 25, 40)],
        // lodestar
        19 => &[C(18, 30, 13), C(18, 30, 11), F(18, 30), L(18, 16, 18, 20), L(18, 40, 18, 44), L(4, 30, 8, 30), L(28, 30, 32, 30)],
        // valuer
        20 => &[C(18, 20, 9), C(18, 20, 7), F(18, 20), L(18, 29, 18, 50), L(17, 29, 17, 50), H(18, 51, 1)],
        // latchkey: one finger of hers
        21 => &[H(18, 16, 1), L(18, 22, 18, 48), L(19, 22, 19, 48), B(19, 40, 24, 43), B(19, 45, 23, 48), C(18, 10, 4)],
        // stitch: a hand that sews by itself
        22 => &[H(18, 24, 1), L(16, 14, 16, 22), L(21, 14, 21, 22), L(14, 14, 23, 14), L(22, 31, 30, 44), L(30, 44, 24, 50), L(24, 50, 12, 48), L(12, 48, 6, 53), L(6, 53, 14, 58), L(14, 58, 28, 57)],
        // stick
        23 => &[H(18, 10, 1), L(18, 16, 18, 58), L(19, 16, 19, 58), L(17, 59, 20, 59), L(17, 22, 20, 22)],
        _ => &[B(8, 12, 28, 50), L(8, 12, 28, 50), L(28, 12, 8, 50)],
    }
}
/// Where the hands are on such a drawing, from the middle of its upper edge, metres: that is what she points at.
pub fn hands_at(kind: u8) -> Vec<(f32, f32)> {
    let v: Vec<(f32, f32)> = strokes((kind.max(1) as usize).min(KINDS)).iter().filter_map(|k| match k { H(x, y, _) => Some((*x, *y)), F(x, y) => Some((*x, *y)), _ => None }).map(|(x, y)| (x as f32 / 32.0 - WIDE * 0.5, -(y as f32) / 32.0)).collect();
    if v.is_empty() { vec![(0.0, -0.8)] } else { v.into_iter().take(3).collect() }
}

fn line(t: &mut Tile, x0: i32, y0: i32, x1: i32, y1: i32, c: [u8; 4], back: bool) {
    let n = (x1 - x0).abs().max((y1 - y0).abs()).max(1);
    for i in 0..=n {
        let (x, y) = (x0 + ((x1 - x0) * i + n / 2) / n, y0 + ((y1 - y0) * i + n / 2) / n);
        t.put(if back { t.w - 1 - x } else { x }, y, c);
    }
}
/// The whole of it, on a tile as large as the sheet. (Its front is towards whoever it is about; from behind one sees it the other way round.)
pub fn draws(t: &mut Tile, d: &mut Dice, kind: usize, black: bool, back: bool) {
    let (white, red, thin) = if black { ([196, 190, 180, 255], [214, 44, 28, 255], [66, 62, 60, 255]) } else { ([222, 230, 238, 255], [236, 86, 62, 255], [58, 92, 142, 255]) };
    // (squares, as such paper has them; a frame; and a corner that says which it is)
    for x in 0..t.w { for y in 0..t.h { if x % 6 == 3 || y % 6 == 3 { t.put(x, y, thin); } } }
    for (a, b, c, e) in [(1, 1, t.w - 2, 1), (1, t.h - 2, t.w - 2, t.h - 2), (1, 1, 1, t.h - 2), (t.w - 2, 1, t.w - 2, t.h - 2)] { line(t, a, b, c, e, white, back); }
    for k in strokes(kind) {
        match *k {
            L(a, b, c, e) => line(t, a, b, c, e, white, back),
            B(a, b, c, e) => { line(t, a, b, c, b, white, back); line(t, a, e, c, e, white, back); line(t, a, b, a, e, white, back); line(t, c, b, c, e, white, back); }
            C(x, y, r) => { let n = (r * 7).max(6); for i in 0..n { let (s, c) = (i as f32 / n as f32 * std::f32::consts::TAU).sin_cos(); let (a, b) = (x + (s * r as f32).round() as i32, y + (c * r as f32).round() as i32); t.put(if back { t.w - 1 - a } else { a }, b, white); } }
            // (a palm and four fingers)
            H(x, y, way) => { let mut p = |a: i32, b: i32| { let q = if back { t.w - 1 - a } else { a }; t.put(q, b, red); }; for a in -1..=2 { for b in 0..3 { p(x + a, y + b * way); } } for a in [-1, 0, 1, 2] { p(x + a, y + 3 * way); p(x + a, y + 4 * way); } p(x - 2, y + way); p(x - 3, y + 2 * way); }
            // (a face: a square with two eyes, and hair)
            F(x, y) => { for a in -3..=3 { for b in -3..=3i32 { let edge = a == -3 || a == 3 || b == -3 || b == 3; let eye = (a == -1 || a == 1) && b == 0; let q = if back { t.w - 1 - (x + a) } else { x + a }; if edge || eye { t.put(q, y + b, red); } } } for a in -3..=3 { let q = if back { t.w - 1 - (x + a) } else { x + a }; t.put(q, y - 4, red); } }
        }
    }
    // (what she has written beside it; one cannot read it from here)
    let mut y = t.h - 9;
    while y < t.h - 3 { let w = d.int(5, 11); for x in 3..3 + w { if d.chance(0.8) { let q = if back { t.w - 1 - x } else { x }; t.put(q, y, white); } } y += 2; }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::station::cradle::WARES;

    /// There is a drawing for each of the things that are made there, no two are alike, and all of it is on the paper.
    #[test]
    fn every_ware_has_a_drawing_of_its_own() {
        assert_eq!(WARES.len(), KINDS);
        let (w, h) = ((WIDE * 32.0) as i32, (HIGH * 32.0) as i32);
        let mut all = vec![];
        for k in 1..=KINDS {
            let v = strokes(k);
            assert!(v.len() > 3, "{}", WARES[k - 1]);
            for q in v { let p: Vec<(i32, i32)> = match *q { L(a, b, c, d) | B(a, b, c, d) => vec![(a, b), (c, d)], C(x, y, r) => vec![(x - r, y - r), (x + r, y + r)], H(x, y, _) => vec![(x - 3, y - 4), (x + 2, y + 4)], F(x, y) => vec![(x - 3, y - 4), (x + 3, y + 3)] }; for (x, y) in p { assert!((0..w).contains(&x) && (0..h).contains(&y), "{}: {x} {y}", WARES[k - 1]); } }
            all.push(format!("{:?}", v.iter().map(|q| match *q { L(a, b, c, d) => (0, a, b, c, d), B(a, b, c, d) => (1, a, b, c, d), C(a, b, c) => (2, a, b, c, 0), H(a, b, c) => (3, a, b, c, 0), F(a, b) => (4, a, b, 0, 0) }).collect::<Vec<_>>()));
        }
        all.sort();
        all.dedup();
        assert_eq!(all.len(), KINDS);
    }
}
