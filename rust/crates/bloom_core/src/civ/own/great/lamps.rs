//! Every light there is in a great house, and why it hangs where it does: over whoever is worked on, one to a box, amber on the left and white on the right; at every landing, for whoever goes along with somebody; one to an
//! alley, at the stair, and none after it; two and two over the floor and over the bridges; and what burns. Between them it is black. What sort of light each is stands with those of the towns (`mill/lamps.rs`).

use super::numbers::{at, great, pier, WIDE};
use super::{Pen, STOREYS};
use crate::civ::own::mill::course::{busy, Machine};
use crate::civ::own::mill::lamps::{over, Lamp, Make};
use crate::civ::own::mill::layout;
use crate::world::block::*;
use bloom_mill::lights::Fixture;
use bloom_mill::plan_great::{LEFT, RIGHT};
use glam::{Affine3A, IVec3, Quat, Vec3};
use std::sync::OnceLock;

/// The whole list for one of the two.
pub fn lamps(n: u8) -> &'static [Lamp] {
    static BOTH: [OnceLock<Vec<Lamp>>; 2] = [const { OnceLock::new() }; 2];
    BOTH[(n & 1) as usize].get_or_init(|| written(2 + (n & 1)))
}
/// Their blocks, when everything else has been drawn: those of a lamp that hangs only where there is nothing yet, and what is let into a ceiling or a wall in its place.
pub(super) fn hang(p: &mut Pen) {
    for l in lamps(p.n) { for (c, s) in &l.blocks { if matches!(l.make, Make::Strip | Make::Door) || p.k.c.get(c.x, c.y, c.z) == AIR { p.k.put(c.x, c.y, c.z, *s); } } }
}
struct List { n: u8, kuro: bool, v: Vec<Lamp> }
fn written(n: u8) -> Vec<Lamp> {
    let g = great(n);
    let mut l = List { n, kuro: g.kuro, v: vec![] };
    l.boxes();
    l.stairs();
    l.hall();
    l.behind();
    l.under();
    l.street();
    l.fires();
    l.v
}
impl List {
    fn great(&self) -> &'static super::numbers::Great {
        great(self.n)
    }
    /// A lamp as a thing, screwed on there or standing there.
    fn thing(&mut self, make: Make, floor: i32, of: &'static str, is: Fixture, hook: Affine3A, why: &'static str) {
        let deep = match is { Fixture::Hood => -2.3, Fixture::Basket => 1.5, Fixture::Cage => -0.22, _ => -0.42 };
        let p = hook.transform_point3(Vec3::Y * deep);
        let way = if is == Fixture::Basket { Vec3::ZERO } else { hook.transform_vector3(Vec3::NEG_Y) };
        let light = if matches!(is, Fixture::Carbide | Fixture::Eyes) { LIMELIGHT } else { LAMPLIGHT };
        self.v.push(Lamp { make, floor, of, at: p, way, shine: make.shine(self.kuro), blocks: vec![(p.floor().as_ivec3(), light)], why, fixture: Some((is, hook)) });
    }
    /// One that hangs plumb.
    fn hangs(&mut self, make: Make, floor: i32, is: Fixture, p: Vec3, why: &'static str) {
        self.thing(make, floor, "", is, Affine3A::from_translation(p), why);
    }
    /// Some that are blocks of the house.
    fn blocks(&mut self, make: Make, floor: i32, way: Vec3, cells: impl IntoIterator<Item = (IVec3, State)>, why: &'static str) {
        let blocks: Vec<(IVec3, State)> = cells.into_iter().collect();
        if blocks.is_empty() { return; }
        let p = blocks.iter().map(|b| b.0.as_vec3() + 0.5).sum::<Vec3>() / blocks.len() as f32;
        self.v.push(Lamp { make, floor, of: "", at: p, way, shine: make.shine(self.kuro), blocks, why, fixture: None });
    }
    /// Is there room for it, hanging from there? Nothing that goes by, and nobody who stands somewhere, has to look out for it.
    fn room(&self, is: Fixture, q: Vec3) -> bool {
        let full = busy(self.n);
        let n = (is.long() / 0.5).ceil() as i32;
        [(0.0f32, 0.0f32), (1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)].iter().all(|(x, z)| (0..=n).all(|i| !full.contains(&(q + Vec3::new(x * is.broad(), -0.05 - (i as f32 * 0.5).min(is.long()), z * is.broad())).floor().as_ivec3())))
    }
    /// The lamp over a machine that stands in a box: as near as may be to where one stands who sees the face of whoever is in it, and turned to them.
    fn over_it(&mut self, m: &Machine) {
        let (is, why) = over(m.make, self.kuro);
        // (the left wall is warm and the right one cold, in either house: so one knows at a glance on which side of the scales one is)
        let is = match is { Fixture::Shade | Fixture::Carbide => if m.at.translation.x > WIDE * 0.5 { Fixture::Shade } else { Fixture::Carbide }, _ => is };
        let top = m.floor as f32 + 7.0;
        let mut tries: Vec<(f32, f32)> = (-11..=11).flat_map(|i| (-10..=4).map(move |j| (i as f32 * 0.3, j as f32 * 0.3 - 0.9))).collect();
        let (x0, z0) = if is == Fixture::Cage { (-2.7, -2.6) } else { (0.0, -2.3) };
        tries.sort_by(|a, b| (a.0 - x0).hypot(a.1 - z0).total_cmp(&(b.0 - x0).hypot(b.1 - z0)));
        let Some((x, q)) = tries.into_iter().map(|(x, z)| (x, m.spot([x, 0.0, z]).with_y(top))).find(|(_, q)| self.room(is, *q)) else { return };
        let turn = Quat::from_rotation_y((-x / 2.4f32).atan().clamp(-0.6, 0.6));
        self.thing(Make::Over, m.floor as i32, m.id, is, Affine3A { translation: q.into(), ..m.at } * Affine3A::from_quat(turn), why);
    }
    fn boxes(&mut self) {
        let l = layout(self.n);
        for (wall, _) in [(LEFT, true), (RIGHT, false)] { for (floor, row) in wall { for id in row.iter().filter(|s| !s.is_empty()) {
            let Some(m) = l.machines.iter().find(|m| m.id == *id && !m.make.is_empty()) else { continue };
            // (the great presses have the bells over the floor; and the four boxes of the Lamp Room have no light but what is being made in them)
            if m.make == "tower" || *floor == -49 && m.make == "stand" { continue; }
            self.over_it(m);
        } } }
        // ---- the three who sit on the Knife Edge: one bell to each, and everything else there is red
        for m in l.machines.iter().filter(|m| m.make == "usher") { let p = m.spot([0.0, 0.0, -1.2]); let hook = p.with_y(5.6); if self.room(Fixture::Shade, hook) { self.hangs(Make::Over, -7, if self.kuro { Fixture::Carbide } else { Fixture::Shade }, hook.with_y(p.y + 6.2), "whoever sits there sees who is sitting opposite"); } }
    }
    /// At every landing of the long stairs, from the edge of the slab over it.
    fn stairs(&mut self) {
        let g = self.great();
        for q in 0..7 { for left in [true, false] {
            let f = -7 * q;
            let a = 24.4 + g.inset(f);
            let p = at(if left { a } else { WIDE - a }, 30.5 + 8.0 * q as f32, f as f32 + 7.0);
            for d in [0.0, 0.8, -0.8, 1.6, -1.6, 2.4] { let p = p + Vec3::Z * d; if self.room(Fixture::Cage, p) { self.hangs(Make::Landing, f, Fixture::Cage, p, "whoever goes along with somebody sees where the next flight begins"); break; } }
        } }
    }
    /// Two and two over the floor, over the bridges, over the walk of the Edge, and under the roof.
    fn hall(&mut self) {
        for (y, b) in super::hall::LAMPS { for a in [36.0, 56.0] {
            let p = at(a, b as f32 + 0.5, y as f32 + 2.4);
            self.hangs(Make::Over, y.div_euclid(7) * 7, Fixture::Hood, p, "whoever goes over the floor sees where they step, and everybody else sees them");
        } }
    }
    /// One to an alley, over the door of the stair; and none after it.
    fn behind(&mut self) {
        for f in STOREYS.into_iter().filter(|f| *f < 0) { for left in [true, false] {
            let p = |a: f32, b: f32| at(if left { a } else { WIDE - a }, b, f as f32 + 7.0);
            for q in [p(12.0, 80.4), p(11.0, 80.4), p(10.7, 78.6), p(13.0, 78.6)] { if self.room(Fixture::Cage, q) { self.hangs(Make::Stair, f, Fixture::Cage, q, "the way to the stair"); break; } }
            // (and one in the shaft in which one steps over)
            if f > -49 { let q = p(12.0, 25.5); self.hangs(Make::Stair, f, Fixture::Cage, q.with_y(f as f32 + 4.0), "where one steps over"); }
        } }
        let q = at(37.0, 7.5, -1.2);
        if self.room(Fixture::Cage, q) { self.hangs(Make::Landing, -7, Fixture::Cage, q, "whoever goes round under the square"); }
        let q = at(62.0, 18.0, -1.2);
        if self.room(Fixture::Cage, q) { self.hangs(Make::Landing, -7, Fixture::Cage, q, "before the bath"); }
    }
    fn under(&mut self) {
        for (a, b, why) in [(16.0, 46.0, "the way in from the tank"), (31.0, 46.0, "along the belt"), (46.0, 46.0, "where the ingots come down"), (62.0, 46.0, "along the belt"), (78.0, 46.0, "where the trunks go up"), (84.0, 40.0, "the way to the hoist"), (15.5, 70.0, "the way to the lock"), (87.0, 72.0, "the way in from the stair"), (6.0, 86.5, "the lock")] {
            let p = at(a, b, -55.0);
            self.hangs(Make::Brazier, -56, Fixture::Basket, p, why);
        }
    }
    /// What there is for whoever comes in from the street.
    fn street(&mut self) {
        let g = self.great();
        let strip = |a: i32, b: i32, y: i32| (IVec3::new(WIDE as i32 - 1 - a, y, b), Make::Strip.block(g.kuro));
        for (a, why) in [(g.scales, "the scales"), (g.let_down, "where they are let down again"), (g.doors, "the little doors")] {
            let c = a as i32;
            self.blocks(Make::Strip, 0, Vec3::NEG_Y, [strip(c - 1, 18, 6), strip(c, 18, 6), strip(c + 1, 18, 6)], why);
        }
        for (a, why) in [(if g.kuro { 30 } else { 21 }, "over the door where they are given up"), (if g.kuro { 61 } else { 73 }, "over the door where they are picked up")] {
            self.blocks(Make::Door, 0, Vec3::NEG_Y, [(IVec3::new(WIDE as i32 - 1 - a, 4, 13), Make::Door.block(g.kuro))], why);
        }
        for a in [5.0f32, WIDE - 5.0] { for b in [30.0f32, 58.0] { self.hangs(Make::Pole, 0, Fixture::Cage, at(a, b, 6.9), "the lane"); } }
    }
    /// What burns: seen from everywhere, and the sun of the place.
    fn fires(&mut self) {
        for (a, b, y, why) in [(46.0, 78.9, -46.4, "her mouth"), (36.6, 78.6, -45.4, "the door of the one beside her"), (55.4, 78.6, -45.4, "the door of the other"), (46.0, 54.5, -50.5, "the pit under the middle of the floor")] {
            let p = at(a, b, y);
            let make = Make::Bed;
            self.v.push(Lamp { make, floor: -49, of: "", at: p, way: Vec3::ZERO, shine: make.shine(self.kuro), blocks: vec![(p.floor().as_ivec3(), LAMPLIGHT)], why, fixture: None });
        }
        let _ = pier;
    }
}
