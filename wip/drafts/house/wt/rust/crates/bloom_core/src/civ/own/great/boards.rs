//! Over every box of both walls hangs a board with four numbers on it, each half a metre high: who is in there just now. Whoever has half a ticket in their hand reads on it, across the whole hall, where the other half has got to. When a wall
//! has moved and everybody stands in the next box, all of them fall over at once.
//!
//! They hang from the edge of the slab over the box and look into the hall; and where a ring goes along under that edge, five metres farther in, over the mouth of the box. (Drawn, and turned over, by whoever draws the hall: here is only
//! where each of them is.)

use super::numbers::{at, great, solids, WIDE};
use crate::civ::own::mill::course::{busy, Machine};
use crate::civ::own::mill::layout;
use bloom_mill::plan_great::{LEFT, RIGHT};
use glam::{IVec3, Vec3};
use std::sync::OnceLock;

/// How wide, how high and how deep one is.
pub const SIZE: [f32; 3] = [1.66, 0.62, 0.16];
/// The board of one box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Board {
    /// the station in that box, as the plan calls it
    pub of: &'static str,
    /// the middle of its face, in the house's own room
    pub at: Vec3,
    /// does it hang on the left wall? It looks away from the wall on which it hangs
    pub left: bool,
}

/// All of them, of one of the two houses.
pub fn boards(n: u8) -> &'static [Board] {
    static BOTH: [OnceLock<Vec<Board>>; 2] = [const { OnceLock::new() }; 2];
    BOTH[(n & 1) as usize].get_or_init(|| hung(2 + (n & 1)))
}
/// Not the great presses, that go through three storeys, with no edge over them; and not the cloakrooms, in which nobody stays.
fn has_one(m: &Machine) -> bool {
    !matches!(m.make, "" | "tower" | "hang")
}
fn hung(n: u8) -> Vec<Board> {
    let (g, l, full, stands) = (great(n), layout(n), busy(n), solids(n));
    let mut v = vec![];
    for (wall, left) in [(LEFT, true), (RIGHT, false)] { for (floor, row) in wall { for id in row.iter().filter(|s| !s.is_empty()) {
        let Some(m) = l.machines.iter().find(|m| m.id == *id && has_one(m)) else { continue };
        let floor = *floor as i32;
        let y = floor as f32 + 7.0 - 0.04 - SIZE[1] * 0.5;
        // (over the middle of the box, or as near to it as nothing goes by)
        let clear = |a: f32, b: f32| {
            let p = at(if left { a } else { WIDE - a }, b, y);
            let half = Vec3::new(SIZE[2], SIZE[1] * 0.5, SIZE[0] * 0.5 + 0.05);
            let (lo, hi) = ((p - half).floor().as_ivec3(), (p + half).floor().as_ivec3());
            let walled = stands.iter().any(|s| (p + half - 0.03).cmpgt(s.lo).all() && (p - half + 0.03).cmplt(s.hi).all());
            let free = !walled && (lo.z..=hi.z).all(|z| (lo.y..=hi.y).all(|y| (lo.x..=hi.x).all(|x| !full.contains(&IVec3::new(x, y, z)))));
            free.then_some(p)
        };
        let b = m.at.translation.z;
        let along = |a: f32| (0..=22).map(|i| b + 0.1 * ((i + 1) / 2) as f32 * if i % 2 == 1 { 1.0 } else { -1.0 }).find_map(|b| clear(a, b));
        let Some(p) = along(26.0 + g.inset(floor + 7) + 0.02).or_else(|| along(21.0 + g.inset(floor) + 0.02)) else { continue };
        v.push(Board { of: m.id, at: p, left });
    } } }
    v
}

#[cfg(test)]
mod tests {
    use super::super::course::tests::{about, meet, needs, samples};
    use super::super::numbers::riders;
    use super::super::rails;
    use super::*;
    use bloom_mill::plan;
    use bloom_mill::plan_great::{KUROGANE, MERIDIAN};

    /// There is a board over every box in which anything stands, hanging from an edge; and nobody who comes out over that edge, and nothing that goes by there, touches one.
    #[test]
    fn a_board_hangs_over_every_box_and_nobody_touches_it() {
        for n in [MERIDIAN, KUROGANE] {
            let (all, l) = (boards(n), layout(n));
            let boxes: Vec<&str> = [LEFT, RIGHT].into_iter().flatten().flat_map(|r| r.1.iter().copied()).filter(|s| l.machines.iter().any(|m| m.id == *s && has_one(m))).collect();
            let without: Vec<&&str> = boxes.iter().filter(|s| !all.iter().any(|b| b.of == **s)).collect();
            assert!(without.is_empty() && all.len() >= 80, "house {n}: {} boards; these boxes have none: {without:?}", all.len());
            let own = |b: &Board| { let h = Vec3::new(SIZE[2], SIZE[1] * 0.5, SIZE[0] * 0.5); [b.at - h, b.at + h] };
            let mut bad = vec![];
            let g = plan::graph(n, &|_| None);
            for w in &g.ways { for p in samples(&rails::written(n)[w.id.as_str()]) {
                let x = about(p, needs(w));
                for b in all { if (b.at - p).abs().max_element() < 5.0 && meet(&own(b), &x, 0.0) { bad.push(format!("{} touches the board of {}", w.id, b.of)); } }
            } }
            for r in riders(n) { for p in samples(&r.points) { let x = about(p, [r.wide, r.up, r.down]); for b in all { if meet(&own(b), &x, 0.0) { bad.push(format!("{} touches the board of {}", r.id, b.of)); } } } }
            for s in solids(n) { for b in all { let [lo, hi] = own(b); if meet(&[lo + Vec3::Y * 0.02, hi - Vec3::Y * 0.02], &[s.lo, s.hi], 0.03) && !s.id.contains("board") { bad.push(format!("the board of {} hangs in \"{}\"", b.of, s.id)); } } }
            for (i, b) in all.iter().enumerate() { for c in &all[..i] { if meet(&own(b), &own(c), 0.0) { bad.push(format!("the boards of {} and {}", b.of, c.of)); } } }
            bad.sort();
            bad.dedup();
            assert!(bad.is_empty(), "house {n}: {bad:#?}");
        }
    }
}
