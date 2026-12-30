//! The two great houses as they stand in the metropolises, for whoever draws them: everything that `great.rs` wants to know of one, out of the tables of those who have built it (`civ/own/great/`). It is worked out once, the
//! first time somebody hears of that house, on a thread of its own (`works.rs`, `surveyed`), for that takes some seconds: the whole building is drawn for it, so that whoever hangs up a hose knows where there is a wall.
//!
//! What such a house is to the air stands here by hand ([`air`]): her mouth and seven fires more, the smoke half way up, the windows through which light comes in, forty small lamps on a parapet; and where the one great
//! lamp hangs ([`shade`]). The hall to try things in is the same hall, to the metre, and asks here as well (`mill_hall.rs`).

use crate::great::{self, Great};
use crate::great_shade::Place;
use crate::great_window::{Panes, Window};
use crate::mill_air::{Cone, Ray, Shines, Vent, Works};
use crate::mill_lamps;
use bloom_core::civ::canvas::KEEP;
use bloom_core::civ::own::great::numbers::{at, great as numbers};
use bloom_core::civ::own::great::{course, house_of, lamps, of as kind_of, rails, GREAT_WORKS};
use bloom_core::civ::own::kit::Work;
use bloom_core::civ::own::mill;
use bloom_core::civ::plan::Order;
use bloom_core::civ::style::{style_as, KURO, METRO};
use bloom_core::rng::{hash01, Rng};
use bloom_core::world::block::{boxes, AIR};
use bloom_mill::fall::Stroke;
use bloom_mill::hall::Hearth;
use bloom_mill::plan;
use bloom_mill::ride::Net;
use bloom_mill::score::Fx;
use glam::{Affine3A, Vec2, Vec3};
use std::f32::consts::FRAC_PI_2;

/// The floor of the hall, and the ridge of the roof, metres over the pavement.
const FLOOR: f32 = -49.0;
const RIDGE: [f32; 2] = [31.0, 56.0];
/// Whoever hangs before a pier on the left has their face to the wall: there is a gallery, and that is where one stands.
const WALL: f32 = -FRAC_PI_2;

/// The order after which one of them is drawn, on a ground of its own.
pub fn order(house: u8) -> Order {
    let who = if great::black(house) == 1 { KURO } else { METRO };
    let arch = kind_of(who).filter(|a| house_of(*a) == house).unwrap_or(GREAT_WORKS);
    let h = mill::numbers::house(house);
    Order { arch, culture: who, tier: 2, seed: 7, attached: [false; 4], w: h.w, d: h.d, look: 0, wear: 0, fit: None }
}
/// Is there anything of the building at a place in its own room? (Machines, and whoever goes by, are not it.)
fn stands(house: u8) -> impl Fn(Vec3) -> bool + Send + Sync {
    let order = order(house);
    let (mut r, style) = (Rng::new(5), style_as(order.culture, 2, 0, 3));
    let mut k = Work::new(&order, &style, order.w, order.d, &mut r);
    bloom_core::civ::own::great::draw(&mut k, house);
    let c = k.c;
    move |p| {
        let q = p.floor();
        let s = c.get(q.x as i32, q.y as i32, q.z as i32);
        // (round it there is rock, as far down as it goes)
        if s == KEEP { return p.y < -0.5; }
        if s == AIR { return false; }
        let (mut v, f) = (vec![], p - q);
        boxes(s, 0, &mut v);
        v.iter().any(|b| f.x >= b[0] && f.y >= b[1] && f.z >= b[2] && f.x <= b[3] && f.y <= b[4] && f.z <= b[5])
    }
}

/// All of it.
pub fn of(house: u8) -> Great {
    let plan = course::lay(house);
    let g = plan::graph(house, &|id| plan.long(id));
    let mut net = Net::new(&g, &|id| plan.way(id).filter(|c| c.drawn).map(|c| c.track.clone()));
    let drawn = g.ways.iter().map(|w| plan.way(&w.id).is_some_and(|c| c.drawn)).collect();
    // (whoever goes with a wall looks out into the hall until they are down, or up, and is turned little by little on the way in; for else they would spin round at the foot of the fall)
    for (l, w) in net.ways.iter_mut().zip(&g.ways) {
        let Some([on, far]) = Some(w.fall[1]).filter(|f| *f > 0).and_then(|_| rails::falls(&l.track)) else { continue };
        let (from, to) = if w.id.starts_with("pier") { (WALL, WALL) } else { (l.looks(0.0), l.looks(l.long())) };
        *l = l.clone().turned_from(from, to, on + far);
    }
    Great {
        house, wide: [92.0; 2], net, drawn, solid: Box::new(stands(house)), lamps: mill_lamps::hung(house), air: air(house), stroke: Stroke::default(), window: Some(window(house)), shade: shade(house),
        doors: vec![("furnace.a", 1), ("furnace.b", 2), ("ladle.a", 4), ("ladle.b", 5)],
        cases: cases(), plan,
    }
}

/// What the hall is to the air, in the house's own room.
pub fn air(house: u8) -> Works {
    let k = great::black(house) as usize;
    let g = numbers(house);
    let fire = |at: Vec3, power: f32, reach: f32, seed: u32| Hearth { at, reach, power, seed, ..Default::default() };
    let up = |at: Vec3, what: Fx, much: f32| Vent { at, way: Vec3::Y, what, much };
    let out = |at: Vec3, what: Fx, much: f32| Vent { at, way: Vec3::new(0.0, 0.7, -0.7), what, much };
    let i = g.inset(0);
    let mut w = Works {
        lo: at(66.0 + 12.0, 25.9, FLOOR), hi: at(14.0, 90.1, 0.9), fume: 1.0, slab: Some((FLOOR + 0.5, [26.0 + i * 0.5, 26.0, 66.0 - i * 0.5, 90.0])), lid: RIDGE[k], hut: [26.0 + i - 1.0, 25.0, 66.0 - i + 1.0, 91.0],
        house: Some(house), mouth: Vec3::NEG_Z, bank: Some([-18.0, -10.0, 0.055]),
        // her mouth; the doors of the two beside her; the pit; the two ladles; the bar that goes through the rolls; and the great lamp
        fires: vec![
            fire(at(46.0, 78.9, -46.4), 1.35, 60.0, 1), fire(at(36.6, 78.6, -45.4), 0.95, 60.0, 2), fire(at(55.4, 78.6, -45.4), 0.95, 60.0, 3), fire(at(46.0, 54.0, -49.0), 0.95, 60.0, 4),
            fire(at(40.0, 70.6, -39.0), 0.75, 60.0, 5), fire(at(52.0, 75.2, -39.0), 0.60, 60.0, 6), fire(at(69.5, 62.0, -46.8), 0.40, 46.0, 7), fire(lantern(house) - Vec3::Z * 1.2, 0.55, 60.0, 8),
        ],
        ..Default::default()
    };
    for (n, a) in [(0, 46.0f32), (1, 36.6), (2, 55.4)] {
        let b = if n == 0 { 79.6 } else { 79.4 };
        w.vents.extend([out(at(a - 0.9, b, -47.2), Fx::Fire, 5.0), out(at(a + 0.8, b, -47.0), Fx::Fire, 5.0), up(at(a, b - 0.6, -44.0), Fx::Embers, 2.2), up(at(a, b - 0.4, -43.0), Fx::Smoke, 2.6)]);
    }
    for (a, b, much) in [(44.0, 50.0, 5.0), (48.2, 52.0, 6.0), (45.0, 55.5, 6.0), (47.6, 58.0, 5.0)] { w.vents.push(up(at(a, b, -54.6), Fx::Fire, much)); }
    for (a, b) in [(44.6, 51.0), (47.4, 56.6)] { w.vents.extend([up(at(a, b, -53.0), Fx::Embers, 2.6), up(at(a, b, -52.0), Fx::Smoke, 3.0)]); }
    // ---- a tongue here and there out of whatever stands on three legs under the floor
    for l in lamps::lamps(house) { if l.fixture.is_some_and(|f| f.0.stands()) { w.vents.push(Vent { at: l.at - Vec3::Y * 0.12, way: Vec3::Y, what: Fx::Fire, much: 0.20 }); } }
    // ---- the lamps of whoever has been emptied there: forty of them on hooks along the parapet of -35, that glow and light nothing
    let j = g.inset(-35);
    w.lamps = (0..40).map(|n| { let r = |q: i64| hash01(35, &[n, q]); Cone { power: 0.5 + 0.3 * r(1), ..Cone::small(at(26.3 + j, 50.4 + 0.6 * n as f32, -32.55 + 0.12 * r(2)), if r(3) < 0.2 { [0.45, 0.80, 1.0] } else { [1.0, 0.70, 0.34] }, 1.1) } }).collect();
    if k == 0 {
        // the windows of the hall, seven on either side; by night a lamp in the lane shines in at two of them
        let window = |left: bool, n: i32, from: Shines, down: f32, hue: [f32; 3], power: f32| {
            let into = if left { Vec3::NEG_X } else { Vec3::X };
            Ray { at: at(if left { 26.0 } else { 66.0 }, 30.0 + 8.0 * n as f32, 14.5), way: (into - Vec3::Y * down).normalize(), across: Vec3::Z * 2.0, up: Vec3::Y * 4.5, long: 46.0, panes: [4, 3], hue, power, from }
        };
        for n in 0..7 { for left in [true, false] { w.rays.push(window(left, n, Shines::Sun, 0.0, [1.0, 0.86, 0.64], 0.055)); } }
        for (left, n) in [(true, 2), (false, 5)] { w.rays.push(window(left, n, Shines::Lamp, 0.62, [1.0, 0.62, 0.28], 0.030)); }
    } else {
        // one slit as high as the house, and through it the light of the town, white and cold: a blade that goes down the whole hall, through both wheels
        w.rays.push(Ray { at: at(45.5, 26.0, 29.5), way: Vec3::new(0.0, -0.52, 0.85).normalize(), across: Vec3::X * 1.5, up: Vec3::Y * 22.0, long: 84.0, panes: [1, 11], hue: [0.62, 0.78, 1.0], power: 0.030, from: Shines::Always });
    }
    w
}
/// Where the great lamp hangs beside her neck.
fn lantern(house: u8) -> Vec3 {
    at(numbers(house).lantern, 78.1, 18.5)
}
/// It there, and at what it looks (the balcony, the window, the gable); and in her mouth, before the bare wall.
pub fn shade(house: u8) -> [Place; 2] {
    let black = great::black(house) == 1;
    let up = if black { [1.0, 0.86, 0.72] } else { [1.0, 0.74, 0.42] };
    [Place { from: lantern(house) - Vec3::Z * 0.1, at: at(46.0, 26.0, 17.0), hue: up, power: 1.0 }, Place { from: at(46.0, 79.7, -47.0), at: at(46.0, 26.0, -38.0), hue: if black { [1.0, 0.42, 0.20] } else { [1.0, 0.60, 0.26] }, power: 1.25 }]
}
/// What the street sees of whoever goes round on the wheels: in Meridian they go by on the round window, behind its panes and its hours; in Kurogane there is no pane in the slit, and they go by before what burns in it.
fn window(house: u8) -> Window {
    if great::black(house) == 0 {
        Window { at: at(46.0, 25.06, 21.5), half: Vec2::splat(7.0), round: true, panes: Panes::Before }
    } else {
        Window { at: at(46.0, 23.97, 30.0), half: Vec2::new(2.0, 22.0), round: false, panes: Panes::None }
    }
}
/// On a shelf in the cabin, at the window that looks at the fires: she herself and the two towers, at a twentieth of their size.
pub fn cases() -> Vec<(&'static str, Affine3A, f32)> {
    [("press.w", 43.0), ("old", 46.0), ("press.e", 49.0)].map(|(id, a)| (id, Affine3A::from_translation(at(a, 58.2, -26.0)), 0.05)).to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Of both houses one knows everything that is wanted to draw them: the ways that are drawn begin and end in the hall or under it, whoever falls has nothing of the building in their way, every lamp hangs in the open, and
    /// none of the fires burns inside a wall.
    #[test]
    fn the_real_houses_are_known() {
        for n in [2, 3] {
            let g = of(n);
            assert_eq!((g.net.ways.len(), g.drawn.len()), (g.plan.ways.len(), g.plan.ways.len()));
            assert!(g.lamps.iter().filter(|l| l.is == bloom_mill::lights::Fixture::Hood).count() >= 14, "house {n}: two and two over the hall");
            for f in &g.air.fires[..4] { assert!(!(g.solid)(f.at), "house {n}: there is a wall where it burns, at {}", f.at); }
            for p in &g.shade { assert!(!(g.solid)(p.from), "house {n}: the great lamp hangs in a wall, at {}", p.from); }
            let mut falls = 0;
            for w in &g.net.ways {
                let Some([on, far]) = rails::falls(&w.track).filter(|_| w.kind == bloom_mill::flow::Kind::Drop) else { continue };
                falls += 1;
                for i in 0..=14 {
                    let p = w.at(on + far * i as f32 / 14.0).0;
                    for y in [0.4, 1.2, 2.0, 2.8] { assert!(!(g.solid)(p - Vec3::Y * y), "house {n}, {}: something is in the way at {}", w.id, p - Vec3::Y * y); }
                }
                // (and they do not spin: from one hand's breadth to the next they are hardly turned at all)
                for s in 0..(w.long() * 5.0) as i32 { let (a, b) = (w.looks(s as f32 * 0.2), w.looks(s as f32 * 0.2 + 0.2)); assert!((b - a).abs() < 0.30, "house {n}, {}: at {:.1} m", w.id, s as f32 * 0.2); }
            }
            assert!(falls >= 60, "house {n}: {falls} go with the walls");
        }
    }
}
