//! What is over it in Meridian: a nave with walls that let the light in, and terraces on either side of it, with four stoves on them like domes, two stacks, and her head over all of it.

use super::{worn, Pen};
use crate::civ::canvas::KEEP;
use crate::world::block::*;

/// So high are the walls of the nave, so high its ridge; and so high the terraces lie.
pub(super) const EAVES: i32 = 22;
pub(super) const RIDGE: i32 = 31;
pub(super) const TERRACE: i32 = 7;

pub(super) fn draw(p: &mut Pen) {
    p.side(true);
    p.fill([26, 66], [7, EAVES], [26, 90], AIR);
    for left in [true, false] { p.side(left); terrace(p); wall(p); stoves(p); }
    p.side(true);
    skin(p);
    gables(p);
    stacks(p);
}
/// How high the roof is so far from the side, in halves of a metre.
fn slope(a: i32) -> i32 {
    let t = a.min(91 - a) as f32 + 0.5 - 25.0;
    ((EAVES as f32 + t * (RIDGE - EAVES) as f32 / 21.0) * 2.0).round() as i32
}
fn terrace(p: &mut Pen) {
    let seed = p.seed;
    p.each([0, 25], [TERRACE, TERRACE + 1], [26, 91], |a, _, b| if a == 0 || b == 90 { IRON_WEEP } else if (b - 26) % 8 == 0 { RIVETED } else if worn(seed, a, 0, b, 0.7) { IRON_FOOT } else { CONCRETE_PANEL });
    // (over the alley one looks down through panes that nobody has washed)
    for k in 0..7 { p.fill([11, 13], [TERRACE, TERRACE + 1], [28 + 8 * k, 32 + 8 * k], PANES); }
    let (rail, out) = (p.q.rail, p.outward());
    for b in 26..91 { p.put(0, TERRACE + 1, b, st(rail, shape::PLATE + out)); }
}
/// Seven tall windows between buttresses, half of whose panes are blind.
fn wall(p: &mut Pen) {
    let (seed, hall) = (p.seed, p.q.hall);
    p.each([25, 26], [1, EAVES], [26, 90], |a, y, b| {
        let k = (b - 26).rem_euclid(8);
        if y < 8 { return AIR; }
        if k == 0 { return RIVETED; }
        if (10..19).contains(&y) && (2..6).contains(&k) && b < 82 { return if (y - 10) % 3 == 2 { STEEL_DARK } else if worn(seed, a * 7, y * 3, b * 5, 0.62) { PANES } else { GLASS_AMBER }; }
        if y % 7 == 0 { IRON_WEEP } else if worn(seed, a, y, b, 0.66) { BURNT_RUN } else { hall }
    });
    let bone = p.q.bone[1];
    for k in 0..8 { let b = 26 + 8 * k; for y in 8..EAVES { p.put(24, y, b, st(if y % 7 == 0 { IRON_WEEP } else { bone }, shape::POST)); } }
}
/// The roof itself: plates on ribs, and under it what the wheels hang from.
fn skin(p: &mut Pen) {
    let seed = p.seed;
    for b in 26..90 { for a in 25..67 {
        let h = slope(a);
        let y = h.div_euclid(2);
        let rib = (b - 26) % 8 == 0;
        let low = [a - 1, a + 1].into_iter().map(|a| if (25..67).contains(&a) { slope(a).div_euclid(2) } else { EAVES }).min().unwrap_or(y);
        let glass = (44..48).contains(&a) && !rib && (b - 26) % 8 != 4;
        for v in low.min(y)..=y { p.put(a, v, b, if rib { RIVETED } else if glass { PANES } else if worn(seed, a, v, b, 0.80) { RUST_HEAVY } else { IRON_WEEP }); }
        if h % 2 == 1 { p.put(a, y + 1, b, st(if rib { RIVETED } else { IRON_WEEP }, shape::SLAB)); }
        for v in EAVES..low.min(y) { p.put(a, v, b, AIR); }
        // (the ribs go on underneath, and are tied together)
        if rib { let y = low.min(y) - 1; if y > EAVES { p.put(a, y, b, st(STEEL_DARK, shape::BEAM_X)); } if (26..66).contains(&a) { p.put(a, EAVES, b, st(STEEL_DARK, shape::BEAM_X)); if a % 5 == 1 { for v in EAVES + 1..y { p.put(a, v, b, st(STEEL_DARK, shape::POST)); } } } }
    } }
    for b in (26..90).step_by(2) { p.put(45, RIDGE + 1, b, st(IRON_WEEP, shape::SLAB)); p.put(46, RIDGE + 1, b, st(IRON_WEEP, shape::SLAB)); }
}
/// The gable towards the street with the round window in it, which is a dial by day and a lantern by night; and the one behind her.
fn gables(p: &mut Pen) {
    let (seed, lime, high) = (p.seed, p.q.lime, p.q.high);
    p.each([25, 67], [7, RIDGE + 1], [25, 26], |a, y, b| {
        if y * 2 >= slope(a) { return if y * 2 < slope(a) + 2 { RIVETED } else { KEEP }; }
        let (u, v) = (a as f32 + 0.5 - 46.0, y as f32 + 0.5 - 19.0);
        let r = u.hypot(v);
        if r < 7.0 { return if a.rem_euclid(3) == 1 || y.rem_euclid(3) == 1 { STEEL_DARK } else { GLASS_FROST }; }
        if r < 8.2 { return IRON_WEEP; }
        if (45..47).contains(&a) && (8..10).contains(&y) { return AIR; }
        if worn(seed, a, y, b, 0.93) { high } else { lime }
    });
    p.each([25, 67], [7, RIDGE + 1], [90, 91], |a, y, b| if y * 2 >= slope(a) { KEEP } else if y % 7 == 0 { RIVETED } else if worn(seed, a, y, b, 0.7) { BURNT_RUN } else { BURNT });
}
/// Two to a side: what blows the fires is heated in them. Iron, as thick as a house, with a dome on it.
fn stoves(p: &mut Pen) {
    let seed = p.seed;
    for (n, b) in [60.0f32, 69.0].into_iter().enumerate() {
        let a0 = 6.0f32;
        for y in 8..31 {
            let r = if y < 26 { 3.6 } else { (3.6f32.powi(2) - (y as f32 - 25.5).powi(2) * 0.52).max(0.0).sqrt() };
            for b1 in (b - 5.0) as i32..(b + 5.0) as i32 { for a in 1..12 {
                let d = (a as f32 + 0.5 - a0).hypot(b1 as f32 + 0.5 - b);
                if d > r { continue; }
                p.put(a, y, b1, if (y - 8) % 6 == 5 { RIVETED } else if worn(seed, a + n as i32 * 40, y, b1, 0.66) { RUST_HEAVY } else { IRON_WEEP });
            } }
        }
        // the pipe from one to the next, and down through the roof
        for a in 9..25 { p.put(a, 12, b as i32, st(LAGGED, shape::BEAM_X)); }
    }
}
/// The two flues of the others, up the wall behind them and out through the roof: one eighty metres over the street, the other a little less.
fn stacks(p: &mut Pen) {
    let seed = p.seed;
    for (a0, top) in [(35, 84), (54, 80)] {
        for y in -35..top {
            let wide = y > EAVES;
            for b in if wide { 87..91 } else { 88..90 } { for a in if wide { a0 - 1..a0 + 3 } else { a0..a0 + 3 } {
                let edge = wide && (a == a0 - 1 || a == a0 + 2) && (b == 87 || b == 90);
                if edge && y % 9 != 0 { continue; }
                p.put(a, y, b, if y % 9 == 0 || y == top - 1 { RIVETED } else if y > top - 8 { BURNT_RUN } else if worn(seed, a, y, b, 0.62) { RUST_HEAVY } else { IRON_WEEP });
            } }
        }
        p.put(a0 + 1, top, 88, EMBER);
        p.put(a0, top, 89, EMBER);
    }
}
