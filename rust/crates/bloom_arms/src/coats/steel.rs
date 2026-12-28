//! What is done to blades, whoever makes them. A finish is what a weapon is painted with; steel is not painted, as a rule. It is
//! ground, grooved, blued at the point, etched, left lying in the rain. So blades have a book of their own, and every
//! maker has opened it at other pages.
//!
//! All of it is drawn along the blade and not along a face of it: `Spot::edge`, `back` and `far` say how high above the edge
//! a square is, how far below the back, and how near the point. The ground edge itself (`Spot::thin`) is nearly always
//! left bright, for that is how one sees that it is one.

use super::*;
use crate::maker::Maker::{self, *};
use crate::paint::Facing;
use crate::skin::{one, LEAVE, ONE, TWO};

mats! {
    /// what steel turns first, over a fire
    STRAW_HEAT "steel gone the colour of straw" [0x66491F, 0x80602A, 0x9B7836, 0xB59146, 0xCCAA5F, 0xDFC280], fall(0.4), grain(0.4), sheen(0.7);
    /// and then
    PLUM_HEAT "steel gone the colour of plums" [0x35203A, 0x482D4E, 0x5D3B63, 0x734C78, 0x8A608D, 0xA279A3], fall(0.4), grain(0.4), sheen(0.7);
    /// and last, before it is grey again and good for nothing
    CORNFLOWER_HEAT "steel gone the colour of cornflowers" [0x172844, 0x20385D, 0x2C4B78, 0x3E6293, 0x5377A8, 0x6B8FBC], fall(0.4), grain(0.4), sheen(0.7);
    /// what is on a blade that has been left standing in a bucket
    PITS "pits" [0x3C2013, 0x502C1A, 0x663A22, 0x7C4A2B, 0x925B37, 0xA76F46], grain(0.7), sheen(0.05);
    /// the green that comes on copper, and on whatever has lain beside it
    GREEN_WATER "green water" [0x2C5249, 0x38665A, 0x477B6D, 0x599081, 0x6FA596, 0x8ABAAC], grain(0.7), sheen(0.1);
    HAZARD "what is painted on edges" [0x8E6118, 0xA5761D, 0xBB8A24, 0xCF9F31, 0xE0B446, 0xEDC865], fall(0.4), grain(0.4), sheen(0.25);
}

/// A page about blades.
pub struct Steel {
    pub name: &'static str,
    /// how often it is asked for, by anybody
    pub weight: f32,
    /// the least and the best grade it is found on
    pub grades: [u8; 2],
    /// and how often by these
    pub by: &'static [(Maker, f32)],
    pub skins: fn(&Look, &mut Dice) -> [Skin; 2],
}
/// How many blades of a hundred have one of them, by grade.
pub const LAID: [u8; 6] = [24, 42, 60, 78, 94, 0];

/// (the steel that runs back through the hilt is not the blade)
const FROM_THE_HILT_ON: u16 = skin::ALL & !(skin::slot(Slot::Frame) | skin::slot(Slot::Grip) | skin::slot(Slot::Stock));
fn bladed(s: Skin) -> Skin {
    s.over(BLADE).only(FROM_THE_HILT_ON)
}
fn alone(s: Skin) -> [Skin; 2] {
    [bladed(s), Skin::none()]
}
/// Something to draw with that can be seen on this blade: the first of them that is far enough from it.
fn seen(l: &Look, of: &[Mat]) -> Mat {
    of.iter().find(|m| m.apart(&l.blade) > 0.10).copied().unwrap_or(if l.blade.light() > 0.5 { BLACKING } else { SILVER })
}

pub const BOOK: &[Steel] = &[
    Steel { name: "grooved", weight: 1.5, grades: [0, 4], by: &[(Shirakawa, 1.0), (Eisenbart, 2.0)], skins: |_, d| alone(Skin::new(groove, EDGE, EDGE).at(d.range(0.55, 0.8))) },
    Steel { name: "with gold in the groove", weight: 0.4, grades: [2, 4], by: &[(Verrier, 1.6), (Sethar, 1.6), (Eisenbart, 1.6), (Hob, 0.8)], skins: |l, d| alone(Skin::new(groove, seen(l, &[l.trim, GOLD]), GOLD).lean(1.0).at(d.range(0.5, 0.85))) },
    Steel { name: "black flats", weight: 1.0, grades: [0, 4], by: &[(Union, 2.4), (Quietline, 2.6), (Cinderlock, 1.4), (Shirakawa, 0.5), (Visitor, 0.3), (Husbandry, 0.3)], skins: |l, _| { let m = seen(l, &[l.dark, l.metal]); alone(Skin::new(flats, m, m)) } },
    Steel { name: "in the colour of the rest", weight: 0.7, grades: [0, 4], by: &[(Raijin, 1.6), (Gutter, 1.4), (Hob, 0.9), (Nobody, 0.8), (Elder, 0.2), (Verrier, 0.4)], skins: |l, _| { let m = seen(l, &[l.accent, l.metal, l.trim]); alone(Skin::new(flats, m, m)) } },
    Steel { name: "the wave", weight: 0.4, grades: [1, 4], by: &[(Shirakawa, 5.0), (Elder, 0.8), (Gutter, 0.1)], skins: |_, d| alone(Skin::new(wave, SILVER, SILVER).size(d.range(1.0, 2.9).floor()).lean(d.range(0.55, 1.1))) },
    Steel { name: "blued at the point", weight: 0.8, grades: [1, 4], by: &[(Cinderlock, 2.0), (Verrier, 1.2), (Eisenbart, 1.0), (Gutter, 0.8), (Visitor, 0.2), (Husbandry, 0.1)], skins: |_, d| {
        let (a, b) = (bladed(Skin::new(heat, STRAW_HEAT, PLUM_HEAT)), bladed(Skin::new(heat, CORNFLOWER_HEAT, CORNFLOWER_HEAT)));
        let at = d.range(0.42, 0.62);
        [a.at(at).gap(0.13), b.at(at + 0.26).gap(1.0)]
    } },
    Steel { name: "blued all over", weight: 0.4, grades: [2, 4], by: &[(Verrier, 1.4), (Quietline, 0.8), (Tarnish, 0.2)], skins: |_, _| alone(Skin::new(flats, CORNFLOWER_HEAT.toned(0.75, 0.9), PLUM_HEAT)) },
    Steel { name: "dipped", weight: 0.4, grades: [0, 4], by: &[(Raijin, 1.4), (Gutter, 1.2), (Nobody, 0.9), (Hob, 0.6)], skins: |l, d| { let m = seen(l, &[l.accent, l.trim, l.metal]); alone(Skin::new(dipped, m, m).at(d.range(0.45, 0.75)).size(d.range(1.0, 3.0))) } },
    Steel { name: "mind the edge", weight: 0.2, grades: [0, 3], by: &[(Union, 1.4), (Raijin, 1.0), (Gutter, 1.2), (Cinderlock, 1.2), (Quietline, 0.4), (Verrier, 0.0), (Eisenbart, 0.0), (Elder, 0.0), (Sethar, 0.0)], skins: |_, d| alone(Skin::new(warned, HAZARD, BLACKING).size(2.0).gap(2.0).at(d.range(0.26, 0.45))) },
    Steel { name: "folded", weight: 0.6, grades: [2, 4], by: &[(Shirakawa, 1.6), (Sethar, 1.0), (Eisenbart, 1.0), (Hob, 1.0), (Raijin, 0.1), (Union, 0.1)], skins: |_, d| alone(Skin::new(folded, EDGE, EDGE).size(d.range(0.7, 1.7)).lean(d.range(0.25, 0.5))) },
    Steel { name: "hammered", weight: 0.4, grades: [0, 3], by: &[(Hob, 2.2), (Tarnish, 1.2), (Cinderlock, 1.0), (Nobody, 0.8), (Raijin, 0.0), (Quietline, 0.0)], skins: |_, _| alone(Skin::new(hammered, EDGE, EDGE)) },
    Steel { name: "psalms", weight: 0.0, grades: [2, 4], by: &[(Eisenbart, 2.6)], skins: |l, _| alone(Skin::new(signs, seen(l, &[l.trim, l.dark]), GOLD).rows(PSALMS).size(3.0).gap(1.0)) },
    Steel { name: "reeds and eyes", weight: 0.0, grades: [1, 4], by: &[(Sethar, 2.6)], skins: |l, _| alone(Skin::new(signs, seen(l, &[l.accent, l.trim, l.dark]), GOLD).rows(REEDS).size(3.0).gap(1.0)) },
    Steel { name: "what it says there", weight: 0.0, grades: [2, 4], by: &[(Elder, 3.0), (Visitor, 1.6)], skins: |l, _| alone(Skin::new(signs, l.glow, l.glow).rows(ELSEWHERE).size(3.0).gap(2.0)) },
    Steel { name: "a vine", weight: 0.2, grades: [2, 4], by: &[(Verrier, 2.4), (Hob, 1.2), (Wrackham, 0.4), (Raijin, 0.0), (Union, 0.0)], skins: |l, d| alone(Skin::new(vine, seen(l, &[l.trim, GOLD, l.dark]), GOLD).gap(*d.pick(&[6.0, 8.0]))) },
    Steel { name: "a light in it", weight: 0.1, grades: [3, 4], by: &[(Raijin, 3.0), (Visitor, 2.4), (Elder, 1.4), (Cinderlock, 1.2), (Quietline, 0.4)], skins: |l, d| alone(Skin::new(groove, l.glow, l.glow).lean(1.0).at(d.range(0.6, 0.92))) },
    Steel { name: "veined", weight: 0.0, grades: [1, 4], by: &[(Husbandry, 4.0), (Visitor, 1.6), (Elder, 1.0)], skins: |l, d| { let m = if l.accent.apart(&l.blade) > 0.12 { l.accent } else { l.glow }; alone(Skin::new(veins, m, l.glow).gap(d.range(9.0, 14.0))) } },
    Steel { name: "tiger", weight: 0.2, grades: [1, 4], by: &[(Raijin, 0.9), (Shirakawa, 0.6), (Gutter, 0.9), (Husbandry, 1.0), (Visitor, 0.8)], skins: |l, d| { let m = seen(l, &[l.dark, l.metal]); alone(Skin::new(claws, m, m).size(2.0).gap(d.range(2.0, 4.0).floor())) } },
    Steel { name: "pitted", weight: 0.9, grades: [0, 1], by: &[(Nobody, 2.6), (Gutter, 1.8), (Wrackham, 2.4), (Raijin, 0.1), (Quietline, 0.1), (Visitor, 0.0)], skins: |_, d| alone(Skin::new(pitted, PITS, PITS).at(d.range(0.16, 0.34))) },
    Steel { name: "taped at the root", weight: 0.2, grades: [0, 2], by: &[(Nobody, 1.2), (Gutter, 1.4), (Union, 0.4), (Verrier, 0.0), (Shirakawa, 0.0), (Elder, 0.0), (Eisenbart, 0.0)], skins: |l, d| alone(Skin::new(root, l.wrap, l.wrap).at(d.range(0.12, 0.24))) },
    Steel { name: "a row of waves", weight: 0.0, grades: [1, 4], by: &[(Wrackham, 3.0), (Shirakawa, 1.0)], skins: |l, _| alone(Skin::new(signs, seen(l, &[l.dark, l.trim]), l.trim).rows(WAVES).size(3.0).gap(0.0)) },
    Steel { name: "banded", weight: 0.2, grades: [1, 4], by: &[(Sethar, 2.6), (Tarnish, 0.8), (Verrier, 0.5), (Elder, 0.6)], skins: |l, d| alone(Skin::new(skin::regimental, seen(l, &[l.accent, l.dark]), seen(l, &[l.trim, GOLD])).size(3.0).gap(d.range(6.0, 10.0).floor()).at(d.f())) },
    Steel { name: "flames", weight: 0.1, grades: [1, 4], by: &[(Gutter, 2.0), (Cinderlock, 1.0), (Raijin, 0.6), (Sethar, 0.6)], skins: |l, d| alone(Skin::new(licked, seen(l, &[l.accent, HAZARD]), l.trim).at(d.range(0.5, 0.8))) },
    Steel { name: "rime", weight: 0.05, grades: [2, 4], by: &[(Wrackham, 0.8), (Elder, 1.0), (Shirakawa, 0.3)], skins: |_, _| alone(Skin::new(skin::frost, STARLIGHT_RIME, STARLIGHT_RIME).size(2.6)) },
    Steel { name: "chequered", weight: 0.05, grades: [1, 4], by: &[(Raijin, 1.4), (Gutter, 0.6), (Hob, 0.3)], skins: |l, d| { let m = seen(l, &[l.dark, l.accent]); alone(Skin::new(chessed, m, m).at(d.range(0.3, 0.6))) } },
    Steel { name: "counted", weight: 0.2, grades: [0, 3], by: &[(Nobody, 1.2), (Gutter, 1.0), (Union, 1.0), (Husbandry, 0.6), (Verrier, 0.0)], skins: |_, d| alone(Skin::new(counted, EDGE, EDGE).at(d.range(0.2, 0.6))) },
    Steel { name: "stars", weight: 0.1, grades: [2, 4], by: &[(Eisenbart, 1.0), (Visitor, 1.2), (Verrier, 1.0), (Raijin, 0.6), (Elder, 0.6)], skins: |l, d| alone(Skin::new(studded, seen(l, &[l.trim, GOLD]), l.glow).gap(d.range(4.0, 7.0).floor())) },
    Steel { name: "green water", weight: 0.1, grades: [0, 4], by: &[(Tarnish, 4.0), (Sethar, 0.6), (Wrackham, 1.2)], skins: |_, d| alone(Skin::new(run_down, GREEN_WATER, GREEN_WATER).size(d.range(2.0, 4.0))) },
    Steel { name: "mended with gold", weight: 0.1, grades: [3, 4], by: &[(Shirakawa, 1.6), (Hob, 0.4), (Tarnish, 1.0), (Verrier, 0.4)], skins: |l, d| alone(Skin::new(mended, seen(l, &[GOLD, l.trim]), GOLD).gap(d.range(9.0, 15.0).floor())) },
    Steel { name: "scaled", weight: 0.1, grades: [2, 4], by: &[(Wrackham, 1.2), (Husbandry, 0.8), (Sethar, 0.6), (Shirakawa, 0.4)], skins: |_, _| alone(Skin::new(scaled, EDGE, EDGE)) },
];

/// A page for this blade, if it is to have one.
pub fn page(m: Maker, grade: u8, d: &mut Dice) -> Option<&'static Steel> {
    if d.below(100) >= LAID[grade.min(5) as usize] as usize {
        return None;
    }
    let w: Vec<f32> = BOOK.iter().map(|p| if (p.grades[0]..=p.grades[1]).contains(&grade) { p.by.iter().find(|b| b.0 == m).map_or(p.weight, |b| b.1) } else { 0.0 }).collect();
    (w.iter().sum::<f32>() > 0.0).then(|| &BOOK[d.weighted(&w)])
}

/// Cold light on frozen steel.
const STARLIGHT_RIME: Mat = Mat::new([0x8A9FB0, 0x9DB1C0, 0xB1C3D0, 0xC5D5DF, 0xD9E6ED, 0xECF5F9]).sheen(0.5);

// (signs three squares high, one below the other)
const PSALMS: &[&str] = &["1.1", "11.", "1.1", "111", ".1.", ".1.", "11.", "1.1", "11.", ".11", "1..", "11.", "1.1", "1.1", ".1.", "111", "1..", "11."];
const REEDS: &[&str] = &["1.1", "1.1", "1.1", ".1.", "1#1", ".1.", "111", "..1", "..1", ".1.", "111", ".1.", "1..", "11.", "1.1", "111", "...", "111"];
const ELSEWHERE: &[&str] = &["11.", ".1.", ".11", "1.1", "...", ".1.", "111", "1.1", "...", ".1.", "1.1", ".1.", "1..", "1.1", "..1", "1.1", ".1.", "1.1"];
const WAVES: &[&str] = &[".11.", "1..1", "...."];

// ------------------------------------------------------------- how it is drawn

fn flank(q: &Spot) -> bool {
    matches!(q.way, Facing::Side)
}
/// How many squares high the blade is here, and which row runs down the middle of it.
fn middle(q: &Spot) -> (i32, i32) {
    let high = q.edge + q.back + 1;
    (high, (high - 1) / 2)
}
/// A groove down the middle as far as `at` of its length, dark above and light below; or, if `lean` is anything, filled.
fn groove(k: &Skin, q: &Spot) -> Ink {
    let (high, mid) = middle(q);
    if !flank(q) || q.thin || high < 3 || !(0.03..k.at).contains(&q.far) {
        return LEAVE;
    }
    match q.back - mid {
        0 if k.lean != 0.0 => ONE,
        0 => Ink(0, -2),
        1 if k.lean == 0.0 && high > 3 => Ink(0, 1),
        _ => LEAVE,
    }
}
/// All of it but the edge.
fn flats(_: &Skin, q: &Spot) -> Ink {
    one(!q.thin && (q.edge > 0 || !flank(q)))
}
/// The line that hardening leaves: light under it, dark over it, and the line itself the lightest. `size` is how high it goes.
fn wave(k: &Skin, q: &Spot) -> Ink {
    let (high, _) = middle(q);
    if !flank(q) || high < 3 {
        return LEAVE;
    }
    let s = q.s as f32 * k.lean;
    let line = 1 + ((s.sin() * 0.6 + (s * 0.37 + 1.0).sin() * 0.4 + 1.0) * 0.5 * k.size.min((high - 2) as f32) + 0.35) as i32;
    match q.edge - line { 0 => Ink(1, 1), i if i < 0 => Ink(0, 1), _ => Ink(0, -1) }
}
/// The colours steel goes through, one after another toward the point: the first from `at` on, the second `gap` further.
fn heat(k: &Skin, q: &Spot) -> Ink {
    // (in steps, and not all of them in one place)
    let x = q.far + ((q.t.rem_euclid(3) - 1) as f32) * 0.02;
    if x > k.at + k.gap { TWO } else { one(x > k.at) }
}
/// Into the pot up to there, and what has run off it since: `size` squares at the most.
fn dipped(k: &Skin, q: &Spot) -> Ink {
    let run = (q.luck(q.t, 11) * (k.size + 1.0)).floor() * 0.03;
    one(!q.thin && q.far > k.at - run)
}
/// Stripes on the slant over the first `at` of it.
fn warned(k: &Skin, q: &Spot) -> Ink {
    if q.thin || q.far > k.at { LEAVE } else if (q.s + q.t).rem_euclid((k.size + k.gap) as i32) < k.size as i32 { ONE } else { TWO }
}
/// Light and dark layers, as they come to the surface: lines like those of a map, two squares from one to the next.
fn folded(k: &Skin, q: &Spot) -> Ink {
    if q.thin {
        return LEAVE;
    }
    let s = q.s as f32;
    let f = q.t as f32 + ((s * k.lean).sin() + (s * k.lean * 0.43 + 2.0).sin()) * k.size;
    match f.rem_euclid(3.0) as i32 { 0 => Ink(0, 2), 1 => LEAVE, _ => Ink(0, -1) }
}
/// Where the hammer has been: every blow two squares wide, light on one side.
fn hammered(_: &Skin, q: &Spot) -> Ink {
    if q.thin {
        return LEAVE;
    }
    let x = q.s + q.t.div_euclid(2) * 2;
    match (x.rem_euclid(4), q.t.rem_euclid(2)) { (0, 1) => Ink(0, 1), (2, 0) => Ink(0, -1), _ => LEAVE }
}
/// Signs three squares high along the middle; where there is no room for them, short and long strokes.
fn signs(k: &Skin, q: &Spot) -> Ink {
    let (high, mid) = middle(q);
    if !flank(q) || q.thin || !(0.06..0.82).contains(&q.far) {
        return LEAVE;
    }
    let (h, w) = (k.size as i32, k.rows.iter().map(|r| r.len()).max().unwrap_or(1) as i32);
    let step = w + k.gap as i32;
    let n = q.s.div_euclid(step.max(1));
    if high < h + 2 {
        return one(high > 2 && q.back == mid && q.s.rem_euclid(4) < 1 + (q.luck(q.s.div_euclid(4), 5) * 2.4) as i32);
    }
    let y = q.back - mid + h / 2;
    if !(0..h).contains(&y) {
        return LEAVE;
    }
    let all = (k.rows.len() as i32 / h).max(1);
    let x = q.s.rem_euclid(step);
    // (on the left flank one reads from the point back)
    let x = if q.side < 0 { w - 1 - x } else { x };
    let sign = (q.luck(n, 71) * all as f32) as i32 % all;
    match k.rows[(sign * h + y) as usize].as_bytes().get(x.max(0) as usize).filter(|_| x >= 0) { Some(b'1') => ONE, Some(b'#') => TWO, _ => LEAVE }
}
/// A stalk that winds along the middle, with a leaf at every turn.
fn vine(k: &Skin, q: &Spot) -> Ink {
    let (high, mid) = middle(q);
    if !flank(q) || q.thin || high < 3 || q.far > 0.8 {
        return LEAVE;
    }
    let (n, y) = (k.gap as i32, q.back - mid);
    let x = q.s.rem_euclid(n);
    if high < 5 {
        // no room to wind
        return if y == 0 { if x == 0 { TWO } else { one(x < n - 2) } } else { LEAVE };
    }
    let bend = if x * 2 < n { -((x % (n / 2)) * 2 / (n / 2)).min(1) } else { ((x % (n / 2)) * 2 / (n / 2)).min(1) };
    if y == bend { ONE } else if y == -bend && bend != 0 && x % (n / 2) == n / 2 - 1 { TWO } else { LEAVE }
}
/// One vein along it that forks, and forks again.
fn veins(k: &Skin, q: &Spot) -> Ink {
    let (high, mid) = middle(q);
    if !flank(q) || high < 3 {
        return LEAVE;
    }
    let y = q.back - mid;
    let stem = ((q.s as f32 * 0.35).sin() * 0.8).round() as i32;
    let n = k.gap as i32;
    let (cell, x) = (q.s.div_euclid(n), q.s.rem_euclid(n));
    let up = if q.luck(cell, 3) < 0.5 { 1 } else { -1 };
    let from = 2 + (q.luck(cell, 4) * (n - 5) as f32) as i32;
    let branch = x >= from && x - from == (y - stem) * up && (y - stem) * up <= 3;
    if y == stem { if q.luck(q.s.div_euclid(3), 9) < 0.22 { TWO } else { ONE } } else { one(branch && (y - stem) * up > 0) }
}
/// Dark stripes down from the back, each to a point.
fn claws(k: &Skin, q: &Spot) -> Ink {
    let n = (k.size + k.gap) as i32;
    let (cell, x) = (q.s.div_euclid(n), q.s.rem_euclid(n));
    let (high, _) = middle(q);
    let long = (high as f32 * (0.5 + 0.4 * q.luck(cell, 3))).ceil() as i32;
    let down = if flank(q) { q.back } else { 0 };
    one(!q.thin && down < long && x < if down * 2 < long { k.size as i32 } else { 1 })
}
/// Rust, in patches that begin at the root and at the back; `at` is how much of it there is.
fn pitted(k: &Skin, q: &Spot) -> Ink {
    let patch = q.luck((q.s + q.t.rem_euclid(2)).div_euclid(3), q.t.div_euclid(2) + 40);
    let more = (1.0 - q.far) * 0.16 + if q.back == 0 { 0.12 } else { 0.0 };
    one(patch < k.at + more)
}
fn root(k: &Skin, q: &Spot) -> Ink {
    if q.far > k.at { LEAVE } else { Ink(1, if (q.s + q.t).rem_euclid(3) == 0 { -1 } else { 0 }) }
}
/// Fire that comes out of the hilt and licks along it.
fn licked(k: &Skin, q: &Spot) -> Ink {
    if q.thin {
        return LEAVE;
    }
    let tongue = k.at * [1.0, 0.45, 0.8, 0.35, 0.65][(q.t.rem_euclid(5)) as usize];
    if q.far < tongue - 0.06 { ONE } else if q.far < tongue { TWO } else { LEAVE }
}
/// Squares of two, over the first `at` of it.
fn chessed(k: &Skin, q: &Spot) -> Ink {
    one(!q.thin && q.far < k.at && (q.s.div_euclid(2) + q.t.div_euclid(2)) & 1 == 0)
}
/// Strokes, four and one across them: how often, or how many.
fn counted(k: &Skin, q: &Spot) -> Ink {
    let (high, _) = middle(q);
    let x = q.s - (k.at * 20.0) as i32;
    let far = q.far > 0.08 && q.far < 0.08 + 0.75 * k.at.max(0.3);
    if !flank(q) || q.thin || !far || high < 3 || !(1..=(high - 2).min(3)).contains(&q.back) {
        return LEAVE;
    }
    match x.rem_euclid(10) { 0 | 2 | 4 | 6 => Ink(0, -3), _ => LEAVE }
}
/// One bright square after another down the middle of it, and some of them shine.
fn studded(k: &Skin, q: &Spot) -> Ink {
    let (high, mid) = middle(q);
    let n = k.gap.max(3.0) as i32;
    if !flank(q) || q.thin || high < 3 {
        return LEAVE;
    }
    let (x, y) = (q.s.rem_euclid(n), q.back - mid);
    let large = high >= 5 && q.s.div_euclid(n) & 1 == 0;
    if x == 1 && y == 0 { if large { TWO } else { ONE } } else { one(large && ((x == 0 || x == 2) && y == 0 || x == 1 && y.abs() == 1)) }
}
/// Down from the back, as far as it got before it dried.
fn run_down(k: &Skin, q: &Spot) -> Ink {
    let long = if flank(q) { (q.luck(q.s.div_euclid(2), 17) * (k.size + 0.9)) as i32 } else { 9 };
    let down = if flank(q) { q.back } else { 0 };
    if down < long { ONE } else { one(q.far < 0.08) }
}
/// Broken across, and gold poured into the break.
fn mended(k: &Skin, q: &Spot) -> Ink {
    let n = k.gap.max(6.0) as i32;
    let cell = q.s.div_euclid(n);
    let x = q.s.rem_euclid(n) - 2 - (q.luck(cell, 3) * (n - 5) as f32) as i32;
    let lean = if q.luck(cell, 5) < 0.5 { 1 } else { -1 };
    one(x == lean * (q.t.rem_euclid(6) - 3).abs().min(2) + (q.luck(q.t, 7) < 0.3) as i32)
}
/// Row over row, each scale two squares wide with a dark foot.
fn scaled(_: &Skin, q: &Spot) -> Ink {
    if q.thin {
        return LEAVE;
    }
    let row = q.t.div_euclid(2);
    match ((q.s + (row & 1) * 2).rem_euclid(4), q.t.rem_euclid(2)) { (0, _) => Ink(0, -2), _ => LEAVE }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paint::Role;
    use crate::{Class, Piece};

    /// Each of them can be seen on a sword, says something else than the others, and leaves what is not a blade alone.
    #[test]
    fn every_page_shows_on_a_sword() {
        let mut seen: Vec<(Vec<crate::paint::Rgba>, &str)> = vec![];
        for p in BOOK {
            let piece = (0..400).map(|s| Piece::forge(Maker::Eisenbart, Class::Sword, 2, &mut Dice::new(s))).find(|p| p.build().tiles.iter().any(|t| t.mat.role == Role::Blade)).unwrap();
            let was = piece.build();
            let mut b = piece.build();
            let look = b.look;
            (p.skins)(&look, &mut Dice::new(5)).iter().for_each(|s| skin::lay(&mut b, s, &mut Dice::new(7)));
            let mut all = vec![];
            let mut other = 0;
            for (a, c) in was.tiles.iter().zip(&b.tiles) {
                if a.mat.role == Role::Blade { other += a.px.iter().zip(&c.px).filter(|(a, c)| a != c).count(); all.extend(c.px.iter().copied()) } else { assert_eq!(a.px, c.px, "{} is not only on the blade", p.name) }
            }
            assert!(other >= 6, "nobody would see \"{}\": {other} squares", p.name);
            if let Some(q) = seen.iter().find(|q| q.0 == all) {
                panic!("\"{}\" and \"{}\" are the same", p.name, q.1);
            }
            seen.push((all, p.name));
        }
    }
}
